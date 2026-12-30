// SPDX-License-Identifier: GPL-3.0-or-later
//! HYPED MODE: one choice for the most frames, taken back as easily.
//!
//! - `turbo` changes no picture setting. It turns on ways of the engine's own that do the same work with less of the
//!   processor and that the engine leaves off ([`TURBO`]). The project that wrote them says they change no picture; how
//!   much they give depends on the PC and nobody has published a measure, so the page offers to measure them here.
//! - `max` is `turbo` and a cheaper picture: no ray tracing extras, fewer people and cars, and, by this PC, the render size,
//!   the distances and what goes into the card's memory ([`fit`], from the engine's own rules in `adaptive.rs`).
//! - `low` is for a card with 4 GB: everything that takes the card's memory and can be done without is off or at its least
//!   ([`LOW_CLASSIC`], [`LOW_NATIVE`]). A larger card is held to what such a card gives a game ([`GIVEN_MB`]). It has a second
//!   step for a PC on which the first is still too much ([`LIGHTER_CLASSIC`], [`LIGHTER_NATIVE`]).
//!
//! With any of them the game also goes first on the processor (`first.rs`).
//!
//! What was there before is kept, key by key. Going back restores a key only while it is still as this left it: what the
//! player changed afterwards is theirs.
//!
//! Left out on purpose, from the same list of the engine's (`scripts/medir/switches-tonight.json`): everything that touches
//! what the card synchronises, `SUSPECT_OPT_FENCE_WAIT` (noted there as slower on 8 cores), `SUSPECT_RESIDENCY_PRIORITY`
//! (the engine turns it off by itself under 10 GB) and `SUSPECT_DEFER_LISTS` (it crashes).

use crate::gpu::{Card, Pc};
use crate::home::{self, Home};
use crate::settings::{self, Change, OVERRIDES};
use crate::{engine, native_settings, vram};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use suspect_settings_core::adaptive::{self, Machine, Preference, Tier, LEAST_LINES};
use suspect_settings_core::toml::{migrate_in_place, UnifiedDoc, UnifiedValue};

pub const OFF: &str = "off";
pub const TURBO: &str = "turbo";
pub const MAX: &str = "max";
pub const LOW: &str = "low";
/// What the window asks for to get `low` with its second step.
pub const LIGHTER: &str = "lighter";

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

/// What `max` asks of Classic on every PC, by the options' own words. FPS mode takes the cheaper reflections, mirrors and
/// lamp shadows with it. The rest goes by the PC: [`fit`].
const MAX_CLASSIC: &[(&str, &str)] = &[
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
    ("ray_reconstruction", "off"),
    ("rr_raw", "off"),
    ("reflex", "boost"),
    ("ray_tracing", "off"),
    ("motion_blur", "off"),
    ("crowd_density", "50%"),
    ("traffic_density", "50%"),
];

/// A card with less than this is one of 4 GB. (Drivers say 3935 to 4096 MB; the next larger ones have 5 or 6 GB.)
const SMALL_MB: u64 = 4800;
/// What Windows gives a game of a card with 4 GB: 3187 MB of 3935, in the log of a player of Suspect Native.
const GIVEN_MB: u64 = 3200;
/// By this the engine takes a larger card for one of 4 GB: its blocks, its caches and its streaming go by it.
const AS_CARD: (&str, &str) = ("SUSPECT_TEST_DEDICATED_MB", "4096");
/// The one of [`SWITCHES`] that `low` leaves out: it brings textures into the card beside the drawing, and a card that is
/// full has no room to do that in.
const NOT_LOW: &str = "SUSPECT_ASYNC_RESIDENT";

/// What `low` asks of Classic on every card, by the options' own words, on top of [`MAX_CLASSIC`]. The size, the console and
/// 30 frames a second are those of Suspect's own preset for low-end cards, one size smaller; its streaming budget stays the
/// engine's own, which goes by the card: under it textures go missing and the game can end (`pager.rs`, "The loan").
const LOW_CLASSIC: &[(&str, &str)] = &[
    ("meta.console", "series-s"),
    ("display.resolution", "1280x720"),
    // No structures for rays: they are memory the picture can do without.
    ("suspect.host_ray_tracing", "off"),
    ("graphics.rt_gi_ultra", "off"),
    // Both take hundreds of MB of the card.
    ("graphics.fg_multiplier", "off"),
    ("graphics.dlss_nr", "off"),
    ("graphics.depth_of_field", "off"),
    ("suspect.texture_thinning", "on"),
    ("suspect.vram_zones", "early"),
];

