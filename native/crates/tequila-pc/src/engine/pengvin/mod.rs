//! Faults of the engine that PengVIn (GPL-3.0-or-later, 868b0c8) found and fixed for the same build of the game, taken over with its files: what
//! each one does is said at its start. Here is only what puts them in. Every one is on by default and has a switch of its own (`0`: the engine's
//! own way); each compares all it relies on before it writes, and goes in whole or not at all.
use larp_loader::DetourError;

mod aim_margin;
mod async_job_pool;
mod ccd_pair_lookup;
mod cull_area;
mod early_upload;
mod entity_components;
mod event_pool;
mod interior_bounds;
mod leg_ik_bound;
mod page_transitions;
mod photo_flash;
mod scene_pool;
mod script_shutdown_gc;
mod secmo_colliders;
mod skeleton_bone_lookup;
mod task_delete_sync;
mod underwater_glass;
mod vehicle_lod_distances;
mod world_clear_sync;

/// # Safety
/// The program of [`super::image::BUILD`] is mapped at `base` for good, and nothing of it runs yet.
pub(super) unsafe fn install(build: &str, base: usize) {
    if build != super::image::BUILD {
        return;
    }
    let (on, size) = (super::enabled, super::image::BYTES);
    // SAFETY: by contract.
    unsafe {
        // What one sees.
        if on("LARP_AIM_MARGIN") {
            aim_margin::install(base);
        }
        if on("LARP_CULL_AREA") {
            cull_area::apply(base, size);
        }
        if on("LARP_UNDERWATER_GLASS") {
            underwater_glass::apply(base, size);
        }
        if on("LARP_PHOTO_FLASH") {
            photo_flash::apply(base, size);
        }
        // What ends the game.
        if on("LARP_ASYNC_JOB_POOL") {
            async_job_pool::install(base, size);
        }
        if on("LARP_EVENT_POOL") {
            event_pool::install(base, size);
        }
        if on("LARP_VEHICLE_LOD_LIST") {
            vehicle_lod_distances::install(base, size);
        }
        if on("LARP_TASK_DELETE_SYNC") {
            task_delete_sync::install(base, size);
        }
        if on("LARP_WORLD_CLEAR_SYNC") {
            world_clear_sync::install(base, size);
        }
        if on("LARP_SCENE_QUEUE") {
            scene_pool::apply(base, size);
        }
        if on("LARP_LEG_IK_BOUND") {
            leg_ik_bound::install(base, size);
        }
        if on("LARP_SECMO_COLLIDERS") {
            secmo_colliders::install(base, size);
        }
        if on("LARP_CCD_PAIRS") {
            ccd_pair_lookup::install(base, size);
        }
        if on("LARP_BONE_LOOKUP") {
            skeleton_bone_lookup::install(base, size);
        }
        if on("LARP_INTERIOR_BOUNDS") {
            interior_bounds::install(base, size);
        }
        if on("LARP_EARLY_UPLOAD") {
            early_upload::install(base, size);
        }
        if on("LARP_SCRIPT_SHUTDOWN") {
            script_shutdown_gc::install(base, size);
        }
        if on("LARP_ENTITY_COMPONENTS") {
            entity_components::install(base, size);
        }
        if on("LARP_PAGE_TRANSITIONS") {
            page_transitions::install(base, size);
        }
    }
}

/// Code of the title's that must be as it was shipped.
struct Site {
    at: usize,
    what: &'static str,
    bytes: &'static [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Patched {
    Done,
    Differs,
}

/// # Safety
/// The image of `size` bytes is mapped at `base`.
unsafe fn matches(base: usize, size: usize, site: &Site) -> Patched {
    if site.at + site.bytes.len() <= size && super::image::matches(base, site.at, site.bytes) { Patched::Done } else { Patched::Differs }
}

mod near {
    /// `jmp [rip+0]`, followed by the address.
    pub fn absolute_jump(to: usize) -> [u8; 14] {
        let mut jump = [0; 14];
        jump[..2].copy_from_slice(&[0xff, 0x25]);
        jump[6..].copy_from_slice(&to.to_le_bytes());
        jump
    }
}

mod detour {
    pub use larp_loader::{DetourError, call_site, call_stub, jump_stub, patch};

    /// Puts `original` back at `target`, whatever is there now.
    ///
    /// # Safety
    /// `target` is mapped code of as many bytes, which nothing runs meanwhile.
    pub unsafe fn restore_bytes(target: usize, original: &[u8]) -> Result<(), DetourError> {
        // SAFETY: by contract.
        unsafe {
            let now = std::slice::from_raw_parts(target as *const u8, original.len()).to_vec();
            patch(target, &now, original)
        }
    }
}

