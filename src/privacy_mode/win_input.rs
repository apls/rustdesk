use hbb_common::{allow_err, bail, lazy_static, log, ResultType};
use std::{
    collections::HashMap,
    io::Error,
    sync::{
        mpsc::{channel, Sender},
        Mutex,
    },
};
use winapi::{
    ctypes::c_int,
    shared::{
        minwindef::{BOOL, DWORD, FALSE, HMODULE, LOBYTE, LPARAM, LRESULT, TRUE, UINT, WPARAM},
        ntdef::NULL,
        windef::{HHOOK, HWND, POINT},
    },
    um::{
        handleapi::CloseHandle,
        libloaderapi::GetModuleHandleExA,
        processthreadsapi::{GetCurrentProcessId, GetCurrentThreadId, OpenProcess},
        winbase::QueryFullProcessImageNameW,
        winnt::PROCESS_QUERY_LIMITED_INFORMATION,
        winuser::*,
    },
};

const GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: u32 = 2;
const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: u32 = 4;

const WM_USER_EXIT_HOOK: u32 = WM_USER + 1;

struct SendHwnd(HWND);
// Raw window handles are process-wide identifiers, safe to hand between
// the hook thread and the privacy-mode caller thread.
unsafe impl Send for SendHwnd {}

lazy_static::lazy_static! {
    static ref CUR_HOOK_THREAD_ID: Mutex<DWORD> = Mutex::new(0);
    static ref RUSTDESK_PID_CACHE: Mutex<HashMap<DWORD, bool>> = Mutex::new(HashMap::new());
    static ref RAISED_HWND: Mutex<Vec<SendHwnd>> = Mutex::new(Vec::new());
}

const MAX_PID_CACHE: usize = 128;

/// Top-level window's owner process is another copy of this same exe
/// (main UI / cm / tray), so the window belongs to RustDesk itself.
/// Matching by image path, not pid: the hook thread lives in the --server
/// process while the Sciter windows are owned by separate UI processes
/// (except portable mode, where they share one process).
fn is_rustdesk_window(hwnd: HWND) -> bool {
    if hwnd.is_null() {
        return false;
    }
    let mut pid: DWORD = 0;
    unsafe {
        let root = GetAncestor(hwnd, GA_ROOT);
        if root.is_null() {
            return false;
        }
        if GetWindowThreadProcessId(root, &mut pid) == 0 || pid == 0 {
            return false;
        }
        if pid == GetCurrentProcessId() {
            return true;
        }
    }
    if let Some(known) = RUSTDESK_PID_CACHE.lock().unwrap().get(&pid) {
        return *known;
    }
    let is_rustdesk = is_current_exe_process(pid);
    let mut cache = RUSTDESK_PID_CACHE.lock().unwrap();
    if cache.len() >= MAX_PID_CACHE {
        cache.clear();
    }
    cache.insert(pid, is_rustdesk);
    is_rustdesk
}

fn is_current_exe_process(pid: DWORD) -> bool {
    let Ok(self_path) = std::env::current_exe() else {
        return false;
    };
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as DWORD;
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
        if handle.is_null() {
            return false;
        }
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 {
            return false;
        }
    }
    let other = String::from_utf16_lossy(&buf[..len as usize]);
    other.eq_ignore_ascii_case(self_path.to_string_lossy().as_ref())
}

unsafe extern "system" fn raise_rustdesk_window(hwnd: HWND, l_param: LPARAM) -> BOOL {
    if FALSE != IsWindowVisible(hwnd) && is_rustdesk_window(hwnd) {
        if FALSE != SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        ) {
            let raised = &mut *(l_param as *mut Vec<SendHwnd>);
            raised.push(SendHwnd(hwnd));
        }
    }
    TRUE
}

// The privacy overlay is topmost and click-transparent, so lifting RustDesk's
// own windows above it is what makes them both visible and hittable once the
// hooks start letting input to them through.
fn bring_rustdesk_windows_to_front() {
    let mut raised: Vec<SendHwnd> = Vec::new();
    unsafe {
        EnumWindows(
            Some(raise_rustdesk_window),
            &mut raised as *mut Vec<SendHwnd> as LPARAM,
        );
    }
    *RAISED_HWND.lock().unwrap() = raised;
}

