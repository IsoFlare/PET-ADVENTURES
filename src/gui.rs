//! The PET ADVENTURES screen: charcoal panels, orange and cyan accents, rarity colours.
//!
//! The page is rebuilt into a flat list of elements every frame; the same list is used for drawing
//! and for hit-testing, so what you see is what you can press. Everything it shows is real data
//! from the collection or a real setting.

use mod_api::client::widgets::ScreenWidget;
use mod_api::{ClientHost, DrawContext};
use std::time::Instant;

use crate::anim::Mode;
use crate::config::{self, snap, Cfg, Kind, Set, SETS};
use crate::layout::{self, clamp_scroll, inside, wrap, Layout, TAB_NAMES};
use crate::messages;
use crate::previews;
use crate::progress::{Collection, MILESTONES};
use crate::raster::Run;
use crate::species::{info, stage_progress, Rarity, Species, Stage, ALL};

const PANEL: u32 = 0xFF12141A;
const CARD: u32 = 0xFF1B1E26;
const CARD_HI: u32 = 0xFF262B36;
const EDGE: u32 = 0xFF2E3340;
const ORANGE: u32 = 0xFFFF8A1F;
const CYAN: u32 = 0xFF2FD6E8;
const PURPLE: u32 = 0xFFB06CF2;
const TEXT: u32 = 0xFFEDEEF2;
const DIM: u32 = 0xFF8A91A0;
const LOCK: u32 = 0xFF2A2E3A;
const TRACK: u32 = 0xFF0C0E12;

/// Approximate text width used for layout (the draw step shrinks anything that still overflows).
fn est(t: &str, scale: f32) -> f32 {
    t.chars().count() as f32 * 5.0 * scale
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Select(Species),
    Back,
    Equip(Species),
    Unequip,
    RandomName(Species),
    Pet,
    Trick,
    PMode(Mode),
    Cycle(Set),
    Step(Set, f32),
    Bar(Set),
    Preset(usize),
    ResetCfg,
}

#[derive(Clone)]
enum K {
    Fill(u32),
    Frame(u32),
    Text { t: String, sc: f32, c: u32, center: bool },
    Bar { f: f32, c: u32 },
    Preview { sp: Species, st: Stage, locked: bool, anim: bool, edge: u32 },
    Logo,
}

struct Elem {
    r: [f32; 4],
    k: K,
    act: Option<Act>,
}

struct Snap {
    cfg: Cfg,
    col: Collection,
    selected: Species,
    page: usize,
    detail: bool,
    scroll: f32,
}

struct B<'a> {
    v: &'a mut Vec<Elem>,
    ox: f32,
    oy: f32,
    s: f32,
}

impl B<'_> {
    fn put(&mut self, r: [f32; 4], k: K, act: Option<Act>) {
        self.v.push(Elem { r: [r[0] + self.ox, r[1] + self.oy, r[2], r[3]], k, act });
    }
    fn text(&mut self, x: f32, y: f32, w: f32, t: &str, sc: f32, c: u32, center: bool) {
        self.put([x, y, w, 8.0 * sc], K::Text { t: t.to_string(), sc, c, center }, None);
    }
    fn paragraph(&mut self, x: f32, y: f32, w: f32, t: &str, sc: f32, c: u32) -> f32 {
        let lines = wrap(t, w, &|s| est(s, sc));
        let lh = 10.0 * sc;
        for (i, l) in lines.iter().enumerate() {
            self.text(x, y + i as f32 * lh, w, l, sc, c, false);
        }
        lines.len() as f32 * lh
    }
    fn button(&mut self, r: [f32; 4], label: &str, bg: u32, fg: u32, act: Act) {
        self.put(r, K::Fill(bg), Some(act));
        self.put(r, K::Frame(EDGE), None);
        let sc = 0.8 * self.s;
        self.put([r[0], r[1] + (r[3] - 8.0 * sc) / 2.0, r[2], 8.0 * sc], K::Text { t: label.to_string(), sc, c: fg, center: true }, None);
    }
    fn bar(&mut self, r: [f32; 4], f: f32, c: u32) {
        self.put(r, K::Fill(TRACK), None);
        self.put(r, K::Bar { f: f.clamp(0.0, 1.0), c }, None);
    }
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        (x + (y - x) * t).round().clamp(0.0, 255.0) as u32
    };
    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn rarity_color(r: Rarity) -> u32 {
    r.color()
}

fn rrect(d: &mut dyn DrawContext, [x, y, w, h]: [f32; 4], c: u32) {
    if w < 3.0 || h < 3.0 {
        d.fill([x, y, w, h], c);
        return;
    }
    d.fill([x + 1.0, y, w - 2.0, h], c);
    d.fill([x, y + 1.0, w, h - 2.0], c);
}

fn frame(d: &mut dyn DrawContext, [x, y, w, h]: [f32; 4], c: u32) {
    d.fill([x + 1.0, y, w - 2.0, 1.0], c);
    d.fill([x + 1.0, y + h - 1.0, w - 2.0, 1.0], c);
    d.fill([x, y + 1.0, 1.0, h - 2.0], c);
    d.fill([x + w - 1.0, y + 1.0, 1.0, h - 2.0], c);
}

