//! A label design — text or image, pictograms, frame — rendered to a [`Page`].
//!
//! Layout across the head (top to bottom) is the 96-dot printable band; along
//! the tape the label is `length` dots long. Inside the frame the content row
//! is: `[icon] [separator] text-or-image [separator] [icon]`, or the icons
//! in a row under (or over) the text, see [`IconPlace`].

use crate::Page;
use crate::draw::{Canvas, Rect};
pub use crate::frames::{Category, Frame, FrameStyle};
use crate::page::{DOTS_PER_MM, HEAD_DOTS};
use crate::text::{self, Align, Font};

/// A grayscale picture as the label's content instead of text.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    /// Row-major, 0 = black.
    pub gray: Vec<u8>,
    /// Darker than this prints.
    pub threshold: u8,
    /// Error-diffused grays (photos) instead of the threshold (drawings).
    pub dither: bool,
}

/// Where the pictograms go relative to the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum IconPlace {
    /// Left and right of the text.
    #[default]
    Beside,
    /// In a row under the text, aligned like it.
    Below,
    /// In a row over the text, aligned like it.
    Above,
}

/// Everything that makes up a label.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Label {
    /// Length along the tape, in dots.
    pub length: usize,
    pub text: String,
    pub align: Align,
    /// Fixed font size in dots; `None` fits the text to the space.
    pub size_px: Option<f32>,
    pub icon_left: Option<char>,
    pub icon_right: Option<char>,
    /// Icon size as a fraction of the content height (beside the text; half
    /// of it under or over the text).
    pub icon_scale: f32,
    /// A thin line between icons and text.
    pub separator: bool,
    pub icon_place: IconPlace,
    /// Quarter turns clockwise of the left and right icon.
    pub icon_turn: [u8; 2],
    /// Mirror the left and right icon (left to right, before turning).
    pub icon_flip: [bool; 2],
    pub frame: Frame,
    pub invert: bool,
    /// Blank space at the start and end of the label (the cut edges), dots.
    pub end_margin: f32,
    /// Dots across the printed band: the printer's, not part of the design.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub height: usize,
    /// The user's own pictures used as icons, by their code point (see
    /// [`crate::icons::custom`]): supplied by the app, not part of the design.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub custom_icons: Vec<(char, std::sync::Arc<Picture>)>,
}

impl Default for Label {
    fn default() -> Self {
        Self {
            length: 40 * DOTS_PER_MM,
            text: String::new(),
            align: Align::Center,
            size_px: None,
            icon_left: None,
            icon_right: None,
            icon_scale: 0.9,
            separator: false,
            icon_place: IconPlace::Beside,
            icon_turn: [0; 2],
            icon_flip: [false; 2],
            frame: Frame::default(),
            invert: false,
            end_margin: DEFAULT_END_MARGIN,
            height: HEAD_DOTS,
            custom_icons: Vec::new(),
        }
    }
}

/// Default blank space at each cut edge: 2 mm.
pub const DEFAULT_END_MARGIN: f32 = 2.0 * DOTS_PER_MM as f32;

/// Where things go, for a given length.
struct Layout {
    icons: [Option<(char, Rect)>; 2],
    separators: Vec<Rect>,
    body: Rect,
    /// Width of the icon row under or over the text (0 beside it).
    row: f32,
}

impl Label {
    /// The band height in dots (a deserialized label has none: E16's).
    fn band(&self) -> usize {
        if self.height == 0 { HEAD_DOTS } else { self.height.min(crate::page::MAX_DOTS) }
    }

    fn custom(&self, ch: char) -> Option<&Picture> {
        self.custom_icons.iter().find(|(c, _)| *c == ch).map(|(_, p)| &**p)
    }

    /// Width / height of icon `ch`.
    fn icon_aspect(&self, ch: char) -> f32 {
        match self.custom(ch) {
            Some(p) if p.height > 0 => p.width as f32 / p.height as f32,
            Some(_) => 1.0,
            None => crate::icons::aspect(ch),
        }
    }

