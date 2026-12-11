#![windows_subsystem = "windows"]

use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_APPS, VK_F23, VK_LSHIFT, VK_LWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

static LSHIFT_DOWN: AtomicBool = AtomicBool::new(false);
static LWIN_DOWN: AtomicBool = AtomicBool::new(false);
static MENU_ACTIVE: AtomicBool = AtomicBool::new(false);

unsafe fn send_vk(vk: VIRTUAL_KEY, key_up: bool, extended: bool) {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if key_up {
        flags |= KEYEVENTF_KEYUP;
    }

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let sent = unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
    debug_assert_eq!(sent, 1, "SendInput did not inject expected key event");
}

unsafe fn read_hook_struct(lparam: LPARAM) -> Option<KBDLLHOOKSTRUCT> {
    let ptr = lparam.0 as *const KBDLLHOOKSTRUCT;
    if ptr.is_null() || (ptr as usize) % std::mem::align_of::<KBDLLHOOKSTRUCT>() != 0 {
        return None;
    }
    // Safety: Called only when code == HC_ACTION on a WH_KEYBOARD_LL thread;
    // alignment and non-null are verified above.
    Some(unsafe { ptr.read_unaligned() })
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        if let Some(kb) = unsafe { read_hook_struct(lparam) } {
            if (kb.flags.0 & LLKHF_INJECTED.0) == 0 {
                let is_down = wparam.0 == WM_KEYDOWN as usize || wparam.0 == WM_SYSKEYDOWN as usize;
                let is_up = wparam.0 == WM_KEYUP as usize || wparam.0 == WM_SYSKEYUP as usize;
                let vk = VIRTUAL_KEY(kb.vkCode as u16);

                if vk == VK_LSHIFT {
                    if is_down {
                        LSHIFT_DOWN.store(true, Ordering::Release);
                    } else if is_up {
                        LSHIFT_DOWN.store(false, Ordering::Release);
                    }
                } else if vk == VK_LWIN {
                    if is_down {
                        LWIN_DOWN.store(true, Ordering::Release);
                    } else if is_up {
                        LWIN_DOWN.store(false, Ordering::Release);
                    }
                } else if vk == VK_F23 {
                    let chord_held = LSHIFT_DOWN.load(Ordering::Acquire)
                        && LWIN_DOWN.load(Ordering::Acquire);

                    if is_down
                        && chord_held
                        && MENU_ACTIVE
                            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                            .is_ok()
                    {
                        // Release held modifiers before injecting VK_APPS so Start/Shift do not stick
                        unsafe {
                            send_vk(VK_LWIN, true, true);
                            send_vk(VK_LSHIFT, true, false);
                            send_vk(VK_APPS, false, true);
                        }
                        return LRESULT(1);
                    }

                    if is_up && MENU_ACTIVE.swap(false, Ordering::AcqRel) {
                        unsafe {
                            send_vk(VK_APPS, true, true);
                        }
                        return LRESULT(1);
                    }
                }
            }
        }
    }

    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn main() {
    unsafe {
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), None, 0)
            .expect("SetWindowsHookExW failed");

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = UnhookWindowsHookEx(hook);
    }
}