fn fit_text(d: &mut dyn DrawContext, t: &str, r: [f32; 4], sc: f32, c: u32, center: bool) {
    let w = d.text_width(t) * sc;
    let k = if w > r[2] && w > 0.0 { sc * r[2] / w } else { sc };
    let w2 = d.text_width(t) * k;
    let x = if center { r[0] + (r[2] - w2) / 2.0 } else { r[0] };
    d.text_scaled(t, [x, r[1] + (8.0 * sc - 8.0 * k) / 2.0], k, c, true);
}

fn draw_runs(d: &mut dyn DrawContext, runs: &[Run], bx: f32, by: f32, size: f32, px: usize, tint: Option<u32>) {
    let p = size / px as f32;
    for r in runs {
        d.fill([bx + r.x as f32 * p, by + r.y as f32 * p, r.len as f32 * p + 0.2, p + 0.2], tint.unwrap_or(r.color));
    }
}

// ------------------------------------------------------------------ page builders

fn stage_text(col: &Collection, sp: Species) -> String {
    let st = col.stage(sp);
    format!("{} (Lv {})", st.name(), st.level())
}

fn grid(b: &mut B, sn: &Snap, cw: f32) -> f32 {
    let s = b.s;
    let cols = if cw / s >= 215.0 { 3 } else { 2 };
    let gap = 4.0 * s;
    let card_w = (cw - gap * (cols as f32 - 1.0)) / cols as f32;
    let card_h = 92.0 * s;
    let top = 14.0 * s;
    b.text(0.0, 2.0 * s, cw, &format!("Companion Collection   {}/9 discovered", sn.col.owned_count()), 0.85 * s, ORANGE, false);
    for (i, sp) in ALL.iter().copied().enumerate() {
        let (c, rw) = (i % cols, i / cols);
        let r = [c as f32 * (card_w + gap), top + rw as f32 * (card_h + gap), card_w, card_h];
        let inf = info(sp);
        let owned = sn.col.owned(sp);
        let eq = sn.col.equipped == Some(sp);
        let rc = rarity_color(inf.rarity);
        b.put(r, K::Fill(if sn.selected == sp { CARD_HI } else { CARD }), Some(Act::Select(sp)));
        b.put(r, K::Frame(if eq { ORANGE } else { EDGE }), None);
        b.put([r[0] + 2.0, r[1], r[2] - 4.0, 2.0 * s], K::Fill(rc), None);
        let size = (card_w - 14.0 * s).min(46.0 * s);
        let pr = [r[0] + (card_w - size) / 2.0, r[1] + 6.0 * s, size, size];
        b.put(pr, K::Preview { sp, st: sn.col.stage(sp), locked: !owned, anim: false, edge: rc }, None);
        let name = if owned { sn.col.display_name(sp) } else { "???".to_string() };
        b.text(r[0] + 2.0, r[1] + 8.0 * s + size, card_w - 4.0, &name, 0.85 * s, if owned { rc } else { DIM }, true);
        let sub = if owned { format!("{} - Lv {}", inf.rarity.name(), sn.col.stage(sp).level()) } else { inf.rarity.name().to_string() };
        b.text(r[0] + 2.0, r[1] + 18.0 * s + size, card_w - 4.0, &sub, 0.65 * s, if owned { DIM } else { mix(rc, 0xFF000000, 0.35) }, true);
        let br = [r[0] + 6.0 * s, r[1] + card_h - 14.0 * s, card_w - 12.0 * s, 11.0 * s];
        if eq {
            b.put(br, K::Fill(mix(ORANGE, 0xFF000000, 0.55)), Some(Act::Select(sp)));
            b.put(br, K::Frame(ORANGE), None);
            b.text(br[0], br[1] + 2.0 * s, br[2], "EQUIPPED", 0.65 * s, ORANGE, true);
        } else if owned {
            b.put(br, K::Fill(mix(CYAN, 0xFF000000, 0.7)), Some(Act::Select(sp)));
            b.put(br, K::Frame(CYAN), None);
            b.text(br[0], br[1] + 2.0 * s, br[2], "Select", 0.65 * s, CYAN, true);
        } else {
            b.put(br, K::Fill(TRACK), Some(Act::Select(sp)));
            b.put(br, K::Frame(EDGE), None);
            b.text(br[0], br[1] + 2.0 * s, br[2], "Locked", 0.65 * s, DIM, true);
        }
    }
    let rows = ALL.len().div_ceil(cols);
    top + rows as f32 * (card_h + gap)
}