    /// Width / height of the icon in slot `i` (0 left, 1 right), turned.
    fn slot_aspect(&self, i: usize, ch: char) -> f32 {
        let a = self.icon_aspect(ch).max(0.1);
        if self.icon_turn[i] % 2 == 1 { 1.0 / a } else { a }
    }

    fn icon_gap(&self) -> f32 {
        self.frame.padding.max(4.0) * if self.separator { 2.0 } else { 1.0 }
    }

    fn layout(&self, content: Rect) -> Layout {
        if self.icon_place != IconPlace::Beside && (self.icon_left.is_some() || self.icon_right.is_some()) {
            return self.stacked(content);
        }
        let side = (content.h() * self.icon_scale.min(1.0)).min(content.w() / 2.0).max(0.0);
        let gap = self.icon_gap();
        let sep_w = self.frame.thickness.clamp(1.0, 3.0);
        let mut body = content;
        let mut icons = [None, None];
        let mut separators = Vec::new();
        // Wide pictograms get their width (at most half the content each),
        // a narrower box then shrinks them in height.
        let size = |i: usize, ch: char| {
            let a = self.slot_aspect(i, ch);
            let w = (side * a).min(content.w() / 2.0);
            (w, w / a)
        };
        if let Some(ch) = self.icon_left {
            let (w, h) = size(0, ch);
            let y0 = content.y0 + (content.h() - h) / 2.0;
            icons[0] = Some((ch, Rect::new(content.x0, y0, content.x0 + w, y0 + h)));
            body.x0 += w + gap;
            if self.separator {
                let x = content.x0 + w + gap / 2.0 - sep_w / 2.0;
                separators.push(Rect::new(x, content.y0, x + sep_w, content.y1));
            }
        }
        if let Some(ch) = self.icon_right {
            let (w, h) = size(1, ch);
            let y0 = content.y0 + (content.h() - h) / 2.0;
            icons[1] = Some((ch, Rect::new(content.x1 - w, y0, content.x1, y0 + h)));
            body.x1 -= w + gap;
            if self.separator {
                let x = content.x1 - w - gap / 2.0 - sep_w / 2.0;
                separators.push(Rect::new(x, content.y0, x + sep_w, content.y1));
            }
        }
        Layout { icons, separators, body, row: 0.0 }
    }

    /// Icons in a strip under or over the text, side by side.
    fn stacked(&self, content: Rect) -> Layout {
        let sep_w = self.frame.thickness.clamp(1.0, 3.0);
        let strip = (content.h() * self.icon_scale * 0.5).max(0.0);
        let gap_v = (content.h() * 0.05).max(2.0) * if self.separator { 2.0 } else { 1.0 };
        let gap_h = self.icon_gap();
        let slots: Vec<(usize, char)> = [self.icon_left, self.icon_right].into_iter().enumerate().filter_map(|(i, c)| Some((i, c?))).collect();
        let mut sizes: Vec<(f32, f32)> = slots.iter().map(|&(i, ch)| (strip * self.slot_aspect(i, ch), strip)).collect();
        // Shrink the row if it is wider than the label.
        let gaps = gap_h * (sizes.len() as f32 - 1.0);
        let total: f32 = sizes.iter().map(|s| s.0).sum::<f32>() + gaps;
        if total > content.w() && total > gaps {
            let k = ((content.w() - gaps) / (total - gaps)).max(0.0);
            sizes.iter_mut().for_each(|s| *s = (s.0 * k, s.1 * k));
        }
        let row: f32 = sizes.iter().map(|s| s.0).sum::<f32>() + gaps;
        let mut x = match self.align {
            Align::Left => content.x0,
            Align::Center => content.x0 + (content.w() - row) / 2.0,
            Align::Right => content.x1 - row,
        };
        let below = self.icon_place == IconPlace::Below;
        let (strip_y0, strip_y1) = if below { (content.y1 - strip, content.y1) } else { (content.y0, content.y0 + strip) };
        let mut icons = [None, None];
        let mut slot = 0;
        for (i, ch) in [self.icon_left, self.icon_right].into_iter().enumerate() {
            if let Some(ch) = ch {
                let (w, h) = sizes[slot];
                slot += 1;
                let y0 = (strip_y0 + strip_y1) / 2.0 - h / 2.0;
                icons[i] = Some((ch, Rect::new(x, y0, x + w, y0 + h)));
                x += w + gap_h;
            }
        }
        let mut body = content;
        let mut separators = Vec::new();
        let sep_y = if below {
            body.y1 = strip_y0 - gap_v;
            strip_y0 - gap_v / 2.0
        } else {
            body.y0 = strip_y1 + gap_v;
            strip_y1 + gap_v / 2.0
        };
        if self.separator {
            separators.push(Rect::new(content.x0, sep_y - sep_w / 2.0, content.x1, sep_y + sep_w / 2.0));
        }
        Layout { icons, separators, body, row }
    }

