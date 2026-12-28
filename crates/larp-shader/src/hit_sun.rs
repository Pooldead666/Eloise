//! The sun at what a reflected ray hits.
//!
//! The programs that shade a hit (`CS_RaytracingResolve` of each material) look the sun up in its shadow maps
//! three times, once for what a reflection shows. Off screen that one reads the farthest map, whose texels are
//! 29 cm wide and whose buildings are shells without window recesses. A recessed pane lies right at the title's
//! bias limit there, so its texels turn lit and shadowed in squares; and one filtered lookup draws the texels as
//! blocks wherever a shadow ends.
//!
//! Two changes, each behind its switch, both on unless `0`, `off` or `false`:
//! - `LARP_HIT_SUN_BIAS`: all of the sloped bias comes off the depth, and a quarter more, instead of a quarter
//!   of it (one literal at each of the three lookups). In the farthest map this adds up to 0.95 m, in the others
//!   under 6 cm.
//! - `LARP_HIT_SUN_SMOOTH`: four lookups in place of the one for reflections, placed and weighted as a cubic
//!   B-spline, draw a smooth edge. They go behind the program, which keeps everything else where it is.
//!
//! From PengVIn 0.3.3 (868b0c8, `pengvin-shader/src/hit_sun.rs`), GPL-3.0-or-later. The programs of this game's
//! `shaders.rpf` load the four limits at once and scale the bias in `v_fmac_f32`, where the ones looked for there
//! load one limit by index and use `v_fmamk_f32`: the search is ours, the values and the placing of the four
//! lookups are theirs. A program that does not have all three lookups in the known form is left as it is.
use std::sync::OnceLock;

use crate::HwStage;
use crate::gfx10::{Fields, Instruction, Operand};

const BIAS: &str = "LARP_HIT_SUN_BIAS";
const SMOOTH: &str = "LARP_HIT_SUN_SMOOTH";

/// Offset of the most the sloped bias may be, for the four maps, as the second word of an `s_buffer_load`.
const CAPS: u32 = 0xfa00_0130;
/// The programs that shade a hit look the sun up this often.
const LOOKUPS: usize = 3;
/// The one of them for what a reflection shows.
const REFLECTED: usize = 1;
/// How far before a lookup its parts are looked for, in instructions.
const REACH: usize = 200;
const QUARTER: u32 = 0x3e80_0000;
const MORE: f32 = 1.25;
const SIGN: u32 = 1 << 31;

pub(crate) fn on(name: &str) -> bool {
    match std::env::var(name).ok().as_deref().map(str::trim) {
        Some(s) => !(s == "0" || s.eq_ignore_ascii_case("off") || s.eq_ignore_ascii_case("false")),
        None => true,
    }
}

fn bias_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| on(BIAS))
}

fn smooth_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| on(SMOOTH))
}

/// Changes the lookups of a program that shades a hit; every other program stays as it is.
pub(crate) fn patch_on(stage: HwStage, wave64: bool, vgprs: u16, code: &mut Vec<u8>) -> bool {
    (bias_on() || smooth_on()) && patch(stage, wave64, vgprs, code, bias_on(), smooth_on())
}

/// A lookup: the offsets, in words, of its instruction and of the factor on its bias.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Lookup {
    at: usize,
    factor: usize,
}

fn vgpr(operand: Operand) -> Option<u8> {
    match operand {
        Operand::Vector { reg, dwords: 1 } => Some(reg),
        _ => None,
    }
}

/// The offset of the factor on the bias in the depth `depth` that the lookup at `list[at]` compares.
fn factor(list: &[Instruction], wave64: bool, at: usize, depth: u8) -> Option<usize> {
    let before = || (at.saturating_sub(REACH)..at).rev();
    let writes = |i: &Instruction, reg: u8| matches!(i.fields(wave64), Fields::Valu(v) if v.dst.and_then(vgpr) == Some(reg));
    let last = before().find(|&k| writes(&list[k], depth))?;
    if list[last].name() != Some("v_fmac_f32") {
        return None;
    }
    // depth -= 1/4 * bias
    if list[last].words[..] == [0x5600_00ff | u32::from(depth) << 17 | list[last].words[0] & 0x1_fe00, QUARTER | SIGN] {
        return Some(list[last].offset / 4 + 1);
    }
    // depth -= bias * factor, with 1/4 in a register, which some lanes give another value
    let Fields::Valu(v) = list[last].fields(wave64) else { return None };
    if v.neg != 1 || v.abs != 0 || v.clamp || v.omod != 0 {
        return None;
    }
    let held = v.src.get(1).copied().and_then(vgpr)?;
    let quarter = [0x7e00_02ff | u32::from(held) << 17, QUARTER];
    (last.saturating_sub(REACH)..last).rev().find(|&k| list[k].words[..] == quarter).map(|k| list[k].offset / 4 + 1)
}