fn details(b: &mut B, sn: &Snap, sp: Species, cw: f32, show_back: bool, pmode: Mode) -> f32 {
    let s = b.s;
    let inf = info(sp);
    let owned = sn.col.owned(sp);
    let eq = sn.col.equipped == Some(sp);
    let rc = rarity_color(inf.rarity);
    let lw = (112.0 * s).min(cw * 0.42);
    b.put([0.0, 0.0, lw, lw], K::Preview { sp, st: sn.col.stage(sp), locked: !owned, anim: owned, edge: rc }, None);
    let modes = [Mode::Idle, Mode::Spin, Mode::Celebrate, Mode::Sleep, Mode::Discovery, Mode::Equip];
    let chip_w = (lw - 4.0 * s) / 3.0;
    for (i, m) in modes.iter().enumerate() {
        let r = [(i % 3) as f32 * (chip_w + 2.0 * s), lw + 4.0 * s + (i / 3) as f32 * 13.0 * s, chip_w, 11.0 * s];
        let on = pmode == *m;
        let label = if *m == Mode::Discovery { "Discover" } else { m.name() };
        b.put(r, K::Fill(if on { mix(CYAN, 0xFF000000, 0.6) } else { CARD }), if owned { Some(Act::PMode(*m)) } else { None });
        b.put(r, K::Frame(if on { CYAN } else { EDGE }), None);
        b.text(r[0], r[1] + 2.0 * s, r[2], label, 0.6 * s, if on { CYAN } else { DIM }, true);
    }
    let left_h = lw + 4.0 * s + 26.0 * s;
    let rx = lw + 8.0 * s;
    let rw = cw - rx;
    let mut y = 0.0;
    let name = if owned { sn.col.display_name(sp) } else { "???".to_string() };
    b.text(rx, y, rw, &name, 1.15 * s, rc, false);
    y += 12.0 * s;
    b.text(rx, y, rw, if owned { inf.title } else { "Undiscovered companion" }, 0.75 * s, DIM, false);
    y += 11.0 * s;
    let tag = if owned { format!("{}  -  {}", inf.rarity.name(), stage_text(&sn.col, sp)) } else { format!("{}  -  Locked", inf.rarity.name()) };
    b.text(rx, y, rw, &tag, 0.75 * s, mix(rc, 0xFFFFFFFF, 0.2), false);
    y += 12.0 * s;
    if owned {
        let xp = sn.col.entry(sp).xp;
        let (a, n) = stage_progress(xp);
        b.bar([rx, y, rw, 8.0 * s], a as f32 / n as f32, ORANGE);
        let t = if sn.col.stage(sp) == Stage::BestFriend { format!("Best Friend badge earned  ({xp} XP)") } else { format!("{a} / {n} XP to next stage") };
        b.text(rx, y + 1.0 * s, rw, &t, 0.6 * s, TEXT, true);
        y += 12.0 * s;
        b.text(rx, y, rw, "Personality", 0.75 * s, ORANGE, false);
        y += 10.0 * s;
        y += b.paragraph(rx, y, rw, inf.personality, 0.75 * s, TEXT) + 3.0 * s;
        b.text(rx, y, rw, "About", 0.75 * s, ORANGE, false);
        y += 10.0 * s;
        y += b.paragraph(rx, y, rw, inf.description, 0.7 * s, DIM) + 3.0 * s;
    } else {
        b.text(rx, y, rw, "How to unlock", 0.75 * s, ORANGE, false);
        y += 10.0 * s;
        y += b.paragraph(rx, y, rw, inf.unlock, 0.8 * s, TEXT) + 3.0 * s;
        let (have, need) = sn.col.unlock_progress(sp);
        b.bar([rx, y, rw, 8.0 * s], have as f32 / need.max(1) as f32, CYAN);
        b.text(rx, y + 1.0 * s, rw, &format!("{have} / {need}"), 0.6 * s, TEXT, true);
        y += 13.0 * s;
    }
    // actions
    let bh = 13.0 * s;
    let row = |b: &mut B, y: &mut f32, items: &[(&str, u32, u32, Act)]| {
        let n = items.len() as f32;
        let w = (rw - 2.0 * s * (n - 1.0)) / n;
        for (i, (l, bg, fg, a)) in items.iter().enumerate() {
            b.button([rx + i as f32 * (w + 2.0 * s), *y, w, bh], l, *bg, *fg, *a);
        }
        *y += bh + 2.0 * s;
    };
    if owned {
        let mut items: Vec<(&str, u32, u32, Act)> = Vec::new();
        if eq {
            items.push(("Unequip", CARD, TEXT, Act::Unequip));
        } else {
            items.push(("Equip", mix(ORANGE, 0xFF000000, 0.35), TEXT, Act::Equip(sp)));
        }
        items.push(("New name", CARD, TEXT, Act::RandomName(sp)));
        if show_back {
            items.push(("Back", CARD, DIM, Act::Back));
        }
        row(b, &mut y, &items);
        if eq {
            let f = if sn.cfg.follow { "Follow: ON" } else { "Follow: OFF" };
            let p = if sn.cfg.particles { "Sparkles: ON" } else { "Sparkles: OFF" };
            row(b, &mut y, &[("Pet", CARD, CYAN, Act::Pet), ("Trick", CARD, CYAN, Act::Trick)]);
            row(b, &mut y, &[(f, CARD, TEXT, Act::Cycle(Set::Follow)), (p, CARD, TEXT, Act::Cycle(Set::Particles))]);
        }
    } else if show_back {
        row(b, &mut y, &[("Back", CARD, TEXT, Act::Back)]);
    }
    left_h.max(y)
}

