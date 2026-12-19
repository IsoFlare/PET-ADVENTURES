//! The player-facing settings as plain data, plus the presets. The game side (lib.rs) maps each
//! field to a Sunrise setting; everything about their meaning lives here so it can be tested.

pub const QUALITY: [&str; 3] = ["Low", "Medium", "High"];
pub const BASE_SCALE: f32 = 0.05;
pub const DIST_MIN: f32 = 1.5;
pub const DIST_MAX: f32 = 5.0;
pub const SCALE_MIN: f32 = 0.5;
pub const SCALE_MAX: f32 = 2.0;
/// Beyond this many blocks from the camera the companion is not drawn at all.
pub const DRAW_DISTANCE: f64 = 64.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cfg {
    pub enabled: bool,
    pub follow: bool,
    pub particles: bool,
    pub quality: usize,
    pub distance: f32,
    pub scale: f32,
    pub hud: bool,
    pub perf: bool,
    pub messages: bool,
    pub nametag: bool,
}

impl Default for Cfg {
    fn default() -> Self {
        Cfg { enabled: true, follow: true, particles: true, quality: 1, distance: 2.5, scale: 1.0, hud: true, perf: false, messages: true, nametag: true }
    }
}

impl Cfg {
    pub fn sanitized(mut self) -> Self {
        self.quality = self.quality.min(QUALITY.len() - 1);
        self.distance = if self.distance.is_finite() { self.distance.clamp(DIST_MIN, DIST_MAX) } else { 2.5 };
        self.scale = if self.scale.is_finite() { self.scale.clamp(SCALE_MIN, SCALE_MAX) } else { 1.0 };
        self
    }

    /// Particle cubes drawn per companion. Performance mode caps it at 3.
    pub fn particle_count(&self) -> usize {
        if !self.particles {
            return 0;
        }
        let n = [4, 8, 14][self.quality.min(2)];
        if self.perf { n.min(3) } else { n }
    }

    /// Blocks per model unit.
    pub fn world_scale(&self) -> f32 {
        BASE_SCALE * self.scale
    }

    /// GUI preview resolution in pixels: smaller in performance mode.
    pub fn preview_px(&self) -> usize {
        if self.perf { 36 } else { 56 }
    }
}

pub struct Preset {
    pub name: &'static str,
    pub blurb: &'static str,
    pub cfg: Cfg,
}

pub fn presets() -> [Preset; 4] {
    let d = Cfg::default();
    [
        Preset { name: "Cozy", blurb: "The default: follows you closely with a gentle sparkle.", cfg: d },
        Preset {
            name: "Showcase",
            blurb: "Bigger companion, high quality effects and a wider follow distance. For screenshots.",
            cfg: Cfg { quality: 2, scale: 1.4, distance: 3.5, ..d },
        },
        Preset {
            name: "Performance",
            blurb: "Low quality, three particles at most and no name tag. Easy on weak phones.",
            cfg: Cfg { quality: 0, perf: true, nametag: false, ..d },
        },
        Preset {
            name: "Minimal",
            blurb: "No particles, no HUD badge, no chat-style messages. Just the companion.",
            cfg: Cfg { particles: false, hud: false, messages: false, quality: 0, perf: true, nametag: false, ..d },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_inside_their_own_limits() {
        let d = Cfg::default();
        assert_eq!(d, d.sanitized());
    }

    #[test]
    fn presets_are_valid_and_different() {
        let p = presets();
        for x in &p {
            assert_eq!(x.cfg, x.cfg.sanitized(), "{}", x.name);
            assert!(!x.name.is_empty() && !x.blurb.is_empty());
        }
        for a in 0..4 {
            for b in (a + 1)..4 {
                assert_ne!(p[a].cfg, p[b].cfg);
            }
        }
    }

    #[test]
    fn particle_counts_follow_quality_and_performance_mode() {
        let mut c = Cfg::default();
        assert_eq!(c.particle_count(), 8);
        c.quality = 2;
        assert_eq!(c.particle_count(), 14);
        c.perf = true;
        assert_eq!(c.particle_count(), 3);
        c.quality = 0;
        assert_eq!(c.particle_count(), 3);
        c.particles = false;
        assert_eq!(c.particle_count(), 0);
    }

    #[test]
    fn sanitizing_rejects_garbage() {
        let c = Cfg { quality: 99, distance: f32::NAN, scale: 40.0, ..Cfg::default() }.sanitized();
        assert_eq!(c.quality, 2);
        assert_eq!(c.distance, 2.5);
        assert_eq!(c.scale, SCALE_MAX);
    }

    #[test]
    fn scale_setting_scales_the_world_size() {
        let mut c = Cfg::default();
        let a = c.world_scale();
        c.scale = 2.0;
        assert!((c.world_scale() / a - 2.0).abs() < 1e-6);
    }
}

// ---------------------------------------------------------------- settings as UI rows

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Enabled,
    Follow,
    Particles,
    Quality,
    Distance,
    Scale,
    Hud,
    Perf,
    Messages,
    NameTag,
}

pub const SETS: [Set; 10] = [
    Set::Enabled,
    Set::Follow,
    Set::Particles,
    Set::Quality,
    Set::Distance,
    Set::Scale,
    Set::Hud,
    Set::Perf,
    Set::Messages,
    Set::NameTag,
];

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Toggle,
    Choice(&'static [&'static str]),
    Range { min: f32, max: f32, step: f32 },
}

