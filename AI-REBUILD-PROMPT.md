# AI Rebuild & Setup Prompt (`native-truekeys` — Night6767 Fork)

**Total beginner?** Download this repository as a ZIP, unzip it, open your favorite AI coding assistant (Cursor, Antigravity, Claude Code, Codex, Copilot, etc.) in the unzipped folder, and **copy-paste the entire prompt below**. The AI will check what you have installed, tell you what to download if anything is missing, wire everything into your `larp` source, build it, and walk you through testing.

---

```text
You are helping me set up and build `native-truekeys` (Night6767's 100% native keyboard & mouse engine — zero gamepad emulation) from this repository.

Assume I am a total beginner: explain each step in plain English, one step at a time, check my system before asking me to install anything, and tell me clearly when I have to do something myself (and exactly what to click or type). Never upload, push or post anything, never ask for passwords, and never download a `larp` source or game files for me — ask me where mine are.

First, inspect this repository layout:
- `README.md` — overview, controls cheat sheet, and Night6767 vs FiveNine comparison.
- `Night6767/src/native_input.rs` — host-side native KBM engine (native bindings, camera look + ramp-momentum fix, 1-9 category weapon cycling + weapons-only mouse wheel via 0x5332f0 & comp 0x26, FWUI menu hover + hover-only LMB + RMB back + Progress carousel auto-scroll lock, F7/F8 diagnostics).
- `Night6767/src/native.rs` — shared HLE native mouse/wheel/camera state.
- `Night6767/src/mapmouse.rs` — 100% native World Map mouse (cursor, 1:1 drag pan, cursor-pivot zoom, short-click LMB waypoint via `take_native_click()`, with `MapPad` gated off in native mode).
- `Night6767/config/native-bindings.ini` — ready-to-use native PC keybindings.
- `Night6767/config/options-snippet.ini` — `[controls]` config & recommended sensitivity environment variables.
- `Night6767/research/DEV-NOTES-native-input.md` — full reverse-engineering notes, RVAs, struct layouts, safe probe guide, and known uncompleted items.
- `Night6767/research/probes/*.txt` — standalone probe snippets & Ghidra headless scripts (reference only; do not compile).
- `FiveNine-upstream/` — FiveNine's original standalone `truekeys` DLL + PE patcher + keycap icon library (kept intact for reference or DLL-patcher builds).

Step 1 — Check my prerequisites & ask me 2 quick questions:
1. Check if Rust (`rustc`, `cargo`) is installed. If not, give me the exact link/command to install rustup (and MSVC Build Tools on Windows if needed) and wait for me to finish.
2. Ask me:
   - Do I want to integrate **Night6767's host-side native KBM engine** into my `larp` source (recommended — no `game.exe` binary patching needed), and if so, what is the folder path to my `larp` source?
   - OR do I want to build **FiveNine's standalone `truekeys_runtime.dll` + patcher** from `FiveNine-upstream/`?
3. Remind me that I must supply my own copy of the supported `game.exe` (SHA-256 `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993`) — no game files are included in this repo. Ask for its path and check it with `Get-FileHash`; if the hash differs, stop and tell me it will not work.
4. Ask for my launcher folder (the one with `bin\larp.exe`) and back up `bin\larp.exe` to `bin\larp.exe.bak` before changing anything.

Step 2 — Integrate `Night6767/` into my `larp` source:
1. Copy:
   - `Night6767/src/native_input.rs` -> `<larp-src>/apps/larp/src/native_input.rs`
   - `Night6767/src/native.rs` -> `<larp-src>/crates/larp-hle/src/native.rs`
   - `Night6767/src/mapmouse.rs` -> `<larp-src>/crates/larp-hle/src/mapmouse.rs`
2. Verify `<larp-src>/apps/larp/src/main.rs` declares `mod native_input;` and calls `native_input::install(...)` at title load, and `<larp-src>/crates/larp-hle/src/lib.rs` exports `pub mod native;` and `pub mod mapmouse;`.
3. Verify `<larp-src>/crates/larp-hle/src/modules/gameinput.rs`:
   - ORs `0xE000` into the scan code for extended navigation keys (`0x21..=0x28 | 0x2D | 0x2E | 0x5B..=0x5D | 0x6F | 0xA3 | 0xA5`) so arrow keys work natively instead of acting like Numpad.
   - Gates off `mapmouse::take_pad()` (`MapPad`) whenever `crate::native::enabled()` is true so zero gamepad emulation runs.
4. Set `CARGO_TARGET_DIR` to a fast local path outside Desktop/OneDrive (e.g. `%LOCALAPPDATA%\larp-build\larp-main` on Windows) and build:
   `cargo build --release -p larp`
5. Ask me to close the game, then copy the compiled `larp.exe` into my launcher's `bin/` folder (the backup from Step 1 stays), and copy `Night6767/config/native-bindings.ini` into my launcher folder.
6. Find how my launcher starts the game (`launch.ps1`, a `.bat`, or a shortcut) and add these environment variables there, set BEFORE `larp.exe` starts. The first two are REQUIRED (the engine reads them; without them nothing is bound):
   - `LARP_NATIVE_INPUT=1`
   - `LARP_NATIVE_BINDINGS=<full path to native-bindings.ini>`
   - recommended: `LARP_NATIVE_CAMERA=1`, `LARP_MENU_POINTER=hover`, `LARP_MAP_MOUSE=1`, `LARP_CONTROLS=kbm`, `LARP_NATIVE_LOOK_SCALE=0.00030`, `LARP_NATIVE_AIM_SCALE=0.45`.
   Show me the exact lines you add. If my launcher already turns `options.ini` into these variables, the `[controls]` lines from `Night6767/config/options-snippet.ini` are enough instead.

Step 3 — Verify & walk me through my first in-game test:
1. Confirm the build compiled cleanly with zero errors ("Finished `release` profile").
2. After my first start, read my `play.log` and confirm it says `native input: on` and lists the bindings; if not, find which variable is missing.
3. Give me a simple test checklist:
   - On foot: mouse look & ADS feel, `1` Unarmed, `2` Melee, `3` Sidearm, `4` Equipment cycling (press `4` repeatedly), mouse wheel cycling weapons only.
   - Menus: hover highlights items, LMB only clicks hovered items, RMB goes back, Progress/Achievements cards hover without runaway scrolling.
   - World Map (`M`): mouse cursor, left-drag pan, scroll zoom, short left-click waypoint.
4. If I want to tune sensitivity or rebind a key, show me the exact line in `native-bindings.ini` or the env var to change.
5. If anything breaks, tell me how to undo it: delete the new `bin\larp.exe`, rename `bin\larp.exe.bak` back to `larp.exe`, and remove the `LARP_NATIVE_...` lines.
```
