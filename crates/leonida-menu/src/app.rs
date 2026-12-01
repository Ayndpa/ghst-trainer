//! The running menu: a thread of its own reads the keys and the pads,
//! moves the menu and paints it when it changes; a present asks what there
//! is to do ([`knobs::work`], one atomic load, all a present pays while the
//! menu is closed) and takes the newest picture when it is open
//! ([`frame`]). Closed, the thread looks at F4 and the pads sixty times a
//! second. `VICTORY_TRAINER_OPEN=1` starts it open, for a test with no
//! keyboard.
//!
//! Modified 2026-11-30 for leonida-trainer: the Lua mods' pages, the
//! previews and the "keyboard elsewhere" hook were removed and the switches
//! renamed. Original: ProjectLeonida/mandy 17d47959,
//! d3d12/crates/leonida-menu/src/app.rs (GPL-3.0-or-later).

// The thread that uses most of this runs on Windows only.
#![cfg_attr(not(windows), allow(dead_code, unused_imports))]

use std::sync::atomic::{AtomicU16, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

use crate::actions::Player;
use crate::font::FontSource;
use crate::input::{Held, Keys, Withheld};
use crate::knobs;
use crate::hotkeys::{Action, Hotkeys, VK_F1, YieldToVictory};
use crate::model::{Backend as _, Input, Menu, Value, View};
use crate::paint::{Fonts, Layers, paint};
use crate::tree::{Leonida, pages};

/// Rows shown at once.
pub const VISIBLE: usize = 11;

/// Whether the menu is on: unless `VICTORY_TRAINER=0`.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_TRAINER").is_none_or(|v| v != "0"))
}

/// Whether the menu starts open on its first page: `VICTORY_TRAINER_OPEN=1`
/// (a test that cannot press F4 sees it, and what it keeps from the title,
/// from the first present).
fn opens_at_start(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|v| v == "1")
}

/// Keys (bits of `input::KEYS`) and pad buttons (XInput's) kept from the title.
static WITHHELD_KEYS: AtomicU16 = AtomicU16::new(0);
static WITHHELD_PAD: AtomicU16 = AtomicU16::new(0);
/// The height of the picture presented, for the menu's scale.
static HEIGHT: AtomicU32 = AtomicU32::new(1080);

/// The newest picture of the menu and its number.
static PAINTED: Mutex<(u64, Option<Arc<Layers>>)> = Mutex::new((0, None));

/// Whether the menu is open.
pub fn is_open() -> bool {
    knobs::work() & knobs::DRAW != 0
}

static SEARCHING: AtomicU16 = AtomicU16::new(0);

/// Whether the title must not see virtual key `vk` now.
pub fn withheld_key(vk: u8) -> bool {
    let mask = WITHHELD_KEYS.load(Ordering::Relaxed);
    if mask != 0 && crate::input::withheld(mask, vk) {
        return true;
    }
    SEARCHING.load(Ordering::Relaxed) != 0 && crate::input::typable_key(vk)
}

/// The XInput buttons the title must not see now.
pub fn withheld_pad() -> u16 {
    WITHHELD_PAD.load(Ordering::Relaxed)
}


#[cfg(windows)]
/// Newly pressed typable keys, as [`Input::Type`]. Held keys do not repeat (Backspace already repeats as Back).
#[cfg(windows)]
#[derive(Default)]
struct Typable {
    down: u64,
}

#[cfg(windows)]
fn typable_pressed(state: &mut Typable, _now: Instant) -> Vec<Input> {
    let mut out = Vec::new();
    let mut now = 0u64;
    // Space, 0-9, A-Z, minus: a compact scan, not a hook of other mods' keys.
    const KEYS_TO_READ: &[u8] = &[
        crate::input::VK_SPACE, crate::input::VK_OEM_MINUS,
        0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39,
        0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4A, 0x4B, 0x4C, 0x4D,
        0x4E, 0x4F, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A,
    ];
    for (i, &vk) in KEYS_TO_READ.iter().enumerate() {
        let bit = 1u64 << i;
        if crate::poll::down(vk) {
            now |= bit;
            if state.down & bit == 0
                && let Some(c) = crate::input::typable(vk)
            {
                out.push(Input::Type(c));
            }
        }
    }
    state.down = now;
    out
}