fn journal(b: &mut B, sn: &Snap, cw: f32) -> f32 {
    let s = b.s;
    let mut y = 0.0;
    b.text(0.0, y, cw, "Discovery Journal", 0.85 * s, ORANGE, false);
    y += 13.0 * s;
    let stats = [
        ("Blocks walked", format!("{}", sn.col.stat(crate::progress::Stat::Blocks))),
        ("Biomes discovered", format!("{}", sn.col.biomes.len())),
        ("Time with companions", format!("{} min", sn.col.stat(crate::progress::Stat::Minutes))),
        ("Companions collected", format!("{} / 9", sn.col.owned_count())),
    ];
    for (k, v) in stats {
        b.put([0.0, y, cw, 11.0 * s], K::Fill(CARD), None);
        b.text(4.0 * s, y + 2.0 * s, cw * 0.6, k, 0.75 * s, DIM, false);
        b.text(cw * 0.55, y + 2.0 * s, cw * 0.45 - 4.0 * s, &v, 0.75 * s, TEXT, false);
        y += 12.0 * s;
    }
    y += 4.0 * s;
    b.text(0.0, y, cw, "Companions", 0.85 * s, ORANGE, false);
    y += 12.0 * s;
    for sp in ALL {
        let inf = info(sp);
        let owned = sn.col.owned(sp);
        let rc = rarity_color(inf.rarity);
        let h = 22.0 * s;
        b.put([0.0, y, cw, h], K::Fill(CARD), Some(Act::Select(sp)));
        b.put([0.0, y, 2.0 * s, h], K::Fill(rc), None);
        let name = if owned { sn.col.display_name(sp) } else { "???".to_string() };
        b.text(6.0 * s, y + 2.0 * s, cw * 0.4, &name, 0.8 * s, if owned { rc } else { DIM }, false);
        let (have, need) = sn.col.unlock_progress(sp);
        let right = if owned { "Discovered".to_string() } else { format!("{have} / {need}") };
        b.text(cw * 0.5, y + 2.0 * s, cw * 0.5 - 4.0 * s, &right, 0.7 * s, if owned { CYAN } else { TEXT }, false);
        b.text(6.0 * s, y + 11.0 * s, cw - 12.0 * s, inf.unlock, 0.6 * s, DIM, false);
        b.bar([6.0 * s, y + h - 4.0 * s, cw - 12.0 * s, 2.0 * s], have as f32 / need.max(1) as f32, if owned { CYAN } else { ORANGE });
        y += h + 2.0 * s;
    }
    y += 4.0 * s;
    b.text(0.0, y, cw, "Collection Challenges", 0.85 * s, ORANGE, false);
    y += 12.0 * s;
    for (i, m) in MILESTONES.iter().enumerate() {
        let done = sn.col.claimed & (1 << i) != 0;
        let have = sn.col.stat(m.stat).min(m.goal);
        let h = 20.0 * s;
        b.put([0.0, y, cw, h], K::Fill(CARD), None);
        b.text(6.0 * s, y + 2.0 * s, cw * 0.65, m.label, 0.75 * s, if done { CYAN } else { TEXT }, false);
        let right = if done { format!("Complete  +{} XP", m.xp) } else { format!("{} / {}  (+{} XP)", have, m.goal, m.xp) };
        let rw = cw * 0.42;
        b.text(cw - rw - 4.0 * s, y + 2.0 * s, rw, &right, 0.65 * s, DIM, false);
        b.bar([6.0 * s, y + h - 6.0 * s, cw - 12.0 * s, 3.0 * s], have as f32 / m.goal as f32, if done { CYAN } else { ORANGE });
        y += h + 2.0 * s;
    }
    y
}

fn settings(b: &mut B, sn: &Snap, cw: f32, drag: Option<(Set, f32)>) -> f32 {
    let s = b.s;
    let mut y = 0.0;
    b.text(0.0, y, cw, "Companion Settings", 0.85 * s, ORANGE, false);
    y += 13.0 * s;
    for set in SETS {
        let h = 24.0 * s;
        b.put([0.0, y, cw, h], K::Fill(CARD), None);
        let lw = (cw - 118.0 * s).max(40.0);
        b.text(5.0 * s, y + 3.0 * s, lw - 6.0 * s, set.label(), 0.8 * s, TEXT, false);
        b.text(5.0 * s, y + 13.0 * s, lw - 6.0 * s, set.tip(), 0.55 * s, DIM, false);
        let cx = cw - 114.0 * s;
        let cr = [cx, y + 4.0 * s, 110.0 * s, 16.0 * s];
        let mut c = sn.cfg;
        if let Some((ds, v)) = drag {
            if ds == set {
                set.apply(&mut c, v);
            }
        }
        match set.kind() {
            Kind::Toggle => {
                let on = set.get(&c) >= 0.5;
                b.put(cr, K::Fill(if on { mix(ORANGE, 0xFF000000, 0.55) } else { TRACK }), Some(Act::Cycle(set)));
                b.put(cr, K::Frame(if on { ORANGE } else { EDGE }), None);
                b.text(cr[0], cr[1] + 4.0 * s, cr[2], if on { "ON" } else { "OFF" }, 0.8 * s, if on { ORANGE } else { DIM }, true);
            }
            Kind::Choice(_) => {
                b.put(cr, K::Fill(CARD_HI), Some(Act::Cycle(set)));
                b.put(cr, K::Frame(CYAN), None);
                b.text(cr[0], cr[1] + 4.0 * s, cr[2], &format!("<  {}  >", set.show(&c)), 0.8 * s, CYAN, true);
            }
            Kind::Range { min, max, .. } => {
                let bw = 14.0 * s;
                b.button([cr[0], cr[1], bw, cr[3]], "-", CARD_HI, TEXT, Act::Step(set, -1.0));
                let bar = [cr[0] + bw + 2.0 * s, cr[1] + 4.0 * s, 46.0 * s, 8.0 * s];
                b.put([bar[0], bar[1] - 4.0 * s, bar[2], bar[3] + 8.0 * s], K::Fill(0x00000000), Some(Act::Bar(set)));
                b.bar(bar, (set.get(&c) - min) / (max - min), ORANGE);
                let px = bar[0] + bar[2] + 2.0 * s;
                b.button([px, cr[1], bw, cr[3]], "+", CARD_HI, TEXT, Act::Step(set, 1.0));
                b.text(px + bw + 2.0 * s, cr[1] + 4.0 * s, cr[0] + cr[2] - (px + bw + 2.0 * s), &set.show(&c), 0.75 * s, TEXT, false);
            }
        }
        y += h + 2.0 * s;
    }
    y += 4.0 * s;
    y += b.paragraph(0.0, y, cw, "Sound effects are not included in this version. Companions are drawn on your screen only, so other players cannot see them.", 0.65 * s, DIM);
    y
}