impl Set {
    pub fn label(self) -> &'static str {
        match self {
            Set::Enabled => "Enable companions",
            Set::Follow => "Follow player",
            Set::Particles => "Particles",
            Set::Quality => "Animation quality",
            Set::Distance => "Follow distance",
            Set::Scale => "Companion scale",
            Set::Hud => "HUD badge",
            Set::Perf => "Performance mode",
            Set::Messages => "Notifications",
            Set::NameTag => "Name tag",
        }
    }
    pub fn tip(self) -> &'static str {
        match self {
            Set::Enabled => "Show your equipped companion in the world.",
            Set::Follow => "Off: it stays where it is until you turn this back on.",
            Set::Particles => "Little sparkles around your companion.",
            Set::Quality => "How many particles are drawn.",
            Set::Distance => "Blocks between you and your companion.",
            Set::Scale => "Size of the companion in the world.",
            Set::Hud => "Name, level and XP bar on screen.",
            Set::Perf => "At most 3 particles and smaller previews.",
            Set::Messages => "Messages like \"SPARK is excited to see you!\".",
            Set::NameTag => "Floating name above your companion.",
        }
    }
    pub fn kind(self) -> Kind {
        match self {
            Set::Quality => Kind::Choice(&QUALITY),
            Set::Distance => Kind::Range { min: DIST_MIN, max: DIST_MAX, step: 0.5 },
            Set::Scale => Kind::Range { min: SCALE_MIN, max: SCALE_MAX, step: 0.1 },
            _ => Kind::Toggle,
        }
    }
    pub fn get(self, c: &Cfg) -> f32 {
        let b = |v: bool| if v { 1.0 } else { 0.0 };
        match self {
            Set::Enabled => b(c.enabled),
            Set::Follow => b(c.follow),
            Set::Particles => b(c.particles),
            Set::Quality => c.quality as f32,
            Set::Distance => c.distance,
            Set::Scale => c.scale,
            Set::Hud => b(c.hud),
            Set::Perf => b(c.perf),
            Set::Messages => b(c.messages),
            Set::NameTag => b(c.nametag),
        }
    }
    pub fn apply(self, c: &mut Cfg, v: f32) {
        let on = v >= 0.5;
        match self {
            Set::Enabled => c.enabled = on,
            Set::Follow => c.follow = on,
            Set::Particles => c.particles = on,
            Set::Quality => c.quality = v.max(0.0) as usize,
            Set::Distance => c.distance = v,
            Set::Scale => c.scale = v,
            Set::Hud => c.hud = on,
            Set::Perf => c.perf = on,
            Set::Messages => c.messages = on,
            Set::NameTag => c.nametag = on,
        }
        *c = c.sanitized();
    }
    pub fn show(self, c: &Cfg) -> String {
        let v = self.get(c);
        match self.kind() {
            Kind::Toggle => if v >= 0.5 { "ON" } else { "OFF" }.to_string(),
            Kind::Choice(o) => o[(v as usize).min(o.len() - 1)].to_string(),
            Kind::Range { .. } => if matches!(self, Set::Scale) { format!("{:.1}x", v) } else { format!("{:.1}", v) },
        }
    }
}

/// Snap `v` to the step grid and clamp it.
pub fn snap(v: f32, min: f32, max: f32, step: f32) -> f32 {
    let n = ((v - min) / step).round();
    (min + n * step).clamp(min, max)
}

#[cfg(test)]
mod set_tests {
    use super::*;

    #[test]
    fn every_row_round_trips_through_the_config() {
        for s in SETS {
            let mut c = Cfg::default();
            let before = s.get(&c);
            match s.kind() {
                Kind::Toggle => {
                    s.apply(&mut c, 1.0 - before);
                    assert_eq!(s.get(&c), 1.0 - before, "{s:?}");
                }
                Kind::Choice(o) => {
                    s.apply(&mut c, (o.len() - 1) as f32);
                    assert_eq!(s.get(&c), (o.len() - 1) as f32);
                }
                Kind::Range { min, max, .. } => {
                    s.apply(&mut c, max);
                    assert_eq!(s.get(&c), max);
                    s.apply(&mut c, min);
                    assert_eq!(s.get(&c), min);
                    s.apply(&mut c, max * 10.0);
                    assert_eq!(s.get(&c), max, "clamped");
                }
            }
            assert!(!s.label().is_empty() && !s.tip().is_empty() && !s.show(&c).is_empty());
        }
    }

    #[test]
    fn each_setting_changes_something_in_the_config() {
        let base = Cfg::default();
        for s in SETS {
            let mut c = base;
            match s.kind() {
                Kind::Toggle => s.apply(&mut c, 1.0 - s.get(&base)),
                Kind::Choice(_) => s.apply(&mut c, 2.0),
                Kind::Range { max, .. } => s.apply(&mut c, max),
            }
            assert_ne!(c, base, "{s:?} does nothing");
        }
    }

    #[test]
    fn snap_works() {
        assert_eq!(snap(2.74, 1.5, 5.0, 0.5), 2.5);
        assert_eq!(snap(9.0, 1.5, 5.0, 0.5), 5.0);
        assert_eq!(snap(-3.0, 1.5, 5.0, 0.5), 1.5);
        assert!((snap(1.04, 0.5, 2.0, 0.1) - 1.0).abs() < 1e-5);
    }
}
