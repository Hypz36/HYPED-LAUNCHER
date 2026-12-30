// SPDX-License-Identifier: GPL-3.0-or-later
//! What an engine shows of itself, in the launcher's look: its name, its mark, its colours, its icon and what Windows
//! says of the file. Bytes in, bytes out: nothing else of the program is touched, so it runs as fast as it was made.
//!
//! No address is written down here. Each thing is found by what it is (a colour of the engine's palette where a
//! panel is drawn, the outline of its mark, a text and the place that says how long it is), so it holds for the next
//! engine too; what is not found stays as it is. The papers of the engine (its licence, its notice, whose work it is)
//! are not touched, and the file says that it was changed and of what it was made.

use iced_x86::{Decoder, DecoderOptions, Instruction, Mnemonic, OpKind, Register};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The engine's colours (its own palette, the same in every panel) and the launcher's for each.
const COLOURS: [([u8; 3], [u8; 3]); 34] = [
    ([0x02, 0x03, 0x07], [0x0F, 0x05, 0x04]), // the veil; text on the accent
    ([0x05, 0x0C, 0x16], [0x1E, 0x0D, 0x0B]), // ink: a header, a foot, under a graph
    ([0x09, 0x17, 0x27], [0x2C, 0x17, 0x15]), // iron: a panel
    ([0x0E, 0x22, 0x3B], [0x3A, 0x21, 0x1E]), // oxide: its upper edge
    ([0x0B, 0x1C, 0x31], [0x33, 0x1B, 0x18]), // a question over it
    ([0x13, 0x2F, 0x52], [0x4A, 0x26, 0x21]), // the chosen row
    ([0x19, 0x29, 0x3F], [0x33, 0x20, 0x1D]),
    ([0x2A, 0x3C, 0x55], [0x5F, 0x3A, 0x34]), // a line
    ([0x3A, 0x4D, 0x68], [0x69, 0x44, 0x3C]), // an empty track
    ([0x6F, 0x8B, 0xA8], [0xB5, 0x7F, 0x72]), // the rim of a control
    ([0x8A, 0xA3, 0xBE], [0xC7, 0x9A, 0x8D]),
    ([0x60, 0x91, 0xA9], [0xB4, 0x60, 0x2A]), // around the old menu
    ([0x9A, 0xE2, 0xFF], [0xFF, 0x8A, 0x1F]), // the accent
    ([0x7D, 0xC6, 0xEB], [0xFF, 0x7A, 0x2E]),
    ([0x5F, 0xA9, 0xD6], [0xFF, 0x6A, 0x3D]), // its deeper tone
    ([0xF8, 0xFA, 0xFF], [0xFF, 0xF1, 0xE8]), // text
    ([0xC3, 0xD1, 0xE4], [0xE8, 0xCB, 0xBF]),
    ([0x93, 0xA3, 0xBB], [0xC4, 0xA2, 0x97]),
    ([0xCC, 0xDD, 0xF3], [0xFF, 0xD9, 0xC4]), // the foot of the first button
    ([0xC1, 0xD5, 0xEF], [0xFF, 0xD9, 0xC4]),
    ([0xF2, 0xD2, 0x9B], [0xFF, 0xD1, 0x66]), // waits
    ([0xF2, 0xA0, 0xA8], [0xFF, 0x9C, 0xA8]), // wrong
    // The parts of the memory bar.
    ([0x3A, 0x78, 0xB0], [0xB3, 0x41, 0x2A]),
    ([0x7F, 0x90, 0xA8], [0x9C, 0x7F, 0x78]),
    ([0x6C, 0x7F, 0xDB], [0xC2, 0x4E, 0x8C]),
    ([0x4F, 0xB5, 0xC4], [0xD9, 0xA4, 0x41]),
    ([0x8E, 0xD9, 0xDC], [0xF6, 0xC0, 0x8A]),
    ([0xDC, 0xF1, 0xFF], [0xFF, 0xE7, 0xC2]),
    ([0x5E, 0x86, 0x9C], [0x8E, 0x5A, 0x78]),
    ([0xC2, 0x9A, 0x6B], [0x7F, 0xA3, 0x6B]),
    ([0xA3, 0x9F, 0xA8], [0xA8, 0x9F, 0x9B]),
    ([0xA8, 0xB8, 0xE8], [0xE8, 0x9A, 0xB8]),
    ([0x44, 0x56, 0x70], [0x63, 0x48, 0x42]),
    ([0x5C, 0x6C, 0x84], [0x7F, 0x5F, 0x57]),
];
/// Three small numbers in a row: a colour only where others are.
const DARKEST: [u8; 3] = COLOURS[0].0;
const TRACK: [u8; 3] = COLOURS[8].0;
const ACCENT: [u8; 3] = COLOURS[12].0;

/// The launcher's page colour and its ink: the box shown while the pipelines are made is the launcher's face.
const FIELD: [u8; 3] = [0xF2, 0x45, 0x2D];
const INK: [u8; 3] = [0x1E, 0x0D, 0x0B];
const GLOW: [u8; 3] = [0xFF, 0xF1, 0xE8];
/// Of that box: letters drawn one by one, as many as the engine's own name has.
const BOX_OLD: &[u8; 15] = b"SUSPECT CLASSIC";
const BOX_NEW: &[u8; 15] = b"HYPED  LAUNCHER";

/// The first points of the engine's mark in its box of 42 by 46, by which it is found, and how many each of its two
/// pieces has.
const MARK_OLD: [(f32, f32); 6] = [(41.00, 4.00), (39.52, 3.01), (37.70, 2.18), (35.58, 1.52), (33.21, 1.06), (30.64, 0.78)];
const MARK_POINTS: usize = 41;
/// The launcher's H in that box: its body, and the two slices of its left leg (joined by a line without a width).
const H_BODY: [(f32, f32); 15] = [
    (3.13, 21.25), (29.50, 23.00), (2.48, 24.76), (1.29, 31.08), (12.67, 31.90), (13.56, 27.13), (26.91, 27.13), (24.87, 38.00),
    (36.40, 38.00), (42.00, 8.00), (30.47, 8.00), (28.45, 18.88), (15.10, 18.88), (15.99, 14.10), (4.31, 14.92),
];
const H_SLICES: [(f32, f32); 10] = [
    (5.60, 8.00), (17.13, 8.00), (16.17, 13.15), (4.79, 12.33), (0.81, 33.67), (12.49, 32.85), (11.53, 38.00), (0.00, 38.00), (0.81, 33.67), (4.79, 12.33),
];

/// The mark of the window that Native shows before the game: one piece, drawn a second time turned half round. Where it
/// starts, then six sides, each with two handles and an end.
const PIECE_OLD: [(f32, f32); 7] = [(41.0, 4.0), (35.0, -1.0), (16.0, -1.0), (7.0, 9.0), (0.0, 17.0), (4.0, 22.0), (12.0, 24.0)];
const PIECE_NEW: [(f32, f32); 7] = [(6.4, 8.0), (17.6, 8.0), (15.7, 18.6), (36.5, 22.6), (14.6, 27.6), (12.0, 38.0), (0.6, 38.0)];

/// The name in the engine's window, before its own ("Classic 3.1.0").
const WINDOW: &[u8] = b"HYPED LAUNCHER ";

/// What was changed, by kind.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Changes {
    pub colours: usize,
    pub words: usize,
    pub mark: bool,
    pub first_box: bool,
    pub window: bool,
    pub icons: usize,
    pub version: bool,
}

struct Section {
    name: [u8; 8],
    at: u32,
    file: usize,
    size: usize,
}

