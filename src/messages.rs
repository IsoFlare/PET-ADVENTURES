//! Short notification lines. Each companion has its own voice.

use crate::species::Species;

pub fn greet(s: Species, name: &str) -> String {
    let tail = match s {
        Species::Fluffy => "drifts over, soft and sleepy.",
        Species::Spark => "is excited to see you!",
        Species::Mossy => "yawns and shakes a few leaves loose.",
        Species::Ember => "glows warmly. Ready for an adventure!",
        Species::Glacier => "gives a calm, cool nod.",
        Species::Shadow => "peeks out of the dark, grinning.",
        Species::Nova => "twirls its ring with delight.",
        Species::Astral => "spreads its wings proudly.",
        Species::Phoenix => "trails sparks and sings softly.",
    };
    format!("{} {}", name.to_uppercase(), tail)
}

pub fn pet(s: Species, name: &str) -> String {
    let tail = match s {
        Species::Fluffy => "melts into a happy puff.",
        Species::Spark => "zaps with joy!",
        Species::Mossy => "sprouts a tiny flower.",
        Species::Ember => "purrs a warm glow.",
        Species::Glacier => "sparkles quietly.",
        Species::Shadow => "giggles and fades a little.",
        Species::Nova => "spins its ring faster.",
        Species::Astral => "rumbles like a happy dragon.",
        Species::Phoenix => "trills and shimmers.",
    };
    format!("{} {}", name.to_uppercase(), tail)
}

pub fn level_up(name: &str, stage: &str) -> String {
    format!("{} grew into the {} stage!", name.to_uppercase(), stage)
}

pub fn new_biome(name: &str, biome: &str) -> String {
    format!("{} found a new biome: {}", name.to_uppercase(), pretty_biome(biome))
}

pub fn milestone(label: &str, xp: u32) -> String {
    format!("Challenge complete: {} (+{} XP)", label, xp)
}

/// `minecraft:snowy_plains` -> `Snowy Plains`.
pub fn pretty_biome(id: &str) -> String {
    let base = id.rsplit(':').next().unwrap_or(id);
    base.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::ALL;

    #[test]
    fn every_species_has_distinct_short_lines() {
        let mut g = vec![];
        for s in ALL {
            let a = greet(s, "Bob");
            let b = pet(s, "Bob");
            assert!(a.len() < 70 && b.len() < 70 && a.starts_with("BOB "), "{a} / {b}");
            assert_ne!(a, b);
            g.push(a);
        }
        g.sort();
        g.dedup();
        assert_eq!(g.len(), 9);
    }

    #[test]
    fn spark_line_matches_the_brief() {
        assert_eq!(greet(Species::Spark, "Spark"), "SPARK is excited to see you!");
    }

    #[test]
    fn biome_names_are_prettified() {
        assert_eq!(pretty_biome("minecraft:snowy_plains"), "Snowy Plains");
        assert_eq!(pretty_biome("modid:deep_dark"), "Deep Dark");
        assert_eq!(pretty_biome(""), "");
    }
}

pub const NAMES: [&str; 24] = [
    "Bubbles", "Pip", "Biscuit", "Nugget", "Pebble", "Waffles", "Comet", "Sprout", "Mochi", "Peaches", "Zippy", "Clover",
    "Maple", "Twinkle", "Noodle", "Button", "Pixel", "Sunny", "Ziggy", "Toast", "Mango", "Fizz", "Cinder", "Moss",
];

/// A friendly name suggestion; `n` cycles through them.
pub fn suggest_name(n: u32, s: Species) -> &'static str {
    let i = crate::progress::idx(s) as u32;
    NAMES[((n.wrapping_mul(7)).wrapping_add(i * 5) % NAMES.len() as u32) as usize]
}

#[cfg(test)]
mod name_tests {
    use super::*;

    #[test]
    fn suggestions_are_valid_names_and_cycle_through_many() {
        let mut seen = std::collections::BTreeSet::new();
        for n in 0..24 {
            let s = suggest_name(n, Species::Nova);
            assert_eq!(crate::progress::sanitize_name(s), s);
            seen.insert(s);
        }
        assert_eq!(seen.len(), 24);
    }
}