fn presets(b: &mut B, sn: &Snap, cw: f32) -> f32 {
    let s = b.s;
    let mut y = 0.0;
    b.text(0.0, y, cw, "Presets", 0.85 * s, ORANGE, false);
    y += 13.0 * s;
    for (i, p) in config::presets().iter().enumerate() {
        let h = 38.0 * s;
        let active = sn.cfg == p.cfg;
        b.put([0.0, y, cw, h], K::Fill(CARD), None);
        b.put([0.0, y, cw, h], K::Frame(if active { ORANGE } else { EDGE }), None);
        b.text(6.0 * s, y + 4.0 * s, cw * 0.5, p.name, 0.95 * s, if active { ORANGE } else { TEXT }, false);
        let bw = 52.0 * s;
        b.paragraph(6.0 * s, y + 15.0 * s, cw - bw - 16.0 * s, p.blurb, 0.65 * s, DIM);
        b.button([cw - bw - 5.0 * s, y + (h - 14.0 * s) / 2.0, bw, 14.0 * s], if active { "Active" } else { "Apply" }, if active { TRACK } else { mix(ORANGE, 0xFF000000, 0.45) }, if active { DIM } else { TEXT }, Act::Preset(i));
        y += h + 3.0 * s;
    }
    b.button([0.0, y, cw, 14.0 * s], "Reset all settings to defaults", CARD, TEXT, Act::ResetCfg);
    y + 16.0 * s
}

fn about(b: &mut B, cw: f32) -> f32 {
    let s = b.s;
    b.put([0.0, 0.0, 34.0 * s, 34.0 * s], K::Logo, None);
    b.text(42.0 * s, 2.0 * s, cw - 44.0 * s, "PET ADVENTURES", 1.3 * s, ORANGE, false);
    b.text(42.0 * s, 15.0 * s, cw - 44.0 * s, "Small Companions. Big Adventures.", 0.8 * s, CYAN, false);
    b.text(42.0 * s, 25.0 * s, cw - 44.0 * s, &format!("Version {}   -   made by IsoFlare", env!("CARGO_PKG_VERSION")), 0.65 * s, DIM, false);
    let mut y = 40.0 * s;
    let paras: [(&str, &str); 5] = [
        ("What it is", "Nine collectable companions follow you through the world. Explore, walk and discover biomes to meet them all, then raise each one from Baby to Best Friend."),
        ("Growing up", "XP comes from walking, discovering biomes, challenges and time together. Stages are cosmetic: Growing at 250 XP, Best Friend at 1000 XP with a badge and extra sparkle."),
        ("Honest notes", "Companions are drawn by this mod on your screen only, so other players do not see them. They have no collision or pathfinding and hover or walk at your height. There are no sounds yet."),
        ("Progress", "Saved to config/pet_adventures/save.txt (with a .bak backup) every 30 seconds while playing and when the game closes."),
        ("Credits", "Design and code by IsoFlare. Released under the MIT licence."),
    ];
    for (h, t) in paras {
        b.text(0.0, y, cw, h, 0.8 * s, ORANGE, false);
        y += 10.0 * s;
        y += b.paragraph(0.0, y, cw, t, 0.7 * s, TEXT) + 5.0 * s;
    }
    y
}

// ------------------------------------------------------------------ widget

enum Drag {
    Bar { set: Set, bar: [f32; 4], v: f32 },
}

struct Press {
    act: Option<Act>,
    rect: [f32; 4],
    start: [f32; 2],
    moved: bool,
}

pub struct Gui {
    size: [f32; 2],
    born: Instant,
    drag: Option<Drag>,
    press: Option<Press>,
    pmode: Mode,
}

impl Gui {
    pub fn new(size: [f32; 2]) -> Self {
        Self { size, born: Instant::now(), drag: None, press: None, pmode: Mode::Idle }
    }

    fn snap(&self, host: &dyn ClientHost) -> Snap {
        let rt = crate::rt();
        Snap { cfg: crate::read_cfg(host), col: rt.col.clone(), selected: rt.selected, page: rt.page, detail: rt.detail, scroll: rt.scroll }
    }