/// What a present draws.
pub struct Frame {
    /// Changes whenever the picture does.
    pub version: u64,
    pub layers: Arc<Layers>,
}

/// The height of the picture presented: the menu is painted for it. Told
/// when the presenter is made or its size changes, and by [`frame`].
pub fn set_height(height: u32) {
    if HEIGHT.load(Ordering::Relaxed) != height {
        HEIGHT.store(height, Ordering::Relaxed);
    }
}

/// The menu's picture while it is open, for a present of a picture
/// `height` lines high. A present asks [`knobs::work`] first and comes here
/// only when that says [`knobs::DRAW`].
pub fn frame(height: u32) -> Option<Frame> {
    set_height(height);
    if !is_open() {
        return None;
    }
    let painted = PAINTED.lock().unwrap_or_else(|e| e.into_inner());
    let layers = painted.1.clone()?;
    Some(Frame {
        version: painted.0,
        layers,
    })
}

/// The scale for a picture `height` lines high.
pub fn scale_for(height: u32) -> f32 {
    (height.max(1) as f32 / 1080.0 * knobs::MENU_SCALE.get()).max(0.25)
}

/// Starts the menu's thread (once; nothing when disabled or off Windows).
/// The presenter calls it when it is made.
pub fn start() {
    static STARTED: Once = Once::new();
    if !enabled() {
        return;
    }
    STARTED.call_once(|| {
        #[cfg(windows)]
        {
            let _ = std::thread::Builder::new()
                .name("ghst-trainer-menu".into())
                .spawn(run);
        }
    });
}

/// The menu, its backend and the fonts at the scale painted last.
pub struct App {
    pub menu: Menu,
    pub backend: Leonida,
    fonts: Option<Fonts>,
    source: Box<dyn FontSource + Send>,
    last: Option<(View, f32)>,
    painted_at: Option<Instant>,
}

impl App {
    pub fn new(source: Box<dyn FontSource + Send>) -> App {
        App {
            menu: Menu::new(pages(), VISIBLE),
            backend: Leonida::new(Box::new(Player::default())),
            fonts: None,
            source,
            last: None,
            painted_at: None,
        }
    }

    /// Applies `input`; whether something changed.
    pub fn handle(&mut self, input: Input) -> bool {
        self.menu.handle(input, &mut self.backend)
    }

    /// Does a hotkey's action, as its row on the menu would (a toggle flips); what happened, for the log.
    pub fn hotkey(&mut self, action: Action) -> String {
        let item = action.item;
        let value = if action.toggle {
            Value::Bool(!matches!(self.backend.value(item), Value::Bool(true)))
        } else {
            Value::None
        };
        let done = self.backend.available(item).and_then(|()| self.backend.set(item, value));
        match done {
            Ok(line) => format!("hotkey {}: {}", action.name, line.unwrap_or_else(|| "done".into())),
            Err(why) => format!("hotkey {}: not done: {why}", action.name),
        }
    }

    /// A new picture if the view or the scale changed since the last.
    pub fn repaint(&mut self, scale: f32) -> Option<Layers> {
        if let Some((line, warns)) = crate::knobs::take_notice() {
            self.menu.show(line, warns);
        }
        let view = self.menu.view(&self.backend);
        if self
            .last
            .as_ref()
            .is_some_and(|(v, s)| *v == view && *s == scale)
        {
            return None;
        }
        if self.fonts.as_ref().is_none_or(|f| f.scale != scale) {
            self.fonts = Some(Fonts::new(&*self.source, scale));
        }
        let layers = paint(&view, self.fonts.as_ref()?);
        self.last = Some((view, scale));
        self.painted_at = Some(Instant::now());
        Some(layers)
    }
}

/// The system's fonts where there are, else the dot font.
pub fn system_fonts() -> Box<dyn FontSource + Send> {
    #[cfg(windows)]
    return Box::new(crate::gdi::Gdi);
    #[cfg(not(windows))]
    Box::new(crate::font::Dots)
}

