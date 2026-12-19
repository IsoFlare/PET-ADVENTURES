//! The nine companions as plain data. No game types, so `cargo test` can run it.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Species {
    Fluffy,
    Spark,
    Mossy,
    Ember,
    Glacier,
    Shadow,
    Nova,
    Astral,
    Phoenix,
}

pub const ALL: [Species; 9] = [
    Species::Fluffy,
    Species::Spark,
    Species::Mossy,
    Species::Ember,
    Species::Glacier,
    Species::Shadow,
    Species::Nova,
    Species::Astral,
    Species::Phoenix,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub fn name(self) -> &'static str {
        match self {
            Rarity::Common => "COMMON",
            Rarity::Rare => "RARE",
            Rarity::Epic => "EPIC",
            Rarity::Legendary => "LEGENDARY",
        }
    }
    /// Opaque 0xAARRGGBB identity colour: grey, blue, purple, gold.
    pub fn color(self) -> u32 {
        match self {
            Rarity::Common => 0xFFC8CCD2,
            Rarity::Rare => 0xFF4F9CF0,
            Rarity::Epic => 0xFFB06CF2,
            Rarity::Legendary => 0xFFFFC53D,
        }
    }
    /// How long the unlock toast stays up, in ticks: rarer takes longer.
    pub fn toast_ticks(self) -> u32 {
        match self {
            Rarity::Common => 80,
            Rarity::Rare => 100,
            Rarity::Epic => 130,
            Rarity::Legendary => 170,
        }
    }
}

/// Cosmetic growth stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stage {
    Baby,
    Growing,
    BestFriend,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::Baby => "Baby",
            Stage::Growing => "Growing",
            Stage::BestFriend => "Best Friend",
        }
    }
    pub fn level(self) -> u8 {
        match self {
            Stage::Baby => 1,
            Stage::Growing => 2,
            Stage::BestFriend => 3,
        }
    }
}

/// Experience needed for each stage.
pub const XP_GROWING: u32 = 250;
pub const XP_BEST_FRIEND: u32 = 1000;

pub fn stage_for_xp(xp: u32) -> Stage {
    if xp >= XP_BEST_FRIEND {
        Stage::BestFriend
    } else if xp >= XP_GROWING {
        Stage::Growing
    } else {
        Stage::Baby
    }
}

/// `(xp into the current stage, xp the stage needs)`; the last stage reports a full bar.
pub fn stage_progress(xp: u32) -> (u32, u32) {
    match stage_for_xp(xp) {
        Stage::Baby => (xp, XP_GROWING),
        Stage::Growing => (xp - XP_GROWING, XP_BEST_FRIEND - XP_GROWING),
        Stage::BestFriend => (1, 1),
    }
}

/// How a species moves and behaves. All animation numbers live here, so each companion has its
/// own animation personality.
#[derive(Clone, Copy, Debug)]
pub struct Personality {
    /// Bobbing height in model units and speed in cycles per second.
    pub bob_amp: f32,
    pub bob_speed: f32,
    /// Hop height in model units while moving or idle; 0 = never hops.
    pub hop: f32,
    pub hop_speed: f32,
    /// Seconds of standing still before it falls asleep; 0 = never sleeps on its own.
    pub sleep_after: f32,
    /// Wing flap speed (cycles per second) and angle (radians); 0 = no wings.
    pub flap_speed: f32,
    pub flap_amp: f32,
    /// Slow idle spin of the whole body in radians per second; 0 = none.
    pub idle_spin: f32,
    /// How fast the orbiting parts turn, radians per second.
    pub orbit_speed: f32,
    /// Flame / flicker strength 0..1 (squash flicker).
    pub flicker: f32,
    /// How high above the ground it hovers, in blocks.
    pub hover: f32,
    /// Whether it walks on legs (true) or floats (false) while following.
    pub walker: bool,
}

pub struct Info {
    pub name: &'static str,
    pub title: &'static str,
    pub rarity: Rarity,
    pub personality: &'static str,
    pub description: &'static str,
    pub unlock: &'static str,
    pub traits: Personality,
}

pub fn info(s: Species) -> &'static Info {
    &INFOS[s as usize]
}

pub fn from_name(name: &str) -> Option<Species> {
    ALL.iter().copied().find(|s| info(*s).name.eq_ignore_ascii_case(name))
}

const fn p(
    bob_amp: f32,
    bob_speed: f32,
    hop: f32,
    hop_speed: f32,
    sleep_after: f32,
    flap_speed: f32,
    flap_amp: f32,
    idle_spin: f32,
    orbit_speed: f32,
    flicker: f32,
    hover: f32,
    walker: bool,
) -> Personality {
    Personality { bob_amp, bob_speed, hop, hop_speed, sleep_after, flap_speed, flap_amp, idle_spin, orbit_speed, flicker, hover, walker }
}