struct Program {
    base: u64,
    sections: Vec<Section>,
    /// Beginning and end of each function, in their order.
    functions: Vec<(u32, u32)>,
    resources: Option<u32>,
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

impl Program {
    fn read(b: &[u8]) -> Option<Program> {
        let pe = u32_at(b, 0x3C)? as usize;
        if b.get(..2)? != b"MZ" || b.get(pe..pe + 4)? != b"PE\0\0" || u16_at(b, pe + 4)? != 0x8664 {
            return None;
        }
        let (count, optional) = (u16_at(b, pe + 6)? as usize, u16_at(b, pe + 20)? as usize);
        let head = pe + 24;
        if u16_at(b, head)? != 0x20B {
            return None;
        }
        let base = u64_at(b, head + 24)?;
        let directory = |n: usize| Some((u32_at(b, head + 112 + n * 8)?, u32_at(b, head + 116 + n * 8)?));
        let sections: Vec<Section> = (0..count)
            .map(|n| {
                let s = head + optional + n * 40;
                Some(Section { name: b.get(s..s + 8)?.try_into().ok()?, at: u32_at(b, s + 12)?, file: u32_at(b, s + 20)? as usize, size: u32_at(b, s + 16)? as usize })
            })
            .collect::<Option<_>>()?;
        if sections.iter().any(|s| s.file.checked_add(s.size).is_none_or(|end| end > b.len())) {
            return None;
        }
        let mut p = Program { base, sections, functions: Vec::new(), resources: directory(2).map(|d| d.0).filter(|d| *d != 0) };
        let (table, bytes) = directory(3)?;
        let from = p.file(table)?;
        p.functions = b
            .get(from..from + bytes as usize)?
            .chunks_exact(12)
            .filter_map(|f| Some((u32_at(f, 0)?, u32_at(f, 4)?)))
            .filter(|(start, end)| start < end && p.file(*start).is_some() && p.file(end - 1).is_some())
            .collect();
        p.functions.sort_unstable();
        Some(p)
    }

    fn file(&self, at: u32) -> Option<usize> {
        self.sections.iter().find(|s| at >= s.at && ((at - s.at) as usize) < s.size).map(|s| s.file + (at - s.at) as usize)
    }

    fn at(&self, file: usize) -> Option<u32> {
        self.sections.iter().find(|s| file >= s.file && file - s.file < s.size).map(|s| s.at + (file - s.file) as u32)
    }

    fn section(&self, name: &[u8]) -> Option<&Section> {
        self.sections.iter().find(|s| s.name.starts_with(name) && s.name[name.len()..].iter().all(|c| *c == 0))
    }
}

/// A number in an instruction: where it is in the file, how many bytes, and what it is put into.
#[derive(Clone, Copy)]
struct Number {
    file: usize,
    size: usize,
    value: u64,
    /// The instruction's place in its function.
    nth: usize,
    /// (base, index, displacement) of memory.
    memory: Option<(Register, Register, u64)>,
    register: Register,
    compare: bool,
}

/// What a `lea` points at: (the place of its four bytes in the file, where the next instruction is).
#[derive(Clone, Copy)]
struct Points {
    file: usize,
    next: u32,
    function: usize,
    nth: usize,
}

struct Code {
    /// By function.
    numbers: BTreeMap<usize, Vec<Number>>,
    points: HashMap<u32, Vec<Points>>,
    /// The functions that each calls.
    calls: HashMap<usize, HashSet<u32>>,
}

fn read_code(b: &[u8], p: &Program) -> Code {
    let mut code = Code { numbers: BTreeMap::new(), points: HashMap::new(), calls: HashMap::new() };
    let mut i = Instruction::default();
    for (n, (start, end)) in p.functions.iter().enumerate() {
        let Some(from) = p.file(*start) else { continue };
        let Some(bytes) = b.get(from..from + (end - start) as usize) else { continue };
        let mut d = Decoder::with_ip(64, bytes, p.base + u64::from(*start), DecoderOptions::NONE);
        let mut nth = 0;
        while d.can_decode() {
            d.decode_out(&mut i);
            nth += 1;
            let file = from + (i.ip() - p.base - u64::from(*start)) as usize;
            if i.mnemonic() == Mnemonic::Lea && i.is_ip_rel_memory_operand() {
                let to = i.ip_rel_memory_address().wrapping_sub(p.base) as u32;
                code.points.entry(to).or_default().push(Points { file: file + d.get_constant_offsets(&i).displacement_offset(), next: (i.next_ip() - p.base) as u32, function: n, nth });
                continue;
            }
            if i.mnemonic() == Mnemonic::Call && i.op0_kind() == OpKind::NearBranch64 {
                code.calls.entry(n).or_default().insert(i.near_branch64().wrapping_sub(p.base) as u32);
                continue;
            }
            // (`or`: a colour to which how much of it covers is added as it is drawn)
            if i.op_count() != 2 || !matches!(i.mnemonic(), Mnemonic::Mov | Mnemonic::Cmp | Mnemonic::Or) {
                continue;
            }
            let size = match i.op1_kind() {
                OpKind::Immediate8 | OpKind::Immediate8to16 | OpKind::Immediate8to32 | OpKind::Immediate8to64 => 1,
                OpKind::Immediate16 => 2,
                OpKind::Immediate32 | OpKind::Immediate32to64 => 4,
                OpKind::Immediate64 => 8,
                _ => continue,
            };
            let memory = (i.op0_kind() == OpKind::Memory).then(|| (i.memory_base(), i.memory_index(), i.memory_displacement64()));
            code.numbers.entry(n).or_default().push(Number {
                file: file + d.get_constant_offsets(&i).immediate_offset(),
                size,
                value: i.immediate(1),
                nth,
                memory,
                register: if memory.is_none() { i.op0_register() } else { Register::None },
                compare: i.mnemonic() == Mnemonic::Cmp,
            });
        }
    }
    code
}

/// The bytes to be written, by their place in the file. Two that differ for one place are a mistake: neither is.
#[derive(Default)]
struct Writes {
    bytes: BTreeMap<usize, u8>,
    clash: bool,
}

impl Writes {
    fn put(&mut self, at: usize, bytes: &[u8]) {
        for (n, byte) in bytes.iter().enumerate() {
            self.clash |= self.bytes.insert(at + n, *byte).is_some_and(|before| before != *byte);
        }
    }

