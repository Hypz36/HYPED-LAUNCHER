// SPDX-License-Identifier: GPL-3.0-or-later
//! HYPED MODE: one choice for the most frames, taken back as easily.
//!
//! - `turbo` changes no picture setting. It turns on ways of the engine's own that do the same work with less of the
//!   processor and that the engine leaves off ([`TURBO`]). The project that wrote them says they change no picture; how
//!   much they give depends on the PC and nobody has published a measure, so the page offers to measure them here.
//! - `max` is `turbo` and a cheaper picture: a lower render size, no ray tracing extras, fewer people and cars.
//!
//! What was there before is kept, key by key. Going back restores a key only while it is still as this left it: what the
//! player changed afterwards is theirs.
//!
//! Left out on purpose, from the same list of the engine's (`scripts/medir/switches-tonight.json`): everything that touches
//! what the card synchronises, `SUSPECT_OPT_FENCE_WAIT` (noted there as slower on 8 cores), `SUSPECT_RESIDENCY_PRIORITY`
//! (the engine turns it off by itself under 10 GB) and `SUSPECT_DEFER_LISTS` (it crashes).

use crate::gpu::Pc;
use crate::home::{self, Home};
use crate::settings::{self, Change, OVERRIDES};
use crate::{engine, native_settings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use suspect_settings_core::toml::{migrate_in_place, UnifiedDoc, UnifiedValue};

pub const OFF: &str = "off";
pub const TURBO: &str = "turbo";
pub const MAX: &str = "max";

/// The engine's own switches: each reads "1" as on, once, when it starts.
pub const SWITCHES: [&str; 8] = [
    // Plans what a submission copies when the list closes, and not while it holds the lock every submission needs.
    "SUSPECT_HOST_OFFLOCK_PREP",
    // Finished allocators are given back by a thread of their own.
    "SUSPECT_SUBMIT_POST_OFFLOAD",
    // The report of every 5 seconds leaves the thread that shows the frames.
    "SUSPECT_ASYNC_METER",
    // The game's memory is read into buffers that are not filled with zeros first.
    "SUSPECT_SHADOW_FAST_LOOKUP",
    // Repeated searches of the same buffer within a draw are remembered.
    "SUSPECT_COPY_MEMO",
    // Views of placed buffers are written without counters that all the recording threads share.
    "SUSPECT_PLACED_BUFFER_FAST",
    // Ray tracing batches look for overlaps in a sorted list.
    "SUSPECT_BARRIERS_SORTED_RT",
    // New textures go into the card without the game's thread waiting for them.
    "SUSPECT_ASYNC_RESIDENT",
];

/// What `max` asks of Classic, by the options' own words. FPS mode takes the cheaper reflections, mirrors and lamp shadows with it.
const MAX_CLASSIC: &[(&str, &str)] = &[
    ("graphics.upscaler_mode", "perf"),
    ("graphics.ray_reconstruction", "off"),
    ("graphics.rr_raw", "off"),
    ("graphics.rt_ultra", "off"),
    ("graphics.latency_mode", "reflex_boost"),
    ("graphics.volumetrics_quality", "low"),
    ("graphics.motion_blur", "off"),
    ("suspect.ray_tracing", "off"),
    ("suspect.fps_mode", "max"),
];

/// The same for Native: only options that its own menu has as tried.
const MAX_NATIVE: &[(&str, &str)] = &[
    ("upscaler_mode", "performance"),
    ("ray_reconstruction", "off"),
    ("rr_raw", "off"),
    ("reflex", "boost"),
    ("ray_tracing", "off"),
    ("draw_distance", "80%"),
    ("motion_blur", "off"),
    ("crowd_density", "50%"),
    ("traffic_density", "50%"),
];

/// What this changed in one engine's settings, and what was there. `before` and `after` are its keys as a settings
/// file (Classic) or by their name (Native).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
struct Done {
    level: String,
    keys: Vec<(String, String)>,
    before: String,
    after: String,
    lines_before: BTreeMap<String, String>,
    lines_after: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
struct State {
    classic: Done,
    native: Done,
}

fn file(home: &Home) -> PathBuf {
    home.launcher().join("hyped.json")
}

/// A file that cannot be read is the mode turned off: nothing is known to take back.
fn load(home: &Home) -> State {
    std::fs::read(file(home)).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
}

fn save(home: &Home, state: &State) -> Result<(), String> {
    home::write_atomic(&file(home), &serde_json::to_vec_pretty(state).map_err(|e| e.to_string())?)
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Look {
    /// "classic" or "native": what is said is of the engine in use.
    pub engine: &'static str,
    pub level: String,
    /// The levels this engine has: Native has none of the switches.
    pub levels: &'static [&'static str],
    /// How many keys it changed, and how many of them the player has changed since.
    pub changed: usize,
    pub touched: usize,
    pub switches: Vec<&'static str>,
    /// Frame generation as the settings have it ("off", "2x"…), apart from the level: it is the player's to choose.
    pub frames: String,
    /// A game is open: nothing can be changed.
    pub running: bool,
}

/// The level in force: none once nothing of it is left (all the settings were reset, or another file was put there).
fn level(done: &Done, changed: usize, touched: usize) -> &'static str {
    match done.level.as_str() {
        _ if changed > 0 && touched == changed => OFF,
        TURBO => TURBO,
        MAX => MAX,
        _ => OFF,
    }
}

// ---- Classic: `suspect.toml` ----

/// The options back as they were, each only while it is as this left it.
fn undo(doc: &mut UnifiedDoc, done: &Done) {
    let (before, after) = (settings::parse(&done.before), settings::parse(&done.after));
    for (section, key) in &done.keys {
        if doc.get(section, key) == after.get(section, key) {
            settings::put(doc, section, key, before.get(section, key));
        }
    }
}

/// `doc` at `level`, and what was changed for it.
fn raise(home: &Home, doc: &mut UnifiedDoc, level: &str, rtx: bool) -> Result<Done, String> {
    migrate_in_place(doc);
    let was = doc.clone();
    if level != OFF {
        for name in SWITCHES {
            // One the player has set is theirs, whatever it says.
            if doc.section(OVERRIDES).all(|(k, _)| !k.trim().eq_ignore_ascii_case(name)) {
                doc.set(OVERRIDES, name, UnifiedValue::from("1"));
            }
        }
    }
    if level == MAX {
        let mut changes: Vec<Change> = MAX_CLASSIC.iter().map(|(id, word)| Change { id: (*id).into(), value: Some((*word).into()) }).collect();
        let upscaler = settings::find("graphics.upscaler").ok_or("settings_unknown")?.read(doc);
        if upscaler == "off" || (upscaler == "dlss" && !rtx) {
            changes.push(Change { id: "graphics.upscaler".into(), value: Some(if rtx { "dlss" } else { "fsr" }.into()) });
        }
        settings::change_in(home, doc, &changes)?;
        migrate_in_place(doc);
    }
    let (mut before, mut after) = (UnifiedDoc::new(), UnifiedDoc::new());
    let changed = settings::diff(&was, doc);
    for d in &changed {
        settings::put(&mut before, &d.section, &d.key, d.before.as_ref());
        settings::put(&mut after, &d.section, &d.key, d.after.as_ref());
    }
    Ok(Done { level: level.into(), keys: changed.into_iter().map(|d| (d.section, d.key)).collect(), before: before.to_toml(), after: after.to_toml(), ..Done::default() })
}

fn rtx(pc: &Pc) -> bool {
    pc.card.as_ref().is_some_and(|c| c.arch.rtx())
}

fn set_classic(home: &Home, pc: &Pc, to: &str) -> Result<(), String> {
    let mut state = load(home);
    let mut done = Done::default();
    settings::edit(home, "hyped", |doc| {
        migrate_in_place(doc);
        undo(doc, &state.classic);
        done = raise(home, doc, to, rtx(pc))?;
        Ok(())
    })?;
    state.classic = done;
    save(home, &state)
}

// ---- Native: the lines of its `settings.ini` ----

fn lines(home: &Home, pc: &Pc) -> Result<BTreeMap<String, String>, String> {
    Ok(native_settings::view(home, pc)?.rows.into_iter().map(|r| (r.id.to_string(), r.value)).collect())
}

fn set_native(home: &Home, pc: &Pc, to: &str) -> Result<(), String> {
    let mut state = load(home);
    let now = lines(home, pc)?;
    let mut next = now.clone();
    for (key, was) in &state.native.lines_before {
        if next.get(key) == state.native.lines_after.get(key) {
            next.insert(key.clone(), was.clone());
        }
    }
    let mut done = Done::default();
    if to == MAX {
        let mut wanted: Vec<(&str, &str)> = MAX_NATIVE.to_vec();
        let upscaler = next.get("upscaler").map(String::as_str).unwrap_or_default();
        if matches!(upscaler, "" | "off") || (upscaler == "dlss" && !rtx(pc)) {
            wanted.push(("upscaler", if rtx(pc) { "dlss" } else { "fsr" }));
        }
        done.level = MAX.into();
        // (What this card has no row for is left out.)
        for (key, word) in wanted {
            let Some(was) = next.get(key).filter(|was| was.as_str() != word).cloned() else { continue };
            next.insert(key.into(), word.into());
            done.lines_before.insert(key.into(), was);
            done.lines_after.insert(key.into(), word.into());
        }
    }
    let changes: Vec<native_settings::Change> = next.iter().filter(|(k, v)| now.get(*k) != Some(*v)).map(|(k, v)| native_settings::Change { key: k.clone(), value: v.clone() }).collect();
    native_settings::change(home, pc, &changes)?;
    state.native = done;
    save(home, &state)
}

// ---- what the window asks ----

pub fn look(home: &Home, pc: &Pc, native: bool) -> Result<Look, String> {
    let state = load(home);
    let running = !engine::running_game().is_empty();
    if native {
        let (now, done) = (lines(home, pc)?, state.native);
        let touched = done.lines_after.iter().filter(|(k, v)| now.get(*k) != Some(*v)).count();
        let frames = now.get("frame_generation").filter(|v| !v.is_empty()).cloned().unwrap_or_else(|| OFF.into());
        return Ok(Look { engine: "native", level: level(&done, done.lines_after.len(), touched).into(), levels: &[OFF, MAX], changed: done.lines_after.len(), touched, switches: Vec::new(), frames, running });
    }
    let doc = settings::load(&settings::path(home))?;
    let (done, after) = (&state.classic, settings::parse(&state.classic.after));
    let touched = done.keys.iter().filter(|(s, k)| doc.get(s, k) != after.get(s, k)).count();
    let frames = settings::find("graphics.fg_multiplier").map(|d| d.read(&doc)).unwrap_or_default();
    Ok(Look { engine: "classic", level: level(done, done.keys.len(), touched).into(), levels: &[OFF, TURBO, MAX], changed: done.keys.len(), touched, switches: SWITCHES.to_vec(), frames, running })
}

pub fn set(home: &Home, pc: &Pc, native: bool, to: &str) -> Result<Look, String> {
    if !engine::running_game().is_empty() {
        return Err("settings_running".into());
    }
    let to = match to {
        OFF => OFF,
        MAX => MAX,
        TURBO if !native => TURBO,
        _ => return Err(format!("settings_value:{to}")),
    };
    if native { set_native(home, pc, to)? } else { set_classic(home, pc, to)? }
    look(home, pc, native)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{features, Arch, Card, NVIDIA};
    use crate::home::scratch::Scratch;

    fn pc(arch: Arch) -> Pc {
        let card = Card { name: "NVIDIA GeForce".into(), vendor: NVIDIA, arch, vram_mb: 8018, feature_level_12: true, mesh_shaders: true, ray_tracing: 11, ..Card::default() };
        Pc { features: features(Some(&card), Some(true)), card: Some(card), hags: Some(true), ..Pc::default() }
    }

    fn with(name: &str, text: &str) -> Scratch {
        let s = Scratch::new(name);
        std::fs::create_dir_all(s.0.data()).unwrap();
        std::fs::write(settings::path(&s.0), text).unwrap();
        s
    }
    fn doc(home: &Home) -> UnifiedDoc {
        settings::load(&settings::path(home)).unwrap()
    }
    fn word(home: &Home, id: &str) -> String {
        settings::find(id).unwrap().read(&doc(home))
    }
    fn switches(home: &Home) -> Vec<(String, String)> {
        doc(home).section(OVERRIDES).map(|(k, v)| (k.to_string(), v.scalar_text().unwrap_or_default())).collect()
    }

    /// Every switch is one the engine reads, off by default, and one that a comparison may set.
    #[test]
    fn the_switches_are_the_engines_own_and_off_by_default() {
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-gpu/src");
        let flags = std::fs::read_to_string(crates.join("perf_flags.rs")).unwrap();
        let memo = std::fs::read_to_string(crates.join("descriptor/host.rs")).unwrap();
        for name in SWITCHES {
            assert!(!settings::refused_variable(name), "{name}");
            if name == "SUSPECT_COPY_MEMO" {
                assert!(memo.contains("parse_copy_memo(std::env::var(\"SUSPECT_COPY_MEMO\")") && memo.contains("default off / `0`"));
                continue;
            }
            // By its name in the function that reads it, or by the constant that has it.
            let constant = flags.lines().find_map(|l| l.strip_prefix("pub(crate) const ")?.split_once(": &str = ").filter(|(_, v)| *v == format!("\"{name}\";")).map(|(c, _)| c.to_string()));
            let read = |arg: &str| flags.split("env_bool_default_off(").skip(1).any(|c| c.split(')').next().unwrap_or_default().contains(arg));
            assert!(read(&format!("\"{name}\"")) || constant.is_some_and(|c| read(&c)), "{name} is no switch that is off by default");
        }
    }

    #[test]
    fn every_word_of_max_is_one_of_its_option() {
        for (id, word) in MAX_CLASSIC {
            assert!(settings::find(id).unwrap_or_else(|| panic!("{id}")).value(word).is_some(), "{id} = {word}");
            assert!(settings::shown().any(|d| d.id() == *id), "{id} is on no page");
        }
    }

    #[test]
    fn turbo_changes_no_picture_setting_and_goes_back_to_the_very_file() {
        let s = with("hyped-turbo", "[graphics]\nupscaler_mode = \"quality\"\nray_reconstruction = true\n[suspect]\ncrowd_density = \"85%\"\n[overrides]\nSUSPECT_COPY_MEMO = \"0\"\n");
        let home = &s.0;
        settings::edit(home, "change", |d| { d.set("graphics", "vignette", UnifiedValue::Bool(false)); Ok(()) }).unwrap();
        let before = doc(home);
        let seen = set(home, &pc(Arch::Ampere), false, TURBO).unwrap();
        assert_eq!((seen.level.as_str(), seen.changed, seen.touched), (TURBO, 7, 0));
        let after = doc(home);
        assert!(settings::diff(&before, &after).iter().all(|d| d.section == OVERRIDES), "only switches");
        let on = switches(home);
        assert_eq!(on.len(), 8);
        // The one the player had turned off stays off.
        assert!(on.iter().all(|(k, v)| v == if k == "SUSPECT_COPY_MEMO" { "0" } else { "1" }), "{on:?}");
        assert_eq!(set(home, &pc(Arch::Ampere), false, OFF).unwrap().level, OFF);
        assert!(settings::diff(&before, &doc(home)).is_empty(), "as it was");
    }

    #[test]
    fn max_lowers_the_picture_and_every_way_back_gives_the_players_own() {
        let s = with("hyped-max", "[graphics]\nupscaler = \"dlss\"\nupscaler_mode = \"quality\"\nray_reconstruction = true\nrr_raw = true\nrt_ultra = \"crisp\"\nreflection_quality = \"ultra\"\n[suspect]\nray_tracing = \"full\"\n");
        let home = &s.0;
        settings::edit(home, "change", |d| { d.set("graphics", "vignette", UnifiedValue::Bool(false)); Ok(()) }).unwrap();
        let before = doc(home);
        for way in [&[MAX, OFF][..], &[TURBO, MAX, OFF], &[MAX, TURBO, OFF], &[MAX, MAX, OFF]] {
            for level in way {
                set(home, &pc(Arch::Ampere), false, level).unwrap();
                let picture = settings::diff(&before, &doc(home)).iter().any(|d| d.section != OVERRIDES);
                assert_eq!(picture, *level == MAX, "{way:?} at {level}");
                if *level == MAX {
                    for (id, wanted) in MAX_CLASSIC {
                        assert_eq!(word(home, id), *wanted, "{id}");
                    }
                    assert_eq!(word(home, "graphics.upscaler"), "dlss");
                }
            }
            assert!(settings::diff(&before, &doc(home)).is_empty(), "{way:?}: {:?}", settings::told(&before, &doc(home)));
        }
    }

    #[test]
    fn what_the_player_changed_afterwards_stays() {
        let s = with("hyped-own", "[graphics]\nupscaler_mode = \"quality\"\n");
        let home = &s.0;
        set(home, &pc(Arch::Ampere), false, MAX).unwrap();
        settings::change(home, &[Change { id: "graphics.upscaler_mode".into(), value: Some("balanced".into()) }]).unwrap();
        settings::set_variable(home, "SUSPECT_ASYNC_METER", None).unwrap();
        let seen = look(home, &pc(Arch::Ampere), false).unwrap();
        assert_eq!((seen.level.as_str(), seen.touched), (MAX, 2));
        set(home, &pc(Arch::Ampere), false, OFF).unwrap();
        assert_eq!(word(home, "graphics.upscaler_mode"), "balanced");
        assert_eq!(word(home, "suspect.fps_mode"), "off");
        assert!(switches(home).is_empty(), "{:?}", switches(home));
        // Everything reset by hand: the mode is no longer said to be on.
        set(home, &pc(Arch::Ampere), false, TURBO).unwrap();
        for name in SWITCHES {
            settings::set_variable(home, name, None).unwrap();
        }
        assert_eq!(look(home, &pc(Arch::Ampere), false).unwrap().level, OFF);
    }

    #[test]
    fn a_card_without_dlss_upscales_with_fsr() {
        for (arch, had, gets) in [(Arch::TuringGtx, "off", "fsr"), (Arch::TuringGtx, "dlss", "fsr"), (Arch::Ada, "off", "dlss"), (Arch::Ada, "xess", "xess")] {
            let s = with(&format!("hyped-upscaler-{had}-{gets}"), &format!("[graphics]\nupscaler = \"{had}\"\n"));
            set(&s.0, &pc(arch), false, MAX).unwrap();
            assert_eq!(word(&s.0, "graphics.upscaler"), gets, "{arch:?} {had}");
            set(&s.0, &pc(arch), false, OFF).unwrap();
            assert_eq!(word(&s.0, "graphics.upscaler"), had);
        }
    }

    #[test]
    fn a_word_that_is_no_level_changes_nothing() {
        let s = with("hyped-word", "[graphics]\nupscaler_mode = \"quality\"\n");
        let before = std::fs::read(settings::path(&s.0)).unwrap();
        assert!(set(&s.0, &pc(Arch::Ada), false, "ultra").is_err());
        assert!(set(&s.0, &pc(Arch::Ada), true, TURBO).is_err(), "Native has none of the switches");
        assert_eq!(std::fs::read(settings::path(&s.0)).unwrap(), before);
        assert!(!file(&s.0).exists());
    }

    #[test]
    fn native_goes_down_and_back_line_by_line() {
        let s = Scratch::new("hyped-native");
        let home = &s.0;
        let pc = pc(Arch::Ampere);
        native_settings::change(home, &pc, &[("upscaler", "dlss"), ("upscaler_mode", "quality"), ("crowd_density", "125%")].map(|(k, v)| native_settings::Change { key: k.into(), value: v.into() })).unwrap();
        let before = lines(home, &pc).unwrap();
        let seen = set(home, &pc, true, MAX).unwrap();
        assert_eq!((seen.engine, seen.level.as_str(), seen.touched), ("native", MAX, 0));
        let low = lines(home, &pc).unwrap();
        for (key, wanted) in MAX_NATIVE {
            assert_eq!(low[*key], *wanted, "{key}");
        }
        native_settings::change(home, &pc, &[native_settings::Change { key: "traffic_density".into(), value: "75%".into() }]).unwrap();
        assert_eq!(look(home, &pc, true).unwrap().touched, 1);
        set(home, &pc, true, OFF).unwrap();
        let mut wanted = before;
        wanted.insert("traffic_density".into(), "75%".into());
        assert_eq!(lines(home, &pc).unwrap(), wanted);
    }
}