static INFOS: [Info; 9] = [
    Info {
        name: "Fluffy",
        title: "The Cloud Spirit",
        rarity: Rarity::Common,
        personality: "Sleepy, gentle, peaceful",
        description: "A tiny living cloud that drifts a hand's width above the ground. It dozes off whenever you stand still.",
        unlock: "Starter companion",
        traits: p(1.2, 0.45, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.45, false),
    },
    Info {
        name: "Spark",
        title: "The Electric Sprite",
        rarity: Rarity::Common,
        personality: "Energetic, curious, playful",
        description: "A bundle of static with lightning ears and a zig-zag tail. It cannot stand still and hops at every excuse.",
        unlock: "Walk 500 blocks",
        traits: p(0.4, 1.8, 3.2, 1.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true),
    },
    Info {
        name: "Mossy",
        title: "The Forest Spirit",
        rarity: Rarity::Common,
        personality: "Friendly, gentle, connected to nature",
        description: "A small woodland spirit grown over with moss, branch antlers, flowers and vines. It hums while you explore.",
        unlock: "Discover 3 different biomes",
        traits: p(0.5, 0.8, 0.8, 0.5, 40.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true),
    },
    Info {
        name: "Ember",
        title: "The Fire Elemental",
        rarity: Rarity::Rare,
        personality: "Brave, adventurous, confident",
        description: "A living flame with a curled tail and a cheeky grin. Small embers drift up wherever it goes.",
        unlock: "Visit a Nether biome",
        traits: p(0.8, 1.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.6, 0.3, false),
    },
    Info {
        name: "Glacier",
        title: "The Ice Guardian",
        rarity: Rarity::Rare,
        personality: "Calm, elegant, intelligent",
        description: "A guardian grown from ice crystals, with a little crown of frost. It moves slowly and never hurries.",
        unlock: "Visit a snowy or icy biome",
        traits: p(0.6, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.2, false),
    },
    Info {
        name: "Shadow",
        title: "The Phantom",
        rarity: Rarity::Rare,
        personality: "Sneaky, mysterious, mischievous",
        description: "A friendly little phantom that sneaks around behind you and peeks out to see if you noticed.",
        unlock: "Enter a cave biome (lush caves, dripstone caves or the deep dark)",
        traits: p(1.6, 0.7, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.55, false),
    },
    Info {
        name: "Nova",
        title: "The Cosmic Companion",
        rarity: Rarity::Epic,
        personality: "Intelligent, mysterious, magical",
        description: "A small traveller from space, circled by a glowing ring and a handful of tiny stars.",
        unlock: "Discover 15 different biomes",
        traits: p(1.0, 0.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.4, 0.0, 0.6, false),
    },
    Info {
        name: "Astral",
        title: "The Celestial Dragon",
        rarity: Rarity::Legendary,
        personality: "Loyal, wise, legendary",
        description: "A miniature dragon with starry scales, crystal horns and a star at the end of its tail. It turns slowly as it glides.",
        unlock: "Raise any companion to Best Friend",
        traits: p(0.9, 0.55, 0.0, 0.0, 0.0, 0.55, 0.45, 0.35, 0.0, 0.0, 0.45, false),
    },
    Info {
        name: "Phoenix",
        title: "The Flame Bird",
        rarity: Rarity::Legendary,
        personality: "Cheerful, courageous, energetic",
        description: "A tiny firebird with flame-tipped wings and a long flowing tail. It flaps close beside you.",
        unlock: "Collect the other eight companions",
        traits: p(0.9, 1.0, 0.0, 0.0, 0.0, 1.5, 0.7, 0.0, 0.0, 0.25, 0.75, false),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_species_in_order() {
        assert_eq!(ALL.len(), 9);
        for (i, s) in ALL.iter().enumerate() {
            assert_eq!(*s as usize, i);
            assert!(!info(*s).name.is_empty());
        }
    }

    #[test]
    fn names_unique_and_lookup_works() {
        let mut names: Vec<_> = ALL.iter().map(|s| info(*s).name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 9);
        assert_eq!(from_name("spark"), Some(Species::Spark));
        assert_eq!(from_name("nope"), None);
    }

    #[test]
    fn rarities_match_the_design() {
        use Rarity::*;
        let want = [Common, Common, Common, Rare, Rare, Rare, Epic, Legendary, Legendary];
        for (s, r) in ALL.iter().zip(want) {
            assert_eq!(info(*s).rarity, r, "{:?}", s);
        }
    }

    #[test]
    fn stages() {
        assert_eq!(stage_for_xp(0), Stage::Baby);
        assert_eq!(stage_for_xp(XP_GROWING - 1), Stage::Baby);
        assert_eq!(stage_for_xp(XP_GROWING), Stage::Growing);
        assert_eq!(stage_for_xp(XP_BEST_FRIEND), Stage::BestFriend);
        assert_eq!(stage_progress(100), (100, XP_GROWING));
        assert_eq!(stage_progress(XP_GROWING + 10), (10, XP_BEST_FRIEND - XP_GROWING));
        assert_eq!(stage_progress(u32::MAX), (1, 1));
    }

    #[test]
    fn personalities_are_distinct() {
        // Each companion has its own animation numbers; no two are identical.
        for a in 0..9 {
            for b in (a + 1)..9 {
                let (x, y) = (info(ALL[a]).traits, info(ALL[b]).traits);
                let same = x.bob_amp == y.bob_amp && x.bob_speed == y.bob_speed && x.hop == y.hop
                    && x.flap_speed == y.flap_speed && x.orbit_speed == y.orbit_speed && x.hover == y.hover;
                assert!(!same, "{:?} and {:?}", ALL[a], ALL[b]);
            }
        }
    }
}
