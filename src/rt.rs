//! The runtime state machine: everything that happens each tick, with the game's data passed in
//! as plain values so it can be unit-tested without a game.

use crate::anim::Mode;
use crate::config::Cfg;
use crate::follow::{Brain, Follower};
use crate::messages;
use crate::progress::{Collection, MILESTONES};
use crate::species::{info, Species, Stage};

pub const TICK: f32 = 0.05;
pub const BIOME_XP: u32 = 25;
pub const BIOME_EVERY: u64 = 40;
pub const SAVE_EVERY: u32 = 600;
pub const PET_RANGE: f64 = 6.0;
const PET_COOLDOWN: u64 = 30;
const PET_XP_COOLDOWN: u64 = 200;

#[derive(Clone, Copy, Debug)]
pub struct PlayerState {
    pub pos: [f64; 3],
    pub yaw: f32,
    pub eye: [f64; 3],
    pub alive: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    Msg(String),
    Discovered(Species),
    LevelUp(Species, Stage),
}

pub struct Runtime {
    pub col: Collection,
    pub fol: Follower,
    pub brain: Brain,
    pub dim: String,
    pub visible: bool,
    /// Head turn toward the player: (yaw, pitch) in radians relative to the companion.
    pub look: (f32, f32),
    pub tick: u64,
    pub dirty: bool,
    pub since_save: u32,
    pub last_pos: Option<[f64; 3]>,
    pub player_pos: Option<[f64; 3]>,
    pub greeted: bool,
    walk_xp: f64,
    time_xp: f64,
    last_pet: u64,
    last_pet_xp: u64,
    trick_n: u32,
    // GUI state kept here so it survives the screen being rebuilt
    pub selected: Species,
    pub page: usize,
    pub detail: bool,
    pub reopen: bool,
    pub scroll: f32,
    pub loaded: bool,
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new(Collection::new())
    }
}

