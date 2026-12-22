//! Render every frame style and every pictogram into PNG contact sheets:
//! `cargo run -p katasymbol-core --example sheet -- OUT_DIR [font.ttf]`
//! writes `frames.png`, `icons.png`, `pictos.png`, `screws.png` and `placement.png`.
use katasymbol_core::draw::{Canvas, Rect};
use katasymbol_core::icons;
use katasymbol_core::label::{Category, Frame, FrameStyle, IconPlace, Label};
use katasymbol_core::page::HEAD_DOTS;
use katasymbol_core::text;

fn save(pages: &[Canvas], cols: usize, path: &str) {
    let (w, gap) = (pages.iter().map(|p| p.width).max().unwrap(), 12usize);
    let rows = pages.len().div_ceil(cols);
    let h = pages.iter().map(|p| p.height).max().unwrap();
    let (iw, ih) = (cols * (w + gap) + gap, rows * (h + gap) + gap);
    let mut img = image::GrayImage::from_pixel(iw as u32, ih as u32, image::Luma([170]));
    for (n, p) in pages.iter().enumerate() {
        let (ox, oy) = (gap + (n % cols) * (w + gap), gap + (n / cols) * (h + gap));
        for x in 0..p.width {
            for y in 0..p.height {
                img.put_pixel((ox + x) as u32, (oy + y) as u32, image::Luma([if p.get(x, y) >= 0.5 { 0 } else { 255 }]));
            }
        }
    }
    img.save(path).unwrap();
    println!("{path}");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| ".".into());
    let font_path = args.next().unwrap_or_else(|| "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf".into());
    let font = text::load_font(std::fs::read(font_path).unwrap(), 0).unwrap();
    let icon_font = icons::font();

    let mut frames = Vec::new();
    for cat in Category::ALL {
        for style in FrameStyle::in_category(cat) {
            let label = Label {
                length: 400,
                text: style.name().into(),
                frame: Frame { style, ..Frame::default() },
                ..Label::default()
            };
            frames.push(label.canvas(&font, &icon_font, None));
        }
    }
    save(&frames, 3, &format!("{dir}/frames.png"));

    // Icons: 12 per strip of 96 dots.
    let mut strips = Vec::new();
    for g in icons::groups() {
        for chunk in g.icons.chunks(10) {
            let mut c = Canvas::for_page(10 * 60);
            for (k, ic) in chunk.iter().enumerate() {
                let x = k as f32 * 60.0;
                icons::draw(&mut c, &icon_font, ic.ch, Rect::new(x + 4.0, 8.0, x + 56.0, 60.0));
                text::draw(&mut c, &font, ic.name, Rect::new(x, 66.0, x + 58.0, 92.0), Some(9.0), text::Align::Center);
            }
            strips.push(c);
        }
    }
    let _ = HEAD_DOTS;

    // Hand-drawn pictograms, large: 6 per strip, 96 dots each.
    let mut big = Vec::new();
    for (_, ps) in katasymbol_core::pictos::GROUPS {
        // Wide pictograms one per strip at full height, square ones six.
        let per = if ps.iter().any(|p| p.aspect > 1.5) { 2 } else { 6 };
        for chunk in ps.chunks(per) {
            let cell = 600.0 / per as f32;
            let mut c = Canvas::for_page(600);
            for (k, p) in chunk.iter().enumerate() {
                let x = k as f32 * cell;
                icons::draw(&mut c, &icon_font, p.ch, Rect::new(x + 2.0, 0.0, x + cell - 2.0, 96.0));
            }
            big.push(c);
        }
    }
    save(&big, 1, &format!("{dir}/pictos.png"));

    // Screw labels at print resolution, as they come out of the printer.
    let mut screws = Vec::new();
    for p in katasymbol_core::pictos::SCREWS.iter().chain(katasymbol_core::pictos::HEADS.iter().take(6)) {
        let length = if p.aspect > 1.5 { 480 } else { 320 };
        let label = Label { length, text: "M4×20".into(), icon_left: Some(p.ch), ..Label::default() };
        screws.push(label.canvas(&font, &icon_font, None));
    }
    save(&screws, 2, &format!("{dir}/screws.png"));

    // Icon placement: beside, under and over the text, on E16 and 12 mm Brother tape.
    let mut places = Vec::new();
    for height in [HEAD_DOTS, 70] {
        for (place, sep, align, right) in [
            (IconPlace::Beside, false, text::Align::Center, false),
            (IconPlace::Below, false, text::Align::Center, false),
            (IconPlace::Below, true, text::Align::Center, true),
            (IconPlace::Above, false, text::Align::Left, true),
        ] {
            let label = Label {
                length: 300,
                height,
                text: "M6×30".into(),
                icon_left: Some('\u{e044}'),
                icon_right: right.then_some('\u{e047}'),
                icon_place: place,
                separator: sep,
                align,
                ..Label::default()
            };
            places.push(label.canvas(&font, &icon_font, None));
        }
    }
    save(&places, 4, &format!("{dir}/placement.png"));
    save(&strips, 2, &format!("{dir}/icons.png"));
}
