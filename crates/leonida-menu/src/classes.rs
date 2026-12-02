//! The vehicle classes the "Spawn vehicle" page groups apart: boats and aircraft, by model name. The game's vehicle
//! table has no class column, so these are picked by hand from the names in [`crate::catalog::VEHICLES`] (the model,
//! its display name, the maker's other models and the NativeDB's vehicle presets); a model left out stays with the
//! other vehicles and spawns as before.

/// Boats and other water vehicles: spawned only with open water near the player, and set on it.
pub const BOATS: [&str; 22] = [
    "airgator",
    "azure",
    "sedna",
    "seashark",
    "coastguard",
    "dinghy",
    "marquis",
    "dibnah",
    "shasa",
    "yakuruna",
    "calder",
    "kayak",
    "pontoon",
    "seacab",
    "seaenchantress",
    "squalo",
    "speeder700gt",
    "lurepredator",
    "skivvy",
    "bombora",
    "inflatableflamingo",
    "inflatabletowring",
];

/// Helicopters and planes: spawned on the ground, not on water unless they float ([`FLOATS`]).
pub const AIRCRAFT: [&str; 19] = [
    "buzzard",
    "cargobob",
    "maverick",
    "polmav",
    "supervolito",
    "valkyrie",
    "volatus",
    "swift",
    "seasparrow",
    "shamal",
    "lazer",
    "duster",
    "duster2",
    "dodo",
    "mammatus",
    "mallard",
    "jet",
    "jet2",
    "nimbus",
];

/// Aircraft that float, which may be spawned over water: the Dodo seaplane and the Sea Sparrow.
pub const FLOATS: [&str; 2] = ["dodo", "seasparrow"];

/// What a model is, for where it may be spawned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Land,
    Boat,
    Aircraft { floats: bool },
}

/// The class of the model named `model` (as the catalog writes it, any case).
pub fn class_of(model: &str) -> Class {
    let is = |list: &[&str]| list.iter().any(|m| m.eq_ignore_ascii_case(model));
    if is(&BOATS) {
        Class::Boat
    } else if is(&AIRCRAFT) {
        Class::Aircraft {
            floats: is(&FLOATS),
        }
    } else {
        Class::Land
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::VEHICLES;

    #[test]
    fn every_class_member_is_a_catalog_model_once() {
        let mut seen = std::collections::HashSet::new();
        for m in BOATS.iter().chain(AIRCRAFT.iter()) {
            assert!(
                VEHICLES.iter().any(|(_, model)| model == m),
                "{m} is not in the catalog"
            );
            assert!(seen.insert(*m), "{m} twice");
        }
        assert!(FLOATS.iter().all(|m| AIRCRAFT.contains(m)));
    }

    #[test]
    fn models_are_classed() {
        assert_eq!(class_of("dibnah"), Class::Boat);
        assert_eq!(class_of("Seashark"), Class::Boat);
        assert_eq!(class_of("buzzard"), Class::Aircraft { floats: false });
        assert_eq!(class_of("dodo"), Class::Aircraft { floats: true });
        assert_eq!(class_of("sanchez"), Class::Land);
        assert_eq!(
            class_of("trailerboats1"),
            Class::Land,
            "a boat trailer is a land vehicle"
        );
    }
}
