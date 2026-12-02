//! GHST Trainer's pages, laid out as VIper's trainer lays out its menu (viper-community/viper,
//! `mods/examples/trainer/src/lib.rs`): Spawn vehicle, Player, Vehicle, Weapons, World, in VIper's order and with
//! VIper's rows, then the pages GHST keeps from leonida-trainer (wanted level, time, teleports) and Settings. The
//! backend behind them: the menu's own size and hotkey list, [`GameActions`] for what is done in the title.
//!
//! A row the game actions cannot do in this run stays on its page, dimmed, with the reason as its help (and in
//! `ghst-trainer.log`).
//!
//! Modified 2026-11-30 for GHST Trainer (from leonida-trainer): VIper's layout and rows; the vehicle and weapon
//! lists from [`crate::catalog`]. Original: ProjectLeonida/mandy 17d47959, d3d12/crates/leonida-menu/src/tree.rs
//! (GPL-3.0-or-later).

use std::sync::OnceLock;

use crate::actions::GameActions;
use crate::catalog::{VEHICLES, WEAPONS};
use crate::classes::{Class, class_of};
use crate::knobs;
use crate::model::{Backend, Id, Item, Kind, Page, Value};
use crate::peds::{self, PEDS, PINNED};

const PLAYER: usize = 0;
const CHARACTER: usize = 1;
const WEAPONS_PAGE: usize = 2;
const VEHICLES_PAGE: usize = 3;
const BOATS_PAGE: usize = 4;
const AIRCRAFT_PAGE: usize = 5;
const TELEPORT: usize = 6;
const WORLD: usize = 7;
const SETTINGS: usize = 8;
const WEATHER: usize = 9;
const TIME: usize = 10;
const PAGES: usize = TIME + 1;
const TABS: usize = SETTINGS + 1;

pub const SIDE_LABELS: [&str; 2] = ["Right", "Left"];
pub const MOTION_LABELS: [&str; 3] = ["Full", "Reduced", "Off"];
pub const RELATIONSHIP_LABELS: [&str; 5] = [
    "Story",
    "1/4 - Running on Empty",
    "2/4 - Not So Hot",
    "3/4 - Crazy in Love",
    "4/4 - Hot Together",
];
pub const CRIMINAL_LABELS: [&str; 5] = [
    "Story",
    "1/4 - Psycho",
    "2/4 - Violent",
    "3/4 - Hardened",
    "4/4 - Professional",
];
pub const GIVE_TO: [&str; 2] = ["On me", "On floor"];

/// The weather types VIper's World > Weather page offers: the names this game's code and weather data use, with the
/// joaat hash of each (VIper's `viper-layout` `WEATHER_NAMES`).
pub const WEATHERS: [(&str, u32); 15] = [
    ("Sunny", 0x614A_1F91),
    ("Clear", 0x36A8_3D84),
    ("Misty", 0x5974_E8E5),
    ("Fog", 0xD61B_DE01),
    ("Clouds", 0x30FD_AF5C),
    ("Overcast", 0xBB89_8D2D),
    ("Dark overcast", 0x19D4_F1D9),
    ("Drizzle", 0x995C_7F44),
    ("Shower", 0xE726_79D5),
    ("Rain", 0x54A6_9840),
    ("Thunder", 0xB677_829F),
    ("Thunderstorm", 0x7C1C_4A13),
    ("Hurricane", 0x320D_0951),
    ("Hail", 0x75A9_E268),
    ("Sandstorm", 0xB17F_6111),
];
const WEATHER_LABELS: [&str; 15] = {
    let mut out = [""; 15];
    let mut i = 0;
    while i < 15 {
        out[i] = WEATHERS[i].0;
        i += 1;
    }
    out
};

/// The prefix of a vehicle row's id; the rest is the model's name.
pub const MODEL_PREFIX: &str = "model.";
/// The prefix of a weapon row's id; the rest is its item hash in hex.
pub const WEAPON_PREFIX: &str = "weapon.";

/// VIper's times of day on the World page: label, hour.
pub const TIMES: [(&str, &str, i32); 4] = [
    ("world.morning", "Morning", 8),
    ("world.noon", "Noon", 12),
    ("world.evening", "Evening", 19),
    ("world.night", "Night", 0),
];

static EXTRA_MODELS: OnceLock<Vec<String>> = OnceLock::new();

