//! More room for objects of the world. After Darner b20897c7 and bc59b57d (`object_room.rs`, trustno1-coder), GPL-3.0-or-later.
//!
//! What stands around in the world far away is a short entry only. Coming nearer it is made in full, in a pool of 1,500 the engine sets up once at the
//! start. Nobody asks whether a place is free: with none left the engine stops itself, at +0x515566b. A player's game ended so again and again near one
//! place of the map. The pool has twice the places now, for 2.7 MiB more; whoever goes over it reads from the pool itself how many there are, and what
//! the engine keeps beside it for each place is made after that number, too.
//!
//! A second pool ends the same way, at +0x3e425da: 40,000 entries of 16 bytes, one for each thing the engine has by its name while something names it.
//! It has 60,000 now, for 0.3 MiB more. (Places have 16 bits there.)
//!
//! On unless `LARP_OBJECT_ROOM=0`.

/// Where the engine asks its list of pools how many places one has, the call it asks with, and the answer now.
struct Pool {
    at: usize,
    asks: [u8; 5],
    places: u32,
    what: &'static str,
}

const POOLS: [Pool; 2] = [
    // (A handle has 17 bits for the place.)
    Pool { at: 0x05BB_10E0, asks: [0xE8, 0x5B, 0xDE, 0x51, 0xFF], places: 3_000, what: "room for the world's objects" },
    Pool { at: 0x05DC_1020, asks: [0xE8, 0x1B, 0xDF, 0x30, 0xFF], places: 60_000, what: "room for things by name" },
];

/// `mov eax, places`, the answer instead of the question.
const fn says(places: u32) -> [u8; 5] {
    let n = places.to_le_bytes();
    [0xB8, n[0], n[1], n[2], n[3]]
}

/// # Safety
/// The program is mapped at `base` for good and nothing of it runs yet.
pub(super) unsafe fn install(build: &str, base: usize) {
    if build != super::image::BUILD || !super::enabled("LARP_OBJECT_ROOM") {
        return;
    }
    for pool in &POOLS {
        // SAFETY: by contract; the bytes are compared.
        match unsafe { super::change(base, pool.at, &pool.asks, &says(pool.places), pool.what) } {
            Ok(()) => tracing::info!(places = pool.places, "{}", pool.what),
            Err(error) => tracing::warn!("{error}; left as it is"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pools_are_told_their_places() {
        assert_eq!(POOLS.each_ref().map(|p| says(p.places)), [[0xB8, 0xB8, 0x0B, 0, 0], [0xB8, 0x60, 0xEA, 0, 0]]);
        // The last number a place can have, and the one before it, mean none and the end of the free ones.
        assert!(POOLS[0].places < 0x1_FFFE && POOLS[1].places < 0xFFFE);
        // The calls the bytes make go to the engine's look into its list.
        for p in &POOLS {
            let by = i32::from_le_bytes(p.asks[1..].try_into().unwrap());
            assert_eq!((p.at + 5).wrapping_add_signed(by as isize), 0x050C_EF40);
        }
    }
}
