# Changelog

## v0.4.4

acedeeno asked for cash past the game's $20,000 limit ("make the limit 2m").

- **New row: Player > Money > Set cash past $20,000 (RISKY).** Back up your save first.
  - Writes the cash item's amount itself and adds the chosen Amount, up to $2,000,000. This is KillianG's way
    (gta6-mod-sdk `src/game/wallet.cpp` and `docs/build-6AF783D4.md`, MIT; credited in NOTICE.md).
  - Off unless `money = yes`. Dimmed unless the Money gate passes and all eleven functions it uses start with
    KillianG's 12-byte signatures for 1.0.2.1 (`set cash gate:` lines). Jason or Lucia only.
  - Writes nothing unless the item's amount, the game's balance (+0xb1ef00) and the game's cash (+0xb7c9e0)
    agree. Logs all three before, right after, and 5 s later, and says whether the game kept the amount.
  - Posts the HUD's "wallet updated" message as the game does; the HUD may redraw only on the next purchase.
  - Not tried in game: whether the game keeps, spends, saves or resets cash over $20,000.
- Add money (the game's reward) is unchanged: it still stops at $20,000.

## v0.4.3

From acedeeno's v0.4.2 log: the first money batch arrived, later ones never did, and the balance read stayed at
$20,000. The game caps carried cash at $20,000.

- **Money stops at the game's $20,000 cash limit.**
  - A request now adds only what fits under the limit: with $15,000 carried, $10M adds $5,000.
  - At the limit, it is refused at once with "the player already carries $X, the game's $20000 cash limit"
    instead of a batch that never arrives and 10 s of "Money is still being added".
  - It stops as soon as the balance reaches the limit, and waits 5 s (was 10 s) for a batch that does not show.
  - The limit is not raised. acedeeno asked for $2,000,000. No source GHST may use (gta6master, KillianG's SDK and
    menu, fro-trainer, VIper, Z-ROX, the native DB) says where 1.0.2.1 keeps or checks the limit, and GHST does
    not patch the game's memory on a guess.
- **Start-up log:** when the host is `victory.exe`, the first line no longer says VIctory: Darner can run under
  that name. The `init:` line that finds the image names the loader from the image's name (`darner-image-*` or
  `victory-image-*`).

## v0.4.2

Based on acedeeno's v0.4.1 log under Darner: the game was found and hooked and the rows were on, but money was
refused and the log stopped at 19.5 s.

- **Money gate.**
  - v0.4.1 required each of the three money addresses to start an entry of the executable's unwind table
    (`.pdata`), and refused the inventory getter at +0x2ede700.
  - Leaf functions (no stack, no saved registers) never have an unwind entry. This executable has them: KillianG's
    SDK lists +0x4380 (`ret`) and +0x8d04c0. So that check could refuse a correct address.
  - The .pdata section itself is fine: the same table placed 6,805 native handlers in that log.
  - An address now also passes as a leaf function's start: in code, inside no entry, 16-byte aligned, after padding,
    a `ret` or an entry's end, and not padding itself. An address inside a function is still refused.
  - Money is still off unless `money = yes`, and the build stamp must still be 1.0.2.1's.
  - The log now has a `money gate:` line for the .pdata table (size and entries) and for each address: section,
    entry, nearest entries below and above, the byte before it and the 16 bytes from it.
  - This is not a byte comparison: a wrong address can still crash the game.
- **Start-up log.**
  - A line the first time the game's update goes through the hook (seconds since GHST loaded).
  - A line once a player exists.
  - Every 30 s (10 times at most), the update count while there are no updates or no player yet.
  - The scan's "not found: the update step that reads the cheat buttons" now says it is expected: GHST's hook
    rewrote that call before the scan.
  - The keys lines say "the host program" instead of "victory.exe".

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
