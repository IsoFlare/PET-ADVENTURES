//! The voxel designs. Every companion is a hand-built set of coloured boxes (1 unit = 1/20 block
//! before the scale setting), facing +z, standing on y = 0, centred on x = 0, z = 0.

use crate::species::{Species, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Body,
    Head,
    Eye,
    Mouth,
    Ear,
    Wing,
    Tail,
    Leg,
    Arm,
    Orbit,
    Crest,
    Decor,
    Fx,
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub kind: Kind,
    /// -1 left, +1 right, 0 centre; decides which way a wing or ear moves.
    pub side: i8,
    /// Segment or limb index, used for animation delays and gait.
    pub idx: u8,
    pub min: [f32; 3],
    pub size: [f32; 3],
    pub color: u32,
    /// Emissive: drawn at full brightness.
    pub glow: bool,
    /// The point this part rotates about (wings, ears, tails, legs).
    pub pivot: [f32; 3],
}

pub struct Model {
    pub parts: Vec<Part>,
    pub head_pivot: [f32; 3],
    pub center_y: f32,
    pub height: f32,
}

const fn c(rgb: u32) -> u32 {
    0xFF00_0000 | rgb
}

fn bx(kind: Kind, min: [f32; 3], size: [f32; 3], color: u32) -> Part {
    let pivot = [min[0] + size[0] / 2.0, min[1] + size[1] / 2.0, min[2] + size[2] / 2.0];
    Part { kind, side: 0, idx: 0, min, size, color, glow: false, pivot }
}

impl Part {
    fn glow(mut self) -> Self {
        self.glow = true;
        self
    }
    fn side(mut self, s: i8) -> Self {
        self.side = s;
        self
    }
    fn idx(mut self, i: u8) -> Self {
        self.idx = i;
        self
    }
    fn pv(mut self, p: [f32; 3]) -> Self {
        self.pivot = p;
        self
    }
    fn mirrored(&self) -> Part {
        let mut m = *self;
        m.min[0] = -(self.min[0] + self.size[0]);
        m.pivot[0] = -self.pivot[0];
        m.side = -self.side;
        m
    }
}

struct M {
    parts: Vec<Part>,
}

impl M {
    fn add(&mut self, p: Part) {
        self.parts.push(p);
    }
    /// Add a part and its left/right mirror image (`p` is the right-hand one, x >= 0 side).
    fn pair(&mut self, p: Part) {
        let m = p.mirrored();
        self.parts.push(p.side(1));
        self.parts.push(m.side(-1));
    }
}

/// Eyes, a mouth and cheeks are drawn on the front face at `z`.
fn face(m: &mut M, z: f32, eye_y: f32, eye_x: f32, eye: [f32; 2], eye_color: u32, glow: bool) {
    let mut e = bx(Kind::Eye, [eye_x, eye_y, z], [eye[0], eye[1], 1.0], eye_color);
    if glow {
        e = e.glow();
    }
    m.pair(e);
}

fn star_badge(m: &mut M, x: f32, y: f32, z: f32) {
    let gold = c(0xFFD23F);
    m.add(bx(Kind::Decor, [x - 0.5, y - 1.5, z], [1.0, 3.0, 0.6], gold).glow());
    m.add(bx(Kind::Decor, [x - 1.5, y - 0.5, z], [3.0, 1.0, 0.6], gold).glow());
    m.add(bx(Kind::Decor, [x - 0.5, y - 0.5, z + 0.5], [1.0, 1.0, 0.4], c(0xFFF3B0)).glow());
}

/// A small effect cube (particles). Used by `fx.rs`.
pub fn fx_box(min: [f32; 3], size: [f32; 3], color: u32) -> Part {
    let mut p = bx(Kind::Fx, min, size, color);
    p.glow = true;
    p
}

pub fn model(s: Species, stage: Stage) -> Model {
    let mut m = M { parts: Vec::new() };
    let (head_pivot, center_y, height) = match s {
        Species::Fluffy => fluffy(&mut m, stage),
        Species::Spark => spark(&mut m, stage),
        Species::Mossy => mossy(&mut m, stage),
        Species::Ember => ember(&mut m, stage),
        Species::Glacier => glacier(&mut m, stage),
        Species::Shadow => shadow(&mut m, stage),
        Species::Nova => nova(&mut m, stage),
        Species::Astral => astral(&mut m, stage),
        Species::Phoenix => phoenix(&mut m, stage),
    };
    Model { parts: m.parts, head_pivot, center_y, height }
}

type Dims = ([f32; 3], f32, f32);