    /// Over what was put there: the box shown first is all of one colour less.
    fn over(&mut self, at: usize, bytes: &[u8]) {
        for (n, byte) in bytes.iter().enumerate() {
            self.bytes.insert(at + n, *byte);
        }
    }
}

fn new_colour(of: [u8; 3]) -> Option<[u8; 3]> {
    COLOURS.iter().find(|(old, _)| *old == of).map(|(_, new)| *new)
}

/// A colour as the numbers of one function have it: whole in one of them, or two bytes in one and the third in another.
struct Colour {
    old: [u8; 3],
    /// Where each of its three bytes is.
    places: [usize; 3],
    /// Whole, beside a fourth byte that says how much of it covers (or that it is one).
    fourth: Option<u8>,
    in_memory: bool,
}

fn colours_of(numbers: &[Number]) -> Vec<Colour> {
    let mut out = Vec::new();
    for n in numbers {
        let v = n.value.to_le_bytes();
        match n.size {
            4 | 8 => {
                for from in (0..n.size).step_by(4) {
                    let old = [v[from], v[from + 1], v[from + 2]];
                    if new_colour(old).is_some() {
                        let at = n.file + from;
                        out.push(Colour { old, places: [at, at + 1, at + 2], fourth: Some(v[from + 3]), in_memory: n.memory.is_some() });
                    }
                }
            }
            2 if !n.compare => {
                let third = |c: &[u8; 3]| {
                    // (the nearest: another colour may be put into the same place on another way through)
                    numbers.iter().filter(|t| {
                        t.size == 1 && !t.compare && t.value as u8 == c[2] && t.nth.abs_diff(n.nth) <= 14 && match (n.memory, t.memory) {
                            (Some(two), Some(one)) => (two.0, two.1) == (one.0, one.1) && one.2 == two.2.wrapping_add(2),
                            // (held in two registers: the pair is told by its nearness)
                            (None, None) => t.nth.abs_diff(n.nth) <= 2,
                            _ => false,
                        }
                    }).min_by_key(|t| t.nth.abs_diff(n.nth))
                };
                if let Some((old, one)) = COLOURS.iter().filter(|(c, _)| c[..2] == v[..2]).find_map(|(c, _)| Some((*c, third(c)?))) {
                    out.push(Colour { old, places: [n.file, n.file + 1, one.file], fourth: None, in_memory: n.memory.is_some() });
                }
            }
            _ => {}
        }
    }
    out
}

fn paint(code: &Code, w: &mut Writes) -> usize {
    let mut done = 0;
    for numbers in code.numbers.values() {
        let found = colours_of(numbers);
        // One alone could be any number: it has to look like a colour that is put somewhere.
        let kinds: HashSet<[u8; 3]> = found.iter().map(|c| c.old).collect();
        for c in &found {
            let sure = kinds.len() > 1 || c.old != DARKEST && (found.len() > 1 || c.in_memory && c.fourth.is_none_or(|f| matches!(f, 0 | 1 | 0x14 | 0xFF))) || c.old == DARKEST && c.fourth == Some(0xFF);
            let Some(new) = new_colour(c.old).filter(|_| sure) else { continue };
            for (place, byte) in c.places.iter().zip(new) {
                w.put(*place, &[byte]);
            }
            done += 1;
        }
    }
    done
}

/// Every place where `what` begins in `within`.
fn places(b: &[u8], within: std::ops::Range<usize>, what: &[u8]) -> Vec<usize> {
    let (mut out, mut from) = (Vec::new(), within.start);
    while let Some(next) = find(&b[from..within.end], what) {
        out.push(from + next);
        from += next + 1;
    }
    out
}

fn find(b: &[u8], what: &[u8]) -> Option<usize> {
    let (first, rest) = what.split_first()?;
    let mut from = 0;
    loop {
        let next = from + b.get(from..)?.iter().position(|c| c == first)?;
        if b.get(next + 1..next + 1 + rest.len()) == Some(rest) {
            return Some(next);
        }
        from = next + 1;
    }
}

/// The runs of three colours that the panels are filled with, kept together as four bytes each.
fn paint_runs(b: &[u8], data: &Section, w: &mut Writes) -> usize {
    let within = data.file..data.file + data.size;
    let mut done = 0;
    let known = |at: usize| new_colour([b[at], b[at + 1], b[at + 2]]);
    for first in [[0x0E, 0x22, 0x3B], [0x9A, 0xE2, 0xFF]] {
        for at in places(b, within.clone(), &first) {
            let Some(run) = b.get(at..at + 12) else { continue };
            if run[3] < 0x40 || run[3] != run[7] || run[3] != run[11] {
                continue;
            }
            if let (Some(one), Some(two), Some(three)) = (known(at), known(at + 4), known(at + 8)) {
                w.put(at, &one);
                w.put(at + 4, &two);
                w.put(at + 8, &three);
                done += 3;
            }
        }
    }
    done
}

fn points_as_bytes(points: &[(f32, f32)]) -> Vec<u8> {
    points.iter().flat_map(|(x, y)| [x.to_le_bytes(), y.to_le_bytes()].concat()).collect()
}

/// The mark: two pieces of as many points as the engine's have, the last of each said again.
fn mark(b: &[u8], data: &Section, w: &mut Writes) -> bool {
    let within = data.file..data.file + data.size;
    let found = places(b, within, &points_as_bytes(&MARK_OLD));
    let mut done = false;
    for at in found {
        // The other piece is the first turned half round.
        let other = at + MARK_POINTS * 8;
        let first = b.get(other..other + 8).map(|p| (f32::from_le_bytes(p[..4].try_into().unwrap()), f32::from_le_bytes(p[4..].try_into().unwrap())));
        if first != Some((42.0 - MARK_OLD[0].0, 46.0 - MARK_OLD[0].1)) || b.len() < other + MARK_POINTS * 8 {
            continue;
        }
        for (place, piece) in [(at, &H_BODY[..]), (other, &H_SLICES[..])] {
            let last = *piece.last().unwrap();
            let whole: Vec<(f32, f32)> = piece.iter().copied().chain(std::iter::repeat(last)).take(MARK_POINTS).collect();
            w.put(place, &points_as_bytes(&whole));
        }
        // The three tones that run over it in the first box: its ink there.
        if at >= 12 && b[at - 12..at] == [0xFF, 0xFF, 0xFF, 0xFF, 0xC1, 0xD5, 0xEF, 0xFF, 0xF8, 0xFA, 0xFF, 0xFF] {
            w.over(at - 12, &[INK[0], INK[1], INK[2], 0xFF].repeat(3));
        }
        done = true;
    }
    done
}

/// Native's own mark, in the window before the game: straight sides, whose handles are their ends.
fn piece(b: &[u8], data: &Section, w: &mut Writes) -> bool {
    let found = places(b, data.file..data.file + data.size, &points_as_bytes(&PIECE_OLD));
    let sides: Vec<(f32, f32)> = PIECE_NEW.windows(2).flat_map(|p| [p[0], p[1], p[1]]).collect();
    let whole = [&PIECE_NEW[..1], &sides].concat();
    for at in &found {
        w.put(*at, &points_as_bytes(&whole));
    }
    !found.is_empty()
}

/// The box shown first, while the pipelines are made: the letters of the name, and the launcher's red and ink.
fn first_box(b: &[u8], p: &Program, code: &Code, w: &mut Writes) -> bool {
    let mut done = false;
    for (function, numbers) in &code.numbers {
        // One letter after another into the same place, the name twice: once to measure it and once to draw it.
        let mut by_place: HashMap<(Register, Register, u64), Vec<&Number>> = HashMap::new();
        for n in numbers.iter().filter(|n| matches!(n.size, 1 | 4) && !n.compare && (0x20..0x7F).contains(&n.value)) {
            if let Some(place) = n.memory {
                by_place.entry(place).or_default().push(n);
            }
        }
        for letters in by_place.values() {
            let text: Vec<u8> = letters.iter().map(|n| n.value as u8).collect();
            let runs = places(&text, 0..text.len(), BOX_OLD);
            if runs.is_empty() {
                continue;
            }
            for (letter, new) in runs.iter().flat_map(|run| letters[*run..run + BOX_OLD.len()].iter().zip(BOX_NEW)) {
                w.put(letter.file, &[*new]);
            }
            done = true;
        }
        if !done {
            continue;
        }
        // All that it says is ink. The line around it and the light on its upper edge go, as the launcher has none.
        for c in colours_of(numbers) {
            let at = c.places[0];
            match c.fourth {
                Some(0xFF) => w.over(at, &INK),
                Some(_) => w.over(at, &[FIELD[0], FIELD[1], FIELD[2], 0]),
                None => {}
            }
        }
        // Its bar, which the small note over the game has too: ink, and what is done of it as light as can be.
        for other in code.calls.get(function).into_iter().flatten() {
            let Ok(n) = p.functions.binary_search_by_key(other, |f| f.0) else { continue };
            let bar = code.numbers.get(&n).map(|n| colours_of(n)).unwrap_or_default();
            if bar.len() <= 8 && bar.iter().any(|c| c.old == TRACK) && bar.iter().any(|c| c.old == ACCENT) {
                for c in &bar {
                    let new = if c.old == TRACK { INK } else { GLOW };
                    c.places.iter().zip(new).for_each(|(at, byte)| w.over(*at, &[byte]));
                }
            }
        }
        // Its ground and its corners.
        let (start, end) = p.functions[*function];
        for (to, from) in &code.points {
            if !from.iter().any(|f| f.next > start && f.next <= end) {
                continue;
            }
            if let Some(at) = p.file(*to).filter(|at| b.get(*at..at + 4) == Some(&[0x0E, 0x22, 0x3B, 0xFF])) {
                w.over(at, &[FIELD[0], FIELD[1], FIELD[2], 0xFF].repeat(3));
            }
        }
        for n in numbers.iter().filter(|n| n.size == 4 && n.memory.is_some() && n.value as u32 == 16.0f32.to_bits()) {
            w.over(n.file, &2.0f32.to_le_bytes());
        }
        break;
    }
    done
}

/// `text` with the launcher's name where it has the engine's: never longer. None where nothing is to be changed.
fn renamed(text: &str) -> Option<String> {
    // Whose work it is, the name of the driver's profile (by which it is found again), folders and addresses.
    const STAYS: [&str; 11] = ["shader heap", "GPL", "GNU", "opyright", "NOTICE", "CREDITS", "github.com/DKSus", "VIctory", "DKSus", "AppData", "free software"];
    if STAYS.iter().any(|s| text.contains(s)) {
        return None;
    }
    // The police's stars, as the game calls them.
    if text.contains("uspect star") {
        return Some(text.replace("Suspect star", "Wanted star").replace("suspect star", "wanted star"));
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut changed = false;
    while !rest.is_empty() {
        let before = out.chars().next_back();
        let apart = before.is_none_or(|c| !c.is_alphanumeric() && !matches!(c, '_' | '\\' | '/' | '.' | '%' | '`' | '-'));
        let name = ["SUSPECT NATIVE", "Suspect Native", "SUSPECT CLASSIC", "Suspect Classic", "SUSPECT", "Suspect", "suspect ("].iter().find(|n| {
            rest.starts_with(**n) && apart && (n.ends_with('(') || !rest[n.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '\\' | '/' | '.') && !rest[n.len()..].starts_with(". ") && rest.len() != n.len() + 1))
        });
        if let Some(name) = name {
            out += match *name {
                "SUSPECT" | "Suspect" => "HYPED",
                "suspect (" => "HYPED (",
                _ => "HYPED LAUNCHER",
            };
            rest = &rest[name.len()..];
            changed = true;
        } else {
            let c = rest.chars().next()?;
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    (changed && out.len() <= text.len()).then_some(out)
}

/// The texts of the menus: each stands in a table by its place and its length.
fn words(b: &[u8], p: &Program, code: &Code, w: &mut Writes) -> usize {
    let tables: Vec<&Section> = [&b".rdata"[..], b".data"].iter().filter_map(|n| p.section(n)).collect();
    let Some(data) = p.section(b".rdata") else { return 0 };
    let (low, high) = (p.base + u64::from(data.at), p.base + u64::from(data.at) + data.size as u64);
    // (where a text begins, how long it is, where its length is written)
    let mut entries: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
    for s in tables {
        for at in (s.file..(s.file + s.size).saturating_sub(16)).step_by(8) {
            let (Some(to), Some(long)) = (u64_at(b, at), u64_at(b, at + 8)) else { continue };
            if (low..high).contains(&to) && (7..=2000).contains(&long) {
                let from = data.file + (to - low) as usize;
                if from + long as usize <= data.file + data.size {
                    entries.entry(from).or_default().push((long as usize, at + 8));
                }
            }
        }
    }
    let mut done = 0;
    for (from, all) in &entries {
        let long = all[0].0;
        let bytes = &b[*from..from + long];
        if find(bytes, b"uspect").is_none() && find(bytes, b"SUSPECT").is_none() || all.iter().any(|(l, _)| *l != long) {
            continue;
        }
        let Some(new) = std::str::from_utf8(bytes).ok().and_then(renamed) else { continue };
        // Another text that begins inside this one would lose its beginning.
        if entries.range(from + 1..from + long).next().is_some() {
            continue;
        }
        let mut whole = new.clone().into_bytes();
        whole.resize(long, b' ');
        w.put(*from, &whole);
        // Where a function has the text too, its length is in that one's own numbers: it keeps the old one, and the
        // spaces at its end.
        if p.at(*from).is_none_or(|at| !code.points.contains_key(&at)) {
            for (_, length) in all {
                w.put(*length, &(new.len() as u64).to_le_bytes());
            }
        }
        done += 1;
    }
    done
}

/// A piece of a text that numbers are put into: its letters, or an argument's own bytes.
enum Piece {
    Letters(Vec<u8>),
    Argument(Vec<u8>),
}

/// The pieces of the text at `at`, and how many bytes it has with the zero at its end.
fn pieces(b: &[u8], mut at: usize) -> Option<(Vec<Piece>, usize)> {
    let start = at;
    let mut out = Vec::new();
    while out.len() < 40 {
        let kind = *b.get(at)?;
        at += 1;
        match kind {
            0 => return Some((out, at - start)),
            1..=0x7F => {
                out.push(Piece::Letters(b.get(at..at + kind as usize)?.to_vec()));
                at += kind as usize;
            }
            0xC0..=0xCF => {
                let more = [4, 2, 2, 2].iter().enumerate().map(|(bit, bytes)| if kind >> bit & 1 == 1 { *bytes } else { 0 }).sum::<usize>();
                out.push(Piece::Argument(b.get(at - 1..at + more)?.to_vec()));
                at += more;
            }
            _ => return None,
        }
    }
    None
}

fn as_bytes(of: &[Piece]) -> Vec<u8> {
    let mut out = Vec::new();
    for piece in of {
        match piece {
            Piece::Letters(l) => {
                out.push(l.len() as u8);
                out.extend(l);
            }
            Piece::Argument(a) => out.extend(a),
        }
    }
    out.push(0);
    out
}

/// The texts that numbers are put into, and the names in the code itself.
fn spoken(b: &[u8], p: &Program, code: &Code, w: &mut Writes, room: &mut Room) -> (usize, bool) {
    let Some(data) = p.section(b".rdata") else { return (0, false) };
    let within = data.file..data.file + data.size;
    let (mut done, mut window) = (0, false);
    // The window's: "Suspect " and then the engine's own name and its version. Written anew, where there is room.
    for at in places(b, within.clone(), b"\x08Suspect \xC0\x01 \xC0\x00") {
        let Some(from) = p.at(at).and_then(|a| code.points.get(&a)) else { continue };
        let new = [&[WINDOW.len() as u8], WINDOW, b"\xC0\x01 \xC0\x00"].concat();
        if let Some(there) = room.take(&new, w) {
            for f in from {
                w.put(f.file, &(there as i64 - i64::from(f.next)).to_le_bytes()[..4]);
            }
        } else {
            w.put(at, b"\x06HYPED \xC0\x01 \xC0\x00\0\0");
        }
        window = true;
    }
    // The notes of the menu about its notices, and the head of a measurement.
    for name in [&b" SUSPECT toasts "[..], b"\x08Suspect \xC0\x05  -  "] {
        for at in places(b, within.clone(), name) {
            let whole = |s: usize| {
                let (all, long) = pieces(b, s)?;
                (p.at(s).is_some_and(|a| code.points.contains_key(&a)) && s + long >= at + name.len()).then_some((all, long))
            };
            let Some((start, (mut all, long))) = (at.saturating_sub(60)..=at).rev().find_map(|s| Some((s, whole(s)?))) else { continue };
            for piece in &mut all {
                if let Piece::Letters(l) = piece {
                    if let Some(new) = std::str::from_utf8(l).ok().and_then(renamed) {
                        *l = new.into_bytes();
                    }
                }
            }
            let mut new = as_bytes(&all);
            if new.len() <= long {
                new.resize(long, 0);
                w.put(start, &new);
                done += 1;
            }
        }
    }
    // A name given by its place and, just after, its length.
    for (name, new) in [(&b"SUSPECT"[..], &b"HYPED"[..])] {
        for at in places(b, within.clone(), name) {
            let Some(from) = p.at(at).and_then(|a| code.points.get(&a)) else { continue };
            let lengths: Option<Vec<usize>> = from
                .iter()
                .map(|f| code.numbers.get(&f.function)?.iter().find(|n| n.memory.is_none() && matches!(n.register, Register::R8D | Register::R8) && n.value == name.len() as u64 && (1..=4).contains(&(n.nth as i64 - f.nth as i64))).map(|n| n.file))
                .collect();
            if let Some(lengths) = lengths {
                w.put(at, new);
                lengths.iter().for_each(|l| w.put(*l, &[new.len() as u8]));
                done += 1;
            }
        }
    }
    // The same put together from two numbers, four letters each: seven places are kept.
    for numbers in code.numbers.values() {
        for four in numbers.iter().filter(|n| n.size == 4 && n.value as u32 == u32::from_le_bytes(*b"SUSP")) {
            let Some(m) = four.memory else { continue };
            let end = numbers.iter().find(|n| n.size == 4 && n.value as u32 == u32::from_le_bytes(*b"PECT") && n.nth.abs_diff(four.nth) <= 4 && n.memory == Some((m.0, m.1, m.2.wrapping_add(3))));
            if let Some(end) = end {
                w.put(four.file, b"HYPE");
                w.put(end.file, b"ED  ");
                done += 1;
            }
        }
    }
    // Native's name is as long as the launcher's: wherever else it stands, but for its profile at the driver.
    for name in [&b"SUSPECT NATIVE"[..], b"Suspect Native"] {
        for at in places(b, within.clone(), name) {
            let after = &b[at + name.len()..(at + name.len() + 16).min(b.len())];
            // (what is written in one piece of sixteen bytes is half of a longer name, which is compared with the whole)
            let half = p.at(at).is_none_or(|a| a % 16 == 0);
            if !half && !w.bytes.contains_key(&at) && ![&b" (shader heap)"[..], b"/", b" is free softwar"].iter().any(|a| after.starts_with(a)) {
                w.put(at, b"HYPED LAUNCHER");
                done += 1;
            }
        }
    }
    // What the engine tells Discord, in a script of its own: as long as it was.
    for (old, new) in [
        (&b"' Suspect'"[..], &b"' HYPED'  "[..]),
        (b"('Suspect Classic ' + ", b"('HYPED LAUNCHER '  + "),
        (b"large_text='Suspect'", b"large_text='HYPED'  "),
        (b"label='Suspect';", b"label='HYPED';  "),
        // (and the head of the file of the keys)
        (b"controls for suspect (editable", b"controls for HYPED   (editable"),
    ] {
        for at in places(b, within.clone(), old) {
            w.put(at, new);
            done += 1;
        }
    }
    (done, window)
}

/// The bytes that nobody has between the end of the engine's texts and the next part of its file.
struct Room {
    at: u32,
    file: usize,
    left: usize,
}

impl Room {
    fn of(b: &[u8], p: &Program) -> Room {
        let none = Room { at: 0, file: 0, left: 0 };
        let Some(data) = p.section(b".rdata") else { return none };
        // Its own size, as the header has it, is less than what the file gives it.
        let pe = u32_at(b, 0x3C).unwrap_or(0) as usize;
        let optional = u16_at(b, pe + 20).unwrap_or(0) as usize;
        let n = p.sections.iter().position(|s| s.at == data.at).unwrap_or(0);
        let used = u32_at(b, pe + 24 + optional + n * 40 + 8).unwrap_or(0) as usize;
        let from = used.next_multiple_of(16);
        if from >= data.size || b[data.file + used..data.file + data.size].iter().any(|c| *c != 0) {
            return none;
        }
        Room { at: data.at + from as u32, file: data.file + from, left: data.size - from }
    }

    fn take(&mut self, bytes: &[u8], w: &mut Writes) -> Option<u32> {
        if bytes.len() > self.left {
            return None;
        }
        let there = self.at;
        w.put(self.file, bytes);
        let long = bytes.len().next_multiple_of(16).min(self.left);
        self.at += long as u32;
        self.file += long;
        self.left -= long;
        Some(there)
    }
}

/// One entry of the program's own resources: where its description is, and where its bytes are.
struct Resource {
    kind: u32,
    id: u32,
    entry: usize,
    file: usize,
    size: usize,
}

fn resources(b: &[u8], p: &Program) -> Vec<Resource> {
    let Some(root) = p.resources.and_then(|r| p.file(r)) else { return Vec::new() };
    let folder = |at: usize| -> Vec<(u32, u32)> {
        let count = u16_at(b, at + 12).unwrap_or(0) as usize + u16_at(b, at + 14).unwrap_or(0) as usize;
        (0..count.min(200)).filter_map(|n| Some((u32_at(b, at + 16 + n * 8)?, u32_at(b, at + 20 + n * 8)?))).collect()
    };
    let below = |to: u32| root + (to & 0x7FFF_FFFF) as usize;
    let mut out = Vec::new();
    for (kind, to) in folder(root).into_iter().filter(|(_, to)| to >> 31 == 1) {
        for (id, to) in folder(below(to)).into_iter().filter(|(_, to)| to >> 31 == 1) {
            for (_, to) in folder(below(to)).into_iter().filter(|(_, to)| to >> 31 == 0) {
                let entry = below(to);
                if let (Some(at), Some(size)) = (u32_at(b, entry), u32_at(b, entry + 4)) {
                    if let Some(file) = p.file(at).filter(|f| f + size as usize <= b.len()) {
                        out.push(Resource { kind, id, entry, file, size: size as usize });
                    }
                }
            }
        }
    }
    out
}

/// The pictures of an `.ico`, by their width.
fn pictures(ico: &[u8]) -> HashMap<u8, &[u8]> {
    let count = u16_at(ico, 4).unwrap_or(0) as usize;
    (0..count)
        .filter_map(|n| {
            let e = 6 + n * 16;
            let (size, from) = (u32_at(ico, e + 8)? as usize, u32_at(ico, e + 12)? as usize);
            Some((*ico.get(e)?, ico.get(from..from + size)?))
        })
        .collect()
}

/// The engine's icon, which its window has too: the launcher's, size by size, where the engine's own were.
fn icon(b: &[u8], all: &[Resource], ico: &[u8], w: &mut Writes) -> usize {
    let ours = pictures(ico);
    let mut done = 0;
    for group in all.iter().filter(|r| r.kind == 14) {
        for n in 0..u16_at(b, group.file + 4).unwrap_or(0) as usize {
            let e = group.file + 6 + n * 14;
            let (Some(width), Some(id)) = (b.get(e), u16_at(b, e + 12)) else { continue };
            let (Some(new), Some(old)) = (ours.get(width), all.iter().find(|r| r.kind == 3 && r.id == u32::from(id))) else { continue };
            if new.len() > old.size {
                continue;
            }
            let mut whole = new.to_vec();
            whole.resize(old.size, 0);
            w.put(old.file, &whole);
            w.put(old.entry + 4, &(new.len() as u32).to_le_bytes());
            w.put(e + 8, &(new.len() as u32).to_le_bytes());
            done += 1;
        }
    }
    done
}

/// One node of what Windows shows of a file: its name, its value and what is below it.
fn node(name: &str, text: bool, value: &[u8], length: u16, below: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 6];
    out[2..4].copy_from_slice(&length.to_le_bytes());
    out[4..6].copy_from_slice(&u16::from(text).to_le_bytes());
    out.extend(name.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    out.resize(out.len().next_multiple_of(4), 0);
    out.extend(value);
    for one in below {
        out.resize(out.len().next_multiple_of(4), 0);
        out.extend(one);
    }
    let whole = out.len() as u16;
    out[..2].copy_from_slice(&whole.to_le_bytes());
    out
}

/// What Windows says of the file: the launcher's name, the engine's version, and that it was made of the engine.
fn version(b: &[u8], all: &[Resource], w: &mut Writes) -> bool {
    let mut done = false;
    for r in all.iter().filter(|r| r.kind == 16) {
        let bytes = &b[r.file..r.file + r.size];
        // The numbers of the version, as they are.
        let Some(fixed) = find(bytes, &[0xBD, 0x04, 0xEF, 0xFE]).and_then(|at| bytes.get(at..at + 52)) else { continue };
        let number = |at: usize| u16_at(fixed, at).unwrap_or(0);
        let version = format!("{}.{}.{}", number(10), number(8), number(14));
        let engine = if find(bytes, &"NATIVE".encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>()).is_some() { "Suspect Native" } else { "Suspect Classic" };
        let said = [
            ("CompanyName", "HYPED LAUNCHER".to_string()),
            ("FileDescription", "HYPED LAUNCHER (game)".to_string()),
            ("FileVersion", version.clone()),
            ("LegalCopyright", format!("{engine}, changed by HYPED LAUNCHER. GPL-3.0-or-later. Credits in NOTICE.md.")),
            ("ProductName", "HYPED LAUNCHER".to_string()),
            ("ProductVersion", version),
        ];
        let strings: Vec<Vec<u8>> = said
            .iter()
            .map(|(name, value)| {
                let text: Vec<u8> = value.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
                node(name, true, &text, (text.len() / 2) as u16, &[])
            })
            .collect();
        let new = node(
            "VS_VERSION_INFO",
            false,
            fixed,
            52,
            &[
                node("StringFileInfo", true, &[], 0, &[node("040904B0", true, &[], 0, &strings)]),
                node("VarFileInfo", true, &[], 0, &[node("Translation", false, &[0x09, 0x04, 0xB0, 0x04], 4, &[])]),
            ],
        );
        if new.len() > r.size {
            continue;
        }
        let mut whole = new.clone();
        whole.resize(r.size, 0);
        w.put(r.file, &whole);
        w.put(r.entry + 4, &(new.len() as u32).to_le_bytes());
        done = true;
    }
    done
}

/// The engine `b` in the launcher's look, with `ico` for its icon. None where `b` is no engine, has nothing to change
/// or two changes would meet.
pub fn dress(b: &[u8], ico: &[u8]) -> Option<(Vec<u8>, Changes)> {
    let p = Program::read(b)?;
    let code = read_code(b, &p);
    let data = p.section(b".rdata")?;
    let mut w = Writes::default();
    let mut c = Changes::default();
    // The colours go where the panels are all here. Native's are in a part of it that it unpacks later, and one panel
    // of each look would be worse than two of one.
    if find(&b[data.file..data.file + data.size], &points_as_bytes(&MARK_OLD)).is_some() {
        c.colours = paint(&code, &mut w) + paint_runs(b, data, &mut w);
    }
    let mut room = Room::of(b, &p);
    c.words = words(b, &p, &code, &mut w);
    let (more, window) = spoken(b, &p, &code, &mut w, &mut room);
    c.words += more;
    c.window = window;
    let all = resources(b, &p);
    c.icons = icon(b, &all, ico, &mut w);
    c.version = version(b, &all, &mut w);
    if w.clash {
        return None;
    }
    c.mark = mark(b, data, &mut w) | piece(b, data, &mut w);
    c.first_box = first_box(b, &p, &code, &mut w);
    if c == Changes::default() {
        return None;
    }
    let mut out = b.to_vec();
    for (at, byte) in w.bytes {
        *out.get_mut(at)? = byte;
    }
    Some((out, c))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    const BASE: u64 = 0x1_4000_0000;
    const TEXT: u32 = 0x1000;
    const DATA: u32 = 0x2000;
    const RSRC: u32 = 0x4000;

    /// Where the things of [`program`] are in it.
    #[derive(Default, Clone)]
    struct Places {
        title: usize,
        name: usize,
        plate: usize,
        silver: usize,
        mark: usize,
        settings: usize,
        settings_length: usize,
        standard: usize,
        papers: usize,
        alone: usize,
        box_letters: Vec<usize>,
        bar: usize,
        colours: usize,
    }

    fn built() -> (Vec<u8>, Places) {
        let mut at = Places::default();
        // Its texts and pictures.
        let mut data: Vec<u8> = Vec::new();
        at.silver = data.len();
        data.extend([0xFF, 0xFF, 0xFF, 0xFF, 0xC1, 0xD5, 0xEF, 0xFF, 0xF8, 0xFA, 0xFF, 0xFF]);
        at.mark = data.len();
        let upper: Vec<(f32, f32)> = MARK_OLD.iter().copied().chain(std::iter::repeat((7.0, 9.0))).take(MARK_POINTS).collect();
        data.extend(points_as_bytes(&upper));
        data.extend(points_as_bytes(&upper.iter().map(|(x, y)| (42.0 - x, 46.0 - y)).collect::<Vec<_>>()));
        at.plate = data.len();
        data.extend([0x0E, 0x22, 0x3B, 0xFF, 0x09, 0x17, 0x27, 0xFF, 0x09, 0x17, 0x27, 0xFF]);
        at.title = data.len();
        data.extend(b"\x08Suspect \xC0\x01 \xC0\x00\xC0\x0E | -- Real FPS\x00");
        at.name = data.len();
        data.extend(b"SUSPECT\0");
        let mut texts = Vec::new();
        for (place, text) in [(&mut at.settings, "SUSPECT SETTINGS"), (&mut at.standard, "Default (Suspect)"), (&mut at.papers, "made of Suspect, GPL-3.0-or-later")] {
            *place = data.len();
            data.extend(text.as_bytes());
            texts.push((*place, text.len()));
        }
        data.resize(data.len().next_multiple_of(8), 0);
        at.settings_length = data.len() + 8;
        for (from, long) in texts {
            data.extend((BASE + u64::from(DATA) + from as u64).to_le_bytes());
            data.extend((long as u64).to_le_bytes());
        }
        let used = data.len();
        data.resize(0x800, 0);

        // Its functions.
        let mut code: Vec<u8> = Vec::new();
        let mut functions: Vec<(u32, u32)> = Vec::new();
        let begin = |code: &mut Vec<u8>| {
            code.resize(code.len().next_multiple_of(16), 0xCC);
            TEXT + code.len() as u32
        };
        let lea = |code: &mut Vec<u8>, how: [u8; 3], to: usize| {
            code.extend(how);
            let next = TEXT + code.len() as u32 + 4;
            code.extend(((DATA + to as u32) as i32 - next as i32).to_le_bytes());
        };
        // Colours, whole and in two parts, and one that is compared.
        let start = begin(&mut code);
        at.colours = code.len();
        code.extend([0xC7, 0x45, 0x10, 0x9A, 0xE2, 0xFF, 0xFF]);
        code.extend([0x66, 0xC7, 0x00, 0xF8, 0xFA, 0xC6, 0x40, 0x02, 0xFF]);
        code.extend([0x81, 0xFA, 0x09, 0x17, 0x27, 0x00]);
        code.extend([0x81, 0xC9, 0x9A, 0xE2, 0xFF, 0x00, 0xC3]);
        functions.push((start, TEXT + code.len() as u32));
        // A number that only looks like one.
        let start = begin(&mut code);
        at.alone = code.len();
        code.extend([0xB9, 0x02, 0x03, 0x07, 0x00, 0xC3]);
        functions.push((start, TEXT + code.len() as u32));
        // The bar.
        let bar = begin(&mut code);
        at.bar = code.len();
        code.extend([0x41, 0xB8, 0x3A, 0x4D, 0x68, 0xFF, 0x41, 0xB8, 0x9A, 0xE2, 0xFF, 0xFF, 0xC3]);
        functions.push((bar, TEXT + code.len() as u32));
        // The box shown first: its name twice, its colours, its corners, its bar.
        let start = begin(&mut code);
        for letter in BOX_OLD.iter().chain(BOX_OLD) {
            code.extend([0xC6, 0x44, 0x24, 0x50]);
            at.box_letters.push(code.len());
            code.push(*letter);
        }
        code.extend([0xC7, 0x44, 0x24, 0x38, 0xC3, 0xD1, 0xE4, 0xFF]);
        code.extend([0xC7, 0x44, 0x24, 0x20, 0x00, 0x00, 0x80, 0x41]);
        lea(&mut code, [0x4C, 0x8D, 0x05], at.plate);
        code.push(0xE8);
        let next = TEXT + code.len() as u32 + 4;
        code.extend((bar as i32 - next as i32).to_le_bytes());
        code.push(0xC3);
        functions.push((start, TEXT + code.len() as u32));
        // The window's name, and the engine's with its length.
        let start = begin(&mut code);
        lea(&mut code, [0x48, 0x8D, 0x15], at.title);
        lea(&mut code, [0x48, 0x8D, 0x15], at.name);
        code.extend([0x41, 0xB8, 0x07, 0x00, 0x00, 0x00, 0xC3]);
        functions.push((start, TEXT + code.len() as u32));
        code.resize(0x400, 0xCC);

        let mut table: Vec<u8> = functions.iter().flat_map(|(s, e)| [s.to_le_bytes(), e.to_le_bytes(), [0; 4]].concat()).collect();
        let table_size = table.len() as u32;
        table.resize(0x200, 0);

        // Its icon (one picture of 16 by 16) and what Windows says of it.
        let mut own: Vec<u8> = Vec::new();
        let folder = |kinds: &[(u32, u32)]| {
            let mut f = vec![0u8; 16];
            f[14..16].copy_from_slice(&(kinds.len() as u16).to_le_bytes());
            kinds.iter().for_each(|(id, to)| f.extend([id.to_le_bytes(), to.to_le_bytes()].concat()));
            f
        };
        let below = 1u32 << 31;
        // Three kinds, each with one of its kind in one language: 40 + 3 * (24 + 24) bytes, and then what is where.
        let entries = 40 + 3 * 48;
        own.extend(folder(&[(3, below | 40), (14, below | 88), (16, below | 136)]));
        for (n, id) in [1u32, 1, 1].into_iter().enumerate() {
            let here = 40 + n as u32 * 48;
            own.extend(folder(&[(id, below | (here + 24))]));
            own.extend(folder(&[(1033, entries + n as u32 * 16)]));
        }
        let mut group = vec![0, 0, 1, 0, 1, 0, 16, 16, 0, 0, 1, 0, 32, 0];
        group.extend(600u32.to_le_bytes());
        group.extend(1u16.to_le_bytes());
        let fixed = [0xBDu8, 0x04, 0xEF, 0xFE, 0, 0, 1, 0, 1, 0, 3, 0, 0, 0, 0, 0, 1, 0, 3, 0].into_iter().chain(std::iter::repeat(0)).take(52).collect::<Vec<u8>>();
        let words: Vec<Vec<u8>> = [("FileDescription", "SUSPECT CLASSIC, whose name was as long as this one is here"), ("LegalCopyright", "Suspect, GPL-3.0-or-later. Credits in NOTICE.md. And more, so that there is room for what is said now.")]
            .iter()
            .map(|(k, v)| node(k, true, &v.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>(), v.len() as u16 + 1, &[]))
            .collect();
        let mut version = node("VS_VERSION_INFO", false, &fixed, 52, &[node("StringFileInfo", true, &[], 0, &[node("040904B0", true, &[], 0, &words)])]);
        version.resize(760, 0);
        let mut from = entries + 48;
        for size in [600, group.len() as u32, version.len() as u32] {
            own.extend([(RSRC + from).to_le_bytes(), size.to_le_bytes(), [0; 4], [0; 4]].concat());
            from += size;
        }
        own.extend([7u8; 600]);
        own.extend(&group);
        own.extend(&version);
        own.resize(0x800, 0);

        let sections = [(&b".text\0\0\0"[..], TEXT, code, 0x400), (b".rdata\0\0", DATA, data, used), (b".pdata\0\0", 0x3000, table, table_size as usize), (b".rsrc\0\0\0", RSRC, own, 0x800)];
        let mut out = vec![0u8; 0x400];
        out[..2].copy_from_slice(b"MZ");
        out[0x3C] = 0x80;
        out[0x80..0x84].copy_from_slice(b"PE\0\0");
        out[0x84..0x86].copy_from_slice(&0x8664u16.to_le_bytes());
        out[0x86] = sections.len() as u8;
        out[0x94] = 240;
        let head = 0x98;
        out[head..head + 2].copy_from_slice(&0x20Bu16.to_le_bytes());
        out[head + 24..head + 32].copy_from_slice(&BASE.to_le_bytes());
        for (n, at, size) in [(2, RSRC, 0x800), (3, 0x3000, table_size)] {
            out[head + 112 + n * 8..head + 116 + n * 8].copy_from_slice(&at.to_le_bytes());
            out[head + 116 + n * 8..head + 120 + n * 8].copy_from_slice(&size.to_le_bytes());
        }
        let mut files = Vec::new();
        for (n, (name, rva, bytes, used)) in sections.iter().enumerate() {
            let s = head + 240 + n * 40;
            out[s..s + 8].copy_from_slice(name);
            let file = out.len() as u32;
            for (to, v) in [(8, *used as u32), (12, *rva), (16, bytes.len() as u32), (20, file)] {
                out[s + to..s + to + 4].copy_from_slice(&v.to_le_bytes());
            }
            files.push(file as usize);
            out.extend(bytes);
        }
        for place in [&mut at.title, &mut at.name, &mut at.plate, &mut at.silver, &mut at.mark, &mut at.settings, &mut at.settings_length, &mut at.standard, &mut at.papers] {
            *place += files[1];
        }
        for place in [&mut at.alone, &mut at.bar, &mut at.colours].into_iter().chain(&mut at.box_letters) {
            *place += files[0];
        }
        (out, at)
    }

    /// A small program with one of everything that is changed.
    pub fn program() -> Vec<u8> {
        built().0
    }

    fn ico() -> Vec<u8> {
        include_bytes!("../../icons/icon.ico").to_vec()
    }

    #[test]
    fn everything_the_engine_shows_is_the_launchers() {
        let (before, at) = built();
        let (b, c) = dress(&before, &ico()).unwrap();
        assert_eq!(c, Changes { colours: 10, words: 3, mark: true, first_box: true, window: true, icons: 1, version: true });
        assert_eq!(b.len(), before.len());
        // Whole, in two parts, and where one is compared.
        assert_eq!(b[at.colours + 3..at.colours + 7], [0xFF, 0x8A, 0x1F, 0xFF]);
        assert_eq!((&b[at.colours + 10..at.colours + 12], b[at.colours + 15]), (&[0xFF, 0xF1][..], 0xE8));
        assert_eq!(b[at.colours + 18..at.colours + 22], [0x2C, 0x17, 0x15, 0]);
        assert_eq!(b[at.colours + 24..at.colours + 28], [0xFF, 0x8A, 0x1F, 0], "where what covers is added");
        assert_eq!(b[at.alone..at.alone + 6], before[at.alone..at.alone + 6], "a number, and no colour");
        // The first box: its letters, its ground, its bar.
        let said: Vec<u8> = at.box_letters.iter().map(|l| b[*l]).collect();
        assert_eq!(said, [&BOX_NEW[..], BOX_NEW].concat());
        assert_eq!(b[at.plate..at.plate + 12], [0xF2, 0x45, 0x2D, 0xFF].repeat(3));
        assert_eq!((&b[at.bar + 2..at.bar + 6], &b[at.bar + 8..at.bar + 12]), (&[0x1E, 0x0D, 0x0B, 0xFF][..], &[0xFF, 0xF1, 0xE8, 0xFF][..]));
        assert_eq!(b[at.silver..at.silver + 12], [0x1E, 0x0D, 0x0B, 0xFF].repeat(3));
        // The mark: as many points as before, all of them in its box.
        let points: Vec<f32> = b[at.mark..at.mark + 2 * MARK_POINTS * 8].chunks(4).map(|p| f32::from_le_bytes(p.try_into().unwrap())).collect();
        assert_eq!((points[0], points[1]), H_BODY[0]);
        assert!(points.chunks(2).all(|p| (0.0..=42.0).contains(&p[0]) && (0.0..=46.0).contains(&p[1])));
        // The words, and how long they are now; whose work it is stays.
        assert_eq!(&b[at.settings..at.settings + 16], b"HYPED SETTINGS  ");
        assert_eq!((u64_at(&b, at.settings_length), u64_at(&b, at.settings_length + 16), u64_at(&b, at.settings_length + 32)), (Some(14), Some(15), Some(33)));
        assert_eq!(&b[at.standard..at.standard + 15], b"Default (HYPED)");
        assert_eq!(b[at.papers..at.papers + 33], before[at.papers..at.papers + 33]);
        assert_eq!(&b[at.name..at.name + 8], b"HYPEDCT\0");
        // Dressed once, there is no more to do.
        let again = dress(&b, &ico()).unwrap().1;
        assert_eq!(again, Changes { icons: 1, version: true, ..Changes::default() });
    }

    #[test]
    fn the_window_is_named_anew_where_there_is_room() {
        let (before, _) = built();
        let (b, _) = dress(&before, &ico()).unwrap();
        let p = Program::read(&b).unwrap();
        let code = read_code(&b, &p);
        // The text that the code has now is the new one, whole and with its end.
        let new = [&[WINDOW.len() as u8][..], WINDOW, b"\xC0\x01 \xC0\x00"].concat();
        let there: Vec<usize> = code.points.keys().filter_map(|a| p.file(*a)).filter(|f| b[*f..].starts_with(&new)).collect();
        assert_eq!(there.len(), 1);
        let (all, long) = pieces(&b, there[0]).unwrap();
        assert_eq!((all.len(), long), (4, new.len()));
        // In a file that has no room the name is shorter, and nothing else is written over.
        let mut full = before.clone();
        let data = Program::read(&before).unwrap().section(b".rdata").map(|s| (s.file, s.size)).unwrap();
        full[data.0 + data.1 - 1] = 1;
        let (b, c) = dress(&full, &ico()).unwrap();
        assert!(c.window && find(&b, b"\x06HYPED \xC0\x01 \xC0\x00").is_some() && b[data.0 + data.1 - 1] == 1);
    }

    #[test]
    fn windows_says_whose_it_is_and_of_what_it_was_made() {
        let (before, _) = built();
        let (b, _) = dress(&before, &ico()).unwrap();
        let text: String = char::decode_utf16(b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]))).map(|c| c.unwrap_or(' ')).collect();
        for said in ["HYPED LAUNCHER (game)", "Suspect Classic, changed by HYPED LAUNCHER. GPL-3.0-or-later. Credits in NOTICE.md.", "3.1.0"] {
            assert!(text.contains(said), "{said}");
        }
        assert!(!text.contains("SUSPECT CLASSIC"));
        let p = Program::read(&b).unwrap();
        let all = resources(&b, &p);
        let picture = all.iter().find(|r| r.kind == 3).unwrap();
        assert_eq!(&b[picture.file..picture.file + picture.size], pictures(&ico())[&16]);
    }

