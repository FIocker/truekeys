# truekeys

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

| On foot | | In vehicles | | Menus | |
|---|---|---|---|---|---|
| W A S D | move | W / S | accelerate / brake | Enter, Space, LMB | accept |
| Mouse | camera | A / D | steer | LCtrl, Esc, RMB | back |
| LMB / RMB | attack / aim | Space | handbrake | Q / E | previous / next tab |
| Space | jump | E | horn | R | option (map marker) |
| LShift | sprint | H | headlights | W A S D, arrows | navigate |
| LCtrl | crouch | LShift / LCtrl | lean forward / back | | |
| F | enter / exit vehicle | Mouse wheel | weapon | | |
| E | interact | **Helicopter / plane** | | | |
| Q | cover | W / S | throttle | | |
| R | reload, melee | A / D | rudder | | |
| Tab (hold) | weapon wheel | Num8 / Num5, Up / Down | pitch | | |
| G | quick throw | Num4 / Num6, Left / Right | roll | | |
| CapsLock | focus mode | | | | |
| N | phone | | | | |
| M | map | | | | |
| Esc, P | pause | | | | |

In the weapon wheel the mouse moves the pointer, Q / E cycle the hovered slot, LMB equips, and
the mouse wheel switches a worn item's style. In lockpick minigames W A S D is the left stick
and the mouse the right stick.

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
data/actions.tsv  the game's action table: index, name hash, name (where used)
```

## License

MIT (see `LICENSE`) for everything except the third-party pictures listed in `THIRD-PARTY.md`.
