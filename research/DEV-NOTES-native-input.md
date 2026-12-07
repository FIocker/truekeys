# Native Input Engineering & Reverse-Engineering Dev Notes (`Night6767` Fork)

> **Target build:** `game.exe` (SHA-256 `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993`, preferred image base `0x140000000`).  
> **Design rule:** **100% native keyboard & mouse input — zero gamepad emulation.** No virtual controller, no `MapPad` pad-button pulses, no `keyboard_driving` stick faking, no direct camera-angle override outside the game's own look pipeline.

---

## 1. Architecture Overview

This fork preserves FiveNine's upstream `truekeys` standalone DLL + patcher (`crates/{controls,host,runtime}`, `patcher/`, `tools/`) untouched, and adds Night6767's **host-side native KBM engine** under [`larp-native/`](../larp-native/):

| File | Role |
|---|---|
| `larp-native/src/native_input.rs` | Core host-side native KBM engine: control-system binding patcher, analog KBM source feeds (`0x9ab1bc0` / `0xa75a50`), camera look smoother & ramp-momentum fix, native `1–9` category weapon cycling + weapons-only scroll wheel (`0x5332f0` + `comp 0x26`), FWUI menu hover & hover-only LMB click gating, and F7/F8 diagnostics. |
| `larp-native/src/native.rs` | Shared atomic state between the HLE layer (`larp-hle`) and `native_input.rs`: raw mouse deltas, menu scroll notches, capture state, look zoom scale. |
| `larp-native/src/mapmouse.rs` | Native-only World Map mouse integration (ported from Darner / TrustNo1 GPL-3.0 and adapted by Night6767 to gate off `MapPad` when native input is active, while driving the game's own `0x23246d0` cursor, `0x22daac0` drag pan, `0x22daf20` cursor-pivot zoom, and emitting `take_native_click()` for `INPUT_MAP_MENU_ACCEPT`). |
| `larp-native/config/native-bindings.ini` | Complete native bindings profile (on-foot, aiming, vehicles, boats, aircraft, parachute, hotwire WASD+Arrows, scope wheel zoom, map short-click waypoint, menu hover LMB & RMB back). |

---

## 2. Reverse-Engineered RVAs & Call Chains

All RVAs are relative to the loaded title image base (`0x140000000`). Always verify function prologues (`>= 5` whole instruction bytes) before hooking with `callhook::hook_entry`.

### 2.1 Native KBM Device & Control System
- **`0x9ab1bc0`** — Game's own Keyboard/Mouse device singleton (registry slot 0, vtable `0x65f2100`).
- **`0xa75a50`** — `KBM_SET_SOURCE(device, *mut state, source_id, *const flags, value)`: feeds native analog/digital sources (`0x2000+` stick axes, `0x2100+vk` value-copy keys, `0x2200+n` combo keys, action-button sources) directly into the game's control evaluator.
- **`0xab77b90`** — Control system global (vtable `0x65b4a10`). Mappings come in 3 classes:
  - `PLAIN` (`0x65b4c80`, size `0x60`), `STEPS` (`0x65b4e00`, size `0x78`), `THRESHOLD` (`0x65b4f20`, size `0x50`).
- **Extended Key Scan Codes (`gameinput.rs`):** `MapVirtualKeyW(vk, MAPVK_VK_TO_VSC_EX)` omits the `0xE0` prefix for arrows, Home/End, PageUp/Down, Ins/Del, causing the title's key-index lookup (`0x43a1f60`) to misread arrows as Numpad keys. OR-ing `0xE000` for extended VKs (`0x21..=0x28 | 0x2D | 0x2E | 0x5B..=0x5D | 0x6F | 0xA3 | 0xA5`) fixes arrow keys natively.

### 2.2 Camera Look Pipeline & Sensitivity
- Mouse deltas feed directly into the game's own camera look block (`LARP_NATIVE_LOOK_SCALE`, default `0.00030`) with an ADS multiplier (`LARP_NATIVE_AIM_SCALE`, default `0.45`, detected via `block + 0x20` zoom scale `< 0.95`).
- **Ramp momentum fix:** Zeroing `block + 0x340` ramp accumulator fields (`+0x84 / +0x88 / +0x8c`) eliminates console thumbstick acceleration/coast-after-stop feel so mouse look stops dead when the hand stops.

### 2.3 Weapon Equip API (`0x5332f0`) & Inventory SwissTable (`comp 0x26`)
- **`0x5332f0`** — `EquipWeapon(mgr: u64, guid_ptr: *const [u64; 2], slot: u32, opts_ptr: *const [u8; 48]) -> u32`
  - Prologue (7 bytes): `41 57 41 56 56 57 53` (`push r15; push r14; push rsi; push rdi; push rbx`).
  - **`mgr`:** Local player's `CPedEquippedWeapons` = `ecs_component(base, 0x19) + 0x10`. Filtering our hook strictly to `mgr == comp19 + 0x10` prevents NPC peds from polluting player weapon tracking.
  - **`slot`:** **Must always pass `0` (active right hand).** Passing a weapon's holster slot (`2`) stows it into the holster instead of drawing it.
  - **`opts` (48 bytes, verified from `0x4aa2f10`):**
    - `+0x00..+0x08` = `0x0000_0003_0000_0002u64` (animated equip)
    - `+0x0d..+0x0f` = `0x0101u16`
    - `+0x20..+0x24` = `0` for GUID equip, or `0xa2719263` (`WEAPON_UNARMED`) with zero GUID to holster/go unarmed.
- **Inventory SwissTable (`0x54164a0` layout):**
  - `comp26 = ecs_component(base, 0x26)` → `inv = *(comp26 + 0x18)` → `tab = *(inv + 0x10)`
  - `groups = *(u32*)(tab + 0x60)` (power of two), `table_ptr = *(u64*)(tab + 0x68)`
  - Group stride = `0x190` bytes: 16 control bytes (`byte & 0x80 == 0` ⇒ occupied) followed by 16 × `0x18`-byte entries `{ guid_lo: u64, guid_hi: u64, item_ptr: u64 }`.
- **Item → Weapon Definition → Slot Tables (`0xc59a70`, `0x1138570`, `0x11385c0`, `0x11385d0`, `0x2ec1e50`, `0x2ec2430`, `0x2ee4600`):**
  - `eq = *(item_ptr + 0x78)` (`CEquippableItem`)
  - `def = *(eq + 0x28)` (definition singleton — deduplicating by `def` prevents duplicate keys across reloads)
  - `info = *(def + 0x10)` (`CItemInfo` / `CWeaponInfo`): `+0x20` = weapon hash, `+0x364` bit 1 = firearm flag, `+0x110` (`u16` count at `+0x118`) → `[0]+0x28` → `+0x20` = ammo hash.
  - `cfg = *(eq + 0x30) ?: *(def + 0x100)` → 3 slot tables at `cfg + 0x28 / +0x30 / +0x38` → `holder + 0x10` → `(+0x14 count, +0x18 u32[])`.
    - `slot 0` = right hand, `slot 1` = left hand, `slots 2..3` = holsters (Sidearms), `slot >= 4` = back/sling (Longarms).
- **Category-Grouped `1–9` Hotbinds & Weapons-Only Mouse Wheel:**
  - `1` = Unarmed, `2` = Melee (Knife `0x7155cd2c`), `3` = Sidearm (Handgun `0x32e2eb0a`, holstered slots `2,3`), `4` = Equipment/Gadgets (Binoculars `0x316c3f7e` ↔ Flashlight `0x44e775a3` ↔ Fishing Rod `0x6260cdb7`), `5` = Longarms (sling slot `>= 4`), `6` = Hand-only ammo/throwables.
  - Repeated presses of a category key cycle through all items in that bucket (GTA V PC style).
  - On-foot mouse wheel cycles **weapons + Unarmed only**, skipping key `4` gadgets (and yields to scope/binocular zoom when `look_zoom() < 0.95` and to the weapon wheel when `Tab` is held).

### 2.4 World Map Mouse (`mapmouse.rs` + `INPUT_MAP_MENU_ACCEPT`)
- Hooks `MapInputHandler` (`0x2322ea0` update, `0x2323df0` bind, `0x2322a20` unbind, `0x2322dc0` dtor) to drive the game's own map cursor (`0x23246d0`), 1:1 drag pan (`0x22daac0`), and cursor-pivot wheel zoom (`0x22daf20`).
- **100% Native Mode:** `MapPad` gamepad button pulses are gated off when `crate::native::enabled()` is true.
- **Short-Click LMB Waypoint:** On `WM_LBUTTONUP` with movement `< 4px` (`MAP_DRAG_THRESHOLD_SQ = 16`, i.e., not a drag), `mapmouse::take_native_click()` triggers a 100 ms pulse on virtual key `0x0c`, bound in `native-bindings.ini` to **`INPUT_MAP_MENU_ACCEPT` (`0x8dddc16e`)**. Dragging pans smoothly with zero accidental waypoints.

### 2.5 FWUI Menu Hover, Hover-Only LMB & Carousel Auto-Scroll Fix
- Hooks `0x583f9b0` (UI system message handler, vtable `0x619e180`) to track live UI systems and runs per-frame on `0xcab350` (UI input broadcaster).
- Calls the game's own verified focus helpers: `fwui_get_bounds` (`0x108abf0`), `fwui_dyn_list_widget` (`0x8e84e0`), `fwui_list_item_id0` (`0x2a2bc50`), `fwui_ctrl_set_target` (`0x232f300`), `fwui_ctrl_process_focus` (`0x232e580`), `fwui_mgr_set_target` (`0x2a28820`), `fwui_mgr_process_focus` (`0x2a28670`).
- **Key fixes discovered via live F7 hover-tree dumps:**
  1. **Instant hover:** Reduced open/steady settle delays (`150 ms` / `120 ms`).
  2. **Dynamic list row `[0]` (`b153` bug):** Active dynamic-list row `[0]` has `b153 == 0, b155 == 1, (flags148 & 0x400) == 0`. Dropping `b153 == 1` from `h_visible` restores hovering back to row `[0]`.
  3. **Huge Progress / Achievements cards:** Root widget `vt +0x6311fe0` (viewport) wraps a single child `vt +0x631ad00` (14-card horizontal strip) whose cards (`976×1458`) nest `ROW_HIGHLIGHT_VTABLE` (`0x61a0f90`) 2 levels deep. Unwrapping single-child scroll containers (without calling `h_selectable_row` on the wrapper) + depth-2 highlight search + 40% clip-overlap tolerance makes all 14 cards hoverable and clickable.
  4. **Edge-card auto-scroll lock (`ANIMALS` fix):** When focusing a partially-clipped card (`!h_inside(r, clip)`), `WHEEL_LOCK` is immediately latched at `(nx, ny)` so the game smoothly scrolls the card into view and **stops** instead of chaining all the way to the end of the carousel.
  5. **Hover-only LMB + RMB Back:** `vk_down(VK_LBUTTON)` returns `false` in menus (`!mouse_captured() && !is_map_active()`) whenever `HOVER_ON_ITEM` is `false` — clicking empty background space does nothing, while `RMB` (`INPUT_FRONTEND_CANCEL = Mouse2`) navigates back cleanly.

---

## 3. How to Build Safe Live Probes (What Worked & Pitfalls Avoided)

All probe source snippets are stored as `.txt` files in [`research/probes/`](probes/):

1. **Always wrap memory reads in SEH / `ReadProcessMemory`:** Never dereference raw game pointers directly in Rust. Use `copy(addr, len)` + `hptr(addr)` (`0x1_0000..0x7FFF_FFFF_FFFF`) + `hobj(base, ptr)` (verifies vtable lies inside the loaded PE image).
2. **Validate parent/list chains before calling game helpers:**
   - Before `fwui_get_bounds` (`0x108abf0`), walk `+0x70` parents up to 32 hops and verify every ancestor has an in-image vtable (`h_bounds_safe`).
   - Before `fwui_is_focusable` (`0x232f250` / `0x2a295f0`), validate every entry in `node + 0x78` (`h_focusable_safe`) — unvalidated entries crash inside `0x230a693`.
3. **Never write to shared mapping sets in-place:** Growing a shared source set in-place corrupts neighboring mapping vtables (caught via hardware write-watch at `0xee940c`). Always allocate/copy cleanly.
4. **Always filter hooks to the local player:** Functions like `0x5332f0` run for every NPC in the world. Checking `mgr == ecs_component(base, 0x19) + 0x10` isolates the local player cleanly.
5. **Pair static Ghidra headless scripts with F7 live dumps:** Use [`ghidra-headless-scripts.txt`](probes/ghidra-headless-scripts.txt) (`DecompileTo.java`, `FindWeaponCategories.java`, `InspectVtable.java`) to confirm struct offsets and function prologues *before* writing a single hook, then confirm live values with a read-only F7 dump.

---

## 4. Known Uncompleted / Future TODO Items

These items were investigated and intentionally **removed from the runtime** to keep the build 100% stable, and are documented here for future contributors:

- **Top Horizontal `Tab`/`Q` Bar Clicking (Pause/Map & Settings):**
  - *What we found:* The Pause/Map top bar (`JASON & LUCIA | MAP | BRIEF | PROGRESS`) is widget `vt +0x63149a0` (active tab index at `+0x338`, `[Tab]`/`[Q]` icon siblings). The Settings top bar (`CONTROL SCHEME | CONTROLLER | ... | ACCOUNT`) sits inside `top root` at `y = 120..240` outside the active list controller.
  - *Why it's uncompleted:* Synthetic `Tab`/`Q` key pulses injected via `GameInput::keys()` caused 2-step jumps with delay on the Map top bar and did not trigger Settings tabs reliably. A clean future fix should decompile the `vt +0x63149a0` vtable slots (`+0x68: 0x2a2c660`, `+0x70: 0x2a2c6b0`, `+0x78: 0x2a2c710`, `+0xe8: 0x2a2c760`) to call the native `SetActiveTab(index)` method directly instead of pulsing `Tab`/`Q`.
- **Settings Menu Mouse Wheel & Vertical Scrollbar Dragging:**
  - *What we found:* `INPUT_FRONTEND_UP` / `INPUT_FRONTEND_DOWN` pulses reach the control system, and `GameInput::keys()` extended `Up`/`Down` arrow pulses are read by the keyboard device, but Settings' dynamic list (`dyn list: true`) did not scroll reliably via synthetic pulses or scrollbar drag.
  - *Workaround:* Use keyboard **Up/Down arrows** or **W/S** to scroll long Settings lists, and **Tab / Q** to switch top tabs.
- **Untested Gameplay Situations:** Aircraft pitch/roll tuning, boat/parachute/swimming fine-tuning, and additional weapon categories (shotguns, rifles, snipers, throwables) beyond the verified Melee / Sidearm / Equipment set.