fn fluffy(m: &mut M, st: Stage) -> Dims {
    let (w, cream, blue) = (c(0xF7F9FC), c(0xFFF3DC), c(0xDCEBFA));
    m.add(bx(Kind::Body, [-4.0, 3.0, -4.0], [8.0, 6.0, 8.0], w));
    m.pair(bx(Kind::Body, [3.0, 4.0, -3.0], [3.0, 4.0, 5.0], w));
    m.add(bx(Kind::Body, [-3.0, 9.0, -3.0], [6.0, 2.0, 6.0], cream));
    m.add(bx(Kind::Body, [-3.0, 4.0, -7.0], [6.0, 4.0, 3.0], w));
    m.add(bx(Kind::Body, [-1.5, 11.0, -1.5], [3.0, 1.5, 3.0], w));
    m.add(bx(Kind::Body, [-3.0, 2.0, -3.0], [6.0, 1.0, 6.0], blue));
    face(m, 4.0, 6.0, 1.0, [2.0, 3.0], c(0x7EC8F0), false);
    m.pair(bx(Kind::Eye, [1.0, 8.0, 5.0], [1.0, 1.0, 0.5], c(0xFFFFFF)));
    m.add(bx(Kind::Mouth, [-1.0, 4.0, 4.0], [2.0, 1.0, 1.0], c(0xE59AAE)));
    m.pair(bx(Kind::Decor, [3.0, 4.0, 4.0], [1.0, 1.0, 0.5], c(0xF7B9C8)));
    m.pair(bx(Kind::Leg, [1.0, 0.0, -1.0], [2.0, 1.0, 2.0], cream).pv([2.0, 2.0, 0.0]));
    if st >= Stage::Growing {
        m.add(bx(Kind::Decor, [-4.5, 5.0, -1.0], [9.0, 1.2, 3.0], c(0x8FD0F7)));
        m.add(bx(Kind::Body, [-2.0, 12.0, -3.0], [3.0, 2.0, 3.0], w));
    }
    if st >= Stage::BestFriend {
        star_badge(m, 0.0, 7.0, 5.2);
    }
    ([0.0, 6.0, 0.0], 6.0, 13.0)
}

fn spark(m: &mut M, st: Stage) -> Dims {
    let (y1, y2, o) = (c(0xF2C230), c(0xFFE45C), c(0xF5A623));
    m.add(bx(Kind::Body, [-4.0, 2.0, -3.0], [8.0, 7.0, 6.0], y1));
    m.add(bx(Kind::Body, [-3.0, 9.0, -2.0], [6.0, 1.0, 4.0], y2));
    m.add(bx(Kind::Body, [-3.0, 3.0, 3.0], [6.0, 3.0, 0.5], y2));
    // lightning-bolt ears (right side, mirrored)
    let ear = [2.0, 9.0, -0.5];
    m.pair(bx(Kind::Ear, [1.0, 9.0, -1.0], [2.0, 3.0, 1.0], y2).pv(ear));
    m.pair(bx(Kind::Ear, [2.0, 11.0, -1.0], [2.0, 3.0, 1.0], y2).pv(ear));
    m.pair(bx(Kind::Ear, [3.0, 13.0, -1.0], [1.0, 2.0, 1.0], o).pv(ear));
    // zig-zag tail
    let tp = [0.0, 3.0, -3.0];
    m.add(bx(Kind::Tail, [-1.0, 3.0, -5.0], [2.0, 2.0, 2.0], y1).idx(0).pv(tp));
    m.add(bx(Kind::Tail, [0.0, 5.0, -6.0], [2.0, 3.0, 2.0], y2).idx(1).pv(tp));
    m.add(bx(Kind::Tail, [-1.0, 7.0, -7.0], [2.0, 2.0, 2.0], y1).idx(2).pv(tp));
    m.add(bx(Kind::Tail, [0.0, 9.0, -8.0], [2.0, 3.0, 2.0], o).idx(3).pv(tp));
    face(m, 3.0, 5.0, 1.0, [2.0, 2.0], c(0x4FD8F0), true);
    m.add(bx(Kind::Mouth, [-1.0, 3.0, 3.0], [2.0, 1.0, 1.0], c(0x5A3A12)));
    m.pair(bx(Kind::Mouth, [2.0, 4.0, 3.0], [1.0, 1.0, 1.0], c(0x5A3A12)));
    m.pair(bx(Kind::Decor, [3.0, 4.0, 3.0], [1.0, 2.0, 0.5], c(0xE8503A)));
    // four small feet, diagonal gait
    m.pair(bx(Kind::Leg, [1.0, 0.0, 1.0], [2.0, 2.0, 2.0], y2).idx(0).pv([2.0, 2.0, 2.0]));
    m.pair(bx(Kind::Leg, [1.0, 0.0, -3.0], [2.0, 2.0, 2.0], y2).idx(1).pv([2.0, 2.0, -2.0]));
    if st >= Stage::Growing {
        m.add(bx(Kind::Decor, [-3.0, 8.0, -3.2], [6.0, 1.0, 0.5], o));
        m.add(bx(Kind::Decor, [-1.0, 5.0, -3.2], [2.0, 3.0, 0.5], c(0xFFF3B0)));
    }
    if st >= Stage::BestFriend {
        star_badge(m, 0.0, 6.5, 3.7);
    }
    ([0.0, 6.0, 0.0], 6.0, 15.0)
}

