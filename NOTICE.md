# Notices and attribution

GHST Trainer (formerly leonida-trainer) is free software under the GNU General Public License, version 3 or (at your option) any later
version (`GPL-3.0-or-later`); the full text is in [LICENSE](LICENSE). It comes with NO WARRANTY.

It is a port, not original work. Almost all of the menu and the game actions are copied from, or closely follow,
the projects below. Each copied file keeps its original header and has a "Modified 2026-11-30 for
leonida-trainer" or "for GHST Trainer" note saying what changed. Files without that note in `crates/leonida-menu/src` are unchanged
copies.

## ProjectLeonida/mandy ("Leonida Continued"), GPL-3.0-or-later

<https://github.com/ProjectLeonida/mandy>, commit `17d4795931c72e0c6b6378d6d9babe2368dc292c`. The trainer menu
and its game actions were written by **NotRexed** (Mandy commits `12cbaab99`, `cfc7cff56`, `b6c06f9ec`, `7b7d36a31`,
`0ed5c935d`, `68a13c4d5`, `6dae2ac1d`). Mandy continues NotRexed's
[Leonida](https://github.com/ProjectLeonida/Leonida); the earlier history belongs to NotRexed and the contributors
listed there.

| Here | From Mandy |
|---|---|
| `crates/leonida-menu/src/{model,input,paint,font,gdi,poll}.rs` | `d3d12/crates/leonida-menu/src/`, unchanged |
| `crates/leonida-menu/src/{lib,app,knobs,tree,actions}.rs` | `d3d12/crates/leonida-menu/src/`, modified |
| `crates/leonida-sites/src/sites.rs` | `d3d12/crates/leonida-loader/src/game_actions.rs`, modified |
| `crates/leonida-sites/src/natives.rs` | `d3d12/crates/leonida-loader/src/natives.rs`, modified |
| `crates/leonida-sites/src/pattern.rs` | the `Pattern` type of `d3d12/crates/leonida-loader/src/vipatch.rs` only (none of its game patches) |
| `crates/ghst-trainer/src/game_actions.rs` | `d3d12/apps/leonida/src/game_actions.rs`, modified |
| `crates/ghst-trainer/src/mem.rs` | the `mem` module of `d3d12/apps/leonida/src/player.rs` |

## viper-community/viper, GPL-3.0-or-later

<https://github.com/viper-community/viper>. GHST Trainer copies VIper's trainer (`mods/examples/trainer`): its
pages, rows, numbers (fast run 1.5, slow motion 0.3, boost 50 m/s, more power 50 %, 250 rounds) and hotkeys, moved
off VIctory's keys. From `crates/viper-layout/src/game.rs`: the engine sites in `crates/leonida-sites/src/engine.rs`
(names, addresses, bytes and the offsets used with them), the weather names and hashes, and the hashes and argument
shapes of the script commands in `crates/ghst-trainer/src/game_actions/viper.rs`; from `crates/viper-rt/src/engine.rs`
and `crates/viper/src/{game,vehicles,ped_state}.rs`: how each row is done (re-written here for this DLL's call
path). Files with VIper's material say so in their header.

## kylepelham / El1xr, GPL-3.0

The call context of the title's native handlers and the form of a model's key (the low 64 bits of
MurmurHash3_x64_128 of the lower-cased name) are kylepelham/El1xr's findings (`modmenu/natives.rs`,
`modmenu/names.rs`), as credited in Mandy's `docs/mod-menu.md`. MurmurHash3 itself is Austin Appleby's
public-domain algorithm, written here from its definition.

## modpapi/scripthook-vi native database, CC BY 4.0

`crates/leonida-menu/src/catalog.rs` (the vehicle and weapon lists) is generated from its `names/vehicles.tsv` and
`names/weapons.tsv` (build 1794606036, Xbox 1.0.2.1), changed as its header says. `crates/leonida-menu/src/peds.rs`
is generated from `names/ped_models.tsv` of the same build (props and animation names dropped; hashes are the
table's `mm3_lo64`). The native hashes in
`game_actions.rs` (PLAYER_PED_ID, SET_ENTITY_INVINCIBLE, SET_ENTITY_COORDS,
GET_ENTITY_COORDS, CLEAR_PLAYER_WANTED_LEVEL, and IS_WAYPOINT_ACTIVE in `game_actions/ground.rs`) and the model and
pickup path (`REQUEST_MODEL`, `HAS_MODEL_LOADED`, `SET_PLAYER_MODEL`, `SET_MODEL_AS_NO_LONGER_NEEDED`,
`GET_ENTITY_MODEL`, `IS_PED_IN_ANY_VEHICLE`, `GET_ENTITY_HEADING`, `SET_ENTITY_HEADING`, `SET_CURRENT_PED_WEAPON`;
`DROP_PED_WEAPON` is VIper's hash) and what their arguments are come from modpapi/scripthook-vi's
native database (Creative Commons Attribution 4.0), as cited in Mandy, except `DROP_PED_WEAPON`, which is from
VIper's `viper-layout`.

## KillianG/gta6-mod-sdk, MIT

<https://github.com/KillianG/gta6-mod-sdk>, commit `8a48ccc`, MIT License, Copyright (c) 2026 KillianG. No code is
copied. The map waypoint's address for the 1.0.2.1 executable (`image+0x076CFCE0`: x, y, ground z; documented in
its `docs/build-6AF783D4.md`) is its finding, used in `crates/leonida-sites/src/engine.rs` (`waypoint::MAP_PLACE_RVA`).

## VIctory-NVIDIA, GPL-3.0-or-later

<https://github.com/trustno1-coder/VIctory-NVIDIA>, read at commit `c71899d9e862e1f3b1383f78b7f5cc42a2c2a9cf`.
No code of VIctory is copied here. The trainer relies on how VIctory loads mods (`apps/victory/src/play.rs`,
`load_mods`), how it maps the title (`crates/victory-loader/src/windows.rs`, `victory-image-<hash>.dll`) and how it
reads input (`crates/victory-hle/src/modules/gameinput.rs`).

## What is not here

No game files, keys, executables, addresses of a run or code of the title are in this repository. The title's
code is found at run time by byte patterns (Mandy's) and VIper's published site bytes, in the user's own copy, on
the user's PC. The vehicle and weapon names are the game's display strings as listed in the native database
above; they belong to their owners.

## v0.4.0: ViceHook/ViceMenu (MIT), gta6master (MIT), MandyMenu (GPL-3.0-or-later)

See [THIRD_PARTY.md](THIRD_PARTY.md): what each gives, under which license, and in which files.
