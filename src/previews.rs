//! Cached pixel-run previews of the companions, shared by the menu and the discovery toast.

use crate::anim::{pose, Input, Mode};
use crate::fx;
use crate::models::model;
use crate::raster::{render, runs, Run};
use crate::species::{info, Species, Stage};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub const BG: u32 = 0xFF0E1015;

type Key = (Species, Stage, usize);
static CACHE: OnceLock<Mutex<HashMap<Key, Arc<Vec<Run>>>>> = OnceLock::new();

/// A still preview at a pleasant three-quarter angle; computed once per (species, stage, size).
pub fn still(s: Species, st: Stage, px: usize) -> Arc<Vec<Run>> {
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut g = cache.lock().unwrap_or_else(|e| e.into_inner());
    if g.len() > 128 {
        g.clear();
    }
    g.entry((s, st, px))
        .or_insert_with(|| {
            let m = model(s, st);
            let img = render(&m, &crate::anim::Pose::REST, 28.0, px, px, &[]);
            Arc::new(runs(&img, BG))
        })
        .clone()
}

/// One animated frame: the companion doing `mode`, `t` seconds after the preview started.
pub fn frame(s: Species, st: Stage, mode: Mode, t: f32, px: usize, fx_count: usize) -> Vec<Run> {
    let m = model(s, st);
    let tr = info(s).traits;
    let mt = match mode.duration() {
        Some(d) => t % (d + 0.8),
        None => t,
    }
    .min(mode.duration().unwrap_or(f32::MAX));
    let inp = Input { time: t, mode_time: mt, look_yaw: 0.0, look_pitch: 0.0, speed: 2.0 };
    let pz = pose(&tr, mode, &inp, 0.3);
    let mut extra = Vec::new();
    fx::particles(s, t, fx_count, pz.fx_boost, &mut extra);
    let view = 20.0 + 35.0 * (t * 0.5).sin();
    let img = render(&m, &pz, view, px, px, &extra);
    runs(&img, BG)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::ALL;

    #[test]
    fn still_is_cached_and_nonempty() {
        for s in ALL {
            let a = still(s, Stage::Baby, 40);
            let b = still(s, Stage::Baby, 40);
            assert!(Arc::ptr_eq(&a, &b));
            assert!(a.len() > 20, "{s:?}");
        }
    }

    #[test]
    fn frames_animate_and_stay_in_bounds() {
        let a = frame(Species::Phoenix, Stage::Growing, Mode::Idle, 0.0, 56, 8);
        let b = frame(Species::Phoenix, Stage::Growing, Mode::Idle, 0.4, 56, 8);
        assert_ne!(a, b);
        for m in [Mode::Idle, Mode::Follow, Mode::Sleep, Mode::Celebrate, Mode::Spin, Mode::Discovery, Mode::Equip, Mode::Pet] {
            for k in 0..30 {
                let r = frame(Species::Nova, Stage::BestFriend, m, k as f32 * 0.13, 40, 6);
                assert!(r.iter().all(|x| (x.x as usize + x.len as usize) <= 40 && (x.y as usize) < 40));
            }
        }
    }

    #[test]
    fn frame_cost_is_small() {
        let t = std::time::Instant::now();
        for k in 0..50 {
            let _ = frame(Species::Astral, Stage::BestFriend, Mode::Celebrate, k as f32 * 0.05, 56, 14);
        }
        let per = t.elapsed().as_secs_f64() * 1000.0 / 50.0;
        eprintln!("preview frame: {per:.2} ms (debug build)");
        assert!(per < 40.0, "{per}");
    }
}