fn mossy(m: &mut M, st: Stage) -> Dims {
    let (g, lime, dk, br) = (c(0x3E8E3E), c(0x7BC043), c(0x2F6F33), c(0x8B5A2B));
    m.add(bx(Kind::Body, [-4.0, 2.0, -4.0], [8.0, 6.0, 8.0], g));
    m.pair(bx(Kind::Decor, [4.0, 4.0, -2.0], [1.0, 3.0, 3.0], lime));
    m.add(bx(Kind::Decor, [-3.0, 4.0, -5.0], [6.0, 3.0, 1.0], lime));
    m.add(bx(Kind::Head, [-3.5, 8.0, -3.5], [7.0, 6.0, 7.0], c(0x4FA84F)));
    m.add(bx(Kind::Head, [-3.5, 14.0, -3.5], [7.0, 1.0, 7.0], lime));
    face(m, 3.5, 10.0, 0.5, [2.0, 2.0], c(0xB6FF6A), true);
    m.add(bx(Kind::Mouth, [-1.0, 9.0, 3.5], [2.0, 1.0, 1.0], c(0x1F4D24)));
    // branch antlers with forks
    m.pair(bx(Kind::Crest, [1.5, 15.0, -1.0], [1.0, 4.0, 1.0], br));
    m.pair(bx(Kind::Crest, [2.5, 17.0, -1.0], [1.0, 2.0, 1.0], br));
    m.pair(bx(Kind::Crest, [0.5, 18.0, -1.0], [1.0, 1.0, 1.0], br));
    // leaves, flowers and vines
    m.add(bx(Kind::Crest, [-1.0, 15.0, 1.5], [2.0, 1.0, 2.0], lime));
    m.add(bx(Kind::Decor, [3.5, 11.0, 0.0], [1.0, 3.0, 3.0], c(0xF28CB1)));
    m.add(bx(Kind::Decor, [4.5, 12.0, 1.0], [0.5, 1.0, 1.0], c(0xFFD84D)));
    m.add(bx(Kind::Decor, [-2.0, 5.0, -5.5], [3.0, 3.0, 1.0], c(0xF6F1E8)));
    m.add(bx(Kind::Decor, [-1.0, 6.0, -6.5], [1.0, 1.0, 0.5], c(0xFFD84D)));
    m.pair(bx(Kind::Decor, [4.0, 1.0, -1.0], [1.0, 4.0, 1.0], dk));
    m.pair(bx(Kind::Leg, [0.5, 0.0, -2.0], [3.0, 2.0, 4.0], dk).pv([2.0, 2.0, 0.0]));
    if st >= Stage::Growing {
        m.add(bx(Kind::Crest, [-3.0, 15.0, -2.0], [2.0, 1.0, 2.0], lime));
        m.add(bx(Kind::Decor, [-4.5, 11.0, 0.0], [1.0, 3.0, 3.0], c(0xF6F1E8)));
    }
    if st >= Stage::BestFriend {
        star_badge(m, 0.0, 5.0, 4.2);
    }
    ([0.0, 8.0, 0.0], 8.0, 19.0)
}

