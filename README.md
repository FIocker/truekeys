# native-truekeys (`Night6767` Fork of `FiveNine/truekeys`)

**100% Native Keyboard & Mouse Controls — Zero Gamepad Emulation.**

This repository is organized into **2 clean folders** + **2 frontpage files**:

- **[`Night6767/`](Night6767/)** — Night6767's host-side native KBM engine (`src/`), ready-to-use keybindings (`config/`), full reverse-engineering dev notes (`research/DEV-NOTES-native-input.md`), and standalone `.txt` probes & Ghidra scripts (`research/probes/`).
- **[`FiveNine-upstream/`](FiveNine-upstream/)** — FiveNine's original standalone `truekeys` DLL runtime, PE patcher, Scaleform keycap icon pipeline, interactive control map, and upstream docs (kept intact).
- **[`AI-REBUILD-PROMPT.md`](AI-REBUILD-PROMPT.md)** — Copy-paste prompt so an AI coding assistant builds & installs everything for you step-by-step.
- **`README.md`** — This guide.

> **Supported game build:** `game.exe` (SHA-256 `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993`).  
> **No game files or copyrighted assets are included.** You must supply your own copy of the supported `game.exe` and your own `larp` host source.

---

## Beginner's Step-by-Step Guide (How to Use `Night6767/`)

### Before You Start — What You Need (Plain English)

