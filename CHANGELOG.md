# Changes

## 1.3.0 (2026-12-30)

**New: the 4 GB mode**
- A fourth level of HYPED MODE for cards with 4 GB of memory, on Classic and on Native: 1280x720 with DLSS or FSR, the smallest textures, the Series S profile, no structures for ray tracing, no generated frames, shorter distances, a quarter of the people and cars, and 30 FPS at most.
- **Even lighter** for PCs on which it still stutters: drawn at 640x360, very few people and cars, simpler sun shadows.
- A larger card is held to 4 GB, to try it without such a card. On Classic the engine then goes by 4 GB in all it does, with 3200 MB for the game, which is what Windows gives of a real one.
- The page says how much of the card's memory the last game took on Classic, and what helps beside the settings.
- The first page and the guide tell who has a 4 GB card that there is a mode for it.
- Of Turbo's switches it leaves out the one that brings textures into the card beside the drawing, which needs room that such a card does not have.

**New: the launcher's look in the game**
- Classic's loading box, F9 and F10 menus, notes, window and taskbar icon are HYPED's: name, logo and colours. Native has the name, the icon and the window before the game; its F1 menu is still Suspect's.
- It is done on the PC before the first start with an engine, and works on the engines still to come as long as they are built alike. Nothing in how an engine works is changed, and the shaders that were made stay valid.
- **Settings → HYPED look in the game** turns it off and puts the original file back.
- Discord no longer shows "Suspect" while you play. It shows nothing until the launcher has an application of its own there.
- Backups and reports are called HYPED Saves, HYPED Backups and HYPED Report. A folder "Suspect Backups" gets the new name, with all that is in it.

**New: ready-made saves**
- The library has pages where others share saves that are further on (100% with about $998 million, 100%, 99%, 65%, 37%). A ZIP that arrives in the Downloads folder is found and played with one click. The own saves are copied first, and the game's settings stay the player's.

## 1.2.0 (2026-12-30)

**More FPS**
- Max FPS is set for each PC. It chooses the render size, the draw distance, the textures and, for cards with 8 GB or less on Classic, the console profile and a cap on the card's memory, by the card, the screen and the processor. It never makes an option heavier than it was.
- The HYPED MODE page lists what Max FPS changed on this PC, with the value before.
- Max FPS chosen in 1.0 or 1.1 is chosen again once by the new rules, unless one of its options was changed by hand since.
- With Turbo or Max FPS, the game goes before other programs on the processor, and Windows does not slow it down to save power.

**Faster**
- The window is on the screen at once, in the colour of the HYPED MODE, instead of after a logo in a second hidden browser window: after 0.1 s and not 0.5 s on a Windows machine without a graphics card.
- The PC is read while the window loads, not afterwards.
- Coming back to the first page no longer waits for the card and the driver to be read again.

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
