//! Photo -> self-typing *colour* ASCII portrait. Brighter pixels get denser
//! glyphs, and every glyph keeps the photo's colour (lifted a little so dark
//! areas still read on the #0d1117 background). Each row wipes in
//! left-to-right behind a block cursor, then freezes.

use std::fmt::Write;

use image::imageops::FilterType;

use crate::{escape, is_static, svg_open, Result, BG};

const RAMP: &[u8] = b" .`:-=+*cs#%@"; // sparse -> dense
const COLS: u32 = 100;
const WIDTH: f64 = 370.0;
const CELL_W: f64 = WIDTH / COLS as f64;
const CELL_H: f64 = CELL_W * 1.9; // monospace glyphs are taller than wide
const FONT_SIZE: f64 = CELL_H * 0.92;
const CURSOR: &str = "#c9d1d9";
const ROW_DUR: f64 = 0.5;
const ROW_STAGGER: f64 = 0.045;
const BASE_DELAY: f64 = 0.15;
const CURSOR_FADE: f64 = 0.15;
// calibration knobs: how much to lift dark colours, and glyph contrast
const LIFT: f64 = 1.3;
const LIFT_ADD: f64 = 34.0;
const SATURATE: f64 = 1.75;
const GAMMA: f64 = 0.8;
/// lightest glyph index used, so even shadows draw something the colour can ride on
const MIN_GLYPH: f64 = 4.0;

type Px = (u8, u8, u8);

pub fn run(src: &str) -> Result<()> {
    let img = image::open(src)
        .map_err(|e| format!("{src}: {e} (source-prepped.png is committed in the repo)"))?
        .to_rgb8();
    // rows follow the photo's aspect so nothing is stretched
    let rows_n = ((COLS as f64 * img.height() as f64 / img.width() as f64) / 1.9).round().max(1.0) as u32;
    let small = image::imageops::resize(&img, COLS, rows_n, FilterType::Lanczos3);
    let grid: Vec<Vec<Px>> = small.rows().map(|r| r.map(|p| (p.0[0], p.0[1], p.0[2])).collect()).collect();

    let lum = |p: &Px| 0.2126 * p.0 as f64 + 0.7152 * p.1 as f64 + 0.0722 * p.2 as f64;
    let mut all: Vec<f64> = grid.iter().flatten().map(lum).collect();
    all.sort_by(|a, b| a.total_cmp(b));
    let (lo, hi) = (all[all.len() * 2 / 100], all[all.len() * 98 / 100].max(all[0] + 1.0));

    let height = (rows_n as f64 * CELL_H).round();
    let row_w = COLS as f64 * CELL_W;
    let mut s = svg_open(WIDTH, height) + "\n";
    writeln!(s, r#"<rect width="{WIDTH}" height="{height}" fill="{BG}"/>"#)?;
    for (i, row) in grid.iter().enumerate() {
        let glyphs: Vec<(char, String)> = row
            .iter()
            .map(|p| {
                let t = ((lum(p) - lo) / (hi - lo)).clamp(0.0, 1.0).powf(GAMMA);
                let idx = MIN_GLYPH + t * (RAMP.len() as f64 - 1.0 - MIN_GLYPH);
                (RAMP[idx.round() as usize] as char, lift(*p))
            })
            .collect();
        let top = i as f64 * CELL_H;
        let baseline = top + CELL_H * 0.82;
        let delay = BASE_DELAY + i as f64 * ROW_STAGGER;
        let text = format!(r#"<text x="0" y="{baseline:.2}" font-size="{FONT_SIZE:.2}" textLength="{row_w:.2}" lengthAdjust="spacingAndGlyphs" xml:space="preserve">{}</text>"#, spans(&glyphs));
        if is_static() {
            writeln!(s, "{text}")?;
            continue;
        }
        writeln!(s, r#"<clipPath id="clip{i}"><rect x="0" y="{top:.2}" width="0" height="{CELL_H:.2}"><animate attributeName="width" from="0" to="{row_w:.2}" dur="{ROW_DUR}s" begin="{delay:.3}s" fill="freeze"/></rect></clipPath>"#)?;
        writeln!(s, r#"<g clip-path="url(#clip{i})">{text}</g>"#)?;
        writeln!(s, r#"<rect y="{top:.2}" width="{:.2}" height="{:.2}" fill="{CURSOR}" opacity="0.85"><animate attributeName="x" from="0" to="{row_w:.2}" dur="{ROW_DUR}s" begin="{delay:.3}s" fill="freeze"/><animate attributeName="opacity" from="0.85" to="0" dur="{CURSOR_FADE}s" begin="{:.3}s" fill="freeze"/></rect>"#, CELL_W * 0.9, CELL_H * 0.85, delay + ROW_DUR)?;
    }
    std::fs::write("avi-ascii.svg", s + "</svg>")?;
    println!("wrote avi-ascii.svg ({WIDTH}x{height}, {COLS}x{rows_n} glyphs)");
    Ok(())
}

/// Brighten so shadows stay visible on a dark page; quantised to 4 bits per
/// channel so neighbouring glyphs share a <tspan> and the SVG stays small.
fn lift(p: Px) -> String {
    let (r, g, b) = (p.0 as f64, p.1 as f64, p.2 as f64);
    let grey = (r + g + b) / 3.0;
    let f = |c: f64| {
        let sat = grey + (c - grey) * SATURATE;
        (((sat * LIFT + LIFT_ADD).clamp(0.0, 255.0) as u8) & 0xF0) | 0x08
    };
    format!("#{:02x}{:02x}{:02x}", f(r), f(g), f(b))
}

/// Merge runs of equal colour into one tspan.
fn spans(glyphs: &[(char, String)]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < glyphs.len() {
        let color = &glyphs[i].1;
        let run: String = glyphs[i..].iter().take_while(|g| &g.1 == color).map(|g| g.0).collect();
        i += run.chars().count();
        write!(out, r#"<tspan fill="{color}">{}</tspan>"#, escape(&run)).unwrap();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_merge_runs_and_escape() {
        let g = [('a', "#fff".to_string()), ('<', "#fff".to_string()), ('b', "#000".to_string())];
        assert_eq!(spans(&g), r##"<tspan fill="#fff">a&lt;</tspan><tspan fill="#000">b</tspan>"##);
    }

    #[test]
    fn lift_brightens_and_quantises() {
        assert_eq!(lift((0, 0, 0)), "#282828");
        assert_eq!(lift((255, 255, 255)), "#f8f8f8");
        // saturated red stays red: high R, low G/B
        let red = lift((200, 20, 20));
        assert!(red.starts_with("#f8") && &red[3..] <= "2828", "{red}");
    }
}
