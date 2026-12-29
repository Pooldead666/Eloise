//! Darner's settings for the optional native NGX neural pass.
use crate::panels::f1::base::gpu::dlss::neural::{DEFAULTS, Options};
use std::path::Path;

const ROWS: &[(&str, &str, &str)] = &[
    (
        "enabled",
        "Enable DLSS 5",
        "Turns on NVIDIA's DLSS 5 neural rendering. After the frame has been upscaled, an AI model works on the finished picture and adjusts its tone and fine detail; the rows below set how much. It costs extra GPU time, so expect fewer frames per second. It needs DLSS as the upscaler, or FSR or DittoSR with frame generation on. If NVIDIA's library refuses (card, driver or model too old), the picture stays as it is without it and the status line says why. Experimental. Default: Off.",
    ),
    (
        "preset",
        "NR Preset",
        "Which of NVIDIA's four neural models (0 to 3) does the work. Eloise passes the number straight through and has no names for them, so try each in the same spot and keep the one you like. Changing it reloads the model, so expect a short hitch. If the picture looks wrong, go back to 0. Default: 0.",
    ),
    (
        "style",
        "NR Style",
        "The look variant (0 to 3) NVIDIA's model applies. Preset picks the model, Style picks how its result looks, and Intensity decides how much of it you get. Eloise has no names for the four; compare them standing still in a bright scene and keep the one you like. Default: 0.",
    ),
    (
        "intensity",
        "NR Intensity",
        "How strongly the neural result is blended into the picture, 0% to 100%. 100% is the full effect. Lower it if the picture looks over-processed or too different from normal DLSS. At 0% nothing visible changes but the pass still costs performance; to get rid of it, turn Enable DLSS 5 off. Default: 100%.",
    ),
    (
        "tone",
        "NR Local Tone",
        "How much the model may lighten or darken parts of the picture area by area to balance contrast, for example a face in shadow next to a bright window. Higher gives more even, punchier lighting; lower keeps the game's own lighting. At 0% no local tone changes are made. Default: 0%.",
    ),
    (
        "structure",
        "NR Local Structure",
        "How much the model may restore and sharpen fine detail such as textures, edges, hair and fabric. Higher is crisper; too high can look crunchy or over-sharpened. Lower is softer and closer to plain DLSS. At 0% no detail changes are made. Skin has its own row below. Default: 100%.",
    ),
    (
        "skin",
        "NR Skin Structure",
        "The same detail control as Local Structure, but only for skin. Auto lets NVIDIA's model choose its own value, which suits most people. Pick a percentage if skin looks too smooth and waxy (raise it) or too grainy and overdone (lower it). Default: Auto.",
    ),
    (
        "mask",
        "NR Automatic Mask",
        "Asks the model to work out for itself where its effect belongs in the picture, instead of treating every pixel the same. Try it if parts of the picture look processed that should not be. If you see odd patches or edges that flicker, turn it off. Default: On.",
    ),
    (
        "ui",
        "NR UI Correction",
        "Tells the model the picture contains interface (HUD, menus, subtitles) so it tries to keep that from being altered. Without it text or icons may look warped, smeared or shimmering with DLSS 5 on. Default: On.",
    ),
];
pub(super) fn rows() -> impl Iterator<Item = &'static str> {
    ROWS.iter().map(|r| r.0)
}
fn idx(k: &str) -> usize {
    ROWS.iter().position(|r| r.0 == k).expect("known NR row")
}
pub(super) fn label(k: &str) -> String {
    ROWS[idx(k)].1.into()
}
fn choices(k: &str) -> Vec<String> {
    match k {
        "preset" | "style" => (0..4).map(|i| i.to_string()).collect(),
        "enabled" | "mask" | "ui" => vec!["Off".into(), "On".into()],
        _ => {
            let mut result = Vec::new();
            if k == "skin" {
                result.push("Auto".into())
            }
            result.extend((0..=20).map(|n| format!("{}%", n * 5)));
            result
        }
    }
}
/// The options of settings.ini the rows are, which F10 has too (and NR Area, NR Passes and NR Color Tone).
const SETTINGS: &[(&str, &str)] = &[
    ("enabled", "neural_rendering"), ("preset", "nr_preset"), ("style", "nr_style"), ("intensity", "nr_intensity"), ("tone", "nr_tone"),
    ("structure", "nr_structure"), ("skin", "nr_skin"), ("mask", "nr_mask"), ("ui", "nr_ui"),
];
pub(super) fn setting(row: &str) -> Option<&'static str> {
    SETTINGS.iter().find(|(of, _)| *of == row).map(|(_, key)| *key)
}
/// The choice of an option of settings.ini that counts now, none: its default.
fn chosen(key: &str) -> Option<usize> {
    let shown = crate::settings::shown();
    let o = shown.iter().find(|o| o.def.key == key)?;
    match &o.fixed {
        Some((value, _)) => o.def.choices.iter().position(|c| c.text == value.as_str()),
        None => o.pick,
    }
}
fn get(o: Options, k: &str) -> usize {
    let level = |v: f32| (v * 20.).round() as usize;
    match k {
        "preset" => o.preset as usize,
        "style" => o.style as usize,
        "intensity" => level(o.intensity),
        "tone" => level(o.tone),
        "structure" => level(o.structure),
        "skin" => {
            if o.skin < 0. {
                0
            } else {
                1 + level(o.skin)
            }
        }
        "mask" => o.mask as usize,
        "ui" => o.ui as usize,
        _ => 0,
    }
}
fn put(o: &mut Options, k: &str, i: usize) -> bool {
    if !rows().any(|r| r == k) || i >= choices(k).len() {
        return false;
    }
    let v = i as f32 / 20.;
    match k {
        "enabled" => {}
        "preset" => o.preset = i as u32,
        "style" => o.style = i as u32,
        "intensity" => o.intensity = v,
        "tone" => o.tone = v,
        "structure" => o.structure = v,
        "skin" => o.skin = if i == 0 { -1. } else { (i - 1) as f32 / 20. },
        "mask" => o.mask = i == 1,
        "ui" => o.ui = i == 1,
        _ => return false,
    }
    true
}

