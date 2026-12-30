<p align="center"><img src="docs/home.webp" width="100%" alt="HYPED LAUNCHER"></p>

<h1 align="center">HYPED LAUNCHER</h1>

<p align="center">More FPS with one click, and back with one click. A launcher that draws nothing until you touch it.<br>
Windows 10 and 11, x64 · free and open source (GPL-3.0-or-later)</p>

<p align="center"><b><a href="https://github.com/Hypz36/HYPED-LAUNCHER/releases/latest">Download</a></b> · <a href="#start">Start</a> · <a href="#hyped-mode">HYPED MODE</a> · <a href="#what-is-faster">What is faster</a> · <a href="#credits">Credits</a></p>

You need your own copy of the game (version 1.0.2.1). No game file is included or downloaded.

## Start

<p align="center"><img src="docs/guide.webp" width="80%" alt="The guide of the first start: where your game is"></p>

1. Download `HYPED-Launcher.exe` from [Releases](https://github.com/Hypz36/HYPED-LAUNCHER/releases/latest) and open it. It is not signed, so SmartScreen may warn. `SHA256SUMS.txt` has its checksum.
2. The first time, a guide takes you through the rest:
   - **What you need** — 64-bit Windows 10 or 11, your own copy of the game (1.0.2.1), and about 11 GB free for the engine and the shaders it makes.
   - **Your game** — choose or drop the folder that has `game_scarlett_master.exe` in it. Nothing is copied or changed.
   - **An engine** — **Classic** is for NVIDIA cards (GTX 16, RTX 20 or newer) and has Turbo. **Native** is for NVIDIA, AMD and Intel.
   - **The first start** — it gets the shaders ready and can take 30 minutes or more. That is normal, and it is once.
3. Choose the **HYPED MODE** and press **Play**, which is on every page.

Already using Suspect? HYPED LAUNCHER uses the same data folder (`%LOCALAPPDATA%\Suspect`), so your engines, caches, settings and saved games are there from the first start. Don't run both launchers at the same time.

## HYPED MODE

<p align="center"><img src="docs/hyped.webp" width="80%" alt="Max FPS and what it changed on this PC"></p>

| | What it does | Picture |
| --- | --- | --- |
| **Off** | Your own settings | Yours |
| **Turbo** (Classic) | Turns on 8 switches the engine has and leaves off. They do the same work with less waiting on the processor. The game goes before other programs on the processor | No picture setting changes |
| **Max FPS** (Classic and Native) | Turbo on Classic, plus a lighter picture **set for your PC**: a lower render size with DLSS or FSR, shorter distances, ray tracing at its least, fewer people and cars. A card with 8 GB or less also gets smaller textures and, on Classic, a cap on its memory and the lighter console profile | Lighter |
| **4 GB** (Classic and Native) | The low-end mode, for cards with 4 GB of memory: [what it does](#4-gb-cards) | The lightest |

The whole window takes the colour of the mode: red, orange, yellow, and blue for 4 GB. **Off** puts back every setting that was there before. What you changed by hand in between stays yours.

Max FPS looks at your card, its memory, your screen and your processor, and shows each option it changed with the value it had. It uses the engine's own rules, for example no render size under 540 lines, and never makes an option heavier than you had it.

**Turbo's gain has not been measured.** It depends on the PC. **Performance → HYPED MODE** has a button that prepares four runs, without and with Turbo, on a route you drive, so you can see what it gives on yours. If Turbo causes trouble, choose **Off**.

## 4 GB cards

<p align="center"><img src="docs/4gb.webp" width="80%" alt="The 4 GB mode, with the card's memory in the last game"></p>

The game was made for a console with far more memory than 4 GB. The **4 GB** mode gives up what takes the card's memory and can be done without:

- 1280x720, drawn at 742x418 and enlarged with DLSS or FSR
- the smallest textures, and the console profile of the Xbox Series S
- no ray tracing: no structures for rays are built at all
- no generated frames and no neural rendering, which take hundreds of MB
- shorter distances, a quarter of the people and cars, no depth of field and no motion blur
- 30 FPS at most, for an even pace

**Even lighter** goes one step further, with 640x360, very few people and cars, and simpler sun shadows. On Classic the page shows how much of the card's memory the last game took, so you see whether it fitted.

It works on a larger card too. The game then gets only the 3.2 GB that Windows gives a game of a 4 GB card on Classic, and at most 4 GB on Native. So you can see how it runs without having such a card.

**What to expect.** It looks clearly worse than on a larger card, and light in rooms can be wrong without ray tracing. The settings were checked with the engine itself, but **nobody has played with this mode on a real 4 GB card yet**. Suspect's notes on Native have a player's log from an RTX 3050 Laptop with 4 GB at about 30 FPS, with settings that they do not name. The first minutes in a new place can stutter while shaders and textures arrive. [Tell us how it runs on yours](https://github.com/Hypz36/HYPED-LAUNCHER/issues).

## In the game

<p align="center"><img src="docs/loading.webp" width="70%" alt="The box shown while the pipelines are made, in the launcher's red"></p>

The engines wear the launcher's look: the box while the pipelines are made, the menus and panels (F9, F10), the notes over the game, the window, and the icon in the taskbar. The launcher does this on your PC before the first start with an engine. It changes names, colours and pictures in the engine's file and nothing else, so the engine runs exactly as it was built, and the shaders you have stay valid. The file that came is kept beside it. **Settings → HYPED look in the game** puts it back.

On **Native** this is the name, the icon and the window before the game. Its own menu in the game (F1) still has Suspect's look, because Native unpacks it only when the game starts.

## Start further on

<p align="center"><img src="docs/saves.webp" width="80%" alt="Saves that other players share, and one that was just downloaded"></p>

Played it all before? **Library → Saved games** has ready-made saves: 100% with about $998 million, 100%, 99% right before the last mission, 65%, and 37% with both characters. **Open page** takes you to the page of whoever shares it. Download the ZIP there, and the launcher finds it in your Downloads and plays it with one click.

- Your own saves are copied to the library first. **Go back** to them there at any time.
- Only the saved game is taken from the ZIP: no program, and no game setting, so the language stays yours.
- The launcher brings none of these saves and does not vouch for them. They were chosen by what their pages say, and not played through.

The card needs mesh shaders: GTX 16, RTX 20 or newer, or for Native also RX 6000 or newer and Intel Arc. The PC needs 16 GB of memory, better more, and a page file on an SSD that Windows manages, because what does not fit on the card goes there.

## What is faster

Measured against Suspect v3.1.1, whose code this is built on, on the same machine and one after the other (Linux, 2 processor cores, no graphics card). With a graphics card the first difference is smaller. The FPS in the game were **not** measured.

| | Suspect 3.1.1 | HYPED 1.1.0 |
| --- | --- | --- |
| First page on screen | 1.3 to 1.4 s | **0.2 s** |
| Drawing while nobody touches the window | never stops | **none** |
| Memory of the interface's scripts | 4.3 MB | **2.3 MB** |
| Unpacking and checking an engine (337 MB ZIP) | 3.4 s | **1.4 s** |

Version 1.2.0 against 1.1.0, nine starts of each on a Windows machine without a graphics card, the middle one:

| | 1.1.0 | 1.2.0 |
| --- | --- | --- |
| Window on the screen | 0.5 s | **0.1 s** |
| First page in it | 0.73 s | **0.63 s** |

- The window is flat type and colour. There is no 3D scene, no blur and no glow, so the graphics card is the game's.
- The window opens first, and your PC is read while its page loads.
- Downloads are checked while they arrive, not read again afterwards, and are unpacked on several cores.
- Only the language in use is loaded.

## What stays the same

- **The engines are Suspect's official ones.** They are downloaded from Suspect's releases and checked by SHA-256. They are trained on real play when they are built, and a rebuild without that would be slower. That is why the launcher changes only [their look](#in-the-game), and not how they work.
- HYPED LAUNCHER never replaces itself. When there is a new version it tells you and opens the download page.
- The Linux launcher is not part of this version.

## Build it

With [Rust](https://rustup.rs) and the Visual Studio C++ tools on Windows:

```powershell
pwsh -File scripts\build-launcher.ps1
```

The program goes to `dist\`. GitHub also builds and tests every change: see [Actions](https://github.com/Hypz36/HYPED-LAUNCHER/actions). To make a release, raise the version in `launcher/src-tauri/Cargo.toml` and `tauri.conf.json`, and write a new release on GitHub with a tag such as `v1.0.1`: the files are built, tested and added to it by themselves.

`launcher/` is the launcher. `engine/` is the source of Suspect Classic as it came: the launcher shares its settings code, and its tests read it. What is changed in the engine's file is `launcher/src-tauri/src/look/dress.rs`.

## Credits

HYPED LAUNCHER is a modified version of [Suspect](https://github.com/DKSus17/Suspect) v3.1.1 by the Suspect project, made by Hypz36 since 2026-12-29. Nearly all of the work here is theirs and that of the projects they build on. Problems with this version go to [this repository's issues](https://github.com/Hypz36/HYPED-LAUNCHER/issues), not to them.

Everyone's credits and third-party licences are in [launcher/NOTICE.md](launcher/NOTICE.md) and [engine/NOTICE.md](engine/NOTICE.md). The licence is [GPL-3.0-or-later](LICENSE), without any warranty.

This project is not made, sponsored or endorsed by the game's authors or publishers, nor by Suspect. The pictures above show the interface with sample data. Typefaces: [Anybody](https://github.com/Etcetera-Type-Co/Anybody) and [Sofia Sans](https://github.com/lettersoup/Sofia-Sans).