/// Models from `ghst-trainer-vehicles.txt`, listed first on the Spawn vehicle page (once, before the menu is made;
/// later calls change nothing). Names are trimmed and lower-cased.
pub fn set_vehicle_models(names: &[String]) {
    let _ = EXTRA_MODELS.set(names.to_vec());
}

/// The item hash of a weapon row's id.
pub fn weapon_hash(id: &str) -> Option<u32> {
    u32::from_str_radix(id.strip_prefix(WEAPON_PREFIX)?, 16).ok()
}

/// The items' texts live as long as the process: leaked once, when the pages are made.
fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The Spawn vehicle rows: the user's list (its own names), then every model the title has, by the name it shows.
fn vehicle_items<'a>(extra: impl Iterator<Item = &'a str>) -> Vec<Item> {
    let mut seen: Vec<String> = Vec::new();
    let mut items = Vec::new();
    let mut add = |model: &str, label: Option<&'static str>| {
        let model = model.trim().to_ascii_lowercase();
        if model.is_empty() || seen.contains(&model) {
            return;
        }
        let id = leak(format!("{MODEL_PREFIX}{model}"));
        let label = label.unwrap_or(&id[MODEL_PREFIX.len()..]);
        let help = leak(match class_of(&model) {
            Class::Boat => format!(
                "Spawns a {label} ({model}) on open water near you (within 40 m), by the title's own vehicle spawn; not on dry land. Left and Right turn the page."
            ),
            Class::Aircraft { floats: true } => format!(
                "Spawns a {label} ({model}) ahead of you, by the title's own vehicle spawn; it floats, so on water too. Left and Right turn the page."
            ),
            Class::Aircraft { floats: false } => format!(
                "Spawns a {label} ({model}) ahead of you, by the title's own vehicle spawn; on land only. Left and Right turn the page."
            ),
            Class::Land => format!(
                "Spawns a {label} ({model}) ahead of you, by the title's own vehicle spawn. Left and Right turn the page."
            ),
        });
        items.push(Item::new(id, label, help, Kind::Action));
        seen.push(model);
    };
    for model in extra {
        add(model, None);
    }
    for (shown, model) in VEHICLES {
        add(model, Some(shown));
    }
    items
}

/// Land vehicles, boats and aircraft, split from the full model list.
fn by_class(items: Vec<Item>) -> (Vec<Item>, Vec<Item>, Vec<Item>) {
    let (mut land, mut boats, mut aircraft) = (Vec::new(), Vec::new(), Vec::new());
    for item in items {
        match class_of(&item.id[MODEL_PREFIX.len()..]) {
            Class::Boat => boats.push(item),
            Class::Aircraft { .. } => aircraft.push(item),
            Class::Land => land.push(item),
        }
    }
    (land, boats, aircraft)
}

fn character_items() -> Vec<Item> {
    let mut items = vec![action(
        "ped.yourself",
        "Yourself",
        "Back to your own character (the model you had when you first swapped).",
    )];
    let mut seen = std::collections::HashSet::from([peds::JASON, peds::LUCIA, peds::MANDY]);
    for (name, hash) in PINNED {
        let id = leak(format!("ped.{hash:016x}"));
        let help = leak(format!(
            "Play as {name}. On foot only. Type to filter the list."
        ));
        items.push(Item::new(id, name, help, Kind::Action));
    }
    for ped in PEDS.iter().copied() {
        if !seen.insert(ped.hash) {
            continue;
        }
        let id = leak(format!("ped.{:016x}", ped.hash));
        let help = leak(format!(
            "{} ({}). On foot only. Type to filter the list.",
            ped.name, ped.model
        ));
        items.push(Item::new(id, ped.name, help, Kind::Action));
    }
    items
}

/// A Character row's model hash (`ped.` plus 16 hex digits), or `None` for Yourself or another row.
pub fn ped_hash(id: &str) -> Option<u64> {
    id.strip_prefix("ped.")
        .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|h| u64::from_str_radix(h, 16).ok())
}

