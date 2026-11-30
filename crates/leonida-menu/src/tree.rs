//! The trainer's pages, grouped as classic single-player trainers group them, and the backend behind them:
//! the menu's own size, [`GameActions`] for what is done in the title.
//!
//! Modified 2026-11-30 for leonida-trainer: only the features the DLL ports are on the pages (Player, Vehicle,
//! Time, Weather, Teleport, Settings); the renderer's settings, the title-clock rate, the Lua mods and the items
//! Mandy has no backend for were removed, and a "By model name" page was added. Original: ProjectLeonida/mandy
//! 17d47959, d3d12/crates/leonida-menu/src/tree.rs (GPL-3.0-or-later).

use std::sync::OnceLock;

use crate::actions::GameActions;
use crate::knobs;
use crate::model::{Backend, Id, Item, Kind, Page, Value};

const MAIN: usize = 0;
const PLAYER: usize = 1;
const VEHICLE: usize = 2;
const SPAWN: usize = 3;
const MODELS: usize = 4;
const TIME: usize = 5;
const WEATHER: usize = 6;
const TELEPORT: usize = 7;
const SETTINGS: usize = 8;
const PAGES: usize = SETTINGS + 1;

const WEATHERS: [&str; 9] = [
    "Extra sunny",
    "Clear",
    "Clouds",
    "Overcast",
    "Foggy",
    "Rain",
    "Thunder",
    "Smog",
    "Windy",
];

/// The "By model name" page's models when no list was given: the two Mandy's run d179 saw spawn in the title.
pub const DEFAULT_MODELS: [&str; 2] = ["sanchez", "airbus"];

/// The prefix of a "By model name" item's id; the rest is the model's name.
pub const MODEL_PREFIX: &str = "model.";

static MODEL_ITEMS: OnceLock<Vec<Item>> = OnceLock::new();

/// The models the "By model name" page lists (once, before the menu is made; later calls change nothing).
/// Names are trimmed and lower-cased; empty ones and repeats are left out.
pub fn set_vehicle_models(names: &[String]) {
    let _ = MODEL_ITEMS.set(model_items(names.iter().map(String::as_str)));
}

fn model_items<'a>(names: impl Iterator<Item = &'a str>) -> Vec<Item> {
    let mut seen: Vec<String> = Vec::new();
    for name in names {
        let name = name.trim().to_ascii_lowercase();
        if !name.is_empty() && !seen.contains(&name) {
            seen.push(name);
        }
    }
    seen.into_iter()
        .map(|name| {
            // The menu keeps its items for the life of the process: their texts are leaked once.
            let id: &'static str = Box::leak(format!("{MODEL_PREFIX}{name}").into_boxed_str());
            let label: &'static str = &id[MODEL_PREFIX.len()..];
            Item::new(id, label, "A vehicle of this model ahead of the player, by the title's own vehicle spawn.", Kind::Action)
        })
        .collect()
}

fn models() -> Vec<Item> {
    MODEL_ITEMS.get_or_init(|| model_items(DEFAULT_MODELS.into_iter())).clone()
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

/// The pages; the first is the main menu.
pub fn pages() -> Vec<Page> {
    let mut pages = vec![
        Page {
            title: "",
            items: Vec::new()
        };
        PAGES
    ];
    pages[MAIN] = Page {
        title: "Main menu",
        items: vec![
            page("go.player", "Player", "Health and wanted level.", PLAYER),
            page("go.vehicle", "Vehicle", "Spawn vehicles.", VEHICLE),
            page("go.time", "Time", "The time of day.", TIME),
            page("go.weather", "Weather", "The weather.", WEATHER),
            page("go.teleport", "Teleport", "Move the player.", TELEPORT),
            page("go.settings", "Settings", "The menu itself.", SETTINGS),
        ],
    };
    pages[PLAYER] = Page {
        title: "Player",
        items: vec![
            toggle("player.god", "God mode", "The player takes no damage."),
            toggle(
                "player.never_wanted",
                "Never wanted",
                "The police never come after the player.",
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
                "Lose the police at once.",
            ),
            action("player.heal", "Heal and armour", "Full health and armour."),
        ],
    };
    pages[VEHICLE] = Page {
        title: "Vehicle",
        items: vec![
            page(
                "go.spawn",
                "Spawn vehicle",
                "The title's nine vehicle cheats.",
                SPAWN,
            ),
            page(
                "go.models",
                "By model name",
                "Any model by its name (leonida-trainer-vehicles.txt beside the DLL lists them).",
                MODELS,
            ),
        ],
    };
    pages[SPAWN] = Page {
        title: "Spawn vehicle",
        items: vec![
            action("spawn.sports", "Sports car", "Vehicle cheat 7 (which vehicle it holds is not known)."),
            action("spawn.super", "Super car", "Vehicle cheat 8 (which vehicle it holds is not known)."),
            action("spawn.muscle", "Muscle car", "Vehicle cheat 9 (which vehicle it holds is not known)."),
            action("spawn.suv", "SUV", "Vehicle cheat 10 (which vehicle it holds is not known)."),
            action("spawn.offroad", "Off-road", "Vehicle cheat 11 (which vehicle it holds is not known)."),
            action("spawn.bike", "Motorcycle", "Vehicle cheat 12 (which vehicle it holds is not known)."),
            action("spawn.boat", "Boat", "Vehicle cheat 13 (which vehicle it holds is not known)."),
            action("spawn.heli", "Helicopter", "Vehicle cheat 14 (which vehicle it holds is not known)."),
            action("spawn.plane", "Plane", "Vehicle cheat 15 (which vehicle it holds is not known)."),
        ],
    };
    pages[MODELS] = Page {
        title: "By model name",
        items: models(),
    };
    pages[TIME] = Page {
        title: "Time",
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
                "time.paused",
                "Clock paused",
                "The time of day stands still.",
            ),
            toggle(
                "time.system",
                "Sync with system",
                "The time of day follows the PC's clock.",
            ),
        ],
    };
    pages[WEATHER] = Page {
        title: "Weather",
        items: vec![
            Item::new(
                "weather.type",
                "Weather",
                "Pick the weather.",
                Kind::Choice(&WEATHERS),
            ),
            toggle(
                "weather.freeze",
                "Freeze weather",
                "The weather does not change.",
            ),
        ],
    };
    pages[TELEPORT] = Page {
        title: "Teleport",
        items: vec![
            action(
                "teleport.save",
                "Save position",
                "Remember where the player is.",
            ),
            action(
                "teleport.load",
                "Saved position",
                "Back to the remembered place.",
            ),
            action("teleport.forward", "Forward 10 m", "A short hop forward."),
        ],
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
            action("settings.about", "About", "What this menu is."),
        ],
    };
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

