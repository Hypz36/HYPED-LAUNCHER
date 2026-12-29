# Changes

## 1.1.0 (2026-12-29)

**New look**
- Its own design: flat colour that says the HYPED MODE (red, orange, yellow), a word that stretches with it, new icon and typefaces (Anybody and Sofia Sans).
- HYPED MODE is chosen on the first page.
- A guide for the first start: what is needed, where the game is, an engine, and what to expect. It comes by itself while something is missing, and is on the first page afterwards.
- The game's folder is found from the folder above it, one further in, or its program. It can be dropped on the window.
- PLAY, the engine and the last session are on every page.
- The parts are named in a bar at the top. There is no hidden menu any more.
- The engines are called Native and Classic.

**Faster**
- No 3D scene, blur or glow. The window draws nothing until it is touched.

**Gone**
- The opening animation and the interface quality setting, which had nothing left to do.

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
