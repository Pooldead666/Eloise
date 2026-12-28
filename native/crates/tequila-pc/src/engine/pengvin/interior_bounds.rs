//! From PengVIn 868b0c8 (`crates/pengvin-game/src/x3d_fixes.rs`, there after `mythical-larp` and `VIne-xmem`), GPL-3.0-or-later; what changed is
//! how it is put in.
//!
//! The title goes over the places of the interiors' pool that are taken and reads each one's bounds at `+0x50e_7329`, without asking whether the
//! interior has any yet: one that is only half made has none, and the game ends there. Such a one now has bounds that contain nothing, which the
//! test right behind the call leaves out by itself.

use std::sync::atomic::{AtomicU64, Ordering};

const CALL_RVA: usize = 0x50E_7329;
const CALL_BYTES: [u8; 5] = [0xE8, 0xE2, 0x02, 0x00, 0x00];

/// Verified 41-byte sequence (`+0x50E_7321..+0x50E_734A`):
///   `+0x50e7321`: `mov rcx, [rbx+r13+0x188]`
///   `+0x50e7329`: `call 0x1450e7610` (`lea rax, [rcx+0x70]; ret`)
///   `+0x50e732e`: `vmovaps xmm1, [rax]; vmovaps xmm2, [rax+0x10]`
///   `+0x50e7337`: `vcmpleps xmm0, xmm1, xmm2; vmovmskps eax, xmm0; not al; test al, 7; jne +0x50e73e6`
const CONTEXT_RVA: usize = 0x50E_7321;
const CONTEXT_BYTES: [u8; 41] = [
    0x4A, 0x8B, 0x8C, 0x2B, 0x88, 0x01, 0x00, 0x00, 0xE8, 0xE2, 0x02, 0x00, 0x00, 0xC5, 0xF8,
    0x28, 0x08, 0xC5, 0xF8, 0x28, 0x50, 0x10, 0xC5, 0xF0, 0xC2, 0xC2, 0x02, 0xC5, 0xF8, 0x50,
    0xC0, 0xF6, 0xD0, 0xA8, 0x07, 0x0F, 0x85, 0x9C, 0x00, 0x00, 0x00,
];

const CALLEE_RVA: usize = 0x50E_7610;
const CALLEE_BYTES: [u8; 5] = [0x48, 0x8D, 0x41, 0x70, 0xC3];
const AABB_OFFSET: usize = 0x70;

/// 16-byte aligned inverted AABB (`min > max`) returned when an allocated pool slot has a null
/// `+0x188` pointer; `vcmpleps(min, max)` at `+0x50E_7337` fails all axes and skips the slot.
#[repr(C, align(16))]
struct EmptyAabb {
    min: [f32; 4],
    max: [f32; 4],
}

static EMPTY_AABB: EmptyAabb = EmptyAabb {
    min: [1.0, 1.0, 1.0, 0.0],
    max: [-1.0, -1.0, -1.0, 0.0],
};

static NULL_SKIPPED: AtomicU64 = AtomicU64::new(0);

#[cold]
#[inline(never)]
fn null_fallback() -> usize {
    let skipped = NULL_SKIPPED.fetch_add(1, Ordering::Relaxed) + 1;
    if skipped == 1 || skipped.is_power_of_two() {
        tracing::info!(
            skipped,
            "interior pool AABB: skipped null bounds pointer (title+0x50e7329)"
        );
    }
    (&raw const EMPTY_AABB) as usize
}

extern "system" fn guarded(obj: usize) -> usize {
    if obj != 0 {
        return obj + AABB_OFFSET;
    }
    null_fallback()
}

/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its code yet.
pub(super) unsafe fn install(base: usize, size: usize) {
    let in_image = |rva: usize, len: usize| rva.checked_add(len).is_some_and(|end| end <= size);
    if !in_image(CONTEXT_RVA, CONTEXT_BYTES.len())
        || !in_image(CALLEE_RVA, CALLEE_BYTES.len())
        || !in_image(CALL_RVA, CALL_BYTES.len())
    {
        tracing::warn!(
            rva = format_args!("{CALL_RVA:#x}"),
            image_size = format_args!("{size:#x}"),
            "interior pool AABB guard: not placed, RVA outside image"
        );
        return;
    }
    // SAFETY: bounds checked above; caller guarantees mapped image.
    let (context_ok, callee_ok) = unsafe {
        (
            std::slice::from_raw_parts((base + CONTEXT_RVA) as *const u8, CONTEXT_BYTES.len())
                == CONTEXT_BYTES,
            std::slice::from_raw_parts((base + CALLEE_RVA) as *const u8, CALLEE_BYTES.len())
                == CALLEE_BYTES,
        )
    };
    if !context_ok || !callee_ok {
        tracing::warn!(
            rva = format_args!("{CALL_RVA:#x}"),
            context_ok,
            callee_ok,
            "interior pool AABB guard: bytes differ, skipped"
        );
        return;
    }
    // SAFETY: verified direct 5-byte `call rel32` site; title not running yet.
    match unsafe {
        super::detour::call_site(base + CALL_RVA, &CALL_BYTES, guarded as *const () as usize)
    } {
        Ok(()) => tracing::info!(
            site = format_args!("{CALL_RVA:#x}"),
            "interior pool AABB guard: placed"
        ),
        Err(e) => tracing::warn!(
            site = format_args!("{CALL_RVA:#x}"),
            error = %e,
            "interior pool AABB guard: not placed"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interior_without_bounds_contains_nothing() {
        assert_eq!(guarded(0x1000), 0x1070);
        let at = guarded(0) as *const EmptyAabb;
        // SAFETY: the bounds of this file.
        let (min, max) = unsafe { ((*at).min, (*at).max) };
        assert!((at as usize).is_multiple_of(16) && (0..3).all(|i| min[i] > max[i]));
    }
}
