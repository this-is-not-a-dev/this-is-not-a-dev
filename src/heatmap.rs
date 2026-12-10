//! Contribution heatmap — scraping, stats and the animated SVG all come from
//! the `gh-contrib` crate (github.com/this-is-not-a-dev/gh-contrib).

use serde_json::json;

use crate::{Result, USERNAME};

const DATA_PATH: &str = "data/contributions.json";
const OUT_PATH: &str = "contrib-heatmap.svg";

pub fn run() -> Result<()> {
    let cal = gh_contrib::fetch(USERNAME).map_err(|e| e.to_string())?;
    let (current_streak, longest_streak) = cal.streaks();
    let payload = json!({
        "username": cal.username,
        "generated_at": chrono::Utc::now().date_naive().to_string(),
        "total": cal.total,
        "current_streak": current_streak,
        "longest_streak": longest_streak,
        "best_day": cal.best_day(),
        "monthly_totals": cal.monthly_totals(),
        "days": cal.days,
    });
    std::fs::create_dir_all("data")?;
    std::fs::write(DATA_PATH, serde_json::to_string_pretty(&payload)? + "\n")?;
    std::fs::write(OUT_PATH, gh_contrib::svg::render(&cal, &Default::default()))?;
    println!("wrote {DATA_PATH} + {OUT_PATH} ({} contributions)", cal.total);
    Ok(())
}
