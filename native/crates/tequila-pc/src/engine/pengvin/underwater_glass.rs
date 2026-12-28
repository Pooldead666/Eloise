//! From PengVIn 868b0c8 (`apps/pengvin/src/glass_scene.rs`), GPL-3.0-or-later; what changed is how it is put in.
//!
//! The title draws glass a second time, after its water, when the camera is under water. The
//! set-up of that pass binds the quarter-size copy of the scene the title makes for it, then
//! tests the pass type and binds its black default over the copy. The glass then leaves what is
//! behind it times one minus its alpha: black where the alpha is 1. Nothing else in the
//! title samples that copy.
//!
//! The pass type's test is replaced by one that also reads the set-up's flag asking for the
//! quarter-size copy, which only this pass sets: with it set the copy stays bound.

use super::detour;

/// `mov eax, esi; or eax, 0x20; cmp eax, 0x2B`: whether the pass type is 0xB or 0x2B.
const TEST: (usize, [u8; 8]) = (0x20_5046, [0x89, 0xF0, 0x83, 0xC8, 0x20, 0x83, 0xF8, 0x2B]);
/// `lea eax, [rsi-0xB]; and al, 0xDF; or al, dil`: zero, for the `je` after it, when the pass type
/// in esi is 0xB or 0x2B and the flag in dil is clear. Only al is tested: the set-up's five callers
/// pass 0xB, 0xC, 0xE and 0x2B.
const KEEP: [u8; 8] = [0x8D, 0x46, 0xF5, 0x24, 0xDF, 0x40, 0x08, 0xF8];

/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its code yet.
pub(super) unsafe fn apply(base: usize, size: usize) {
    if TEST.0 + TEST.1.len() > size {
        return;
    }
    // SAFETY: three whole instructions no branch lands inside, whose bytes are compared; `KEEP` is as long, writes only eax as they do and leaves
    // the flags for the `je` after them.
    match unsafe { detour::patch(base + TEST.0, &TEST.1, &KEEP) } {
        Ok(()) => tracing::info!("underwater glass: what is behind it stays visible"),
        Err(error) => tracing::warn!(%error, "underwater glass: left as it is"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `code`, then `sete al; movzx eax, al; ret`, with a pass type in esi and the flag in dil.
    fn zero(code: &[u8], pass: u32, flag: bool) -> bool {
        let mut all = code.to_vec();
        all.extend([0x0F, 0x94, 0xC0, 0x0F, 0xB6, 0xC0, 0xC3]);
        let at = super::super::exec(&all);
        let is: u32;
        // SAFETY: a few instructions that write only eax.
        unsafe { std::arch::asm!("call {at}", at = in(reg) at, in("esi") pass, in("rdi") u64::from(flag), lateout("eax") is) };
        is == 1
    }

    #[test]
    fn only_the_pass_that_asks_for_the_copy_keeps_it() {
        for pass in [0xB, 0xC, 0xE, 0x2B] {
            assert_eq!(zero(&KEEP, pass, false), zero(&TEST.1, pass, false), "{pass:#x} as before");
            assert!(!zero(&KEEP, pass, true), "{pass:#x} with its copy");
        }
        assert!(zero(&TEST.1, 0xB, true), "the title's own test takes the copy away");
    }
}
