# v0.3.1 Afterimage UI (do not tag until parent confirms acedeeno's answers)

Defaults until acedeeno answers Pixel's open questions:
- Menu side: top right; Settings > Menu side (Right/Left)
- Controller tabs: LB/RB; RB fires on release (and only if Left was not held)
- Letter-jump on pad Y for long lists: included
- Typable keys withheld only while a searchable page is open (the live field is always "focused"; same as v0.3.0)
- Panel opacity: 90% default, 80-100% setting
- Header wordmark: GHST
- Character page: real 860-ped NativeDB catalog (already in peds.rs)

Work:
- [x] Plan
- [x] Theme::GHOST as CURRENT (tokens, sizes)
- [x] Canvas primitives; paint Afterimage layout (tabs, search, footer, hints, widgets)
- [x] Fonts: Display (Segoe UI Black), help 20px; drop Script
- [x] Model: tabs, footer kinds, group headers, segmented Give to, chips, match ranges, TabNext/Prev, LetterJump
- [x] Tree page map per spec §11; Settings rows; persist side/opacity/motion
- [x] Overlay compose weights; place with 40px margin and side
- [x] Animations that fit immediate-mode; list differences
- [x] Tests, clippy, deslop, code-review-gate
- [x] Version 0.3.1 in Cargo.toml, commit, push main, CI green
- [x] Do NOT tag or cut the GitHub release until parent confirms