fn restore_rustdesk_windows() {
    let raised: Vec<SendHwnd> = RAISED_HWND.lock().unwrap().drain(..).collect();
    for SendHwnd(hwnd) in raised {
        unsafe {
            // Best effort: the window may be gone already.
            SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

fn do_hook(tx: Sender<String>) -> ResultType<(HHOOK, HHOOK)> {
    let invalid_ret = (0 as HHOOK, 0 as HHOOK);

    let mut cur_hook_thread_id = CUR_HOOK_THREAD_ID.lock().unwrap();
    if *cur_hook_thread_id != 0 {
        // unreachable!
        tx.send("Already hooked".to_owned())?;
        return Ok(invalid_ret);
    }

    unsafe {
        let mut hm_keyboard = 0 as HMODULE;
        if 0 == GetModuleHandleExA(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            DefWindowProcA as _,
            &mut hm_keyboard as _,
        ) {
            tx.send(format!(
                "Failed to GetModuleHandleExA, error: {}",
                Error::last_os_error()
            ))?;
            return Ok(invalid_ret);
        }
        let mut hm_mouse = 0 as HMODULE;
        if 0 == GetModuleHandleExA(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            DefWindowProcA as _,
            &mut hm_mouse as _,
        ) {
            tx.send(format!(
                "Failed to GetModuleHandleExA, error: {}",
                Error::last_os_error()
            ))?;
            return Ok(invalid_ret);
        }

        let hook_keyboard = SetWindowsHookExA(
            WH_KEYBOARD_LL,
            Some(privacy_mode_hook_keyboard),
            hm_keyboard,
            0,
        );
        if hook_keyboard.is_null() {
            tx.send(format!(
                " SetWindowsHookExA keyboard, error {}",
                Error::last_os_error()
            ))?;
            return Ok(invalid_ret);
        }

        let hook_mouse = SetWindowsHookExA(WH_MOUSE_LL, Some(privacy_mode_hook_mouse), hm_mouse, 0);
        if hook_mouse.is_null() {
            if FALSE == UnhookWindowsHookEx(hook_keyboard) {
                // Fatal error
                log::error!(
                    " UnhookWindowsHookEx keyboard, error {}",
                    Error::last_os_error()
                );
            }
            tx.send(format!(
                " SetWindowsHookExA mouse, error {}",
                Error::last_os_error()
            ))?;
            return Ok(invalid_ret);
        }

        *cur_hook_thread_id = GetCurrentThreadId();
        tx.send("".to_owned())?;
        return Ok((hook_keyboard, hook_mouse));
    }
}

pub fn hook() -> ResultType<()> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let hook_keyboard;
        let hook_mouse;
        unsafe {
            match do_hook(tx.clone()) {
                Ok(hooks) => {
                    hook_keyboard = hooks.0;
                    hook_mouse = hooks.1;
                }
                Err(e) => {
                    // Fatal error
                    allow_err!(tx.send(format!("Unexpected err when hook {}", e)));
                    return;
                }
            }
            if hook_keyboard.is_null() {
                return;
            }

            let mut msg = MSG {
                hwnd: NULL as _,
                message: 0 as _,
                wParam: 0 as _,
                lParam: 0 as _,
                time: 0 as _,
                pt: POINT {
                    x: 0 as _,
                    y: 0 as _,
                },
            };
            while FALSE != GetMessageA(&mut msg, NULL as _, 0, 0) {
                if msg.message == WM_USER_EXIT_HOOK {
                    break;
                }

                TranslateMessage(&msg);
                DispatchMessageA(&msg);
            }

            if FALSE == UnhookWindowsHookEx(hook_keyboard as _) {
                // Fatal error
                log::error!(
                    "Failed UnhookWindowsHookEx keyboard, error {}",
                    Error::last_os_error()
                );
            }

            if FALSE == UnhookWindowsHookEx(hook_mouse as _) {
                // Fatal error
                log::error!(
                    "Failed UnhookWindowsHookEx mouse, error {}",
                    Error::last_os_error()
                );
            }

            *CUR_HOOK_THREAD_ID.lock().unwrap() = 0;
        }
    });

    match rx.recv() {
        Ok(msg) => {
            if msg == "" {
                bring_rustdesk_windows_to_front();
                Ok(())
            } else {
                bail!(msg)
            }
        }
        Err(e) => {
            bail!("Failed to wait hook result {}", e)
        }
    }
}

