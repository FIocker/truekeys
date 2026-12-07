//! Call-site redirects: a `call rel32` in the game's code pointed at our function instead. Our
//! code lives in the same image, so the 32-bit displacement always reaches. Each site's bytes are
//! checked against the stock call first; a site that differs is left alone and logged.

use crate::{log, win};

const PAGE_EXECUTE_READWRITE: u32 = 0x40;

/// The stock `call rel32` at `site` (RVA) calling `target` (RVA)?
unsafe fn is_call_to(base: usize, site: u32, target: u32) -> bool {
    let at = base + site as usize;
    let op = (at as *const u8).read();
    let rel = ((at + 1) as *const i32).read_unaligned();
    op == 0xE8 && (at as i64 + 5 + i64::from(rel)) as usize == base + target as usize
}

/// Points the call at `site` (RVA) to `to` (an address in this image). Returns whether it did.
pub unsafe fn redirect(base: usize, site: u32, target: u32, to: usize) -> bool {
    if !is_call_to(base, site, target) {
        log::line(format_args!("hook: site {:#x} is not the stock call to {:#x}; left alone", 0x1_4000_0000u64 + u64::from(site), 0x1_4000_0000u64 + u64::from(target)));
        return false;
    }
    let at = base + site as usize;
    let rel = (to as i64 - (at as i64 + 5)) as i32;
    let vp = win::VIRTUAL_PROTECT.get();
    if vp == 0 {
        log::line(format_args!("hook: no VirtualProtect; site {:#x} left alone", 0x1_4000_0000u64 + u64::from(site)));
        return false;
    }
    let protect: extern "system" fn(usize, usize, u32, *mut u32) -> i32 = core::mem::transmute(vp);
    let mut old = 0u32;
    if protect(at, 5, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
        log::line(format_args!("hook: VirtualProtect refused site {:#x}", 0x1_4000_0000u64 + u64::from(site)));
        return false;
    }
    ((at + 1) as *mut i32).write_unaligned(rel);
    let mut unused = 0u32;
    protect(at, 5, old, &mut unused);
    let (fic, gcp) = (win::FLUSH_INSTRUCTION_CACHE.get(), win::GET_CURRENT_PROCESS.get());
    if fic != 0 && gcp != 0 {
        let process: extern "system" fn() -> usize = core::mem::transmute(gcp);
        let flush: extern "system" fn(usize, usize, usize) -> i32 = core::mem::transmute(fic);
        flush(process(), at, 5);
    }
    true
}

