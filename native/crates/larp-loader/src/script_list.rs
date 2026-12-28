// From Vodka Continued 2bfc2617 (Sanjxz), after Darner e9f9f3601c (trustno1-coder), GPL-3.0-or-later.
//! A script's read of an entry from a list that is not there (build 1.0.2.1), answered 0 instead of ending the game:
//! what the interpreter answers itself for an entry past a list's end.

use crate::crash::diagnostic_read;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use windows_sys::Win32::Foundation::EXCEPTION_ACCESS_VIOLATION;
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, EXCEPTION_RECORD};

const TITLE_HASH: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
/// `cmp edx, [rax + 8] ; jae +0x11 ; imul edx, [rax + 16]`: the list's length, read for an entry.
const READ: (usize, [u8; 9]) = (0x3de_39f1, [0x3b, 0x50, 0x08, 0x73, 0x11, 0x0f, 0xaf, 0x50, 0x10]);
/// Where the interpreter goes on after an entry: `add qword ptr [r13], -8 ; jmp`.
const GO_ON: (usize, [u8; 10]) = (0x3de_82f7, [0x49, 0x83, 0x45, 0, 0xf8, 0xe9, 0x24, 0x13, 0, 0]);
/// The offset of the length in a list.
const LENGTH: usize = 8;
const SLOT: usize = size_of::<u64>();

static TITLE_BASE: AtomicUsize = AtomicUsize::new(0);

fn read<const N: usize>(at: usize) -> Option<[u8; N]> {
    let mut b = [0; N];
    diagnostic_read(at, &mut b).then_some(b)
}

fn word(base: usize, offset: usize) -> Option<usize> {
    Some(usize::from_le_bytes(read(base.checked_add(offset)?)?))
}

fn matches_image(base: usize) -> bool {
    base != 0 && base.checked_add(READ.0).and_then(read) == Some(READ.1) && base.checked_add(GO_ON.0).and_then(read) == Some(GO_ON.1)
}

/// Has such reads answered in the title of `hash` mapped at `base`, before any of it runs; whether it does.
pub fn enable_script_list_guard(hash: &str, base: usize) -> bool {
    let known = hash == TITLE_HASH && matches_image(base);
    TITLE_BASE.store(if known { base } else { 0 }, Relaxed);
    known
}

pub(crate) fn recover(fault: &EXCEPTION_RECORD, ctx: &mut CONTEXT) -> bool {
    let base = TITLE_BASE.load(Relaxed);
    if base == 0
        || fault.ExceptionCode != EXCEPTION_ACCESS_VIOLATION
        || fault.ExceptionFlags != 0
        || fault.NumberParameters != 2
        || fault.ExceptionInformation[..2] != [0, LENGTH]
        || ctx.Rax != 0
        || base + READ.0 != ctx.Rip as usize
        || fault.ExceptionAddress as usize != ctx.Rip as usize
        || !matches_image(base)
    {
        return false;
    }
    // The script's stack ends two slots above the list's, which holds the missing list and so already the answer.
    let place = ctx.Rcx as usize;
    if word(ctx.R13 as usize, 0) != place.checked_add(2 * SLOT) || word(place, 0) != Some(0) {
        return false;
    }
    let program = word(ctx.Rsp as usize, 0x50);
    let script = program.and_then(|p| read(p.checked_add(0x10)?)).map_or(0, u32::from_le_bytes);
    let at = program.and_then(|p| (ctx.Rsi as usize).checked_sub(word(p, 0xe8)?)).unwrap_or(0);
    ctx.Rip = (base + GO_ON.0) as u64;
    static SEEN: std::sync::Mutex<Vec<(u32, usize)>> = std::sync::Mutex::new(Vec::new());
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if !seen.contains(&(script, at)) {
        seen.push((script, at));
        tracing::warn!("script {script:#010x}: entry {} read at {at:#x} of a list that is not there, answered 0 (LARP_SCRIPT_GUARD)", ctx.Rdx as u32);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_of_a_missing_list_is_nought_and_nothing_else_is_touched() {
        let gap = GO_ON.0 - READ.0;
        let mut image = vec![0u8; gap + GO_ON.1.len()];
        image[..READ.1.len()].copy_from_slice(&READ.1);
        image[gap..].copy_from_slice(&GO_ON.1);
        let image = std::hint::black_box(image);
        let base = image.as_ptr() as usize - READ.0;
        assert!(!enable_script_list_guard("other image", base) && !enable_script_list_guard(TITLE_HASH, 0));

        let stack = [7usize, 0, 3, 9];
        let top = [stack[3..].as_ptr() as usize];
        let mut program = [0usize; 30];
        program[0x10 / SLOT] = 0x1234_5678;
        let mut rsp = [0usize; 12];
        rsp[0x50 / SLOT] = program.as_ptr() as usize;
        std::hint::black_box((&stack, &program, &rsp));
        // SAFETY: plain numbers, pointers and byte arrays.
        let (mut ctx, mut fault): (CONTEXT, EXCEPTION_RECORD) = unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
        ctx.Rip = (base + READ.0) as u64;
        ctx.Rsp = rsp.as_ptr() as u64;
        ctx.R13 = top.as_ptr() as u64;
        ctx.Rcx = stack[1..].as_ptr() as u64;
        ctx.Rdx = 3;
        fault.ExceptionCode = EXCEPTION_ACCESS_VIOLATION;
        fault.ExceptionAddress = ctx.Rip as *mut _;
        fault.NumberParameters = 2;
        fault.ExceptionInformation[1] = LENGTH;

        assert!(!recover(&fault, &mut ctx), "not turned on");
        assert!(enable_script_list_guard(TITLE_HASH, base));
        fault.ExceptionInformation[1] = 0;
        assert!(!recover(&fault, &mut ctx), "another place is read");
        fault.ExceptionInformation[1] = LENGTH;
        fault.ExceptionFlags = 1;
        assert!(!recover(&fault, &mut ctx), "it cannot go on");
        fault.ExceptionFlags = 0;
        ctx.Rax = 8;
        assert!(!recover(&fault, &mut ctx), "there is a list");
        ctx.Rax = 0;
        ctx.Rcx -= SLOT as u64;
        assert!(!recover(&fault, &mut ctx), "another slot");
        ctx.Rcx += SLOT as u64;
        assert_eq!(ctx.Rip as usize, base + READ.0);

        assert!(recover(&fault, &mut ctx));
        assert_eq!((ctx.Rip as usize, stack), (base + GO_ON.0, [7, 0, 3, 9]));
        assert!(!enable_script_list_guard(TITLE_HASH, 0));
    }
}
