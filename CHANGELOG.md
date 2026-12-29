# Changes

## 1.0.0 (2026-12-29)

From Suspect v3.1.1 (commit 7233a6a).

**New**
- HYPED MODE: Off, Turbo and Max FPS, with everything put back by Off, a frame generation switch and a prepared test.
- Name, icon, glass H and texts of HYPED LAUNCHER.
- English until another language is chosen, whatever the language of Windows. The other 12 are still there, in Settings.
- A notice when there is a new version of HYPED LAUNCHER.

**Faster**
- Engine packages are hashed while they arrive and while they are unpacked, instead of being read again.
- They are unpacked on up to 6 threads, with zlib-rs.
- Each language is a file of its own, and only the one in use is loaded.
- Number formats are made once.
- The 3D emblem stops drawing after 20 seconds without use, and draws at most 2048 × 1282 pixels.
- The window's graphics memory is freed at every start of the game, also with Boost off.

**Gone**
- The launcher's replacement of itself by a downloaded one, with Suspect's own updates of the launcher.
- The Linux launcher, the older versions, the website and the maintenance tools of Suspect's repository. They are in Suspect's.