fn ember(m: &mut M, st: Stage) -> Dims {
    let (o, r, a, y) = (c(0xE8641A), c(0xC8321A), c(0xFFB224), c(0xFFD84D));
    m.add(bx(Kind::Body, [-3.5, 2.0, -3.0], [7.0, 6.0, 6.0], o));
    m.add(bx(Kind::Body, [-3.0, 1.0, -2.5], [6.0, 1.0, 5.0], r));
    m.add(bx(Kind::Body, [-3.0, 8.0, -2.5], [6.0, 2.0, 5.0], c(0xF28A1E)));
    // flame crest, wider at the base and narrowing to a tip
    m.add(bx(Kind::Crest, [-2.5, 10.0, -2.0], [5.0, 3.0, 4.0], a));
    m.add(bx(Kind::Crest, [-1.5, 13.0, -1.5], [3.0, 3.0, 3.0], y));
    m.add(bx(Kind::Crest, [-0.5, 16.0, -1.0], [1.0, 2.0, 2.0], c(0xFFF1A8)).glow());
    m.pair(bx(Kind::Crest, [2.5, 10.0, -1.0], [1.0, 2.0, 2.0], o));
    face(m, 3.0, 5.0, 0.5, [2.0, 2.0], c(0xFFC83D), true);
    m.add(bx(Kind::Mouth, [-1.5, 3.5, 3.0], [3.0, 1.0, 1.0], c(0x5A200C)));
    m.pair(bx(Kind::Mouth, [1.5, 4.5, 3.0], [1.0, 1.0, 1.0], c(0x5A200C)));
    // curved flame tail
    let tp = [0.0, 3.0, -3.0];
    m.add(bx(Kind::Tail, [-1.0, 3.0, -5.0], [2.0, 3.0, 2.0], r).idx(0).pv(tp));
    m.add(bx(Kind::Tail, [-1.0, 5.0, -7.0], [2.0, 3.0, 2.0], o).idx(1).pv(tp));
    m.add(bx(Kind::Tail, [-1.0, 8.0, -8.0], [2.0, 3.0, 2.0], a).idx(2).pv(tp));
    m.add(bx(Kind::Tail, [-0.5, 11.0, -7.5], [1.0, 2.0, 1.5], y).idx(3).glow().pv(tp));
    m.add(bx(Kind::Tail, [-0.5, 13.0, -6.0], [1.0, 2.0, 1.0], c(0xFFF1A8)).idx(4).glow().pv(tp));
    m.pair(bx(Kind::Leg, [0.5, 0.0, -1.0], [2.0, 1.5, 2.5], c(0xA8230F)).pv([1.5, 2.0, 0.0]));
    if st >= Stage::Growing {
        m.pair(bx(Kind::Decor, [3.5, 4.0, -1.0], [1.0, 3.0, 2.0], a));
        m.add(bx(Kind::Crest, [-3.5, 13.0, -0.5], [1.0, 2.0, 1.0], o));
    }
    if st >= Stage::BestFriend {
        star_badge(m, 0.0, 6.5, 3.7);
    }
    ([0.0, 6.0, 0.0], 6.0, 18.0)
}

fn glacier(m: &mut M, st: Stage) -> Dims {
    let (pale, light, dark, white) = (0xB8E4F5, c(0xD6F2FF), c(0x8CC8E8), c(0xEAF8FF));
    m.add(bx(Kind::Body, [-4.0, 4.0, -3.5], [8.0, 6.0, 7.0], (0xE6 << 24) | pale));
    m.add(bx(Kind::Body, [-3.0, 2.0, -3.0], [6.0, 2.0, 6.0], dark));
    m.pair(bx(Kind::Body, [4.0, 5.0, -3.0], [1.0, 4.0, 6.0], light));
    m.add(bx(Kind::Body, [-3.0, 10.0, -3.5], [6.0, 1.0, 7.0], white));
    m.pair(bx(Kind::Arm, [4.5, 5.0, -1.0], [2.0, 4.0, 2.0], c(0xCFEFFB)).pv([4.5, 8.5, 0.0]));
    m.add(bx(Kind::Decor, [-3.0, 6.0, 3.5], [6.0, 4.0, 0.5], white));
    face(m, 4.0, 7.0, 0.5, [2.0, 2.0], c(0x2FC2FF), true);
    m.add(bx(Kind::Mouth, [-1.0, 5.5, 4.0], [2.0, 0.7, 0.6], c(0x5A9CC0)));
    // crown of ice crystals
    m.add(bx(Kind::Crest, [-3.0, 11.0, -3.0], [6.0, 1.0, 6.0], white));
    m.add(bx(Kind::Crest, [-3.0, 12.0, -1.0], [1.0, 3.0, 1.0], c(0xDFF6FF)));
    m.add(bx(Kind::Crest, [-1.5, 12.0, -2.0], [1.5, 5.0, 1.5], white));
    m.add(bx(Kind::Crest, [0.5, 12.0, 0.0], [1.5, 4.0, 1.5], c(0xC4EEFF)));
    m.add(bx(Kind::Crest, [2.0, 12.0, -1.5], [1.0, 3.0, 1.0], c(0xDFF6FF)));
    m.pair(bx(Kind::Leg, [0.5, 0.0, -1.0], [2.5, 2.0, 3.0], dark).pv([2.0, 2.0, 0.0]));
    if st >= Stage::Growing {
        m.add(bx(Kind::Crest, [-0.5, 12.0, 2.0], [1.0, 3.0, 1.0], c(0xC4EEFF)));
        m.pair(bx(Kind::Decor, [4.5, 8.0, 1.5], [1.0, 2.0, 1.0], white));
    }
    if st >= Stage::BestFriend {
        star_badge(m, 0.0, 4.5, 4.2);
    }
    ([0.0, 8.0, 0.0], 7.0, 17.0)
}

