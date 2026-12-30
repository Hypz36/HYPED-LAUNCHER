// SPDX-License-Identifier: GPL-3.0-or-later
//! What the first page asks for first, read while WebView2 is still loading that page: the two go on at the same time and
//! not one after the other. Reading the graphics cards alone wakes their driver.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// An answer older than this is read again: a first start on a slow PC, where the page took its time.
const FRESH: Duration = Duration::from_secs(10);

/// One answer made ahead, given once.
pub struct Early<T>(Mutex<Option<Receiver<(Instant, T)>>>);

impl<T> Early<T> {
    pub const fn new() -> Early<T> {
        Early(Mutex::new(None))
    }

    /// Whoever takes the answer from now on waits for this. One that is dropped unsent is no answer.
    pub fn expect(&self) -> Sender<(Instant, T)> {
        let (to, from) = channel();
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(from);
        to
    }

    /// The answer, as soon as it is there; nothing if there is none, it was taken already or it is no longer fresh.
    pub fn take(&self) -> Option<T> {
        let from = self.0.lock().unwrap_or_else(|e| e.into_inner()).take()?;
        from.recv().ok().filter(|(at, _)| at.elapsed() < FRESH).map(|(_, answer)| answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_waited_for_and_given_once_while_it_is_fresh() {
        let early: Early<u32> = Early::new();
        assert_eq!(early.take(), None, "nobody reads ahead");
        let to = early.expect();
        let at_work = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            to.send((Instant::now(), 7)).unwrap();
        });
        assert_eq!(early.take(), Some(7), "it is waited for");
        assert_eq!(early.take(), None, "once");
        at_work.join().unwrap();
        early.expect().send((Instant::now().checked_sub(FRESH).unwrap(), 7)).unwrap();
        assert_eq!(early.take(), None, "an old one is read again");
        drop(early.expect());
        assert_eq!(early.take(), None, "a reader that failed keeps nobody waiting");
    }
}