pub(super) struct Row {
    pub values: Vec<String>,
    pub at: usize,
    pub help: String,
}
pub(super) fn default_index(key:&str)->usize {get(DEFAULTS,key)}
pub(super) fn row(key: &str) -> Row {
    Row {
        values: choices(key),
        at: setting(key).and_then(chosen).unwrap_or_else(|| default_index(key)),
        help: ROWS[idx(key)].2.into(),
    }
}
fn decode(s: &str) -> Options {
    let mut o = DEFAULTS;
    for line in s.lines() {
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            if let Some(i) = choices(k)
                .iter()
                .position(|item| item.eq_ignore_ascii_case(v.trim()))
            {
                put(&mut o, k, i);
            }
        }
    }
    o
}
/// These rows were in a file of their own, dlss5.ini, before they were options of settings.ini: what the player had goes over there, once.
pub(super) fn load(path: &Path) {
    const DONE: &str = "# DLSS 5's settings are in settings.ini now.\n";
    let file = path.with_file_name("dlss5.ini");
    let Ok(old) = std::fs::read_to_string(&file) else { return };
    if old == DONE {
        return;
    }
    let had = decode(&old);
    let moved: Result<(), _> = SETTINGS.iter()
        .filter(|&&(row, key)| get(had, row) != default_index(row) && chosen(key).is_none())
        .try_for_each(|&(row, key)| crate::settings::choose(key, Some(get(had, row))));
    if let Err(e) = moved.and_then(|()| super::save(&file, DONE).map_err(|e| e.to_string())) {
        tracing::warn!("DLSS 5: its settings stay in dlss5.ini: {e}");
    }
}
pub(super) fn set(key: &str, index: Option<usize>) -> Result<(), String> {
    crate::settings::choose(setting(key).ok_or("Invalid neural option")?, index)
}
#[test]
fn every_neural_choice_is_one_of_its_setting() {
    for k in rows() {
        let key = setting(k).unwrap();
        // (Its choices are the row's, in their order.)
        let def = larp_game::settings::SETTINGS.iter().find(|s| s.key == key).unwrap();
        assert_eq!(def.choices.iter().map(|c| c.text.to_ascii_lowercase()).collect::<Vec<_>>(), choices(k).iter().map(|c| c.to_ascii_lowercase()).collect::<Vec<_>>());
        assert_eq!(def.target.layer_default().map(str::to_ascii_lowercase), Some(choices(k)[default_index(k)].to_ascii_lowercase()));
        // And an older file's are still read.
        for (i, choice) in choices(k).iter().enumerate().filter(|_| k != "enabled") {
            assert_eq!(get(decode(&format!("{k} = {choice}")), k), i);
        }
    }
    assert_eq!(decode("skin = nan\nintensity = 500%\npreset = 99"), DEFAULTS);
}
