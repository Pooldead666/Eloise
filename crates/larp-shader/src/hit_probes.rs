//! The light probes around what a reflected ray hits.
//!
//! The programs that shade a hit (`CS_RaytracingResolve` of each material) take the light around it from the one of
//! eight probes, the corners of its cell, that sees it. They try them in turn, and where none does the hit has no such
//! light: parts of walls and shop fronts across a street turn black in reflections.
//!
//! Such hits go through the probes again here, in up to two more rounds behind the program: the same eight, then the
//! ones a cell farther out (-1 and 2 in place of 0 and 1 along each axis). In both a probe that does not see the hit
//! keeps 1 / 2π of its weight instead of a thousandth, which reaches the least weight the title takes, 0.01, once the
//! surface faces it. The first one that does is taken, as in the title's own round. Hits that found a probe there are
//! as they were.
//!
//! On unless `LARP_HIT_PROBES` is `0`, `off` or `false`.
//!
//! From PengVIn 0.3.3 (868b0c8, `pengvin-shader/src/hit_probes.rs`), GPL-3.0-or-later: the rounds and their numbers
//! are theirs. The programs of this game's `shaders.rpf` end the loop in another form than the ones looked for there
//! (they compare the probe's number with 7, and leave by the lanes that are done), so the search and the way from one
//! round to the next are ours. 720 of the title's 758 loops of this kind have the form looked for, in 516 of its 664
//! programs that shade a hit; the others stay as they are, as do the loops for the light that comes without shadows.
use std::sync::OnceLock;

use crate::HwStage;
use crate::gfx10::{Fields, Instruction, Operand};

/// The least weight a probe is taken at, 0.01.
const LEAST: u32 = 0x3c23_d70a;
/// The weight that a probe keeps for a hit it does not see: 0.001, and 1 / 2π here.
const UNSEEN: u32 = 0x3a83_126f;
const FACED: u32 = 0x3e22_f983;
const LITERAL: u32 = 0xff;
/// How far before the loop its lanes are picked, and how far into it the probe tried before is left out, in instructions.
const BEFORE: usize = 80;
const NEAR: usize = 24;

const S_BRANCH: u32 = 0xbf82_0000;
const S_CBRANCH_SCC1: u32 = 0xbf85_0000;
const S_CBRANCH_EXECZ: u32 = 0xbf88_0000;

/// The loop over the probes: the places of its instructions, in words, and the registers its rounds are begun with.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Loop {
    /// Its first word, and the branch back to it, its last.
    first: usize,
    last: usize,
    /// The mask that leaves out the probe tried ahead of the loop.
    tried: usize,
    /// The literal of the weight that a probe which does not see the hit keeps.
    unseen: usize,
    /// The number of the probe, and the steps of 0 or 1 made of it.
    probe: u32,
    steps: [u32; 3],
    /// The weight, the lanes from before the loop, and those still in it.
    weight: u32,
    all: u32,
    left: u32,
}

/// Where the branch `i` goes, in words.
fn target(i: &Instruction) -> Option<usize> {
    (i.offset / 4 + 1).checked_add_signed(isize::from((i.words[0] & 0xffff) as u16 as i16))
}

/// One of the `s_branch` family at `from`, or nothing if `to` is out of its reach.
fn branch(op: u32, from: usize, to: usize) -> Option<u32> {
    let by = i16::try_from(to as i64 - from as i64 - 1).ok()?;
    Some(op | u32::from(by as u16))
}

fn branches(i: &Instruction) -> bool {
    i.name().is_some_and(|n| n.starts_with("s_branch") || n.starts_with("s_cbranch"))
}

