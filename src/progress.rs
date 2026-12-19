//! Collection, XP, unlocks, milestones. Pure data and rules, no game types.

use crate::species::{stage_for_xp, Species, Stage, ALL};
use std::collections::BTreeSet;

pub const MAX_NAME: usize = 16;
pub const MAX_XP: u32 = 10_000_000;
pub const MAX_BIOMES: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub owned: bool,
    pub xp: u32,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct Collection {
    pub entries: [Entry; 9],
    pub equipped: Option<Species>,
    pub biomes: BTreeSet<String>,
    pub blocks: f64,
    pub equipped_secs: f64,
    pub claimed: u32,
}

pub fn idx(s: Species) -> usize {
    ALL.iter().position(|x| *x == s).unwrap_or(0)
}

/// Letters, digits, spaces and `- _ '` only, at most 16 chars, no edge spaces.
pub fn sanitize_name(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '\''))
        .take(MAX_NAME)
        .collect();
    cleaned.trim().to_string()
}

pub fn is_nether_biome(b: &str) -> bool {
    ["nether_wastes", "crimson_forest", "warped_forest", "soul_sand_valley", "basalt_deltas"].iter().any(|k| b.contains(k))
}
pub fn is_snowy_biome(b: &str) -> bool {
    ["snowy", "frozen", "ice_spikes", "grove", "jagged"].iter().any(|k| b.contains(k))
}
pub fn is_cave_biome(b: &str) -> bool {
    ["lush_caves", "dripstone_caves", "deep_dark"].iter().any(|k| b.contains(k))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Blocks,
    Biomes,
    Minutes,
}

pub struct Milestone {
    pub label: &'static str,
    pub stat: Stat,
    pub goal: u32,
    pub xp: u32,
}

pub const MILESTONES: [Milestone; 9] = [
    Milestone { label: "Walk 100 blocks", stat: Stat::Blocks, goal: 100, xp: 20 },
    Milestone { label: "Walk 1,000 blocks", stat: Stat::Blocks, goal: 1000, xp: 60 },
    Milestone { label: "Walk 5,000 blocks", stat: Stat::Blocks, goal: 5000, xp: 150 },
    Milestone { label: "Discover 5 biomes", stat: Stat::Biomes, goal: 5, xp: 50 },
    Milestone { label: "Discover 10 biomes", stat: Stat::Biomes, goal: 10, xp: 100 },
    Milestone { label: "Discover 20 biomes", stat: Stat::Biomes, goal: 20, xp: 200 },
    Milestone { label: "Adventure together for 10 minutes", stat: Stat::Minutes, goal: 10, xp: 30 },
    Milestone { label: "Adventure together for 1 hour", stat: Stat::Minutes, goal: 60, xp: 100 },
    Milestone { label: "Adventure together for 5 hours", stat: Stat::Minutes, goal: 300, xp: 300 },
];

impl Default for Collection {
    fn default() -> Self {
        Self::new()
    }
}

impl Collection {
    pub fn new() -> Self {
        let mut entries: [Entry; 9] = std::array::from_fn(|_| Entry { owned: false, xp: 0, name: String::new() });
        entries[idx(Species::Fluffy)].owned = true;
        Collection { entries, equipped: Some(Species::Fluffy), biomes: BTreeSet::new(), blocks: 0.0, equipped_secs: 0.0, claimed: 0 }
    }

    pub fn entry(&self, s: Species) -> &Entry {
        &self.entries[idx(s)]
    }
    pub fn owned(&self, s: Species) -> bool {
        self.entry(s).owned
    }
    pub fn owned_count(&self) -> usize {
        self.entries.iter().filter(|e| e.owned).count()
    }
    pub fn stage(&self, s: Species) -> Stage {
        stage_for_xp(self.entry(s).xp)
    }
    pub fn display_name(&self, s: Species) -> String {
        let n = &self.entry(s).name;
        if n.is_empty() { crate::species::info(s).name.to_string() } else { n.clone() }
    }
    pub fn set_name(&mut self, s: Species, raw: &str) {
        self.entries[idx(s)].name = sanitize_name(raw);
    }

    /// Equip an owned companion; refuses unowned ones. Returns whether it changed.
    pub fn equip(&mut self, s: Species) -> bool {
        if !self.owned(s) || self.equipped == Some(s) {
            return false;
        }
        self.equipped = Some(s);
        true
    }
    pub fn unequip(&mut self) {
        self.equipped = None;
    }

