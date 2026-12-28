//! From PengVIn 868b0c8 (`crates/pengvin-game/src/entity_components.rs`), GPL-3.0-or-later.
//!
//! Three places of the title ask for a part of a person or a thing of the world and read from it at once, though it may have none: it is only half
//! made, or half gone. The game ends there. A part that is not there now counts as inactive, a person without one does not writhe on the ground, and
//! what has nothing to take its opacity from has its own (which is the title's own way for whatever takes none).
use super::Site;
use super::detour;
use super::near::absolute_jump;

const INACTIVE: Site = Site {
    at: 0x69_af23,
    what: "an entity's inactive component test",
    // test byte [rax + 20h], 1; sete al
    bytes: &[0xf6, 0x40, 0x20, 1, 0x0f, 0x94, 0xc0],
};
const WRITHE: Site = Site {
    at: 0x44f_41a4,
    what: "a ped's writhing state",
    // mov al, [rax + 0E5Dh]; and al, 40h; shr al, 6
    bytes: &[0x8a, 0x80, 0x5d, 0x0e, 0, 0, 0x24, 0x40, 0xc0, 0xe8, 6],
};
/// What a test reads through `rax`, in bytes: without a component only what follows it runs, with `rax` nought and the flags saying so.
const READS: [(&Site, u8); 2] = [(&INACTIVE, 4), (&WRITHE, 6)];

const INHERIT: Site = Site {
    at: 0x8_f25b,
    what: "an entity's source for inherited opacity",
    // test r15b, r15b; lea r13, [rdi + 0C4h]; cmove r12, rbx; mov rax, [r12 + 28h]
    bytes: &[0x45, 0x84, 0xff, 0x4c, 0x8d, 0xaf, 0xc4, 0, 0, 0, 0x4c, 0x0f, 0x44, 0xe3, 0x49, 0x8b, 0x44, 0x24, 0x28],
};
const LOCAL: Site = Site {
    at: 0x8_f2cd,
    what: "an entity's update without inherited opacity",
    // test rsi, rsi; je +0ECh
    bytes: &[0x48, 0x85, 0xf6, 0x0f, 0x84, 0xec, 0, 0, 0],
};

fn component_test(site: &Site, read: u8) -> Vec<u8> {
    // test rax, rax; je past the read
    let mut code = vec![0x48, 0x85, 0xc0, 0x74, read];
    code.extend(site.bytes);
    code.push(0xc3);
    code
}

fn opacity(base: usize) -> Vec<u8> {
    let (test, rest) = INHERIT.bytes.split_at(3);
    // (The other way still needs r13 as it is.)
    let (destination, source) = rest.split_at(7);
    let local = absolute_jump(base + LOCAL.at);
    let mut code = test.to_vec();
    code.extend(source);
    // test rax, rax; jne past the jump
    code.extend([0x48, 0x85, 0xc0, 0x75, local.len() as u8]);
    code.extend(local);
    code.extend(destination);
    code.extend(absolute_jump(base + INHERIT.at + INHERIT.bytes.len()));
    code
}

/// # Safety
/// The image of `size` bytes is mapped at `base` for good, and nothing of it runs yet.
pub(super) unsafe fn install(base: usize, size: usize) {
    // SAFETY: by contract. The two stubs change what the title's own instructions there change, and nothing else; the third goes on in the same
    // function, with every register the title has there.
    unsafe {
        for (site, read) in READS {
            if super::matches(base, size, site) != super::Patched::Done {
                tracing::warn!(what = site.what, "entity components: the title's instructions were not recognized");
                continue;
            }
            match detour::call_stub(base + site.at, site.bytes, &component_test(site, read)) {
                Ok(()) => tracing::info!(what = site.what, "entity components: a missing one is looked for"),
                Err(error) => tracing::warn!(%error, what = site.what, "entity components: could not check for a missing component"),
            }
        }
        for site in [&INHERIT, &LOCAL] {
            if super::matches(base, size, site) != super::Patched::Done {
                tracing::warn!(what = site.what, "entity components: the title's instructions were not recognized");
                return;
            }
        }
        match detour::jump_stub(base + INHERIT.at, INHERIT.bytes, &opacity(base)) {
            Ok(()) => tracing::info!(what = INHERIT.what, "entity components: a missing one is looked for"),
            Err(error) => tracing::warn!(%error, "entity components: could not check for a missing opacity source"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Code of a test's own, which may run.
    fn runnable(code: &[u8]) -> usize {
        use windows::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};
        // SAFETY: a new page, larger than the code.
        unsafe {
            let page = VirtualAlloc(None, 4096, MEM_RESERVE | MEM_COMMIT, PAGE_EXECUTE_READWRITE) as *mut u8;
            assert!(!page.is_null() && code.len() < 4096);
            page.copy_from_nonoverlapping(code.as_ptr(), code.len());
            page as usize
        }
    }

    /// `test` as a function of the component's address: `mov rax, rcx` before it.
    fn asks(site: &Site, read: u8) -> extern "system" fn(usize) -> u8 {
        let mut code = vec![0x48, 0x89, 0xc8];
        code.extend(component_test(site, read));
        // SAFETY: that code takes one argument and gives back a byte.
        unsafe { std::mem::transmute(runnable(&code)) }
    }

    #[test]
    fn a_missing_component_is_inactive_and_does_not_writhe() {
        let mut component = vec![0u8; 0x1000];
        let at = component.as_ptr() as usize;
        let (inactive, writhes) = (asks(&INACTIVE, READS[0].1), asks(&WRITHE, READS[1].1));
        assert_eq!((inactive(0), writhes(0)), (1, 0));
        // One that is there says it as before.
        assert_eq!((inactive(at), writhes(at)), (1, 0));
        (component[0x20], component[0xe5d]) = (0xff, 0xff);
        assert_eq!((inactive(at), writhes(at)), (0, 1));
        (component[0x20], component[0xe5d]) = (0xfe, 0xbf);
        assert_eq!((inactive(at), writhes(at)), (1, 0));
    }

    #[test]
    fn opacity_goes_the_other_way_only_without_a_source() {
        let code = opacity(0x1_4000_0000);
        let jump = |at: usize| {
            assert_eq!(code[at..at + 6], [0xff, 0x25, 0, 0, 0, 0]);
            u64::from_le_bytes(code[at + 6..at + 14].try_into().unwrap())
        };
        // test, cmove, the source; then the question and the way without one; then the rest of the title's and its next instruction.
        assert_eq!(code[..12], [0x45, 0x84, 0xff, 0x4c, 0x0f, 0x44, 0xe3, 0x49, 0x8b, 0x44, 0x24, 0x28]);
        assert_eq!(code[12..17], [0x48, 0x85, 0xc0, 0x75, 14]);
        assert_eq!(jump(17), 0x1_4008_f2cd);
        assert_eq!(code[31..38], INHERIT.bytes[3..10]);
        assert_eq!((jump(38), code.len()), (0x1_4008_f26e, 52));
    }
}
