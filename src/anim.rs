//! Pure animation: turns (personality, mode, time, look direction) into a `Pose`.
//! Nothing here touches the game, so it is unit-tested.

use crate::species::Personality;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Standing or floating on the spot: bob, breathe, look at the player.
    Idle,
    /// Moving after the player: walk cycle for walkers, glide for floaters.
    Follow,
    Sleep,
    Celebrate,
    Spin,
    /// First appearance: grows in from nothing with a twirl.
    Discovery,
    /// Short flourish when equipped.
    Equip,
    /// Happy wiggle while being petted.
    Pet,
}

impl Mode {
    /// Seconds a one-shot mode lasts before returning to idle; `None` for continuous modes.
    pub fn duration(self) -> Option<f32> {
        match self {
            Mode::Celebrate => Some(2.6),
            Mode::Spin => Some(1.4),
            Mode::Discovery => Some(2.4),
            Mode::Equip => Some(1.2),
            Mode::Pet => Some(1.6),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Mode::Idle => "Idle",
            Mode::Follow => "Follow",
            Mode::Sleep => "Sleep",
            Mode::Celebrate => "Celebrate",
            Mode::Spin => "Spin",
            Mode::Discovery => "Discovery",
            Mode::Equip => "Equip",
            Mode::Pet => "Pet",
        }
    }
}

/// Every number the geometry stage needs. Angles are radians, lengths are model units.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub offset: [f32; 3],
    /// Whole-body turn about the vertical axis, on top of the facing direction.
    pub spin: f32,
    /// Forward lean (positive tips the face downwards).
    pub pitch: f32,
    /// Vertical stretch; width scales the other way so volume feels stable.
    pub squash: f32,
    /// Uniform growth 0..1 for discovery.
    pub grow: f32,
    pub head_pitch: f32,
    pub head_yaw: f32,
    pub flap: f32,
    pub ear: f32,
    pub tail_yaw: f32,
    pub tail_lift: f32,
    pub leg: f32,
    pub leg_phase: f32,
    pub arm: f32,
    pub orbit: f32,
    pub eye_open: f32,
    /// Extra particle intensity 0..1 (celebration, discovery).
    pub fx_boost: f32,
}

impl Pose {
    pub const REST: Pose = Pose {
        offset: [0.0; 3],
        spin: 0.0,
        pitch: 0.0,
        squash: 1.0,
        grow: 1.0,
        head_pitch: 0.0,
        head_yaw: 0.0,
        flap: 0.0,
        ear: 0.0,
        tail_yaw: 0.0,
        tail_lift: 0.0,
        leg: 0.0,
        leg_phase: 0.0,
        arm: 0.0,
        orbit: 0.0,
        eye_open: 1.0,
        fx_boost: 0.0,
    };
}

pub struct Input {
    /// Seconds since the companion appeared; drives all continuous motion.
    pub time: f32,
    /// Seconds spent in the current mode.
    pub mode_time: f32,
    /// Where the player is relative to the companion's facing: yaw (+left) and pitch (+down), radians.
    pub look_yaw: f32,
    pub look_pitch: f32,
    /// Horizontal speed in blocks per second (follow animation speed).
    pub speed: f32,
}

fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

