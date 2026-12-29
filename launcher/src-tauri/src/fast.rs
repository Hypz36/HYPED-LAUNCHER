// SPDX-License-Identifier: GPL-3.0-or-later
//! HYPED LAUNCHER's own file work: an engine package is some 400 MB, and what is done to it was done one step after
//! another, on one core. Here a file is read by any number of threads through one handle, a ZIP is unpacked on
//! several cores, and what has to be checked is checked while it is unpacked.
//!
//! None of this checks less than before: the same names are refused, every entry's CRC-32 is compared, and nothing
//! reaches its final place before the whole package has its SHA-256.

use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// How much is read or written at a time.
const BLOCK: usize = 1 << 20;
/// What each reader of a ZIP keeps of it: its entries are read a little at a time.
const AHEAD: usize = 256 << 10;
/// Threads that unpack, at most: more only wait for the drive.
const MOST_THREADS: usize = 6;
/// Packages under this are unpacked by one: starting threads would take longer.
const SMALL: u64 = 8 << 20;

/// Reads at a place of the file without moving anybody else's.
fn read_at(file: &File, buf: &mut [u8], at: u64) -> std::io::Result<usize> {
    #[cfg(windows)]
    return std::os::windows::fs::FileExt::seek_read(file, buf, at);
    #[cfg(unix)]
    return std::os::unix::fs::FileExt::read_at(file, buf, at);
}

/// One open file for several readers, each with its own place in it.
pub struct Shared {
    file: Arc<File>,
    len: u64,
    at: u64,
    kept: Vec<u8>,
    /// Where in the file `kept` starts.
    kept_at: u64,
}

impl Shared {
    pub fn open(path: &Path) -> std::io::Result<Shared> {
        Shared::of(File::open(path)?)
    }

    pub fn of(file: File) -> std::io::Result<Shared> {
        let len = file.metadata()?.len();
        Ok(Shared { file: Arc::new(file), len, at: 0, kept: Vec::new(), kept_at: 0 })
    }
}

impl Clone for Shared {
    fn clone(&self) -> Shared {
        Shared { file: self.file.clone(), len: self.len, at: self.at, kept: Vec::new(), kept_at: 0 }
    }
}

impl Read for Shared {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let inside = |s: &Shared| s.at.checked_sub(s.kept_at).filter(|skip| *skip < s.kept.len() as u64);
        if inside(self).is_none() {
            if out.len() >= AHEAD {
                let n = read_at(&self.file, out, self.at)?;
                self.at += n as u64;
                return Ok(n);
            }
            self.kept.resize(AHEAD, 0);
            // (Nothing is kept if the read fails: the next one asks the drive again.)
            let n = read_at(&self.file, &mut self.kept, self.at).inspect_err(|_| self.kept.clear())?;
            self.kept.truncate(n);
            self.kept_at = self.at;
        }
        let Some(skip) = inside(self) else { return Ok(0) };
        let rest = &self.kept[skip as usize..];
        let n = rest.len().min(out.len());
        out[..n].copy_from_slice(&rest[..n]);
        self.at += n as u64;
        Ok(n)
    }
}

impl Seek for Shared {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        let at = match to {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::Current(d) => self.at.checked_add_signed(d),
            SeekFrom::End(d) => self.len.checked_add_signed(d),
        };
        self.at = at.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "seek before the start"))?;
        Ok(self.at)
    }
}

