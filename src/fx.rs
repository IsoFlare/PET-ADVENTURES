//! Stateless particle effects. Every particle is a tiny glowing cube whose position is a pure
//! function of time, so there is nothing to allocate, update or leak.

use crate::models::{fx_box, Part};
use crate::species::Species;

#[derive(Clone, Copy)]
enum Motion {
    Rise,
    Fall,
    Twinkle,
    Jitter,
}

struct Style {
    motion: Motion,
    colors: [u32; 3],
    /// Spawn radius around the body, model units.
    radius: f32,
    base_y: f32,
    span: f32,
    size: f32,
    speed: f32,
}

fn style(s: Species) -> Style {
    let st = |motion, colors, radius, base_y, span, size, speed| Style { motion, colors, radius, base_y, span, size, speed };
    match s {
        Species::Fluffy => st(Motion::Fall, [0xFFFFFF, 0xDCEBFA, 0xBFDFF8], 5.5, 11.0, 11.0, 1.4, 0.18),
        Species::Spark => st(Motion::Jitter, [0xFFF05A, 0x4FD8F0, 0xFFFFFF], 7.0, 6.0, 8.0, 1.0, 1.9),
        Species::Mossy => st(Motion::Fall, [0x7BC043, 0x4FA84F, 0xF28CB1], 6.0, 17.0, 16.0, 1.2, 0.22),
        Species::Ember => st(Motion::Rise, [0xFFB224, 0xFF7A1A, 0xFFE45C], 4.0, 8.0, 14.0, 1.0, 0.5),
        Species::Glacier => st(Motion::Fall, [0xFFFFFF, 0xD6F2FF, 0x9AD8F5], 6.5, 15.0, 14.0, 1.1, 0.2),
        Species::Shadow => st(Motion::Rise, [0x7A4CC8, 0x4A2A7A, 0xB45CFF], 5.5, 1.0, 12.0, 1.8, 0.3),
        Species::Nova => st(Motion::Twinkle, [0xFFE45C, 0x9AF0FF, 0xFFFFFF], 11.0, 4.0, 12.0, 1.0, 0.9),
        Species::Astral => st(Motion::Twinkle, [0x5CE1FF, 0xC5D0E8, 0xFFFFFF], 10.0, 3.0, 10.0, 1.0, 0.7),
        Species::Phoenix => st(Motion::Rise, [0xFFD84D, 0xFF8A1A, 0xFFB224], 7.0, 4.0, 16.0, 1.1, 0.6),
    }
}

fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

fn unit(h: u32) -> f32 {
    (h & 0xFFFF) as f32 / 65535.0
}

pub const MAX_FX: usize = 28;

/// Append `count` particles (scaled up by `boost` 0..1) for species `s` at time `t`.
pub fn particles(s: Species, t: f32, count: usize, boost: f32, out: &mut Vec<Part>) {
    if count == 0 {
        return;
    }
    let n = ((count as f32) * (1.0 + boost.clamp(0.0, 1.0) * 1.5)) as usize;
    let n = n.min(MAX_FX);
    let sy = style(s);
    for i in 0..n {
        let h = hash(i as u32 * 7919 + 13);
        let seed = unit(h);
        let ph = (t * sy.speed + seed + i as f32 / n as f32).rem_euclid(1.0);
        let ang = unit(h >> 8) * std::f32::consts::TAU;
        let rad = sy.radius * (0.55 + 0.45 * unit(h >> 4));
        let (mut x, mut z) = (ang.cos() * rad, ang.sin() * rad);
        let y;
        let mut fade = (ph * std::f32::consts::PI).sin();
        match sy.motion {
            Motion::Rise => {
                y = sy.base_y + ph * sy.span;
                x *= 1.0 - ph * 0.5;
                z *= 1.0 - ph * 0.5;
                x += (t * 2.0 + seed * 6.0).sin() * 0.6;
            }
            Motion::Fall => {
                y = sy.base_y + sy.span * (1.0 - ph) - sy.span * 0.5;
                x += (t * 1.3 + seed * 9.0).sin() * 1.2;
                z += (t * 1.1 + seed * 5.0).cos() * 1.2;
            }
            Motion::Twinkle => {
                y = sy.base_y + unit(h >> 12) * sy.span;
                fade = (ph * std::f32::consts::TAU).sin().abs();
            }
            Motion::Jitter => {
                let tick = (t * sy.speed * 4.0 + seed * 10.0).floor();
                let hh = hash(i as u32 * 31 + tick as u32);
                x = (unit(hh) - 0.5) * 2.0 * sy.radius;
                z = (unit(hh >> 8) - 0.5) * 2.0 * sy.radius;
                y = sy.base_y + unit(hh >> 4) * sy.span;
                fade = if ph < 0.5 { 1.0 } else { 0.0 };
            }
        }
        if fade < 0.05 {
            continue;
        }
        let alpha = (fade.clamp(0.0, 1.0) * 215.0) as u32;
        let rgb = sy.colors[i % 3];
        let sz = sy.size * (0.7 + 0.6 * unit(h >> 2));
        out.push(fx_box([x - sz / 2.0, y, z - sz / 2.0], [sz, sz, sz], (alpha << 24) | rgb));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::ALL;

    #[test]
    fn zero_count_is_empty() {
        let mut v = vec![];
        particles(Species::Ember, 1.0, 0, 1.0, &mut v);
        assert!(v.is_empty());
    }

    #[test]
    fn count_is_capped_even_with_boost() {
        for s in ALL {
            let mut v = vec![];
            particles(s, 3.3, 100, 1.0, &mut v);
            assert!(v.len() <= MAX_FX, "{s:?}");
        }
    }

    #[test]
    fn deterministic_and_finite() {
        for s in ALL {
            let (mut a, mut b) = (vec![], vec![]);
            particles(s, 12.5, 12, 0.5, &mut a);
            particles(s, 12.5, 12, 0.5, &mut b);
            assert_eq!(a.len(), b.len());
            assert!(!a.is_empty(), "{s:?} produced nothing");
            for (p, q) in a.iter().zip(&b) {
                assert_eq!(p.min, q.min);
                assert!(p.min.iter().all(|v| v.is_finite()) && p.color >> 24 > 0);
            }
        }
    }

    #[test]
    fn particles_move_over_time() {
        let (mut a, mut b) = (vec![], vec![]);
        particles(Species::Phoenix, 1.0, 8, 0.0, &mut a);
        particles(Species::Phoenix, 1.4, 8, 0.0, &mut b);
        assert!(a.iter().zip(&b).any(|(p, q)| p.min != q.min));
    }
}