/// The loop that ends with the comparison of a weight with the least one at `list[at]`.
fn probes(list: &[Instruction], at: usize) -> Option<Loop> {
    let Fields::Valu(end) = list[at].fields(false) else { return None };
    if list[at].name() != Some("v_cmp_le_f32") || end.src.first() != Some(&Operand::Literal(LEAST)) {
        return None;
    }
    let Some(&Operand::Vector { reg, dwords: 1 }) = end.src.get(1) else { return None };
    let weight = u32::from(reg);
    // s_cmp_gt_u32 probe, 7
    let &[count] = &list.get(at + 1)?.words[..] else { return None };
    let probe = count & 0x7f;
    if count != 0xbf08_8700 | probe {
        return None;
    }
    let back = (at + 2..list.len().min(at + 10)).find(|&k| branches(&list[k]))?;
    if list[back].words[0] & 0xffff_0000 != S_CBRANCH_SCC1 {
        return None;
    }
    // s_andn2_b32 left, left, exec_lo
    let left = list[back - 1].words[0] & 0x7f;
    if list[back - 1].words[..] != [0x8a00_7e00 | left << 16 | left] {
        return None;
    }
    // s_mov_b32 exec_lo, all
    let all = list.get(back + 1)?.words[0] & 0xff;
    if all >= 0x6a || list[back + 1].words[..] != [0xbefe_0300 | all] {
        return None;
    }
    let first = target(&list[back])?;
    let start = list[..at].iter().rposition(|i| i.offset / 4 == first)?;
    // s_and_b32 exec_lo, lanes, left
    if list[start].words[0] & 0xffff_ff80 != 0x877e_0000 | left << 8 {
        return None;
    }
    // s_mov_b32 all, exec_lo ; v_cmpx_gt_f32 exec_lo, 0.01, weight: only lanes without a probe go in.
    let picks = [0x7c28_00ff | weight << 9, LEAST];
    let picked = (start.saturating_sub(BEFORE)..start).rev().find(|&k| list[k].words[..] == picks)?;
    if picked == 0 || list[picked - 1].words[..] != [0xbe80_037e | all << 16] {
        return None;
    }

    // s_and_saveexec_b32
    let tried = (start..at.min(start + NEAR)).find(|&k| list[k].words[0] & 0xff80_ff00 == 0xbe80_3c00)?;
    let step = |op: u32| list[start..tried].iter().find(|i| i.words[0] & 0xff80_ffff == op | probe).map(|i| i.words[0] >> 16 & 0x7f);
    // s_lshr_b32 by 2, s_bfe_u32 of bit 1, s_and_b32 of bit 0
    let steps = [step(0x9000_8200)?, step(0x9380_ff00)?, step(0x8700_8100)?];
    // v_max_f32 seen, 0.001, seen
    let mut kept = list[tried..at].iter().filter(|i| i.words[0] >> 25 == 0x10 && i.words[0] & 0x1ff == LITERAL && i.words.get(1) == Some(&UNSEEN));
    let unseen = kept.next().filter(|_| kept.next().is_none())?.offset / 4 + 1;
    // Nothing goes in or out but by the two ends, and nothing over the place where the steps are changed.
    let [last, tried] = [back, tried].map(|k| list[k].offset / 4);
    let inside = |i: &Instruction| target(i).is_some_and(|to| to > tried && to <= last) && i.offset / 4 > tried;
    if !list[start..back].iter().filter(|i| branches(i)).all(inside) {
        return None;
    }
    Some(Loop { first, last, tried, unseen, probe, steps, weight, all, left })
}

/// Puts the two rounds behind the program. `None`: they are out of reach, and nothing was changed.
fn again(words: &mut Vec<u32>, l: &Loop) -> Option<()> {
    let mut near = words[l.first..=l.last].to_vec();
    // s_or_saveexec_b32, which leaves none out
    near[l.tried - l.first] += 1 << 8;
    near[l.unseen - l.first] = FACED;
    let mut far = near.clone();
    // s_mul_i32 by 3 and s_add_i32 of -1, which make the steps -1 and 2
    let wide = l.steps.into_iter().flat_map(|to| [0x9300_8300 | to << 16 | to, 0x8100_c100 | to << 16 | to]);
    far.splice(l.tried - l.first..l.tried - l.first, wide);

    let (start, on) = (words.len(), l.last + 1);
    // The title's round goes on as long as it did.
    let mut more = vec![branch(S_CBRANCH_SCC1, start, l.first)?];
    for mut round in [near, far] {
        // Those that still have none.
        more.extend([0xbefe_0300 | l.all, 0x7c28_00ff | l.weight << 9, LEAST]);
        more.push(branch(S_CBRANCH_EXECZ, start + more.len(), on)?);
        more.extend([0xbe80_037e | l.left << 16, 0xbe80_0380 | l.probe << 16]);
        // (The first instruction of the loop takes up the lanes of the time before.)
        more.push(S_BRANCH | 1);
        let back = round.len() - 1;
        round[back] = branch(S_CBRANCH_SCC1, back, 0)?;
        more.extend(round);
    }
    more.push(branch(S_BRANCH, start + more.len(), on)?);
    words[l.last] = branch(S_BRANCH, l.last, start)?;
    words.extend(more);
    Some(())
}

fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::hit_sun::on("LARP_HIT_PROBES"))
}

/// Changes the loops of a program that shades a hit; every other program stays as it is. (Before [`crate::hit_sun`], which knows such a program by
/// what it changes.)
pub(crate) fn patch_on(stage: HwStage, wave64: bool, code: &mut Vec<u8>) -> bool {
    wanted() && stage == HwStage::Cs && !wave64 && crate::hit_sun::shades_a_hit(code) && patch(code) > 0
}

/// How many loops it changed.
fn patch(code: &mut Vec<u8>) -> usize {
    let Ok(list) = crate::gfx10::decode(code) else { return 0 };
    let mut words: Vec<u32> = code.as_chunks::<4>().0.iter().map(|w| u32::from_le_bytes(*w)).collect();
    let changed = (0..list.len()).filter_map(|at| probes(&list, at)).filter_map(|l| again(&mut words, &l)).count();
    if changed > 0 {
        *code = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANES: usize = 4;
    /// The weight (`v68`), the cell (`v46` to `v48`), the corner tried before (`v43` to `v45`), and the probe that is looked at (`v50` to `v52`).
    const WEIGHT: usize = 68;
    const END: u32 = 0xbf81_0000;

    /// The title's loop as it is in its programs, with what it reads of a probe left out: `v71` is how much of it is seen, `v72` how much the
    /// surface faces it.
    fn title() -> Vec<u32> {
        let mut words = vec![
            0xbea0_037e, // s_mov_b32 s32, exec_lo
            0x7c28_88ff, LEAST, // v_cmpx_gt_f32 exec_lo, 0.01, v68
            0xbf88_0000, // s_cbranch_execz behind the loop
            0xbea2_037e, // s_mov_b32 s34, exec_lo
            0xbea8_0380, // s_mov_b32 s40, 0
            0xbf82_0001, // s_branch
            0x877e_2207, // s_and_b32 exec_lo, s7, s34
            0x900c_8228, // s_lshr_b32 s12, s40, 2
            0x938d_ff28, 0x0001_0001, // s_bfe_u32 s13, s40, 0x10001
            0x8710_8128, // s_and_b32 s16, s40, 1
            0xd4c5_0007, 0x0002_5a0c, // v_cmp_ne_u32 s7, s12, v45
            0xd4c5_0008, 0x0002_580d, // v_cmp_ne_u32 s8, s13, v44
            0xd4c5_0009, 0x0002_5610, // v_cmp_ne_u32 s9, s16, v43
            0x8807_0807, // s_or_b32 s7, s7, s8
            0x8807_0709, // s_or_b32 s7, s9, s7
            0xbea3_3c07, // s_and_saveexec_b32 s35, s7
            0xbf88_0006, // s_cbranch_execz
            0x4a64_5c0c, // v_add_nc_u32 v50, s12, v46
            0x4a66_5e0d, // v_add_nc_u32 v51, s13, v47
            0x4a68_6010, // v_add_nc_u32 v52, s16, v48
            0x208a_8eff, UNSEEN, // v_max_f32 v69, 0.001, v71
            0x0e88_9145, // v_mul_legacy_f32 v68, v69, v72
            0xbefe_0323, // s_mov_b32 exec_lo, s35
            0x8128_8128, // s_add_i32 s40, s40, 1
            0xd403_0007, 0x0002_88ff, LEAST, // v_cmp_le_f32 s7, 0.01, v68
            0xbf08_8728, // s_cmp_gt_u32 s40, 7
            0x8508_807e, // s_cselect_b32 s8, exec_lo, 0
            0x8807_0807, // s_or_b32 s7, s7, s8
            0xbe87_3c07, // s_and_saveexec_b32 s7, s7
            0x8a22_7e22, // s_andn2_b32 s34, s34, exec_lo
            0xbf85_0000, // s_cbranch_scc1 the loop
            0xbefe_0320, // s_mov_b32 exec_lo, s32
            END,
        ];
        let at = |word: u32| words.iter().position(|w| *w == word).unwrap();
        let (skip, first, last) = (at(0xbf88_0000), at(0x877e_2207), at(0xbf85_0000));
        words[skip] = branch(S_CBRANCH_EXECZ, skip, last + 1).unwrap();
        words[last] = branch(S_CBRANCH_SCC1, last, first).unwrap();
        words
    }

    fn bytes(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    fn found(words: &[u32]) -> Vec<Loop> {
        let list = crate::gfx10::decode(&bytes(words)).unwrap();
        (0..list.len()).filter_map(|at| probes(&list, at)).collect()
    }

    type Cell = [i32; 3];

    /// Runs `code` for four hits in the cell (10, 20, 30) that all tried its first corner before. `probe` says how much a hit sees of a probe and
    /// how much it faces it. The weight each one ends with, and the probes it looked at.
    fn run(code: &[u8], probe: &dyn Fn(usize, Cell) -> [f32; 2]) -> ([f32; LANES], [Vec<Cell>; LANES]) {
        let list = crate::gfx10::decode(code).unwrap();
        let (mut s, mut v, mut scc) = ([0u32; 128], [[0u32; LANES]; 256], false);
        let mut looked: [Vec<Cell>; LANES] = Default::default();
        s[126] = (1 << LANES) - 1;
        for (reg, value) in [(46, 10u32), (47, 20), (48, 30)] {
            v[reg] = [value; LANES];
        }
        let mut at = 0;
        for _ in 0..10_000 {
            let i = &list[at];
            let (w, name) = (i.words[0], i.name().unwrap());
            let scalar = |s: &[u32; 128], n: u32| match n {
                0..=127 => s[n as usize],
                128..=192 => n - 128,
                193..=208 => 192u32.wrapping_sub(n),
                LITERAL => *i.words.last().unwrap(),
                _ => panic!("{n}"),
            };
            let (to, a, b) = ((w >> 16 & 0x7f) as usize, w & 0xff, w >> 8 & 0xff);
            let go = target(i).and_then(|to| list.iter().position(|i| i.offset / 4 == to));
            at += 1;
            let lanes = (0..LANES).filter(|lane| s[126] >> lane & 1 == 1).collect::<Vec<_>>();
            let any = |v: &[[u32; LANES]; 256], n: u32, lane: usize| if n >= 256 { v[n as usize - 256][lane] } else { scalar(&s, n) };
            match name {
                "s_mov_b32" => s[to] = scalar(&s, a),
                "s_and_saveexec_b32" | "s_or_saveexec_b32" => {
                    let (by, was) = (scalar(&s, a), s[126]);
                    s[126] = if name.starts_with("s_and") { by & was } else { by | was };
                    s[to] = was;
                    scc = s[126] != 0;
                }
                "s_and_b32" | "s_or_b32" | "s_andn2_b32" | "s_lshr_b32" | "s_bfe_u32" => {
                    let (a, b) = (scalar(&s, a), scalar(&s, b));
                    s[to] = match name {
                        "s_and_b32" => a & b,
                        "s_or_b32" => a | b,
                        "s_andn2_b32" => a & !b,
                        "s_lshr_b32" => a >> b,
                        _ => a >> (b & 31) & ((1 << (b >> 16)) - 1),
                    };
                    scc = s[to] != 0;
                }
                "s_add_i32" => s[to] = scalar(&s, a).wrapping_add(scalar(&s, b)),
                "s_mul_i32" => s[to] = scalar(&s, a).wrapping_mul(scalar(&s, b)),
                "s_cselect_b32" => s[to] = scalar(&s, if scc { a } else { b }),
                "s_cmp_gt_u32" => scc = scalar(&s, a) > scalar(&s, b),
                "s_branch" => at = go.unwrap(),
                "s_cbranch_scc1" if scc => at = go.unwrap(),
                "s_cbranch_execz" if s[126] == 0 => at = go.unwrap(),
                "s_cbranch_scc1" | "s_cbranch_execz" => {}
                "v_cmp_ne_u32" | "v_cmp_le_f32" => {
                    let holds = |lane: &usize| {
                        let [a, b] = [i.words[1] & 0x1ff, i.words[1] >> 9 & 0x1ff].map(|n| any(&v, n, *lane));
                        if name == "v_cmp_ne_u32" { a != b } else { f32::from_bits(a) <= f32::from_bits(b) }
                    };
                    let mask = lanes.iter().filter(|lane| holds(lane)).fold(0, |all, lane| all | 1 << lane);
                    s[(w & 0x7f) as usize] = mask;
                }
                "v_cmpx_gt_f32" => {
                    let holds = |lane: &&usize| f32::from_bits(any(&v, w & 0x1ff, **lane)) > f32::from_bits(v[(w >> 9 & 0xff) as usize][**lane]);
                    s[126] = lanes.iter().filter(holds).fold(0, |all, lane| all | 1 << lane);
                }
                "v_add_nc_u32" | "v_max_f32" | "v_mul_legacy_f32" => {
                    for lane in lanes {
                        if name == "v_max_f32" {
                            let cell = [50, 51, 52].map(|reg: usize| v[reg][lane] as i32);
                            looked[lane].push(cell);
                            [v[71][lane], v[72][lane]] = probe(lane, cell).map(f32::to_bits);
                        }
                        let (a, b) = (any(&v, w & 0x1ff, lane), v[(w >> 9 & 0xff) as usize][lane]);
                        let [x, y] = [a, b].map(f32::from_bits);
                        v[(w >> 17 & 0xff) as usize][lane] = match name {
                            "v_add_nc_u32" => a.wrapping_add(b),
                            "v_max_f32" => x.max(y).to_bits(),
                            _ => (x * y).to_bits(),
                        };
                    }
                }
                "s_endpgm" => {
                    assert_eq!(s[126], (1 << LANES) - 1, "every lane goes on");
                    return (v[WEIGHT].map(f32::from_bits), looked);
                }
                other => panic!("{other}"),
            }
        }
        panic!("it does not end");
    }

    #[test]
    fn a_hit_no_probe_sees_takes_the_first_it_faces() {
        let mut code = bytes(&title());
        let before = code.clone();
        // The first hit sees the third corner; the second sees none and faces the seventh; the third faces only one farther out; the last none.
        let probe = |lane: usize, cell: Cell| match (lane, cell) {
            (0, [10, 21, 30]) => [1.0, 0.5],
            (1, [11, 21, 30]) | (2, [12, 19, 32]) => [0.0, 0.5],
            _ => [0.0, 0.0],
        };
        let (weights, looked) = run(&before, &probe);
        assert_eq!(weights[0], 0.5);
        assert!(weights[1..].iter().all(|w| *w < 0.01), "black in the title: {weights:?}");
        assert_eq!(looked.each_ref().map(Vec::len), [2, 7, 7, 7], "the corner tried before is left out");

        assert_eq!(patch(&mut code), 1);
        let (weights, now) = run(&code, &probe);
        let faced = 0.5 / std::f32::consts::TAU;
        assert_eq!((weights[0], &now[0]), (0.5, &looked[0]), "a hit with a probe is as it was");
        assert!((weights[1] - faced).abs() < 1e-6 && (weights[2] - faced).abs() < 1e-6 && weights[3] == 0.0, "{weights:?}");
        assert_eq!(now.each_ref().map(Vec::len), [2, 7 + 7, 7 + 8 + 6, 7 + 8 + 8]);
        let corners = |steps: [i32; 2]| (0..8).map(move |n: usize| [10 + steps[n >> 2], 20 + steps[n >> 1 & 1], 30 + steps[n & 1]]);
        assert!(now[3][7..].iter().copied().eq(corners([0, 1]).chain(corners([-1, 2]))), "{:?}", now[3]);
    }

    #[test]
    fn what_is_not_that_loop_stays_as_it_is() {
        let own = title();
        let [known] = &found(&own)[..] else { panic!("the title's loop") };
        assert_eq!((known.probe, known.steps, known.weight, known.all, known.left), (40, [12, 13, 16], 68, 32, 34));
        let changed = |from: u32, to: u32| {
            let mut words = own.clone();
            let at = words.iter().position(|w| *w == from).unwrap();
            words[at] = to;
            words
        };
        for (from, to) in [
            (0xbf08_8728, 0xbf08_8628), // another number of probes
            (0xbea3_3c07, 0xbea3_3d07), // none left out
            (0x208a_8eff, 0x1e8a_8eff), // the least of the two
            (0x8a22_7e22, 0x8a21_7e22), // other lanes
            (0xbefe_0320, 0xbefe_0321),
            (0xbf88_0006, 0xbf88_0011), // a way out of the loop
            (0x7c28_88ff, 0x7c28_8aff), // lanes picked by something else
        ] {
            assert_eq!(found(&changed(from, to)), [], "{from:#x}");
        }
        // Too far away for a branch: nothing is changed.
        let mut long = own.clone();
        long.resize(40_000, END);
        let mut code = bytes(&long);
        assert_eq!(patch(&mut code), 0);
        assert_eq!(code, bytes(&long));
    }
}
