//! Tiny software rasteriser used for the in-game GUI previews and the preview images.
//! It draws the very same posed models the world renderer draws, then reduces them to
//! horizontal colour runs so the GUI can paint them with plain rectangle fills.

use crate::anim::Pose;
use crate::geom::{build, Placement, Quad, Scratch};
use crate::models::{Model, Part};

pub struct Image {
    pub w: usize,
    pub h: usize,
    /// Straight-alpha ARGB; 0 = empty.
    pub px: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub x: u16,
    pub y: u16,
    pub len: u16,
    pub color: u32,
}

impl Image {
    pub fn new(w: usize, h: usize) -> Self {
        Image { w, h, px: vec![0; w * h] }
    }
    #[allow(dead_code)]
    pub fn covered(&self) -> usize {
        self.px.iter().filter(|p| *p >> 24 != 0).count()
    }
}

fn blend(dst: u32, src: u32) -> u32 {
    let sa = (src >> 24) as f32 / 255.0;
    if sa >= 0.999 {
        return src;
    }
    let da = (dst >> 24) as f32 / 255.0;
    let oa = sa + da * (1.0 - sa);
    if oa <= 0.0 {
        return 0;
    }
    let ch = |s: u32| {
        let sc = ((src >> s) & 0xFF) as f32;
        let dc = ((dst >> s) & 0xFF) as f32;
        ((sc * sa + dc * da * (1.0 - sa)) / oa).round().clamp(0.0, 255.0) as u32
    };
    (((oa * 255.0).round() as u32) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn tri(img: &mut Image, p: [[f32; 2]; 3], color: u32) {
    let minx = p.iter().map(|v| v[0]).fold(f32::MAX, f32::min).floor().max(0.0) as i64;
    let maxx = p.iter().map(|v| v[0]).fold(f32::MIN, f32::max).ceil().min(img.w as f32 - 1.0) as i64;
    let miny = p.iter().map(|v| v[1]).fold(f32::MAX, f32::min).floor().max(0.0) as i64;
    let maxy = p.iter().map(|v| v[1]).fold(f32::MIN, f32::max).ceil().min(img.h as f32 - 1.0) as i64;
    let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
    if area.abs() < 1e-6 {
        return;
    }
    for y in miny..=maxy {
        for x in minx..=maxx {
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let w0 = ((p[1][0] - cx) * (p[2][1] - cy) - (p[1][1] - cy) * (p[2][0] - cx)) / area;
            let w1 = ((p[2][0] - cx) * (p[0][1] - cy) - (p[2][1] - cy) * (p[0][0] - cx)) / area;
            let w2 = 1.0 - w0 - w1;
            let e = -1e-4;
            if w0 >= e && w1 >= e && w2 >= e {
                let i = y as usize * img.w + x as usize;
                img.px[i] = blend(img.px[i], color);
            }
        }
    }
}

/// Bounding box of the whole model in model units: (centre, largest extent).
pub fn bounds(model: &Model) -> ([f32; 3], f32) {
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in &model.parts {
        for a in 0..3 {
            lo[a] = lo[a].min(p.min[a]);
            hi[a] = hi[a].max(p.min[a] + p.size[a]);
        }
    }
    let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
    // wings flap and orbits turn; use a sphere-ish extent so they never get cut off
    let ext = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(hi[2] - lo[2]).max(1.0);
    (c, ext)
}

/// Render the model seen from `view_deg` around it (0 = looking at its face) at w x h pixels.
pub fn render(model: &Model, pose: &Pose, view_deg: f32, w: usize, h: usize, fx: &[Part]) -> Image {
    let mut img = Image::new(w, h);
    if w == 0 || h == 0 {
        return img;
    }
    let (ctr, ext) = bounds(model);
    let dist = ext * 5.0;
    let (a, e) = (view_deg.to_radians(), 0.26f32);
    let cam = [
        ctr[0] + dist * a.sin() * e.cos(),
        ctr[1] + dist * e.sin(),
        ctr[2] + dist * a.cos() * e.cos(),
    ];
    let pl = Placement { pos: [0.0; 3], yaw: 0.0, scale: 1.0 };
    let mut quads: Vec<Quad> = Vec::new();
    build(model, pose, &pl, [cam[0] as f64, cam[1] as f64, cam[2] as f64], fx, &mut Scratch::default(), &mut quads);

    let f = [ctr[0] - cam[0], ctr[1] - cam[1], ctr[2] - cam[2]];
    let fl = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt();
    let f = [f[0] / fl, f[1] / fl, f[2] / fl];
    // right = forward x up(0,1,0)
    let mut r = [f[1] * 0.0 - f[2] * 1.0, f[2] * 0.0 - f[0] * 0.0, f[0] * 1.0 - f[1] * 0.0];
    let rl = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt().max(1e-6);
    r = [r[0] / rl, r[1] / rl, r[2] / rl];
    let u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
    // The view looks from +z toward -z at yaw 0 so "right" on screen must be -x of the model.
    let focal = (w.min(h) as f32 * 0.78 / ext) * dist;
    let (hw, hh) = (w as f32 / 2.0, h as f32 / 2.0);
    let proj = |p: [f64; 3]| -> Option<[f32; 2]> {
        let d = [p[0] as f32 - cam[0], p[1] as f32 - cam[1], p[2] as f32 - cam[2]];
        let z = d[0] * f[0] + d[1] * f[1] + d[2] * f[2];
        if z < 0.1 {
            return None;
        }
        let x = d[0] * r[0] + d[1] * r[1] + d[2] * r[2];
        let y = d[0] * u[0] + d[1] * u[1] + d[2] * u[2];
        Some([hw - focal * x / z, hh - focal * y / z])
    };
    for q in &quads {
        let pts: Vec<Option<[f32; 2]>> = q.c.iter().map(|c| proj(*c)).collect();
        if let [Some(a), Some(b), Some(c), Some(d)] = pts[..] {
            tri(&mut img, [a, b, c], q.color);
            tri(&mut img, [a, c, d], q.color);
        }
    }
    img
}

/// Average `k` x `k` blocks (premultiplied) to anti-alias a supersampled render.
#[allow(dead_code)]
pub fn downsample(img: &Image, k: usize) -> Image {
    let (w, h) = (img.w / k, img.h / k);
    let mut out = Image::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (mut a, mut r, mut g, mut b) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for dy in 0..k {
                for dx in 0..k {
                    let p = img.px[(y * k + dy) * img.w + x * k + dx];
                    let pa = (p >> 24) as f32;
                    a += pa;
                    r += ((p >> 16) & 0xFF) as f32 * pa;
                    g += ((p >> 8) & 0xFF) as f32 * pa;
                    b += (p & 0xFF) as f32 * pa;
                }
            }
            if a > 0.0 {
                let n = (k * k) as f32;
                out.px[y * w + x] = (((a / n).round() as u32) << 24)
                    | (((r / a).round() as u32) << 16)
                    | (((g / a).round() as u32) << 8)
                    | (b / a).round() as u32;
            }
        }
    }
    out
}

