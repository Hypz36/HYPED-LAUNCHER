// SPDX-License-Identifier: GPL-3.0-or-later
//! The launcher's look in the game: before a start the engine gets its name, its mark, its colours and its icon
//! (`look/dress.rs`), on this PC and in the version's own folder. What came with the package stays beside it as
//! `<name>.original`, goes back when the player turns this off, and is what every check of the engine's file means.
//!
//! It is done once for each version. Whatever goes wrong, the game starts as its makers drew it.

mod dress;

use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Grows with every change of the look: an engine that wears an earlier one is dressed anew.
const LOOK: u32 = 1;
const ICON: &[u8] = include_bytes!("../icons/icon.ico");

/// What an engine's file wears.
#[derive(Serialize, Deserialize, Debug, Default, Clone, PartialEq)]
#[serde(default)]
struct Worn {
    look: u32,
    /// The SHA-256 of the file as it came, and as it is now. The same: there was nothing to change.
    original: String,
    now: String,
    bytes: u64,
    /// Milliseconds since 1970.
    modified: u64,
    /// By which it is told from the original, which has the same size and time: some of its bytes, and where.
    at: u64,
    there: String,
}

fn beside(exe: &Path, end: &str) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(end);
    exe.with_file_name(name)
}

fn note(exe: &Path) -> PathBuf {
    beside(exe, ".look.json")
}

fn original(exe: &Path) -> PathBuf {
    beside(exe, ".original")
}