    fn build(&self, sn: &Snap, l: &Layout) -> (Vec<Elem>, f32) {
        let mut v = Vec::with_capacity(128);
        let cw = l.content[2];
        let drag = self.drag.as_ref().map(|Drag::Bar { set, v, .. }| (*set, *v));
        let mut b = B { v: &mut v, ox: l.content[0], oy: l.content[1] - sn.scroll, s: l.s };
        let total = match sn.page {
            0 if sn.detail => details(&mut b, sn, sn.selected, cw, true, self.pmode),
            0 => grid(&mut b, sn, cw),
            1 => match sn.col.equipped {
                Some(sp) => details(&mut b, sn, sp, cw, false, self.pmode),
                None => {
                    b.text(0.0, 4.0 * l.s, cw, "No companion equipped", 1.0 * l.s, ORANGE, false);
                    b.paragraph(0.0, 18.0 * l.s, cw, "Open the Collection, choose one of your companions and press Equip to bring it along on your adventures.", 0.8 * l.s, DIM);
                    40.0 * l.s
                }
            },
            2 => journal(&mut b, sn, cw),
            3 => settings(&mut b, sn, cw, drag),
            4 => presets(&mut b, sn, cw),
            _ => about(&mut b, cw),
        };
        (v, total)
    }

    fn hit(&self, elems: &[Elem], l: &Layout, mouse: [f32; 2]) -> Option<(Act, [f32; 4])> {
        if !inside(l.content, mouse) {
            return None;
        }
        elems.iter().rev().find(|e| e.act.is_some() && inside(e.r, mouse)).map(|e| (e.act.unwrap_or(Act::Back), e.r))
    }

    fn run(&mut self, host: &mut dyn ClientHost, act: Act, rect: [f32; 4], mouse: [f32; 2]) {
        let mut cfg = crate::read_cfg(host);
        match act {
            Act::Select(sp) => {
                let mut rt = crate::rt();
                rt.selected = sp;
                rt.detail = true;
                rt.page = 0;
                rt.scroll = 0.0;
            }
            Act::Back => {
                let mut rt = crate::rt();
                rt.detail = false;
                rt.scroll = 0.0;
            }
            Act::Equip(sp) => {
                let ok = crate::rt().equip(sp);
                if ok {
                    crate::rt().reopen = true;
                }
            }
            Act::Unequip => {
                let mut rt = crate::rt();
                rt.unequip();
                rt.reopen = true;
            }
            Act::RandomName(sp) => {
                let mut rt = crate::rt();
                let n = rt.tick as u32 + rt.col.entry(sp).xp;
                let name = messages::suggest_name(n, sp);
                rt.rename(sp, name);
                if rt.col.equipped == Some(sp) {
                    rt.reopen = true;
                }
            }
            Act::Pet => {
                let m = crate::rt().pet(&cfg);
                match m {
                    Some(m) => crate::say(host, &m),
                    None => crate::say(host, "Your companion is too far away to pet."),
                }
            }
            Act::Trick => {
                crate::rt().trick();
            }
            Act::PMode(m) => self.pmode = m,
            Act::Cycle(set) => {
                let v = set.get(&cfg);
                let nv = match set.kind() {
                    Kind::Toggle => 1.0 - v,
                    Kind::Choice(o) => {
                        let n = o.len();
                        let i = v as usize;
                        let back = mouse[0] < rect[0] + rect[2] * 0.3;
                        (if back { (i + n - 1) % n } else { (i + 1) % n }) as f32
                    }
                    Kind::Range { .. } => v,
                };
                set.apply(&mut cfg, nv);
                crate::write_cfg(host, &cfg);
            }
            Act::Step(set, dir) => {
                if let Kind::Range { min, max, step } = set.kind() {
                    let nv = snap(set.get(&cfg) + dir * step, min, max, step);
                    set.apply(&mut cfg, nv);
                    crate::write_cfg(host, &cfg);
                }
            }
            Act::Bar(_) => {}
            Act::Preset(i) => {
                if let Some(p) = config::presets().get(i) {
                    crate::write_cfg(host, &p.cfg);
                }
            }
            Act::ResetCfg => crate::write_cfg(host, &Cfg::default()),
        }
    }
}

impl ScreenWidget for Gui {
    fn bounds(&self) -> [f32; 4] {
        [0.0, 0.0, self.size[0], self.size[1]]
    }