/// Merge pixels into horizontal runs of equal colour (transparent pixels are skipped). Fully
/// opaque output: partial alpha is flattened over `bg` so the GUI can use plain fills.
pub fn runs(img: &Image, bg: u32) -> Vec<Run> {
    let mut v = Vec::new();
    for y in 0..img.h {
        let mut x = 0;
        while x < img.w {
            let p = img.px[y * img.w + x];
            if p >> 24 == 0 {
                x += 1;
                continue;
            }
            let c = flatten(p, bg);
            let start = x;
            while x < img.w {
                let q = img.px[y * img.w + x];
                if q >> 24 == 0 || flatten(q, bg) != c {
                    break;
                }
                x += 1;
            }
            v.push(Run { x: start as u16, y: y as u16, len: (x - start) as u16, color: c });
        }
    }
    v
}

fn flatten(p: u32, bg: u32) -> u32 {
    let a = (p >> 24) as f32 / 255.0;
    let ch = |s: u32| {
        let c = ((p >> s) & 0xFF) as f32;
        let b = ((bg >> s) & 0xFF) as f32;
        (c * a + b * (1.0 - a)).round() as u32
    };
    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::model;
    use crate::species::{Stage, ALL};

    #[test]
    fn every_species_draws_a_readable_amount() {
        for s in ALL {
            let m = model(s, Stage::Baby);
            let img = render(&m, &Pose::REST, 25.0, 64, 64, &[]);
            let cov = img.covered() as f32 / (64.0 * 64.0);
            assert!(cov > 0.10 && cov < 0.75, "{s:?} coverage {cov}");
        }
    }

    #[test]
    fn nothing_is_drawn_outside_the_image_and_edges_stay_clear() {
        for s in ALL {
            let m = model(s, Stage::BestFriend);
            for v in [0.0, 90.0, 180.0, 270.0] {
                let img = render(&m, &Pose::REST, v, 48, 48, &[]);
                assert_eq!(img.px.len(), 48 * 48);
                // creature fits: the outer border ring is empty (no clipping)
                for i in 0..48 {
                    for (x, y) in [(i, 0), (i, 47), (0, i), (47, i)] {
                        assert_eq!(img.px[y * 48 + x] >> 24, 0, "{s:?} view {v} clipped at {x},{y}");
                    }
                }
            }
        }
    }

    #[test]
    fn turntable_changes_the_picture() {
        let m = model(crate::species::Species::Astral, Stage::Baby);
        let a = render(&m, &Pose::REST, 0.0, 48, 48, &[]);
        let b = render(&m, &Pose::REST, 90.0, 48, 48, &[]);
        assert_ne!(a.px, b.px);
    }

    #[test]
    fn runs_cover_exactly_the_drawn_pixels() {
        let m = model(crate::species::Species::Ember, Stage::Growing);
        let img = render(&m, &Pose::REST, 20.0, 40, 40, &[]);
        let r = runs(&img, 0xFF101010);
        let total: usize = r.iter().map(|x| x.len as usize).sum();
        assert_eq!(total, img.covered());
        assert!(r.iter().all(|x| (x.x as usize + x.len as usize) <= 40 && x.y < 40 && x.color >> 24 == 0xFF));
        assert!(r.len() < total, "runs should merge neighbours");
    }

    #[test]
    fn zero_size_is_safe() {
        let m = model(crate::species::Species::Fluffy, Stage::Baby);
        assert_eq!(render(&m, &Pose::REST, 0.0, 0, 0, &[]).px.len(), 0);
    }

    #[test]
    fn downsample_keeps_dimensions() {
        let m = model(crate::species::Species::Nova, Stage::Baby);
        let big = render(&m, &Pose::REST, 30.0, 128, 128, &[]);
        let s = downsample(&big, 4);
        assert_eq!((s.w, s.h), (32, 32));
        assert!(s.covered() > 100);
    }

    #[test]
    fn mirrored_species_are_roughly_symmetric_from_the_front() {
        let m = model(crate::species::Species::Glacier, Stage::Baby);
        let img = render(&m, &Pose::REST, 0.0, 64, 64, &[]);
        let (mut l, mut r) = (0, 0);
        for y in 0..64 {
            for x in 0..32 {
                l += (img.px[y * 64 + x] >> 24 != 0) as i32;
                r += (img.px[y * 64 + 63 - x] >> 24 != 0) as i32;
            }
        }
        assert!((l - r).abs() < (l + r) / 6, "{l} vs {r}");
    }
}
