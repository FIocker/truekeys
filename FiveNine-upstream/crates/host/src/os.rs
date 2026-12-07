//! Windows functions the controls use directly: modules and exports, the window (focus, the
//! window procedure for the wheel and raw mouse input) and the async key state for mouse buttons.

use core::ffi::c_void;

use crate::win::{self, Lazy};

pub type Hwnd = *mut c_void;
pub const GWLP_WNDPROC: i32 = -4;
pub const WM_MOUSEWHEEL: u32 = 0x020A;

static GET_ASYNC_KEY_STATE: Lazy = Lazy::new("user32.dll", "GetAsyncKeyState");
static GET_FOREGROUND_WINDOW: Lazy = Lazy::new("user32.dll", "GetForegroundWindow");
static GET_WINDOW_THREAD_PROCESS_ID: Lazy = Lazy::new("user32.dll", "GetWindowThreadProcessId");
static GET_WINDOW_LONG_PTR_W: Lazy = Lazy::new("user32.dll", "GetWindowLongPtrW");
static SET_WINDOW_LONG_PTR_W: Lazy = Lazy::new("user32.dll", "SetWindowLongPtrW");
static CALL_WINDOW_PROC_W: Lazy = Lazy::new("user32.dll", "CallWindowProcW");
static GET_CURRENT_PROCESS_ID: Lazy = Lazy::new("kernel32.dll", "GetCurrentProcessId");

/// A loaded module's base, by file name (case-insensitive).
///
/// # Safety
/// Walks the loader's module list.
pub unsafe fn find_module(name: &str) -> Option<*const u8> {
    let b = win::module(name);
    (b != 0).then_some(b as *const u8)
}

/// An export of the module at `module_base` (forwarders followed).
///
/// # Safety
/// `module_base` is a loaded module.
pub unsafe fn find_export(module_base: *const u8, name: &str) -> Option<*const c_void> {
    let a = win::exported(module_base as usize, name);
    (a != 0).then_some(a as *const c_void)
}

/// `GetAsyncKeyState(vk) < 0`.
pub fn async_key_down(vk: i32) -> bool {
    let f = GET_ASYNC_KEY_STATE.get();
    if f == 0 {
        return false;
    }
    // SAFETY: GetAsyncKeyState's documented signature.
    unsafe { core::mem::transmute::<usize, extern "system" fn(i32) -> i16>(f)(vk) < 0 }
}

/// The foreground window, if it belongs to this process.
pub fn focused_window() -> Option<Hwnd> {
    let (fg, tpid, pid) = (GET_FOREGROUND_WINDOW.get(), GET_WINDOW_THREAD_PROCESS_ID.get(), GET_CURRENT_PROCESS_ID.get());
    if fg == 0 || tpid == 0 || pid == 0 {
        return None;
    }
    // SAFETY: the documented signatures.
    unsafe {
        let hwnd = core::mem::transmute::<usize, extern "system" fn() -> Hwnd>(fg)();
        if hwnd.is_null() {
            return None;
        }
        let mut owner = 0u32;
        core::mem::transmute::<usize, extern "system" fn(Hwnd, *mut u32) -> u32>(tpid)(hwnd, &mut owner);
        (owner == core::mem::transmute::<usize, extern "system" fn() -> u32>(pid)()).then_some(hwnd)
    }
}

/// `GetWindowLongPtrW` (0 when user32 isn't there).
///
/// # Safety
/// `hwnd` is a window.
pub unsafe fn get_window_long_ptr(hwnd: Hwnd, index: i32) -> isize {
    let f = GET_WINDOW_LONG_PTR_W.get();
    if f == 0 {
        return 0;
    }
    core::mem::transmute::<usize, extern "system" fn(Hwnd, i32) -> isize>(f)(hwnd, index)
}

/// `SetWindowLongPtrW` (0 when user32 isn't there).
///
/// # Safety
/// `hwnd` is a window; `value` fits `index`.
pub unsafe fn set_window_long_ptr(hwnd: Hwnd, index: i32, value: isize) -> isize {
    let f = SET_WINDOW_LONG_PTR_W.get();
    if f == 0 {
        return 0;
    }
    core::mem::transmute::<usize, extern "system" fn(Hwnd, i32, isize) -> isize>(f)(hwnd, index, value)
}

/// `CallWindowProcW`.
///
/// # Safety
/// `proc_` is the window's previous procedure.
pub unsafe fn call_window_proc(proc_: isize, hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
    let f = CALL_WINDOW_PROC_W.get();
    if f == 0 {
        return 0;
    }
    core::mem::transmute::<usize, extern "system" fn(isize, Hwnd, u32, usize, isize) -> isize>(f)(proc_, hwnd, msg, wparam, lparam)
}

/// Memory-protection and instruction-cache functions, for code patches.
pub struct Api {
    pub virtual_protect: unsafe extern "system" fn(*const c_void, usize, u32, *mut u32) -> i32,
    pub flush_instruction_cache: unsafe extern "system" fn(*mut c_void, *const c_void, usize) -> i32,
    pub get_current_process: unsafe extern "system" fn() -> *mut c_void,
}

static API: crate::lock::Lock<Option<&'static Api>> = crate::lock::Lock::new(None);

pub fn api() -> Option<&'static Api> {
    let mut g = API.lock();
    if g.is_none() {
        let (vp, fic, gcp) = (win::VIRTUAL_PROTECT.get(), win::FLUSH_INSTRUCTION_CACHE.get(), win::GET_CURRENT_PROCESS.get());
        if vp == 0 || fic == 0 || gcp == 0 {
            return None;
        }
        // SAFETY: the documented signatures of the three functions.
        let api = unsafe {
            Api {
                virtual_protect: core::mem::transmute::<usize, _>(vp),
                flush_instruction_cache: core::mem::transmute::<usize, _>(fic),
                get_current_process: core::mem::transmute::<usize, _>(gcp),
            }
        };
        *g = Some(alloc::boxed::Box::leak(alloc::boxed::Box::new(api)));
    }
    *g
}
