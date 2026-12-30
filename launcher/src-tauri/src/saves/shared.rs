// SPDX-License-Identifier: GPL-3.0-or-later
//! Saved games that other players share: a player who has played it all before starts further on. The launcher brings
//! none of them and downloads none by itself: it opens the page where one is (`PAGES`), sees the ZIP arrive in the
//! Downloads folder and puts it in the place of the player's own, which are copied to the library first.
//!
//! Only the story comes out of it. The game's settings that were in it (a language, a brightness, somebody's keys)
//! are not taken over.

use super::*;

/// Where a shared save is explained and downloaded, by the word the page knows it by. Each was looked at on
/// 2026-12-30: made for this same folder of the Xbox game (`SARC0000~...`), and a `.zip`.
const PAGES: [(&str, &str); 5] = [
    ("save_rich", "https://gta6modding.net/en/mods/sauvegarde-gta-vi-pc-100-histoire-terminee-62-codes-de-triche-et-22-vehicules"),
    ("save_100", "https://vgtimes.com/games/gta-6/files/101453-game-completed-100-xbox-victory.html"),
    ("save_99", "https://libertycity.net/files/gta-6/251430-99-completed-save-85005-xbox-vodka-larp.html"),
    ("save_65", "https://vgtimes.com/games/gta-6/files/102360-game-completed-65-200000-xbox-vodka-larp.html"),
    ("save_37", "https://vgtimes.com/games/gta-6/files/101913-game-completed-to-37-46000-xbox-vodka-larp.html"),
];

pub fn page(which: &str) -> Option<&'static str> {
    PAGES.iter().find(|(name, _)| *name == which).map(|(_, page)| *page)
}

/// A ZIP with saved games that arrived in the Downloads folder.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Arrived {
    pub name: String,
    pub path: String,
    pub bytes: u64,
    /// How many saved games are in it.
    pub slots: usize,
}

/// The player's Downloads folder (Windows' own setting), else the profile's.
pub fn downloads() -> Option<PathBuf> {
    use windows::Win32::System::Registry::HKEY_CURRENT_USER;
    crate::gpu::reg_string(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders", "{374DE290-123F-4565-9164-39C4925E467B}")
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Downloads")))
}

/// The saved games that a ZIP names, by its list alone: nothing is unpacked.
fn slots_in(zip: &Path) -> usize {
    let Some(z) = std::fs::File::open(zip).ok().and_then(|f| zip::ZipArchive::new(f).ok()) else { return 0 };
    if z.len() > IMPORT_MAX_FILES {
        return 0;
    }
    let mut found: Vec<&str> = z.file_names().filter_map(|n| n.split(['/', '\\']).find_map(slot_name)).collect();
    found.sort_unstable();
    found.dedup();
    found.len()
}

/// The ZIPs with saved games in `folder` that are there since `since` (seconds since 1970), the newest first.
pub fn arrived(folder: &Path, since: u64) -> Vec<Arrived> {
    let mut all: Vec<(u64, PathBuf, u64)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("zip")))
        .filter_map(|e| {
            let m = e.metadata().ok().filter(|m| m.is_file() && m.len() <= IMPORT_MAX_BYTES)?;
            // A download keeps the time its server gave it: when it was made here counts as well.
            let at = m.modified().map_or(0, seconds).max(m.created().map_or(0, seconds));
            (at >= since).then(|| (at, e.path(), m.len()))
        })
        .collect();
    all.sort_by(|a, b| b.cmp(a));
    all.into_iter()
        .take(20)
        .filter_map(|(_, path, bytes)| {
            let slots = slots_in(&path);
            (slots > 0).then(|| Arrived { name: name_of(&path), path: path.display().to_string(), bytes, slots })
        })
        .take(3)
        .collect()
}

