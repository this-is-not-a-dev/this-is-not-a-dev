//! Footer: three F1 cars racing away from a 3/4 overhead camera up a
//! perspective track toward a horizon finish line, looping forever.

use std::f64::consts::PI;
use std::fmt::Write;

use crate::{is_static, svg_open, Result, ACCENT, BG};

const WIDTH: f64 = 860.0;
const HEIGHT: f64 = 200.0;
const CENTER_X: f64 = WIDTH / 2.0;
const TOP_HW: f64 = 70.0;
const BOTTOM_HW: f64 = 410.0;
const HORIZON_Y: f64 = 24.0;
const BOTTOM_Y: f64 = 176.0;
const SCALE_MIN: f64 = 0.42;
const SCALE_MAX: f64 = 1.05;
const SAMPLES: usize = 28;

struct Car {
    color: &'static str,
    light: &'static str,
    lane: f64,
    dur: f64,
    begin: f64,
    kt: [f64; 5],
    v: [f64; 5],
    weave_period: f64,
    weave_amp: f64,
    phase: f64,
}

const CARS: [Car; 3] = [
    Car { color: "#DC0000", light: "#ff5c5c", lane: -0.55, dur: 4.6, begin: 0.0, kt: [0.0, 0.22, 0.5, 0.78, 1.0], v: [1.0, 0.78, 0.5, 0.2, 0.0], weave_period: 1.7, weave_amp: 0.10, phase: 0.0 },
    Car { color: "#6AD3FF", light: "#bdeeff", lane: 0.0, dur: 4.1, begin: 0.5, kt: [0.0, 0.15, 0.45, 0.7, 1.0], v: [1.0, 0.82, 0.55, 0.22, 0.0], weave_period: 1.4, weave_amp: 0.09, phase: 1.0 },
    Car { color: "#39d353", light: "#95f7b6", lane: 0.55, dur: 5.0, begin: 1.0, kt: [0.0, 0.3, 0.6, 0.85, 1.0], v: [1.0, 0.7, 0.5, 0.18, 0.0], weave_period: 2.0, weave_amp: 0.11, phase: 2.0 },
];

/// t: 0 at horizon -> 1 at camera. r: -1..1 across the track.
fn project(t: f64, r: f64) -> (f64, f64) {
    let half_w = TOP_HW + t * (BOTTOM_HW - TOP_HW);
    (CENTER_X + r * half_w, HORIZON_Y + t * (BOTTOM_Y - HORIZON_Y))
}

fn lerp_piecewise(frac: f64, kt: &[f64], v: &[f64]) -> f64 {
    for i in 0..kt.len() - 1 {
        if kt[i] <= frac && frac <= kt[i + 1] {
            let span = (kt[i + 1] - kt[i]).max(1e-9);
            return v[i] + (frac - kt[i]) / span * (v[i + 1] - v[i]);
        }
    }
    v[v.len() - 1]
}

fn edge_fade(frac: f64) -> f64 {
    let m = 0.06;
    if frac < m { frac / m } else if frac > 1.0 - m { (1.0 - frac) / m } else { 1.0 }
}