fn weapon_items() -> Vec<Item> {
    let mut items = vec![
        Item::new(
            "weapons.pickup",
            "Give to",
            "On me: the weapon goes into your inventory. On floor: it is dropped as a pickup you can walk over (at your feet). Kept in ghst-trainer.ini. Left, Right or Enter flips it.",
            Kind::Choice(&GIVE_TO),
        )
        .pinned(),
        action(
            "weapons.loadout",
            "Give loadout (F6)",
            "The weapons set in ghst-trainer.ini (or a pistol, rifles, a shotgun and an SMG), with ammo, or as pickups if Give to is On floor.",
        )
        .pinned(),
    ];
    let mut last = "";
    for w in WEAPONS {
        if w.group != last {
            last = w.group;
            items.push(Item::header(
                leak(format!(
                    "hdr.weapon.{group}",
                    group = w.group.to_ascii_lowercase().replace(' ', "_")
                )),
                w.group,
            ));
        }
        let id = leak(format!("{WEAPON_PREFIX}{:08x}", w.hash));
        let help = leak(format!(
            "{}: carry it, with 250 rounds. Left and Right turn the page.",
            w.group
        ));
        items.push(Item::new(id, w.name, help, Kind::Action));
    }
    items
}

fn current_vehicle_items() -> Vec<Item> {
    vec![
        Item::header("hdr.vehicle.current", "Current vehicle").hide_when_searching(),
        action(
            "vehicle.repair",
            "Repair & clean",
            "Fixes the vehicle you're in.",
        )
        .hide_when_searching(),
        action(
            "vehicle.flip",
            "Flip upright",
            "Puts it back on its wheels.",
        )
        .hide_when_searching(),
        action("vehicle.boost", "Boost", "Shoots it forward.").hide_when_searching(),
        toggle(
            "vehicle.god",
            "Invincible vehicle",
            "The vehicle you're in takes no damage.",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.engine",
            "Engine",
            "Starts or stops the engine; a stopped engine stays off.",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.power",
            "More power",
            "Half again the top speed and pull.",
        )
        .hide_when_searching(),
        Item::header("hdr.vehicle.spawn", "Spawn"),
    ]
}

const fn toggle(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Toggle)
}
const fn action(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Action)
}
const fn page(id: Id, label: &'static str, help: &'static str, to: usize) -> Item {
    Item::new(id, label, help, Kind::Submenu(to))
}