    /// Render to a printable page. `font` sets the text, `icons` the
    /// pictograms ([`crate::icons::font`]); `picture` replaces the text.
    pub fn render(&self, font: &impl Font, icons: &impl Font, picture: Option<&Picture>) -> Page {
        self.canvas(font, icons, picture).to_page()
    }

    /// The part of a label `width` dots long inside the end margins.
    fn area(&self, width: usize) -> Rect {
        let m = self.end_margin.clamp(0.0, width as f32 / 4.0);
        Rect::new(m, 0.0, width as f32 - m, self.band() as f32)
    }

    pub fn canvas(&self, font: &impl Font, icons: &impl Font, picture: Option<&Picture>) -> Canvas {
        let mut c = Canvas::new(self.length.max(8), self.band());
        let area = self.area(c.width);
        let content = self.frame.draw(&mut c, area, icons);
        let l = self.layout(content);
        for (i, (ch, r)) in l.icons.iter().enumerate().filter_map(|(i, x)| Some((i, (*x)?))) {
            let (turn, flip) = (self.icon_turn[i] % 4, self.icon_flip[i]);
            let draw = |c: &mut Canvas, r: Rect| match self.custom(ch) {
                Some(p) => c.picture(p, r, 0),
                None => crate::icons::draw(c, icons, ch, r),
            };
            if turn == 0 && !flip {
                draw(&mut c, r);
                continue;
            }
            // Drawn upright into a scratch canvas, then turned into place.
            let (w, h) = if turn % 2 == 1 { (r.h(), r.w()) } else { (r.w(), r.h()) };
            let mut s = Canvas::new(w.ceil() as usize + 2, h.ceil() as usize + 2);
            draw(&mut s, Rect::new(1.0, 1.0, 1.0 + w, 1.0 + h));
            c.blit_turned(&s, r.x0.floor() as i32 - 1, r.y0.floor() as i32 - 1, turn, flip);
        }
        for s in &l.separators {
            c.fill_rect(*s, 1.0);
        }
        match picture {
            Some(p) => {
                let align = match self.align {
                    Align::Left => -1,
                    Align::Center => 0,
                    Align::Right => 1,
                };
                c.picture(p, l.body, align);
            }
            None if !self.text.trim().is_empty() => {
                text::draw(&mut c, font, &self.text, l.body, self.size_px, self.align);
            }
            None => {}
        }
        if self.invert {
            c.invert();
        }
        c
    }