/// Plays what is in `from` (a ZIP, or a folder that was unpacked): it goes to the library without the settings that
/// came with it, and then in the place of the player's own, of which a copy is kept first.
pub(super) fn play(p: &Places, from: &Path) -> Result<(), String> {
    let id = import(p, from, false)?;
    restore(p, &id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const SLOT: &str = "SARC0015~f3ad35e1a05a7da0";
    const FIRST: &str = "SARC0000~f3a9b4e1a0576c96";
    const SETTINGS: &str = "SettingsProfileSettings~66dd23f28e95e6cf";
    const HOME: &str = "0009000000000001/00000000-0000-0000-0000-00007952987a";

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hyped-shared-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn zipped(at: &Path, files: &[(&str, &str)]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(at).unwrap());
        for (name, text) in files {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    fn put(p: &Places, container: &str, text: &str) {
        let dir = p.saves.join(HOME).join(container);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("data"), text).unwrap();
    }

    fn text(p: &Places, container: &str) -> Option<String> {
        std::fs::read_to_string(p.saves.join(HOME).join(container).join("data")).ok()
    }

    /// A save as the pages have it: the whole folder of somebody else, with his settings and a file about it.
    fn somebodys(dir: &Path) -> PathBuf {
        let at = dir.join("gta6 100.zip");
        zipped(&at, &[
            ("read me.txt", "copy it"), ("setup.exe", "MZ"),
            (&format!("victory/data/7952987A/saves/{HOME}/{SLOT}/data"), "all done"),
            (&format!("victory/data/7952987A/saves/{HOME}/{FIRST}/data"), "all done, by itself"),
            (&format!("victory/data/7952987A/saves/{HOME}/{SETTINGS}/data"), "in Russian"),
        ]);
        at
    }

    #[test]
    fn a_shared_save_is_played_and_the_players_own_come_back() {
        let dir = scratch("play");
        let p = places(&dir.join("private"));
        put(&p, SLOT, "my own story");
        put(&p, SETTINGS, "my own language");
        let zip = somebodys(&dir);
        change(&p, "play_shared", &zip.display().to_string(), &|| false).unwrap();
        assert_eq!((text(&p, SLOT).as_deref(), text(&p, FIRST).as_deref()), (Some("all done"), Some("all done, by itself")));
        assert_eq!(text(&p, SETTINGS).as_deref(), Some("my own language"), "nobody else's language or keys");
        // Nothing else of the ZIP came along.
        let mut all = Vec::new();
        let mut todo = vec![p.saves.clone(), p.library.clone()];
        while let Some(d) = todo.pop() {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                if e.path().is_dir() { todo.push(e.path()) } else { all.push(name_of(&e.path())) }
            }
        }
        assert!(!all.iter().any(|n| n.ends_with(".exe") || n == "read me.txt"), "{all:?}");
        // The player's own were kept first, and are played again.
        let copies = list(&p).copies;
        let own = copies.iter().find(|c| c.kind == "safety").unwrap();
        change(&p, "restore", &own.id, &|| false).unwrap();
        assert_eq!((text(&p, SLOT).as_deref(), text(&p, FIRST)), (Some("my own story"), None));
        // Never while the game runs.
        assert_eq!(change(&p, "play_shared", &zip.display().to_string(), &|| true).unwrap_err(), "running");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_player_without_a_save_or_settings_gets_the_story_alone() {
        let dir = scratch("new");
        let p = places(&dir.join("private"));
        change(&p, "play_shared", &somebodys(&dir).display().to_string(), &|| false).unwrap();
        assert_eq!((text(&p, SLOT).as_deref(), text(&p, SETTINGS)), (Some("all done"), None), "the game makes its own");
        assert_eq!(slots(&p).len(), 2);
        // What has no saved game in it changes nothing.
        let other = dir.join("other.zip");
        zipped(&other, &[("a/b.txt", "x")]);
        assert!(change(&p, "play_shared", &other.display().to_string(), &|| false).is_err());
        assert_eq!(text(&p, SLOT).as_deref(), Some("all done"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_zip_with_saves_that_just_arrived_is_found() {
        let dir = scratch("arrived");
        let zip = somebodys(&dir);
        zipped(&dir.join("holiday.zip"), &[("SARC0001.jpg", "x"), ("photos/a.jpg", "y")]);
        std::fs::write(dir.join("half.zip"), "PK").unwrap();
        std::fs::write(dir.join("SARC0001~aa.rar"), "Rar!").unwrap();
        let found = arrived(&dir, 0);
        assert_eq!(found.iter().map(|f| (f.name.as_str(), f.slots)).collect::<Vec<_>>(), [("gta6 100.zip", 2)]);
        assert_eq!(found[0].path, zip.display().to_string());
        assert!(arrived(&dir, seconds(std::time::SystemTime::now()) + 60).is_empty(), "only what came since");
        assert!(arrived(&dir.join("missing"), 0).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_page_is_fixed_and_https() {
        for (name, page) in PAGES {
            assert!(page.starts_with("https://") && super::page(name) == Some(page));
        }
        assert!(page("save_").is_none() && page("").is_none() && page("https://example.com").is_none());
    }
}