/// One of several changes that only make sense together ([`change_all`]).
enum Change<'a> {
    /// `with` in place of the function whose whole code is `old`, for good.
    Function { at: usize, old: &'a [u8], with: usize },
    /// `with` in place of what this one call names.
    Call { at: usize, old: [u8; 5], with: usize },
    /// A call of `stub` over the instructions `old`.
    CallStub { at: usize, old: &'a [u8], stub: &'a [u8] },
    Bytes { at: usize, old: &'a [u8], new: &'a [u8] },
}

impl Change<'_> {
    /// Where it goes, and what is there now.
    fn place(&self) -> (usize, &[u8]) {
        match self {
            Change::Function { at, old, .. } | Change::CallStub { at, old, .. } | Change::Bytes { at, old, .. } => (*at, old),
            Change::Call { at, old, .. } => (*at, old),
        }
    }

    /// # Safety
    /// As [`change_all`].
    unsafe fn make(&self) -> Result<(), DetourError> {
        // SAFETY: by contract.
        unsafe {
            match *self {
                // (Only the jump's own bytes and a few traps are written; the rest of the function has no way in any more.)
                Change::Function { at, old, with } => larp_loader::replace(at, &old[..old.len().min(16)], with),
                Change::Call { at, ref old, with } => larp_loader::call_site(at, old, with),
                Change::CallStub { at, old, stub } => larp_loader::call_stub(at, old, stub),
                Change::Bytes { at, old, new } => larp_loader::patch(at, old, new),
            }
        }
    }
}

/// Makes all of `changes`, or none of them: all their bytes are compared before the first is written, and if one cannot be written those before it
/// are taken back.
///
/// # Safety
/// Every place is mapped code that nothing runs meanwhile and no two of them overlap; each function, stub and new code may stand where it goes.
unsafe fn change_all(changes: &[Change]) -> Result<(), DetourError> {
    for (at, old) in changes.iter().map(Change::place) {
        // SAFETY: by contract.
        if unsafe { std::slice::from_raw_parts(at as *const u8, old.len()) } != old {
            return Err(DetourError::OtherCode(at));
        }
    }
    for (n, change) in changes.iter().enumerate() {
        // SAFETY: by contract.
        if let Err(error) = unsafe { change.make() } {
            for (at, old) in changes[..n].iter().rev().map(Change::place) {
                // SAFETY: a place this has just changed.
                let _ = unsafe { detour::restore_bytes(at, old) };
            }
            return Err(error);
        }
    }
    Ok(())
}

/// Memory of a test's own that holds `code` and can run it, for good.
#[cfg(test)]
fn exec(code: &[u8]) -> *const u8 {
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};
    // SAFETY: new memory, as long as the code.
    unsafe {
        let at = VirtualAlloc(std::ptr::null(), code.len(), MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE).cast::<u8>();
        assert!(!at.is_null());
        std::ptr::copy_nonoverlapping(code.as_ptr(), at, code.len());
        at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "system" fn seven() -> u32 {
        7
    }

    #[test]
    fn a_group_goes_in_whole_or_not_at_all() {
        // Two functions `mov eax, 1; ret` and `mov eax, 2; ret`, a page of traps between them.
        let mut code = vec![0xCC; 0x1010];
        code[..6].copy_from_slice(&[0xB8, 1, 0, 0, 0, 0xC3]);
        code[0x1000..0x1006].copy_from_slice(&[0xB8, 2, 0, 0, 0, 0xC3]);
        let at = exec(&code) as usize;
        // SAFETY: the two functions above, or what stands in their place.
        let run = |at: usize| unsafe { std::mem::transmute::<usize, extern "system" fn() -> u32>(at)() };
        let first = Change::Function { at, old: &[0xB8, 1, 0, 0, 0, 0xC3], with: seven as *const () as usize };
        let other = Change::Bytes { at: at + 0x1000, old: &[0xB8, 9], new: &[0xB8, 3] };
        // One whose bytes are others: nothing is written.
        // SAFETY: this test's own code.
        assert!(matches!(unsafe { change_all(&[first, other]) }, Err(DetourError::OtherCode(_))));
        assert_eq!((run(at), run(at + 0x1000)), (1, 2));
        // One that is refused only when its turn comes: the first is taken back.
        let first = Change::Function { at, old: &[0xB8, 1, 0, 0, 0, 0xC3], with: seven as *const () as usize };
        let other = Change::Bytes { at: at + 0x1000, old: &[0xB8, 2], new: &[0xB8] };
        // SAFETY: as above.
        assert!(matches!(unsafe { change_all(&[first, other]) }, Err(DetourError::Length(1))));
        assert_eq!((run(at), run(at + 0x1000)), (1, 2));
        let first = Change::Function { at, old: &[0xB8, 1, 0, 0, 0, 0xC3], with: seven as *const () as usize };
        let other = Change::Bytes { at: at + 0x1000, old: &[0xB8, 2], new: &[0xB8, 3] };
        // SAFETY: as above.
        unsafe { change_all(&[first, other]) }.unwrap();
        assert_eq!((run(at), run(at + 0x1000)), (7, 3));
    }
}