    /// The length (in dots) at which the content fits snugly: text at its
    /// set size (or as large as the height allows), plus icons and frame.
    pub fn natural_length(&self, font: &impl Font, icons: &impl Font, picture: Option<&Picture>) -> usize {
        // The frame's horizontal overhead does not depend on the length.
        const PROBE: usize = 2000;
        let mut probe = Canvas::new(PROBE, self.band());
        let area = Rect::new(self.end_margin, 0.0, PROBE as f32 - self.end_margin, self.band() as f32);
        let content = self.frame.draw(&mut probe, area, icons);
        let l = self.layout(content);
        let overhead = PROBE as f32 - l.body.w();
        let mut body = match picture {
            Some(p) if p.height > 0 => p.width as f32 * l.body.h() / p.height as f32,
            Some(_) => 0.0,
            None if self.text.trim().is_empty() => 0.0,
            None => {
                let size = self.size_px.unwrap_or_else(|| text::fit_size(font, &self.text, f32::MAX / 4.0, l.body.h()));
                text::measure(font, &self.text, size).0
            }
        };
        body = body.max(l.row);
        (overhead + body + 2.0).ceil().max(self.band() as f32 / 2.0) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons;

    fn font() -> Option<crate::text::FontVec> {
        let data = std::fs::read("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf").ok()?;
        crate::text::load_font(data, 0).ok()
    }

    #[test]
    fn every_frame_style_renders_inside_the_page() {
        let icon_font = icons::font();
        for &style in FrameStyle::ALL {
            let label = Label {
                length: 320,
                frame: Frame { style, ..Frame::default() },
                icon_left: Some('\u{f015}'),
                ..Label::default()
            };
            let c = label.canvas(&icon_font, &icon_font, None);
            let inked = (0..c.height).flat_map(|y| (0..c.width).map(move |x| (x, y))).filter(|&(x, y)| c.get(x, y) >= 0.5).count();
            assert!(inked > 100, "{style:?} drew only {inked} dots");
            if style != FrameStyle::None {
                // The frame keeps its margins: outermost rows and the end margins stay blank.
                assert!((0..c.width).all(|x| c.get(x, 0) < 0.5), "{style:?} touches the top edge");
                let m = DEFAULT_END_MARGIN as usize;
                for x in (0..m).chain(c.width - m..c.width) {
                    assert!((0..c.height).all(|y| c.get(x, y) < 0.5), "{style:?} draws into the end margin at x={x}");
                }
            }
        }
    }

    #[test]
    fn custom_pictures_work_as_icons() {
        // A wide picture: black left half, mid gray right half.
        let (w, h) = (60, 20);
        let gray = (0..w * h).map(|i| if i % w < w / 2 { 0 } else { 128 }).collect();
        let mut pic = Picture { width: w, height: h, gray, threshold: 128, dither: false };
        let ch = icons::custom(3);
        let label = |pic: &Picture| Label {
            length: 800,
            icon_left: Some(ch),
            custom_icons: vec![(ch, std::sync::Arc::new(pic.clone()))],
            ..Label::default()
        };
        let i = icons::font();
        let c = label(&pic).canvas(&i, &i, None);
        let ink = |c: &Canvas, x0: usize, x1: usize| (x0..x1).flat_map(|x| (0..c.height).map(move |y| (x, y))).filter(|&(x, y)| c.get(x, y) >= 0.5).count();
        // Laid out with its 3:1 aspect: ~86 dots high -> ~258 wide, from the end margin.
        let m = DEFAULT_END_MARGIN as usize;
        let solid = ink(&c, m + 10, m + 100);
        assert!(solid > 80 * 80, "black half: {solid}");
        // Thresholded at 128 the gray half stays white, dithered it is about half black.
        let right = ink(&c, m + 150, m + 240);
        assert!(right < 100, "thresholded gray: {right}");
        pic.dither = true;
        let c = label(&pic).canvas(&i, &i, None);
        let right = ink(&c, m + 150, m + 240) as f32 / (90.0 * 86.0);
        assert!((0.35..0.65).contains(&right), "dithered gray covers {right}");
    }

    #[test]
    fn icons_turn_and_mirror() {
        // A square picture, black on its left half.
        let gray = (0..40 * 40).map(|i| if i % 40 < 20 { 0 } else { 255 }).collect();
        let pic = Picture { width: 40, height: 40, gray, threshold: 128, dither: false };
        let ch = icons::custom(1);
        let i = icons::font();
        let ink = |turn: u8, flip: bool| {
            let l = Label {
                length: 400,
                icon_left: Some(ch),
                icon_turn: [turn, 0],
                icon_flip: [flip, false],
                custom_icons: vec![(ch, std::sync::Arc::new(pic.clone()))],
                ..Label::default()
            };
            let lay = l.layout(l.frame.draw(&mut Canvas::new(400, HEAD_DOTS), l.area(400), &i));
            let r = lay.icons[0].unwrap().1;
            let c = l.canvas(&i, &i, None);
            let (cx, cy) = ((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0);
            let at = |x: f32, y: f32| c.get(x as usize, y as usize) >= 0.5;
            let q = r.w() / 4.0;
            // left, right, top, bottom
            [at(cx - q, cy), at(cx + q, cy), at(cx, cy - q), at(cx, cy + q)]
        };
        assert_eq!(ink(0, false), [true, false, false, false]);
        assert_eq!(ink(0, true), [false, true, false, false]);
        assert_eq!(ink(1, false)[2..], [true, false]);
        assert_eq!(ink(2, false)[..2], [false, true]);
        assert_eq!(ink(3, false)[2..], [false, true]);
        assert_eq!(ink(1, true)[2..], [false, true]);
    }

    #[test]
    fn icons_can_sit_under_or_over_the_text() {
        let Some(f) = font() else { return };
        let i = icons::font();
        let base = Label { length: 400, text: "M6".into(), icon_left: Some('\u{f015}'), icon_right: Some('\u{f004}'), ..Label::default() };
        let rows = |l: &Label| {
            let c = l.canvas(&f, &i, None);
            (0..c.height).map(|y| (0..c.width).filter(|&x| c.get(x, y) >= 0.5).count()).collect::<Vec<_>>()
        };
        let ink_in = |r: &[usize], y0: usize, y1: usize| r[y0..y1].iter().sum::<usize>();
        let h = HEAD_DOTS;
        for (place, icons_low) in [(IconPlace::Below, true), (IconPlace::Above, false)] {
            let l = Label { icon_place: place, ..base.clone() };
            let lay = l.layout(l.frame.draw(&mut Canvas::new(400, h), l.area(400), &i));
            let [Some((_, a)), Some((_, b))] = lay.icons else { panic!("both icons placed") };
            // Side by side, centred like the text, on one side of it.
            assert!(a.x1 <= b.x0 && (a.y0 - b.y0).abs() < 0.5, "{a:?} {b:?}");
            assert!(((a.x0 + b.x1) / 2.0 - 200.0).abs() < 1.0, "row centred: {a:?} {b:?}");
            if icons_low { assert!(a.y0 >= lay.body.y1) } else { assert!(a.y1 <= lay.body.y0) }
            assert!(lay.body.w() > 300.0, "text keeps the full width");
            let r = rows(&l);
            assert!(ink_in(&r, 0, h / 2) > 0 && ink_in(&r, h / 2, h) > 0);
        }
        // Beside stays as it was.
        let lay = base.layout(base.frame.draw(&mut Canvas::new(400, h), base.area(400), &i));
        assert!(lay.body.w() < 300.0 && lay.row == 0.0);
    }

    #[test]
    fn natural_length_grows_with_text_and_icons() {
        let Some(f) = font() else { return };
        let short = Label { text: "Hi".into(), ..Label::default() };
        let long = Label { text: "Hallo Welt".into(), ..Label::default() };
        let with_icon = Label { icon_left: Some('\u{f015}'), ..long.clone() };
        let i = icons::font();
        let (a, b, c) = (short.natural_length(&f, &i, None), long.natural_length(&f, &i, None), with_icon.natural_length(&f, &i, None));
        assert!(a < b && b < c, "{a} {b} {c}");
        // The fitted text must then fit without shrinking much.
        let fitted = Label { length: b, ..long };
        let page = fitted.render(&f, &icons::font(), None);
        let first = (0..page.width()).find(|&x| (0..HEAD_DOTS).any(|y| page.get(x, y))).unwrap();
        assert!(first < DEFAULT_END_MARGIN as usize + 16, "text starts at {first}");
        assert!(first >= DEFAULT_END_MARGIN as usize, "text inside the end margin: {first}");
    }
}
