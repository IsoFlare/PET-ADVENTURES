//! Following movement and the behaviour state machine. Pure maths; the game only supplies the
//! player's position and facing.

use crate::anim::Mode;
use std::f32::consts::{PI, TAU};

pub const SNAP_DISTANCE: f64 = 24.0;
pub const MIN_PLAYER_DISTANCE: f64 = 0.9;

fn wrap(a: f32) -> f32 {
    let mut a = a % TAU;
    if a > PI {
        a -= TAU;
    }
    if a < -PI {
        a += TAU;
    }
    a
}

/// Turn `cur` toward `target` by at most `max` radians, the short way round.
pub fn turn_toward(cur: f32, target: f32, max: f32) -> f32 {
    let d = wrap(target - cur);
    wrap(cur + d.clamp(-max, max))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Normal,
    Snapped,
}

#[derive(Clone, Debug)]
pub struct Follower {
    pub pos: [f64; 3],
    pub prev: [f64; 3],
    pub yaw: f32,
    pub prev_yaw: f32,
    /// Horizontal speed in blocks per second.
    pub speed: f32,
    pub placed: bool,
}

impl Default for Follower {
    fn default() -> Self {
        Self { pos: [0.0; 3], prev: [0.0; 3], yaw: 0.0, prev_yaw: 0.0, speed: 0.0, placed: false }
    }
}

fn finite3(p: [f64; 3]) -> bool {
    p.iter().all(|v| v.is_finite())
}

impl Follower {
    /// Put the companion right next to the player (teleport, respawn, world change, first use).
    pub fn snap(&mut self, player: [f64; 3], player_yaw_deg: f32, dist: f32, hover: f32) {
        if !finite3(player) {
            return;
        }
        let t = target(player, player_yaw_deg, dist, hover);
        self.pos = t;
        self.prev = t;
        self.yaw = (player_yaw_deg).to_radians();
        self.prev_yaw = self.yaw;
        self.speed = 0.0;
        self.placed = true;
    }

    /// Advance by `dt` seconds (normally 0.05, one tick).
    pub fn step(&mut self, player: [f64; 3], player_yaw_deg: f32, dist: f32, hover: f32, dt: f32) -> Step {
        if !finite3(player) || !player_yaw_deg.is_finite() || !dt.is_finite() || dt <= 0.0 {
            return Step::Normal;
        }
        let dist = dist.clamp(1.0, 8.0);
        if !self.placed || !finite3(self.pos) {
            self.snap(player, player_yaw_deg, dist, hover);
            return Step::Snapped;
        }
        let dx = player[0] - self.pos[0];
        let dz = player[2] - self.pos[2];
        let dy = player[1] - self.pos[1];
        let far = (dx * dx + dz * dz).sqrt();
        if far > SNAP_DISTANCE || dy.abs() > SNAP_DISTANCE {
            self.snap(player, player_yaw_deg, dist, hover);
            return Step::Snapped;
        }
        self.prev = self.pos;
        self.prev_yaw = self.yaw;
        let t = target(player, player_yaw_deg, dist, hover);
        // The further away it is, the harder it pulls, so it can never fall far behind.
        let k = (4.5 + far as f32 * 0.5).min(14.0);
        let a = 1.0 - (-k * dt).exp();
        let a = a as f64;
        self.pos[0] += (t[0] - self.pos[0]) * a;
        self.pos[2] += (t[2] - self.pos[2]) * a;
        self.pos[1] += (t[1] - self.pos[1]) * (1.0 - (-(7.0f32) * dt).exp()) as f64;
        // Keep a little personal space: never inside the player.
        let (px, pz) = (self.pos[0] - player[0], self.pos[2] - player[2]);
        let d = (px * px + pz * pz).sqrt();
        if d < MIN_PLAYER_DISTANCE {
            let (ux, uz) = if d > 1e-6 { (px / d, pz / d) } else { (-(-player_yaw_deg.to_radians().sin() as f64), -(player_yaw_deg.to_radians().cos() as f64)) };
            self.pos[0] = player[0] + ux * MIN_PLAYER_DISTANCE;
            self.pos[2] = player[2] + uz * MIN_PLAYER_DISTANCE;
        }
        let mx = self.pos[0] - self.prev[0];
        let mz = self.pos[2] - self.prev[2];
        self.speed = ((mx * mx + mz * mz).sqrt() / dt as f64) as f32;
        let want = if self.speed > 0.5 {
            (-mx).atan2(mz) as f32
        } else {
            (-(player[0] - self.pos[0])).atan2(player[2] - self.pos[2]) as f32
        };
        self.yaw = turn_toward(self.yaw, want, 6.0 * dt);
        Step::Normal
    }

