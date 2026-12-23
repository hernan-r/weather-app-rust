use eframe::egui::*;

pub const BACKGROUND: Color32 = Color32::from_rgb(27, 20, 22);
pub const INK: Color32 = Color32::from_rgb(12, 11, 13);
pub const PAPER: Color32 = Color32::from_rgb(255, 243, 224);
pub const FAINT: Color32 = Color32::from_rgb(204, 188, 184);
pub const GRID: Color32 = Color32::from_rgb(74, 45, 49);
pub const RED: Color32 = Color32::from_rgb(255, 64, 68);
pub const CORAL: Color32 = Color32::from_rgb(255, 121, 109);
pub const GOLD: Color32 = Color32::from_rgb(255, 195, 90);
pub const RAIN: Color32 = Color32::from_rgb(135, 211, 232);

pub fn block(p: &Painter, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    p.rect_filled(Rect::from_min_size(pos2(x, y), vec2(w, h)), 0, c);
}
pub fn label(p: &Painter, at: Pos2, align: Align2, s: impl ToString, size: f32, c: Color32) {
    p.text(at, align, s, FontId::monospace(size), c);
}

// Each byte encodes one row of a five-column display glyph.
pub fn pixel(p: &Painter, at: Pos2, s: &str, k: f32, c: Color32) {
    for (i, ch) in s.chars().enumerate() {
        let rows: [u8; 7] = match ch {
            '0' => [14, 17, 19, 21, 25, 17, 14],
            '1' => [4, 12, 4, 4, 4, 4, 14],
            '2' => [14, 17, 1, 2, 4, 8, 31],
            '3' => [30, 1, 1, 14, 1, 1, 30],
            '4' => [2, 6, 10, 18, 31, 2, 2],
            '5' => [31, 16, 16, 30, 1, 1, 30],
            '6' => [14, 16, 16, 30, 17, 17, 14],
            '7' => [31, 1, 2, 4, 8, 8, 8],
            '8' => [14, 17, 17, 14, 17, 17, 14],
            '9' => [14, 17, 17, 15, 1, 1, 14],
            '-' => [0, 0, 0, 31, 0, 0, 0],
            '°' => [6, 9, 6, 0, 0, 0, 0],
            'M' => [17, 27, 21, 21, 17, 17, 17],
            'E' => [31, 16, 16, 30, 16, 16, 31],
            'T' => [31, 4, 4, 4, 4, 4, 4],
            'O' => [14, 17, 17, 17, 17, 17, 14],
            'C' => [15, 16, 16, 16, 16, 16, 15],
            'F' => [31, 16, 16, 30, 16, 16, 16],
            _ => [0; 7],
        };
        for (y, row) in rows.iter().enumerate() {
            for x in 0..5 {
                if row & (16 >> x) != 0 {
                    block(
                        p,
                        at.x + (i * 6 + x) as f32 * k,
                        at.y + y as f32 * k,
                        k,
                        k,
                        c,
                    );
                }
            }
        }
    }
}

pub fn icon(p: &Painter, center: Pos2, code: &str, k: f32) {
    let dot = |x: i32, y: i32, w: i32, h: i32, c| {
        block(
            p,
            center.x + x as f32 * k,
            center.y + y as f32 * k,
            w as f32 * k,
            h as f32 * k,
            c,
        )
    };
    let clear = code.starts_with("01");
    if clear || code.starts_with("02") {
        let a = if clear { 0 } else { 3 };
        let b = if clear { 0 } else { -3 };
        let night = code.ends_with('n');
        for (i, w) in [2, 3, 4, 4, 4, 4, 3, 2].into_iter().enumerate() {
            let width = if night && i < 6 { w - 1 } else { 2 * w };
            dot(
                a - w,
                b + i as i32 - 4,
                width,
                1,
                if night {
                    PAPER
                } else if i >= 5 {
                    CORAL
                } else {
                    GOLD
                },
            );
        }
        if !night {
            for (x, y) in [
                (-7, 0),
                (6, 0),
                (0, -7),
                (0, 6),
                (-5, -5),
                (5, -5),
                (-5, 5),
                (5, 5),
            ] {
                dot(x + a, y + b, 1, 1, GOLD);
            }
        }
    }
    if clear {
        return;
    }
    if code.starts_with("50") {
        for i in 0..4 {
            dot(-7 + i % 2 * 2, -3 + 2 * i, 12, 1, FAINT);
        }
        return;
    }
    for (x, y, w, h) in [
        (-7, 0, 14, 3),
        (-6, -1, 12, 5),
        (-4, -3, 7, 3),
        (-3, -4, 5, 1),
        (3, -2, 2, 2),
    ] {
        dot(x, y, w, h, PAPER);
    }
    dot(-6, 3, 12, 1, FAINT);
    dot(4, 2, 3, 1, FAINT);
    if code.starts_with("11") {
        dot(-1, 3, 3, 2, GOLD);
        dot(-2, 5, 4, 1, GOLD);
        dot(-1, 6, 1, 2, GOLD);
    } else if code.starts_with(['0', '1']) && (code.starts_with("09") || code.starts_with('1')) {
        for x in [-4, 0, 4] {
            if code.starts_with("13") {
                dot(x, 6, 1, 1, PAPER)
            } else {
                dot(x, 5, 1, 2, RAIN);
                dot(x - 1, 7, 1, 1, RAIN)
            }
        }
    }
}

pub fn landscape(p: &Painter, r: Rect, code: &str) {
    let p = &p.with_clip_rect(r);
    let night = code.ends_with('n');
    let bands = if night {
        [0x110e15, 0x23121c, 0x421526, 0x711f30, 0xa32b39]
    } else {
        [0x691426, 0xa21c2e, 0xd72b38, 0xff5142, 0xff9265]
    };
    for (i, v) in bands.into_iter().enumerate() {
        block(
            p,
            r.left(),
            r.top() + i as f32 * 24.,
            r.width(),
            25.,
            Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8),
        );
    }
    for i in 0..24 {
        block(
            p,
            r.left() + ((i * 79) % 251) as f32,
            r.top() + ((i * 43) % 66) as f32,
            3.,
            2.,
            FAINT,
        );
    }
    icon(p, r.center() - vec2(0., 26.), code, 5.);
    for (layer, c) in [
        Color32::from_rgb(91, 24, 37),
        Color32::from_rgb(46, 17, 25),
        INK,
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..=(r.width() / 5.) as i32 {
            let h =
                (i as f32 * 0.19 + layer as f32 * 2.).sin() * 16. + (i as f32 * 0.51).cos() * 5.;
            let y = r.bottom() - 58. + layer as f32 * 20. + (h / 5.).round() * 5.;
            block(p, r.left() + i as f32 * 5., y, 5., 90., c);
        }
    }
    for i in [3, 7, 9, 32, 38, 43] {
        let x = r.left() + i as f32 * 5.;
        for j in 0..5 {
            block(
                p,
                x - 3. * j as f32,
                r.bottom() - 42. + j as f32 * 6.,
                6. + 6. * j as f32,
                7.,
                INK,
            );
        }
        block(p, x, r.bottom() - 15., 6., 15., INK);
    }
}
