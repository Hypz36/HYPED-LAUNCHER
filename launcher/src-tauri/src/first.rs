// SPDX-License-Identifier: GPL-3.0-or-later
//! The game goes first on the processor while HYPED MODE is on: what else runs in Windows waits for it, and not it for
//! them. It takes nothing from the picture and nothing has to be put back: the priority is the game's own and ends with it.
//!
//! "Above normal" and no more. High and realtime can leave Windows, the sound or the controller without their turn. The
//! engine's own order among its threads (`SetThreadPriority`) stays as it is within the new class, so what it makes behind
//! the game still waits for the game.

use crate::home::Home;
use crate::{engine, native};
use std::time::{Duration, Instant};

const LOOK_EVERY: Duration = Duration::from_secs(1);
/// Native's helper starts the game itself, some time after it says so.
const LOOK_FOR: Duration = Duration::from_secs(120);

/// Finds the game this launcher has just started, and puts it first. In a thread of its own; it ends as soon as it is done.
pub fn follow(home: &Home) {
    let home = home.clone();
    let _ = std::thread::Builder::new().name("game-first".into()).spawn(move || {
        let began = Instant::now();
        while engine::busy() && began.elapsed() < LOOK_FOR {
            if engine::game_id().or_else(|| native::game_id(&home)).is_some_and(raise) {
                return;
            }
            std::thread::sleep(LOOK_EVERY);
        }
    });
}

/// `id` above normal, unless it has been given another class, and never slowed down to save power. Whether it is done.
fn raise(id: u32) -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::*;
    // SAFETY: a handle of ours to a program this launcher started, closed at the end, and a structure of the size said.
    unsafe {
        let Ok(game) = OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION, false, id) else { return false };
        // (Who gave it a class of their own, in Task Manager or with another program, keeps it.)
        let done = GetPriorityClass(game) != NORMAL_PRIORITY_CLASS.0 || SetPriorityClass(game, ABOVE_NORMAL_PRIORITY_CLASS).is_ok();
        let full_speed = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED, StateMask: 0 };
        let _ = SetProcessInformation(game, ProcessPowerThrottling, (&raw const full_speed).cast(), std::mem::size_of_val(&full_speed) as u32);
        let _ = CloseHandle(game);
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use windows::Win32::System::Threading::*;

    fn class(id: u32) -> u32 {
        // SAFETY: a handle of ours, closed at the end.
        unsafe {
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).unwrap();
            let class = GetPriorityClass(p);
            let _ = windows::Win32::Foundation::CloseHandle(p);
            class
        }
    }

    #[test]
    fn a_program_goes_above_normal_and_one_with_a_class_of_its_own_keeps_it() {
        use std::os::windows::process::CommandExt;
        for (own, then) in [(NORMAL_PRIORITY_CLASS, ABOVE_NORMAL_PRIORITY_CLASS), (HIGH_PRIORITY_CLASS, HIGH_PRIORITY_CLASS), (BELOW_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS)] {
            let mut child = Command::new("cmd").args(["/d", "/c", "set /p x="]).stdin(Stdio::piped()).stdout(Stdio::null()).creation_flags(0x0800_0000).spawn().unwrap();
            // SAFETY: a handle of ours to a program of ours, closed at the end.
            unsafe {
                let p = OpenProcess(PROCESS_SET_INFORMATION, false, child.id()).unwrap();
                SetPriorityClass(p, own).unwrap();
                let _ = windows::Win32::Foundation::CloseHandle(p);
            }
            assert!(raise(child.id()));
            assert_eq!(class(child.id()), then.0, "{own:?}");
            let _ = child.kill();
            let _ = child.wait();
        }
        // A program that is not there is no error: it is looked for again.
        assert!(!raise(u32::MAX - 3));
    }
}