/// The SHA-256 of a file, in hexadecimal.
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut from = File::open(path)?;
    let (mut h, mut buf) = (Sha256::new(), vec![0u8; BLOCK]);
    loop {
        match from.read(&mut buf) {
            Ok(0) => return Ok(hex::encode(h.finalize())),
            Ok(n) => h.update(&buf[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// The SHA-256 so far of a file that is still arriving. It is taken from what arrives, so the finished download is not
/// read again from the drive.
#[derive(Clone)]
pub struct Arriving {
    hash: Sha256,
    bytes: u64,
}

impl Arriving {
    pub fn new() -> Arriving {
        Arriving { hash: Sha256::new(), bytes: 0 }
    }

    /// Of the first `bytes` of a file: what an earlier try left. `None` when it is shorter or cannot be read.
    pub fn resume(path: &Path, bytes: u64) -> Option<Arriving> {
        let mut from = File::open(path).ok()?.take(bytes);
        let (mut so_far, mut buf) = (Arriving::new(), vec![0u8; BLOCK]);
        loop {
            match from.read(&mut buf) {
                Ok(0) => return (so_far.bytes == bytes).then_some(so_far),
                Ok(n) => so_far.add(&buf[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return None,
            }
        }
    }

    pub fn add(&mut self, part: &[u8]) {
        self.hash.update(part);
        self.bytes += part.len() as u64;
    }

    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    pub fn hex(&self) -> String {
        hex::encode(self.hash.clone().finalize())
    }
}

/// What a ZIP may hold at most.
#[derive(Clone, Copy)]
pub struct Most {
    pub files: usize,
    pub bytes: u64,
}

struct Job {
    index: usize,
    size: u64,
    to: PathBuf,
}

/// The files of the ZIP, below `to`, on several cores. A name that would leave `to`, a link or a huge archive is
/// refused before anything is written ("not_engine").
pub fn unpack(zip: &Path, to: &Path, most: Most) -> Result<(), String> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1)).clamp(1, MOST_THREADS);
    unpack_with(zip, to, most, threads)
}

pub fn unpack_with(zip: &Path, to: &Path, most: Most, threads: usize) -> Result<(), String> {
    let text = |e: std::io::Error| e.to_string();
    let mut z = zip::ZipArchive::new(Shared::open(zip).map_err(text)?).map_err(|_| "not_engine")?;
    if z.len() > most.files {
        return Err("not_engine".into());
    }
    let (mut jobs, mut total) = (Vec::with_capacity(z.len()), 0u64);
    let (mut folders, mut names) = (std::collections::BTreeSet::from([to.to_path_buf()]), std::collections::HashSet::new());
    let mut twice = false;
    for index in 0..z.len() {
        let f = z.by_index_raw(index).map_err(|e| e.to_string())?;
        let name = f.enclosed_name().filter(|_| !f.is_symlink()).ok_or("not_engine")?;
        total = total.saturating_add(f.size());
        if total > most.bytes {
            return Err("not_engine".into());
        }
        let target = to.join(name);
        if f.is_dir() {
            folders.insert(target);
            continue;
        }
        folders.insert(target.parent().ok_or("not_engine")?.to_path_buf());
        // Windows takes `A` and `a` for the same file.
        twice |= !names.insert(target.to_string_lossy().to_lowercase());
        jobs.push(Job { index, size: f.size(), to: target });
    }
    for folder in &folders {
        std::fs::create_dir_all(folder).map_err(text)?;
    }
    // The same file twice: the last one counts, as when they are unpacked in their order.
    let threads = if twice || total < SMALL { 1 } else { threads.clamp(1, jobs.len().max(1)) };
    if threads == 1 {
        let mut buf = vec![0u8; BLOCK];
        return jobs.iter().try_for_each(|job| one(&mut z, job, &mut buf, &AtomicBool::new(false)));
    }
    // The largest first, so that none of them is left for the end with the other cores idle.
    jobs.sort_by_key(|job| std::cmp::Reverse(job.size));
    let (next, stop, failed) = (AtomicUsize::new(0), AtomicBool::new(false), Mutex::new(None::<String>));
    let work = |mut z: zip::ZipArchive<Shared>| {
        let mut buf = vec![0u8; BLOCK];
        while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)).filter(|_| !stop.load(Ordering::Relaxed)) {
            if let Err(e) = one(&mut z, job, &mut buf, &stop) {
                stop.store(true, Ordering::Relaxed);
                failed.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert(e);
            }
        }
    };
    std::thread::scope(|s| {
        for _ in 1..threads {
            let z = z.clone();
            s.spawn(|| work(z));
        }
        work(z.clone());
    });
    failed.into_inner().unwrap_or_else(|e| e.into_inner()).map_or(Ok(()), Err)
}

fn one(z: &mut zip::ZipArchive<Shared>, job: &Job, buf: &mut [u8], stop: &AtomicBool) -> Result<(), String> {
    let mut from = z.by_index(job.index).map_err(|e| e.to_string())?;
    let mut to = File::create(&job.to).map_err(|e| e.to_string())?;
    // The CRC-32 of the entry is compared by the reader when it comes to its end.
    loop {
        // Whole blocks: the reader gives some 32 KB at a time, and each write is a call to Windows.
        let mut full = 0;
        while full < buf.len() {
            match from.read(&mut buf[full..]) {
                Ok(0) => break,
                Ok(n) => full += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        to.write_all(&buf[..full]).map_err(|e| e.to_string())?;
        if full < buf.len() || stop.load(Ordering::Relaxed) {
            return Ok(());
        }
    }
}

/// Does `work` while another thread takes the SHA-256 of `file`: its result, and whether the file is the one of `sha256`.
pub fn while_checking<T>(file: &Path, sha256: &str, work: impl FnOnce() -> T) -> (T, bool) {
    std::thread::scope(|s| {
        let check = s.spawn(|| sha256_file(file).is_ok_and(|got| got.eq_ignore_ascii_case(sha256)));
        let done = work();
        (done, check.join().unwrap_or(false))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOST: Most = Most { files: 20_000, bytes: 1 << 30 };

    struct Folder(PathBuf);
    impl Folder {
        fn new(name: &str) -> Folder {
            let dir = std::env::temp_dir().join(format!("hyped-fast-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Folder(dir)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Bytes that compress a little, the same for the same seed.
    fn bytes(seed: u32, len: usize) -> Vec<u8> {
        let mut x = seed.wrapping_mul(2_654_435_761) | 1;
        (0..len).map(|i| { x ^= x << 13; x ^= x >> 17; x ^= x << 5; if i % 3 == 0 { b' ' } else { (x >> 11) as u8 } }).collect()
    }

    fn package(path: &Path, entries: &[(String, Vec<u8>)]) {
        let mut w = zip::ZipWriter::new(File::create(path).unwrap());
        for (i, (name, data)) in entries.iter().enumerate() {
            let how = if i % 4 == 3 { zip::CompressionMethod::Stored } else { zip::CompressionMethod::Deflated };
            w.start_file(name.as_str(), zip::write::SimpleFileOptions::default().compression_method(how)).unwrap();
            w.write_all(data).unwrap();
        }
        w.finish().unwrap();
    }

    fn tree(dir: &Path, below: &Path, out: &mut std::collections::BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            if e.path().is_dir() {
                tree(&e.path(), below, out);
            } else {
                out.insert(e.path().strip_prefix(below).unwrap().to_string_lossy().replace('\\', "/"), std::fs::read(e.path()).unwrap());
            }
        }
    }

    #[test]
    fn every_file_comes_out_as_it_went_in_on_any_number_of_threads() {
        let d = Folder::new("same");
        let sizes = [0, 1, 7, AHEAD - 1, AHEAD, AHEAD + 1, BLOCK - 1, BLOCK, BLOCK + 1, 3 * BLOCK + 17, 6 << 20];
        let entries: Vec<(String, Vec<u8>)> = (0..60).map(|i| (format!("d{}/e{}/file{i}.bin", i % 5, i % 3), bytes(i as u32 + 1, sizes[i % sizes.len()]))).collect();
        let zip = d.0.join("a.zip");
        package(&zip, &entries);
        let wanted: std::collections::BTreeMap<_, _> = entries.into_iter().collect();
        for threads in [1, 2, 3, 6, 64] {
            let to = d.0.join(format!("out{threads}"));
            unpack_with(&zip, &to, MOST, threads).unwrap();
            let mut got = Default::default();
            tree(&to, &to, &mut got);
            assert!(got == wanted, "{threads} threads");
        }
    }

    #[test]
    fn a_name_that_leaves_the_folder_is_refused_and_nothing_is_written() {
        let d = Folder::new("leaves");
        for (i, name) in ["../out.txt", "a/../../out.txt"].iter().enumerate() {
            let zip = d.0.join(format!("{i}.zip"));
            package(&zip, &[("good.txt".into(), b"good".to_vec()), (name.to_string(), b"bad".to_vec())]);
            let to = d.0.join(format!("to{i}"));
            assert_eq!(unpack(&zip, &to, MOST).unwrap_err(), "not_engine", "{name}");
            assert!(!to.exists() && !d.0.join("out.txt").exists());
        }
    }

    #[test]
    fn what_is_too_much_is_refused() {
        let d = Folder::new("much");
        let zip = d.0.join("a.zip");
        package(&zip, &[("a".into(), vec![0; 4000]), ("b".into(), vec![0; 4000])]);
        assert_eq!(unpack(&zip, &d.0.join("x"), Most { files: 1, bytes: 1 << 20 }).unwrap_err(), "not_engine");
        assert_eq!(unpack(&zip, &d.0.join("y"), Most { files: 9, bytes: 7999 }).unwrap_err(), "not_engine");
        unpack(&zip, &d.0.join("z"), Most { files: 2, bytes: 8000 }).unwrap();
        std::fs::write(&zip, b"no zip at all").unwrap();
        assert_eq!(unpack(&zip, &d.0.join("w"), MOST).unwrap_err(), "not_engine");
    }

    #[test]
    fn a_damaged_entry_is_an_error_on_one_thread_and_on_several() {
        let d = Folder::new("damaged");
        let zip = d.0.join("a.zip");
        let entries: Vec<(String, Vec<u8>)> = (0..12).map(|i| (format!("f{i}"), bytes(i + 1, 2 << 20))).collect();
        package(&zip, &entries);
        let mut raw = std::fs::read(&zip).unwrap();
        let middle = raw.len() / 2;
        raw[middle] ^= 0x55;
        std::fs::write(&zip, raw).unwrap();
        for threads in [1, 4] {
            assert!(unpack_with(&zip, &d.0.join(format!("o{threads}")), MOST, threads).is_err(), "{threads} threads");
        }
    }

    #[test]
    fn of_the_same_file_twice_the_last_one_counts() {
        let d = Folder::new("twice");
        let zip = d.0.join("a.zip");
        package(&zip, &[("X/a.bin".into(), bytes(1, 5 << 20)), ("x/A.bin".into(), bytes(2, 5 << 20))]);
        unpack_with(&zip, &d.0.join("o"), MOST, 6).unwrap();
        let mut got = Default::default();
        tree(&d.0.join("o"), &d.0.join("o"), &mut got);
        // (Where names keep their case apart these are two files.)
        assert_eq!(got.values().last().unwrap(), &bytes(2, 5 << 20));
    }

    #[test]
    fn the_hash_of_what_arrives_is_the_files_wherever_it_was_cut() {
        let d = Folder::new("arrives");
        let (file, data) = (d.0.join("f"), bytes(9, 3 * BLOCK + 5));
        std::fs::write(&file, &data).unwrap();
        let whole = sha256_file(&file).unwrap();
        assert_eq!(whole, hex::encode(Sha256::digest(&data)));
        for cut in [0, 1, BLOCK, BLOCK + 1, data.len()] {
            let mut a = Arriving::resume(&file, cut as u64).unwrap();
            assert_eq!(a.bytes(), cut as u64);
            for part in data[cut..].chunks(16_381) {
                a.add(part);
            }
            assert_eq!((a.bytes(), a.hex()), (data.len() as u64, whole.clone()));
        }
        assert!(Arriving::resume(&file, data.len() as u64 + 1).is_none());
        assert!(Arriving::resume(&d.0.join("none"), 0).is_none());
        assert_eq!(while_checking(&file, &whole.to_uppercase(), || 7), (7, true));
        assert_eq!(while_checking(&file, &"0".repeat(64), || 7), (7, false));
    }

    #[test]
    fn readers_of_one_file_do_not_move_each_other() {
        let d = Folder::new("shared");
        let (file, data) = (d.0.join("f"), bytes(3, 2 * AHEAD + 100));
        std::fs::write(&file, &data).unwrap();
        let mut a = Shared::open(&file).unwrap();
        let mut b = a.clone();
        let (mut x, mut y) = ([0u8; 10], vec![0u8; AHEAD + 7]);
        a.seek(SeekFrom::Start(100)).unwrap();
        a.read_exact(&mut x).unwrap();
        b.read_exact(&mut y).unwrap();
        assert!(x == data[100..110] && y == data[..AHEAD + 7]);
        a.read_exact(&mut x).unwrap();
        assert_eq!(x, data[110..120]);
        assert_eq!(a.seek(SeekFrom::End(-10)).unwrap(), data.len() as u64 - 10);
        a.read_exact(&mut x).unwrap();
        assert_eq!(x, data[data.len() - 10..]);
        assert_eq!(a.read(&mut x).unwrap(), 0);
        assert!(a.seek(SeekFrom::Current(-(data.len() as i64) - 1)).is_err());
    }
}