/// The options of `low` that are never made heavier than the player has them, in Classic's words, and what the second step
/// makes of them.
const LOW_LEAST: [(&str, &str, &str); 6] = [
    ("graphics.upscaler_mode", "balanced", "perf"),
    ("graphics.texture_detail", "2 levels down", "2 levels down"),
    ("suspect.draw_scale", "40%", "30%"),
    ("suspect.crowd_density", "25%", "10%"),
    ("suspect.traffic_density", "25%", "10%"),
    ("display.frame_rate", "30", "30"),
];
/// What only the second step asks.
const LIGHTER_CLASSIC: &[(&str, &str)] = &[("graphics.directional_shadow_quality", "low"), ("graphics.view_distance", "0.75")];

/// The same for Native, on top of [`MAX_NATIVE`]. `""`: the engine's own, which goes by the card.
const LOW_NATIVE: &[(&str, &str)] = &[
    ("resolution", "1280x720"),
    ("frame_generation", "off"),
    ("neural_rendering", "off"),
    ("depth_of_field", "off"),
    ("nvapi_cvv", "off"),
    ("stream_budget", ""),
];
const LOW_LEAST_NATIVE: [(&str, &str, &str); 6] = [
    ("upscaler_mode", "balanced", "performance"),
    ("texture_detail", "2 levels down", "2 levels down"),
    ("draw_distance", "40%", "30%"),
    ("crowd_density", "25%", "10%"),
    ("traffic_density", "25%", "10%"),
    ("frame_rate", "30", "30"),
];

/// How heavy a word of one of the options of [`LOW_LEAST`] is, beside the others of that option.
fn weight(id: &str, word: &str) -> Option<u32> {
    // (Its words are also those of a distance: "70%".)
    if id.ends_with("upscaler_mode") {
        return MODES.iter().position(|m| m.0 == word || m.1 == Some(word)).map(|i| i as u32);
    }
    if let Some(level) = TEXTURES.iter().rev().position(|t| *t == word) {
        return Some(level as u32);
    }
    match word.trim_end_matches('%').parse::<f64>() {
        // (No limit of frames is the heaviest.)
        Ok(n) if n > 0.0 || word.ends_with('%') => Some((n * 100.0) as u32),
        _ => None,
    }
}

/// Whether the card is one that `low` is made for. One that nobody could ask is not known to be.
pub fn small(card: Option<&Card>) -> bool {
    card.is_some_and(|c| (1..SMALL_MB).contains(&c.vram_mb))
}

/// Whether a larger card is to be held to 4 GB.
fn held(card: Option<&Card>) -> bool {
    card.is_some_and(|c| c.vram_mb >= SMALL_MB)
}

/// The upscaler's modes from the fastest, as Classic and as Native say them (`None`: it has none), with the part of each
/// side that is drawn.
const MODES: [(&str, Option<&str>, f32); 7] = [
    ("ultra-perf", Some("ultra performance"), 1.0 / 3.0),
    ("perf", Some("performance"), 0.5),
    ("balanced", Some("balanced"), 0.58),
    ("quality", Some("quality"), 2.0 / 3.0),
    ("70%", None, 0.7),
    ("ultra-quality", Some("ultra quality"), 0.77),
    ("native", Some("native"), 1.0),
];
/// The fastest mode falls apart in motion sooner than the others: only where it still draws this much, which is at 4K.
const LEAST_LINES_ULTRA: f32 = 720.0;
/// Under it the objects' distance does not go down any more (`own_fields.rs`), and only more small ones are left out.
const NEAREST: &str = "50%";
const TEXTURES: [&str; 3] = ["full", "1 level down", "2 levels down"];
/// The part of the card's memory a card of 8 GB or less lets the game fill, as the engine's own profile for them.
const FILL: &str = "85";

/// What `max` asks of a PC beyond what it asks of all.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fit {
    /// The place in [`MODES`].
    mode: usize,
    distance: &'static str,
    /// The place in [`TEXTURES`].
    textures: usize,
    /// A card that fills: 8 GB or less.
    small: bool,
}

/// By the engine's own rules (`adaptive.rs`): how many lines a picture needs, which card is how fast and what fits in it.
/// They are starting points from the PC's facts, not measurements, as they say there.
fn fit(pc: &Machine) -> Fit {
    let tier = Tier::of(pc.vram_mb);
    let drawn = |part: f32| part * pc.height as f32;
    let least = |i: usize| if i == 0 { LEAST_LINES_ULTRA } else { LEAST_LINES };
    let mode = match pc.height {
        0 => 1,
        _ => MODES.iter().enumerate().position(|(i, m)| drawn(m.2) >= least(i) - 0.5).unwrap_or(MODES.len() - 1),
    };
    // The faster the card, the more the processor is what holds it back: at the most frames the tuner's distance for the
    // fastest play is the furthest, and never the whole one.
    let said = adaptive::plan(pc, Preference::Competitive).advice.into_iter().find(|a| a.key == "draw_scale").map_or(NEAREST, |a| a.value);
    let distance = if percent(said) <= 50 || (1..=12).contains(&pc.threads) { NEAREST } else { "60%" };
    let textures = match tier {
        // (A card nobody could ask keeps its textures.)
        _ if pc.vram_mb == 0 => 0,
        Tier::Essential => 2,
        Tier::Performance | Tier::Balanced => 1,
        _ => 0,
    };
    Fit { mode, distance, textures, small: tier <= Tier::Balanced && pc.vram_mb > 0 }
}