pub fn unhook() -> ResultType<()> {
    restore_rustdesk_windows();
    unsafe {
        let cur_hook_thread_id = CUR_HOOK_THREAD_ID.lock().unwrap();
        if *cur_hook_thread_id != 0 {
            if FALSE == PostThreadMessageA(*cur_hook_thread_id, WM_USER_EXIT_HOOK, 0, 0) {
                bail!(
                    "Failed to post message to exit hook, error {}",
                    Error::last_os_error()
                );
            }
        }
    }
    Ok(())
}

#[no_mangle]
pub extern "system" fn privacy_mode_hook_keyboard(
    code: c_int,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if code < 0 {
        unsafe {
            return CallNextHookEx(NULL as _, code, w_param, l_param);
        }
    }

    let ks = l_param as PKBDLLHOOKSTRUCT;
    let w_param2 = w_param as UINT;

    unsafe {
        if (*ks).dwExtraInfo != enigo::ENIGO_INPUT_EXTRA_VALUE {
            // Disable alt key. Alt + Tab will switch windows.
            if (*ks).flags & LLKHF_ALTDOWN == LLKHF_ALTDOWN {
                return 1;
            }

            // Keys reach RustDesk's own UI when it is the foreground window,
            // so mstsc / local users can operate it during the session.
            // Alt stays suppressed and Ctrl+P below keeps working everywhere.
            let rustdesk_ui_foreground = is_rustdesk_window(GetForegroundWindow());

            match w_param2 {
                WM_KEYDOWN => {
                    // Disable all keys other than P and Ctrl.
                    if ![80, 162, 163].contains(&(*ks).vkCode) && !rustdesk_ui_foreground
                    {
                        return 1;
                    }

                    // NOTE: GetKeyboardState may not work well...

                    // Check if Ctrl + P is pressed
                    let cltr_down = (GetKeyState(VK_CONTROL) as u16) & (0x8000 as u16) > 0;
                    let key = LOBYTE((*ks).vkCode as _);
                    if cltr_down && (key == 'p' as u8 || key == 'P' as u8) {
                        // Ctrl + P is pressed, turn off privacy mode
                        if let Some(Err(e)) = super::turn_off_privacy(
                            super::INVALID_PRIVACY_MODE_CONN_ID,
                            Some(super::PrivacyModeState::OffByPeer),
                        ) {
                            log::error!("Failed to off_privacy {}", e);
                        }
                    }
                }
                WM_KEYUP => {
                    log::trace!("WM_KEYUP {}", (*ks).vkCode);
                }
                _ => {
                    log::trace!("KEYBOARD OTHER {} {}", w_param2, (*ks).vkCode);
                }
            }
        }
    }
    unsafe { CallNextHookEx(NULL as _, code, w_param, l_param) }
}

#[no_mangle]
pub extern "system" fn privacy_mode_hook_mouse(
    code: c_int,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if code < 0 {
        unsafe {
            return CallNextHookEx(NULL as _, code, w_param, l_param);
        }
    }

    let ms = l_param as PMOUSEHOOKSTRUCT;
    unsafe {
        if (*ms).dwExtraInfo != enigo::ENIGO_INPUT_EXTRA_VALUE {
            // Clicks/moves over RustDesk's own windows pass through so the
            // mstsc / local user can operate the app during a session; the
            // privacy overlay is WS_EX_TRANSPARENT, so WindowFromPoint sees
            // the real window underneath it.
            let under = WindowFromPoint((*ms).pt);
            if !is_rustdesk_window(under) {
                return 1;
            }
        }
    }
    unsafe { CallNextHookEx(NULL as _, code, w_param, l_param) }
}