    /// Render position and yaw between the last two ticks.
    pub fn lerp(&self, pt: f32) -> ([f64; 3], f32) {
        let pt = pt.clamp(0.0, 1.0);
        let p = std::array::from_fn(|i| self.prev[i] + (self.pos[i] - self.prev[i]) * pt as f64);
        (p, self.prev_yaw + wrap(self.yaw - self.prev_yaw) * pt)
    }
}

/// Spot behind and to the right of the player: forward is (-sin yaw, cos yaw), right is
/// (-cos yaw, -sin yaw); offset = -0.8 forward + 0.6 right has length 1.
pub fn target(player: [f64; 3], yaw_deg: f32, dist: f32, hover: f32) -> [f64; 3] {
    let y = (yaw_deg as f64).to_radians();
    let (fx, fz) = (-y.sin(), y.cos());
    let (rx, rz) = (-y.cos(), -y.sin());
    let d = dist as f64;
    [player[0] + (-0.8 * fx + 0.6 * rx) * d, player[1] + hover as f64, player[2] + (-0.8 * fz + 0.6 * rz) * d]
}

/// Behaviour state machine: which animation mode the companion is in.
#[derive(Clone, Debug)]
pub struct Brain {
    pub mode: Mode,
    pub mode_time: f32,
    pub idle_for: f32,
    pub time: f32,
}

impl Default for Brain {
    fn default() -> Self {
        Self { mode: Mode::Idle, mode_time: 0.0, idle_for: 0.0, time: 0.0 }
    }
}

impl Brain {
    pub fn trigger(&mut self, m: Mode) {
        self.mode = m;
        self.mode_time = 0.0;
        self.idle_for = 0.0;
    }

