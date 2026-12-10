//! Glassmorphism pill badges for the tech stack. Brand glyphs come from the
//! simple-icons CDN; anything without an icon gets a tinted monogram chip.

use std::fmt::Write;

use crate::{escape, http_get, is_static, svg_open, Result, BG};

const WIDTH: f64 = 860.0;
const TEXT: &str = "#e6edf3";
const ICON_CDN: &str = "https://cdn.jsdelivr.net/npm/simple-icons@latest/icons/";

type Item = (&'static str, Option<&'static str>);

const CATEGORIES: [(&str, &str, &[Item]); 6] = [
    ("Systems / Rust", "#f74c00", &[
        ("Rust", Some("rust")), ("Cargo", None), ("WebAssembly", Some("webassembly")),
    ]),
    ("AI / ML & LLMs", "#6AD3FF", &[
        ("Python", Some("python")), ("PyTorch", Some("pytorch")), ("TensorFlow", Some("tensorflow")),
        ("Hugging Face", Some("huggingface")), ("LangChain", Some("langchain")), ("OpenAI", Some("openai")),
        ("RAG", None), ("NLP", None), ("Computer Vision", None),
        ("Scikit-learn", Some("scikitlearn")), ("Pandas", Some("pandas")), ("NumPy", Some("numpy")),
    ]),
    ("Web / Backend", "#39d353", &[
        ("TypeScript", Some("typescript")), ("JavaScript", Some("javascript")), ("Next.js", Some("nextdotjs")),
        ("React", Some("react")), ("Node.js", Some("nodedotjs")), ("Flask", Some("flask")), ("FastAPI", Some("fastapi")),
        ("Tailwind CSS", Some("tailwindcss")), ("REST APIs", None), ("HTML5", Some("html5")), ("CSS3", Some("css3")),
    ]),
    ("Web3 / Blockchain", "#DC0000", &[
        ("Solidity", Some("solidity")), ("Ethereum", Some("ethereum")), ("Web3.js", Some("web3dotjs")),
        ("Ethers.js", Some("ethers")), ("IPFS", Some("ipfs")), ("MetaMask", None), ("Monad", None),
    ]),
    ("Data / Infra", "#a371f7", &[
        ("SQL", None), ("Supabase", Some("supabase")), ("MongoDB", Some("mongodb")), ("PostgreSQL", Some("postgresql")),
        ("Firebase", Some("firebase")), ("Redis", Some("redis")), ("Stripe", Some("stripe")),
    ]),
    ("Cloud / DevOps / Tools", "#f0a020", &[
        ("Docker", Some("docker")), ("Linux", Some("linux")), ("Git", Some("git")),
        ("GitHub Actions", Some("githubactions")), ("Azure", Some("microsoftazure")),
        ("Vercel", Some("vercel")), ("Postman", Some("postman")),
    ]),
];

const MARGIN: f64 = 24.0;
const CAT_HEADER_H: f64 = 26.0;
const CHIP_H: f64 = 30.0;
const ICON: f64 = 14.0;
const PAD_X: f64 = 14.0;
const GAP_ICON_TEXT: f64 = 7.0;
const GAP_CHIPS: f64 = 10.0;
const GAP_ROWS: f64 = 12.0;
const CAT_GAP: f64 = 22.0;
const FONT_SIZE: f64 = 13.0;
const CHAR_W: f64 = FONT_SIZE * 0.6;
const SHIMMER_DUR: f64 = 0.6;

fn icon_paths(slug: &str) -> Vec<String> {
    let Ok(svg) = http_get(&format!("{ICON_CDN}{slug}.svg")) else { return vec![] };
    svg.split("<path d=\"").skip(1).filter_map(|p| p.split('"').next().map(String::from)).collect()
}

fn chip_width(label: &str) -> f64 {
    PAD_X + ICON + GAP_ICON_TEXT + label.chars().count() as f64 * CHAR_W + PAD_X
}

