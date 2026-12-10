//! Top-languages card built from the GitHub API (bytes per language across
//! public, non-fork repos). Replaces the dead github-readme-stats card.

use std::collections::HashMap;
use std::fmt::Write;

use serde_json::Value;

use crate::{escape, http_get, is_static, svg_open, Result, ACCENT, BG, USERNAME};

const WIDTH: f64 = 860.0;
const TOP: usize = 10;
const PINNED: &str = "Rust";
const FG_DIM: &str = "#8b949e";
const TEXT: &str = "#e6edf3";

/// linguist colors for the languages that actually show up here
fn color(lang: &str) -> &'static str {
    match lang {
        "Rust" => "#dea584",
        "Python" => "#3572A5",
        "TypeScript" => "#3178c6",
        "JavaScript" => "#f1e05a",
        "HTML" => "#e34c26",
        "CSS" => "#663399",
        "Solidity" => "#AA6746",
        "Shell" => "#89e051",
        "Jupyter Notebook" => "#DA5B0B",
        "Go" => "#00ADD8",
        "C++" => "#f34b7d",
        "C" => "#555555",
        "Java" => "#b07219",
        "Dockerfile" => "#384d54",
        "Swift" => "#F05138",
        "Kotlin" => "#A97BFF",
        "Dart" => "#00B4AB",
        "MDX" => "#fcb32c",
        "SCSS" => "#c6538c",
        "Vue" => "#41b883",
        _ => "#6e7681",
    }
}

pub fn run() -> Result<()> {
    let mut totals: HashMap<String, u64> = HashMap::new();
    for page in 1.. {
        let repos: Vec<Value> = serde_json::from_str(&http_get(&format!(
            "https://api.github.com/users/{USERNAME}/repos?per_page=100&type=owner&page={page}"
        ))?)?;
        if repos.is_empty() {
            break;
        }
        for r in repos.iter().filter(|r| r["fork"] == false && r["archived"] == false) {
            let Some(url) = r["languages_url"].as_str() else { continue };
            let langs: HashMap<String, u64> = serde_json::from_str(&http_get(url)?)?;
            for (l, b) in langs {
                *totals.entry(l).or_default() += b;
            }
        }
    }
    let ranked = rank(totals);
    if ranked.is_empty() {
        return Err("no language data returned".into());
    }
    std::fs::write("langs.svg", render(&ranked))?;
    println!("wrote langs.svg ({} languages)", ranked.len());
    Ok(())
}

/// Top N by bytes as (name, percent); everything else folds into "Other".
pub fn rank(totals: HashMap<String, u64>) -> Vec<(String, f64)> {
    let sum: u64 = totals.values().sum();
    if sum == 0 {
        return vec![];
    }
    let mut v: Vec<(String, u64)> = totals.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    // Rust is the profile's own language: keep it visible (real %) even if outside the top N
    if let Some(i) = v.iter().position(|x| x.0 == PINNED).filter(|&i| i >= TOP) {
        let rust = v.remove(i);
        v.insert(TOP - 1, rust);
    }
    let rest: u64 = v.iter().skip(TOP).map(|x| x.1).sum();
    let mut out: Vec<(String, f64)> = v.into_iter().take(TOP).map(|(l, b)| (l, b as f64 * 100.0 / sum as f64)).collect();
    if rest > 0 {
        out.push(("Other".into(), rest as f64 * 100.0 / sum as f64));
    }
    out
}

fn render(langs: &[(String, f64)]) -> String {
    let (m, bar_y, bar_h) = (24.0, 52.0, 12.0);
    let rows = langs.len().div_ceil(2) as f64;
    let height = bar_y + bar_h + 28.0 + rows * 26.0 + 10.0;
    let anim = !is_static();
    let mut s = svg_open(WIDTH, height) + "\n";
    writeln!(s, r#"<rect width="{WIDTH}" height="{height}" fill="{BG}"/><clipPath id="bar"><rect x="{m}" y="{bar_y}" width="{}" height="{bar_h}" rx="6"/></clipPath>"#, WIDTH - 2.0 * m).unwrap();
    writeln!(s, r#"<text x="{m}" y="30" font-size="14" font-weight="700" fill="{ACCENT}">mantej@github ~ $ tokei --sort bytes ~/repos</text>"#).unwrap();

    let mut x = m;
    let full = WIDTH - 2.0 * m;
    s += r#"<g clip-path="url(#bar)">"#;
    for (i, (l, pct)) in langs.iter().enumerate() {
        let w = full * pct / 100.0;
        let grow = if anim { format!(r#"<animate attributeName="width" from="0" to="{w:.2}" dur="0.5s" begin="{:.2}s" fill="freeze"/>"#, 0.2 + i as f64 * 0.12) } else { String::new() };
        let w0 = if anim { 0.0 } else { w };
        write!(s, r#"<rect x="{x:.2}" y="{bar_y}" width="{w0:.2}" height="{bar_h}" fill="{}">{grow}</rect>"#, color(l)).unwrap();
        x += w;
    }
    s += "</g>\n";

    let col_w = (WIDTH - 2.0 * m) / 2.0;
    for (i, (l, pct)) in langs.iter().enumerate() {
        let cx = m + (i % 2) as f64 * col_w;
        let cy = bar_y + bar_h + 34.0 + (i / 2) as f64 * 26.0;
        let fade = if anim { format!(r#" opacity="0"><animate attributeName="opacity" from="0" to="1" dur="0.4s" begin="{:.2}s" fill="freeze"/"#, 0.3 + i as f64 * 0.08) } else { String::new() };
        let weight = if l == "Rust" { "700" } else { "400" };
        writeln!(s, r#"<g{fade}><circle cx="{:.1}" cy="{:.1}" r="5" fill="{}"/><text x="{:.1}" y="{cy:.1}" font-size="13" font-weight="{weight}" fill="{TEXT}">{}</text><text x="{:.1}" y="{cy:.1}" font-size="13" fill="{FG_DIM}" text-anchor="end">{pct:.1}%</text></g>"#,
            cx + 6.0, cy - 4.5, color(l), cx + 18.0, escape(l), cx + col_w - 24.0).unwrap();
    }
    s + "</svg>"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_folds_tail_into_other() {
        let mut t: HashMap<String, u64> = (0..12).map(|i| (format!("L{i:02}"), 10)).collect();
        t.insert("Rust".into(), 880);
        let r = rank(t);
        assert_eq!(r[0].0, "Rust");
        assert!((r[0].1 - 88.0).abs() < 1e-9);
        assert_eq!(r.len(), TOP + 1);
        assert_eq!(r.last().unwrap().0, "Other");
        assert!((r.iter().map(|x| x.1).sum::<f64>() - 100.0).abs() < 1e-9);
        assert!(rank(HashMap::new()).is_empty());

        // tiny Rust share still gets pinned into the visible list
        let mut t: HashMap<String, u64> = (0..12).map(|i| (format!("L{i:02}"), 100)).collect();
        t.insert("Rust".into(), 1);
        let r = rank(t);
        assert_eq!(r[TOP - 1].0, "Rust");
        assert_eq!(r.len(), TOP + 1);
    }
}
