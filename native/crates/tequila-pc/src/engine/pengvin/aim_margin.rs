//! From PengVIn's proposal `aim_selection` (GPL-3.0-or-later): aiming does not ask for a ring of objects around the scene.
//!
//! When the player starts to aim, the engine adds 80 to the distance up to which it takes objects into the scene, and takes it away again some ten
//! updates later. All that lies in that ring is brought in at once and is gone before it is of any use: the frame that stutters as one aims. Without
//! the one store that sets the margin the distance stays what it is before and after, so the picture one aims at is the same.
//!
//! PengVIn's other half is left out on purpose: it takes away the detail the engine adds in the distance while a sight is zoomed in.
const STORE: usize = 0x3E5_7433;
/// `vmovss [margin], xmm0`.
const STORE_CODE: [u8; 8] = [0xc5, 0xfa, 0x11, 0x05, 0xcd, 0x23, 0xe1, 0x02];

/// # Safety
/// The program is mapped at `base`, and nothing of it runs yet.
pub unsafe fn install(base: usize) {
    // SAFETY: by contract; the bytes are compared.
    match unsafe { super::detour::patch(base + STORE, &STORE_CODE, &[0x90; 8]) } {
        Ok(()) => tracing::info!("aim margin: aiming brings in no ring of objects"),
        Err(error) => tracing::warn!(%error, "aim margin: left to the title"),
    }
}
