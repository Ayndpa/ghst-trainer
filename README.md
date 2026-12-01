# GHST Trainer

A trainer menu for GTA VI on [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA), as a drop-in mod
DLL: [VIper](https://github.com/viper-community/viper)'s trainer menu (its pages, rows and hotkeys) on the F4 menu
from [Mandy](https://github.com/ProjectLeonida/mandy), with a dark theme and a purple accent. You don't patch
VIctory: VIctory loads every DLL in its mods folder before the game starts.

Single player only. It doesn't contain or download any game files, and it doesn't go online.

Repository: <https://github.com/yrndeen/ghst-trainer> (formerly `yrndeen/leonida-trainer`; the old URL redirects).

## Install

1. Get `ghst-trainer.dll` from the latest [release](https://github.com/yrndeen/ghst-trainer/releases/latest) (or the
   `ghst-trainer` artifact of the latest [build](https://github.com/yrndeen/ghst-trainer/actions/workflows/build.yml)).
2. Copy it to `%LOCALAPPDATA%\victory\mods` (paste that into Explorer's address bar; create the `mods` folder if
   it isn't there). If you set `VICTORY_HOME`, use `%VICTORY_HOME%\mods` instead.
   **If you had `leonida-trainer.dll` there, delete it**: two trainers would both hook the game.
3. Optional: copy `ghst-trainer.example.ini` beside it as `ghst-trainer.ini` to change the hotkeys, F5's vehicle
   and F6's weapons.
4. Start the game through VIctory as usual. VIctory's console should say `Mod ghst-trainer loaded (...)`.

**Uninstall:** delete `ghst-trainer.dll` (and `ghst-trainer.ini`, `ghst-trainer.log` if there) from the mods
folder. Nothing else is changed: no game files, no settings and no VIctory files.

## Menu keys

| Key | Pad | What it does |
|---|---|---|
| **F4** | RB + d-pad left | Open or close the menu |
| **Up / Down** (or numpad 8 / 2) | d-pad up / down | Move |
| **Left / Right** (or numpad 4 / 6) | d-pad left / right | Change a value; on a long list, a page up or down |
| **Enter** (or numpad 5) | A | Select or switch on and off |
| **Letters, digits, space, -** | | On a searchable page (vehicles, weapons, characters): type to filter |
| **Backspace** (or numpad 0) | B | On a searchable page, delete the last letter of the filter; if it is empty, go back |
| **F1** | | Closes GHST's menu, so VIctory's own F1 menu gets the keys |

While the menu is open the game doesn't see these keys and buttons, so the arrows don't move the camera or the
character. On a searchable page, letters, digits, space and minus are hidden too, only while that page is open.
Everything else (WASD, the mouse, every other key) still reaches the game and VIctory. A key that closed
the menu stays hidden from the game until you let it go. While the menu is closed nothing is hidden.

## Hotkeys

VIper's trainer hotkeys, moved off the keys VIctory uses itself (F1, F2, F3, F7, F8, F9, `[`, `]`). They work with
the menu closed, are never hidden from the game, and can be changed or switched off in `ghst-trainer.ini`.

| GHST key | VIper's key | What it does |
|---|---|---|
| **F5** | F5 | Spawn the vehicle set in `ghst-trainer.ini` (default `sanchez`) |
| **F6** | F6 | Give the weapons set in `ghst-trainer.ini` (default: Duke 1922, Wortham W-14, Kozlov KZ-59, Fortune & Son Moreland 850, Wortham W-10) |
| **Shift+F5** | F7 | Clear wanted level |
| **Shift+F6** | F8 | Never wanted (on/off) |
| **Shift+F10** | F9 | Invincible (on/off) |
| **F10** | F10 | Spawn companion (dimmed: not ported yet) |
| **F11** | F11 | Spawn prop (dimmed: not ported yet) |
| **F12** | F12 | Inspect: what the trainer sees, into the log |
| **Shift+F12** | Shift+F12 | What am I looking at (dimmed: not ported yet) |

## What's in the menu

VIper's layout: **Spawn vehicle**, **Player**, **Vehicle**, **Weapons**, **World**, then **Settings**.

| Page | Rows |
|---|---|
| Spawn vehicle | All 325 vehicle models (type to filter), plus any in `ghst-trainer-vehicles.txt`; boats and aircraft on their own searchable Boats and Aircraft pages |
| Player | Heal, Invincible, Infinite ammo, Infinite stamina, Fast run, four proofs, No ragdoll, Wanted level, Clear wanted level, Never wanted; **Character** (any of 860 peds, type to filter; Jason, Lucia, Mandy and Yourself first); Relationship status, Criminal status (dimmed) |
| Vehicle | Repair & clean, **Flip upright**, Boost, Invincible vehicle, Engine, More power |
| Weapons | **Give as pickups** toggle (kept in `ghst-trainer.ini`), Give loadout (F6), then 57 weapons by group (type to filter) |
| World | Teleport to waypoint, Morning / Noon / Evening / Night, Freeze time, Weather (15 types, Natural, Freeze), Slow motion, Time of day, Teleport (save, load, forward 10 m), Inspect; Clear area, Skip mission, Skip checkpoint, Skip cutscene, Spawn companion, Spawn prop, What am I looking at (dimmed) |
| Settings | Menu size, Hotkeys, About |

Every row is done by the game's own code, on the game's own thread, in one of three ways:

- **the game's script natives**, found by their handlers in any build: invincibility, stamina, proofs, ragdoll,
  the vehicle's engine, power and invincibility, teleports;
- **the game's cheat system and functions found by byte patterns** (Mandy's): heal, wanted level, time, weather,
  vehicle spawns;
- **VIper's engine sites**: VIper's addresses for the 1.0.2.1 executable, used only where VIper's own bytes are
  found (at VIper's address, or for long patterns, once anywhere else): infinite ammo, fast run, weapons, repair,
  boost, waypoint, slow motion.

A row that can't work in your run stays on its page, **dimmed**, and the line at the bottom of the menu says why
(a native or a site not found in your build, no player yet, not in a vehicle). The same reasons are in the log.

To list more vehicles first on the Spawn vehicle page, copy `ghst-trainer-vehicles.example.txt` to
`ghst-trainer-vehicles.txt` beside the DLL and put one model name on each line.

## The log

`ghst-trainer.log` is written beside the DLL each time you play. It lists the hotkeys, how many of the game's code
sites and of VIper's engine sites were found (and for each one missing, why), which natives were found, every
VIper row as on or DIMMED with the reason, and every action you asked for. If something stays dimmed, look here
first.

Start-up lines begin with `init:`: each image VIctory maps (`victory-image-*.dll`), which one was chosen as the game
and why (it holds the game's cheat input function), when the hook went in, each scan and its result, and a line every
30 s while the game rows are not ready yet. Until they are, every game row says why (still waiting for the game,
looking for its code, or "scan failed: ..." with what was missing).

## Settings (environment variables, all optional)

| Variable | Effect |
|---|---|
| `VICTORY_TRAINER=0` | The DLL does nothing at all |
| `VICTORY_TRAINER_OPEN=1` | The menu starts open |
| `VICTORY_TRAINER_ACTIONS=0` | The menu opens, but the game's code is left alone (every game row dimmed) |
| `VICTORY_TRAINER_RUN="<s>:<cmd>;..."` | Commands at set times, for tests without a keyboard: `info`, `cheat <n>`, `wanted <n>`, `time <h> [m [s]]`, `hours <±n>`, `pause <0/1>`, `weather <n/name/free/freeze>`, `spawn <model>`, `god <0/1>`, `teleport <x> <y> <z>` |

## What it changes, and what it doesn't block

- **The game's code:** one call (the game's own cheat-input function, once a frame) goes through the trainer,
  which calls that function first, whatever else happens. That is all that is written to the game's code.
- **Loading:** the trainer watches DLL loads (`LdrRegisterDllNotification`) for VIctory's images. VIctory maps the
  game's executable and the game's own DLLs all as `victory-image-<hash>.dll` with the DLL flag set, so the game is
  told apart by its cheat input function being in it. Under the loader lock only that one call is found and
  redirected (no scan at all in VIper's build; one pattern otherwise); every other scan runs on its own thread
  afterwards, so no other mod or DLL waits on it. A watchdog thread also looks through the modules already loaded
  (at once, then every 2 s) in case the game was mapped before the trainer or the notification missed it, and runs a
  failed scan again every 5 s (12 times at most).
- **Input:** `GetAsyncKeyState` and `XInputGetState` in VIctory's import table go through the trainer, which calls
  what the slot held before (VIctory's, or another mod's hook) and only hides the menu's keys and buttons while
  the menu is open. Hotkeys are only read, never hidden.
- **The window:** the menu is drawn in its own layered, transparent, click-through, no-activate tool window at the
  top right, shown only while the menu is open and the game is in front. It never takes focus or clicks.

## Known risks

- **Don't use the Time rows while the game is still loading** (before you're in the world).
- VIper's engine sites are for the 1.0.2.1 executable. In another build only the long ones are looked for
  elsewhere; the rest stay dimmed.
- Invincibility and the Player toggles are re-applied every 60 game updates (a new character after dying or
  switching starts without them).
- Teleport to waypoint reads the waypoint two ways: VIper's waypoint manager, and the map's waypoint place found by
  KillianG/gta6-mod-sdk (1.0.2.1 only). The second keeps the last waypoint placed, so after you remove a waypoint it
  can still take you there unless the game's `IS_WAYPOINT_ACTIVE` says none is set. Every attempt logs all the raw
  values (`teleport: waypoint reads:`).
- Teleport to waypoint takes your vehicle (with you in it) if you're in one, else you. It holds you high above the
  waypoint while the game loads the ground there (up to about 5 s), then sets you 1 m above the first surface a
  downward probe finds, which under a bridge or in a building is the deck or the roof. If the ground doesn't load in
  time you're set on the terrain height map instead.
- A spawned vehicle is found the moment it is in the world, settled on its wheels by the game's own function, and
  set down onto the ground if it is still more than 1.5 m up. If it doesn't show up within about 5 s, it is left
  where the game put it (the log says so).
- Boats spawn only with open water within 40 m of you; otherwise they're refused and the menu says why. The game
  still spawns a boat next to you first; it's moved onto the water the moment it shows up, so a big one can appear
  beside you for a frame. On a narrow or shallow shore a big boat can sit on the bottom.
- Aircraft (except the Dodo and the Sea Sparrow, which float) aren't spawned while you're on the water.
- The Boats and Aircraft lists are picked by hand from the model names (the game's table has no class); a boat or
  aircraft not on them stays in the main list and spawns as before.
- In true exclusive fullscreen the menu wouldn't show, but VIctory only uses windowed and borderless modes.
- Pad buttons are hidden from the game only on the XInput path. With `VICTORY_GAMEPAD_SHIM=1` or a PlayStation pad
  (read over HID), the d-pad, A and B still reach the game while the menu is open.
- While the menu is open, VIctory's own F1 and F3 menus don't get the arrow keys either (press F1 to close GHST's
  menu first).
- Character swap is on foot only. It requests the model and waits up to about 5 s; if the model does not load, the
  menu says so and nothing is changed. "Yourself" is the model recorded on the first successful swap in that run
  (not a saved outfit). VIper's spawn-a-ped-and-`CHANGE_PLAYER_PED` path is not used: the param block for
  `CREATE_PED_FROM_PARAMS` is not ported. The game's `SET_PLAYER_MODEL` is used instead.
- "Give as pickups" adds the weapon as usual, then equips it and calls `DROP_PED_WEAPON`, so it lands at your feet
  (not a guaranteed point in front of you). `CREATE_PICKUP` is not used: its hashes are not known, and a wrong call
  can crash.
- Flip upright sets the vehicle's current heading again (VIper's way of righting it) and then places it on the ground.

## Status

Written against VIctory-NVIDIA commit `c71899d9e862e1f3b1383f78b7f5cc42a2c2a9cf` (image loading rechecked against `5fabb46e`) and VIper's `viper-layout` for the
1.0.2.1 executable. The unit tests and the Windows build run in CI on every push. The game actions follow Mandy's
(tested in Mandy's runtime) and VIper's runtime; this DLL itself hasn't been played in the game by its authors
yet, so the VIper rows are untested in-game here. acedeeno confirmed v0.2.3's waypoint teleport in the game.

v0.3.0 adds a Character page for any ped in the NativeDB list (searchable), a Weapons "Give as pickups" toggle
persisted in `ghst-trainer.ini`, Flip upright, and type-to-filter on the long lists. The current look is collected
in one `Theme` type (`crates/leonida-menu/src/theme.rs`) so a later design spec can swap it; this release does not
restyle. Pixel's `design/ui-v0.3.md` was not in the tree when this was cut. VIper's example trainer has no noclip
or super-jump; those were not invented. Companion, prop, look-at, clear area, relationship, criminal, skip mission /
checkpoint / cutscene stay dimmed (see the rows and NOTICE).

v0.2.3 fixes Teleport to waypoint saying "there is no waypoint on the map" with a waypoint set: in v0.2.1's log VIper's
waypoint manager was there but its blip and set flag read 0. It now falls back on the map's waypoint place
(gta6-mod-sdk's address for this build) and logs every value it reads. Boats and aircraft have their own pages, and
boats spawn only on water near you.

v0.2.2 puts spawned vehicles on the ground and redoes Teleport to waypoint as VIper's runtime does it (see Known
risks); both log each step (`spawn:` and `teleport:` lines).

v0.2.1 fixes v0.2.0's game rows staying on "Not yet: the title has not been mapped (still starting)": VIctory sets the
DLL flag on its copy of the game's executable (`crates/victory-loader/src/prepare.rs`), and v0.2.0 (like every
earlier version) skipped every image with that flag, so the game was never looked at. It also cleans the vehicle
list: NativeDB's name table matched some models to social-media handles, lines of dialogue or descriptions, and had
rows that aren't vehicles; those names are replaced or the rows dropped (`tools/vehicle_catalog.py`).

## Building

```
cargo test --workspace
cargo build --release --target x86_64-pc-windows-msvc -p ghst-trainer
```

The DLL is `target/x86_64-pc-windows-msvc/release/ghst_trainer.dll`. Rename it to `ghst-trainer.dll`.

| Crate | What it is |
|---|---|
| `crates/leonida-menu` | The menu: VIper's pages and hotkeys on Mandy's menu, `ghst-trainer.ini`, painting (no platform code except fonts and polling) |
| `crates/leonida-sites` | Finding the game's code: byte patterns, native handlers, VIper's engine sites, PE headers (no platform code) |
| `crates/ghst-trainer` | The DLL: `DllMain`, the key filter, the hook, the overlay window, the game actions and VIper's rows |

## License

GPL-3.0-or-later; see [LICENSE](LICENSE). See [NOTICE.md](NOTICE.md) for credits and what was copied from where.
