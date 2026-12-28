//! From PengVIn 868b0c8 (`crates/pengvin-game/src/x3d_fixes.rs`, there after `mythical-larp` and `VIne-xmem`), GPL-3.0-or-later; what changed is
//! how it is put in.
//!
//! While the game starts, its loading screen can upload the numbers all shaders share (`+0x4e3_10f0`) before the memory they are put into is made:
//! two tasks of the start run in no fixed order. The title then stops itself at `+0x3_1f50`. Until that memory is there such an upload is left out,
//! as the title does by itself when nothing has changed.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

/// `push r14; push rsi; push rdi; push rbp; push rbx; sub rsp, 0x70`.
const UPLOAD_RVA: usize = 0x4E3_10F0;
const UPLOAD_PROLOGUE: [u8; 10] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x70];
/// Ring pool 1 backing base pointer (`.data`/BSS, stored by `0x140cc8616`).
const RING1_BASE_RVA: usize = 0x77A_E318;
/// Ring pool 1 packed `(head, tail)` state (`.data`/BSS, stored by the `vmovdqa` at
/// `0x140cc8570` covering `0x1477ae340..0x1477ae360`, before `ring1_base`).
const RING1_STATE_RVA: usize = 0x77A_E348;

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static RING1_BASE: AtomicUsize = AtomicUsize::new(0);
static RING1_STATE: AtomicUsize = AtomicUsize::new(0);
static READY: AtomicBool = AtomicBool::new(false);
static SKIPPED: AtomicU64 = AtomicU64::new(0);

/// `true` when the call would allocate from ring pool 1 before it is fully initialized.
#[inline]
fn should_skip(table: u64, buf: u64, ring1_base: u64, ring1_state: u64) -> bool {
    table != 0 && buf == 0 && (ring1_base == 0 || ring1_state == 0)
}

extern "system" fn guarded(ctx: u64, table: u64, buf: u64) -> u64 {
    // SAFETY: `detour` stores the relocated trampoline with Release ordering before patching.
    let original: extern "system" fn(u64, u64, u64) -> u64 =
        unsafe { std::mem::transmute(ORIGINAL.load(Ordering::Acquire)) };
    if table == 0 || buf != 0 || READY.load(Ordering::Acquire) {
        return original(ctx, table, buf);
    }
    let base_addr = RING1_BASE.load(Ordering::Relaxed);
    let state_addr = RING1_STATE.load(Ordering::Relaxed);
    // SAFETY: 8-byte-aligned globals inside the mapped image (bounds checked at install).
    // `ring1_state` is written before `ring1_base`, so reading `ring1_base` first and then
    // fencing ensures pool 1 is fully initialized before latching `READY`.
    let ring1_base = unsafe { (base_addr as *const u64).read_volatile() };
    std::sync::atomic::fence(Ordering::Acquire);
    let ring1_state = unsafe { (state_addr as *const u64).read_volatile() };
    if should_skip(table, buf, ring1_base, ring1_state) {
        let skipped = SKIPPED.fetch_add(1, Ordering::Relaxed) + 1;
        if skipped.is_power_of_two() {
            tracing::info!(
                skipped,
                ring1_base = format_args!("{ring1_base:#x}"),
                ring1_state = format_args!("{ring1_state:#x}"),
                "global cbuf upload guard: skipped early upload before ring pool 1 init"
            );
        }
        return 0;
    }
    READY.store(true, Ordering::Release);
    original(ctx, table, buf)
}

/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its code yet.
pub(super) unsafe fn install(base: usize, size: usize) {
    let in_image = |rva: usize, len: usize| rva.checked_add(len).is_some_and(|end| end <= size);
    if !in_image(UPLOAD_RVA, UPLOAD_PROLOGUE.len())
        || !in_image(RING1_BASE_RVA, 8)
        || !in_image(RING1_STATE_RVA, 8)
    {
        tracing::warn!(
            rva = format_args!("{UPLOAD_RVA:#x}"),
            image_size = format_args!("{size:#x}"),
            "global cbuf upload guard: not placed, RVA outside image"
        );
        return;
    }
    let target = base + UPLOAD_RVA;
    // SAFETY: bounds checked above; caller guarantees mapped image.
    let found = unsafe { std::slice::from_raw_parts(target as *const u8, UPLOAD_PROLOGUE.len()) };
    if found != UPLOAD_PROLOGUE {
        tracing::warn!(
            rva = format_args!("{UPLOAD_RVA:#x}"),
            "global cbuf upload guard: not placed, prologue bytes differ"
        );
        return;
    }
    RING1_BASE.store(base + RING1_BASE_RVA, Ordering::Relaxed);
    RING1_STATE.store(base + RING1_STATE_RVA, Ordering::Relaxed);
    READY.store(false, Ordering::Relaxed);
    // SAFETY: exact 10-byte position-independent prologue verified above; title not running yet.
    match unsafe {
        larp_loader::detour(
            target,
            &UPLOAD_PROLOGUE,
            &[],
            guarded as *const () as usize,
            &ORIGINAL,
        )
    } {
        Ok(()) => tracing::info!(
            rva = format_args!("{UPLOAD_RVA:#x}"),
            "global cbuf upload guard: placed"
        ),
        Err(e) => tracing::warn!(
            rva = format_args!("{UPLOAD_RVA:#x}"),
            error = %e,
            "global cbuf upload guard: not placed"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_would_need_the_missing_memory_is_left_out() {
        assert!(should_skip(1, 0, 0, 1) && should_skip(1, 0, 1, 0) && should_skip(1, 0, 0, 0));
        assert!(!should_skip(1, 0, 1, 1) && !should_skip(0, 0, 0, 0) && !should_skip(1, 1, 0, 0));
    }
}