/// The three lookups of a program that shades a hit, `None` for every other program.
fn lookups(list: &[Instruction], wave64: bool) -> Option<[Lookup; LOOKUPS]> {
    let mut found = Vec::new();
    for (at, i) in list.iter().enumerate().filter(|(_, i)| i.name() == Some("image_sample_c_lz")) {
        // (1: `SQ_RSRC_IMG_2D`. The array of maps of the lamps has another shape.)
        let Fields::Image { addr, dim: 1, .. } = i.fields(wave64) else { continue };
        let depth = match addr[..] {
            [Operand::Vector { reg, .. }, ..] => reg,
            _ => continue,
        };
        let near = &list[at.saturating_sub(REACH)..at];
        if !near.iter().any(|i| i.words.get(1) == Some(&CAPS) && i.name() == Some("s_buffer_load_dwordx4")) {
            continue;
        }
        let far = near.iter().any(|i| takes_farthest(i, wave64));
        found.push((Lookup { at: i.offset / 4, factor: factor(list, wave64, at, depth)? }, far));
    }
    let [first, second, third] = found[..] else { return None };
    (!first.1 && second.1 && !third.1).then_some([first.0, second.0, third.0])
}

/// `v_cndmask_b32 maps, 8, maps, on_screen`: the farthest map for all that is off screen.
fn takes_farthest(i: &Instruction, wave64: bool) -> bool {
    const EIGHT: Operand = Operand::Const(0x88);
    i.name() == Some("v_cndmask_b32")
        && matches!(i.fields(wave64), Fields::Valu(v) if v.src.first() == Some(&EIGHT) && v.src.get(1).copied().and_then(vgpr) == v.dst.and_then(vgpr))
}

fn may_shade(code: &[u8]) -> bool {
    code.as_chunks::<4>().0.iter().filter(|w| **w == CAPS.to_le_bytes()).count() >= LOOKUPS
}

/// Whether this is a program of 32 lanes that shades a hit.
pub(crate) fn shades_a_hit(code: &[u8]) -> bool {
    may_shade(code) && crate::gfx10::decode(code).is_ok_and(|list| lookups(&list, false).is_some())
}

fn patch(stage: HwStage, wave64: bool, vgprs: u16, code: &mut Vec<u8>, bias: bool, smooth: bool) -> bool {
    if stage != HwStage::Cs || wave64 || !may_shade(code) {
        return false;
    }
    let Ok(list) = crate::gfx10::decode(code) else { return false };
    let Some(lookups) = lookups(&list, wave64) else { return false };
    let mut words: Vec<u32> = code.as_chunks::<4>().0.iter().map(|w| u32::from_le_bytes(*w)).collect();
    if bias {
        for lookup in lookups {
            words[lookup.factor] = MORE.to_bits() | words[lookup.factor] & SIGN;
        }
    }
    if smooth {
        // (Where it finds no room it leaves the title's one lookup.)
        smoothen(&mut words, lookups[REFLECTED].at, u32::from(vgprs));
    }
    *code = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    true
}

/// A register among an instruction's sources, and the inline constants used here.
const VGPR: u32 = 0x100;
const LITERAL: u32 = 0xff;
const HALF: u32 = 240;
const MINUS_HALF: u32 = 241;
const ONE: u32 = 242;
const FOUR: u32 = 246;

/// `image_get_resinfo` of the width
const RESINFO: u32 = 0xf038_0108;
const S_NOP: u32 = 0xbf80_0000;
/// `s_waitcnt vmcnt(0)`
const LOADED: u32 = 0xbf8c_3f70;

