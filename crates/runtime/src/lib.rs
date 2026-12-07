//! truekeys-runtime: the keyboard & mouse plug-in's code, linked into the user's own copy of the game
//! by truekeys-patch. The copy's entry point runs [`truekeys_start`] first, then the game's own entry, so
//! everything here is in place before any game code runs (the boot-time UI included).
//!
//! - keycaps in prompts and our icon library, from start-up ([`glyphs`]);
//! - the controls (truekeys-controls, built on truekeys-host), started on the game's first UI file lookup:
//!   a game thread, after the game's own start-up code has filled its tables.
//!
//! Written from the public PE / Win32 documentation; no third-party code.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

#[path = "../../controls/src/config.rs"]
#[allow(dead_code)]
mod config;
mod glyphs;
mod icons;
#[cfg(all(feature = "standin", not(test)))]
mod standin;

use truekeys_host::{fs, hook, hooks, lock, log, win};

#[cfg(not(test))]
#[global_allocator]
static HEAP: truekeys_host::heap::Heap = truekeys_host::heap::Heap;

/// The game's import directory as the original exe's header had it; truekeys-patch writes it here.
#[no_mangle]
pub static mut TRUEKEYS_IMPORT_DIR: [u32; 2] = [0, 0];

/// Called by the entry stub truekeys-patch adds, with the image's base address, before the game's own
/// entry point.
#[no_mangle]
pub extern "system" fn truekeys_start(image_base: usize) {
    if !hooks::set_game_base(image_base) {
        return;
    }
    // SAFETY: the image is mapped and its imports bound (the entry runs after both); the patcher
    // wrote the import directory before the image was ever loaded.
    unsafe {
        let dir = core::ptr::read_volatile(&raw const TRUEKEYS_IMPORT_DIR);
        win::init(image_base, (dir[0], dir[1]));
    }
    // The log needs no allocator: open it first, so a missing function shows up there.
    log::open();
    log::line(format_args!("truekeys-runtime {} started, image at {image_base:#x}", env!("CARGO_PKG_VERSION")));
    if !win::report() {
        log::line(format_args!("windows functions missing; the runtime stays off"));
        return;
    }
    fs::init();
    // SAFETY: the mapped supported image; every site's bytes are checked first.
    unsafe { glyphs::install(image_base) };
}

/// Starts the controls (once; from the glyph hooks, on a game thread).
pub(crate) fn start_controls() {
    if truekeys_controls::runtime::start() {
        log::line(format_args!("controls: started (their log: truekeys-run<N>.log)"));
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    log::line(format_args!("PANIC: {info}"));
    loop {
        core::hint::spin_loop();
    }
}