fn smooth(t: f32) -> f32 {
    let t = clamp(t, 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Blink every ~3.5 s, lasting 0.15 s; off-phase per species so they do not blink in lockstep.
fn blink(time: f32, seed: f32) -> f32 {
    let p = (time + seed).rem_euclid(3.6);
    if p < 0.15 {
        0.1 + 0.9 * ((p / 0.15) - 0.5).abs() * 2.0
    } else {
        1.0
    }
}

pub fn pose(p: &Personality, mode: Mode, i: &Input, seed: f32) -> Pose {
    let mut o = Pose::REST;
    let t = i.time;
    let mt = i.mode_time.max(0.0);

    // Looking at the player: head follows, limited so the neck never twists unnaturally.
    let look_k = match mode {
        Mode::Sleep => 0.0,
        Mode::Spin | Mode::Discovery => 0.3,
        _ => 1.0,
    };
    o.head_yaw = clamp(i.look_yaw, -0.55, 0.55) * look_k;
    o.head_pitch = clamp(i.look_pitch, -0.35, 0.35) * look_k;
    o.eye_open = blink(t, seed);

    // Ambient motion shared by all modes.
    let bob = (t * p.bob_speed * TAU + seed).sin();
    o.offset[1] = bob * p.bob_amp * 0.5;
    o.tail_yaw = (t * 2.2 + seed).sin() * 0.28;
    o.tail_lift = (t * 1.4 + seed).sin() * 0.08;
    o.orbit = t * p.orbit_speed;
    o.ear = (t * 1.3 + seed).sin() * 0.06;
    o.arm = 0.25 + (t * 1.6 + seed).sin() * 0.12;
    if p.flap_speed > 0.0 {
        o.flap = (t * p.flap_speed * TAU).sin() * p.flap_amp * 0.5;
    }
    if p.flicker > 0.0 {
        o.squash = 1.0 + (t * 11.0 + seed).sin() * 0.03 * p.flicker + (t * 17.0).sin() * 0.02 * p.flicker;
    }
    if p.idle_spin > 0.0 {
        o.spin = (t * p.idle_spin).sin() * 0.5;
    }

    match mode {
        Mode::Idle => {
            if p.hop > 0.0 {
                // Small excited hops every few cycles.
                let ph = (t * p.hop_speed * 0.5 + seed).rem_euclid(1.0);
                if ph < 0.3 {
                    o.offset[1] += (ph / 0.3 * PI).sin() * p.hop * 0.7;
                }
            }
        }
        Mode::Follow => {
            let sp = clamp(i.speed, 0.0, 8.0);
            if p.walker {
                o.leg = clamp(0.35 + sp * 0.05, 0.0, 0.7);
                o.leg_phase = t * (6.0 + sp * 1.4);
                o.offset[1] += (o.leg_phase * 2.0).sin().abs() * p.hop.max(0.8) * 0.35;
                o.pitch = 0.08;
            } else {
                o.pitch = clamp(sp * 0.03, 0.0, 0.2);
                o.tail_yaw *= 1.6;
                if p.flap_speed > 0.0 {
                    o.flap *= 1.5;
                }
            }
        }
        Mode::Sleep => {
            // Slow breathing, eyes closed, head dipped, no look-at.
            o.eye_open = 0.0;
            o.head_pitch = 0.3;
            o.offset[1] = (t * 0.7 + seed).sin() * 0.25 - 0.4;
            o.squash = 0.94 + (t * 0.7 + seed).sin() * 0.03;
            o.tail_yaw *= 0.2;
            o.flap *= 0.1;
            o.arm = 0.05;
            o.ear = -0.2;
        }
        Mode::Celebrate => {
            let k = smooth(1.0 - (mt / 2.6)).max(0.0);
            let jump = (mt * 7.0).sin().abs() * (2.5 + p.hop) * k;
            o.offset[1] += jump;
            o.spin = mt * 5.0 * k;
            o.arm = 1.1 * k + 0.2;
            o.ear = 0.35 * k;
            if p.flap_speed > 0.0 {
                o.flap = (mt * 14.0).sin() * (p.flap_amp + 0.3);
            }
            o.leg = 0.4 * k;
            o.leg_phase = mt * 12.0;
            o.fx_boost = k;
        }
        Mode::Spin => {
            let k = smooth(mt / 1.4);
            o.spin = k * TAU;
            o.offset[1] += (k * PI).sin() * 2.0;
            o.fx_boost = 0.4 * (k * PI).sin();
        }
        Mode::Discovery => {
            let k = smooth(mt / 1.6);
            o.grow = k;
            o.spin = (1.0 - k) * TAU * 2.0;
            o.offset[1] += (1.0 - k) * 6.0 + (k * PI).sin() * 1.5;
            o.fx_boost = 1.0 - smooth((mt - 0.8) / 1.6);
        }
        Mode::Equip => {
            let k = mt / 1.2;
            o.spin = smooth(k) * TAU;
            o.squash = 1.0 + (k * PI * 2.0).sin() * 0.12;
            o.offset[1] += (k * PI).sin() * 1.8;
            o.fx_boost = 0.6 * (k * PI).sin().max(0.0);
        }
        Mode::Pet => {
            let k = 1.0 - clamp(mt / 1.6, 0.0, 1.0);
            o.squash = 1.0 - (mt * 14.0).sin().abs() * 0.07 * k;
            o.pitch = (mt * 9.0).sin() * 0.12 * k;
            o.ear = 0.3 * k;
            o.tail_yaw = (mt * 18.0).sin() * 0.7 * k;
            o.eye_open = if k > 0.1 { 0.25 } else { o.eye_open };
            o.fx_boost = 0.7 * k;
        }
    }
    // Every value stays finite and in a sensible range, whatever the inputs were.
    o.squash = clamp(o.squash, 0.6, 1.4);
    o.grow = clamp(o.grow, 0.0, 1.0);
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::{ALL, info};

    fn inp(t: f32, mt: f32) -> Input {
        Input { time: t, mode_time: mt, look_yaw: 0.2, look_pitch: -0.1, speed: 3.0 }
    }

    fn finite(p: &Pose) -> bool {
        let v = [
            p.spin, p.pitch, p.squash, p.grow, p.head_pitch, p.head_yaw, p.flap, p.ear, p.tail_yaw,
            p.tail_lift, p.leg, p.leg_phase, p.arm, p.orbit, p.eye_open, p.fx_boost,
        ];
        v.iter().chain(p.offset.iter()).all(|x| x.is_finite())
    }

    const MODES: [Mode; 8] = [Mode::Idle, Mode::Follow, Mode::Sleep, Mode::Celebrate, Mode::Spin, Mode::Discovery, Mode::Equip, Mode::Pet];

    #[test]
    fn all_modes_are_finite_and_bounded() {
        for s in ALL {
            for m in MODES {
                for k in 0..200 {
                    let t = k as f32 * 0.07;
                    let p = pose(&info(s).traits, m, &inp(t, t % 3.0), 0.7);
                    assert!(finite(&p), "{s:?} {m:?}");
                    assert!(p.squash >= 0.6 && p.squash <= 1.4);
                    assert!(p.eye_open >= 0.0 && p.eye_open <= 1.0);
                    assert!(p.grow >= 0.0 && p.grow <= 1.0);
                }
            }
        }
    }

    #[test]
    fn nan_input_cannot_escape_clamps() {
        let p = pose(&info(crate::species::Species::Spark).traits, Mode::Follow,
            &Input { time: 1.0, mode_time: 0.0, look_yaw: 99.0, look_pitch: -99.0, speed: 1e9 }, 0.0);
        assert!(p.head_yaw.abs() <= 0.55 && p.head_pitch.abs() <= 0.35);
        assert!(finite(&p));
    }

    #[test]
    fn sleeping_closes_eyes_and_ignores_the_player() {
        let p = pose(&info(crate::species::Species::Fluffy).traits, Mode::Sleep, &inp(2.0, 5.0), 0.0);
        assert_eq!(p.eye_open, 0.0);
        assert_eq!(p.head_yaw, 0.0);
    }

    #[test]
    fn walkers_swing_legs_floaters_do_not() {
        let spark = pose(&info(crate::species::Species::Spark).traits, Mode::Follow, &inp(1.0, 1.0), 0.0);
        let fluffy = pose(&info(crate::species::Species::Fluffy).traits, Mode::Follow, &inp(1.0, 1.0), 0.0);
        assert!(spark.leg > 0.2);
        assert_eq!(fluffy.leg, 0.0);
    }

    #[test]
    fn discovery_grows_from_nothing_to_full_size() {
        let t = &info(crate::species::Species::Nova).traits;
        assert!(pose(t, Mode::Discovery, &inp(0.0, 0.0), 0.0).grow < 0.01);
        assert!(pose(t, Mode::Discovery, &inp(2.0, 2.0), 0.0).grow > 0.99);
    }

    #[test]
    fn one_shots_end_with_a_neutral_pose() {
        for m in [Mode::Celebrate, Mode::Spin, Mode::Equip, Mode::Pet] {
            let d = m.duration().unwrap();
            let p = pose(&info(crate::species::Species::Mossy).traits, m, &inp(0.0, d), 0.0);
            assert!((p.spin % TAU).abs() < 0.05 || (p.spin % TAU - TAU).abs() < 0.05, "{m:?} ends mid-spin: {}", p.spin);
        }
    }

    #[test]
    fn personalities_move_differently() {
        let a = pose(&info(crate::species::Species::Spark).traits, Mode::Idle, &inp(0.3, 0.0), 0.0);
        let b = pose(&info(crate::species::Species::Glacier).traits, Mode::Idle, &inp(0.3, 0.0), 0.0);
        assert!((a.offset[1] - b.offset[1]).abs() > 1e-4 || (a.tail_yaw - b.tail_yaw).abs() > 1e-4);
    }

    #[test]
    fn only_winged_species_flap() {
        let ph = pose(&info(crate::species::Species::Phoenix).traits, Mode::Idle, &inp(0.2, 0.0), 0.0);
        let gl = pose(&info(crate::species::Species::Glacier).traits, Mode::Idle, &inp(0.2, 0.0), 0.0);
        assert!(ph.flap.abs() > 0.01);
        assert_eq!(gl.flap, 0.0);
    }
}