fn v_fma_f32(to: u32, a: u32, b: u32, c: u32) -> [u32; 2] {
    [0xd54b_0000 | to, a | b << 9 | c << 18]
}

/// `a * by + plus`
fn v_fma_by(to: u32, a: u32, by: f32, plus: u32) -> [u32; 3] {
    let [op, sources] = v_fma_f32(to, VGPR | a, LITERAL, plus);
    [op, sources, by.to_bits()]
}

/// `a * b + plus`
fn v_fmaak_f32(to: u32, a: u32, b: u32, plus: f32) -> [u32; 2] {
    [0x5a00_0000 | to << 17 | b << 9 | VGPR | a, plus.to_bits()]
}

fn v_mul_f32(to: u32, a: u32, b: u32) -> u32 {
    0x1000_0000 | to << 17 | b << 9 | a
}

fn v_sub_f32(to: u32, a: u32, b: u32) -> u32 {
    0x0800_0000 | to << 17 | b << 9 | a
}

fn v_min_f32(to: u32, a: u32, b: u32) -> u32 {
    0x1e00_0000 | to << 17 | b << 9 | a
}

fn v_max_f32(to: u32, a: u32, b: u32) -> u32 {
    0x2000_0000 | to << 17 | b << 9 | a
}

fn v_mov_b32(to: u32, from: u32) -> u32 {
    0x7e00_0200 | to << 17 | from
}

fn v_cvt_f32_u32(to: u32, from: u32) -> u32 {
    0x7e00_0c00 | to << 17 | VGPR | from
}

fn v_fract_f32(to: u32, from: u32) -> u32 {
    0x7e00_4000 | to << 17 | VGPR | from
}

fn v_rcp_f32(to: u32, from: u32) -> u32 {
    0x7e00_5400 | to << 17 | VGPR | from
}

fn s_branch(from: usize, to: usize) -> Option<u32> {
    let by = i16::try_from(to as i64 - from as i64 - 1).ok()?;
    Some(0xbf82_0000 | u32::from(by as u16))
}

/// Where the two taps along an axis go, and the share of the first.
type Taps = [u32; 3];

/// Places the two taps along an axis for the four texels around `at`. The card's own filter weighs the two texels each
/// one lies between. `past` may be the register of `texels`.
fn place(words: &mut Vec<u32>, at: u32, [texels, texel]: [u32; 2], [first, second, share]: Taps, past: u32) {
    let start = first;
    words.extend(v_fma_f32(start, VGPR | at, VGPR | texels, MINUS_HALF));
    words.push(v_fract_f32(past, start));
    words.push(v_sub_f32(start, VGPR | start, past));
    words.push(v_mul_f32(start, VGPR | start, texel));
    // ((past / 3 - 1/2) past - 1/2) past + 5/6
    words.extend(v_fma_by(share, past, 1.0 / 3.0, MINUS_HALF));
    words.extend(v_fma_f32(share, VGPR | share, VGPR | past, MINUS_HALF));
    words.extend(v_fmaak_f32(share, share, past, 5.0 / 6.0));
    // The exact places are quotients. These are within a hundredth of a texel of them: 3/2 + past² / 5 for the second
    // tap, and 1/2 - (1 - past)² / 5 for the first.
    words.extend([v_mul_f32(second, LITERAL, past), 0.2f32.to_bits()]);
    words.extend(v_fmaak_f32(second, second, past, 1.5));
    words.extend(v_fma_f32(second, VGPR | second, VGPR | texel, VGPR | start));
    words.push(v_sub_f32(past, ONE, past));
    words.push(v_mul_f32(past, VGPR | past, past));
    words.extend(v_fma_by(past, past, -0.2, HALF));
    words.extend(v_fma_f32(first, VGPR | past, VGPR | texel, VGPR | start));
}

/// Keeps `v` so far inside its map that the four texels around it are of that map. The maps lie one above the other.
fn stay(words: &mut Vec<u32>, v: u32, texel: u32, [to, own, edge]: Taps) {
    words.push(v_mul_f32(own, FOUR, v));
    words.push(v_fract_f32(own, own));
    words.extend(v_fma_by(to, own, -0.25, VGPR | v));
    words.extend([v_mul_f32(edge, LITERAL, texel), 1.5f32.to_bits()]);
    words.push(v_max_f32(own, VGPR | edge, own));
    words.push(v_sub_f32(edge, ONE, edge));
    words.push(v_min_f32(own, VGPR | edge, own));
    words.extend(v_fma_by(to, own, 0.25, VGPR | to));
}

