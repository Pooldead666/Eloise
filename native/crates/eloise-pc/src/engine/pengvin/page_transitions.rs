//! From PengVIn 868b0c8 (`crates/pengvin-game/src/page_transitions.rs`), GPL-3.0-or-later.
//!
//! A page of the game's menus plays an animation when it comes in and when it goes out, and first stops the one it played last, at the animations of
//! the screen it was on then. A page that has moved to another screen since may name animations that are gone, and the game ends there. Such a page
//! forgets its last animation instead: there is nothing left to stop.
use std::sync::atomic::{AtomicUsize, Ordering};

use super::Site;
use super::detour;

const PLAY: Site = Site {
    at: 0x2a2_ecf0,
    what: "a page container's transition",
    bytes: &[
        0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x38, 0x48, 0x89, 0xcb, 0x48, 0x89, 0xd1, 0x44, 0x89, 0xc7, 0x48,
        0x89, 0xd6, 0xe8, 0x42, 0x3f, 0xad, 0xfe, 0x48, 0x8b, 0x8b, 0x08, 0x03, 0x00, 0x00, 0xe8, 0x26, 0xd3, 0xff, 0xff, 0x48, 0x85, 0xc0, 0x0f,
        0x84, 0x94, 0x00, 0x00, 0x00, 0x8b, 0x8b, 0xd8, 0x02, 0x00, 0x00, 0x48, 0x8b, 0x93, 0xe0, 0x02, 0x00, 0x00, 0x49, 0x89, 0xc7, 0x4c, 0x8d,
        0xb3, 0xd8, 0x02, 0x00, 0x00, 0xe8, 0x61, 0x91, 0xb6, 0xfd, 0x84, 0xc0, 0x74, 0x08, 0x4c, 0x89, 0xf1, 0xe8, 0x75, 0x59, 0x00, 0xff,
    ],
};
const ENTERS: Site = Site {
    at: 0x2a2_e99a,
    what: "a page container's call for the page that comes in",
    bytes: &[0xe8, 0x51, 0x03, 0x00, 0x00],
};
const LEAVES: Site = Site {
    at: 0x2a2_ebee,
    what: "a page container's call for the page that goes out",
    bytes: &[0xe8, 0xfd, 0x00, 0x00, 0x00],
};
const WIDGET_OF: Site = Site {
    at: 0x2a2_c040,
    what: "the widget a reference names",
    bytes: &[0x48, 0x85, 0xc9, 0x74, 0x09, 0x48, 0x8b, 0x49, 0x08, 0xe9, 0x12, 0x53, 0xb6, 0xfd, 0x31, 0xc0, 0xc3],
};
const ANIMATIONS_OF: Site = Site {
    at: 0x1a3_47f0,
    what: "the animations of a widget's screen",
    bytes: &[0x48, 0x83, 0xec, 0x28, 0xe8, 0x77, 0x77, 0xd3, 0xfe, 0x48, 0x89, 0xc1, 0x48, 0x83, 0xc4, 0x28, 0xe9, 0x6b, 0x8c, 0x8d, 0x03],
};

/// In a page container: the animation it played last, and the reference to the widget it animates.
const PLAYING: usize = 0x2d8;
const ANIMATED: usize = 0x308;

#[derive(Debug, PartialEq, Eq)]
#[repr(C)]
struct Playing {
    id: u32,
    animations: usize,
}

/// What the title has there while nothing plays.
const NOTHING: Playing = Playing { id: u32::MAX, animations: 0 };

type Play = unsafe extern "system" fn(usize, usize, u32);
type Lookup = unsafe extern "system" fn(usize) -> usize;

static BASE: AtomicUsize = AtomicUsize::new(0);

/// `playing` belongs to a screen other than the one of `now`.
fn moved(playing: &Playing, now: impl FnOnce() -> usize) -> bool {
    playing.animations != 0 && playing.animations != now()
}

unsafe extern "system" fn play(container: usize, started: usize, name: u32) {
    let base = BASE.load(Ordering::Acquire);
    // SAFETY: functions of the title with these signatures, whose code was compared, and the fields its own reads next, on the same thread.
    unsafe {
        let widget_of = std::mem::transmute::<usize, Lookup>(base + WIDGET_OF.at);
        let animations_of = std::mem::transmute::<usize, Lookup>(base + ANIMATIONS_OF.at);
        let original = std::mem::transmute::<usize, Play>(base + PLAY.at);
        let animated = widget_of(((container + ANIMATED) as *const usize).read());
        let playing = (container + PLAYING) as *mut Playing;
        if animated != 0 && moved(&*playing, || animations_of(animated)) {
            playing.write(NOTHING);
            tracing::info!("page transitions: a page moved to another screen, its last animation is forgotten");
        }
        original(container, started, name);
    }
}

/// # Safety
/// The image of `size` bytes is mapped at `base` for good, and nothing of it runs yet.
pub(super) unsafe fn install(base: usize, size: usize) {
    for site in [&PLAY, &ENTERS, &LEAVES, &WIDGET_OF, &ANIMATIONS_OF] {
        // SAFETY: by contract.
        if unsafe { super::matches(base, size, site) } != super::Patched::Done {
            tracing::warn!(what = site.what, "page transitions: the title's bytes are not the ones expected (another build?)");
            return;
        }
    }
    BASE.store(base, Ordering::Release);
    for call in [&ENTERS, &LEAVES] {
        let bytes = call.bytes.first_chunk().expect("a call is five bytes");
        // SAFETY: a call to [`PLAY`], whose signature `play` has, by contract before any of it runs.
        match unsafe { detour::call_site(base + call.at, bytes, play as *const () as usize) } {
            Ok(()) => tracing::info!(what = call.what, "page transitions: a page that moved is looked for"),
            Err(error) => tracing::warn!(%error, what = call.what, "page transitions: a page that moved between screens can end the title"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_calls_are_to_the_transition() {
        for call in [&ENTERS, &LEAVES] {
            let to = i32::from_le_bytes(call.bytes[1..5].try_into().unwrap());
            assert_eq!((call.at + 5) as i64 + i64::from(to), PLAY.at as i64, "{}", call.what);
        }
        assert_eq!(std::mem::offset_of!(Playing, animations), 8);
    }

    #[test]
    fn only_a_page_of_another_screen_forgets_its_animation() {
        // Nothing plays: nobody is asked.
        assert!(!moved(&NOTHING, || unreachable!()));
        assert!(!moved(&Playing { id: 3, animations: 0x1000 }, || 0x1000));
        assert!(moved(&Playing { id: 3, animations: 0x1000 }, || 0x2000));
        assert!(moved(&Playing { id: 3, animations: 0x1000 }, || 0));
    }
}
