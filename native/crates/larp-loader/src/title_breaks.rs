// From Vodka Continued 2bfc2617 (Sanjxz), after Darner 94172d25ee and 973d06ffa8 (trustno1-coder), GPL-3.0-or-later.
//! Two `int3`s of the Series X 1.0.2.1 title that need not end it.
//!
//! - A frame pool asked before it is set up. At startup a thread can allocate from one (`+0x31ee0`) before the
//!   title's set-up has written its state word (`+0x77ae340`), and stops at `+0x31f50` as if the pool had no room.
//!   This waits until the word is written and goes on behind the read with it. A pool that was set up and is full is
//!   the title's own matter: nothing is done.
//! - The frame-stall watchdog's (`+0x2279daa`): a break for a debugger after some slow frames, with a jump to the
//!   function's normal return right behind it. It is stepped over.

use crate::crash::{diagnostic_bytes, diagnostic_read};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::EXCEPTION_BREAKPOINT;
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, EXCEPTION_RECORD};

const TITLE_HASH: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// `int3 ; mov rcx, rbp ; call`: the pools' "no room".
const POOL_BREAK: (usize, [u8; 5]) = (0x31f50, [0xcc, 0x48, 0x89, 0xe9, 0xe8]);
/// `lea rax, [the pools' states] ; mov r14, [rax + r12 * 8]`.
const POOL_READ: (usize, [u8; 11]) = (0x31ee0, [0x48, 0x8d, 0x05, 0x59, 0xc4, 0x77, 0x07, 0x4e, 0x8b, 0x34, 0xe0]);
/// Where the function goes on with the state in `r14`: behind the read and the test of its flag, which was set on the way to the break.
const POOL_GOES_ON: usize = 0x31ef4;
const POOL_STATES: usize = 0x77a_e340;
const POOLS: u64 = 6;
const POOL_WAIT: Duration = Duration::from_secs(10);

/// `int3 ; jmp` to the watchdog's return.
const STALL_BREAK: (usize, [u8; 2]) = (0x227_9daa, [0xcc, 0xeb]);

static TITLE_BASE: AtomicUsize = AtomicUsize::new(0);

/// Has the two answered in the title of `hash` mapped at `base`, before any of it runs; whether it does.
pub fn enable_title_breaks(hash: &str, base: usize) -> bool {
    let known = hash == TITLE_HASH
        && is_there(&diagnostic_read, base, POOL_BREAK)
        && is_there(&diagnostic_read, base, POOL_READ)
        && is_there(&diagnostic_read, base, STALL_BREAK);
    TITLE_BASE.store(if known { base } else { 0 }, Relaxed);
    known
}

fn is_there<const N: usize>(read: &impl Fn(usize, &mut [u8]) -> bool, base: usize, (at, code): (usize, [u8; N])) -> bool {
    let mut here = [0; N];
    base != 0 && base.checked_add(at).is_some_and(|at| read(at, &mut here)) && here == code
}

pub(crate) fn recover(fault: &EXCEPTION_RECORD, ctx: &mut CONTEXT) -> bool {
    let base = TITLE_BASE.load(Relaxed);
    if base == 0 || fault.ExceptionCode != EXCEPTION_BREAKPOINT {
        return false;
    }
    let at = fault.ExceptionAddress as usize;
    if at == base + POOL_BREAK.0 {
        return pool_is_set_up(base, ctx);
    }
    if at == base + STALL_BREAK.0 && diagnostic_bytes(at) == Some(STALL_BREAK.1) {
        static TOLD: AtomicBool = AtomicBool::new(false);
        if !TOLD.swap(true, Relaxed) {
            tracing::warn!("the title's break after slow frames (+{:#x}) was stepped over", STALL_BREAK.0);
        }
        ctx.Rip = at as u64 + 1;
        return true;
    }
    false
}