/// Puts four taps in place of the lookup at `at`, behind the program. `free` is the first register it never uses.
fn smoothen(words: &mut Vec<u32>, at: usize, free: u32) -> Option<()> {
    const REGISTERS: u32 = 8;
    if free + REGISTERS > 256 {
        return None;
    }
    let [op, registers] = [words[at], words[at + 1]];
    let bound = registers & !0xffff;
    let [depth, result] = [registers & 0xff, registers >> 8 & 0xff];
    let ([u, v], len) = match op >> 1 & 3 {
        0 => ([depth + 1, depth + 2], 2),
        1 => ([words[at + 2] & 0xff, words[at + 2] >> 8 & 0xff], 3),
        _ => return None,
    };
    let [texels, texel] = [free, free + 1];
    let (x, y) = ([free + 2, free + 3, free + 4], [free + 5, free + 6, free + 7]);
    let start = words.len();
    let mut more = vec![v_mov_b32(texels, 0x80), RESINFO, bound & 0x001f_0000 | texels << 8 | texels, LOADED];
    more.push(v_cvt_f32_u32(texels, texels));
    more.push(v_rcp_f32(texel, texels));
    place(&mut more, u, [texels, texel], x, y[1]);
    stay(&mut more, v, texel, y);
    more.push(v_mul_f32(texels, FOUR, texels));
    more.extend([v_mul_f32(texel, LITERAL, texel), 0.25f32.to_bits()]);
    place(&mut more, y[0], [texels, texel], y, texels);

    // Each tap goes where the last ones read no more.
    let taps = [texels, y[0], x[0], x[1]];
    for (tap, (x, y)) in taps.into_iter().zip([(x[0], y[0]), (x[1], y[0]), (x[0], y[1]), (x[1], y[1])]) {
        more.extend([op & !6 | 1 << 1, bound | tap << 8 | depth, x | y << 8]);
    }
    more.push(LOADED);
    let mut mix = |to: u32, [a, b]: [u32; 2], share: u32| {
        more.push(v_sub_f32(a, VGPR | a, b));
        more.extend(v_fma_f32(to, VGPR | a, VGPR | share, VGPR | b));
    };
    mix(taps[1], [taps[0], taps[1]], x[2]);
    mix(taps[3], [taps[2], taps[3]], x[2]);
    mix(result, [taps[1], taps[3]], y[2]);
    more.push(s_branch(start + more.len(), at + len)?);

    let there = s_branch(at, start)?;
    words[at] = there;
    words[at + 1..at + len].fill(S_NOP);
    words.extend(more);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const TEXELS: f32 = 2048.0;
    /// The registers the parts below use, all under this.
    const VGPRS: u16 = 64;

    /// The shadow map the lookups read, as the card's filter gives it: at a texel's middle the texel, between two what lies between.
    fn filtered(texel: &dyn Fn(i64, i64) -> f32, u: f32, v: f32) -> f32 {
        let (x, y) = (f64::from(u) * f64::from(TEXELS) - 0.5, f64::from(v) * 4.0 * f64::from(TEXELS) - 0.5);
        let (fx, fy) = ((x - x.floor()) as f32, (y - y.floor()) as f32);
        let at = |i, j| texel(x.floor() as i64 + i, y.floor() as i64 + j);
        (at(0, 0) * (1.0 - fx) + at(1, 0) * fx) * (1.0 - fy) + (at(0, 1) * (1.0 - fx) + at(1, 1) * fx) * fy
    }

    /// Runs what `smoothen` put behind a program, for one lane: just the instructions it uses.
    fn run(code: &[u8], from: usize, v: &mut BTreeMap<u8, u32>, texel: &dyn Fn(i64, i64) -> f32) -> (usize, Vec<(f32, f32)>) {
        let list = crate::gfx10::decode(code).expect("decodes");
        let mut taps = Vec::new();
        let mut at = list.iter().position(|i| i.offset == from * 4).expect("what was added is reached");
        loop {
            let i = &list[at];
            let get = |o: Operand| match o {
                Operand::Vector { reg, .. } => f32::from_bits(v[&reg]),
                Operand::Literal(l) => f32::from_bits(l),
                Operand::Const(0x80) => 0.0,
                Operand::Const(240) => 0.5,
                Operand::Const(241) => -0.5,
                Operand::Const(242) => 1.0,
                Operand::Const(246) => 4.0,
                other => panic!("{other:?}"),
            };
            match (i.name().expect("known"), i.fields(false)) {
                ("s_waitcnt", _) => {}
                ("s_branch", Fields::Sopp { imm }) => return ((i.offset as i64 / 4 + 1 + i64::from(imm as i16)) as usize, taps),
                ("image_get_resinfo", Fields::Image { data, dmask: 1, addr, .. }) => {
                    assert_eq!(get(addr[0]), 0.0, "the largest level");
                    v.insert(vgpr(data).unwrap(), TEXELS as u32);
                }
                ("image_sample_c_lz", Fields::Image { data, addr, dmask: 1, dim: 1, .. }) => {
                    let [depth, u, w] = addr[..] else { panic!("{addr:?}") };
                    assert_eq!(depth, Operand::Vector { reg: 10, dwords: 1 }, "the depth of the title's lookup");
                    taps.push((get(u), get(w)));
                    v.insert(vgpr(data).unwrap(), filtered(texel, get(u), get(w)).to_bits());
                }
                (name, Fields::Valu(f)) => {
                    assert_eq!((f.neg, f.abs, f.clamp, f.omod), (0, 0, false, 0));
                    let s: Vec<f32> = f.src.iter().map(|&o| get(o)).collect();
                    let to = vgpr(f.dst.unwrap()).unwrap();
                    let out = match name {
                        "v_mov_b32" => s[0],
                        "v_cvt_f32_u32" => s[0].to_bits() as f32,
                        "v_rcp_f32" => 1.0 / s[0],
                        "v_fract_f32" => s[0] - s[0].floor(),
                        "v_mul_f32" => s[0] * s[1],
                        "v_sub_f32" => s[0] - s[1],
                        "v_min_f32" => s[0].min(s[1]),
                        "v_max_f32" => s[0].max(s[1]),
                        "v_fma_f32" => s[0].mul_add(s[1], s[2]),
                        "v_fmaak_f32" => s[0].mul_add(s[1], s[2]),
                        other => panic!("{other}"),
                    };
                    v.insert(to, out.to_bits());
                }
                other => panic!("{other:?}"),
            }
            at += 1;
        }
    }

    /// The title's lookup into v20, of depth v10 at (v11, v12), and what follows it.
    fn alone(long: bool) -> Vec<u32> {
        let mut words = if long { vec![0xf0bc_010a, 0x00a3_140a, 0x0000_0c0b] } else { vec![0xf0bc_0108, 0x00a3_140a] };
        words.push(0xbf81_0000);
        words
    }

    fn weights(f: f64) -> [f64; 4] {
        [(1.0 - f).powi(3) / 6.0, (4.0 - 6.0 * f * f + 3.0 * f.powi(3)) / 6.0, (1.0 + 3.0 * f + 3.0 * f * f - 3.0 * f.powi(3)) / 6.0, f.powi(3) / 6.0]
    }

    #[test]
    fn four_lookups_give_the_cubic_spline_over_sixteen_texels() {
        // Any map will do: what comes out is the sum over the texels with the weights of the spline.
        let texel = |x: i64, y: i64| f32::from(u8::from((x * 7 + y * 13 + x * y) % 5 < 2));
        for long in [false, true] {
            let mut words = alone(long);
            let (after, start) = (words.len() - 1, words.len());
            smoothen(&mut words, 0, u32::from(VGPRS)).expect("there is room");
            let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            for n in 0..400 {
                let (u, own) = (0.1 + n as f32 * 0.001_937, 0.05 + n as f32 * 0.002_113);
                let v = (own + (n % 4) as f32) / 4.0;
                let mut lane = BTreeMap::from([(10, 0.3f32.to_bits()), (11, u.to_bits()), (12, v.to_bits())]);
                let (back, taps) = run(&code, start, &mut lane, &texel);
                assert_eq!((back, taps.len()), (after, 4), "it goes on right behind the lookup");
                assert_eq!([10, 11, 12].map(|r| f32::from_bits(lane[&r])), [0.3, u, v], "what the title reads later stays");
                let (x, y) = (f64::from(u) * 2048.0 - 0.5, f64::from(v) * 8192.0 - 0.5);
                let (wx, wy) = (weights(x - x.floor()), weights(y - y.floor()));
                let exact: f64 = (0..4).flat_map(|j| (0..4).map(move |i| (i, j))).map(|(i, j)| wx[i] * wy[j] * f64::from(texel(x.floor() as i64 + i as i64 - 1, y.floor() as i64 + j as i64 - 1))).sum();
                let got = f64::from(f32::from_bits(lane[&20]));
                assert!((got - exact).abs() < 0.02, "at {u} {v}: {got} for {exact}");
            }
        }
    }

    #[test]
    fn a_shadow_edge_rises_evenly_where_one_lookup_makes_steps() {
        // Lit right of a slanted edge: along a line the light only ever grows, and by little at a time.
        let texel = |x: i64, y: i64| f32::from(u8::from(3 * x > y + 1000));
        let mut words = alone(true);
        let start = words.len();
        smoothen(&mut words, 0, u32::from(VGPRS)).unwrap();
        let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let (mut last, mut most, mut most_before, mut last_before) = (0.0, 0.0f32, 0.0f32, 0.0);
        for n in 0..200 {
            let (u, v) = ((500.0 + n as f32 * 0.05) / TEXELS, 520.25 / (4.0 * TEXELS));
            let mut lane = BTreeMap::from([(10, 0.3f32.to_bits()), (11, u.to_bits()), (12, v.to_bits())]);
            run(&code, start, &mut lane, &texel);
            let (now, before) = (f32::from_bits(lane[&20]), filtered(&texel, u, v));
            assert!(now >= last - 1e-3, "{now} after {last}");
            (most, most_before) = (most.max(now - last), most_before.max(before - last_before));
            (last, last_before) = (now, before);
        }
        assert!(last > 0.99 && most < 0.04 && most_before > most, "{last} {most} {most_before}");
    }

    #[test]
    fn the_taps_stay_in_their_map() {
        let texel = |_, _| 1.0;
        let mut words = alone(true);
        let start = words.len();
        smoothen(&mut words, 0, u32::from(VGPRS)).unwrap();
        let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        for map in 0..4 {
            for own in [0.0f32, 1e-5, 2e-4, 0.5, 0.9998, 0.999_99] {
                let v = (map as f32 + own) / 4.0;
                let mut lane = BTreeMap::from([(10, 0.3f32.to_bits()), (11, 0.5f32.to_bits()), (12, v.to_bits())]);
                let (_, taps) = run(&code, start, &mut lane, &texel);
                for (_, w) in taps {
                    // (The filter reads half a texel to each side.)
                    let texels = f64::from(w) * 8192.0;
                    let (low, high) = (f64::from(map) * 2048.0, f64::from(map + 1) * 2048.0);
                    assert!(texels - 0.5 >= low - 0.02 && texels + 0.5 <= high + 0.02, "map {map} at {own}: {texels}");
                }
            }
        }
    }

    #[test]
    fn a_program_without_the_three_lookups_stays() {
        let mut code: Vec<u8> = alone(true).iter().flat_map(|w| w.to_le_bytes()).collect();
        let before = code.clone();
        assert!(!patch(HwStage::Cs, false, VGPRS, &mut code, true, true));
        assert_eq!(code, before);
        // The limits alone do not make one either.
        let mut words = vec![0xf428_0a10, CAPS, 0xf428_0a10, CAPS, 0xf428_0a10, CAPS];
        words.extend(alone(true));
        let mut code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let before = code.clone();
        assert!(!patch(HwStage::Cs, false, VGPRS, &mut code, true, true));
        assert_eq!(code, before);
    }

    #[test]
    fn no_register_is_taken_from_a_program_that_uses_nearly_all() {
        let mut words = alone(true);
        let before = words.clone();
        assert_eq!(smoothen(&mut words, 0, 249), None);
        assert_eq!(words, before);
        assert_eq!(smoothen(&mut words, 0, 248), Some(()));
    }
}