/// The round of [`fit`]'s rules: a `max` chosen by an earlier one is chosen again ([`renew`]).
const ROUND: u32 = 2;

fn percent(word: &str) -> u32 {
    word.trim_end_matches('%').parse().unwrap_or(100)
}

/// `wanted` in place of `had`, unless the player already has something as light or lighter: `max` never adds work.
fn lighter<'a>(had: &str, wanted: &'a str, weight: impl Fn(&str) -> Option<u32>) -> Option<&'a str> {
    match (weight(had), weight(wanted)) {
        (Some(had), Some(wanted)) if had <= wanted => None,
        _ => Some(wanted),
    }
}

/// What this changed in one engine's settings, and what was there. `before` and `after` are its keys as a settings
/// file (Classic) or by their name (Native).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
struct Done {
    level: String,
    /// The round of rules it was chosen by ([`ROUND`]); none in a file of 1.0 and 1.1.
    round: u32,
    /// `low` with its second step.
    lighter: bool,
    /// Seconds since 1970 of the choice: only a game after it says anything of it.
    at: u64,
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
    /// The options it changed, by the name each engine has for them, with the word before and the one now.
    pub chosen: Vec<(String, String, String)>,
    /// How many keys it changed, and how many of them the player has changed since.
    pub changed: usize,
    pub touched: usize,
    pub switches: Vec<&'static str>,
    /// Frame generation as the settings have it ("off", "2x"…), apart from the level: it is the player's to choose.
    pub frames: String,
    /// A game is open: nothing can be changed.
    pub running: bool,
    /// `low` with its second step, and when the level was chosen.
    pub lighter: bool,
    pub since: u64,
    /// This engine's card is one that `low` is made for.
    pub small: bool,
}

