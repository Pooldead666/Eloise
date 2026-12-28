//! From PengVIn 868b0c8 (`crates/pengvin-game/src/photo_flash.rs`), GPL-3.0-or-later; what changed is how it is put in.
//!
//! The phone camera's photo is copied once its shutter flash has faded, at any frame rate.
//!
//! R2 lays a white flash over the camera's image (+0x28ed280, drawn from the render pass at
//! +0x17bd7f0 with the flash's colour at +0x10fe0 of that pass's state, its alpha at +0x10fec).
//! The flash's alpha starts at 0.5 and fades in time, over about 200 ms. The photo is copied from
//! that same image by +0x28c04d0, called right after the flash is drawn, once the photo's state
//! (+0x78d545c) reaches 2: a count of frames from the press, not of time (about 8). At 30 fps
//! the flash is gone by then; at 50 fps its alpha is still near 0.13 and every photo keeps a
//! white veil (its blacks near 33 of 255).
//!
//! The call to the copy now waits while the alpha this frame drew is above [`FADED`]. The state
//! stays at 2 meanwhile (only the copy moves it on, through +0x2627820), so the copy runs on the
//! first frame the flash is gone, as on the console. A frame with no photo asked calls the copy
//! only to step the encoder's own frame waits (+0x2627890), which a few frames later loses
//! nothing. Past [`MOST_FRAMES`] held in a row the copy runs anyway.

use std::sync::atomic::AtomicU32;

use super::{Patched, Site, detour, matches, near};

/// In +0x17bd7f0, the load of the flash colour (RGBA f32, alpha at `+0x10fec`) from `rdi`.
const FLASH_LOAD: Site = Site {
    at: 0x17c1aa2,
    what: "the shutter flash's colour load",
    bytes: &[0xc5, 0xf8, 0x28, 0x87, 0xe0, 0x0f, 0x01, 0x00], // vmovaps xmm0, [rdi + 0x10fe0]
};
/// In +0x17bd7f0 (its pass state in rdi from its start), the call of the photo's copy.
const COPY_CALL: Site = Site {
    at: 0x17c1b25,
    what: "the phone photo's copy, right after the shutter flash",
    bytes: &[0xe8, 0xa6, 0xe9, 0x0f, 0x01], // call +0x28c04d0
};
const COPY: usize = 0x28c04d0;
/// The flash's alpha in the pass state, as +0x17c1aa2 hands it to the flash's draw.
const FLASH_ALPHA: i32 = 0x10fec;
/// 0.004 (about one level of 255).
const FADED: f32 = 0.004;
const MOST_FRAMES: u32 = 45;

static HELD_FRAMES: AtomicU32 = AtomicU32::new(0);

/// What the call runs in the copy's place: back at once while the flash is still there, else on to the copy at `target`.
fn stub(target: usize, held: *mut u32) -> Vec<u8> {
    let held = (held as usize).to_le_bytes();
    let mut code = Vec::with_capacity(64);
    code.extend([0x8b, 0x87]); // mov eax, [rdi + FLASH_ALPHA]
    code.extend(FLASH_ALPHA.to_le_bytes());
    code.push(0x3d); // cmp eax, FADED (an alpha of 0 or more compares as its bits)
    code.extend(FADED.to_bits().to_le_bytes());
    code.extend([0x7e, 0x15]); // jle faded
    code.extend([0x48, 0xb8]); // mov rax, &HELD_FRAMES
    code.extend(held);
    code.extend([0xff, 0x00]); // inc dword [rax]
    code.extend([0x81, 0x38]); // cmp dword [rax], MOST_FRAMES
    code.extend(MOST_FRAMES.to_le_bytes());
    code.extend([0x73, 0x01]); // jae faded
    code.push(0xc3); // ret: the copy waits
    // faded:
    code.extend([0x48, 0xb8]); // mov rax, &HELD_FRAMES
    code.extend(held);
    code.extend([0xc7, 0x00, 0, 0, 0, 0]); // mov dword [rax], 0
    code.extend(near::absolute_jump(target));
    code
}

/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its code yet.
pub(super) unsafe fn apply(base: usize, size: usize) {
    for site in [&FLASH_LOAD, &COPY_CALL] {
        // SAFETY: by contract.
        if unsafe { matches(base, size, site) } != Patched::Done {
            tracing::warn!(site = format_args!("{:#x}", site.at), what = site.what, "photo flash: left as it is, the title's bytes there are others");
            return;
        }
    }
    // SAFETY: a call whose bytes were compared above; the stub reads the pass state, which rdi holds there, changes only rax, and returns for the
    // call or goes on to the function the call names.
    match unsafe { detour::call_stub(base + COPY_CALL.at, COPY_CALL.bytes, &stub(base + COPY, HELD_FRAMES.as_ptr())) } {
        Ok(()) => tracing::info!("photo flash: the phone's photo is taken once the flash has faded"),
        Err(error) => tracing::warn!(%error, "photo flash: left as it is"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "system" fn copied() -> u32 {
        7
    }

    /// The stub with a pass state of the test's own in rdi, as the title's pass has it.
    fn run(stub: *const u8, alpha: f32) -> u32 {
        let mut state = vec![0u8; FLASH_ALPHA as usize + 4];
        state[FLASH_ALPHA as usize..].copy_from_slice(&alpha.to_le_bytes());
        let answer: u32;
        // SAFETY: the stub reads the state and calls nothing but `copied`; every register the convention lets go is named.
        unsafe {
            std::arch::asm!(
                "sub rsp, 32", "call {stub}", "add rsp, 32",
                stub = in(reg) stub, in("rdi") state.as_ptr(), lateout("eax") answer,
                clobber_abi("system")
            );
        }
        answer
    }

    #[test]
    fn the_copy_waits_for_the_flash_but_not_for_ever() {
        let mut held = 0u32;
        let code = super::super::exec(&stub(copied as *const () as usize, &raw mut held));
        // SAFETY: the count the stub writes.
        let count = || unsafe { std::ptr::read_volatile(&raw const held) };
        assert_eq!((run(code, 0.0), count()), (7, 0), "no flash: the copy at once");
        for n in 1..MOST_FRAMES {
            assert_ne!(run(code, 0.13), 7);
            assert_eq!(count(), n);
        }
        assert_eq!((run(code, 0.13), count()), (7, 0), "held long enough");
        assert_ne!(run(code, 0.5), 7);
        assert_eq!((run(code, 0.003), count()), (7, 0), "faded");
    }
}
