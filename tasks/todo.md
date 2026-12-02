# v0.4.0: all features, money, fixes (acedeeno: "i want all the features ... money features too", "include all the fixes too")

Ground rules: every native id / RVA re-checked in the cloned sources (ViceHook `data/natives-1794606036.json`,
MandyMenu `spawn.rs`, gta6master `src/*.cpp`, KillianG) and cited file:line in code; offset rows gated by the
1.0.2.1 stamp 0x6AF783D4 plus a structural check of each RVA; money and other risky rows default OFF in the ini,
marked ONLINE/RISKY, every step logged. Afterimage look untouched; new rows use existing components.
No ViceMenu/Leila/kaxus code copied except MIT/GPL-3 with attribution (THIRD_PARTY.md).

## Fixes (root-caused)
- [x] Settings > Allow mission script patches did nothing (fell through `set`) -> mission rows stayed dimmed.
      Verify: unit test `the_mission_patches_toggle_really_turns_them_on_and_off` (red, then green).
- [ ] Heal: title cheat 2 only, never checked. Natives first (SET_ENTITY_HEALTH to GET_ENTITY_MAX_HEALTH + vitals,
      ViceMenu menu.cpp:121-128), cheat as fallback; log path + before/after health; cheat slot-2 RVA vs MandyMenu.
- [ ] Wanted level / clear / never wanted: site path aborted when the wanted state did not read and was dimmed
      when any wanted site was missing; row max 5 (game max 6). Native path (GET_PLAYER_WANTED_LEVEL,
      CLEAR_PLAYER_WANTED_LEVEL, SET_MAX_WANTED_LEVEL, VI_RAISE_PLAYER_WANTED_LEVEL = MandyMenu's
      SET_PLAYER_WANTED_LEVEL handler 0x3E91DB0); before/after logged; never-wanted footer.
- [ ] No ragdoll called SET_PED_CAN_ARM_IK (VIper's hash 0xEC4B37BE93C4B292); NativeDB/gta6master: 0xA95AB1D54ED7C88F.
- [ ] Repair's clean called SKIP_TIME_IN_PLAYBACK_RECORDED_VEHICLE (0xAB0EAE71BC5183FC); dirt is 0x116EA2F58A73CB9F.
- [ ] Vehicle spawn without a model hold: REQUEST_MODEL then a timed hold before the spawn (MandyMenu spawn.rs:447-458, 536-552).
- [ ] VIper engine-site rows fall back to ViceMenu natives when the site is missing (ammo, fast run, slow motion,
      boost, flip, repair).
- [ ] Skip cutscene: forced retry when nothing was skippable and mission patches are on; skip checkpoint keeps waiting
      for the script to load and says so.

## Features (natives verified in the NativeDB json; dimmed + log line when a handler is not found)
- [ ] Player: invisible, police/everyone ignore, super jump, noclip, freeze, long breath, refill armour (vitals),
      explosive bullets, one-shot kills.
- [ ] Weapons: the four cheat weapon sets.
- [ ] Vehicles: fix tyres, bulletproof tyres, auto repair, invisible, seatbelt, doors, locks, lights, windows,
      explode, jump, instant stop, power multiplier, top speed limit, dirt, enter nearest, NOS (hold key + strength),
      nitrous part (gta6master), JUGGERNAUT (+ strength); Customize page: rows with no GTA VI native shown dimmed.
- [ ] Teleport: forward 50 m, up/down 10 m, nearest vehicle, other protagonist (go/bring), slots 2 and 3.
- [ ] World: traffic/ped density, No NPCs, gravity, rain, wind, no random cops/trains/boats, peds flee, 6:00 sunrise,
      extra weather names only if in the game's table.
- [ ] Info page: position, speed, health, wanted, FPS in the footer.
- [ ] Money (ONLINE/RISKY, default off): gta6master's inventory reward route, gated by stamp + unwind-table function
      starts, batches <= 100000 with read-back, all logged.

## Verify
- [ ] cargo fmt --check; cargo clippy --workspace --all-targets -D warnings; cargo test --workspace (exit codes)
- [ ] cargo check/clippy --target x86_64-pc-windows-msvc locally; CI builds the DLL on the PR
- [ ] deslop pass, code-review-gate GO
- [ ] README / NOTICE / THIRD_PARTY / example ini; version 0.4.0; PR, merge, tag, release with SHA256
