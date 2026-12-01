//! `ghst-trainer.ini` beside the DLL: the hotkeys ([`crate::hotkeys`]) and what VIper's F5 and F6 actions use
//! (VIper's `[mod]` settings `vehicle`, `weapons` and `ammo`). Every line is optional; what does not read is
//! left at its default and said in the log.
//!
//! ```ini
//! [keys]
//! spawn_vehicle = F5
//! look = off
//! [trainer]
//! vehicle = sanchez
//! weapons = Duke 1922, 0x77080F3E
//! ammo = 250
//! ```

use crate::catalog::{VEHICLES, WEAPONS};
use crate::hotkeys::Bindings;

/// The file's name, beside the DLL.
pub const FILE_NAME: &str = "ghst-trainer.ini";

/// VIper's default ammo with a weapon.
pub const DEFAULT_AMMO: u32 = 250;

/// F6's weapons when none are set (VIper has no default; these are its example's two and three more): Duke 1922,
/// Wortham W-14, Kozlov KZ-59, Fortune & Son Moreland 850, Wortham W-10.
pub const DEFAULT_LOADOUT: [u32; 5] = [0x6370_1876, 0x7708_0F3E, 0x5DD5_E66D, 0xF238_661C, 0x241C_85A2];

/// F5's vehicle when none is set: one seen to spawn in the title (Mandy, run d179).
pub const DEFAULT_VEHICLE: &str = "sanchez";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub keys: Bindings,
    /// A model name.
    pub vehicle: String,
    /// Item hashes, given in this order.
    pub weapons: Vec<u32>,
    pub ammo: u32,
}

impl Default for Config {
    fn default() -> Config {
        Config { keys: Bindings::default(), vehicle: DEFAULT_VEHICLE.into(), weapons: DEFAULT_LOADOUT.to_vec(), ammo: DEFAULT_AMMO }
    }
}

/// A weapon by its 32-bit hash (`0x...`) or the name the game shows (any case).
fn weapon(text: &str) -> Option<u32> {
    let t = text.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return u32::from_str_radix(&hex.replace('_', ""), 16).ok();
    }
    WEAPONS.iter().find(|w| w.name.eq_ignore_ascii_case(t)).map(|w| w.hash)
}

/// A vehicle by its model name, or by the name the game shows (any case): its model name.
fn vehicle(text: &str) -> Option<String> {
    let t = text.trim();
    if let Some((_, model)) = VEHICLES.iter().find(|(shown, model)| shown.eq_ignore_ascii_case(t) || model.eq_ignore_ascii_case(t)) {
        return Some((*model).to_owned());
    }
    // A model the built-in list does not have: a plain model name is still tried.
    (!t.is_empty() && t.len() <= 64 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).then(|| t.to_ascii_lowercase())
}

/// The settings in `text`, and a note for each line that was not used.
pub fn parse(text: &str) -> (Config, Vec<String>) {
    let mut config = Config::default();
    let mut notes = Vec::new();
    let mut section = String::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split(['#', ';']).next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let at = format!("{FILE_NAME} line {}", n + 1);
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim().to_ascii_lowercase();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            notes.push(format!("{at}: not `name = value`"));
            continue;
        };
        let (key, value) = (key.trim().to_ascii_lowercase(), value.trim());
        match (section.as_str(), key.as_str()) {
            ("keys", name) => {
                if let Err(why) = config.keys.set(name, value) {
                    notes.push(format!("{at}: {why}"));
                }
            }
            ("trainer", "vehicle") => match vehicle(value) {
                Some(model) => config.vehicle = model,
                None => notes.push(format!("{at}: {value:?} is not a vehicle")),
            },
            ("trainer", "weapons") => {
                let mut list = Vec::new();
                for part in value.split(',').filter(|p| !p.trim().is_empty()) {
                    match weapon(part) {
                        Some(hash) => list.push(hash),
                        None => notes.push(format!("{at}: {:?} is not a weapon", part.trim())),
                    }
                }
                if !list.is_empty() {
                    config.weapons = list;
                }
            }
            ("trainer", "ammo") => match value.parse::<u32>() {
                Ok(ammo) => config.ammo = ammo.min(9999),
                Err(_) => notes.push(format!("{at}: ammo {value:?} is not a number")),
            },
            _ => notes.push(format!("{at}: [{section}] {key} is not a setting")),
        }
    }
    (config, notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hotkeys::Chord;

    #[test]
    fn no_file_means_vipers_defaults() {
        let (c, notes) = parse("");
        assert_eq!(c, Config::default());
        assert!(notes.is_empty());
        for hash in DEFAULT_LOADOUT {
            assert!(WEAPONS.iter().any(|w| w.hash == hash), "{hash:#x} is a listed weapon");
        }
        assert!(VEHICLES.iter().any(|(_, m)| *m == DEFAULT_VEHICLE));
    }

    #[test]
    fn the_example_file_reads_as_the_defaults() {
        let (c, notes) = parse(include_str!("../../../ghst-trainer.example.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c, Config::default());
    }

    #[test]
    fn a_file_sets_keys_and_the_f5_f6_settings() {
        let text = "[keys]\nspawn_vehicle = Shift+F11 # mine\nlook = off\nclear_wanted = F8\n\n[trainer]\nvehicle = Airgator Airboat 09\n\
                    weapons = duke 1922, 0x77080F3E, Laser Gun\nammo = 99999\nfoo = 1\n[other]\nx = y\nnonsense\n";
        let (c, notes) = parse(text);
        assert_eq!(c.keys.0[0], Some(Chord::shift(0x7A)));
        assert_eq!(c.keys.0[8], None);
        assert_eq!(c.keys.0[2], Some(Chord::shift(0x74)), "F8 is VIctory's: kept");
        assert_eq!(c.vehicle, "airgator");
        assert_eq!(c.weapons, [0x6370_1876, 0x7708_0F3E]);
        assert_eq!(c.ammo, 9999);
        assert_eq!(notes.len(), 5, "{notes:?}");
        assert!(notes[0].contains("line 4") && notes[0].contains("VIctory"));
        assert!(notes[1].contains("Laser Gun"));
    }
}