    #[test]
    fn names_are_changed_and_papers_folders_and_switches_are_not() {
        for (text, new) in [
            ("SUSPECT EINSTELLUNGEN", "HYPED EINSTELLUNGEN"),
            ("Por defecto (Suspect)", "Por defecto (HYPED)"),
            ("默认（Suspect）", "默认（HYPED）"),
            ("suspect (own pacing)", "HYPED (own pacing)"),
            ("Suspect Native gets AMD's files", "HYPED LAUNCHER gets AMD's files"),
            ("SUSPECT NATIVE's own pacing. SUSPECT NATIVE reads it.", "HYPED LAUNCHER's own pacing. HYPED LAUNCHER reads it."),
            ("a newer version of Suspect.", "a newer version of HYPED."),
            ("Suspect stars +1", "Wanted stars +1"),
        ] {
            assert_eq!(renamed(text).as_deref(), Some(new), "{text}");
        }
        for text in ["set SUSPECT_CACHE_DIR", r"Pictures\Suspect", "suspect-native.exe", "Suspect (shader heap)", "Suspect, GPL-3.0-or-later", "VIctory Suspect 1.x", "github.com/DKSus17/Suspect", "own pacing", "suspect"] {
            assert_eq!(renamed(text), None, "{text}");
        }
    }

