# Changelog

## v0.4.1

Runs under Darner (VIctory's renamed successor). Not tried in the game under Darner yet.

- **Fix: game rows stayed on "Not yet" under Darner.**
  - Cause: GHST only recognised VIctory's copy of the game, `victory-image-<hash>[-p<hash>].dll`. Darner names it
    `darner-image-<hash>.dll` or `darner-image-<hash>-p<hash>.dll` (`darner-loader/src/prepare.rs`,
    `PreparedImage::file_name`).
  - Fix: both names are now accepted, and the hash part must be hex. Unit tests cover both loaders, the `-p`
    variants, and names that must be refused (`.exe`, `darner.exe`, empty or non-hex hashes, other DLLs).
- **Clearer start-up log.**
  - The log's first line names the host program and the loader.
  - Each `init:` line about an image says which loader mapped it (Darner or VIctory).
  - A line says when the game first has no player, and when one turns up.
- **"Not yet" says which step is missing:**
  1. the game's image;
  2. the hook;
  3. the scan;
  4. the game's update through the hook;
  5. in the world (no player yet).

  Step 1 also says how many modules were loaded when GHST last looked.
- README: a "Using GHST with Darner" section, and where to switch money on (`money = yes` under `[risky]` in
  `ghst-trainer.ini`; the example ini ships in the zip).

No other feature, offset or the menu's look changed.

## v0.4.0

See the [v0.4.0 release notes](https://github.com/yrndeen/ghst-trainer/releases/tag/v0.4.0).
