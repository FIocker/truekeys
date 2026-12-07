# truekeys

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/img/banner-dark.gif">
    <img alt="The keyboard and mouse layout changing with the player's state: on foot, aiming, weapon wheel, car, aircraft, parachute, menus" src="docs/img/banner-light.gif" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://fivenine.github.io/truekeys/"><img src="docs/img/open-map.svg" alt="Open the interactive control map" height="56"></a>
</p>

Native keyboard & mouse controls for one console build of a game that PC hosts can run
(`game.exe`, the supported build below). Each key sends the game's **own control actions** for
the player's current state, on foot, in each kind of vehicle, in menus, instead of pretending to
be a controller. The mouse turns the camera inside the game's own camera update, and button
prompts show keycaps instead of controller buttons.

Nothing from the game is included. The plug-in is linked into **your own copy** of the game's
exe by a patcher; the original file is only read.

## Supported build

| File | SHA-256 |
|---|---|
| `game.exe` | `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993` |

The runtime uses fixed code addresses of this build. The patcher refuses any other file.

## What you need

- Your own copy of the supported `game.exe`.
- A host that runs it on PC and
  - delivers raw mouse input (`WM_INPUT`) to the game's window,
  - does **not** also turn keyboard and mouse into a controller (keys would act twice),
  - runs the patched copy (`game_truekeys.exe`) the way it runs the original.

## Build

Requirements: [rustup](https://rustup.rs) (the toolchain and Windows target in
`rust-toolchain.toml` install themselves), Python 3 with Pillow.

```sh
cargo build --release                      # target/x86_64-pc-windows-msvc/release/truekeys_runtime.dll
python3 tools/build_icon_library.py        # out/input_icons_truekeys.gfx
python3 patcher/truekeys_patch.py /path/to/game.exe
```