/// The pages; the first nine are the icon tabs.
pub fn pages() -> Vec<Page> {
    let mut pages = vec![
        Page {
            title: "",
            items: Vec::new(),
            searchable: false,
            tab: false
        };
        PAGES
    ];
    let mark_tab = |p: &mut Page, title: &'static str, items: Vec<Item>, searchable: bool| {
        p.title = title;
        p.items = items;
        p.searchable = searchable;
        p.tab = true;
    };
    mark_tab(
        &mut pages[PLAYER],
        "Player",
        vec![
            action(
                "player.heal",
                "Heal",
                "Full health; gets you up if you're down.",
            ),
            toggle(
                "player.god",
                "Invincible",
                "You take no damage from anything. Hotkey Shift+F10 (VIper: F9).",
            ),
            toggle(
                "player.ammo",
                "Infinite ammo",
                "No reloading, and ammo never runs out.",
            ),
            toggle(
                "player.stamina",
                "Infinite stamina",
                "Sprint and swim without tiring.",
            ),
            toggle("player.fast_run", "Fast run", "Sprint half again as fast."),
            toggle("player.proof_bullet", "Bulletproof", "Guns don't hurt you."),
            toggle("player.proof_fire", "Fireproof", "Fire doesn't hurt you."),
            toggle(
                "player.proof_explosion",
                "Explosion-proof",
                "Explosions don't hurt you.",
            ),
            toggle(
                "player.proof_fall",
                "No fall damage",
                "Falls don't hurt you.",
            ),
            toggle(
                "player.no_ragdoll",
                "No ragdoll",
                "You stay on your feet when hit.",
            ),
            page(
                "go.character",
                "Character",
                "Play as any ped in the game. Type to filter the list.",
                CHARACTER,
            ),
            Item::new(
                "player.relationship",
                "Relationship status",
                "Pin Jason & Lucia's relationship (1-4), or leave it to the story.",
                Kind::Choice(&RELATIONSHIP_LABELS),
            ),
            Item::new(
                "player.criminal",
                "Criminal status",
                "Pin Jason & Lucia's criminal profile (1-4), or leave it to the story.",
                Kind::Choice(&CRIMINAL_LABELS),
            ),
            Item::new(
                "player.wanted",
                "Wanted level",
                "Set the wanted level.",
                Kind::Number {
                    min: 0.0,
                    max: 5.0,
                    step: 1.0,
                    decimals: 0,
                    suffix: "",
                },
            ),
            action(
                "player.clear_wanted",
                "Clear wanted level",
                "Lose the police at once. Hotkey Shift+F5 (VIper: F7).",
            ),
            toggle(
                "player.never_wanted",
                "Never wanted",
                "The police never come after you. Hotkey Shift+F6 (VIper: F8).",
            ),
        ],
        false,
    );
    pages[CHARACTER] = Page {
        title: "Character",
        items: character_items(),
        searchable: true,
        tab: true,
    };
    pages[WEAPONS_PAGE] = Page {
        title: "Weapons",
        items: weapon_items(),
        searchable: true,
        tab: true,
    };
    let extra = EXTRA_MODELS
        .get()
        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    let (land, boats, aircraft) = by_class(vehicle_items(extra.into_iter()));
    let mut vehicles = current_vehicle_items();
    vehicles.extend(land);
    pages[VEHICLES_PAGE] = Page {
        title: "Vehicles",
        items: vehicles,
        searchable: true,
        tab: true,
    };
    pages[BOATS_PAGE] = Page {
        title: "Boats",
        items: boats,
        searchable: true,
        tab: true,
    };
    pages[AIRCRAFT_PAGE] = Page {
        title: "Aircraft",
        items: aircraft,
        searchable: true,
        tab: true,
    };
    pages[TELEPORT] = Page {
        title: "Teleport",
        items: vec![
            action(
                "world.waypoint",
                "Teleport to waypoint",
                "Takes you to the waypoint on your map.",
            ),
            action("teleport.save", "Save position", "Remember where you are."),
            action(
                "teleport.load",
                "Saved position",
                "Back to the remembered place.",
            ),
            action("teleport.forward", "Forward 10 m", "A short hop forward."),
        ],
        searchable: false,
        tab: true,
    };
    let mut world = Vec::new();
    for (id, label, hour) in TIMES {
        world.push(action(
            id,
            label,
            leak(format!("The time of day to {hour}:00.")),
        ));
    }
    world.extend([
        toggle("time.paused", "Freeze time", "The clock stands still."),
        page("go.weather", "Weather", "Pick the weather.", WEATHER),
        toggle("world.slow", "Slow motion", "Everything at 0.3 speed."),
        action(
            "world.clear_area",
            "Clear area",
            "Removes the traffic and people around you.",
        ),
        action(
            "world.skip_mission",
            "Skip mission",
            "Passes and skips the current story mission.",
        ),
        toggle(
            "world.skip_checkpoint",
            "Skip checkpoint on fail",
            "Always show Skip Checkpoint on the mission fail screen.",
        ),
        action(
            "world.skip_cutscene",
            "Skip cutscene",
            "Skips the current cutscene.",
        ),
        page(
            "go.time",
            "Time of day",
            "Any hour, an hour on or back, the PC's clock.",
            TIME,
        ),
        action(
            "world.inspect",
            "Inspect (F12)",
            "Writes what the trainer sees of you and the world to ghst-trainer.log.",
        ),
        action(
            "world.companion",
            "Spawn companion (F10)",
            "A person ahead of you, facing you.",
        ),
        action(
            "world.prop",
            "Spawn prop (F11)",
            "A prop on the ground ahead of you.",
        ),
        action(
            "world.look",
            "What am I looking at (Shift+F12)",
            "What lies straight ahead of you.",
        ),
    ]);
    pages[WORLD] = Page {
        title: "World",
        items: world,
        searchable: false,
        tab: true,
    };
    pages[WEATHER] = Page {
        title: "Weather",
        items: vec![
            Item::new(
                "weather.type",
                "Weather",
                "Pick the weather; it stays until Natural.",
                Kind::Choice(&WEATHER_LABELS),
            ),
            action(
                "weather.natural",
                "Natural",
                "The weather follows its own cycle again.",
            ),
            toggle(
                "weather.freeze",
                "Freeze weather",
                "The weather does not change.",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[TIME] = Page {
        title: "Time of day",
        items: vec![
            Item::new(
                "time.hour",
                "Hour",
                "Set the time of day. Not while the game is still loading.",
                Kind::Number {
                    min: 0.0,
                    max: 23.0,
                    step: 1.0,
                    decimals: 0,
                    suffix: ":00",
                },
            ),
            action("time.forward", "Hour forward", "One hour on."),
            action("time.back", "Hour back", "One hour back."),
            toggle(
                "time.system",
                "Sync with system",
                "The time of day follows the PC's clock.",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[SETTINGS] = Page {
        title: "Settings",
        items: vec![
            Item::new(
                "menu.scale",
                "Menu size",
                "The menu's size against the picture's height.",
                Kind::Number {
                    min: 0.6,
                    max: 1.6,
                    step: 0.05,
                    decimals: 2,
                    suffix: "x",
                },
            ),
            Item::new(
                "menu.side",
                "Menu side",
                "Which side of the picture the menu sits on (top right by default).",
                Kind::Choice(&SIDE_LABELS),
            ),
            Item::new(
                "menu.opacity",
                "Panel opacity",
                "How solid the glass panel is. 90% keeps text readable on a bright scene.",
                Kind::Number {
                    min: 80.0,
                    max: 100.0,
                    step: 5.0,
                    decimals: 0,
                    suffix: "%",
                },
            ),
            Item::new(
                "menu.motion",
                "Motion",
                "Full plays every animation; Reduced skips all but the selection plate; Off jumps instantly.",
                Kind::Choice(&MOTION_LABELS),
            ),
            toggle(
                "settings.mission_patches",
                "Allow mission script patches",
                "Off by default. Skip mission and Skip checkpoint on fail patch story-script bytes and can clash with other mods.",
            ),
            action(
                "settings.hotkeys",
                "Hotkeys",
                "The keys in use (change them in ghst-trainer.ini beside the DLL).",
            ),
            action("settings.about", "About", "What this menu is."),
        ],
        searchable: false,
        tab: true,
    };
    let _ = TABS;
    pages
}

/// The backend: the menu's own settings, else the game actions.
pub struct Leonida {
    pub game: Box<dyn GameActions>,
}

impl Leonida {
    pub fn new(game: Box<dyn GameActions>) -> Leonida {
        Leonida { game }
    }
}

/// Rows the menu answers itself.
fn menus_own(id: Id) -> bool {
    id.starts_with("go.")
        || matches!(
            id,
            "menu.scale"
                | "menu.side"
                | "menu.opacity"
                | "menu.motion"
                | "settings.mission_patches"
                | "settings.about"
                | "settings.hotkeys"
        )
}

impl Backend for Leonida {
    fn value(&self, id: Id) -> Value {
        match id {
            "menu.scale" => Value::Number(f64::from(knobs::MENU_SCALE.get())),
            "menu.side" => {
                Value::Index(knobs::MENU_SIDE.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "menu.opacity" => Value::Number((f64::from(knobs::MENU_OPACITY.get()) * 100.0).round()),
            "menu.motion" => {
                Value::Index(knobs::MENU_MOTION.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "settings.mission_patches" => Value::Bool(crate::config::mission_patches()),
            "weapons.pickup" => Value::Index(usize::from(crate::config::weapon_pickups())),
            id if menus_own(id) => Value::None,
            id => self.game.value(id),
        }
    }

    fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        match (id, value) {
            ("menu.scale", Value::Number(v)) => knobs::MENU_SCALE.set(v as f32),
            ("menu.side", Value::Index(i)) => {
                knobs::MENU_SIDE.store(u8::from(i != 0), std::sync::atomic::Ordering::Relaxed);
                let _ = crate::config::write_setting(
                    "menu_side",
                    if i != 0 { "left" } else { "right" },
                );
            }
            ("menu.opacity", Value::Number(v)) => {
                let v = (v / 100.0).clamp(0.80, 1.0) as f32;
                knobs::MENU_OPACITY.set(v);
                let _ = crate::config::write_setting("panel_opacity", &format!("{:.0}", v * 100.0));
            }
            ("menu.motion", Value::Index(i)) => {
                knobs::MENU_MOTION.store(i.min(2) as u8, std::sync::atomic::Ordering::Relaxed);
                let word = MOTION_LABELS[i.min(2)].to_ascii_lowercase();
                let _ = crate::config::write_setting("motion", &word);
            }
            ("settings.mission_patches", Value::Bool(on)) => {
                let saved = crate::config::set_mission_patches(on)
                    .err()
                    .map(|why| format!(" ({why}; this session only)"))
                    .unwrap_or_default();
                return Ok(Some(if on {
                    format!(
                        "Mission script patches ON: Skip mission and Skip checkpoint on fail can patch story-script bytes now; they can clash with other mods{saved}."
                    )
                } else {
                    format!(
                        "Mission script patches off: Skip mission and Skip checkpoint on fail are dimmed again{saved}."
                    )
                }));
            }
            ("settings.hotkeys", _) => {
                return Ok(Some(format!(
                    "F4 menu; {}.",
                    crate::hotkeys::bindings().describe()
                )));
            }
            ("settings.about", _) => {
                return Ok(Some(format!(
                    "GHST Trainer {}: VIper's trainer menu for VIctory-NVIDIA. F4 opens and closes it; arrows or the number pad move, Enter or 5 selects, Backspace or 0 goes back. Single player only. GPL-3.0-or-later.",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            ("weapons.pickup", value) => {
                let on = match value {
                    crate::model::Value::Index(i) => i != 0,
                    crate::model::Value::Bool(on) => on,
                    _ => false,
                };
                return self
                    .game
                    .apply("weapons.pickup", crate::model::Value::Bool(on));
            }
            (id, value) if !menus_own(id) => return self.game.apply(id, value),
            _ => {}
        }
        Ok(None)
    }

    fn available(&self, id: Id) -> Result<(), String> {
        if menus_own(id) {
            Ok(())
        } else {
            self.game.available(id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::NotYet;
    use crate::model::{Input, Menu};

    #[test]
    fn every_submenu_points_at_a_page_and_ids_are_unique() {
        let pages = pages();
        let mut ids = std::collections::HashSet::new();
        for p in &pages {
            assert!(!p.title.is_empty() && !p.items.is_empty(), "{}", p.title);
            for item in &p.items {
                assert!(ids.insert(item.id), "{} twice", item.id);
                if let Kind::Submenu(to) = item.kind {
                    assert!(to < pages.len());
                }
            }
        }
        let tabs: Vec<_> = pages.iter().filter(|p| p.tab).map(|p| p.title).collect();
        assert_eq!(
            tabs,
            [
                "Player",
                "Character",
                "Weapons",
                "Vehicles",
                "Boats",
                "Aircraft",
                "Teleport",
                "World",
                "Settings"
            ]
        );
        assert_eq!(pages.iter().filter(|p| p.tab).count(), TABS);
    }

    #[test]
    fn vipers_rows_are_there_in_vipers_order() {
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        assert_eq!(
            labels(PLAYER)[..13],
            [
                "Heal",
                "Invincible",
                "Infinite ammo",
                "Infinite stamina",
                "Fast run",
                "Bulletproof",
                "Fireproof",
                "Explosion-proof",
                "No fall damage",
                "No ragdoll",
                "Character",
                "Relationship status",
                "Criminal status"
            ]
        );
        let vehicles = labels(VEHICLES_PAGE);
        assert_eq!(vehicles[0], "Current vehicle");
        assert_eq!(
            &vehicles[1..7],
            [
                "Repair & clean",
                "Flip upright",
                "Boost",
                "Invincible vehicle",
                "Engine",
                "More power"
            ]
        );
        assert_eq!(vehicles[7], "Spawn");
        assert_eq!(
            labels(WORLD)[..11],
            [
                "Morning",
                "Noon",
                "Evening",
                "Night",
                "Freeze time",
                "Weather",
                "Slow motion",
                "Clear area",
                "Skip mission",
                "Skip checkpoint on fail",
                "Skip cutscene"
            ]
        );
        assert!(
            p[WEAPONS_PAGE].items.len() > 2 + WEAPONS.len(),
            "headers plus weapons"
        );
        assert_eq!(
            p[WEAPONS_PAGE].items.iter().filter(|i| !i.header).count(),
            2 + WEAPONS.len()
        );
        assert_eq!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .count()
                + p[BOATS_PAGE].items.len()
                + p[AIRCRAFT_PAGE].items.len(),
            crate::catalog::VEHICLES.len()
        );
    }

    #[test]
    fn the_character_page_lists_vipers_three_then_every_ped() {
        let p = pages();
        let items = &p[CHARACTER].items;
        assert_eq!(items[0].id, "ped.yourself");
        assert_eq!(items[1].label, "Jason");
        assert_eq!(ped_hash(items[1].id), Some(peds::JASON));
        assert_eq!(items[2].label, "Lucia");
        assert_eq!(items[3].label, "Mandy");
        assert_eq!(
            items.len(),
            1 + PEDS.len(),
            "Yourself + every catalog ped, Jason/Lucia/Mandy not repeated"
        );
        assert!(p[CHARACTER].searchable);
        assert!(p[VEHICLES_PAGE].searchable && p[WEAPONS_PAGE].searchable);
        assert!(!p[PLAYER].searchable);
        let hashes: Vec<_> = items.iter().filter_map(|i| ped_hash(i.id)).collect();
        assert_eq!(
            hashes.len(),
            hashes
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
        );
    }

    #[test]
    fn boats_and_aircraft_have_their_own_pages() {
        use crate::classes::{AIRCRAFT, BOATS};
        let p = pages();
        assert_eq!(p[BOATS_PAGE].items.len(), BOATS.len());
        assert_eq!(p[AIRCRAFT_PAGE].items.len(), AIRCRAFT.len());
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" && i.label == "Calder Dibnah")
        );
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .all(|i| i.help.contains("open water"))
        );
        assert!(
            p[AIRCRAFT_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.buzzard")
        );
        assert!(
            !p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" || i.id == "model.buzzard")
        );
        assert!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.trailerboats1")
        );
    }

    #[test]
    fn vehicle_and_weapon_rows_carry_what_the_title_needs() {
        let items = vehicle_items(["  Sanchez ", "mycar", "", "MYCAR"].into_iter());
        assert_eq!(items[0].id, "model.sanchez");
        assert_eq!(
            items[0].label, "sanchez",
            "the user's own list shows its names"
        );
        assert_eq!(items[1].id, "model.mycar");
        assert_eq!(
            items.iter().filter(|i| i.id == "model.sanchez").count(),
            1,
            "no repeat from the built-in list"
        );
        assert_eq!(items.len(), VEHICLES.len() + 1);
        let airbus = items.iter().find(|i| i.id == "model.airbus").unwrap();
        assert_eq!(airbus.label, "Whiffler Airport Bus");
        let duke = weapon_items()
            .into_iter()
            .find(|i| i.label == "Duke 1922")
            .unwrap();
        assert_eq!(weapon_hash(duke.id), Some(0x6370_1876));
        assert_eq!(weapon_hash("weapon.zz"), None);
        assert_eq!(weapon_hash("model.x"), None);
    }

    #[test]
    fn game_features_say_why_they_are_not_there() {
        let mut b = Leonida::new(Box::new(NotYet));
        let mut m = Menu::new(pages(), 11);
        m.handle(Input::Toggle, &mut b);
        let v = m.view(&b);
        assert_eq!(v.caption, "Player");
        assert_eq!(v.tab, PLAYER);
        assert!(!v.rows[0].enabled);
        assert!(v.footer_warns && v.footer.contains("ghst-trainer.log"));
        m.handle(Input::Select, &mut b);
        assert!(m.view(&b).footer.starts_with("Not available"));
    }

    #[test]
    fn the_menus_own_rows_work_without_the_game() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        let mut b = Leonida::new(Box::new(NotYet));
        assert!(b.available("menu.scale").is_ok());
        b.set("menu.scale", Value::Number(1.25)).unwrap();
        assert_eq!(b.value("menu.scale"), Value::Number(1.25));
        knobs::MENU_SCALE.set(1.0);
        assert!(
            b.set("settings.about", Value::None)
                .unwrap()
                .unwrap()
                .contains("F4")
        );
        assert!(
            b.set("settings.hotkeys", Value::None)
                .unwrap()
                .unwrap()
                .contains("Shift+F10 invincible")
        );
    }

    #[test]
    fn the_mission_patches_toggle_really_turns_them_on_and_off() {
        // v0.3.1 bug: the Settings toggle fell through to nothing, so Skip mission and Skip checkpoint stayed
        // dimmed whatever was picked (only the ini key worked).
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut b = Leonida::new(Box::new(NotYet));
        let line = b
            .set("settings.mission_patches", Value::Bool(true))
            .unwrap()
            .unwrap();
        assert!(crate::config::mission_patches());
        assert_eq!(b.value("settings.mission_patches"), Value::Bool(true));
        assert!(line.contains("Skip mission"), "{line}");
        b.set("settings.mission_patches", Value::Bool(false))
            .unwrap();
        assert!(!crate::config::mission_patches());
    }
}