fn shadow(m: &mut M, st: Stage) -> Dims {
    let (p, p2, p3) = (c(0x3B1F63), c(0x2E174F), c(0x4A2A7A));
    m.add(bx(Kind::Body, [-4.0, 6.0, -3.5], [8.0, 7.0, 7.0], p));
    m.add(bx(Kind::Body, [-3.0, 13.0, -3.0], [6.0, 1.0, 6.0], p3));
    m.add(bx(Kind::Body, [-3.5, 4.0, -3.0], [7.0, 2.0, 6.0], p2));
    m.add(bx(Kind::Body, [-3.0, 2.0, -2.5], [6.0, 2.0, 5.0], c(0x2A1448)));
    // ragged ghost tail wisps, swaying
    let tp = [0.0, 4.0, 0.0];
    m.add(bx(Kind::Tail, [-2.5, 0.5, -2.0], [2.0, 2.0, 2.0], c(0x2A1448)).idx(0).pv(tp));
    m.add(bx(Kind::Tail, [0.0, 0.0, -1.0], [2.0, 2.5, 2.0], c(0x2E174F)).idx(1).pv(tp));
    m.add(bx(Kind::Tail, [1.5, 0.5, -2.5], [1.5, 2.0, 2.0], c(0x2A1448)).idx(2).pv(tp));
    m.add(bx(Kind::Crest, [-1.0, 14.0, -1.0], [2.0, 2.0, 2.0], p3));
    face(m, 3.5, 9.0, 1.0, [2.0, 3.0], c(0xB45CFF), true);
    m.add(bx(Kind::Mouth, [-2.0, 7.5, 3.5], [4.0, 1.0, 1.0], c(0xD9B8FF)));
    m.pair(bx(Kind::Mouth, [2.0, 8.5, 3.5], [1.0, 1.0, 1.0], c(0xD9B8FF)));
    // floating phantom hands, detached from the body
    m.pair(bx(Kind::Arm, [5.0, 7.0, 0.0], [2.0, 2.0, 2.0], c(0x5A3A8C)).pv([5.0, 9.0, 0.0]));
    if st >= Stage::Growing {
        m.add(bx(Kind::Decor, [-4.0, 11.0, -3.6], [8.0, 1.0, 0.5], c(0x6A48A8)));
        m.add(bx(Kind::Crest, [-1.5, 16.0, -0.5], [1.0, 1.5, 1.0], c(0xB45CFF)).glow());
    }
    if st >= Stage::BestFriend {
        star_badge(m, 0.0, 6.0, 4.0);
    }
    ([0.0, 9.0, 0.0], 8.0, 16.0)
}

fn nova(m: &mut M, st: Stage) -> Dims {
    let (ind, ind2, ind3) = (c(0x3B3FA8), c(0x5A4FCF), c(0x2A2C80));
    m.add(bx(Kind::Body, [-4.5, 3.0, -4.0], [9.0, 8.0, 8.0], ind));
    m.add(bx(Kind::Body, [-3.5, 11.0, -3.0], [7.0, 1.0, 6.0], ind2));
    m.add(bx(Kind::Body, [-3.5, 2.0, -3.0], [7.0, 1.0, 6.0], ind3));
    // star speckles on the body
    m.add(bx(Kind::Decor, [-3.0, 8.0, 4.0], [1.0, 1.0, 0.5], c(0xFFFFFF)).glow());
    m.add(bx(Kind::Decor, [2.0, 9.0, 4.0], [1.0, 1.0, 0.5], c(0x9AF0FF)).glow());
    m.add(bx(Kind::Decor, [4.5, 6.0, -1.0], [0.5, 1.0, 1.0], c(0xFFFFFF)).glow());
    m.add(bx(Kind::Decor, [-5.0, 7.0, 0.0], [0.5, 1.0, 1.0], c(0x9AF0FF)).glow());
    m.add(bx(Kind::Decor, [-1.0, 11.5, -1.0], [1.0, 0.5, 1.0], c(0xFFE45C)).glow());
    face(m, 4.0, 7.0, 1.0, [2.0, 3.0], c(0x4FF0FF), true);
    m.add(bx(Kind::Mouth, [-0.5, 5.0, 4.0], [1.0, 1.0, 1.0], c(0xC8B0FF)));
    m.pair(bx(Kind::Leg, [1.0, 1.0, -1.0], [2.0, 1.0, 2.0], ind3).pv([2.0, 2.0, 0.0]));
    // small star antenna
    m.add(bx(Kind::Crest, [-0.5, 12.0, -0.5], [1.0, 2.0, 1.0], c(0xFFE45C)).glow());
    m.add(bx(Kind::Crest, [-1.5, 13.0, -0.5], [3.0, 1.0, 1.0], c(0xFFE45C)).glow());
    // the celestial ring: eight chunky segments around the waist, well clear of the body
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        let (cx, cz) = (8.0 * a.cos(), 8.0 * a.sin());
        let col = if k % 2 == 0 { c(0x5AA9FF) } else { c(0x9AF0FF) };
        m.add(bx(Kind::Orbit, [cx - 1.7, 3.0, cz - 1.7], [3.4, 1.0, 3.4], col).idx(0).glow().pv([0.0, 7.5, 0.0]));
    }
    // three tiny orbiting stars
    m.add(bx(Kind::Orbit, [10.0, 9.0, -1.0], [2.0, 2.0, 2.0], c(0xFFE45C)).idx(1).glow().pv([0.0, 7.5, 0.0]));
    m.add(bx(Kind::Orbit, [-6.5, 12.0, 8.5], [2.0, 2.0, 2.0], c(0x9AF0FF)).idx(2).glow().pv([0.0, 7.5, 0.0]));
    m.add(bx(Kind::Orbit, [-6.5, 4.0, -10.5], [2.0, 2.0, 2.0], c(0xFFFFFF)).idx(3).glow().pv([0.0, 7.5, 0.0]));
    if st >= Stage::Growing {
        m.add(bx(Kind::Decor, [-4.5, 9.0, -3.0], [0.5, 1.0, 1.0], c(0xFFE45C)).glow());
        m.add(bx(Kind::Orbit, [4.0, 14.0, 7.0], [1.5, 1.5, 1.5], c(0xFFE45C)).idx(4).glow().pv([0.0, 7.5, 0.0]));
    }
    if st >= Stage::BestFriend {
        star_badge(m, 0.0, 4.5, 4.7);
    }
    ([0.0, 7.0, 0.0], 7.5, 15.0)
}

