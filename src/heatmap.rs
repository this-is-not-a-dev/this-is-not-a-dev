//! Scrapes the public contribution calendar (no token) and renders the
//! animated heatmap: cells pop in diagonally once, an F1 car laps forever.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

use chrono::{Datelike, Duration, NaiveDate};
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

use crate::{http_get, svg_open, Result, ACCENT, BG, USERNAME};

const DATA_PATH: &str = "data/contributions.json";
const OUT_PATH: &str = "contrib-heatmap.svg";

const PALETTE: [&str; 5] = ["#161b22", "#0e4429", "#006d32", "#26a641", "#39d353"];
const RED: &str = "#DC0000";
const FG_DIM: &str = "#8b949e";

const WIDTH: f64 = 860.0;
const CAR_LANE_H: f64 = 32.0;
const MARGIN_LEFT: f64 = 30.0;
const MARGIN_RIGHT: f64 = 14.0;
const MARGIN_TOP: f64 = 20.0 + CAR_LANE_H;
const GAP: f64 = 3.0;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

const CYCLE: f64 = 5.0;
const DRIVE_FRAC: f64 = 0.3;
const CAR_DUR: f64 = CYCLE * DRIVE_FRAC;
const POP_DUR: f64 = 0.3;
const POP_STAGGER: f64 = 0.018;
const POP_BASE_DELAY: f64 = 1.1;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Day {
    pub date: String,
    pub count: u32,
    pub level: usize,
}

#[derive(Serialize, Deserialize)]
pub struct BestDay {
    date: String,
    count: u32,
}

#[derive(Serialize, Deserialize)]
pub struct Payload {
    username: String,
    generated_at: String,
    total: u32,
    current_streak: u32,
    longest_streak: u32,
    best_day: BestDay,
    monthly_totals: BTreeMap<String, u32>,
    days: Vec<Day>,
}

pub fn run() -> Result<()> {
    let html = http_get(&format!("https://github.com/users/{USERNAME}/contributions"))?;
    let days = parse_days(&html);
    if days.is_empty() {
        return Err("no contribution cells parsed — GitHub markup may have changed".into());
    }
    let total = parse_total(&html).unwrap_or_else(|| days.iter().map(|d| d.count).sum());
    let (current_streak, longest_streak) = streaks(&days);
    let best = days.iter().max_by_key(|d| d.count).unwrap();
    let mut monthly_totals = BTreeMap::new();
    for d in &days {
        *monthly_totals.entry(d.date[..7].to_string()).or_insert(0) += d.count;
    }
    let payload = Payload {
        username: USERNAME.into(),
        generated_at: chrono::Utc::now().date_naive().to_string(),
        total,
        current_streak,
        longest_streak,
        best_day: BestDay { date: best.date.clone(), count: best.count },
        monthly_totals,
        days,
    };
    std::fs::create_dir_all("data")?;
    std::fs::write(DATA_PATH, serde_json::to_string_pretty(&payload)? + "\n")?;
    std::fs::write(OUT_PATH, render(&payload))?;
    println!("wrote {DATA_PATH} + {OUT_PATH} ({} contributions)", payload.total);
    Ok(())
}

/// "1,234 contributions on ..." -> 1234, "No contributions ..." -> 0
pub fn parse_count(text: &str) -> u32 {
    let first = text.trim().split_whitespace().next().unwrap_or("");
    first.replace(',', "").parse().unwrap_or(0)
}

fn parse_days(html: &str) -> Vec<Day> {
    let doc = Html::parse_document(html);
    let tips: HashMap<&str, String> = doc
        .select(&Selector::parse("tool-tip[for]").unwrap())
        .filter_map(|t| Some((t.value().attr("for")?, t.text().collect())))
        .collect();
    let mut days: Vec<Day> = doc
        .select(&Selector::parse("td.ContributionCalendar-day").unwrap())
        .filter_map(|td| {
            let v = td.value();
            let date = v.attr("data-date")?.to_string();
            let level = v.attr("data-level").and_then(|l| l.parse().ok()).unwrap_or(0).min(4);
            let count = v.attr("id").and_then(|id| tips.get(id)).map_or(0, |t| parse_count(t));
            Some(Day { date, count, level })
        })
        .collect();
    days.sort_by(|a, b| a.date.cmp(&b.date));
    days
}

fn parse_total(html: &str) -> Option<u32> {
    let doc = Html::parse_document(html);
    let el = doc.select(&Selector::parse("#js-contribution-activity-description").unwrap()).next()?;
    let text: String = el.text().collect::<Vec<_>>().join(" ");
    Some(parse_count(&text))
}