    fn render(&mut self, host: &dyn ClientHost, d: &mut dyn DrawContext, mouse: [f32; 2], _hovered: bool, _focused: bool, _pt: f32) {
        let l = Layout::new(self.size);
        let s = l.s;
        let sn = self.snap(host);
        let t = self.born.elapsed().as_secs_f32();
        let (elems, total) = self.build(&sn, &l);
        let max_scroll = (total - l.content[3]).max(0.0);
        if sn.scroll > max_scroll {
            crate::rt().scroll = clamp_scroll(sn.scroll, total, l.content[3]);
        }
        let px_static = 40usize;
        d.fill([0.0, 0.0, self.size[0], self.size[1]], 0x66000000);
        rrect(d, l.panel, PANEL);
        frame(d, l.panel, EDGE);

        // content first; the bars drawn afterwards hide anything that scrolled past the edges
        let (cy0, cy1) = (l.content[1], l.content[1] + l.content[3]);
        for e in &elems {
            if e.r[1] + e.r[3] < cy0 - 1.0 || e.r[1] > cy1 + 1.0 {
                continue;
            }
            let hov = e.act.is_some() && inside(e.r, mouse) && inside(l.content, mouse);
            match &e.k {
                K::Fill(c) => {
                    if *c >> 24 != 0 {
                        rrect(d, e.r, if hov { mix(*c, 0xFFFFFFFF, 0.1) } else { *c });
                    }
                }
                K::Frame(c) => frame(d, e.r, *c),
                K::Text { t, sc, c, center } => fit_text(d, t, e.r, *sc, *c, *center),
                K::Bar { f, c } => {
                    if *f > 0.0 {
                        d.fill([e.r[0], e.r[1], (e.r[2] * f).max(1.0), e.r[3]], *c);
                    }
                }
                K::Preview { sp, st, locked, anim, edge } => {
                    let pulse = if info(*sp).rarity == Rarity::Legendary { 0.5 + 0.5 * (t * 3.0).sin() } else if info(*sp).rarity == Rarity::Epic { 0.5 + 0.5 * (t * 2.0).sin() } else { 0.0 };
                    rrect(d, e.r, mix(*edge, 0xFF000000, 0.55 - 0.2 * pulse));
                    let inner = [e.r[0] + 1.0, e.r[1] + 1.0, e.r[2] - 2.0, e.r[3] - 2.0];
                    d.fill(inner, previews::BG);
                    if *locked {
                        let runs = previews::still(*sp, Stage::Baby, px_static);
                        draw_runs(d, &runs, inner[0], inner[1], inner[2], px_static, Some(LOCK));
                        fit_text(d, "?", [inner[0], inner[1] + inner[3] * 0.32, inner[2], inner[3]], (inner[3] / 20.0).max(0.5), 0xFF5A6070, true);
                    } else if *anim {
                        let px = sn.cfg.preview_px();
                        let runs = previews::frame(*sp, *st, self.pmode, t, px, sn.cfg.particle_count());
                        draw_runs(d, &runs, inner[0], inner[1], inner[2], px, None);
                    } else {
                        let runs = previews::still(*sp, *st, px_static);
                        draw_runs(d, &runs, inner[0], inner[1], inner[2], px_static, None);
                    }
                    frame(d, e.r, mix(*edge, 0xFFFFFFFF, 0.15 * pulse));
                }
                K::Logo => {
                    rrect(d, e.r, ORANGE);
                    let u = e.r[2] / 9.0;
                    for (x, y) in [(4, 1), (3, 2), (4, 2), (5, 2), (1, 3), (2, 3), (3, 3), (4, 3), (5, 3), (6, 3), (7, 3), (2, 4), (3, 4), (4, 4), (5, 4), (6, 4), (3, 5), (4, 5), (5, 5), (2, 6), (3, 6), (5, 6), (6, 6)] {
                        d.fill([e.r[0] + x as f32 * u, e.r[1] + y as f32 * u, u, u], 0xFF12141A);
                    }
                }
            }
        }

        // masks
        d.fill([l.panel[0] + 1.0, l.panel[1] + 1.0, l.panel[2] - 2.0, cy0 - l.panel[1] - 1.0], PANEL);
        d.fill([l.panel[0] + 1.0, cy1, l.panel[2] - 2.0, l.panel[1] + l.panel[3] - cy1 - 1.0], PANEL);
        d.fill([l.panel[0] + 1.0, cy0 - 1.0, l.tabs_w + 6.0 * s, cy1 - cy0 + 2.0], PANEL);

        // title bar
        d.fill([l.title[0] + 1.0, l.title[1] + 1.0, l.title[2] - 2.0, l.title[3] - 1.0], 0xFF0C0E12);
        d.fill([l.title[0] + 1.0, l.title[1] + l.title[3], l.title[2] - 2.0, 1.0], EDGE);
        d.fill([l.title[0] + 4.0 * s, l.title[1] + 4.0 * s, 2.0 * s, l.title[3] - 8.0 * s], ORANGE);
        let ty = l.title[1] + (l.title[3] - 9.0 * s) / 2.0;
        let pw = d.text_width("PET") * 1.1 * s;
        d.text_scaled("PET", [l.title[0] + 10.0 * s, ty], 1.1 * s, ORANGE, true);
        d.text_scaled("ADVENTURES", [l.title[0] + 10.0 * s + pw + 4.0 * s, ty], 1.1 * s, TEXT, true);
        let tw = d.text_width("PET ADVENTURES") * 1.1 * s + 20.0 * s;
        if l.title[2] > tw + 150.0 * s {
            d.text_scaled("Small Companions. Big Adventures.", [l.title[0] + 10.0 * s + tw, ty + 1.0 * s], 0.7 * s, CYAN, false);
        }
        let cl = l.close_rect();
        rrect(d, cl, if inside(cl, mouse) { mix(ORANGE, 0xFF000000, 0.3) } else { CARD });
        fit_text(d, "x", [cl[0], cl[1] + (cl[3] - 8.0 * s) / 2.0, cl[2], 8.0 * s], s, TEXT, true);

        // tabs
        for (i, name) in TAB_NAMES.iter().enumerate() {
            let r = l.tab_rect(i);
            let sel = i == sn.page;
            rrect(d, r, if sel { mix(ORANGE, 0xFF000000, 0.65) } else if inside(r, mouse) { CARD_HI } else { CARD });
            if sel {
                d.fill([r[0], r[1] + 1.0, 2.0 * s, r[3] - 2.0], ORANGE);
            }
            fit_text(d, name, [r[0] + 6.0 * s, r[1] + (r[3] - 7.0 * s) / 2.0, r[2] - 8.0 * s, 8.0], 0.85 * s, if sel { TEXT } else { DIM }, false);
        }

        // scrollbar
        if max_scroll > 0.0 {
            let track = [l.content[0] + l.content[2] + 1.0 * s, cy0, 2.0 * s, l.content[3]];
            d.fill(track, 0xFF1B1E26);
            let th = (track[3] * l.content[3] / total).max(8.0 * s);
            d.fill([track[0], track[1] + (track[3] - th) * (sn.scroll / max_scroll), track[2], th], CYAN);
        }

        // footer: the rename field itself is a real text field mounted by the screen
        d.fill([l.footer[0] + 1.0, l.footer[1], l.footer[2] - 2.0, l.footer[3] - 1.0], 0xFF0C0E12);
        d.fill([l.footer[0] + 1.0, l.footer[1], l.footer[2] - 2.0, 1.0], EDGE);
        let name = match sn.col.equipped {
            Some(sp) => format!("Rename {}:", info(sp).name),
            None => "Rename:".to_string(),
        };
        fit_text(d, &name, [l.label_x, l.footer[1] + 8.0, 78.0 * s.min(1.0), 8.0], 0.8, PURPLE, false);
    }

