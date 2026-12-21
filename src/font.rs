// 5x7 bitmap pixel font, drawn with rectangles so it stays crisp at any scale.
#![allow(dead_code)]

use macroquad::prelude::*;

pub fn glyph(ch: char) -> Option<&'static str> {
    Some(match ch {
        'A' => ".###./#...#/#...#/#####/#...#/#...#/#...#",
        'B' => "####./#...#/#...#/####./#...#/#...#/####.",
        'C' => ".###./#..../#..../#..../#..../#..../.###.",
        'D' => "####./#...#/#...#/#...#/#...#/#...#/####.",
        'E' => "#####/#..../#..../####./#..../#..../#####",
        'F' => "#####/#..../#..../####./#..../#..../#....",
        'G' => ".###./#..../#..../#.###/#...#/#...#/.###.",
        'H' => "#...#/#...#/#...#/#####/#...#/#...#/#...#",
        'I' => "#####/..#../..#../..#../..#../..#../#####",
        'J' => "..###/...#./...#./...#./...#./#..#./.##..",
        'K' => "#...#/#..#./#.#../##.../#.#../#..#./#...#",
        'L' => "#..../#..../#..../#..../#..../#..../#####",
        'M' => "#...#/##.##/#.#.#/#.#.#/#...#/#...#/#...#",
        'N' => "#...#/##..#/#.#.#/#..##/#...#/#...#/#...#",
        'O' => ".###./#...#/#...#/#...#/#...#/#...#/.###.",
        'P' => "####./#...#/#...#/####./#..../#..../#....",
        'Q' => ".###./#...#/#...#/#...#/#.#.#/#..#./.##.#",
        'R' => "####./#...#/#...#/####./#.#../#..#./#...#",
        'S' => ".####/#..../#..../.###./....#/....#/####.",
        'T' => "#####/..#../..#../..#../..#../..#../..#..",
        'U' => "#...#/#...#/#...#/#...#/#...#/#...#/.###.",
        'V' => "#...#/#...#/#...#/#...#/#...#/.#.#./..#..",
        'W' => "#...#/#...#/#...#/#.#.#/#.#.#/##.##/#...#",
        'X' => "#...#/#...#/.#.#./..#../.#.#./#...#/#...#",
        'Y' => "#...#/#...#/.#.#./..#../..#../..#../..#..",
        'Z' => "#####/....#/...#./..#../.#.../#..../#####",
        '0' => ".###./#...#/#..##/#.#.#/##..#/#...#/.###.",
        '1' => "..#../.##../..#../..#../..#../..#../.###.",
        '2' => ".###./#...#/....#/...#./..#../.#.../#####",
        '3' => "####./....#/....#/.###./....#/....#/####.",
        '4' => "...#./..##./.#.#./#..#./#####/...#./...#.",
        '5' => "#####/#..../####./....#/....#/#...#/.###.",
        '6' => ".###./#..../#..../####./#...#/#...#/.###.",
        '7' => "#####/....#/...#./..#../.#.../.#.../.#...",
        '8' => ".###./#...#/#...#/.###./#...#/#...#/.###.",
        '9' => ".###./#...#/#...#/.####/....#/....#/.###.",
        '.' => "...../...../...../...../...../...../..#..",
        ',' => "...../...../...../...../...../..#../.#...",
        ':' => "...../..#../...../...../...../..#../.....",
        ';' => "...../..#../...../...../...../..#../.#...",
        '!' => "..#../..#../..#../..#../..#../...../..#..",
        '?' => ".###./#...#/....#/...#./..#../...../..#..",
        '-' => "...../...../...../#####/...../...../.....",
        '+' => "...../..#../..#../#####/..#../..#../.....",
        '/' => "....#/....#/...#./..#../.#.../#..../#....",
        '\\' => "#..../#..../.#.../..#../...#./....#/....#",
        '(' => "...#./..#../.#.../.#.../.#.../..#../...#.",
        ')' => ".#.../..#../...#./...#./...#./..#../.#...",
        '[' => ".###./.#.../.#.../.#.../.#.../.#.../.###.",
        ']' => ".###./...#./...#./...#./...#./...#./.###.",
        '%' => "#...#/....#/...#./..#../.#.../#..../#...#",
        '&' => ".##../#..#./#.#../.#.../#.#.#/#..#./.##.#",
        '@' => ".###./#...#/#.###/#.#.#/#.###/#..../.###.",
        '#' => ".#.#./#####/.#.#./#####/.#.#./...../.....",
        '*' => "...../..#../#.#.#/.###./#.#.#/..#../.....",
        '=' => "...../...../#####/...../#####/...../.....",
        '<' => "...#./..#../.#.../#..../.#.../..#../...#.",
        '>' => ".#.../..#../...#./....#/...#./..#../.#...",
        '_' => "...../...../...../...../...../...../#####",
        '\'' => "..#../..#../...../...../...../...../.....",
        '"' => ".#.#./.#.#./...../...../...../...../.....",
        '¡' => "..#../...../..#../..#../..#../..#../..#..",
        '¿' => "..#../...../..#../.#.../#..../#...#/.###.",
        '·' => "...../...../...../..#../...../...../.....",
        ' ' => ".....",
        _ => return None,
    })
}

fn accent_of(ch: char) -> (char, u8) {
    match ch {
        'Á' => ('A', 1),
        'É' => ('E', 1),
        'Í' => ('I', 1),
        'Ó' => ('O', 1),
        'Ú' => ('U', 1),
        'Ñ' => ('N', 2),
        'Ü' => ('U', 3),
        _ => (ch, 0),
    }
}