    #[test]
    fn what_is_no_program_is_left_alone() {
        for bytes in [&b""[..], b"MZ", b"MZ settings.ini", &[0; 4096]] {
            assert!(dress(bytes, &ico()).is_none());
        }
        // Cut short or with nonsense in its head: no panic, and nothing written.
        let whole = program();
        for cut in (0..whole.len()).step_by(97) {
            let _ = dress(&whole[..cut], &ico());
        }
        for at in 0x80..0x300 {
            let mut broken = whole.clone();
            broken[at] ^= 0xFF;
            let _ = dress(&broken, &ico());
        }
    }

    /// Text that is read stands out of what is under it (WCAG 2.2: 4.5 to 1), and the ink of what is chosen too.
    #[test]
    fn every_text_is_readable_in_the_new_colours() {
        let of = |old: [u8; 3]| new_colour(old).unwrap();
        let light = |c: [u8; 3]| {
            let one = |v: u8| {
                let c = f64::from(v) / 255.0;
                if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * one(c[0]) + 0.7152 * one(c[1]) + 0.0722 * one(c[2])
        };
        let apart = |a: [u8; 3], b: [u8; 3]| {
            let (a, b) = (light(a), light(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        let grounds = [[0x05, 0x0C, 0x16], [0x09, 0x17, 0x27], [0x0E, 0x22, 0x3B], [0x0B, 0x1C, 0x31], [0x13, 0x2F, 0x52]].map(of);
        for text in [[0xF8, 0xFA, 0xFF], [0xC3, 0xD1, 0xE4], [0x93, 0xA3, 0xBB], [0x9A, 0xE2, 0xFF], [0x5F, 0xA9, 0xD6], [0xF2, 0xD2, 0x9B], [0xF2, 0xA0, 0xA8]].map(of) {
            for ground in grounds {
                assert!(apart(text, ground) >= 4.5, "{text:?} on {ground:?}: {:.2}", apart(text, ground));
            }
        }
        for field in [[0x9A, 0xE2, 0xFF], [0x5F, 0xA9, 0xD6], [0xCC, 0xDD, 0xF3]].map(of) {
            assert!(apart(of(DARKEST), field) >= 7.0);
        }
        assert!(apart(INK, FIELD) >= 4.5 && apart(INK, GLOW) >= 7.0);
        // No two of the engine's become one, but for the two that were almost one.
        let new: HashSet<[u8; 3]> = COLOURS.iter().map(|(_, new)| *new).collect();
        assert_eq!(new.len(), COLOURS.len() - 1);
        assert!(COLOURS.iter().all(|(_, new)| new_colour(*new).is_none()), "dressing twice changes nothing");
    }
}
