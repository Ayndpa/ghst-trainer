# GHST Trainer v0.3.0

Confirmed from acedeeno's v0.2.3 play: teleports work. The attached log only reaches `init: scan 1 started` (same 1.0.2.1 stamp `0x6af783d4`, hook in before any game code). Init looked clean to him; this log is truncated, so it does not re-prove later features.

Pixel's design spec `design/ui-v0.3.md` is not in the tree. Do not restyle. Extract the current look into one theme type so a later spec can swap it. Add the searchable list and new pages in the current dark/purple look.

## VIper trainer vs GHST (the actual list, not guesses)

VIper's example trainer (`mods/examples/trainer`) does **not** have noclip, super jump, or a separate super-speed (Fast run 1.5 is the speed row). Those will not be invented.

Already in GHST and wired (v0.2.1 log: ammo, god, stamina, fast run, proofs, no ragdoll, loadout, time, spawns; v0.2.3: waypoint):

- Player: Heal, Invincible, Infinite ammo, Infinite stamina, Fast run, four proofs, No ragdoll, Wanted / Clear / Never wanted
- Vehicle: Repair & clean, Boost, Invincible vehicle, Engine, More power
- Weapons: give loadout and each listed weapon into the inventory
- World: Teleport to waypoint (map-place fallback), time presets, Freeze time, Weather, Slow motion, Time of day, Teleport save/load/hop, Inspect
- Spawn: 325 models, Boats / Aircraft pages, water check

Dimmed today, and what v0.3.0 will do:

| Row | Plan |
|---|---|
| Character | Implement: any ped from NativeDB `ped_models.tsv` (863), searchable list, VIper's Jason/Lucia/Mandy and Yourself pinned. Path: `REQUEST_MODEL` / `HAS_MODEL_LOADED` / `SET_PLAYER_MODEL` (NativeDB `CommandChangePlayerModel`). VIper's spawn-ped + `CHANGE_PLAYER_PED` is not ported (needs `CREATE_PED_FROM_PARAMS` and its param block). gta6-mod-sdk has no player-model path. Failures go to the footer. |
| Flip upright | Implement: `GET_ENTITY_HEADING` + `SET_ENTITY_HEADING` (same heading, which is how VIper rights it) then `VehiclePlaceOnGround` (already a found engine site). |
| Weapons as pickups | New Settings/Weapons toggle, persisted in `ghst-trainer.ini`. On: add the weapon then `SET_CURRENT_PED_WEAPON` and `DROP_PED_WEAPON` so it is a pickup (at the player's feet; "in front" is best-effort). Off: current give-into-inventory. `CREATE_PICKUP`'s hashes are unknown, so it is not called (wrong args can crash). |
| Companion, Prop, Look-at, Clear area | Still dimmed unless a safe path is found. Companion/prop need VIper's ped/object spawn (`CREATE_PED_FROM_PARAMS` / object create), which is not a simple native call. Clear area walks pools and deletes ambient entities; easy to delete the wrong ped. |
| Relationship, Criminal | Still dimmed: VIper pins story-script globals. |
| Skip mission, Skip checkpoint, Skip cutscene | Still dimmed. Skip mission patches mission script bytes and could clash with other mods. |

## Work

1. Theme type from today's paint constants; paint reads only that.
2. Searchable-list widget (type to filter, Backspace edits, empty Backspace goes back). Use it on Character, Spawn vehicle, Boats, Aircraft, Weapons. Withhold typed keys from the title only while a searchable page is open.
3. Ped catalog + character swap with request/wait/timeout and footer errors. On foot only.
4. Weapon pickup toggle + ini persist.
5. Flip upright.
6. Tests, no repo-wide fmt, clippy (Linux + Windows target) -D warnings, deslop, code-review-gate (self-review).
7. README / NOTICE / version 0.3.0, push main, CI green, tag v0.3.0, verify SHA256s.

Must not block other mods: no new hooks of other DLLs; letter keys withheld only while our searchable page is open.