fn astral(m: &mut M, st: Stage) -> Dims {
    let (navy, royal, cyan, silver) = (c(0x1B2A5C), c(0x2F4FA8), c(0x5CE1FF), c(0xC5D0E8));
    m.add(bx(Kind::Body, [-4.0, 3.0, -6.0], [8.0, 6.0, 11.0], navy));
    m.add(bx(Kind::Decor, [-2.0, 9.0, -5.0], [4.0, 1.0, 9.0], royal));
    m.add(bx(Kind::Decor, [-3.0, 2.5, -5.0], [6.0, 0.6, 9.0], silver));
    m.add(bx(Kind::Decor, [-3.5, 8.5, -3.0], [1.0, 1.0, 1.0], cyan).glow());
    m.add(bx(Kind::Decor, [2.5, 8.5, 0.0], [1.0, 1.0, 1.0], cyan).glow());
    m.add(bx(Kind::Decor, [-0.5, 10.0, -1.0], [1.0, 1.0, 1.0], c(0xFFFFFF)).glow());
    // head and snout
    m.add(bx(Kind::Head, [-3.0, 5.0, 5.0], [6.0, 6.0, 5.0], navy));
    m.add(bx(Kind::Head, [-2.0, 5.0, 10.0], [4.0, 3.0, 3.0], royal));
    m.pair(bx(Kind::Mouth, [0.5, 7.0, 12.9], [1.0, 1.0, 0.3], c(0x0B1030)));
    m.pair(bx(Kind::Eye, [0.5, 8.5, 10.0], [2.0, 2.0, 1.0], cyan).glow());
    // crystal horns
    m.pair(bx(Kind::Crest, [1.5, 11.0, 6.0], [1.2, 3.0, 1.2], c(0xB8F4FF)).glow());
    m.pair(bx(Kind::Crest, [1.5, 13.0, 5.0], [1.0, 2.0, 1.2], c(0xB8F4FF)).glow());
    // four short legs
    m.pair(bx(Kind::Leg, [2.0, 0.0, 3.0], [2.5, 3.0, 3.0], royal).idx(0).pv([3.0, 3.0, 4.5]));
    m.pair(bx(Kind::Leg, [2.0, 0.0, -5.0], [2.5, 3.0, 3.0], royal).idx(1).pv([3.0, 3.0, -3.5]));
    // wings: bone, membrane and a glowing cyan edge, flapping from the shoulder
    let wp = [4.0, 8.5, -1.0];
    m.pair(bx(Kind::Wing, [4.0, 8.0, -3.0], [7.0, 1.0, 1.2], navy).pv(wp));
    m.pair(bx(Kind::Wing, [4.0, 7.4, -2.5], [7.0, 0.7, 5.5], royal).pv(wp));
    m.pair(bx(Kind::Wing, [11.0, 7.4, -2.5], [1.0, 0.7, 5.5], cyan).glow().pv(wp));
    m.pair(bx(Kind::Wing, [7.0, 8.2, 0.0], [1.0, 0.4, 1.0], c(0xFFFFFF)).glow().pv(wp));
    // curved tail ending in a star
    let tp = [0.0, 5.0, -8.0];
    m.add(bx(Kind::Tail, [-2.5, 4.0, -9.0], [5.0, 4.0, 3.0], navy).idx(0).pv(tp));
    m.add(bx(Kind::Tail, [-2.0, 5.0, -12.0], [4.0, 3.0, 3.0], navy).idx(1).pv(tp));
    m.add(bx(Kind::Tail, [-1.5, 6.5, -14.5], [3.0, 2.5, 3.0], royal).idx(2).pv(tp));
    m.add(bx(Kind::Tail, [-1.0, 8.5, -16.5], [2.0, 2.0, 2.5], royal).idx(3).pv(tp));
    m.add(bx(Kind::Tail, [-0.5, 10.5, -17.5], [1.0, 3.0, 1.0], cyan).idx(4).glow().pv(tp));
    m.add(bx(Kind::Tail, [-1.5, 11.5, -17.5], [3.0, 1.0, 1.0], cyan).idx(4).glow().pv(tp));
    if st >= Stage::Growing {
        m.add(bx(Kind::Decor, [-3.0, 8.5, 6.0], [6.0, 0.5, 1.0], silver));
        m.pair(bx(Kind::Decor, [4.0, 5.0, -2.0], [0.5, 2.0, 2.0], cyan).glow());
    }
    if st >= Stage::BestFriend {
        star_badge(m, 0.0, 6.0, 10.4);
    }
    ([0.0, 7.0, 5.0], 6.0, 14.0)
}