fn chip(idx: usize, x: f64, y: f64, label: &str, slug: Option<&str>, tint: &str) -> String {
    let w = chip_width(label);
    let r = CHIP_H / 2.0;
    let tid = &tint[1..];
    let mut s = String::new();
    write!(s, r#"<clipPath id="clip{idx}"><rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{CHIP_H}" rx="{r}"/></clipPath>"#).unwrap();
    write!(s, r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{CHIP_H}" rx="{r}" fill="#ffffff" fill-opacity="0.06" stroke="{tint}" stroke-opacity="0.35" filter="url(#chipShadow)"/>"##).unwrap();
    write!(s, r#"<ellipse cx="{:.1}" cy="{:.1}" rx="{:.1}" ry="{r:.1}" fill="url(#glow-{tid})" clip-path="url(#clip{idx})"/>"#, x + w / 2.0, y + r, w / 2.0).unwrap();
    write!(s, r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{:.1}" fill="url(#glossGrad)" clip-path="url(#clip{idx})"/>"#, CHIP_H * 0.55).unwrap();
    write!(s, r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#ffffff" stroke-opacity="0.22" stroke-width="1" stroke-linecap="round"/>"##, x + r, y + 1.5, x + w - r, y + 1.5).unwrap();

    let (cx, cy) = (x + PAD_X + ICON / 2.0, y + r);
    let paths = slug.map(icon_paths).unwrap_or_default();
    if paths.is_empty() {
        let initials: String = label.replace('-', " ").split_whitespace().take(2).filter_map(|w| w.chars().next()).collect::<String>().to_uppercase();
        write!(s, r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{:.1}" fill="{tint}" fill-opacity="0.22" stroke="{tint}" stroke-opacity="0.6"/><text x="{cx:.1}" y="{:.1}" font-size="7" font-weight="700" fill="{tint}" text-anchor="middle">{initials}</text>"#, ICON / 2.0, cy + 2.5).unwrap();
    } else {
        write!(s, r#"<g transform="translate({:.1},{:.1}) scale({:.4})">"#, cx - ICON / 2.0, cy - ICON / 2.0, ICON / 24.0).unwrap();
        for p in paths {
            write!(s, r#"<path d="{p}" fill="{TEXT}"/>"#).unwrap();
        }
        s += "</g>";
    }
    write!(s, r#"<text x="{:.1}" y="{:.1}" font-size="{FONT_SIZE}" fill="{TEXT}">{}</text>"#, x + PAD_X + ICON + GAP_ICON_TEXT, y + r + 4.5, escape(label)).unwrap();

    if !is_static() {
        let begin = 0.2 + x / WIDTH;
        write!(s, r##"<g clip-path="url(#clip{idx})"><rect y="{y:.1}" width="10" height="{CHIP_H}" fill="#ffffff" opacity="0"><animate attributeName="x" from="{:.1}" to="{:.1}" dur="{SHIMMER_DUR}s" begin="{begin:.2}s" fill="freeze"/><animate attributeName="opacity" values="0;0.45;0" keyTimes="0;0.5;1" dur="{SHIMMER_DUR}s" begin="{begin:.2}s" fill="freeze"/></rect></g>"##, x - 24.0, x + w + 24.0).unwrap();
    }
    s
}

pub fn run() -> Result<()> {
    let mut defs = String::from(concat!(
        r##"<filter id="chipShadow" x="-20%" y="-60%" width="140%" height="240%"><feDropShadow dx="0" dy="2" stdDeviation="3" flood-color="#000000" flood-opacity="0.35"/></filter>"##,
        r##"<linearGradient id="glossGrad" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#ffffff" stop-opacity="0.22"/><stop offset="100%" stop-color="#ffffff" stop-opacity="0"/></linearGradient>"##,
    ));
    let mut body = String::new();
    let (mut y, mut idx) = (MARGIN, 0);
    for (label, tint, items) in CATEGORIES {
        write!(defs, r#"<radialGradient id="glow-{}" cx="50%" cy="50%" r="65%"><stop offset="0%" stop-color="{tint}" stop-opacity="0.30"/><stop offset="100%" stop-color="{tint}" stop-opacity="0"/></radialGradient>"#, &tint[1..])?;
        writeln!(body, r#"<text x="{MARGIN}" y="{:.1}" font-size="14" font-weight="700" fill="{tint}">{}</text>"#, y + 14.0, escape(label))?;
        y += CAT_HEADER_H;
        let mut x = MARGIN;
        for &(name, slug) in items {
            let w = chip_width(name);
            if x + w > WIDTH - MARGIN && x > MARGIN {
                x = MARGIN;
                y += CHIP_H + GAP_ROWS;
            }
            body += &chip(idx, x, y, name, slug, tint);
            body.push('\n');
            idx += 1;
            x += w + GAP_CHIPS;
        }
        y += CHIP_H + CAT_GAP;
    }
    let height = (y - CAT_GAP + MARGIN).round();
    let svg = format!("{}\n<defs>{defs}</defs>\n<rect width=\"{WIDTH}\" height=\"{height}\" fill=\"{BG}\"/>\n{body}</svg>", svg_open(WIDTH, height));
    std::fs::write("stack.svg", svg)?;
    println!("wrote stack.svg");
    Ok(())
}
