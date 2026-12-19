//! Developer tool: renders the real companion models with the mod's own software rasteriser to
//! raw RGBA files. Used to make the preview and showcase images; not part of the mod.
//! Build: rustc --edition 2024 -O tools/render_preview.rs -o render_preview
//! Run:   ./render_preview <out_dir> [size] [supersample]
#![allow(dead_code)]
#[path = "../src/anim.rs"] mod anim;
#[path = "../src/fx.rs"] mod fx;
#[path = "../src/geom.rs"] mod geom;
#[path = "../src/models.rs"] mod models;
#[path = "../src/raster.rs"] mod raster;
#[path = "../src/species.rs"] mod species;

use species::{info, Stage, ALL};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let out = a.get(1).cloned().unwrap_or_else(|| ".".into());
    let size: usize = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(320);
    let ss: usize = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(4);
    std::fs::create_dir_all(&out).unwrap();
    for s in ALL {
        for (st, tag) in [(Stage::Baby, "baby"), (Stage::Growing, "growing"), (Stage::BestFriend, "best")] {
            for (view, vt) in [(24.0f32, "front"), (150.0, "back"), (90.0, "side")] {
                let m = models::model(s, st);
                let mut extra = vec![];
                if st == Stage::BestFriend {
                    fx::particles(s, 0.9, 10, 0.0, &mut extra);
                }
                let img = raster::render(&m, &anim::Pose::REST, view, size * ss, size * ss, &extra);
                let img = raster::downsample(&img, ss);
                let mut bytes = Vec::with_capacity(img.px.len() * 4);
                for p in &img.px {
                    bytes.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8]);
                }
                let name = format!("{}/{}_{}_{}.rgba", out, info(s).name.to_lowercase(), tag, vt);
                std::fs::write(name, bytes).unwrap();
            }
        }
    }
    println!("done {size}x{size}");
}
