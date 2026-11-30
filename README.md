# leonida-trainer

The F4 trainer menu from [Mandy](https://github.com/ProjectLeonida/mandy) (by NotRexed), as a drop-in mod DLL for
[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA). You don't patch VIctory: VIctory loads every
DLL in its mods folder before the game starts.

Single player only. It doesn't contain or download any game files, and it doesn't go online.

## Install

1. Get `leonida-trainer.dll` from the latest [build](../../actions/workflows/build.yml) (the `leonida-trainer`
   artifact) or from a [release](../../releases).
2. Copy it to `%LOCALAPPDATA%\victory\mods` (paste that into Explorer's address bar; create the `mods` folder if
   it isn't there). If you set `VICTORY_HOME`, use `%VICTORY_HOME%\mods` instead.
3. Start the game through VIctory as usual. VIctory's console should say `Mod leonida-trainer loaded (...)`.

**Uninstall:** delete `leonida-trainer.dll` from the mods folder. Nothing else is changed: no game files, no
settings and no VIctory files.

## Keys

| Key | Pad | What it does |
|---|---|---|
| **F4** | RB + d-pad left | Open or close the menu |
| **Up / Down** (or numpad 8 / 2) | d-pad up / down | Move |
| **Left / Right** (or numpad 4 / 6) | d-pad left / right | Change a value |
| **Enter** (or numpad 5) | A | Select or switch on and off |
| **Backspace** (or numpad 0) | B | Go back |

While the menu is open the game doesn't see these keys and buttons, so the arrows don't move the camera or the
character. Everything else (WASD, the mouse) still reaches the game. A key that closed the menu stays hidden from
the game until you let it go.

## What's in the menu

| Page | Items |
|---|---|
| Player | God mode, Never wanted, Wanted level 0–5, Clear wanted level, Heal and armour |
| Vehicle | Spawn vehicle (the game's nine vehicle cheats), Spawn by model name |
| Time | Hour, Hour forward, Hour back, Clock paused, Sync with system |
| Weather | Weather (9 types), Freeze weather |
| Teleport | Save position, Saved position, Forward 10 m |
| Settings | Menu size, About |

Each item uses the game's own code, on the game's own thread, through its cheat system and script natives, found
by byte patterns when VIctory loads the game. If a pattern isn't found in your build of the game, the items that
need it are dimmed, and the line at the bottom of the menu says why.

**Spawn by model name** lists `sanchez` and `airbus` by default. To list other vehicles, copy
`leonida-trainer-vehicles.example.txt` to `leonida-trainer-vehicles.txt` beside the DLL and put one model name
on each line.

## The log

`leonida-trainer.log` is written beside the DLL each time you play. It lists how many of the game's code sites
were found (all of them when your build of the game matches), which natives were found, whether the hook is in, and every action you asked for.
If something in the menu stays dimmed, look here first.

## Settings (environment variables, all optional)

| Variable | Effect |
|---|---|
| `VICTORY_TRAINER=0` | The DLL does nothing at all |
| `VICTORY_TRAINER_OPEN=1` | The menu starts open |
| `VICTORY_TRAINER_ACTIONS=0` | The menu opens, but the game's code is left alone (every game item dimmed) |
| `VICTORY_TRAINER_RUN="<s>:<cmd>;..."` | Commands at set times, for tests without a keyboard: `info`, `cheat <n>`, `wanted <n>`, `time <h> [m [s]]`, `hours <±n>`, `pause <0/1>`, `weather <n/name/free/freeze>`, `spawn <model>`, `god <0/1>`, `teleport <x> <y> <z>` |

## Known risks

- **Don't use the Time items while the game is still loading** (before you're in the world). Setting the clock
  that early isn't tested.
- This changes one instruction of the game's code in memory (the call to the game's own cheat-input function each
  frame goes through the trainer first). If your build of the game differs, the pattern isn't found, nothing is
  changed, and the game items stay dimmed.
- Which vehicle each of the nine "Spawn vehicle" cheats gives isn't known yet; the labels are guesses.
- A model name the game doesn't have spawns nothing.
- God mode is re-applied every 60 game updates, because a new character (after dying or switching) isn't
  invincible.
- The menu is drawn in its own transparent, click-through window over the game, at the top right. In true
  exclusive fullscreen it wouldn't show, but VIctory only uses windowed and borderless modes.
- Pad buttons are hidden from the game only on the XInput path. With `VICTORY_GAMEPAD_SHIM=1` or a PlayStation
  pad (read over HID), the d-pad, A and B still reach the game while the menu is open. The keyboard is always
  covered.
- While the trainer menu is open, VIctory's own F1 and F3 menus don't get the arrow keys either.
- Mandy's game speed and slow motion items aren't ported yet.

## Status

Written against VIctory-NVIDIA commit `c71899d9e862e1f3b1383f78b7f5cc42a2c2a9cf` (its mods folder, its mapping
of the game and its input path were read at that commit). The unit tests and the Windows build run in CI on every
push. It hasn't been played in the game with this DLL yet: the game actions themselves are Mandy's, which were
tested in Mandy's runtime.

## Building

```
cargo test --workspace
cargo build --release --target x86_64-pc-windows-msvc -p leonida-trainer
```

The DLL is `target/x86_64-pc-windows-msvc/release/leonida_trainer.dll`. Rename it to `leonida-trainer.dll`.

| Crate | What it is |
|---|---|
| `crates/leonida-menu` | Mandy's menu: pages, keys, painting (no platform code except fonts and polling) |
| `crates/leonida-sites` | Finding the game's code: byte patterns, native handlers, PE headers (no platform code) |
| `crates/leonida-trainer` | The DLL: `DllMain`, the key filter, the hook, the overlay window, the game actions |

## License

GPL-3.0-or-later; see [LICENSE](LICENSE). See [NOTICE.md](NOTICE.md) for credits and what was copied from where.