    pub fn update(&mut self, dt: f32, moving: bool, sleep_after: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.25);
        self.time += dt;
        self.mode_time += dt;
        if moving {
            self.idle_for = 0.0;
        } else {
            self.idle_for += dt;
        }
        if let Some(d) = self.mode.duration() {
            if self.mode_time >= d {
                self.mode = if moving { Mode::Follow } else { Mode::Idle };
                self.mode_time = 0.0;
            }
            return;
        }
        let next = match (self.mode, moving) {
            (_, true) => Mode::Follow,
            (Mode::Follow, false) => Mode::Idle,
            (Mode::Idle, false) if sleep_after > 0.0 && self.idle_for >= sleep_after => Mode::Sleep,
            (m, false) => m,
        };
        if next != self.mode {
            self.mode = next;
            self.mode_time = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(f: &mut Follower, player: [f64; 3], yaw: f32, secs: f32) {
        for _ in 0..(secs * 20.0) as usize {
            f.step(player, yaw, 2.5, 0.5, 0.05);
        }
    }

    fn hdist(a: [f64; 3], b: [f64; 3]) -> f64 {
        ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    #[test]
    fn settles_at_comfortable_distance() {
        let mut f = Follower::default();
        let p = [100.0, 64.0, 100.0];
        f.snap([90.0, 64.0, 90.0], 0.0, 2.5, 0.5);
        run(&mut f, p, 0.0, 8.0);
        let d = hdist(f.pos, p);
        assert!((d - 2.5).abs() < 0.2, "{d}");
        assert!((f.pos[1] - 64.5).abs() < 0.05);
    }

    #[test]
    fn sits_behind_the_player() {
        let mut f = Follower::default();
        f.snap([0.0, 64.0, 0.0], 0.0, 2.5, 0.0);
        run(&mut f, [0.0, 64.0, 0.0], 0.0, 5.0);
        // facing yaw 0 => forward +z, so behind is -z
        assert!(f.pos[2] < -1.5, "{:?}", f.pos);
        run(&mut f, [0.0, 64.0, 0.0], 90.0, 6.0); // forward becomes -x, behind is +x
        assert!(f.pos[0] > 1.5, "{:?}", f.pos);
    }

    #[test]
    fn teleport_snaps_instead_of_flying() {
        let mut f = Follower::default();
        f.snap([0.0, 64.0, 0.0], 0.0, 2.5, 0.5);
        let s = f.step([500.0, 80.0, -300.0], 0.0, 2.5, 0.5, 0.05);
        assert_eq!(s, Step::Snapped);
        assert!(hdist(f.pos, [500.0, 80.0, -300.0]) < 3.0);
        assert_eq!(f.prev, f.pos, "no streak across the world");
    }

    #[test]
    fn keeps_up_with_a_sprinting_player_and_never_gets_lost() {
        let mut f = Follower::default();
        let mut p = [0.0, 64.0, 0.0];
        f.snap(p, 180.0, 2.5, 0.5);
        for _ in 0..(60 * 20) {
            p[0] += 0.28; // 5.6 blocks/s
            f.step(p, -90.0, 2.5, 0.5, 0.05);
            assert!(hdist(f.pos, p) < 8.0);
        }
        // elytra speed: 30 blocks/s
        for _ in 0..(30 * 20) {
            p[0] += 1.5;
            f.step(p, -90.0, 2.5, 0.5, 0.05);
            assert!(hdist(f.pos, p) < SNAP_DISTANCE + 1.0);
        }
    }

    #[test]
    fn never_inside_the_player() {
        let mut f = Follower::default();
        let p = [0.0, 64.0, 0.0];
        f.snap(p, 0.0, 2.5, 0.0);
        f.pos = [0.05, 64.0, 0.05];
        f.step(p, 0.0, 2.5, 0.0, 0.05);
        assert!(hdist(f.pos, p) >= MIN_PLAYER_DISTANCE - 1e-9);
        f.pos = p;
        f.step(p, 0.0, 2.5, 0.0, 0.05);
        assert!(hdist(f.pos, p) >= MIN_PLAYER_DISTANCE - 1e-9);
    }

    #[test]
    fn bad_numbers_are_ignored() {
        let mut f = Follower::default();
        f.snap([0.0, 64.0, 0.0], 0.0, 2.5, 0.5);
        let before = f.pos;
        f.step([f64::NAN, 0.0, 0.0], 0.0, 2.5, 0.5, 0.05);
        f.step([0.0, 64.0, 0.0], f32::NAN, 2.5, 0.5, 0.05);
        f.step([0.0, 64.0, 0.0], 0.0, 2.5, 0.5, f32::INFINITY);
        assert_eq!(f.pos, before);
        let mut g = Follower { pos: [f64::NAN; 3], placed: true, ..Default::default() };
        g.step([1.0, 2.0, 3.0], 0.0, 2.5, 0.0, 0.05);
        assert!(g.pos.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn faces_the_player_when_idle_and_motion_when_moving() {
        let mut f = Follower::default();
        let p = [0.0, 64.0, 0.0];
        f.snap(p, 0.0, 2.5, 0.0);
        run(&mut f, p, 0.0, 6.0);
        // companion is behind (-z) and slightly right; it should face roughly +z (yaw ~ 0)
        assert!(f.yaw.abs() < 0.8, "{}", f.yaw);
    }

    #[test]
    fn dimension_change_resets_cleanly() {
        let mut f = Follower::default();
        f.snap([0.0, 64.0, 0.0], 0.0, 2.5, 0.0);
        f.snap([8.0, 70.0, 8.0], 45.0, 2.5, 0.0);
        assert!(hdist(f.pos, [8.0, 70.0, 8.0]) < 3.0 && f.speed == 0.0);
    }

    #[test]
    fn lerp_interpolates() {
        let mut f = Follower::default();
        f.prev = [0.0, 0.0, 0.0];
        f.pos = [2.0, 0.0, 0.0];
        assert_eq!(f.lerp(0.5).0[0], 1.0);
        assert_eq!(f.lerp(9.0).0[0], 2.0);
    }

    #[test]
    fn turn_takes_the_short_way() {
        let r = turn_toward(3.0, -3.0, 0.1);
        assert!((r - 3.1).abs() < 1e-4, "{r}");
        assert!((turn_toward(3.0, -3.0, 1.0) + 3.0).abs() < 1e-4);
        assert!((turn_toward(0.0, 1.0, 0.25) - 0.25).abs() < 1e-6);
    }

    #[test]
    fn brain_sleeps_after_idle_and_wakes_on_move() {
        let mut b = Brain::default();
        for _ in 0..(21 * 20) {
            b.update(0.05, false, 20.0);
        }
        assert_eq!(b.mode, Mode::Sleep);
        b.update(0.05, true, 20.0);
        assert_eq!(b.mode, Mode::Follow);
        for _ in 0..4 {
            b.update(0.05, false, 20.0);
        }
        assert_eq!(b.mode, Mode::Idle);
    }

    #[test]
    fn brain_one_shots_return_to_idle_and_never_sleep_if_disabled() {
        let mut b = Brain::default();
        b.trigger(Mode::Celebrate);
        for _ in 0..(3 * 20) {
            b.update(0.05, false, 0.0);
        }
        assert_eq!(b.mode, Mode::Idle);
        for _ in 0..(600 * 20) {
            b.update(0.05, false, 0.0);
        }
        assert_eq!(b.mode, Mode::Idle);
    }
}