fn car_shape(c: &Car, animate: bool) -> String {
    let wheel = |cx: f64, cy: f64| {
        let spin = if animate {
            format!(r#"<animateTransform attributeName="transform" type="rotate" from="0 {cx} {cy}" to="360 {cx} {cy}" dur="0.22s" repeatCount="indefinite"/>"#)
        } else {
            String::new()
        };
        format!(r##"<g>{spin}<ellipse cx="{cx}" cy="{cy}" rx="3.2" ry="2.4" fill="#111"/><circle cx="{cx}" cy="{cy}" r="1.1" fill="#666"/><line x1="{cx}" y1="{cy}" x2="{cx}" y2="{}" stroke="#999" stroke-width="0.8"/></g>"##, cy - 2.0)
    };
    let (color, light) = (c.color, c.light);
    format!(
        concat!(
            r##"<ellipse cx="2" cy="6" rx="13" ry="5" fill="#000000" opacity="0.4" filter="url(#carBlur)"/>"##,
            r#"<ellipse cx="0" cy="24" rx="6" ry="11" fill="{color}" opacity="0.16" filter="url(#carBlur)"/>{wheels}"#,
            r##"<rect x="-10" y="17" width="20" height="4" fill="#111"/><rect x="-11" y="13" width="2" height="8" fill="{light}"/><rect x="9" y="13" width="2" height="8" fill="{light}"/>"##,
            r#"<polygon points="0,-23 7,-14 9,0 8,14 0,20 -8,14 -9,0 -7,-14" fill="{color}"/><polygon points="0,-19 4,-11 5,0 4,10 0,16 -4,10 -5,0 -4,-11" fill="{light}"/>"#,
            r##"<ellipse cx="0" cy="-3" rx="5" ry="7" fill="none" stroke="#c9d1d9" stroke-width="1.2"/><ellipse cx="0" cy="-3" rx="3" ry="4" fill="#111"/><rect x="-9" y="-24" width="18" height="3" fill="#111"/>"##
        ),
        color = color,
        light = light,
        wheels = wheel(-9.0, -11.0) + &wheel(9.0, -11.0) + &wheel(-9.0, 11.0) + &wheel(9.0, 11.0),
    )
}

fn render_car(c: &Car) -> String {
    if is_static() {
        let (x, y) = project(0.5, c.lane);
        return format!(r#"<g transform="translate({x:.1},{y:.1}) scale({:.3})">{}</g>"#, SCALE_MIN + 0.5 * (SCALE_MAX - SCALE_MIN), car_shape(c, false));
    }
    let (mut kts, mut tr, mut sc, mut op) = (vec![], vec![], vec![], vec![]);
    for i in 0..SAMPLES {
        let frac = i as f64 / (SAMPLES - 1) as f64;
        let t = lerp_piecewise(frac, &c.kt, &c.v);
        let weave = c.weave_amp * (2.0 * PI * frac * c.dur / c.weave_period + c.phase).sin();
        let (x, y) = project(t, (c.lane + weave).clamp(-0.92, 0.92));
        kts.push(format!("{frac:.4}"));
        tr.push(format!("{x:.1},{y:.1}"));
        sc.push(format!("{:.3}", SCALE_MIN + t * (SCALE_MAX - SCALE_MIN)));
        op.push(format!("{:.3}", edge_fade(frac)));
    }
    let (kt, d, b) = (kts.join(";"), c.dur, c.begin);
    format!(
        r#"<g opacity="0"><animate attributeName="opacity" values="{}" keyTimes="{kt}" dur="{d}s" begin="{b}s" repeatCount="indefinite"/><animateTransform attributeName="transform" type="translate" values="{}" keyTimes="{kt}" dur="{d}s" begin="{b}s" repeatCount="indefinite"/><g><animateTransform attributeName="transform" type="scale" values="{}" keyTimes="{kt}" dur="{d}s" begin="{b}s" repeatCount="indefinite"/>{}</g></g>"#,
        op.join(";"), tr.join(";"), sc.join(";"), car_shape(c, true)
    )
}

fn quad(t0: f64, r0: f64, r1: f64, t1: f64, r2: f64, r3: f64, fill: &str) -> String {
    let (a, ay) = project(t0, r0);
    let (b, _) = project(t0, r1);
    let (c, cy) = project(t1, r2);
    let (d, _) = project(t1, r3);
    format!(r#"<polygon points="{a:.1},{ay:.1} {b:.1},{ay:.1} {d:.1},{cy:.1} {c:.1},{cy:.1}" fill="{fill}"/>"#)
}

fn render_track() -> String {
    let mut s = quad(0.0, -1.0, 1.0, 1.0, -1.0, 1.0, "url(#trackGrad)");
    for side in [-1.0, 1.0] {
        s += &quad(0.0, side, side * 1.07, 1.0, side, side * 1.08, "url(#barrier)");
    }
    s += &quad(0.0, -1.0, 1.0, 0.07, -1.0, 1.0, "url(#checker)");
    let band_y = project(0.07, 0.0).1;
    let dash = if is_static() { "" } else { r#"<animate attributeName="stroke-dashoffset" values="0;-40" dur="0.7s" repeatCount="indefinite"/>"# };
    for r in [-1.0 / 3.0, 1.0 / 3.0] {
        let (mx, my) = project(0.5, r);
        let (tx, _) = project(0.07, r);
        let (bx, by) = project(1.0, r);
        write!(s, r##"<line x1="{tx:.1}" y1="{band_y:.1}" x2="{mx:.1}" y2="{my:.1}" stroke="#e6edf3" stroke-opacity="0.55" stroke-width="1" stroke-dasharray="6 6">{dash}</line>"##).unwrap();
        write!(s, r##"<line x1="{mx:.1}" y1="{my:.1}" x2="{bx:.1}" y2="{by:.1}" stroke="#e6edf3" stroke-opacity="0.55" stroke-width="2.5" stroke-dasharray="10 8">{dash}</line>"##).unwrap();
    }
    s
}

pub fn run() -> Result<()> {
    let defs = concat!(
        r##"<linearGradient id="trackGrad" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#262c36"/><stop offset="100%" stop-color="#1a1f27"/></linearGradient>"##,
        r##"<pattern id="checker" width="10" height="10" patternUnits="userSpaceOnUse"><rect width="10" height="10" fill="#e6edf3"/><rect width="5" height="5" fill="#111"/><rect x="5" y="5" width="5" height="5" fill="#111"/></pattern>"##,
        r##"<pattern id="barrier" width="10" height="10" patternTransform="rotate(45)" patternUnits="userSpaceOnUse"><rect width="10" height="10" fill="#e6edf3"/><rect width="5" height="10" fill="#DC0000"/></pattern>"##,
        r#"<filter id="carBlur" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="1.6"/></filter>"#,
    );
    let mut s = svg_open(WIDTH, HEIGHT) + "\n";
    writeln!(s, "<defs>{defs}</defs>\n<rect width=\"{WIDTH}\" height=\"{HEIGHT}\" fill=\"{BG}\"/>\n{}", render_track())?;
    for c in &CARS {
        writeln!(s, "{}", render_car(c))?;
    }
    writeln!(s, r#"<text x="{}" y="{}" font-size="12" fill="{ACCENT}" text-anchor="middle">mantej@github ~ $ cargo run -- race  &#8212;  always building, always racing &#127950;</text>"#, WIDTH / 2.0, HEIGHT - 10.0)?;
    std::fs::write("race-footer.svg", s + "</svg>")?;
    println!("wrote race-footer.svg");
    Ok(())
}
