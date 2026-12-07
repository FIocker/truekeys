# native-truekeys (`Night6767` Fork of `FiveNine/truekeys`)

> **100% Native Keyboard & Mouse Controls — Zero Gamepad Emulation.**  
> This fork preserves **FiveNine's** original standalone `truekeys` DLL + patcher (`crates/`, `patcher/`, `tools/`, `assets/`, `docs/`) completely intact, and adds **Night6767's** host-side native KBM engine (`larp-native/`), reverse-engineering dev notes (`research/`), standalone `.txt` probes (`research/probes/`), and an **AI Rebuild Prompt** ([`AI-REBUILD-PROMPT.md`](AI-REBUILD-PROMPT.md)) so anyone can download the ZIP and rebuild/integrate it with AI assistance.

---

## Attribution & Code Share (`Night6767` vs. `FiveNine`)

Measured across the Rust source in this repository (excluding third-party `mapmouse.rs` base):

| Contributor | Share (%) | Scope in This Repository |
|---|---|---|
| **Night6767** | **~51%** (~6,100 lines of Rust + config, dev notes, probes, AI prompt) | Host-side native KBM engine in [`larp-native/`](larp-native/): `native_input.rs` (`5,984` lines), `native.rs` (`115` lines), native-only `mapmouse.rs` adaptation (gating off `MapPad` + `take_native_click()` for `INPUT_MAP_MENU_ACCEPT`), `native-bindings.ini`, [`research/DEV-NOTES-native-input.md`](research/DEV-NOTES-native-input.md), [`research/probes/`](research/probes/), and [`AI-REBUILD-PROMPT.md`](AI-REBUILD-PROMPT.md). |
| **FiveNine** (upstream [`truekeys`](https://github.com/fivenine/truekeys)) | **~49%** (`5,885` lines of Rust + patcher, icon pipeline & docs) | Original standalone `truekeys` DLL runtime (`crates/controls`, `crates/host`, `crates/runtime`), PE patcher (`patcher/`), Scaleform keycap icon library (`tools/`, `assets/`), interactive control map (`docs/`), `config/truekeys.ini`, and `larp-amd` patches (`patches/`). |
| **TrustNo1 / Darner** *(third-party, GPL-3.0)* | Base of `mapmouse.rs` (`1,089` lines) | Original World Map mouse hooks (`MapInputHandler` / `MapCam`), adapted by **Night6767** in `larp-native/src/mapmouse.rs` to disable `MapPad` controller emulation in native mode and emit native `INPUT_MAP_MENU_ACCEPT` short clicks. |

---

## What Is Different & What Was Added (`Night6767` vs. `FiveNine`)

| Area | FiveNine (`truekeys` upstream) | Night6767 (`larp-native/` additions & changes) |
|---|---|---|
| **Injection Method** | Standalone DLL (`truekeys_runtime.dll`) linked into `game_truekeys.exe` via `patcher/truekeys_patch.py`. | **Host-side native engine** compiled directly into `larp` (`larp-native/src/`) — no `game.exe` binary patching required. |
| **Camera Look & ADS** | Native camera look inside the game's camera update. | Added tuned `LARP_NATIVE_LOOK_SCALE` (`0.00030`) & `LARP_NATIVE_AIM_SCALE` (`0.45`), plus **ramp-momentum zeroing** (`block+0x340` `+0x84/+0x88/+0x8c`) to remove console stick coast-after-stop. |
| **Weapon Switching (`1–9` & Scroll Wheel)** | Control-system action bindings (`INPUT_SELECT_WEAPON_*`, `INPUT_SELECT_NEXT/PREV_WEAPON`). | **Added direct native equip via `0x5332f0` + `comp 0x26` SwissTable auto-population** (filtered strictly to local player `comp 0x19 + 0x10`, always equipping to active hand `slot = 0`, deduplicated by `def`). **Category-grouped `1–9` hotbinds** with GTA V PC–style **in-slot cycling** (`1` Unarmed, `2` Melee/Knife, `3` Sidearm/Handgun, `4` Equipment: Binoculars ↔ Flashlight ↔ Fishing Rod, `5` Longarms) and **weapons-only mouse wheel** (skips key `4` gadgets; yields to scope zoom & weapon wheel). |
| **World Map Mouse** | Standard menu/map bindings. | **Added 100% native World Map mouse** (`larp-native/src/mapmouse.rs` with `MapPad` gated off): live cursor (`0x23246d0`), 1:1 left-drag pan (`0x22daac0`), cursor-pivot wheel zoom (`0x22daf20`), and **short-click LMB waypoint** (`INPUT_MAP_MENU_ACCEPT = 0x0c`, `< 4px` threshold so dragging never drops stray waypoints). |
| **Menu Hover & Clicks** | Game menu bindings + keycap prompts. | **Added FWUI focus-tree hover engine** (`0x583f9b0` / `0xcab350` / `0x232e580` / `0x232f300`): instant hover (`150ms/120ms`), **hover-only LMB clicks** (clicking empty menu background does nothing), **RMB back**, dynamic-list row `[0]` fix (`b153`), **Progress / Achievements 14-card huge panel unwrapping** (`vt +0x6311fe0 → +0x631ad00`, depth-2 highlight), and **edge-card auto-scroll lock** (`ANIMALS` carousel fix). |
| **Hotwire Minigame** | Stick/mouse pointing. | **Decoupled mouse** from hotwire (prevents left-pull drift); pure **WASD** (left ring) + **Arrow keys** (right ring) with extended scan-code fix (`0xE000`). |
| **Scope Zoom, Camera & Radio** | Core layout. | Added scope/binocular wheel zoom (`INPUT_SNIPER_ZOOM_IN/OUT_SECONDARY` & `_ONLY`), camera switch (`V`), and vehicle radio (`,` / `.`). |
| **Research, Probes & AI Rebuild** | Upstream `README.md`. | **Added** [`research/DEV-NOTES-native-input.md`](research/DEV-NOTES-native-input.md), standalone `.txt` probes & Ghidra headless scripts in [`research/probes/`](research/probes/), and [`AI-REBUILD-PROMPT.md`](AI-REBUILD-PROMPT.md). |

### Known Uncompleted / TODO (Documented in Dev Notes, Removed from Runtime)
- **Top horizontal `Tab`/`Q` bar clicking** (Pause/Map `vt +0x63149a0` & Settings top tabs): use keyboard **`Tab` / `Q`**.
- **Settings mouse wheel & vertical scrollbar dragging**: use keyboard **Up/Down arrows** or **W/S**.
- See [`research/DEV-NOTES-native-input.md`](research/DEV-NOTES-native-input.md#4-known-uncompleted--future-todo-items) for full reverse-engineering findings and next steps.

---

## Quick Start (Download ZIP + AI Rebuild)

- **Want to rebuild/integrate `larp-native/` into your `larp` host?** Open [`AI-REBUILD-PROMPT.md`](AI-REBUILD-PROMPT.md), copy the prompt, and paste it into your AI coding assistant.
- **Want to build FiveNine's standalone `truekeys_runtime.dll` + patcher?** Follow FiveNine's original instructions below.

---

## Original `truekeys` Documentation (FiveNine)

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

Click a problem to open it. When asking for help, include `truekeys.log`, the newest
`truekeys-run<N>.log` and your host's log from the start of the run.

<details>
<summary><b>The host stops at start-up: "build unknown" / "no table of … for this build"</b></summary>

&nbsp;

**Cause.** Hosts that keep fixes per game build recognise the build by the exe's hash. The
patched copy (`game_truekeys.exe`) has a different hash from the original, so the host doesn't
know it and stops. Renaming the patched copy to the original name doesn't help: the hash is still
different.

**Fix.** The host has to be told that the exe is a patched copy of your original. For
**larp-amd 4.5.1**, apply the patch in [`patches/larp-amd-4.5.1.patch`](patches/larp-amd-4.5.1.patch)
and rebuild larp:

1. Get larp-amd's source and add truekeys' changes with the script
   [`patches/larp-amd-truekeys.ps1`](patches/larp-amd-truekeys.ps1). It finds each spot by its
   code, skips anything already added, and writes nothing if a spot can't be found:

   ```powershell
   git clone https://github.com/iceboerg00/larp-amd
   cd larp-amd
   Invoke-WebRequest https://raw.githubusercontent.com/FiveNine/truekeys/main/patches/larp-amd-truekeys.ps1 -OutFile larp-amd-truekeys.ps1
   powershell -ExecutionPolicy Bypass -File larp-amd-truekeys.ps1
   ```
   It lists each change as *added* or *already there*.

   Or, with git on larp-amd 4.5.1 exactly, apply the same changes as a patch (Linux:
   `curl -LO` instead of `Invoke-WebRequest`):
   ```powershell
   git checkout v2026.12.06-amd-4.5.1
   Invoke-WebRequest https://raw.githubusercontent.com/FiveNine/truekeys/main/patches/larp-amd-4.5.1.patch -OutFile larp-amd-4.5.1.patch
   git apply --ignore-whitespace larp-amd-4.5.1.patch
   ```
   Download the files with these commands; don't copy them from the browser.

   Either way, larp gets:
   - `LARP_RETAIL_EXE`: run a patched copy as the original build;
   - `LARP_CONTROLS=native`: raw mouse for truekeys' camera, keys left to truekeys (only Enter,
     Backspace, Y and the arrows press the stand-in pad, for the screens before truekeys starts);
   - the arrow keys' extended scan codes.
2. Build larp-amd the way its own README describes, and use that `larp.exe`.
3. Set these before larp starts (in `launch.ps1`, or your shell):
   ```powershell
   $env:LARP_RETAIL_EXE = "C:\path\to\your\original\game.exe"
   $env:LARP_CONTROLS = "native"
   $env:LARP_PROMPTS = "xbox"
   ```
   `LARP_RETAIL_EXE` must name the **unmodified** exe. `LARP_PROMPTS=xbox` leaves the prompts
   to truekeys.
4. Launch `game_truekeys.exe` the way you launched `game.exe` before.

**Check.** larp's log shows `retail as … (LARP_RETAIL_EXE; run file …)` and the build's name
instead of `build unknown`.

</details>

<details>
<summary><b><code>git apply</code> says "corrupt patch" or "patch does not apply"</b></summary>

&nbsp;

**Cause.** The patch was copied from a web page or saved by an editor, which drops its last line
break or changes its line endings. An earlier version of this page also asked to save the patch
as `truekeys-larp.patch` by copying it; that copy breaks the same way.

Or larp's source isn't a clean 4.5.1: a file was edited (by hand, or by an earlier attempt), or
the checkout of the 4.5.1 tag didn't happen. `git apply` then names the first file that differs.

**Fix.** Use the script in step 1 of *The host stops at start-up* instead: it doesn't need an
exact version or a clean folder. To stay with the patch, delete any copied patch file, download
it with the command in step 1, then reset larp's source to a clean 4.5.1 and apply again:
```powershell
git reset --hard v2026.12.06-amd-4.5.1
git apply --ignore-whitespace larp-amd-4.5.1.patch
```
`git reset --hard` discards changes to larp's own files (the downloaded patch and build output
stay). If it still fails, `git describe --tags --always` and `git status --short` show which
version you're on and what's changed; include them when asking for help.

</details>

<details>
<summary><b>Keys do two things at once (a key also presses a controller button)</b></summary>

&nbsp;

**Cause.** The host turns keyboard and mouse into a controller on top of truekeys.

**Fix.** Switch the host's own keyboard & mouse mapping off, but keep it passing raw mouse input
to the game. On larp-amd: `LARP_CONTROLS=native` (see the first problem), not `mnk` or `auto`.

</details>

<details>
<summary><b>The mouse doesn't turn the camera</b></summary>

&nbsp;

**Cause.** truekeys reads raw mouse input (`WM_INPUT`) from the game's window, and the host isn't
delivering it. `truekeys-run<N>.log` then says *no WM_INPUT has reached the mod's window hook*.

**Fix.** Use a host mode that keeps raw mouse input without mapping keys to a controller
(larp-amd: `LARP_CONTROLS=native`).

</details>

<details>
<summary><b>Prompts show controller buttons, or two kinds of keycaps</b></summary>

&nbsp;

**Cause.** The host replaces the prompts itself, or truekeys didn't find its icon library.

**Fix.** Switch the host's own prompt replacement off (larp-amd: `LARP_PROMPTS=xbox`), and check
that `input_icons_truekeys.gfx` is next to the patched exe. `truekeys.log` says
*library: … loaded* when it found it.

</details>

<details>
<summary><b>The patcher says "not the supported build"</b></summary>

&nbsp;

**Cause.** Your `game.exe` is a different version.

**Fix.** Only the build with the SHA-256 under [Supported build](#supported-build) works.

</details>

<details>
<summary><b>No <code>truekeys.log</code> appears next to the game</b></summary>

&nbsp;

**Cause.** The original exe was launched, not the patched copy.

**Fix.** Launch `game_truekeys.exe` (your exe's name plus `_truekeys`).

</details>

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
patches/          larp-amd changes truekeys needs: a script and a git patch (see Troubleshooting)
```

## License

MIT (see `LICENSE`) for everything except the third-party pictures listed in `THIRD-PARTY.md`.