    /// Returns the new stage if the companion levelled up.
    pub fn add_xp(&mut self, s: Species, amount: u32) -> Option<Stage> {
        let e = &mut self.entries[idx(s)];
        if !e.owned {
            return None;
        }
        let before = stage_for_xp(e.xp);
        e.xp = e.xp.saturating_add(amount).min(MAX_XP);
        let after = stage_for_xp(e.xp);
        (after > before).then_some(after)
    }

    pub fn walked(&mut self, blocks: f64) {
        if blocks.is_finite() && blocks > 0.0 {
            self.blocks += blocks;
        }
    }

    /// Records a biome; true when it is new.
    pub fn visit_biome(&mut self, id: &str) -> bool {
        let id = id.trim();
        if id.is_empty() || id.len() > 96 || self.biomes.len() >= MAX_BIOMES {
            return false;
        }
        self.biomes.insert(id.to_string())
    }

    pub fn stat(&self, s: Stat) -> u32 {
        match s {
            Stat::Blocks => self.blocks.min(u32::MAX as f64) as u32,
            Stat::Biomes => self.biomes.len() as u32,
            Stat::Minutes => (self.equipped_secs / 60.0).min(u32::MAX as f64) as u32,
        }
    }

    /// Current progress toward a companion's unlock as (have, need). Starter and owned: (1, 1).
    pub fn unlock_progress(&self, s: Species) -> (u32, u32) {
        if self.owned(s) {
            return (1, 1);
        }
        let any = |f: fn(&str) -> bool| u32::from(self.biomes.iter().any(|b| f(b)));
        match s {
            Species::Fluffy => (1, 1),
            Species::Spark => (self.stat(Stat::Blocks).min(500), 500),
            Species::Mossy => ((self.biomes.len() as u32).min(3), 3),
            Species::Ember => (any(is_nether_biome), 1),
            Species::Glacier => (any(is_snowy_biome), 1),
            Species::Shadow => (any(is_cave_biome), 1),
            Species::Nova => ((self.biomes.len() as u32).min(15), 15),
            Species::Astral => (u32::from(ALL.iter().any(|x| self.owned(*x) && self.stage(*x) == Stage::BestFriend)), 1),
            Species::Phoenix => (ALL.iter().filter(|x| **x != Species::Phoenix && self.owned(**x)).count() as u32, 8),
        }
    }