fn wrap_pi(a: f32) -> f32 {
    let mut a = a % std::f32::consts::TAU;
    if a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    if a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

impl Runtime {
    pub fn new(col: Collection) -> Self {
        let selected = col.equipped.unwrap_or(Species::Fluffy);
        Runtime {
            col,
            fol: Follower::default(),
            brain: Brain::default(),
            dim: String::new(),
            visible: false,
            look: (0.0, 0.0),
            tick: 0,
            dirty: false,
            since_save: 0,
            last_pos: None,
            player_pos: None,
            greeted: false,
            walk_xp: 0.0,
            time_xp: 0.0,
            last_pet: 0,
            last_pet_xp: 0,
            trick_n: 0,
            selected,
            page: 0,
            detail: false,
            reopen: false,
            scroll: 0.0,
            loaded: false,
        }
    }

    fn name(&self, s: Species) -> String {
        self.col.display_name(s)
    }

    fn award(&mut self, who: Species, xp: u32, ev: &mut Vec<Ev>) {
        if xp == 0 {
            return;
        }
        self.dirty = true;
        if let Some(st) = self.col.add_xp(who, xp) {
            ev.push(Ev::LevelUp(who, st));
            ev.push(Ev::Msg(messages::level_up(&self.name(who), st.name())));
            if self.col.equipped == Some(who) {
                self.brain.trigger(Mode::Celebrate);
            }
        }
    }

    fn settle(&mut self, ev: &mut Vec<Ev>) {
        for s in self.col.check_unlocks() {
            self.dirty = true;
            ev.push(Ev::Discovered(s));
        }
        for (i, who, up) in self.col.check_milestones() {
            self.dirty = true;
            ev.push(Ev::Msg(messages::milestone(MILESTONES[i].label, MILESTONES[i].xp)));
            if let Some(st) = up {
                ev.push(Ev::LevelUp(who, st));
                if self.col.equipped == Some(who) {
                    self.brain.trigger(Mode::Celebrate);
                }
            }
        }
        // a level-up may have unlocked Astral, and a new companion may complete the set
        for s in self.col.check_unlocks() {
            self.dirty = true;
            ev.push(Ev::Discovered(s));
        }
    }

    /// One client tick. `biome` is supplied only on sampling ticks.
    pub fn tick(&mut self, player: Option<&PlayerState>, dim: &str, biome: Option<&str>, cfg: &Cfg) -> Vec<Ev> {
        let mut ev = Vec::new();
        let Some(p) = player else {
            self.fol.placed = false;
            self.last_pos = None;
            self.player_pos = None;
            self.visible = false;
            self.greeted = false;
            return ev;
        };
        if !p.pos.iter().all(|v| v.is_finite()) {
            return ev;
        }
        self.tick += 1;
        self.player_pos = Some(p.pos);
        if self.dim != dim {
            self.dim = dim.to_string();
            self.fol.placed = false;
            self.last_pos = None;
        }
        if !p.alive {
            self.fol.placed = false;
            self.last_pos = None;
            self.visible = false;
            return ev;
        }

        // Exploration counts whether or not the companion is shown.
        if let Some(prev) = self.last_pos {
            let d = ((p.pos[0] - prev[0]).powi(2) + (p.pos[2] - prev[2]).powi(2)).sqrt();
            if d > 0.0 && d <= 2.0 {
                self.col.walked(d);
                self.walk_xp += d / 8.0;
            }
        }
        self.last_pos = Some(p.pos);

        let shown = cfg.enabled && self.col.equipped.is_some();
        self.visible = shown;
        if let (Some(sp), true) = (self.col.equipped, shown) {
            let tr = info(sp).traits;
            let hover = tr.hover * cfg.scale;
            if cfg.follow {
                self.fol.step(p.pos, p.yaw, cfg.distance, hover, TICK);
            } else {
                if !self.fol.placed {
                    self.fol.snap(p.pos, p.yaw, cfg.distance, hover);
                }
                self.fol.prev = self.fol.pos;
                self.fol.prev_yaw = self.fol.yaw;
                self.fol.speed = 0.0;
            }
            let moving = cfg.follow && self.fol.speed > 0.6;
            self.brain.update(TICK, moving, tr.sleep_after);
            // look at the player's eyes
            let dx = p.eye[0] - self.fol.pos[0];
            let dz = p.eye[2] - self.fol.pos[2];
            let hd = (dx * dx + dz * dz).sqrt() as f32;
            let want = (-dx).atan2(dz) as f32;
            let head_y = self.fol.pos[1] + 0.5 * cfg.scale as f64;
            let dy = (p.eye[1] - head_y) as f32;
            self.look = (-wrap_pi(want - self.fol.yaw), (-dy).atan2(hd.max(0.01)));
            if !self.greeted && self.fol.placed {
                self.greeted = true;
                if cfg.messages {
                    ev.push(Ev::Msg(messages::greet(sp, &self.name(sp))));
                }
                self.brain.trigger(Mode::Equip);
            }
            // time together and walking XP go to the companion
            self.col.equipped_secs += TICK as f64;
            self.time_xp += TICK as f64 / 20.0;
            let w = self.walk_xp.floor();
            let t = self.time_xp.floor();
            if w >= 1.0 || t >= 1.0 {
                self.walk_xp -= w;
                self.time_xp -= t;
                self.award(sp, (w + t) as u32, &mut ev);
            }
            self.dirty = true;
        }

        if let Some(b) = biome {
            if self.col.visit_biome(b) {
                self.dirty = true;
                if let Some(sp) = self.col.equipped {
                    if cfg.messages {
                        ev.push(Ev::Msg(messages::new_biome(&self.name(sp), b)));
                    }
                    self.award(sp, BIOME_XP, &mut ev);
                }
            }
        }
        self.settle(&mut ev);
        self.since_save = self.since_save.saturating_add(1);
        ev
    }

    /// True when a save should be written now (and clears the flag).
    pub fn take_save(&mut self, force: bool) -> bool {
        if self.dirty && (force || self.since_save >= SAVE_EVERY) {
            self.dirty = false;
            self.since_save = 0;
            return true;
        }
        false
    }

    pub fn equip(&mut self, s: Species) -> bool {
        if self.col.equip(s) {
            self.dirty = true;
            self.brain.trigger(Mode::Equip);
            self.selected = s;
            true
        } else {
            false
        }
    }

    pub fn unequip(&mut self) {
        if self.col.equipped.is_some() {
            self.col.unequip();
            self.dirty = true;
        }
    }

    /// Pet the equipped companion. `None` when there is none, or it is too far or on cooldown.
    pub fn pet(&mut self, cfg: &Cfg) -> Option<String> {
        let sp = self.col.equipped?;
        if !cfg.enabled || !self.visible || self.tick < self.last_pet + PET_COOLDOWN {
            return None;
        }
        let pp = self.player_pos?;
        let d = ((self.fol.pos[0] - pp[0]).powi(2) + (self.fol.pos[2] - pp[2]).powi(2)).sqrt();
        if d > PET_RANGE {
            return None;
        }
        self.last_pet = self.tick;
        self.brain.trigger(Mode::Pet);
        if self.tick >= self.last_pet_xp + PET_XP_COOLDOWN || self.last_pet_xp == 0 {
            self.last_pet_xp = self.tick.max(1);
            let mut ev = vec![];
            self.award(sp, 2, &mut ev);
            self.settle(&mut ev);
        }
        Some(messages::pet(sp, &self.name(sp)))
    }

    /// Make the equipped companion do one of its tricks.
    pub fn trick(&mut self) -> bool {
        if self.col.equipped.is_none() || !self.visible {
            return false;
        }
        self.trick_n = self.trick_n.wrapping_add(1);
        self.brain.trigger(if self.trick_n % 2 == 1 { Mode::Spin } else { Mode::Celebrate });
        true
    }

    pub fn rename(&mut self, s: Species, raw: &str) {
        if self.col.owned(s) {
            self.col.set_name(s, raw);
            self.dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pl(x: f64, z: f64) -> PlayerState {
        PlayerState { pos: [x, 64.0, z], yaw: 0.0, eye: [x, 65.6, z], alive: true }
    }

    fn cfg() -> Cfg {
        Cfg::default()
    }

    #[test]
    fn walking_counts_blocks_and_gives_xp() {
        let mut r = Runtime::default();
        let mut x = 0.0;
        for _ in 0..400 {
            x += 0.2;
            r.tick(Some(&pl(x, 0.0)), "overworld", None, &cfg());
        }
        assert!((r.col.blocks - 79.8).abs() < 0.5, "{}", r.col.blocks);
        assert!(r.col.entry(Species::Fluffy).xp >= 10);
    }

    #[test]
    fn teleports_do_not_count_as_walking() {
        let mut r = Runtime::default();
        r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        r.tick(Some(&pl(5000.0, 0.0)), "o", None, &cfg());
        assert!(r.col.blocks < 0.001);
        assert!(r.fol.pos[0] > 4990.0, "companion snapped along");
    }

    #[test]
    fn dimension_change_resnaps_companion() {
        let mut r = Runtime::default();
        r.tick(Some(&pl(0.0, 0.0)), "overworld", None, &cfg());
        r.tick(Some(&pl(8.0, 8.0)), "the_nether", None, &cfg());
        let d = ((r.fol.pos[0] - 8.0).powi(2) + (r.fol.pos[2] - 8.0).powi(2)).sqrt();
        assert!(d < 3.5 && r.fol.prev == r.fol.pos);
    }

    #[test]
    fn death_hides_and_respawn_snaps() {
        let mut r = Runtime::default();
        r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        let mut dead = pl(0.0, 0.0);
        dead.alive = false;
        r.tick(Some(&dead), "o", None, &cfg());
        assert!(!r.visible);
        r.tick(Some(&pl(300.0, 300.0)), "o", None, &cfg());
        assert!(r.visible && (r.fol.pos[0] - 300.0).abs() < 4.0);
    }

    #[test]
    fn leaving_the_world_resets_and_regreets() {
        let mut r = Runtime::default();
        let ev = r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        assert!(ev.iter().any(|e| matches!(e, Ev::Msg(m) if m.contains("FLUFFY"))));
        let ev = r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        assert!(!ev.iter().any(|e| matches!(e, Ev::Msg(_))));
        r.tick(None, "", None, &cfg());
        let ev = r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        assert!(ev.iter().any(|e| matches!(e, Ev::Msg(_))));
    }

    #[test]
    fn messages_can_be_disabled() {
        let mut r = Runtime::default();
        let mut c = cfg();
        c.messages = false;
        let ev = r.tick(Some(&pl(0.0, 0.0)), "o", Some("minecraft:plains"), &c);
        assert!(!ev.iter().any(|e| matches!(e, Ev::Msg(_))));
    }

    #[test]
    fn new_biome_gives_xp_once_and_can_unlock() {
        let mut r = Runtime::default();
        for b in ["minecraft:plains", "minecraft:forest", "minecraft:desert"] {
            let ev = r.tick(Some(&pl(0.0, 0.0)), "o", Some(b), &cfg());
            if b == "minecraft:desert" {
                assert!(ev.contains(&Ev::Discovered(Species::Mossy)));
            }
        }
        assert!(r.col.entry(Species::Fluffy).xp >= 75);
        let before = r.col.entry(Species::Fluffy).xp;
        r.tick(Some(&pl(0.0, 0.0)), "o", Some("minecraft:plains"), &cfg());
        assert!(r.col.entry(Species::Fluffy).xp <= before + 1);
    }

    #[test]
    fn level_up_events_and_celebration() {
        let mut r = Runtime::default();
        r.col.add_xp(Species::Fluffy, 249);
        let mut got = false;
        for i in 0..2000 {
            let ev = r.tick(Some(&pl(i as f64 * 0.2, 0.0)), "o", None, &cfg());
            if ev.contains(&Ev::LevelUp(Species::Fluffy, Stage::Growing)) {
                got = true;
                break;
            }
        }
        assert!(got);
        assert_eq!(r.brain.mode, Mode::Celebrate);
    }

    #[test]
    fn disabled_means_hidden_and_no_time_xp() {
        let mut r = Runtime::default();
        let mut c = cfg();
        c.enabled = false;
        for _ in 0..200 {
            r.tick(Some(&pl(0.0, 0.0)), "o", None, &c);
        }
        assert!(!r.visible);
        assert_eq!(r.col.equipped_secs, 0.0);
    }

    #[test]
    fn follow_toggle_keeps_the_companion_put() {
        let mut r = Runtime::default();
        let mut c = cfg();
        r.tick(Some(&pl(0.0, 0.0)), "o", None, &c);
        c.follow = false;
        let at = r.fol.pos;
        for i in 0..100 {
            r.tick(Some(&pl(i as f64 * 0.2, 0.0)), "o", None, &c);
        }
        assert_eq!(r.fol.pos, at);
        c.follow = true;
        for i in 0..200 {
            r.tick(Some(&pl(20.0 + i as f64 * 0.01, 0.0)), "o", None, &c);
        }
        assert!((r.fol.pos[0] - 20.0).abs() < 5.0, "caught up again: {:?}", r.fol.pos);
    }

    #[test]
    fn pet_needs_range_and_respects_cooldown() {
        let mut r = Runtime::default();
        for _ in 0..5 {
            r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        }
        for _ in 0..40 {
            r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        }
        let m = r.pet(&cfg());
        assert!(m.is_some());
        assert!(r.pet(&cfg()).is_none(), "cooldown");
        assert_eq!(r.brain.mode, Mode::Pet);
        // far away
        let mut f = Runtime::default();
        f.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        f.fol.pos = [30.0, 64.0, 0.0];
        for _ in 0..40 {
            f.tick(Some(&pl(0.0, 0.0)), "o", None, &Cfg { follow: false, ..cfg() });
        }
        assert!(f.pet(&cfg()).is_none());
    }

    #[test]
    fn equip_unequip_rename() {
        let mut r = Runtime::default();
        assert!(!r.equip(Species::Nova));
        r.col.entries[crate::progress::idx(Species::Spark)].owned = true;
        assert!(r.equip(Species::Spark));
        assert_eq!(r.col.equipped, Some(Species::Spark));
        r.rename(Species::Spark, "Zap");
        assert_eq!(r.col.display_name(Species::Spark), "Zap");
        r.rename(Species::Nova, "Nope");
        assert_eq!(r.col.display_name(Species::Nova), "Nova");
        r.unequip();
        assert!(r.col.equipped.is_none());
        r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        assert!(!r.visible);
        assert!(r.pet(&cfg()).is_none() && !r.trick());
    }

    #[test]
    fn save_flag_cadence() {
        let mut r = Runtime::default();
        r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        assert!(r.dirty && !r.take_save(false));
        assert!(r.take_save(true));
        assert!(!r.take_save(true), "nothing new to save");
        for _ in 0..SAVE_EVERY {
            r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        }
        assert!(r.take_save(false));
    }

    #[test]
    fn nan_player_is_ignored() {
        let mut r = Runtime::default();
        r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        let mut bad = pl(0.0, 0.0);
        bad.pos[0] = f64::NAN;
        r.tick(Some(&bad), "o", None, &cfg());
        assert!(r.fol.pos.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn walkers_animate_when_following() {
        let mut r = Runtime::default();
        r.col.entries[crate::progress::idx(Species::Spark)].owned = true;
        r.equip(Species::Spark);
        let mut x = 0.0;
        for _ in 0..100 {
            x += 0.22;
            r.tick(Some(&pl(x, 0.0)), "o", None, &cfg());
        }
        assert_eq!(r.brain.mode, Mode::Follow);
        for _ in 0..80 {
            r.tick(Some(&pl(x, 0.0)), "o", None, &cfg());
        }
        assert!(matches!(r.brain.mode, Mode::Idle | Mode::Equip | Mode::Celebrate));
    }

    #[test]
    fn looks_toward_the_player() {
        let mut r = Runtime::default();
        for _ in 0..100 {
            r.tick(Some(&pl(0.0, 0.0)), "o", None, &cfg());
        }
        assert!(r.look.0.is_finite() && r.look.1.is_finite());
        assert!(r.look.0.abs() < 1.6);
    }
}