fn milliseconds(of: SystemTime) -> u64 {
    of.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn bytes_at(file: &Path, at: u64, count: usize) -> std::io::Result<Vec<u8>> {
    let mut f = std::fs::File::open(file)?;
    f.seek(SeekFrom::Start(at))?;
    let mut out = Vec::new();
    f.take(count as u64).read_to_end(&mut out)?;
    Ok(out)
}

/// What the file at `exe` wears, when the note beside it is about that very file.
fn worn(exe: &Path) -> Option<Worn> {
    let w: Worn = serde_json::from_slice(&std::fs::read(note(exe)).ok()?).ok()?;
    let is = std::fs::metadata(exe).ok()?;
    let same = is.len() == w.bytes && milliseconds(is.modified().ok()?) == w.modified && hex::encode(bytes_at(exe, w.at, w.there.len() / 2).ok()?) == w.there;
    same.then_some(w)
}

fn sha(bytes: &[u8]) -> String {
    use sha2::Digest;
    hex::encode(sha2::Sha256::digest(bytes))
}

/// The SHA-256 of the engine's file as it came with its package, whatever it wears.
pub fn sha256(exe: &Path) -> Result<String, String> {
    match worn(exe) {
        Some(w) if !w.original.is_empty() => Ok(w.original),
        _ => crate::update::sha256_file(exe),
    }
}

/// Before a start: the engine at `exe` in the launcher's look, or (`wanted` false) as it came.
pub fn ready(exe: &Path, wanted: bool) {
    let done = if wanted { dress(exe) } else { undress(exe) };
    if let Err(why) = done {
        eprintln!("look: {}: {why}", exe.display());
    }
}

/// `bytes` in the place of `exe`, all of it or nothing, with the time that the file had: Native tells by it whether it
/// is newer than what it made.
fn put(exe: &Path, bytes: &[u8], modified: SystemTime) -> Result<(), String> {
    let new = beside(exe, ".new");
    let done = std::fs::write(&new, bytes)
        .and_then(|()| std::fs::File::options().write(true).open(&new)?.set_modified(modified))
        .and_then(|()| std::fs::rename(&new, exe));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done.map_err(|e| e.to_string())
}

fn dress(exe: &Path) -> Result<(), String> {
    let there = worn(exe);
    if there.as_ref().is_some_and(|w| w.look == LOOK) {
        return Ok(());
    }
    // One that wears an earlier look is dressed anew from what it was.
    let (bytes, kept) = match &there {
        Some(w) if w.now != w.original => {
            let bytes = std::fs::read(original(exe)).map_err(|e| e.to_string())?;
            if sha(&bytes) != w.original {
                return Err("its original was changed".into());
            }
            (bytes, true)
        }
        _ => (std::fs::read(exe).map_err(|e| e.to_string())?, false),
    };
    let modified = std::fs::metadata(exe).and_then(|m| m.modified()).map_err(|e| e.to_string())?;
    let mut w = Worn { look: LOOK, original: sha(&bytes), bytes: bytes.len() as u64, ..Worn::default() };
    let changed = dress::dress(&bytes, ICON);
    if let Some((new, _)) = &changed {
        if !kept {
            std::fs::write(original(exe), &bytes).map_err(|e| e.to_string())?;
        }
        let first = new.iter().zip(&bytes).position(|(a, b)| a != b).unwrap_or(0);
        w.at = first as u64;
        w.there = hex::encode(&new[first..new.len().min(first + 32)]);
        w.now = sha(new);
        put(exe, new, modified)?;
    } else {
        w.now = w.original.clone();
        w.there = hex::encode(&bytes[..bytes.len().min(32)]);
    }
    // (as the file system keeps it, which may be less exact)
    w.modified = std::fs::metadata(exe).and_then(|m| m.modified()).map(milliseconds).map_err(|e| e.to_string())?;
    crate::home::write_atomic(&note(exe), serde_json::to_string(&w).map_err(|e| e.to_string())?.as_bytes())
}

fn undress(exe: &Path) -> Result<(), String> {
    let Some(w) = worn(exe) else { return Ok(()) };
    if w.now != w.original {
        let bytes = std::fs::read(original(exe)).map_err(|e| e.to_string())?;
        if sha(&bytes) != w.original {
            return Err("its original was changed".into());
        }
        put(exe, &bytes, std::fs::metadata(exe).and_then(|m| m.modified()).map_err(|e| e.to_string())?)?;
        let _ = std::fs::remove_file(original(exe));
    }
    std::fs::remove_file(note(exe)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;

    fn engine(s: &Scratch) -> PathBuf {
        let dir = s.0.versions().join("v3.1.0");
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join(crate::home::ENGINE_EXE);
        std::fs::write(&exe, dress::tests::program()).unwrap();
        exe
    }

    #[test]
    fn an_engine_is_dressed_once_and_undressed_again() {
        let s = Scratch::new("look");
        let exe = engine(&s);
        let before = std::fs::read(&exe).unwrap();
        let time = std::fs::metadata(&exe).unwrap().modified().unwrap();
        ready(&exe, true);
        let after = std::fs::read(&exe).unwrap();
        assert!(after != before && after.len() == before.len());
        assert_eq!(std::fs::read(original(&exe)).unwrap(), before);
        assert_eq!(milliseconds(std::fs::metadata(&exe).unwrap().modified().unwrap()), milliseconds(time), "Native tells by it what is newer");
        // Every check of it means the file that came.
        assert_eq!((sha256(&exe).unwrap(), crate::update::sha256_file(&exe).unwrap()), (sha(&before), sha(&after)));
        // A second start does nothing: not even its original has to be there.
        std::fs::rename(original(&exe), exe.with_extension("away")).unwrap();
        ready(&exe, true);
        assert_eq!(std::fs::read(&exe).unwrap(), after);
        // Without it nothing can be put back, and the game still starts.
        ready(&exe, false);
        assert_eq!(std::fs::read(&exe).unwrap(), after);
        std::fs::rename(exe.with_extension("away"), original(&exe)).unwrap();
        ready(&exe, false);
        assert_eq!(std::fs::read(&exe).unwrap(), before);
        assert!(!original(&exe).exists() && !note(&exe).exists() && !beside(&exe, ".new").exists());
        assert_eq!(sha256(&exe).unwrap(), sha(&before));
    }

    #[test]
    fn an_earlier_look_is_replaced_and_a_new_engine_is_dressed_anew() {
        let s = Scratch::new("look-again");
        let exe = engine(&s);
        let before = std::fs::read(&exe).unwrap();
        ready(&exe, true);
        let after = std::fs::read(&exe).unwrap();
        // Dressed by an earlier launcher: from the original, never from what it wears.
        let mut w = worn(&exe).unwrap();
        w.look = 0;
        std::fs::write(note(&exe), serde_json::to_string(&w).unwrap()).unwrap();
        ready(&exe, true);
        assert_eq!((std::fs::read(&exe).unwrap(), worn(&exe).unwrap().look, sha256(&exe).unwrap()), (after, LOOK, sha(&before)));
        // The file of another version took its place: the note is not about that one.
        let mut other = before.clone();
        *other.last_mut().unwrap() ^= 1;
        std::fs::write(&exe, &other).unwrap();
        assert_eq!((worn(&exe), sha256(&exe).unwrap()), (None, sha(&other)));
        ready(&exe, true);
        assert_eq!((std::fs::read(original(&exe)).unwrap(), sha256(&exe).unwrap()), (other.clone(), sha(&other)));
    }

    #[test]
    fn what_is_no_engine_stays_as_it_is() {
        let s = Scratch::new("look-none");
        let exe = engine(&s);
        for bytes in [&b""[..], b"x", b"MZ settings.ini"] {
            std::fs::write(&exe, bytes).unwrap();
            ready(&exe, true);
            assert_eq!((std::fs::read(&exe).unwrap(), sha256(&exe).unwrap(), original(&exe).exists()), (bytes.to_vec(), sha(bytes), false));
            ready(&exe, false);
        }
        std::fs::remove_file(&exe).unwrap();
        ready(&exe, true);
        ready(&exe, false);
        assert!(!exe.exists());
    }

    /// The real engines, where `HYPED_TEST_ENGINES` names their files (`;` between them).
    #[test]
    fn the_real_engines_wear_it_whole() {
        let Ok(files) = std::env::var("HYPED_TEST_ENGINES") else { return };
        for file in files.split(';').filter(|f| !f.is_empty()) {
            let bytes = std::fs::read(file).unwrap();
            let (new, c) = dress::dress(&bytes, ICON).unwrap();
            println!("{file}: {c:?}");
            assert!(new.len() == bytes.len() && c.mark && c.version && c.icons == 9 && c.words > 40, "{file}: {c:?}");
            // What is dressed has nothing left of its colours and its name to change.
            let again = dress::dress(&new, ICON).map(|(_, c)| c).unwrap_or_default();
            assert!(again.colours == 0 && !again.mark && !again.first_box && !again.window, "{file}: {again:?}");
        }
    }
}