/// (current, longest). Today with zero contributions doesn't break the current streak.
pub fn streaks(days: &[Day]) -> (u32, u32) {
    let (mut longest, mut run) = (0, 0);
    for d in days {
        run = if d.count > 0 { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let mut rest = days;
    if rest.last().is_some_and(|d| d.count == 0) {
        rest = &rest[..rest.len() - 1];
    }
    let current = rest.iter().rev().take_while(|d| d.count > 0).count() as u32;
    (current, longest)
}

pub fn thousands(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn render_car() -> String {
    let car_w = 70.0;
    let (start_x, end_x, end_y) = (-car_w - 10.0, WIDTH + 10.0, 6.0);
    let mut s = String::new();
    for frac in [0.05, 0.2, 0.35, 0.5, 0.65, 0.8] {
        let cx = start_x + frac * (end_x - start_x) + car_w / 2.0;
        let begin = frac * CAR_DUR + 0.04;
        let (k1, k2) = (0.3 * 0.45 / CYCLE, 0.45 / CYCLE);
        write!(s, r#"<ellipse cx="{cx:.1}" cy="18" rx="11" ry="4" fill="{FG_DIM}" opacity="0"><animate attributeName="opacity" values="0;0.32;0;0" keyTimes="0;{k1:.4};{k2:.4};1" dur="{CYCLE}s" begin="{begin:.2}s" repeatCount="indefinite"/></ellipse>"#).unwrap();
    }
    let wobble: Vec<String> = [0.0, 0.25, 0.55, 0.8, 1.0].iter().map(|k| format!("{:.4}", k * DRIVE_FRAC)).collect();
    let wobble = wobble.join(";") + ";1";
    write!(s, concat!(
        r#"<g transform="translate({sx},0)"><animateTransform attributeName="transform" type="translate" values="{sx},0;{ex},{ey};{ex},{ey}" keyTimes="0;{df:.4};1" dur="{cy}s" begin="0s" repeatCount="indefinite"/>"#,
        r#"<g><animateTransform attributeName="transform" type="rotate" values="0 35 13;-6 35 13;4 35 13;-2 35 13;0 35 13;0 35 13" keyTimes="{wb}" dur="{cy}s" begin="0s" repeatCount="indefinite"/>"#,
        r##"<rect x="0" y="1" width="6" height="2" fill="{a}"/><rect x="0" y="13" width="6" height="2" fill="{a}"/><rect x="0" y="2" width="4" height="12" fill="#111"/>"##,
        r#"<path d="M6,13 L10,13 L16,7 L34,5 L44,6 L52,9 L62,10 L66,11 L66,14 L58,15 L50,15 L44,16 L20,16 L12,15 L6,15 Z" fill="{r}"/>"#,
        r##"<path d="M28,7 Q34,-1 40,7" fill="none" stroke="#c9d1d9" stroke-width="1.5"/><rect x="66" y="9" width="4" height="8" fill="#111"/>"##,
        r#"<rect x="64" y="8" width="6" height="2" fill="{a}"/><rect x="64" y="16" width="6" height="2" fill="{a}"/>"#,
        r##"<circle cx="16" cy="18" r="5" fill="#111"/><circle cx="16" cy="18" r="2" fill="#444"/><circle cx="52" cy="18" r="5" fill="#111"/><circle cx="52" cy="18" r="2" fill="#444"/></g></g>"##),
        sx = start_x, ex = end_x, ey = end_y, df = DRIVE_FRAC, cy = CYCLE, wb = wobble, a = ACCENT, r = RED,
    ).unwrap();
    s
}

fn build_weeks(days: &[Day]) -> Vec<[Option<&Day>; 7]> {
    let parse = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
    let first = parse(&days[0].date);
    let last = parse(&days[days.len() - 1].date);
    let by_date: HashMap<&str, &Day> = days.iter().map(|d| (d.date.as_str(), d)).collect();
    let mut d = first - Duration::days(first.weekday().num_days_from_sunday() as i64);
    let mut weeks = Vec::new();
    while d <= last {
        let mut week = [None; 7];
        for slot in week.iter_mut() {
            *slot = by_date.get(d.to_string().as_str()).copied();
            d += Duration::days(1);
        }
        weeks.push(week);
    }
    weeks
}

fn render(p: &Payload) -> String {
    let weeks = build_weeks(&p.days);
    let cols = weeks.len() as f64;
    let unit = (WIDTH - MARGIN_LEFT - MARGIN_RIGHT) / cols;
    let cell = unit - GAP;
    let grid_h = 7.0 * unit - GAP;
    let legend_y = MARGIN_TOP + grid_h + 26.0;
    let footer_y1 = legend_y + 26.0;
    let footer_y2 = footer_y1 + 20.0;
    let height = (footer_y2 + 14.0).round();

    let mut s = svg_open(WIDTH, height) + "\n";
    write!(s, "<style>.cell{{opacity:0;transform:scale(0.35);transform-box:fill-box;transform-origin:center;animation:popIn {POP_DUR}s ease-out forwards;}}@keyframes popIn{{to{{opacity:1;transform:scale(1);}}}}</style>\n").unwrap();
    writeln!(s, r#"<rect width="{WIDTH}" height="{height}" fill="{BG}"/>"#).unwrap();
    s += &render_car();
    s.push('\n');

    let mut prev_month = 0;
    for (w, week) in weeks.iter().enumerate() {
        let Some(first) = week.iter().flatten().next() else { continue };
        let month: usize = first.date[5..7].parse().unwrap();
        if month != prev_month {
            let x = MARGIN_LEFT + w as f64 * unit;
            writeln!(s, r#"<text x="{x:.1}" y="{:.1}" font-size="10" fill="{FG_DIM}">{}</text>"#, MARGIN_TOP - 7.0, MONTHS[month - 1]).unwrap();
            prev_month = month;
        }
    }
    for (wd, label) in [(1, "Mon"), (3, "Wed"), (5, "Fri")] {
        let y = MARGIN_TOP + wd as f64 * unit + cell * 0.75;
        writeln!(s, r#"<text x="0" y="{y:.1}" font-size="10" fill="{FG_DIM}">{label}</text>"#).unwrap();
    }
    for (w, week) in weeks.iter().enumerate() {
        for (wd, entry) in week.iter().enumerate() {
            let (x, y) = (MARGIN_LEFT + w as f64 * unit, MARGIN_TOP + wd as f64 * unit);
            let (color, title) = match entry {
                Some(e) => (PALETTE[e.level], format!("<title>{} contributions on {}</title>", e.count, e.date)),
                None => (PALETTE[0], String::new()),
            };
            let delay = POP_BASE_DELAY + (w + wd) as f64 * POP_STAGGER;
            writeln!(s, r#"<rect class="cell" x="{x:.1}" y="{y:.1}" width="{cell:.1}" height="{cell:.1}" rx="2" fill="{color}" style="animation-delay:{delay:.3}s">{title}</rect>"#).unwrap();
        }
    }

    let mut lx = MARGIN_LEFT;
    let ly = legend_y + cell * 0.75;
    writeln!(s, r#"<text x="{lx}" y="{ly:.1}" font-size="11" fill="{FG_DIM}">Less</text>"#).unwrap();
    lx += 32.0;
    for c in PALETTE {
        writeln!(s, r#"<rect x="{lx:.1}" y="{legend_y:.1}" width="{cell:.1}" height="{cell:.1}" rx="2" fill="{c}"/>"#).unwrap();
        lx += cell + GAP;
    }
    writeln!(s, r#"<text x="{:.1}" y="{ly:.1}" font-size="11" fill="{FG_DIM}">More</text>"#, lx + 6.0).unwrap();

    let pulse_begin = POP_BASE_DELAY + (cols - 1.0 + 6.0) * POP_STAGGER + POP_DUR + 0.15;
    writeln!(s, r#"<text x="{MARGIN_LEFT}" y="{footer_y1:.1}" font-size="13" font-weight="600" fill="{ACCENT}">{} contributions in the last year<animate attributeName="fill" values="{ACCENT};{};{ACCENT}" keyTimes="0;0.5;1" dur="0.6s" begin="{pulse_begin:.2}s" fill="freeze"/></text>"#, thousands(p.total), PALETTE[4]).unwrap();
    writeln!(s, r#"<text x="{MARGIN_LEFT}" y="{footer_y2:.1}" font-size="11" fill="{FG_DIM}">current streak {}d · longest streak {}d · best day {} on {}</text>"#, p.current_streak, p.longest_streak, p.best_day.count, p.best_day.date).unwrap();
    s + "</svg>"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(date: &str, count: u32) -> Day {
        Day { date: date.into(), count, level: 0 }
    }

    #[test]
    fn counts_and_numbers() {
        assert_eq!(parse_count("1,234 contributions on May 1st."), 1234);
        assert_eq!(parse_count("No contributions on May 1st."), 0);
        assert_eq!(thousands(1890), "1,890");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1234567), "1,234,567");
    }

    #[test]
    fn streak_ignores_empty_today() {
        let days = [day("2026-01-01", 1), day("2026-01-02", 0), day("2026-01-03", 2), day("2026-01-04", 3), day("2026-01-05", 0)];
        assert_eq!(streaks(&days), (2, 2));
        assert_eq!(streaks(&days[..4]), (2, 2));
        assert_eq!(streaks(&[]), (0, 0));
    }

    #[test]
    fn weeks_start_on_sunday() {
        // 2026-01-01 is a Thursday -> 4 leading blanks
        let days = [day("2026-01-01", 1), day("2026-01-03", 1)];
        let w = build_weeks(&days);
        assert_eq!(w.len(), 1);
        assert!(w[0][..4].iter().all(Option::is_none));
        assert_eq!(w[0][4].unwrap().date, "2026-01-01");
    }
}
