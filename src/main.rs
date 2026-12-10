//! profile-forge — one binary that builds the whole GitHub profile.
//!
//!   cargo run --release -- refresh     # heatmap + blog + languages (what CI runs)
//!   cargo run --release -- heatmap     # contributions -> contrib-heatmap.svg
//!   cargo run --release -- blog        # mantej.in/blog -> README section + BLOG.md
//!   cargo run --release -- langs       # GitHub languages -> langs.svg
//!   cargo run --release -- stack       # stack.svg
//!   cargo run --release -- race        # race-footer.svg
//!   cargo run --release -- ascii [png] # avi-ascii.svg from source-prepped.png
//!
//! STATIC=1 freezes animations (handy for Quick Look previews).

mod ascii;
mod blog;
mod heatmap;
mod langs;
mod race;
mod stack;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub const USERNAME: &str = "this-is-not-a-dev";
pub const BG: &str = "#0d1117";
pub const ACCENT: &str = "#6AD3FF";
pub const FONT: &str = "SFMono-Regular, Consolas, Menlo, monospace";

pub fn is_static() -> bool {
    std::env::var("STATIC").as_deref() == Ok("1")
}

pub fn http_get(url: &str) -> Result<String> {
    let mut req = ureq::get(url).header("User-Agent", "profile-forge");
    if url.starts_with("https://api.github.com") {
        if let Ok(tok) = std::env::var("GITHUB_TOKEN") {
            req = req.header("Authorization", &format!("Bearer {tok}"));
        }
    }
    Ok(req.call()?.body_mut().read_to_string()?)
}

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn svg_open(w: impl std::fmt::Display, h: impl std::fmt::Display) -> String {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="{FONT}">"#)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("refresh");
    let res = match cmd {
        "refresh" => heatmap::run().and_then(|_| blog::run()).and_then(|_| langs::run()),
        "heatmap" => heatmap::run(),
        "blog" => blog::run(),
        "langs" => langs::run(),
        "stack" => stack::run(),
        "race" => race::run(),
        "ascii" => ascii::run(args.get(1).map(String::as_str).unwrap_or("source-prepped.png")),
        other => Err(format!("unknown command `{other}` (see src/main.rs)").into()),
    };
    if let Err(e) = res {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