pub fn draw_raw(s: &str, x: f32, y: f32, color: Color, scale: f32) {
    let mut cx = x;
    for ch in s.chars() {
        if ch == ' ' {
            cx += 4.0 * scale;
            continue;
        }
        let (base, acc) = accent_of(ch);
        if let Some(g) = glyph(base) {
            for (r, row) in g.split('/').enumerate() {
                for (c, b) in row.bytes().enumerate() {
                    if b == b'#' {
                        draw_rectangle(cx + c as f32 * scale, y + r as f32 * scale, scale, scale, color);
                    }
                }
            }
        }
        if acc == 1 {
            draw_rectangle(cx + 2.0 * scale, y - 2.0 * scale, 2.0 * scale, scale, color);
            draw_rectangle(cx + 3.0 * scale, y - 3.0 * scale, scale, scale, color);
        } else if acc == 2 {
            draw_rectangle(cx + scale, y - 2.0 * scale, 3.0 * scale, scale, color);
            draw_rectangle(cx + 2.0 * scale, y - 3.0 * scale, scale, scale, color);
        } else if acc == 3 {
            draw_rectangle(cx + scale, y - 2.0 * scale, scale, scale, color);
            draw_rectangle(cx + 3.0 * scale, y - 2.0 * scale, scale, scale, color);
        }
        cx += 6.0 * scale;
    }
}

pub fn text_width(s: &str, scale: f32) -> f32 {
    let mut w = 0.0;
    for ch in s.chars() {
        w += if ch == ' ' { 4.0 } else { 6.0 } * scale;
    }
    (w - scale).max(0.0)
}

/// Left aligned text. Returns the drawn width.
pub fn text(s: &str, x: f32, y: f32, color: Color, scale: f32) -> f32 {
    let up = s.to_uppercase();
    draw_raw(&up, x.round(), y.round(), color, scale);
    text_width(&up, scale)
}

/// Centered text.
pub fn text_c(s: &str, cx: f32, y: f32, color: Color, scale: f32) -> f32 {
    let up = s.to_uppercase();
    let w = text_width(&up, scale);
    draw_raw(&up, (cx - w * 0.5).round(), y.round(), color, scale);
    w
}

/// Right aligned text.
pub fn text_r(s: &str, rx: f32, y: f32, color: Color, scale: f32) -> f32 {
    let up = s.to_uppercase();
    let w = text_width(&up, scale);
    draw_raw(&up, (rx - w).round(), y.round(), color, scale);
    w
}

/// Left text with 1px outline in 4 directions.
pub fn text_o(s: &str, x: f32, y: f32, color: Color, outline: Color, scale: f32) -> f32 {
    let up = s.to_uppercase();
    let x = x.round();
    let y = y.round();
    draw_raw(&up, x - scale, y, outline, scale);
    draw_raw(&up, x + scale, y, outline, scale);
    draw_raw(&up, x, y - scale, outline, scale);
    draw_raw(&up, x, y + scale, outline, scale);
    draw_raw(&up, x, y, color, scale);
    text_width(&up, scale)
}

/// Centered text with outline.
pub fn text_oc(s: &str, cx: f32, y: f32, color: Color, outline: Color, scale: f32) -> f32 {
    let up = s.to_uppercase();
    let w = text_width(&up, scale);
    let x = (cx - w * 0.5).round();
    let y = y.round();
    draw_raw(&up, x - scale, y, outline, scale);
    draw_raw(&up, x + scale, y, outline, scale);
    draw_raw(&up, x, y - scale, outline, scale);
    draw_raw(&up, x, y + scale, outline, scale);
    draw_raw(&up, x, y, color, scale);
    w
}

/// Left text with drop shadow.
pub fn text_sh(s: &str, x: f32, y: f32, color: Color, shadow: Color, scale: f32) -> f32 {
    let up = s.to_uppercase();
    draw_raw(&up, x.round() + scale, y.round() + scale, shadow, scale);
    draw_raw(&up, x.round(), y.round(), color, scale);
    text_width(&up, scale)
}

/// Centered text with drop shadow.
pub fn text_shc(s: &str, cx: f32, y: f32, color: Color, shadow: Color, scale: f32) -> f32 {
    let up = s.to_uppercase();
    let w = text_width(&up, scale);
    let x = (cx - w * 0.5).round();
    draw_raw(&up, x + scale, y.round() + scale, shadow, scale);
    draw_raw(&up, x, y.round(), color, scale);
    w
}

fn wrap_lines(s: &str, max_w: f32, scale: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
            if text_width(&cand, scale) > max_w && !cur.is_empty() {
                lines.push(cur);
                cur = word.to_string();
            } else {
                cur = cand;
            }
        }
        lines.push(cur);
    }
    lines
}

/// Wrapped paragraph, left aligned. Returns the y after the last line.
pub fn text_wrap(s: &str, x: f32, y: f32, max_w: f32, color: Color, scale: f32, line_h: f32) -> f32 {
    let mut cy = y;
    for line in wrap_lines(s, max_w, scale) {
        text(&line, x, cy, color, scale);
        cy += line_h;
    }
    cy
}

/// Wrapped paragraph, centered. Returns the y after the last line.
pub fn text_wrap_c(s: &str, cx: f32, y: f32, max_w: f32, color: Color, scale: f32, line_h: f32) -> f32 {
    let mut cy = y;
    for line in wrap_lines(s, max_w, scale) {
        text_c(&line, cx, cy, color, scale);
        cy += line_h;
    }
    cy
}