| Thing | What it is | Where it comes from |
|---|---|---|
| **`game.exe`** | The game file itself. Only **one** build works (hash above). | Your own copy. Check it in PowerShell: `Get-FileHash "C:\path\to\game.exe"` — the `Hash` must start with `E95020B2`. If it doesn't, stop: this won't work with your version. |
| **`larp`** | The PC program that runs the game. You already use it if the game runs on your PC. | You need its **source code** (a folder with `Cargo.toml`, `apps\`, `crates\` inside) to rebuild `larp.exe`. This repository does **not** include it. |
| **Launcher folder** | The folder you start the game from. It has `bin\larp.exe` (and usually `options.ini`, `launch.ps1` or a `.bat`). | Already on your PC. |
| **Rust** | The tool that turns the source code into `larp.exe`. | Free: [rustup.rs](https://rustup.rs). |

**How to open PowerShell in a folder:** open the folder in File Explorer, click the address bar, type `powershell` and press Enter. (Or Shift + right-click inside the folder → *Open in Terminal*.)

**Make a backup first:** copy your launcher's `bin\larp.exe` to `bin\larp.exe.bak`. If anything goes wrong, delete the new `larp.exe` and rename `larp.exe.bak` back — that undoes everything.

### Easiest Way — Let an AI Do It For You (Recommended for Beginners)
1. Click the green **`Code`** button on GitHub → **`Download ZIP`**, then unzip the folder anywhere on your PC.
2. Open [`AI-REBUILD-PROMPT.md`](AI-REBUILD-PROMPT.md) and copy the prompt inside the code block.
3. Open your AI coding assistant (Cursor, Antigravity, Claude Code, Codex, Copilot, etc.) in the unzipped folder and **paste the prompt**.
4. The AI will check if Rust is installed, ask where your `larp` source folder is, copy the 3 files from `Night6767/src/`, build `larp.exe`, and set up your config automatically.

---

### Manual Step-by-Step Guide (No AI Needed)

#### Step 1: Install Prerequisites (One-Time)
1. Install **Rust** from [rustup.rs](https://rustup.rs) (on Windows, also accept the Visual Studio C++ Build Tools prompt if you don't have it yet). Afterwards, close and reopen PowerShell and run `cargo --version` — it should print a version number.
2. Make sure you already have a working `larp` **source** folder on your PC (see the table above). Put it somewhere **outside** OneDrive / synced folders, e.g. `C:\larp-src`.

#### Step 2: Copy Night6767's 3 Native Input Files into Your `larp` Source
Copy these 3 files from **`Night6767/src/`** into your `larp` source tree:

| Copy From (`native-truekeys`) | Copy To (your `larp` source) |
|---|---|
| `Night6767/src/native_input.rs` | `<larp-src>/apps/larp/src/native_input.rs` |
| `Night6767/src/native.rs` | `<larp-src>/crates/larp-hle/src/native.rs` |
| `Night6767/src/mapmouse.rs` | `<larp-src>/crates/larp-hle/src/mapmouse.rs` |

*(If you are patching a fresh upstream `larp` tree, make sure `apps/larp/src/main.rs` calls `native_input::install(...)`, `crates/larp-hle/src/lib.rs` exports `pub mod native;` and `pub mod mapmouse;`, and `crates/larp-hle/src/modules/gameinput.rs` sets the `0xE000` extended scan-code flag on arrow keys and disables `MapPad` when `crate::native::enabled()` is true. See [`Night6767/research/DEV-NOTES-native-input.md`](Night6767/research/DEV-NOTES-native-input.md) for exact details.)*

#### Step 3: Build `larp.exe`
Open PowerShell in your `larp` source folder and run:
```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\larp-build\larp-main"
cargo build --release -p larp
```
The first build takes several minutes. It worked when the last line says **`Finished `release` profile`**. If it says `error`, copy the whole error text to an AI assistant (or open an issue).

When it finishes, **close the game**, then copy the built binary (keep your `larp.exe.bak` backup):
- From: `%LOCALAPPDATA%\larp-build\larp-main\release\larp.exe`
- To: `<your-launcher-folder>\bin\larp.exe`

#### Step 4: Copy the Keybindings & Turn Native Input On
1. Copy [`Night6767/config/native-bindings.ini`](Night6767/config/native-bindings.ini) into your launcher folder (next to `options.ini`).
2. **Tell `larp` to use it.** The engine only switches on when these environment variables are set **before** `larp.exe` starts. `LARP_NATIVE_INPUT` and `LARP_NATIVE_BINDINGS` are **required** — without them nothing happens.

   If your launcher starts the game with a **`launch.ps1`** (PowerShell), add these lines near the other `$env:LARP_...` lines:
   ```powershell
   $env:LARP_NATIVE_INPUT = "1"                                         # required: turn the engine on
   $env:LARP_NATIVE_BINDINGS = "C:\path\to\launcher\native-bindings.ini" # required: FULL path of the file
   $env:LARP_NATIVE_CAMERA = "1"                                        # mouse camera through the game's own look
   $env:LARP_MENU_POINTER = "hover"                                     # mouse hover / clicks in menus
   $env:LARP_MAP_MOUSE = "1"                                            # mouse on the world map
   $env:LARP_CONTROLS = "kbm"                                           # host must not fake a controller
   $env:LARP_NATIVE_LOOK_SCALE = "0.00030"                              # mouse speed
   $env:LARP_NATIVE_AIM_SCALE = "0.45"                                  # aiming speed
   ```
   If it starts with a **`.bat`** file, use `set` instead (no quotes, no spaces around `=`):
   ```bat
   set LARP_NATIVE_INPUT=1
   set LARP_NATIVE_BINDINGS=C:\path\to\launcher\native-bindings.ini
   set LARP_NATIVE_CAMERA=1
   set LARP_MENU_POINTER=hover
   set LARP_MAP_MOUSE=1
   set LARP_CONTROLS=kbm
   set LARP_NATIVE_LOOK_SCALE=0.00030
   set LARP_NATIVE_AIM_SCALE=0.45
   ```
   Replace `C:\path\to\launcher\` with your real launcher folder. (Some launchers translate `options.ini` into these variables — then the `[controls]` lines from [`Night6767/config/options-snippet.ini`](Night6767/config/options-snippet.ini) do the same job. If you are not sure, use the lines above.)
   - **Mouse too fast/slow?** Lower or raise `LARP_NATIVE_LOOK_SCALE` (e.g. `0.00020` slower, `0.00045` faster).
   - **Aiming too fast/slow?** Adjust `LARP_NATIVE_AIM_SCALE` (e.g. `0.35`–`0.60`).

#### Step 5: First Start — Check That It Works
1. Start the game the way you always do.
2. Open the log (`logs\play.log` in your launcher's data/log folder). Near the top it should say **`native input: on`** and list your bindings. If it doesn't, Step 4 is missing a variable.
3. In game: walk with `W A S D`, look with the mouse, open the map with `M`, press `Esc` and hover the menu with the mouse.

#### If Something Goes Wrong
| Problem | Fix |
|---|---|
| `cargo` / `rustc` "is not recognized" | Close and reopen PowerShell after installing Rust (or restart the PC). |
| Build fails with "Access is denied" / files in use | The source or build folder is inside OneDrive/Desktop sync or the game is running. Use the `CARGO_TARGET_DIR` line from Step 3 and close the game. |
| Game starts but keys do nothing new | `LARP_NATIVE_INPUT=1` or `LARP_NATIVE_BINDINGS` is missing or the path is wrong (Step 4). Check `play.log`. |
| A key does two things at once | The host is also turning keys into a controller — set `LARP_CONTROLS=kbm`. |
| Game crashes at start or behaves badly | Put your backup back: delete `bin\larp.exe`, rename `bin\larp.exe.bak` to `larp.exe`. |
| Arrow keys act like the numpad | Your `larp` source is missing the extended scan-code change in `gameinput.rs` (see the note in Step 2). |

**To undo everything:** restore `larp.exe.bak` and delete the `LARP_NATIVE_...` lines from your launch file.

---

## Controls Cheat Sheet (`Night6767/config/native-bindings.ini`)

| Situation | Controls |
|---|---|
| **On Foot** | `W A S D` Move · `Shift` Sprint · `Space` Jump/Climb · `Ctrl` Crouch · `E` Interact/Enter Vehicle · `F` Melee · `Q` Cover · `R` Reload · `X` Switch Shoulder · `G` Quick Throw · `V` Switch Camera · `C` / `Middle Click` Look Behind |
| **Aim & Shoot** | `Right Click` Aim · `Left Click` Shoot · `Scroll Wheel` (while zoomed) Scope / Binocular Zoom |
| **Weapons (`1–5` & Wheel)** | `1` Unarmed · `2` Melee (Knife) · `3` Sidearm (Handgun) · `4` Equipment (press repeatedly to cycle Binoculars ↔ Flashlight ↔ Fishing Rod) · `5` Longarms (Rifles/Shotguns/SMGs) · **`Scroll Wheel`** cycles **weapons + Unarmed only** (skips `4` gadgets) · `Tab` (hold) Weapon Wheel |
| **Vehicles** | `W / S` Accelerate / Brake · `A / D` Steer · `Space` Handbrake · `Left Click` Shoot · `Right Click` Aim · `H` Headlights · `, / .` Radio Prev/Next · `V` Camera |
| **Aircraft** | `W / S` Throttle · `A / D` Yaw · `Numpad 8 / 5` Pitch · `Numpad 4 / 6` Roll |
| **Hotwire Minigame** | Pure `W A S D` (left ring) + `Arrow Keys` (right ring) — mouse decoupled so it never pulls |
| **Menus** | **Mouse Hover** highlights rows & Progress/Achievements cards · **`Left Click`** selects **only** what you are hovering (empty clicks do nothing) · **`Right Click`** / `Esc` / `Backspace` Back · `Tab / Q` Top Tabs · `Up / Down` or `W / S` Scroll long Settings lists |
| **World Map (`M`)** | **Mouse Cursor** tracks 1:1 · **Left-Drag** Pan · **Scroll Wheel** Cursor-Pivot Zoom · **Short Left-Click** (or `Space`) Set/Remove Waypoint · `F` Add Marker · `C` 2D/3D View · `Shift` Recenter |
| **Diagnostics (Optional)** | `F7` Dump inventory & menu hover tree (read-only) · `F8` Toggle press/action log |

---

## Attribution & Code Share (`Night6767` vs. `FiveNine`)

Measured across the Rust codebase in this repository (excluding third-party `mapmouse.rs` base):

| Contributor | Share (%) | Scope in This Repository |
|---|---|---|
| **Night6767** | **~51%** (~6,100 lines of Rust + config, dev notes, `.txt` probes, AI prompt) | [`Night6767/`](Night6767/): `native_input.rs` (`5,984` lines), `native.rs` (`115` lines), native-only `mapmouse.rs` adaptation (`MapPad` gated off + native `take_native_click()` for `INPUT_MAP_MENU_ACCEPT`), `native-bindings.ini`, [`DEV-NOTES-native-input.md`](Night6767/research/DEV-NOTES-native-input.md), [`probes/*.txt`](Night6767/research/probes/), and [`AI-REBUILD-PROMPT.md`](AI-REBUILD-PROMPT.md). |
| **FiveNine** (upstream [`truekeys`](https://github.com/fivenine/truekeys)) | **~49%** (`5,885` lines of Rust + patcher, icon pipeline & docs) | [`FiveNine-upstream/`](FiveNine-upstream/): standalone `truekeys` DLL runtime (`crates/controls`, `crates/host`, `crates/runtime`), PE patcher (`patcher/`), Scaleform keycap icon library (`tools/`, `assets/`), interactive control map (`docs/`), `config/truekeys.ini`, and `larp-amd` patches (`patches/`). |
| **TrustNo1 / Darner** *(third-party, GPL-3.0)* | Base of `mapmouse.rs` (`1,089` lines) | Original World Map mouse hooks (`MapInputHandler` / `MapCam`), adapted by **Night6767** in `Night6767/src/mapmouse.rs` to run 100% natively with `MapPad` disabled. |

---

## What Is Different & What Was Added (`Night6767` vs. `FiveNine`)

| Area | FiveNine (`FiveNine-upstream/`) | Night6767 (`Night6767/`) |
|---|---|---|
| **How It Runs** | Standalone DLL (`truekeys_runtime.dll`) linked into `game_truekeys.exe` via `patcher/truekeys_patch.py`. | **Host-side native engine** compiled directly into `larp` — no `game.exe` binary patching required. |
| **Camera Look & ADS** | Native camera look inside the game's camera update. | Added tuned `LARP_NATIVE_LOOK_SCALE` (`0.00030`) & `LARP_NATIVE_AIM_SCALE` (`0.45`), plus **ramp-momentum zeroing** (`block+0x340` `+0x84/+0x88/+0x8c`) to eliminate console stick coast-after-stop. |
| **Weapon Switching (`1–9` & Scroll Wheel)** | Control-system action bindings (`INPUT_SELECT_WEAPON_*`, `INPUT_SELECT_NEXT/PREV_WEAPON`). | **Added direct native equip via `0x5332f0` + `comp 0x26` SwissTable auto-population** (filtered strictly to local player `comp 0x19 + 0x10`, always equipping to active hand `slot = 0`, deduplicated by `def`). **Category-grouped `1–9` hotbinds** with GTA V PC–style **in-slot cycling** (`1` Unarmed, `2` Melee, `3` Sidearm, `4` Equipment cycling Binoculars ↔ Flashlight ↔ Fishing Rod, `5` Longarms) and **weapons-only mouse wheel** (skips key `4` gadgets; yields to scope zoom & weapon wheel). |
| **World Map Mouse** | Standard menu/map bindings. | **Added 100% native World Map mouse** (`mapmouse.rs` with `MapPad` gated off): live cursor (`0x23246d0`), 1:1 left-drag pan (`0x22daac0`), cursor-pivot wheel zoom (`0x22daf20`), and **short-click LMB waypoint** (`INPUT_MAP_MENU_ACCEPT = 0x0c`, `< 4px` threshold so dragging never drops stray waypoints). |
| **Menu Hover & Clicks** | Game menu bindings + keycap prompts. | **Added FWUI focus-tree hover engine** (`0x583f9b0` / `0xcab350` / `0x232e580` / `0x232f300`): instant hover (`150ms/120ms`), **hover-only LMB clicks** (empty background clicks do nothing), **RMB back**, dynamic-list row `[0]` fix (`b153`), **Progress / Achievements 14-card huge panel unwrapping** (`vt +0x6311fe0 → +0x631ad00`, depth-2 highlight), and **edge-card auto-scroll lock** (`ANIMALS` carousel fix). |
| **Hotwire Minigame** | Stick/mouse pointing. | **Decoupled mouse** from hotwire (prevents left-pull drift); pure **WASD** (left ring) + **Arrow keys** (right ring) with extended scan-code fix (`0xE000`). |
| **Scope Zoom, Camera & Radio** | Core layout. | Added scope/binocular wheel zoom (`INPUT_SNIPER_ZOOM_IN/OUT_SECONDARY` & `_ONLY`), camera switch (`V`), and vehicle radio (`,` / `.`). |
| **Research, Probes & AI Rebuild** | Upstream `README.md`. | **Added** [`Night6767/research/DEV-NOTES-native-input.md`](Night6767/research/DEV-NOTES-native-input.md), standalone `.txt` probes & Ghidra scripts in [`Night6767/research/probes/`](Night6767/research/probes/), and [`AI-REBUILD-PROMPT.md`](AI-REBUILD-PROMPT.md). |

### Known Uncompleted / TODO (Cleanly Removed from Runtime)
- **Top horizontal `Tab`/`Q` bar clicking** (Pause/Map `vt +0x63149a0` & Settings top tabs): use keyboard **`Tab` / `Q`**.
- **Settings mouse wheel & vertical scrollbar dragging**: use keyboard **`Up / Down`** arrows or **`W / S`**.
- Full reverse-engineering details and next steps are documented in [`Night6767/research/DEV-NOTES-native-input.md`](Night6767/research/DEV-NOTES-native-input.md).

---

## Want FiveNine's Original Standalone DLL + Patcher Instead?
All of FiveNine's original files are preserved untouched inside **[`FiveNine-upstream/`](FiveNine-upstream/)**:
```sh
cd FiveNine-upstream
cargo build --release                      # target/x86_64-pc-windows-msvc/release/truekeys_runtime.dll
python3 tools/build_icon_library.py        # out/input_icons_truekeys.gfx
python3 patcher/truekeys_patch.py /path/to/game.exe
```
