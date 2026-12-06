//! The runtime's log: `truekeys.log` next to the game (the folder `GetModuleFileNameW` names
//! for the game), each line stamped with milliseconds since start-up. Lines are formatted into a
//! fixed buffer (no allocator) and written with one `WriteFile` each.

use core::fmt::Write;
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use crate::win;

static HANDLE: AtomicUsize = AtomicUsize::new(usize::MAX);
static T0: AtomicU64 = AtomicU64::new(0);

const GENERIC_WRITE: u32 = 0x4000_0000;
const FILE_SHARE_READ: u32 = 1;
const CREATE_ALWAYS: u32 = 2;
const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
const INVALID: usize = usize::MAX;

/// Opens (replaces) the log.
pub fn open() {
    T0.store(win::now_ms(), Ordering::Relaxed);
    let (gmfn, create) = (win::GET_MODULE_FILE_NAME_W.get(), win::CREATE_FILE_W.get());
    if gmfn == 0 || create == 0 {
        return;
    }
    let mut path = [0u16; 600];
    // SAFETY: GetModuleFileNameW(NULL, buf, len): the game's own path.
    let n = unsafe {
        core::mem::transmute::<usize, extern "system" fn(usize, *mut u16, u32) -> u32>(gmfn)(0, path.as_mut_ptr(), 520)
    } as usize;
    if n == 0 || n >= 520 {
        return;
    }
    let cut = path[..n].iter().rposition(|&c| c == b'\\' as u16 || c == b'/' as u16).map_or(0, |i| i + 1);
    let name = "truekeys.log";
    for (i, c) in name.encode_utf16().enumerate() {
        path[cut + i] = c;
    }
    path[cut + name.len()] = 0;
    // SAFETY: CreateFileW's documented signature; a null-terminated path.
    let h = unsafe {
        core::mem::transmute::<usize, extern "system" fn(*const u16, u32, u32, usize, u32, u32, usize) -> usize>(create)(
            path.as_ptr(),
            GENERIC_WRITE,
            FILE_SHARE_READ,
            0,
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            0,
        )
    };
    if h != INVALID && h != 0 {
        HANDLE.store(h, Ordering::Release);
    }
}

struct Buf {
    b: [u8; 512],
    n: usize,
}

impl Write for Buf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for &c in s.as_bytes() {
            if self.n < self.b.len() - 1 {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
        Ok(())
    }
}

/// Writes one line (also to the debugger output, which some hosts show in their log).
pub fn line(args: core::fmt::Arguments<'_>) {
    let mut buf = Buf { b: [0; 512], n: 0 };
    let t = win::now_ms().saturating_sub(T0.load(Ordering::Relaxed));
    let _ = write!(buf, "{:>6}.{:03} ", t / 1000, t % 1000);
    let _ = buf.write_fmt(args);
    let _ = buf.write_str("\n");
    let h = HANDLE.load(Ordering::Acquire);
    let wf = win::WRITE_FILE.get();
    if h != INVALID && wf != 0 {
        let mut done = 0u32;
        // SAFETY: WriteFile's documented signature; the buffer lives for the call.
        unsafe {
            core::mem::transmute::<usize, extern "system" fn(usize, *const u8, u32, *mut u32, usize) -> i32>(wf)(
                h,
                buf.b.as_ptr(),
                buf.n as u32,
                &mut done,
                0,
            );
        }
    }
    let ods = win::OUTPUT_DEBUG_STRING_A.get();
    if ods != 0 {
        let mut z = buf;
        if z.n < z.b.len() {
            z.b[z.n] = 0;
        }
        // SAFETY: OutputDebugStringA takes a null-terminated string.
        unsafe { core::mem::transmute::<usize, extern "system" fn(*const u8)>(ods)(z.b.as_ptr()) };
    }
}