/// The level in force: none once nothing of it is left (all the settings were reset, or another file was put there).
fn level(done: &Done, changed: usize, touched: usize) -> &'static str {
    match done.level.as_str() {
        _ if changed > 0 && touched == changed => OFF,
        TURBO => TURBO,
        MAX => MAX,
        LOW => LOW,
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
fn raise(home: &Home, doc: &mut UnifiedDoc, level: &str, pc: &Pc) -> Result<Done, String> {
    let (rtx, low) = (rtx(pc), level == LOW || level == LIGHTER);
    migrate_in_place(doc);
    let was = doc.clone();
    if level != OFF {
        for name in SWITCHES {
            // One the player has set is theirs, whatever it says.
            if doc.section(OVERRIDES).all(|(k, _)| !k.trim().eq_ignore_ascii_case(name)) && !(low && name == NOT_LOW) {
                doc.set(OVERRIDES, name, UnifiedValue::from("1"));
            }
        }
    }
    if level == MAX || low {
        let mut changes: Vec<Change> = MAX_CLASSIC.iter().map(|(id, word)| Change { id: (*id).into(), value: Some((*word).into()) }).collect();
        let upscaler = settings::find("graphics.upscaler").ok_or("settings_unknown")?.read(doc);
        if upscaler == "off" || (upscaler == "dlss" && !rtx) {
            changes.push(Change { id: "graphics.upscaler".into(), value: Some(if rtx { "dlss" } else { "fsr" }.into()) });
        }
        if low {
            changes.extend(lowest(doc, pc, level == LIGHTER)?);
            if held(pc.card.as_ref()) && doc.section(OVERRIDES).all(|(k, _)| !k.trim().eq_ignore_ascii_case(AS_CARD.0)) {
                doc.set(OVERRIDES, AS_CARD.0, UnifiedValue::from(AS_CARD.1));
            }
        } else {
            changes.extend(fitted(doc, pc)?);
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
    Ok(Done { level: if low { LOW } else { level }.into(), round: ROUND, lighter: level == LIGHTER, at: home::now(), keys: changed.into_iter().map(|d| (d.section, d.key)).collect(), before: before.to_toml(), after: after.to_toml(), ..Done::default() })
}

/// [`fit`] as Classic's options, for what is chosen in `doc` now.
fn fitted(doc: &UnifiedDoc, pc: &Pc) -> Result<Vec<Change>, String> {
    let word = |id: &str| settings::find(id).map(|d| d.read(doc)).ok_or_else(|| format!("settings_unknown:{id}"));
    let card = pc.card.clone().unwrap_or_default();
    let chosen = word("display.resolution")?;
    let mut machine = vram::machine(pc, &card, Some(&chosen));
    let small = fit(&machine).small;
    // The lighter console for a card that fills, as Native starts them. Not on a wider screen: only the larger console's
    // picture takes its shape by itself.
    let wide = machine.width * 9 > machine.height * 20;
    let light = small && !wide && machine.height > 0;
    if light && chosen == "match_monitor" && machine.height > 1440 {
        // (`run.rs`, `resolve_match_monitor`: the lighter console draws no more than this for a screen of 4K.)
        (machine.width, machine.height) = (2560, 1440);
    }
    let fit = fit(&machine);
    let mode = |w: &str| MODES.iter().position(|m| m.0 == w).map(|i| i as u32);
    let textures = |w: &str| TEXTURES.iter().rev().position(|t| *t == w).map(|i| i as u32);
    let mut out = Vec::new();
    let mut ask = |id: &str, to: Option<&str>| out.extend(to.map(|to| Change { id: id.into(), value: Some(to.into()) }));
    ask("graphics.upscaler_mode", lighter(&word("graphics.upscaler_mode")?, MODES[fit.mode].0, mode));
    ask("suspect.draw_scale", lighter(&word("suspect.draw_scale")?, fit.distance, |w| Some(percent(w))));
    ask("graphics.texture_detail", lighter(&word("graphics.texture_detail")?, TEXTURES[fit.textures], textures));
    if fit.small && word("graphics.vram_limit")? == "off" {
        ask("graphics.vram_limit", Some(FILL));
    }
    if light {
        ask("meta.console", Some("series-s"));
    }
    Ok(out)
}

/// What `low` asks of Classic for what is chosen in `doc` now.
fn lowest(doc: &UnifiedDoc, pc: &Pc, lighter_too: bool) -> Result<Vec<Change>, String> {
    let word = |id: &str| settings::find(id).map(|d| d.read(doc)).ok_or_else(|| format!("settings_unknown:{id}"));
    let ask = |id: &str, to: &str| Change { id: id.into(), value: Some(to.into()) };
    let mut out: Vec<Change> = LOW_CLASSIC.iter().chain(LIGHTER_CLASSIC.iter().filter(|_| lighter_too)).map(|(id, to)| ask(id, to)).collect();
    for (id, first, second) in LOW_LEAST {
        out.extend(lighter(&word(id)?, if lighter_too { second } else { first }, |w| weight(id, w)).map(|to| ask(id, to)));
    }
    // A budget of the player's own that is no larger is theirs.
    let number = |id: &str| word(id).map(|w| w.parse::<u64>().unwrap_or(0));
    let (stream, card) = (number("graphics.stream_budget")?, number("graphics.card_budget")?);
    if held(pc.card.as_ref()) {
        if card == 0 || card > GIVEN_MB {
            out.push(ask("graphics.card_budget", &GIVEN_MB.to_string()));
        }
        // What the engine takes by itself where a card gives so much: half of it (`pager.rs`, `auto_stream_budget_for`).
        if stream == 0 || stream > GIVEN_MB / 2 {
            out.push(ask("graphics.stream_budget", &(GIVEN_MB / 2).to_string()));
        }
    } else if stream > GIVEN_MB / 2 {
        out.push(ask("graphics.stream_budget", "0"));
    }
    Ok(out)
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
        done = raise(home, doc, to, pc)?;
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
    let low = to == LOW || to == LIGHTER;
    if to == MAX || low {
        let mut wanted: Vec<(&str, &str)> = MAX_NATIVE.to_vec();
        let had = |key: &str| next.get(key).map(String::as_str).unwrap_or_default();
        if low {
            wanted.retain(|(key, _)| !LOW_LEAST_NATIVE.iter().any(|l| l.0 == *key));
            wanted.extend(LOW_NATIVE);
            wanted.extend(LOW_LEAST_NATIVE.iter().filter_map(|(key, first, second)| lighter(had(key), if to == LIGHTER { second } else { first }, |w| weight(key, w)).map(|word| (*key, word))));
            // Without a limit it keeps more free on a small card by itself, so only a larger one gets one.
            if held(pc.native_card.as_ref().or(pc.card.as_ref())) {
                wanted.push(("card_budget", "4096"));
            }
        }
        let resolution = had("resolution").replace([' ', '×'], "");
        let fit = fit(&vram::machine(pc, &pc.native_card.clone().or_else(|| pc.card.clone()).unwrap_or_default(), Some(&resolution)));
        let mode = |w: &str| MODES.iter().position(|m| m.1 == Some(w)).map(|i| i as u32);
        let textures = |w: &str| TEXTURES.iter().rev().position(|t| *t == w).map(|i| i as u32);
        if !low {
            wanted.extend(MODES[fit.mode].1.and_then(|to| lighter(had("upscaler_mode"), to, mode)).map(|to| ("upscaler_mode", to)));
            wanted.extend(lighter(had("draw_distance"), fit.distance, |w| Some(percent(w))).map(|to| ("draw_distance", to)));
            wanted.extend(lighter(had("texture_detail"), TEXTURES[fit.textures], textures).map(|to| ("texture_detail", to)));
        }
        let upscaler = next.get("upscaler").map(String::as_str).unwrap_or_default();
        if matches!(upscaler, "" | "off") || (upscaler == "dlss" && !rtx(pc)) {
            wanted.push(("upscaler", if rtx(pc) { "dlss" } else { "fsr" }));
        }
        (done.level, done.round, done.lighter, done.at) = (if low { LOW } else { MAX }.into(), ROUND, to == LIGHTER, home::now());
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
        let chosen = done.lines_after.iter().map(|(k, v)| (k.clone(), done.lines_before.get(k).cloned().unwrap_or_default(), v.clone())).collect();
        return Ok(Look { engine: "native", level: level(&done, done.lines_after.len(), touched).into(), levels: &[OFF, MAX, LOW], chosen, changed: done.lines_after.len(), touched, switches: Vec::new(), frames, running, lighter: done.lighter, since: done.at, small: small(pc.native_card.as_ref().or(pc.card.as_ref())) });
    }
    let doc = settings::load(&settings::path(home))?;
    let (done, after) = (&state.classic, settings::parse(&state.classic.after));
    let touched = done.keys.iter().filter(|(s, k)| doc.get(s, k) != after.get(s, k)).count();
    let frames = settings::find("graphics.fg_multiplier").map(|d| d.read(&doc)).unwrap_or_default();
    Ok(Look { engine: "classic", level: level(done, done.keys.len(), touched).into(), levels: &[OFF, TURBO, MAX, LOW], chosen: chosen(done), changed: done.keys.len(), touched, switches: SWITCHES.to_vec(), frames, running, lighter: done.lighter, since: done.at, small: small(pc.card.as_ref()) })
}

/// The options `done` changed, with their words: what the engine's preset is called afterwards is no choice of this.
fn chosen(done: &Done) -> Vec<(String, String, String)> {
    let (before, after) = (settings::parse(&done.before), settings::parse(&done.after));
    let ids: std::collections::BTreeSet<String> = done.keys.iter().filter(|(s, k)| s != OVERRIDES && (s.as_str(), k.as_str()) != ("meta", "profile")).map(|(s, k)| format!("{s}.{k}")).collect();
    // (One written down as what it already was is no change.)
    ids.into_iter().filter_map(|id| settings::find(&id).map(|d| (id, d.read(&before), d.read(&after)))).filter(|(_, was, now)| was != now).collect()
}

/// Max FPS chosen by an earlier version's rules is chosen again by these, once, and only while all of it is still as it was
/// left: who changed an option of it since has a picture of their own.
pub fn renew(home: &Home, pc: &Pc, native: bool) {
    let state = load(home);
    let done = if native { &state.native } else { &state.classic };
    if done.level != MAX || done.round >= ROUND || pc.card.is_none() && pc.native_card.is_none() {
        return;
    }
    if look(home, pc, native).is_ok_and(|l| l.level == MAX && l.touched == 0 && !l.running) {
        // (One that cannot be written stays as it was, and is tried the next time.)
        let _ = set(home, pc, native, MAX);
    }
}

/// The level the window opens in, before its page has asked: what was last chosen for the engine in use.
pub fn heat(home: &Home) -> &'static str {
    let state = load(home);
    let done = if home::Config::load(home).engine == crate::native::NATIVE { state.native } else { state.classic };
    level(&done, 0, 0)
}

/// Whether a game started now is to go first (`first.rs`).
pub fn hot(home: &Home, pc: &Pc, native: bool) -> bool {
    look(home, pc, native).is_ok_and(|l| l.level != OFF)
}

pub fn set(home: &Home, pc: &Pc, native: bool, to: &str) -> Result<Look, String> {
    if !engine::running_game().is_empty() {
        return Err("settings_running".into());
    }
    let to = match to {
        OFF => OFF,
        MAX => MAX,
        LOW => LOW,
        LIGHTER => LIGHTER,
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

    fn screen(name: &str, vram_mb: u64, (width, height): (u32, u32), threads: u32) -> Pc {
        let mut pc = pc(Arch::Ampere);
        pc.card = pc.card.map(|c| Card { name: format!("NVIDIA GeForce {name}"), vram_mb, budget_mb: vram_mb * 9 / 10, ..c });
        Pc { width, height, threads, ..pc }
    }

    #[test]
    fn max_goes_by_the_card_the_screen_and_the_processor() {
        // The render size, the distance, the textures, and whether the card fills.
        for (name, vram, size, threads, wanted) in [
            ("GTX 1650", 3962, (1920, 1080), 8, ("perf", "50%", "2 levels down", true)),
            ("RTX 3070", 8018, (1920, 1080), 12, ("perf", "50%", "1 level down", true)),
            ("RTX 4070 SUPER", 12_072, (2560, 1440), 16, ("perf", "50%", "full", false)),
            ("RTX 5070 Ti", 16_048, (3840, 2160), 24, ("ultra-perf", "50%", "full", false)),
            ("RTX 4090", 24_142, (3840, 2160), 24, ("ultra-perf", "60%", "full", false)),
            ("RTX 3060", 12_072, (1600, 900), 16, ("quality", "50%", "full", false)),
            ("RTX 4090", 24_142, (0, 0), 0, ("perf", "60%", "full", false)),
            ("", 0, (1280, 720), 0, ("ultra-quality", "50%", "full", false)),
        ] {
            let pc = screen(name, vram, size, threads);
            let f = fit(&vram::machine(&pc, pc.card.as_ref().unwrap(), None));
            assert_eq!((MODES[f.mode].0, f.distance, TEXTURES[f.textures], f.small), wanted, "{name} at {size:?}");
        }
        // Every word of it is one of the option's, for both engines.
        for (classic, native, part) in MODES {
            assert!(settings::find("graphics.upscaler_mode").unwrap().value(classic).is_some() && part <= 1.0, "{classic}");
            assert!(native.is_none_or(|n| native_settings::view(&Scratch::new("hyped-modes").0, &pc(Arch::Ampere)).unwrap().rows.iter().any(|r| r.id == "upscaler_mode" && r.choices.iter().any(|c| c == n))), "{native:?}");
        }
        for (id, words) in [("suspect.draw_scale", &["50%", "60%"][..]), ("graphics.texture_detail", &TEXTURES), ("graphics.vram_limit", &[FILL]), ("meta.console", &["series-s"])] {
            for w in words {
                assert!(settings::find(id).unwrap().value(w).is_some(), "{id} = {w}");
            }
        }
    }

    #[test]
    fn a_card_that_fills_gets_the_lighter_console_and_a_wide_screen_keeps_its_shape() {
        for (vram, size, wanted) in [
            (8018, (1920, 1080), ("series-s", "85", "perf")),
            // The lighter console draws 1440 lines at most for a screen of 4K.
            (8018, (3840, 2160), ("series-s", "85", "perf")),
            (8018, (3440, 1440), ("series-x", "85", "perf")),
            (16_048, (3840, 2160), ("series-x", "off", "ultra-perf")),
        ] {
            let s = with(&format!("hyped-console-{vram}-{}", size.0), "[graphics]\nupscaler_mode = \"quality\"\n");
            let (home, pc) = (&s.0, screen("RTX 3070", vram, size, 12));
            let seen = set(home, &pc, false, MAX).unwrap();
            assert_eq!((word(home, "meta.console").as_str(), word(home, "graphics.vram_limit").as_str(), word(home, "graphics.upscaler_mode").as_str()), wanted, "{vram} MB at {size:?}");
            // What it did is said, each option once and with the word before.
            assert!(seen.chosen.contains(&("suspect.draw_scale".into(), "100%".into(), "50%".into())), "{:?}", seen.chosen);
            assert!(seen.chosen.iter().all(|(id, was, now)| was != now && settings::find(id).is_some()), "{:?}", seen.chosen);
            assert!(hot(home, &pc, false));
            assert!(set(home, &pc, false, OFF).unwrap().chosen.is_empty() && !hot(home, &pc, false));
            assert_eq!((word(home, "meta.console"), word(home, "graphics.vram_limit"), word(home, "suspect.draw_scale")), ("series-x".into(), "off".into(), "100%".into()));
        }
    }

    #[test]
    fn a_max_of_an_earlier_version_is_chosen_again_once_and_never_over_the_players_own() {
        let s = with("hyped-renew", "[graphics]\nupscaler_mode = \"quality\"\n");
        let (home, small, large) = (&s.0, screen("RTX 4080", 16_048, (1920, 1080), 16), screen("RTX 4080", 16_048, (3840, 2160), 16));
        let older = || {
            let mut state = load(home);
            state.classic.round = 0;
            save(home, &state).unwrap();
        };
        renew(home, &large, false);
        assert_eq!(word(home, "graphics.upscaler_mode"), "quality", "nothing was chosen");
        set(home, &small, false, MAX).unwrap();
        renew(home, &large, false);
        assert_eq!(word(home, "graphics.upscaler_mode"), "perf", "by the rules of today: left alone");
        older();
        renew(home, &large, false);
        assert_eq!((word(home, "graphics.upscaler_mode").as_str(), load(home).classic.round), ("ultra-perf", ROUND));
        older();
        settings::edit(home, "change", |d| { d.set("suspect", "draw_scale", UnifiedValue::from("90%")); Ok(()) }).unwrap();
        renew(home, &small, false);
        assert_eq!((word(home, "graphics.upscaler_mode").as_str(), word(home, "suspect.draw_scale").as_str()), ("ultra-perf", "90%"));
        // The way back is still to what the player had first.
        set(home, &large, false, OFF).unwrap();
        assert_eq!((word(home, "graphics.upscaler_mode").as_str(), word(home, "suspect.draw_scale").as_str()), ("quality", "90%"));
    }

    /// Every option of `low` is there under its name, takes its word, and can be seen by the player.
    #[test]
    fn every_word_of_low_is_one_of_its_option() {
        let least = LOW_LEAST.iter().flat_map(|(id, a, b)| [(id, a), (id, b)]);
        for (id, word) in LOW_CLASSIC.iter().chain(LIGHTER_CLASSIC).map(|(id, w)| (id, w)).chain(least) {
            let def = settings::find(id).unwrap_or_else(|| panic!("{id}"));
            assert_eq!(def.value(word).and_then(|v| def.word(&v)).as_deref(), Some(*word), "{id} = {word}");
            assert!(settings::shown().any(|d| d.id() == **id), "{id} is on no page");
        }
        let rows = native_settings::view(&Scratch::new("hyped-low-words").0, &pc(Arch::Ampere)).unwrap().rows;
        let least = LOW_LEAST_NATIVE.iter().flat_map(|(id, a, b)| [(id, a), (id, b)]);
        for (id, word) in LOW_NATIVE.iter().chain(&[("card_budget", "4096")]).map(|(id, w)| (id, w)).chain(least) {
            let row = rows.iter().find(|r| r.id == *id).unwrap_or_else(|| panic!("{id}"));
            assert!(word.is_empty() || row.choices.iter().any(|c| c == word), "{id} = {word}: {:?}", row.choices);
        }
        // The variable is one the engine reads, whatever the build.
        let memory = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-gpu/src/cardmem.rs")).unwrap();
        assert!(memory.contains(&format!("std::env::var_os(\"{}\")?", AS_CARD.0)) && !settings::refused_variable(AS_CARD.0) && SWITCHES.contains(&NOT_LOW));
    }

    fn variable(home: &Home, name: &str) -> Option<String> {
        switches(home).into_iter().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    #[test]
    fn a_card_of_4_gb_gives_up_what_takes_its_memory_and_keeps_what_the_engine_knows_better() {
        let own = "[graphics]\nupscaler_mode = \"quality\"\nfg_multiplier = \"2x\"\nstream_budget = 3600\n[suspect]\ndraw_scale = \"70%\"\n";
        let s = with("hyped-low", own);
        let (home, card) = (&s.0, screen("RTX 3050 Laptop GPU", 3935, (1920, 1080), 12));
        let first = doc(home);
        let seen = set(home, &card, false, LOW).unwrap();
        assert_eq!((seen.level.as_str(), seen.small, seen.lighter, seen.levels), (LOW, true, false, &[OFF, TURBO, MAX, LOW][..]));
        for (id, now) in [
            ("display.resolution", "1280x720"), ("display.frame_rate", "30"), ("graphics.upscaler_mode", "balanced"), ("graphics.fg_multiplier", "off"),
            ("graphics.texture_detail", "2 levels down"), ("suspect.host_ray_tracing", "off"), ("suspect.draw_scale", "40%"), ("suspect.crowd_density", "25%"),
            ("meta.console", "series-s"),
            // The engine's own budgets, by what Windows really gives: a smaller one starves the game, a larger one fills the card.
            ("graphics.stream_budget", "0"), ("graphics.card_budget", "0"),
        ] {
            assert_eq!(word(home, id), now, "{id}");
        }
        assert_eq!((variable(home, AS_CARD.0), variable(home, NOT_LOW), variable(home, SWITCHES[0])), (None, None, Some("1".into())));
        assert!(hot(home, &card, false) && heat(home) == LOW);

        // Its second step, and back to the first.
        let seen = set(home, &card, false, LIGHTER).unwrap();
        assert!(seen.level == LOW && seen.lighter && seen.since > 0);
        assert_eq!((word(home, "graphics.upscaler_mode").as_str(), word(home, "suspect.crowd_density").as_str(), word(home, "graphics.directional_shadow_quality").as_str()), ("perf", "10%", "low"));
        assert!(!set(home, &card, false, LOW).unwrap().lighter);
        assert_eq!((word(home, "graphics.upscaler_mode").as_str(), word(home, "graphics.directional_shadow_quality").as_str()), ("balanced", "default"));

        // Max FPS after it is Max FPS, and off is what was there first.
        assert_eq!(set(home, &card, false, MAX).unwrap().level, MAX);
        assert_eq!((word(home, "display.resolution").as_str(), word(home, "suspect.host_ray_tracing").as_str()), ("match_monitor", "hardware"));
        set(home, &card, false, OFF).unwrap();
        for (id, before) in [("graphics.fg_multiplier", "2x"), ("graphics.stream_budget", "3600"), ("suspect.draw_scale", "70%"), ("display.frame_rate", "0"), ("graphics.upscaler_mode", "quality")] {
            assert_eq!(word(home, id), before, "{id}");
        }
        assert!(settings::diff(&first, &doc(home)).iter().all(|d| d.section == "meta") && switches(home).is_empty(), "{}", doc(home).to_toml());
    }

    #[test]
    fn a_larger_card_is_held_to_what_one_of_4_gb_gives() {
        for vram in [6144, 8018, 16_048, 24_142] {
            let s = with(&format!("hyped-low-{vram}"), "");
            let (home, card) = (&s.0, screen("RTX 4080", vram, (3840, 2160), 16));
            assert!(!set(home, &card, false, LOW).unwrap().small);
            assert_eq!((word(home, "graphics.card_budget").as_str(), word(home, "graphics.stream_budget").as_str(), variable(home, AS_CARD.0).as_deref()), ("3200", "1600", Some("4096")), "{vram}");
            set(home, &card, false, OFF).unwrap();
            assert_eq!((word(home, "graphics.card_budget").as_str(), word(home, "graphics.stream_budget").as_str(), variable(home, AS_CARD.0)), ("0", "0", None));
        }
        // A card nobody could ask is neither: the engine goes by what it finds.
        let s = with("hyped-low-unknown", "");
        set(&s.0, &screen("", 0, (1920, 1080), 8), false, LOW).unwrap();
        assert_eq!((word(&s.0, "graphics.card_budget"), variable(&s.0, AS_CARD.0)), ("0".into(), None));
    }

    #[test]
    fn low_never_adds_work_to_what_the_player_has() {
        let own = [("graphics.upscaler_mode", "ultra-perf"), ("suspect.draw_scale", "20%"), ("suspect.crowd_density", "0%"), ("suspect.traffic_density", "10%"), ("display.frame_rate", "24"), ("graphics.stream_budget", "1200"), ("graphics.card_budget", "3000")];
        let s = with("hyped-low-lighter", "[graphics]\nupscaler_mode = \"ultra-perf\"\nstream_budget = 1200\ncard_budget = 3000\n[suspect]\ndraw_scale = \"20%\"\ncrowd_density = \"0%\"\ntraffic_density = \"10%\"\n[display]\nframe_rate = 24\n");
        for to in [LOW, LIGHTER] {
            set(&s.0, &screen("RTX 3070", 8018, (1920, 1080), 12), false, to).unwrap();
            for (id, word_) in own {
                assert_eq!(word(&s.0, id), word_, "{id} in {to}");
            }
        }
    }

    #[test]
    fn low_of_native_leaves_the_budgets_of_a_small_card_to_it() {
        for (vram, budget) in [(3935, ""), (8018, "4096")] {
            let s = Scratch::new(&format!("hyped-low-native-{vram}"));
            let (home, mut card) = (&s.0, screen("RTX 3050 Laptop GPU", vram, (1920, 1080), 12));
            card.native_card = card.card.clone();
            let before = lines(home, &card).unwrap();
            let seen = set(home, &card, true, LOW).unwrap();
            assert_eq!((seen.level.as_str(), seen.levels, seen.small), (LOW, &[OFF, MAX, LOW][..], vram == 3935));
            let now = lines(home, &card).unwrap();
            for (key, word) in [("resolution", "1280x720"), ("ray_tracing", "off"), ("texture_detail", "2 levels down"), ("draw_distance", "40%"), ("crowd_density", "25%"), ("frame_rate", "30"), ("upscaler_mode", "balanced"), ("card_budget", budget), ("stream_budget", "")] {
                assert_eq!(now[key], word, "{key} at {vram}");
            }
            assert_eq!(lines(home, &card).unwrap()["upscaler"], "dlss");
            set(home, &card, true, LIGHTER).unwrap();
            assert_eq!((lines(home, &card).unwrap()["upscaler_mode"].as_str(), lines(home, &card).unwrap()["traffic_density"].as_str()), ("performance", "10%"));
            set(home, &card, true, OFF).unwrap();
            assert_eq!(lines(home, &card).unwrap(), before);
        }
    }

    #[test]
    fn max_never_adds_work_to_what_the_player_has() {
        let s = with("hyped-lighter", "[graphics]\nupscaler_mode = \"ultra-perf\"\ntexture_detail = \"2 levels down\"\nvram_limit = \"70\"\n[suspect]\ndraw_scale = \"30%\"\n");
        let home = &s.0;
        set(home, &screen("RTX 3070", 8018, (1920, 1080), 12), false, MAX).unwrap();
        for (id, own) in [("graphics.upscaler_mode", "ultra-perf"), ("graphics.texture_detail", "2 levels down"), ("graphics.vram_limit", "70"), ("suspect.draw_scale", "30%")] {
            assert_eq!(word(home, id), own, "{id}");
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