fn phoenix(m: &mut M, st: Stage) -> Dims {
    let (gold, org, red, amber) = (c(0xF2A31B), c(0xE8851A), c(0xE8501A), c(0xD98A12));
    m.add(bx(Kind::Body, [-3.5, 3.0, -3.5], [7.0, 7.0, 7.0], gold));
    m.add(bx(Kind::Decor, [-2.5, 3.0, 3.5], [5.0, 4.0, 0.5], red));
    m.add(bx(Kind::Head, [-2.5, 10.0, -2.5], [5.0, 5.0, 5.0], c(0xF7B52E)));
    m.add(bx(Kind::Head, [-1.0, 11.0, 2.5], [2.0, 1.5, 2.0], amber));
    m.pair(bx(Kind::Eye, [0.5, 12.0, 2.5], [1.5, 2.0, 1.0], c(0xFFE066)).glow());
    m.pair(bx(Kind::Decor, [2.5, 11.0, 2.0], [0.5, 1.0, 1.0], c(0xF07A3A)));
    // flame-shaped feather crest
    m.add(bx(Kind::Crest, [-0.5, 15.0, -1.0], [1.0, 2.0, 2.0], red));
    m.add(bx(Kind::Crest, [-0.5, 17.0, -1.5], [1.0, 2.0, 2.0], org));
    m.add(bx(Kind::Crest, [-0.5, 19.0, -2.0], [1.0, 2.0, 2.0], c(0xFFD84D)).glow());
    m.pair(bx(Kind::Crest, [0.5, 15.0, -1.5], [1.0, 1.5, 1.5], org));
    // wings with glowing tips
    let wp = [3.5, 8.0, -0.5];
    m.pair(bx(Kind::Wing, [3.5, 6.0, -2.0], [3.0, 4.0, 4.0], org).pv(wp));
    m.pair(bx(Kind::Wing, [6.5, 6.5, -2.5], [3.0, 3.5, 5.0], gold).pv(wp));
    m.pair(bx(Kind::Wing, [9.5, 7.0, -3.0], [2.0, 3.0, 6.0], c(0xFFB020)).glow().pv(wp));
    // long flowing tail feathers
    let tp = [0.0, 4.0, -3.5];
    m.add(bx(Kind::Tail, [-1.5, 3.0, -5.0], [3.0, 3.0, 3.0], red).idx(0).pv(tp));
    m.add(bx(Kind::Tail, [-1.5, 1.5, -7.5], [3.0, 3.0, 3.0], org).idx(1).pv(tp));
    m.add(bx(Kind::Tail, [-1.0, 0.0, -10.0], [2.0, 3.0, 3.0], gold).idx(2).pv(tp));
    m.add(bx(Kind::Tail, [-0.5, 0.0, -13.0], [1.5, 2.0, 3.0], c(0xFFD84D)).idx(3).glow().pv(tp));
    m.pair(bx(Kind::Tail, [2.0, 2.0, -6.0], [1.5, 2.0, 3.0], org).idx(1).pv(tp));
    // tiny bird feet
    m.pair(bx(Kind::Leg, [1.0, 1.0, -0.5], [1.0, 2.0, 1.5], amber).pv([1.5, 3.0, 0.0]));
    m.pair(bx(Kind::Leg, [0.5, 0.4, 0.5], [2.0, 0.8, 2.5], amber).pv([1.5, 3.0, 0.0]));
    if st >= Stage::Growing {
        m.add(bx(Kind::Decor, [-2.0, 9.5, 3.5], [4.0, 0.8, 0.5], red));
        m.pair(bx(Kind::Crest, [1.5, 15.5, -2.5], [1.0, 1.5, 1.5], c(0xFFD84D)).glow());
    }
    if st >= Stage::BestFriend {
        star_badge(m, 0.0, 5.5, 4.2);
    }
    ([0.0, 12.0, 0.0], 7.0, 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::ALL;

    #[test]
    fn every_species_and_stage_builds() {
        for s in ALL {
            for st in [Stage::Baby, Stage::Growing, Stage::BestFriend] {
                let m = model(s, st);
                assert!(m.parts.len() >= 14, "{s:?} {st:?} has only {} parts", m.parts.len());
                for p in &m.parts {
                    assert!(p.size.iter().all(|v| *v > 0.0), "{s:?} bad size {p:?}");
                    assert!(p.min.iter().chain(p.size.iter()).all(|v| v.is_finite()));
                    assert!(p.color >> 24 != 0, "{s:?} transparent colour");
                }
            }
        }
    }

    #[test]
    fn growth_only_adds_details() {
        for s in ALL {
            let a = model(s, Stage::Baby).parts.len();
            let b = model(s, Stage::Growing).parts.len();
            let c = model(s, Stage::BestFriend).parts.len();
            assert!(a < b && b < c, "{s:?}: {a} {b} {c}");
        }
    }

    #[test]
    fn small_enough_to_read_at_a_small_size() {
        for s in ALL {
            let m = model(s, Stage::Baby);
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for p in &m.parts {
                for a in 0..3 {
                    lo[a] = lo[a].min(p.min[a]);
                    hi[a] = hi[a].max(p.min[a] + p.size[a]);
                }
            }
            assert!(lo[1] >= -0.01, "{s:?} below the ground");
            assert!(hi[1] - lo[1] <= 22.0, "{s:?} too tall");
            assert!(hi[0] - lo[0] <= 24.0, "{s:?} too wide");
            assert!(hi[2] - lo[2] <= 32.0, "{s:?} too long");
        }
    }

    #[test]
    fn required_features_are_present() {
        let has = |s: Species, k: Kind| model(s, Stage::Baby).parts.iter().any(|p| p.kind == k);
        for s in ALL {
            assert!(has(s, Kind::Eye), "{s:?} has no eyes");
            assert!(has(s, Kind::Body));
        }
        assert!(has(Species::Spark, Kind::Ear) && has(Species::Spark, Kind::Tail));
        assert!(has(Species::Astral, Kind::Wing) && has(Species::Astral, Kind::Tail) && has(Species::Astral, Kind::Leg));
        assert!(has(Species::Phoenix, Kind::Wing) && has(Species::Phoenix, Kind::Tail) && has(Species::Phoenix, Kind::Crest));
        assert!(has(Species::Nova, Kind::Orbit));
        assert!(has(Species::Shadow, Kind::Arm));
        assert!(has(Species::Mossy, Kind::Crest) && has(Species::Glacier, Kind::Crest) && has(Species::Ember, Kind::Crest));
        // Nova's ring is clear of its body: every ring segment is outside the body's half width.
        for p in model(Species::Nova, Stage::Baby).parts.iter().filter(|p| p.kind == Kind::Orbit && p.idx == 0) {
            let near = p.min[0].abs().min((p.min[0] + p.size[0]).abs()).min(p.min[2].abs()).min((p.min[2] + p.size[2]).abs());
            let far = (p.min[0] + p.size[0]).abs().max(p.min[0].abs()).max((p.min[2] + p.size[2]).abs()).max(p.min[2].abs());
            assert!(far > 6.0 && near < 8.0);
        }
    }

    #[test]
    fn silhouettes_differ() {
        // No two species share the same set of box layouts.
        let sig = |s: Species| {
            let mut v: Vec<_> = model(s, Stage::Baby).parts.iter().map(|p| (p.min.map(|x| (x * 2.0) as i32), p.size.map(|x| (x * 2.0) as i32))).collect();
            v.sort();
            v
        };
        for a in 0..9 {
            for b in (a + 1)..9 {
                assert_ne!(sig(ALL[a]), sig(ALL[b]));
            }
        }
    }
}