impl Backend for Leonida {
    fn value(&self, id: Id) -> Value {
        match id {
            "menu.scale" => Value::Number(f64::from(knobs::MENU_SCALE.get())),
            id if id.starts_with("go.") || id == "settings.about" => Value::None,
            id => self.game.value(id),
        }
    }

    fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        match (id, value) {
            ("menu.scale", Value::Number(v)) => knobs::MENU_SCALE.set(v as f32),
            ("settings.about", _) => {
                return Ok(Some(format!(
                    "leonida-trainer {}: Mandy's trainer menu for VIctory-NVIDIA. F4 opens and closes it; arrows or the number pad move, Enter or 5 selects, Backspace or 0 goes back. Single player only. GPL-3.0-or-later.",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            (id, value) if !id.starts_with("go.") => return self.game.apply(id, value),
            _ => {}
        }
        Ok(None)
    }

    fn available(&self, id: Id) -> Result<(), String> {
        match id {
            id if id.starts_with("go.") => Ok(()),
            "menu.scale" | "settings.about" => Ok(()),
            id => self.game.available(id),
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
                    assert!(to < pages.len() && to != 0);
                }
            }
        }
        let main: Vec<_> = pages[MAIN].items.iter().map(|i| i.label).collect();
        assert_eq!(main, ["Player", "Vehicle", "Time", "Weather", "Teleport", "Settings"]);
    }

    #[test]
    fn only_the_ported_features_are_on_the_pages() {
        let ids: Vec<Id> = pages().iter().flat_map(|p| p.items.iter().map(|i| i.id)).collect();
        for id in [
            "player.god",
            "player.never_wanted",
            "player.wanted",
            "player.clear_wanted",
            "player.heal",
            "time.hour",
            "time.forward",
            "time.back",
            "time.paused",
            "time.system",
            "weather.type",
            "weather.freeze",
            "teleport.save",
            "teleport.load",
            "teleport.forward",
        ] {
            assert!(ids.contains(&id), "{id}");
        }
        assert_eq!(ids.iter().filter(|id| id.starts_with("spawn.")).count(), 9);
        for gone in ["world.speed", "world.slow_motion", "misc.fps_cap", "display.sharpen", "go.mods", "weapons.all"] {
            assert!(!ids.contains(&gone), "{gone}");
        }
    }

    #[test]
    fn model_names_become_items_once_each() {
        let names = ["  Sanchez ", "airbus", "", "SANCHEZ", "faggio"];
        let items = model_items(names.into_iter());
        let ids: Vec<Id> = items.iter().map(|i| i.id).collect();
        assert_eq!(ids, ["model.sanchez", "model.airbus", "model.faggio"]);
        assert_eq!(items[0].label, "sanchez");
        assert!(items.iter().all(|i| i.kind == Kind::Action));
        assert!(model_items(std::iter::empty()).is_empty());
    }

    #[test]
    fn game_features_say_why_they_are_not_there() {
        let mut b = Leonida::new(Box::new(NotYet));
        let mut m = Menu::new(pages(), 11);
        m.handle(Input::Toggle, &mut b);
        m.handle(Input::Select, &mut b); // Player
        let v = m.view(&b);
        assert_eq!(v.caption, "PLAYER");
        assert!(!v.rows[0].enabled);
        assert!(v.footer_warns && v.footer.contains("leonida-trainer.log"));
        m.handle(Input::Select, &mut b);
        assert!(m.view(&b).footer.starts_with("Not available"));
    }

    #[test]
    fn the_menu_size_is_the_menus_own() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        let mut b = Leonida::new(Box::new(NotYet));
        assert!(b.available("menu.scale").is_ok());
        b.set("menu.scale", Value::Number(1.25)).unwrap();
        assert_eq!(b.value("menu.scale"), Value::Number(1.25));
        knobs::MENU_SCALE.set(1.0);
        assert!(b.set("settings.about", Value::None).unwrap().unwrap().contains("F4"));
    }
}