fn pool_is_set_up(base: usize, ctx: &mut CONTEXT) -> bool {
    let (pool, started) = (ctx.R12, Instant::now());
    match pool_state(base, pool, ctx.R14, diagnostic_read, POOL_WAIT) {
        Pool::Other => false,
        Pool::NeverSetUp => {
            tracing::warn!(pool, "the title asked a frame pool that is still not set up: its stop stands");
            false
        }
        Pool::SetUp(state) => {
            static TOLD: AtomicU32 = AtomicU32::new(0);
            if TOLD.fetch_add(1, Relaxed) < 8 {
                tracing::warn!(pool, waited_ms = started.elapsed().as_millis() as u64, "the title asked a frame pool before it was set up: it waited and goes on");
            }
            (ctx.R14, ctx.Rip) = (state, (base + POOL_GOES_ON) as u64);
            true
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Pool {
    /// Not a pool that was asked too soon: nothing to do.
    Other,
    /// Its word stayed 0 for the whole wait.
    NeverSetUp,
    SetUp(u64),
}

/// What became of `pool`, whose word the title read as `was`: waits at most `most` for it to be written.
fn pool_state(base: usize, pool: u64, was: u64, read: impl Fn(usize, &mut [u8]) -> bool, most: Duration) -> Pool {
    // (A word that was written is a pool with no room.)
    if was != 0 || pool >= POOLS || !is_there(&read, base, POOL_BREAK) || !is_there(&read, base, POOL_READ) {
        return Pool::Other;
    }
    let started = Instant::now();
    loop {
        let mut word = [0; 8];
        if !read(base + POOL_STATES + pool as usize * 8, &mut word) {
            return Pool::NeverSetUp;
        }
        match u64::from_le_bytes(word) {
            0 if started.elapsed() < most => std::thread::sleep(Duration::from_millis(1)),
            0 => return Pool::NeverSetUp,
            state => return Pool::SetUp(state),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    const BASE: usize = 0x7ff8_0000_0000;
    const SHORT: Duration = Duration::from_millis(5);
    const STATE: u64 = 0x0040_0000_0000_0000;

    /// The title's code, and pool 1's word as `word` has it.
    fn image(word: &AtomicU64) -> impl Fn(usize, &mut [u8]) -> bool {
        move |at, to: &mut [u8]| {
            let word = word.load(Relaxed).to_le_bytes();
            let from: &[u8] = match at.wrapping_sub(BASE) {
                at if at == POOL_BREAK.0 => &POOL_BREAK.1,
                at if at == POOL_READ.0 => &POOL_READ.1,
                at if at == POOL_STATES + 8 => &word,
                _ => return false,
            };
            to.copy_from_slice(&from[..to.len()]);
            true
        }
    }

    #[test]
    fn only_a_pool_that_was_never_set_up_is_waited_for() {
        let (written, not) = (AtomicU64::new(STATE), AtomicU64::new(0));
        assert_eq!(pool_state(BASE, 1, 0, image(&written), SHORT), Pool::SetUp(STATE));
        assert_eq!(pool_state(BASE, 1, 0, image(&not), SHORT), Pool::NeverSetUp);
        assert_eq!(pool_state(BASE, 2, 0, image(&written), SHORT), Pool::NeverSetUp, "a word that cannot be read");
        assert_eq!(pool_state(BASE, 1, STATE, image(&written), SHORT), Pool::Other, "a full pool");
        assert_eq!(pool_state(BASE, POOLS, 0, image(&written), SHORT), Pool::Other);
        assert_eq!(pool_state(BASE, 1, 0, |_, _: &mut [u8]| false, SHORT), Pool::Other, "another program");
    }

    #[test]
    fn a_word_written_during_the_wait_is_taken() {
        let word = AtomicU64::new(0);
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(20));
                word.store(STATE, Relaxed);
            });
            assert_eq!(pool_state(BASE, 1, 0, image(&word), Duration::from_secs(5)), Pool::SetUp(STATE));
        });
    }

    #[test]
    fn it_goes_on_right_behind_the_read_and_its_test() {
        assert_eq!(POOL_READ.0 + POOL_READ.1.len() + 9, POOL_GOES_ON);
        assert!(POOL_GOES_ON < POOL_BREAK.0 && POOL_BREAK.0 - POOL_GOES_ON < 0x80);
    }

    #[test]
    fn the_watchdogs_break_is_stepped_over_and_no_other() {
        let code = [0xccu8, 0xeb, 0xcc, 0x90];
        let base = code.as_ptr() as usize - STALL_BREAK.0;
        // SAFETY: plain numbers, pointers and byte arrays.
        let (mut ctx, mut fault): (CONTEXT, EXCEPTION_RECORD) = unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
        fault.ExceptionCode = EXCEPTION_BREAKPOINT;
        fault.ExceptionAddress = code.as_ptr() as *mut _;
        assert!(!recover(&fault, &mut ctx), "not turned on");
        assert!(!enable_title_breaks("other image", base) && !enable_title_breaks(TITLE_HASH, 0));
        TITLE_BASE.store(base, Relaxed);
        assert!(recover(&fault, &mut ctx));
        assert_eq!(ctx.Rip, code.as_ptr() as u64 + 1);
        fault.ExceptionAddress = code[2..].as_ptr() as *mut _;
        assert!(!recover(&fault, &mut ctx));
        TITLE_BASE.store(0, Relaxed);
    }
}