From a release download (the build's output with `patcher/`), only the last step is needed:
`python3 patcher/truekeys_patch.py /path/to/game.exe` (Python 3 on Windows too).

The patcher writes next to `game.exe`:

- `game_truekeys.exe`: your exe with the runtime linked in;
- `input_icons_truekeys.gfx`: the keycap / button icon library;
- `truekeys.ini`: the default bindings (only if there is none yet, so your edits stay).

Launch `game_truekeys.exe` from your host in place of `game.exe`.

Unit tests run on the build machine: `cargo test --target x86_64-unknown-linux-gnu -p truekeys-controls -p truekeys-runtime`
(use your host triple).

## Using it

- **Bindings:** `truekeys.ini` next to the game. Saved changes apply within a second while the
  game runs. The file documents its own format.
- **Shift+F10** turns the plug-in off and on.
- **Logs** next to the game: `truekeys.log` (start-up, icon library, prompt keycaps) and
  `truekeys-run<N>.log` (bindings read, states, key presses).

### Default controls

Every layout is also on the [interactive control map](https://fivenine.github.io/truekeys/). Click a state to open its layout:

<details>
<summary><b>On foot</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/foot-dark.png">
  <img alt="On foot: keyboard and mouse bindings" src="docs/img/foot-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Aiming (right mouse held)</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/aim-dark.png">
  <img alt="Aiming (right mouse held): keyboard and mouse bindings" src="docs/img/aim-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Weapon wheel (Tab held)</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/wheel-dark.png">
  <img alt="Weapon wheel (Tab held): keyboard and mouse bindings" src="docs/img/wheel-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Car & motorbike</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/car-dark.png">
  <img alt="Car & motorbike: keyboard and mouse bindings" src="docs/img/car-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Bicycle</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bicycle-dark.png">
  <img alt="Bicycle: keyboard and mouse bindings" src="docs/img/bicycle-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Boat</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/boat-dark.png">
  <img alt="Boat: keyboard and mouse bindings" src="docs/img/boat-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Helicopter & plane</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/air-dark.png">
  <img alt="Helicopter & plane: keyboard and mouse bindings" src="docs/img/air-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Parachute</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/parachute-dark.png">
  <img alt="Parachute: keyboard and mouse bindings" src="docs/img/parachute-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Lockpicking minigames</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/lockpick-dark.png">
  <img alt="Lockpicking minigames: keyboard and mouse bindings" src="docs/img/lockpick-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Menus & map</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/menu-dark.png">
  <img alt="Menus & map: keyboard and mouse bindings" src="docs/img/menu-light.png" width="100%">
</picture>
</p>
</details>

## Troubleshooting

**The host stops at start-up: "build unknown", or "no table of … for this build".**
Hosts that keep fixes per game build recognise the build by the exe's hash. The patched copy
(`game_truekeys.exe`) has a different hash from the original, so the host doesn't know it and
refuses to start. The host needs to be told that the exe is a patched copy of your original.

For **larp-amd** (4.5.1), add that option, and a controls mode that leaves keys to truekeys:

1. Get larp-amd's source at 4.5.1:
   ```sh
   git clone https://github.com/iceboerg00/larp-amd
   cd larp-amd
   git checkout v2026.12.06-amd-4.5.1
   ```
2. Save the patch below as `truekeys-larp.patch` in that folder and apply it:
   ```sh
   git apply truekeys-larp.patch
   ```
   It adds `LARP_RETAIL_EXE` (run a patched copy as the original build), `LARP_CONTROLS=native`
   (raw mouse for truekeys' camera, keys left to truekeys; only Enter, Backspace, Y and the
   arrows press the stand-in pad, for the screens before truekeys starts), and the arrow keys'
   extended scan codes.
3. Build larp-amd the way its own README describes, and use that `larp.exe`.
4. Before larp starts (in `launch.ps1`, or your shell), set:
   ```powershell
   $env:LARP_RETAIL_EXE = "C:\path\to\your\original\game.exe"
   $env:LARP_CONTROLS = "native"
   $env:LARP_PROMPTS = "xbox"
   ```
   `LARP_RETAIL_EXE` must name the **unmodified** exe. `LARP_PROMPTS=xbox` leaves the prompts to
   truekeys (larp's own keycaps would draw over them). Then launch `game_truekeys.exe` as you
   launched `game.exe` before.

The log then shows `retail as … (LARP_RETAIL_EXE; run file …)` and the build's name instead of
`build unknown`.

<details>
<summary><b>truekeys-larp.patch</b> (for larp-amd 4.5.1)</summary>

```diff
diff --git a/apps/larp/src/run.rs b/apps/larp/src/run.rs
index 9c5c25f..4c4918c 100644
--- a/apps/larp/src/run.rs
+++ b/apps/larp/src/run.rs
@@ -22,7 +22,23 @@ pub fn run(
     larp_hle::modules::lifecycle::wait_for_previous();
     let cfg = larp_core::Config::load()?;
     let original = std::fs::read(exe).with_context(|| format!("reading {}", exe.display()))?;
-    let prepared = larp_loader::prepare(&original)?;
+    let mut prepared = larp_loader::prepare(&original)?;
+    // `LARP_RETAIL_EXE=<path>`: the executable run is a patched copy of that retail build (a
+    // mod linked in by a patcher, e.g. truekeys: added sections, a new entry point), so the
+    // build's checks and hooks go by the retail file's hash. The prepared image keeps its own
+    // name.
+    if let Some(retail) = std::env::var_os("LARP_RETAIL_EXE").filter(|v| !v.is_empty()) {
+        let retail = std::path::PathBuf::from(retail);
+        let stock = std::fs::read(&retail).with_context(|| format!("reading {}", retail.display()))?;
+        let stock_hash = blake3::hash(&stock);
+        anyhow::ensure!(
+            larp_game::identify(&stock_hash.to_hex()).is_some(),
+            "LARP_RETAIL_EXE is no known build ({})",
+            stock_hash.to_hex()
+        );
+        println!("retail as      {} (LARP_RETAIL_EXE; run file {})", stock_hash.to_hex(), prepared.file_hash.to_hex());
+        prepared.original_hash = stock_hash;
+    }
     let hash = prepared.original_hash.to_hex();
     let build = larp_game::identify(&hash);
     match build {
diff --git a/crates/larp-hle/src/modules/gameinput.rs b/crates/larp-hle/src/modules/gameinput.rs
index b3bebbb..3d65d7b 100644
--- a/crates/larp-hle/src/modules/gameinput.rs
+++ b/crates/larp-hle/src/modules/gameinput.rs
@@ -210,6 +210,9 @@ trait Source: Send {
 type Rumbler = Box<dyn FnMut(usize, u16, u16) + Send>;
 
 fn fallback(keys: &[KeyState]) -> PadState {
+    if mouse::native_controls() {
+        return mouse::native_pad(keys);
+    }
     if mouse::mnk_enabled() {
         return mouse::mnk_pad(keys);
     }
@@ -1577,7 +1580,7 @@ mod host {
         down.into_iter()
             .map(|vk| KeyState {
                 // SAFETY: plain query.
-                scan_code: unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC_EX) },
+                scan_code: extended_scan(vk, unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC_EX) }),
                 virtual_key: vk,
                 // shortcut: no characters (code point 0);
                 // the title reads scan codes and virtual keys only.
@@ -1586,6 +1589,33 @@ mod host {
             .collect()
     }
 
+    /// The extended keys' scan codes (0xE0xx). Wine's `MapVirtualKeyW(.., MAPVK_VK_TO_VSC_EX)`
+    /// leaves the 0xE0 off, so the title took the arrows, Page Up / Down, Home, End, Insert and
+    /// Delete for the numpad keys with the same code (Page Up came in as Num 9, the arrows as
+    /// Num 8 / 2 / 4 / 6).
+    fn extended_scan(vk: u8, mapped: u32) -> u32 {
+        let code = match vk {
+            0x21 => 0xE049, // Page Up
+            0x22 => 0xE051, // Page Down
+            0x23 => 0xE04F, // End
+            0x24 => 0xE047, // Home
+            0x25 => 0xE04B, // Left
+            0x26 => 0xE048, // Up
+            0x27 => 0xE04D, // Right
+            0x28 => 0xE050, // Down
+            0x2D => 0xE052, // Insert
+            0x2E => 0xE053, // Delete
+            0x5B => 0xE05B, // left Windows
+            0x5C => 0xE05C, // right Windows
+            0x5D => 0xE05D, // menu
+            0x6F => 0xE035, // numpad /
+            0xA3 => 0xE01D, // right Ctrl
+            0xA5 => 0xE038, // right Alt
+            _ => return mapped,
+        };
+        if mapped & 0xFF00 == 0 { code } else { mapped }
+    }
+
     /// The foreground window is one of ours (the title's or our fallback).
     fn focused() -> bool {
         let mut process = 0;
diff --git a/crates/larp-hle/src/modules/gameinput/mouse.rs b/crates/larp-hle/src/modules/gameinput/mouse.rs
index 0607234..a2c1344 100644
--- a/crates/larp-hle/src/modules/gameinput/mouse.rs
+++ b/crates/larp-hle/src/modules/gameinput/mouse.rs
@@ -23,6 +23,11 @@ pub enum ControlsMode {
     Auto,
     Mnk,
     Pad,
+    /// `LARP_CONTROLS=native`: a mod binds keys to the title's own actions (e.g. truekeys).
+    /// The mouse is captured and read raw (for the mod's camera) as in `mnk`, but neither keys
+    /// nor mouse press the pad, except the few keys of [`native_pad`] for the screens before
+    /// the mod runs.
+    Native,
 }
 
 pub fn controls_mode() -> ControlsMode {
@@ -36,6 +41,7 @@ pub fn controls_mode() -> ControlsMode {
         match v.as_str() {
             "mnk" | "kbm" | "kb" | "mouse" | "keyboard" => ControlsMode::Mnk,
             "pad" | "controller" | "gamepad" => ControlsMode::Pad,
+            "native" | "actions" => ControlsMode::Native,
             _ => ControlsMode::Auto,
         }
     })
@@ -45,6 +51,22 @@ pub fn mnk_enabled() -> bool {
     controls_mode() != ControlsMode::Pad
 }
 
+/// The keys bound to the title's actions by a mod ([`ControlsMode::Native`]).
+pub fn native_controls() -> bool {
+    controls_mode() == ControlsMode::Native
+}
+
+/// The stand-in pad in [`ControlsMode::Native`]: Enter = A, Backspace = B, Y = Y and the arrows
+/// = the D-pad, for start-up screens and menus before the mod runs (it ignores these pad
+/// buttons while it handles their keys itself); nothing else, no sticks, no triggers.
+pub(super) fn native_pad(keys: &[KeyState]) -> PadState {
+    const KEYS: [(u8, u32); 7] = [(0x0D, A), (0x08, B), (b'Y', Y), (0x26, UP), (0x28, DOWN), (0x25, LEFT), (0x27, RIGHT)];
+    PadState {
+        buttons: KEYS.iter().filter(|(vk, _)| key_held(keys, *vk)).fold(0, |all, (_, bit)| all | bit),
+        ..PadState::default()
+    }
+}
+
 static RAW_DX: AtomicI32 = AtomicI32::new(0);
 static RAW_DY: AtomicI32 = AtomicI32::new(0);
 static WHEEL_ACCUM: AtomicI32 = AtomicI32::new(0);
@@ -691,3 +713,31 @@ mod tests {
         assert_eq!(parse_vk("0x45"), Some(0x45));
     }
 }
+
+#[cfg(test)]
+mod native_tests {
+    use super::*;
+
+    fn key(vk: u8) -> KeyState {
+        KeyState { scan_code: 0, code_point: 0, virtual_key: vk, dead_key: false }
+    }
+
+    /// `LARP_CONTROLS=native`: only Enter, Backspace, Y and the arrows press the pad; the keys
+    /// the mod binds to actions (W A S D, Space, Tab, Q, E, Z, C, the mouse's keys...) press
+    /// nothing.
+    #[test]
+    fn the_native_pad_has_only_the_start_up_keys() {
+        let all: Vec<KeyState> = (1u8..=0xFE).map(key).collect();
+        let pad = native_pad(&all);
+        assert_eq!(pad.buttons, A | B | Y | UP | DOWN | LEFT | RIGHT);
+        assert_eq!((pad.left_trigger, pad.right_trigger), (0.0, 0.0));
+        assert_eq!((pad.left_x, pad.left_y, pad.right_x, pad.right_y), (0.0, 0.0, 0.0, 0.0));
+        let game_keys: Vec<KeyState> = [b'W', b'A', b'S', b'D', 0x20, 0x09, b'Q', b'E', b'Z', b'C', 0x10, 0x11, 0x1B]
+            .into_iter()
+            .map(key)
+            .collect();
+        assert_eq!(native_pad(&game_keys), PadState::default());
+        assert_eq!(native_pad(&[key(0x0D)]).buttons, A);
+        assert_eq!(native_pad(&[key(0x27), key(0x08)]).buttons, RIGHT | B);
+    }
+}
diff --git a/crates/larp-loader/src/prepare.rs b/crates/larp-loader/src/prepare.rs
index b6b3868..ae6f368 100644
--- a/crates/larp-loader/src/prepare.rs
+++ b/crates/larp-loader/src/prepare.rs
@@ -22,12 +22,16 @@ pub struct PreparedImage {
     pub bytes: Vec<u8>,
     /// BLAKE3 of the original bytes: identifies the exact build.
     pub original_hash: blake3::Hash,
+    /// BLAKE3 of the bytes this image was made from; names the patched copy. Differs from
+    /// `original_hash` when a patched copy of a retail build runs as that build
+    /// (`LARP_RETAIL_EXE`).
+    pub file_hash: blake3::Hash,
 }
 
 impl PreparedImage {
     /// File name for the patched copy, unique per original build.
     pub fn file_name(&self) -> String {
-        format!("larp-image-{}.dll", &self.original_hash.to_hex()[..16])
+        format!("larp-image-{}.dll", &self.file_hash.to_hex()[..16])
     }
 }
 
@@ -110,6 +114,7 @@ pub fn prepare(original: &[u8]) -> Result<PreparedImage, PrepareError> {
         info,
         bytes,
         original_hash: blake3::hash(original),
+        file_hash: blake3::hash(original),
     })
 }
 
```

</details>

**Keys do two things at once (for example a key also presses a controller button).**
The host is turning keyboard and mouse into a controller on top of truekeys. Switch the host's
own keyboard & mouse mapping off, but keep it passing raw mouse input to the game (see the next
entry). On larp-amd: `LARP_CONTROLS=native` (patch above), not `mnk` or `auto`.

**The mouse doesn't turn the camera.**
truekeys reads raw mouse input (`WM_INPUT`) from the game's window. If the host's "controller
only" mode stops delivering it, `truekeys-run<N>.log` says *no WM_INPUT has reached the mod's
window hook*. Use a host mode that keeps raw mouse input without mapping keys to a controller.

**Prompts show controller buttons, or two kinds of keycaps.**
truekeys draws keycaps itself. Switch the host's own button-prompt replacement off (keep the
stock prompts there), and check that `input_icons_truekeys.gfx` is next to the patched exe;
`truekeys.log` says *library: … loaded* when it found it.

**The patcher says "not the supported build".**
Your `game.exe` is a different version. Only the build with the SHA-256 above is supported.

**No `truekeys.log` appears next to the game.**
The original exe was launched, not the patched copy. Launch `game_truekeys.exe` (the name is
your exe's name plus `_truekeys`).

When asking for help, include `truekeys.log`, the newest `truekeys-run<N>.log`, and your host's
log from the start of the run.

## How it works

- **Patcher** (`patcher/truekeys_patch.py`): checks the exe's SHA-256, adds one section holding an entry
  stub and the runtime (rebased, its relocations merged into the exe's), and points the entry
  point at the stub. The stub calls `truekeys_start(image base)`, then the game's own entry, so the
  plug-in is in place before any game code runs.
- **Runtime** (`crates/runtime`, a freestanding DLL with no imports): finds the Windows functions
  it needs through the game's import table and the loaded system modules, serves the icon
  library to every UI movie that asks for the game's own, swaps controller icons in prompts for
  the keycaps of the keys bound to them, and starts the controls.
- **Controls** (`crates/controls`): per frame (from the game's pad update) reads the keys, works out
  the player's state, and hands the bound actions' values to the game's action readers. Most
  keys are native bindings: the game's own keyboard device is attached to the player's controls
  and each action gets the key as its source, so the game itself decides what is active.
- **Host layer** (`crates/host`): Windows plumbing without a C runtime: allocator, files, log,
  checked call-site redirects.
- **Icon library** (`tools/build_icon_library.py`): written from scratch (SWF / Scaleform GFx
  tags, AVM2 bytecode) with the pictures in `assets/`; only the class names the game looks icons
  up by come from the game.

## Layout

```
crates/host       Windows plumbing (no_std)
crates/controls   the controls
crates/runtime    the DLL the patcher links in (keycaps, start-up)
patcher/          truekeys_patch.py
tools/            build_icon_library.py
assets/keycaps    keycap and stick pictures (glyphs.bin = keycap order)
assets/kenney     Kenney "Input Prompts" pictures used for controller buttons
config/           default truekeys.ini
docs/             the control map page (GitHub Pages) and the README images
data/actions.tsv  the game's action table: index, name hash, name (where used)
```

## License

MIT (see `LICENSE`) for everything except the third-party pictures listed in `THIRD-PARTY.md`.