    /// Unlocks everything whose requirement is met, in species order, repeating until stable
    /// (so collecting the last companion can immediately reveal Phoenix). Returns the new ones.
    pub fn check_unlocks(&mut self) -> Vec<Species> {
        let mut got = vec![];
        loop {
            let mut changed = false;
            for s in ALL {
                if !self.owned(s) {
                    let (a, b) = self.unlock_progress(s);
                    if a >= b {
                        self.entries[idx(s)].owned = true;
                        got.push(s);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        got
    }

    /// Claims finished milestones; their XP goes to the equipped companion (or the first owned
    /// one). Returns (milestone index, companion that got the XP, level-up if any).
    pub fn check_milestones(&mut self) -> Vec<(usize, Species, Option<Stage>)> {
        let mut done = vec![];
        for (i, m) in MILESTONES.iter().enumerate() {
            if self.claimed & (1 << i) == 0 && self.stat(m.stat) >= m.goal {
                self.claimed |= 1 << i;
                let who = self.equipped.or_else(|| ALL.iter().copied().find(|s| self.owned(*s)));
                if let Some(w) = who {
                    let up = self.add_xp(w, m.xp);
                    done.push((i, w, up));
                }
            }
        }
        done
    }

    /// Makes loaded data safe: starter owned, equipped must be owned, numbers sane.
    pub fn repair(&mut self) {
        self.entries[idx(Species::Fluffy)].owned = true;
        if let Some(e) = self.equipped {
            if !self.owned(e) {
                self.equipped = None;
            }
        }
        for e in &mut self.entries {
            e.xp = e.xp.min(MAX_XP);
            e.name = sanitize_name(&e.name);
            if !e.owned {
                e.xp = 0;
            }
        }
        if !self.blocks.is_finite() || self.blocks < 0.0 {
            self.blocks = 0.0;
        }
        if !self.equipped_secs.is_finite() || self.equipped_secs < 0.0 {
            self.equipped_secs = 0.0;
        }
        self.claimed &= (1u32 << MILESTONES.len()) - 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_is_owned_and_equipped() {
        let c = Collection::new();
        assert!(c.owned(Species::Fluffy) && c.equipped == Some(Species::Fluffy));
        assert_eq!(c.owned_count(), 1);
    }

    #[test]
    fn walking_unlocks_spark() {
        let mut c = Collection::new();
        c.walked(499.0);
        assert!(c.check_unlocks().is_empty());
        c.walked(2.0);
        assert_eq!(c.check_unlocks(), vec![Species::Spark]);
        assert!(c.check_unlocks().is_empty(), "no double unlock");
    }

    #[test]
    fn biome_unlocks() {
        let mut c = Collection::new();
        for b in ["minecraft:plains", "minecraft:forest", "minecraft:desert"] {
            assert!(c.visit_biome(b));
        }
        assert!(!c.visit_biome("minecraft:plains"));
        assert!(c.check_unlocks().contains(&Species::Mossy));
        c.visit_biome("minecraft:nether_wastes");
        c.visit_biome("minecraft:snowy_plains");
        c.visit_biome("minecraft:lush_caves");
        let u = c.check_unlocks();
        assert!(u.contains(&Species::Ember) && u.contains(&Species::Glacier) && u.contains(&Species::Shadow));
    }

    #[test]
    fn levelling_and_astral() {
        let mut c = Collection::new();
        assert_eq!(c.add_xp(Species::Fluffy, 249), None);
        assert_eq!(c.add_xp(Species::Fluffy, 1), Some(Stage::Growing));
        assert_eq!(c.add_xp(Species::Fluffy, 750), Some(Stage::BestFriend));
        assert_eq!(c.add_xp(Species::Fluffy, 5), None);
        assert!(c.check_unlocks().contains(&Species::Astral));
    }

    #[test]
    fn unowned_gain_no_xp() {
        let mut c = Collection::new();
        assert_eq!(c.add_xp(Species::Nova, 5000), None);
        assert_eq!(c.entry(Species::Nova).xp, 0);
    }

    #[test]
    fn collecting_all_eight_reveals_phoenix() {
        let mut c = Collection::new();
        for s in ALL {
            if s != Species::Phoenix {
                c.entries[idx(s)].owned = true;
            }
        }
        assert_eq!(c.check_unlocks(), vec![Species::Phoenix]);
        assert_eq!(c.owned_count(), 9);
    }

    #[test]
    fn chain_unlock_in_one_call() {
        let mut c = Collection::new();
        c.walked(600.0);
        for k in 0..16 {
            c.visit_biome(&format!("minecraft:b{k}"));
        }
        c.visit_biome("minecraft:nether_wastes");
        c.visit_biome("minecraft:frozen_ocean");
        c.visit_biome("minecraft:deep_dark");
        c.add_xp(Species::Fluffy, 2000);
        let u = c.check_unlocks();
        assert_eq!(c.owned_count(), 9, "{u:?}");
    }

    #[test]
    fn equip_rules() {
        let mut c = Collection::new();
        assert!(!c.equip(Species::Nova));
        assert!(!c.equip(Species::Fluffy), "already equipped");
        c.unequip();
        assert!(c.equip(Species::Fluffy));
    }

    #[test]
    fn milestones_award_xp_once() {
        let mut c = Collection::new();
        c.walked(150.0);
        let d = c.check_milestones();
        assert_eq!(d.len(), 1);
        assert_eq!(c.entry(Species::Fluffy).xp, 20);
        assert!(c.check_milestones().is_empty());
    }

    #[test]
    fn names_are_sanitized() {
        assert_eq!(sanitize_name("  Sir Fluff;\nrm -rf=,,  "), "Sir Fluffrm -rf");
        assert_eq!(sanitize_name("abcdefghijklmnopqrstuvwxyz").len(), 16);
        assert_eq!(sanitize_name("<>;"), "");
        let mut c = Collection::new();
        c.set_name(Species::Fluffy, "");
        assert_eq!(c.display_name(Species::Fluffy), "Fluffy");
        c.set_name(Species::Fluffy, "Cloudy");
        assert_eq!(c.display_name(Species::Fluffy), "Cloudy");
    }

    #[test]
    fn repair_fixes_bad_data() {
        let mut c = Collection::new();
        c.equipped = Some(Species::Phoenix);
        c.blocks = f64::NAN;
        c.entries[idx(Species::Nova)].xp = 99;
        c.claimed = u32::MAX;
        c.repair();
        assert_eq!(c.equipped, None);
        assert_eq!(c.blocks, 0.0);
        assert_eq!(c.entry(Species::Nova).xp, 0);
        assert!(c.claimed < 1 << 9);
    }

    #[test]
    fn unlock_progress_reports_numbers() {
        let mut c = Collection::new();
        c.walked(250.0);
        assert_eq!(c.unlock_progress(Species::Spark), (250, 500));
        assert_eq!(c.unlock_progress(Species::Phoenix), (1, 8));
        assert_eq!(c.unlock_progress(Species::Fluffy), (1, 1));
    }
}
