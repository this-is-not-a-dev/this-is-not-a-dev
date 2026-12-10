//! Prepped grayscale photo -> self-typing monochrome ASCII portrait.
//! Each row wipes in left-to-right behind a block cursor, then freezes.

use std::fmt::Write;

use image::imageops::FilterType;

use crate::{escape, is_static, svg_open, Result, BG};

const RAMP: &[u8] = b" .`:-=+*cs#%@"; // leading space clears the background
const COLS: u32 = 100;
const ROWS: u32 = 53;
const WIDTH: f64 = 370.0;
const CELL_W: f64 = WIDTH / COLS as f64;
const CELL_H: f64 = CELL_W * 1.9; // monospace glyphs are taller than wide
const FONT_SIZE: f64 = CELL_H * 0.92;
const TEXT: &str = "#c9d1d9";
const ROW_DUR: f64 = 0.5;
const ROW_STAGGER: f64 = 0.045;
const BASE_DELAY: f64 = 0.15;
const CURSOR_FADE: f64 = 0.15;

pub fn run(src: &str) -> Result<()> {
    let img = image::open(src)
        .map_err(|e| format!("{src}: {e} (source-prepped.png is committed in the repo)"))?
        .to_luma8();
    let small = image::imageops::resize(&img, COLS, ROWS, FilterType::Lanczos3);
    let rows: Vec<String> = small
        .rows()
        .map(|row| {
            row.map(|p| {
                let i = ((255 - p.0[0]) as f64 / 255.0 * (RAMP.len() - 1) as f64).round() as usize;
                RAMP[i] as char
            })
            .collect()
        })
        .collect();

    let height = (ROWS as f64 * CELL_H).round();
    let row_w = COLS as f64 * CELL_W;
    let mut s = svg_open(WIDTH, height) + "\n";
    writeln!(s, r#"<rect width="{WIDTH}" height="{height}" fill="{BG}"/>"#)?;
    for (i, row) in rows.iter().enumerate() {
        let top = i as f64 * CELL_H;
        let baseline = top + CELL_H * 0.82;
        let delay = BASE_DELAY + i as f64 * ROW_STAGGER;
        let text = format!(r#"<text x="0" y="{baseline:.2}" font-size="{FONT_SIZE:.2}" fill="{TEXT}" textLength="{row_w:.2}" lengthAdjust="spacingAndGlyphs" xml:space="preserve">{}</text>"#, escape(row));
        if is_static() {
            writeln!(s, "{text}")?;
            continue;
        }
        writeln!(s, r#"<clipPath id="clip{i}"><rect x="0" y="{top:.2}" width="0" height="{CELL_H:.2}"><animate attributeName="width" from="0" to="{row_w:.2}" dur="{ROW_DUR}s" begin="{delay:.3}s" fill="freeze"/></rect></clipPath>"#)?;
        writeln!(s, r#"<g clip-path="url(#clip{i})">{text}</g>"#)?;
        writeln!(s, r#"<rect y="{top:.2}" width="{:.2}" height="{:.2}" fill="{TEXT}" opacity="0.85"><animate attributeName="x" from="0" to="{row_w:.2}" dur="{ROW_DUR}s" begin="{delay:.3}s" fill="freeze"/><animate attributeName="opacity" from="0.85" to="0" dur="{CURSOR_FADE}s" begin="{:.3}s" fill="freeze"/></rect>"#, CELL_W * 0.9, CELL_H * 0.85, delay + ROW_DUR)?;
    }
    std::fs::write("avi-ascii.svg", s + "</svg>")?;
    println!("wrote avi-ascii.svg ({WIDTH}x{height})");
    Ok(())
}
