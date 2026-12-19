//! Geometry of the PET ADVENTURES screen and text wrapping, free of game types.

pub const BASE_W: f32 = 360.0;
pub const BASE_H: f32 = 222.0;
pub const FOOTER_H: f32 = 24.0;
pub const TABS: usize = 6;
pub const TAB_NAMES: [&str; TABS] = ["Collection", "Equipped", "Journal", "Settings", "Presets", "About"];

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub s: f32,
    pub panel: [f32; 4],
    pub title: [f32; 4],
    pub tabs_x: f32,
    pub tabs_w: f32,
    pub tabs_y: f32,
    pub tab_h: f32,
    pub content: [f32; 4],
    pub footer: [f32; 4],
    /// Where the rename text field goes (vanilla fields are 20 high).
    pub field: [f32; 4],
    pub label_x: f32,
}

pub fn inside([x, y, w, h]: [f32; 4], [px, py]: [f32; 2]) -> bool {
    px >= x && px < x + w && py >= y && py < y + h
}

impl Layout {
    pub fn new([sw, sh]: [f32; 2]) -> Self {
        let fit = (sw * 0.97 / BASE_W).min(sh * 0.97 / BASE_H);
        let s = fit.clamp(0.1, 1.6);
        let (w, h) = (BASE_W * s, BASE_H * s);
        let panel = [((sw - w) / 2.0).floor(), ((sh - h) / 2.0).floor(), w, h];
        let title_h = 18.0 * s;
        let pad = 4.0 * s;
        let tabs_w = 64.0 * s;
        let footer = [panel[0], panel[1] + h - FOOTER_H, w, FOOTER_H];
        let tabs_y = panel[1] + title_h + pad;
        let avail = h - title_h - FOOTER_H - 2.0 * pad;
        let tab_h = (avail / TABS as f32).floor().max(4.0);
        let content = [panel[0] + tabs_w + 2.0 * pad, tabs_y, w - tabs_w - 3.0 * pad, avail];
        let label_w = 78.0 * s.min(1.0);
        let field = [footer[0] + 6.0 + label_w, footer[1] + 2.0, (w - label_w - 12.0).max(40.0), 20.0];
        Self { s, panel, title: [panel[0], panel[1], w, title_h], tabs_x: panel[0] + pad, tabs_w, tabs_y, tab_h, content, footer, field, label_x: footer[0] + 6.0 }
    }

    pub fn tab_rect(&self, i: usize) -> [f32; 4] {
        [self.tabs_x, self.tabs_y + self.tab_h * i as f32, self.tabs_w, self.tab_h - 2.0 * self.s]
    }

    pub fn close_rect(&self) -> [f32; 4] {
        let size = self.title[3] - 3.0 * self.s;
        [self.panel[0] + self.panel[2] - size - 3.0 * self.s, self.panel[1] + 1.5 * self.s, size, size]
    }
}

pub fn clamp_scroll(scroll: f32, total: f32, view: f32) -> f32 {
    scroll.clamp(0.0, (total - view).max(0.0))
}

/// Greedy word wrap. `measure` returns the pixel width of a string. Words wider than the line
/// are split by character, so nothing can overflow.
pub fn wrap(text: &str, max_w: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        loop {
            let cand = if cur.is_empty() { word.clone() } else { format!("{cur} {word}") };
            if measure(&cand) <= max_w {
                cur = cand;
                break;
            }
            if !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                continue;
            }
            // a single word too wide: split off as many chars as fit
            let mut cut = 0;
            for (i, c) in word.char_indices() {
                if measure(&word[..i + c.len_utf8()]) > max_w {
                    break;
                }
                cut = i + c.len_utf8();
            }
            if cut == 0 {
                cut = word.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            }
            lines.push(word[..cut].to_string());
            word = word[cut..].to_string();
            if word.is_empty() {
                break;
            }
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_every_plausible_screen() {
        for size in [[320.0, 180.0], [427.0, 240.0], [640.0, 360.0], [854.0, 480.0], [360.0, 640.0], [200.0, 300.0], [1920.0, 1080.0]] {
            let l = Layout::new(size);
            let p = l.panel;
            assert!(p[0] >= 0.0 && p[1] >= 0.0 && p[0] + p[2] <= size[0] + 0.5 && p[1] + p[3] <= size[1] + 0.5, "{size:?} {p:?}");
            let c = l.content;
            assert!(c[2] > 20.0 && c[3] > 20.0, "{size:?} content {c:?}");
            assert!(c[0] >= p[0] && c[0] + c[2] <= p[0] + p[2] + 0.01 && c[1] + c[3] <= l.footer[1] + 0.01);
            assert!(l.field[0] >= p[0] && l.field[0] + l.field[2] <= p[0] + p[2] + 0.01, "{size:?} field {:?}", l.field);
            assert!(l.field[1] + l.field[3] <= p[1] + p[3] + 0.01);
            for i in 0..TABS {
                let t = l.tab_rect(i);
                assert!(t[1] + t[3] <= l.footer[1] + 0.01 && t[3] > 0.0);
            }
        }
    }

    #[test]
    fn close_button_is_inside_the_title_bar() {
        let l = Layout::new([640.0, 360.0]);
        let c = l.close_rect();
        assert!(inside(l.title, [c[0] + 1.0, c[1] + 1.0]));
        assert!(!inside(l.title, [c[0] + c[2] + 50.0, c[1]]));
    }

    #[test]
    fn scroll_is_clamped() {
        assert_eq!(clamp_scroll(-5.0, 100.0, 50.0), 0.0);
        assert_eq!(clamp_scroll(80.0, 100.0, 50.0), 50.0);
        assert_eq!(clamp_scroll(10.0, 30.0, 50.0), 0.0);
    }

    fn m(s: &str) -> f32 {
        s.chars().count() as f32 * 5.0
    }

    #[test]
    fn wrap_basic() {
        let l = wrap("the quick brown fox jumps", 60.0, &m);
        assert!(l.iter().all(|x| m(x) <= 60.0), "{l:?}");
        assert_eq!(l.join(" "), "the quick brown fox jumps");
    }

    #[test]
    fn wrap_splits_giant_words_and_handles_empty() {
        let l = wrap("supercalifragilistic", 30.0, &m);
        assert!(l.len() > 2 && l.iter().all(|x| m(x) <= 30.0));
        assert_eq!(l.concat(), "supercalifragilistic");
        assert!(wrap("", 30.0, &m).is_empty());
        // width smaller than one glyph must still terminate
        let t = wrap("abc", 1.0, &m);
        assert_eq!(t.concat(), "abc");
    }
}
