# AI Rebuild & Integration Prompt (`native-truekeys` — Night6767 Fork)

Copy and paste the prompt below into any coding AI assistant after downloading or cloning this repository ZIP. The assistant will inspect your local environment, tell you if any prerequisites are missing, integrate Night6767's host-side native KBM engine into your `larp` source (or build FiveNine's `truekeys_runtime.dll`), and guide you through configuration and verification.

---

```text
You are helping me build and integrate the `native-truekeys` (Night6767 fork of FiveNine's `truekeys`) 100% native keyboard & mouse input system for `larp` (zero gamepad emulation).

First, inspect this repository's contents:
- `README.md` — overview, Night6767 vs FiveNine feature comparison, and supported build SHA-256.
- `larp-native/src/native_input.rs` — host-side native KBM engine (controls, camera look + ramp fix, 1-9 category weapon cycling + weapons-only scroll wheel via 0x5332f0 & comp 0x26, FWUI menu hover + hover-only LMB + RMB back + Progress carousel auto-scroll lock, F7/F8 probes).
- `larp-native/src/native.rs` — shared HLE native mouse/wheel/camera state.
- `larp-native/src/mapmouse.rs` — native-only World Map mouse (cursor, drag pan, cursor-pivot zoom, short-click LMB waypoint via `take_native_click()`, with `MapPad` gated off in native mode).
- `larp-native/config/native-bindings.ini` — tuned native keybindings.
- `larp-native/config/options-snippet.ini` — `[controls]` config & recommended sensitivity env vars.
- `research/DEV-NOTES-native-input.md` — full reverse-engineering notes, RVAs, struct layouts, and known uncompleted items.
- `research/probes/*.txt` — standalone probe snippets & Ghidra headless scripts (reference only; do not compile).

Step 1 — Check prerequisites and ask me anything you need:
1. Check if Rust (`rustc`, `cargo`) is installed; if not, tell me how to install it via rustup.
2. Ask me for the path to my `larp` source directory (if I want the host-side `larp-native` integration) OR ask if I want to build FiveNine's standalone `truekeys_runtime.dll` + patcher instead.
3. Remind me that I must supply my own copy of the supported `game.exe` (SHA-256 `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993`) — no game files are included.

Step 2 — Integrate `larp-native/` into my `larp` source (host-side native KBM path):
1. Copy:
   - `larp-native/src/native_input.rs` -> `<larp-src>/apps/larp/src/native_input.rs`
   - `larp-native/src/native.rs` -> `<larp-src>/crates/larp-hle/src/native.rs`
   - `larp-native/src/mapmouse.rs` -> `<larp-src>/crates/larp-hle/src/mapmouse.rs`
2. Verify `apps/larp/src/main.rs` declares `mod native_input;` and calls `native_input::install(...)` at title load, and `crates/larp-hle/src/lib.rs` exports `pub mod native;` and `pub mod mapmouse;`.
3. Verify `crates/larp-hle/src/modules/gameinput.rs` sets the `0xE000` extended scan-code flag on arrow/navigation keys (`0x21..=0x28 | 0x2D | 0x2E | 0x5B..=0x5D | 0x6F | 0xA3 | 0xA5`) and gates off `MapPad` when `crate::native::enabled()` is true.
4. Keep `CARGO_TARGET_DIR` outside Desktop/OneDrive (e.g. `%LOCALAPPDATA%\larp-build\larp-main` on Windows) and build with:
   `cargo build --release -p larp`
5. Copy the built `larp.exe` into my launcher's `bin/` directory, copy `larp-native/config/native-bindings.ini` next to the launcher, and help me apply `larp-native/config/options-snippet.ini` (`native_input = on`, `LARP_NATIVE_LOOK_SCALE=0.00030`, `LARP_NATIVE_AIM_SCALE=0.45`, `LARP_MAP_MOUSE=1`).

Step 3 — Verify & guide me through first test:
1. Verify `cargo build --release -p larp` succeeds cleanly.
2. Give me a short in-game verification checklist (mouse look & ADS, `1-5` weapon/gadget cycling + weapons-only scroll wheel, hover-only menu LMB + RMB back, Progress carousel, and World Map cursor/drag/zoom/LMB waypoint).
3. If I want to extend or debug new weapons/menus later, use the safe probe patterns in `research/DEV-NOTES-native-input.md` and `research/probes/*.txt`, and always decompile before guessing offsets.
```