    fn mouse_clicked(&mut self, host: &mut dyn ClientHost, mouse: [f32; 2], button: i32, _m: u32, _dbl: bool) -> bool {
        if button != 0 {
            return false;
        }
        let l = Layout::new(self.size);
        if !inside(l.panel, mouse) {
            return false;
        }
        if inside(l.close_rect(), mouse) {
            host.close_screen();
            return true;
        }
        for i in 0..layout::TABS {
            if inside(l.tab_rect(i), mouse) {
                let mut rt = crate::rt();
                rt.page = i;
                rt.detail = false;
                rt.scroll = 0.0;
                return true;
            }
        }
        if !inside(l.content, mouse) {
            return true;
        }
        let sn = self.snap(host);
        let (elems, _) = self.build(&sn, &l);
        match self.hit(&elems, &l, mouse) {
            Some((Act::Bar(set), r)) => {
                if let Kind::Range { min, max, step } = set.kind() {
                    let bar = [r[0], r[1] + 4.0 * l.s, r[2], r[3] - 8.0 * l.s];
                    let f = ((mouse[0] - bar[0]) / bar[2].max(1.0)).clamp(0.0, 1.0);
                    self.drag = Some(Drag::Bar { set, bar, v: snap(min + f * (max - min), min, max, step) });
                }
            }
            Some((act, rect)) => self.press = Some(Press { act: Some(act), rect, start: mouse, moved: false }),
            None => self.press = Some(Press { act: None, rect: [0.0; 4], start: mouse, moved: false }),
        }
        true
    }

    fn mouse_dragged(&mut self, host: &mut dyn ClientHost, mouse: [f32; 2], _button: i32, delta: [f32; 2], _m: u32) -> bool {
        let l = Layout::new(self.size);
        if let Some(Drag::Bar { set, bar, v }) = &mut self.drag {
            if let Kind::Range { min, max, step } = set.kind() {
                let f = ((mouse[0] - bar[0]) / bar[2].max(1.0)).clamp(0.0, 1.0);
                *v = snap(min + f * (max - min), min, max, step);
            }
            return true;
        }
        if let Some(p) = &mut self.press {
            if !p.moved && ((mouse[0] - p.start[0]).abs() > 4.0 || (mouse[1] - p.start[1]).abs() > 4.0) {
                p.moved = true;
            }
            if p.moved {
                let sn = self.snap(host);
                let (_, total) = self.build(&sn, &l);
                crate::rt().scroll = clamp_scroll(sn.scroll - delta[1], total, l.content[3]);
            }
            return true;
        }
        false
    }

    fn mouse_released(&mut self, host: &mut dyn ClientHost, mouse: [f32; 2], _button: i32, _m: u32) -> bool {
        if let Some(Drag::Bar { set, v, .. }) = self.drag.take() {
            let mut cfg = crate::read_cfg(host);
            set.apply(&mut cfg, v);
            crate::write_cfg(host, &cfg);
            return true;
        }
        if let Some(p) = self.press.take() {
            if !p.moved {
                if let Some(a) = p.act {
                    self.run(host, a, p.rect, mouse);
                }
            }
            return true;
        }
        false
    }

    fn mouse_scrolled(&mut self, host: &mut dyn ClientHost, mouse: [f32; 2], scroll: [f64; 2], _m: u32) -> bool {
        let l = Layout::new(self.size);
        if !inside(l.panel, mouse) {
            return false;
        }
        let sn = self.snap(host);
        let (_, total) = self.build(&sn, &l);
        crate::rt().scroll = clamp_scroll(sn.scroll - scroll[1] as f32 * 14.0 * l.s, total, l.content[3]);
        true
    }
}