/// The thread: samples, moves, paints.
#[cfg(windows)]
fn run() {
    let mut app = App::new(system_fonts());
    if opens_at_start(std::env::var_os("VICTORY_TRAINER_OPEN").as_deref()) {
        app.handle(Input::Toggle);
    }
    let mut keys = Keys::default();
    let mut typed = Typable::default();
    let mut withheld = Withheld::default();
    let mut pads = crate::poll::Pads::default();
    let mut hotkeys = Hotkeys::default();
    let mut yielder = YieldToVictory::default();
    let bindings = crate::hotkeys::bindings();
    let hot_keys = Hotkeys::keys(bindings);
    let mut version = 0u64;
    loop {
        let now = Instant::now();
        // The keyboard is read with one of this process's windows in front.
        let focused = crate::poll::focused();
        let pad = pads.buttons();
        let held = if focused {
            Held::of_keys(crate::poll::held_keys())
        } else {
            Held::default()
        };
        let held = held.union(Held::of_pad(pad));
        let mut changed = false;
        for input in keys.step(held, now) {
            changed |= app.handle(input);
        }
        if focused && app.menu.searching() {
            for input in typable_pressed(&mut typed, now) {
                changed |= app.handle(input);
            }
        }
        // F1 is VIctory's menu, which reads the same arrows: ours closes and lets the keys go.
        if yielder.step(app.menu.is_open(), focused && crate::poll::down(VK_F1)) {
            changed |= app.handle(Input::Toggle);
            knobs::log("F1: GHST's menu closed for VIctory's F1 menu");
        }
        // Hotkeys: looked at with the game in front only, and never kept from it.
        for action in hotkeys.step(bindings, |vk| focused && hot_keys.contains(&vk) && crate::poll::down(vk)) {
            let line = app.hotkey(action);
            knobs::log(&line);
            changed = true;
        }
        let open = app.menu.is_open();
        SEARCHING.store(u16::from(app.menu.searching()), Ordering::Relaxed);
        // Closed: presents stop drawing at once. Opened: once its picture
        // is painted (below), so no present shows the one from last time.
        if !open && is_open() {
            knobs::set_work(knobs::DRAW, false);
        }
        let mask = withheld.update(open, |vk| focused && crate::poll::down(vk));
        WITHHELD_KEYS.store(mask, Ordering::Relaxed);
        WITHHELD_PAD.store(
            if open { crate::input::PAD_MENU } else { 0 },
            Ordering::Relaxed,
        );
        if open {
            // Things change behind the menu too (the title's answers):
            // looked at twice a second.
            let stale = app
                .painted_at
                .is_none_or(|t| t.elapsed() >= Duration::from_millis(500));
            if changed
                || stale
                || app
                    .last
                    .as_ref()
                    .is_some_and(|(_, s)| *s != scale_for(HEIGHT.load(Ordering::Relaxed)))
            {
                if let Some(layers) = app.repaint(scale_for(HEIGHT.load(Ordering::Relaxed))) {
                    version += 1;
                    *PAINTED.lock().unwrap_or_else(|e| e.into_inner()) =
                        (version, Some(Arc::new(layers)));
                } else {
                    app.painted_at = Some(Instant::now());
                }
            }
            if !is_open() {
                knobs::set_work(knobs::DRAW, true);
            }
        }
        std::thread::sleep(Duration::from_millis(if open { 8 } else { 16 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preview_is_painted_and_repaints_only_on_change() {
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        assert!(app.repaint(1.0).is_some());
        assert!(app.repaint(1.0).is_none());
        app.handle(Input::Down);
        let l = app.repaint(1.0).unwrap();
        assert_eq!((l.highlight, l.rows), (1, 6));
        assert!(app.repaint(1.5).is_some(), "a new scale paints again");
    }

    #[test]
    fn only_one_asks_for_the_menu_open_at_start() {
        use std::ffi::OsStr;
        assert!(opens_at_start(Some(OsStr::new("1"))));
        assert!(!opens_at_start(Some(OsStr::new("0"))));
        assert!(!opens_at_start(Some(OsStr::new(""))));
        assert!(!opens_at_start(None));
        // What the thread does then: the first page, open, painted.
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        assert!(app.menu.is_open() && app.menu.depth() == 0);
        assert_eq!(app.repaint(1.0).map(|l| l.page), Some(0));
    }

    #[test]
    fn scale_follows_the_picture() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        assert_eq!(scale_for(2160), 2.0);
        assert_eq!(scale_for(1080), 1.0);
    }
}
