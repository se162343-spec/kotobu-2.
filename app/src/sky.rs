//! The Today landscape. The pictures are the 1.0.3 ones (sky and city, the old houses in front, the train),
//! kept as they were; everything that moves is drawn on top in code: soft clouds, mist, stars, windows that
//! twinkle and glow, the sun, moon and tower light, birds, river glints, the sakura branch with its petals.
use std::fmt::Write;

use kotobu_core::Rng;

/// The drawing's size; the pictures are this shape.
pub const W: f64 = 1170.0;
pub const H: f64 = 1260.0;

/// Where the train rides: its top edge, so its wheels sit on the deck. The train picture has 18 px of
/// empty space under the wheels; Tokyo's viaduct deck is at y = 840, Seoul's bridge deck at y = 806.
const fn train_y(seoul: bool) -> f64 {
    if seoul {
        764.0
    } else {
        795.0
    }
}
const LIT: &str = "#FFD58A";

/// Window and star positions found in the pictures: `city-hour  w|s  x  y`.
const LIGHTS: &str = include_str!("../assets/landscape/lights.tsv");

struct R(Rng);
impl R {
    fn f(&mut self, a: f64, b: f64) -> f64 {
        a + self.0.float() * (b - a)
    }
    fn p(&mut self, chance: f64) -> bool {
        self.0.float() < chance
    }
    fn pick(&mut self, lo: u32, hi: u32) -> u32 {
        lo + (self.0.float() * (hi - lo + 1) as f64) as u32
    }
}

fn sakura(o: &mut String, night: bool) {
    let r = &mut R(Rng::seeded(5150));
    let (wood, wood2, bloom, light, heart) = if night {
        ("#1B1E3F", "#2B2F5C", "#6A4A8C", "#8A6AB0", "#C9A0D8")
    } else {
        ("#4E2F3C", "#7A5060", "#F1A9C2", "#FBD3E1", "#D9577F")
    };
    // the limb tapers in three pieces, with a lighter edge along the top; twigs branch off it
    o.push_str(r#"<g class="sway">"#);
    let _ = write!(
        o,
        r#"<g fill="none" stroke-linecap="round" stroke-linejoin="round"><path d="M-30 58C40 74 100 70 150 96" stroke="{wood}" stroke-width="15"/><path d="M150 96C200 122 250 112 292 138" stroke="{wood}" stroke-width="10"/><path d="M292 138C318 152 340 150 372 170" stroke="{wood}" stroke-width="6"/><path d="M-26 53C40 68 100 64 148 90" stroke="{wood2}" stroke-width="3" opacity=".7"/>"#
    );
    // (start, control, tip, width): the twigs
    let twigs: [(f64, f64, f64, f64, f64, f64, f64); 7] = [
        (60.0, 72.0, 80.0, 40.0, 130.0, 22.0, 5.0),
        (150.0, 96.0, 175.0, 60.0, 230.0, 40.0, 4.5),
        (150.0, 96.0, 170.0, 130.0, 205.0, 160.0, 4.0),
        (215.0, 114.0, 250.0, 84.0, 310.0, 70.0, 4.0),
        (250.0, 126.0, 262.0, 160.0, 300.0, 190.0, 3.5),
        (292.0, 138.0, 330.0, 110.0, 372.0, 100.0, 3.5),
        (100.0, 76.0, 112.0, 110.0, 150.0, 140.0, 3.5),
    ];
    let mut tips: Vec<(f64, f64)> = vec![];
    for (x0, y0, cx, cy, x1, y1, w) in twigs {
        let _ = write!(o, r#"<path d="M{x0} {y0}Q{cx} {cy} {x1} {y1}" stroke="{wood}" stroke-width="{w}"/>"#);
        // two short sub-twigs near the end, so each tip forks
        for k in 0..2 {
            let (dx, dy) = (r.f(14.0, 30.0), r.f(-26.0, 26.0));
            let (sx, sy) = (x0 + (x1 - x0) * (0.6 + 0.25 * k as f64), y0 + (y1 - y0) * (0.6 + 0.25 * k as f64));
            let _ = write!(
                o,
                r#"<path d="M{sx:.0} {sy:.0}q{:.0} {:.0} {dx:.0} {dy:.0}" stroke="{wood}" stroke-width="2"/>"#,
                dx * 0.4,
                dy * 0.2
            );
            tips.push((sx + dx, sy + dy));
        }
        tips.push((x1, y1));
        tips.push(((x0 + x1) / 2.0 + r.f(-10.0, 10.0), (y0 + y1) / 2.0 + r.f(-8.0, 8.0)));
    }
    o.push_str("</g>");
    // blossoms in clusters at the tips: a soft glow, five rounded petals round a darker heart, some buds beside them
    for &(tx, ty) in &tips {
        let _ = write!(o, r#"<circle cx="{tx:.0}" cy="{ty:.0}" r="40" fill="url(#sk-bloom)"/>"#);
    }
    for (tx, ty) in tips {
        for _ in 0..r.pick(3, 6) {
            let (x, y, s) = (tx + r.f(-15.0, 15.0), ty + r.f(-13.0, 13.0), r.f(0.8, 1.35));
            let c = if r.p(0.4) { light } else { bloom };
            let rot = r.f(0.0, 72.0);
            let _ = write!(
                o,
                r#"<g transform="translate({x:.0} {y:.0}) rotate({rot:.0}) scale({s:.2})" fill="{c}" opacity="{:.2}">"#,
                r.f(0.82, 1.0)
            );
            for k in 0..5 {
                let a = k as f64 * 72.0;
                let _ = write!(o, r#"<ellipse cx="0" cy="-4.2" rx="3.3" ry="4.3" transform="rotate({a:.0})"/>"#);
            }
            let _ = write!(o, r#"<circle r="1.5" fill="{heart}"/></g>"#);
        }
        if r.p(0.7) {
            let _ = write!(
                o,
                r#"<ellipse cx="{:.0}" cy="{:.0}" rx="2.4" ry="3.4" fill="{heart}" opacity=".85"/>"#,
                tx + r.f(-16.0, 16.0),
                ty + r.f(8.0, 18.0)
            );
        }
    }
    o.push_str("</g>");
    // petals of three sizes; the biggest are out of focus, as if close to the lens
    for i in 0..26 {
        let (x, d, big) = (r.f(40.0, W - 40.0), r.f(9.0, 20.0), r.p(0.25));
        let (rx, ry) = if big { (8.0, 5.0) } else { (r.f(3.5, 5.5), r.f(2.4, 3.4)) };
        let _ = write!(
            o,
            r#"<ellipse class="petal" cx="{x:.0}" cy="120" rx="{rx:.1}" ry="{ry:.1}" fill="{}" {} style="animation-duration:{d:.0}s;animation-delay:-{:.1}s"/>"#,
            if i % 3 == 0 { light } else { bloom },
            if big { r##"filter="url(#sk-soft)" opacity=".8""## } else { "" },
            d * (i as f64 / 26.0)
        );
    }
}

/// Fat, shaded clouds and thin high streaks: two speeds give depth. They stay in the upper sky,
/// above the towers, so nothing drifts through a landmark.
fn clouds(o: &mut String, haze: &str, night: bool) {
    let r = &mut R(Rng::seeded(808));
    for i in 0..4 {
        let (y, w, x) = (r.f(60.0, 250.0), r.f(160.0, 300.0), r.f(0.0, 500.0));
        let _ = write!(
            o,
            r##"<g class="cloud" opacity="{}" style="animation-duration:{:.0}s;animation-delay:-{:.0}s"><ellipse cx="{x:.0}" cy="{y:.0}" rx="{w:.0}" ry="3.5" fill="#FFFFFF"/><ellipse cx="{:.0}" cy="{:.0}" rx="{:.0}" ry="2.2" fill="#FFFFFF"/></g>"##,
            if night { 0.05 } else { 0.3 },
            240.0 + i as f64 * 30.0,
            r.f(0.0, 200.0),
            x + w * 0.4,
            y + 12.0,
            w * 0.6
        );
    }
    for i in 0..4 {
        let (y, s) = (r.f(90.0, 240.0), r.f(0.8, 1.4));
        let mut c =
            format!(r##"<ellipse cx="0" cy="{:.0}" rx="{:.0}" ry="{:.0}" fill="{haze}" opacity=".45"/>"##, 14.0 * s, 92.0 * s, 12.0 * s);
        for k in -2..=2i32 {
            let rad = (34.0 - k.abs() as f64 * 7.0 + r.f(-4.0, 6.0)) * s;
            let _ = write!(
                c,
                r##"<circle cx="{:.0}" cy="{:.0}" r="{rad:.0}" fill="url(#sk-cloud)"/>"##,
                k as f64 * 38.0 * s,
                -rad * 0.55 + 10.0 * s
            );
        }
        let _ = write!(c, r##"<ellipse cx="0" cy="{:.0}" rx="{:.0}" ry="{:.0}" fill="url(#sk-cloud)"/>"##, 8.0 * s, 88.0 * s, 13.0 * s);
        let _ = write!(
            o,
            r##"<g class="cloud" opacity="{:.2}" style="animation-duration:{:.0}s;animation-delay:-{:.0}s"><g transform="translate(0 {y:.0})">{c}</g></g>"##,
            if night { 0.2 } else { r.f(0.75, 0.95) },
            80.0 + i as f64 * 24.0,
            r.f(0.0, 120.0)
        );
    }
}

/// The whole picture as one SVG.
pub fn svg(city: &str, tod: &str) -> String {
    let seoul = city == "seoul";
    let night = tod == "night";
    let key = format!("{city}-{tod}");
    let (cloud_low, haze) = match tod {
        "morning" => ("#E6C3D2", "#E2C9D3"),
        "afternoon" => ("#C9DDF2", "#E6F0F4"),
        "evening" => ("#F2A887", "#EBA07D"),
        _ => ("#46558F", "#2B3B74"),
    };
    let mut o = String::with_capacity(60_000);
    let _ = write!(
        o,
        r##"<svg class="sky-art" viewBox="0 0 {W} {H}" preserveAspectRatio="xMidYMin slice" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="sk-cloud" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{top}"/><stop offset=".6" stop-color="#FFFFFF" stop-opacity=".95"/><stop offset="1" stop-color="{cloud_low}"/></linearGradient><radialGradient id="sk-bloom"><stop offset="0" stop-color="{bl}" stop-opacity=".38"/><stop offset="1" stop-color="{bl}" stop-opacity="0"/></radialGradient><radialGradient id="sk-lamp"><stop offset="0" stop-color="{LIT}" stop-opacity=".5"/><stop offset="1" stop-color="{LIT}" stop-opacity="0"/></radialGradient><radialGradient id="sk-sun"><stop offset="0" stop-color="{sun}" stop-opacity=".65"/><stop offset="1" stop-color="{sun}" stop-opacity="0"/></radialGradient><radialGradient id="sk-tower"><stop offset="0" stop-color="{tw}" stop-opacity=".5"/><stop offset="1" stop-color="{tw}" stop-opacity="0"/></radialGradient><filter id="sk-soft" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="1.6"/></filter></defs>"##,
        top = if night { "#7F8DC4" } else { "#FFFFFF" },
        bl = if night { "#8A6AB0" } else { "#F6A9C6" },
        sun = match tod {
            "morning" => "#FF8A5C",
            "evening" => "#FFC98A",
            "afternoon" => "#FFF4CC",
            _ => "#DCE3FF",
        },
        tw = if seoul { "#FFE9B8" } else { "#FF8A4A" },
    );
    let _ = write!(o, r#"<image href="assets/landscape/{key}.webp" width="{W}" height="{H}"/>"#);

    // the moon: a soft glow that breathes (the pictures have no sun to light)
    if night && !seoul {
        let _ = write!(o, r#"<g transform="translate(722 222)"><g class="halo"><circle r="120" fill="url(#sk-sun)"/></g></g>"#);
    }
    // the landmark lit at dusk and night
    if night || tod == "evening" {
        let (x, y, r) = if seoul { (888.0, 440.0, 110.0) } else { (900.0, 520.0, 190.0) };
        let _ = write!(o, r#"<g transform="translate({x} {y})"><g class="halo"><circle r="{r}" fill="url(#sk-tower)"/></g></g>"#);
    }

    // stars and windows that were found in the picture
    let r = &mut R(Rng::seeded(if seoul { 31 } else { 17 }));
    for l in LIGHTS.lines() {
        let mut f = l.split('\t');
        let (k, kind, x, y) = (f.next(), f.next(), f.next().unwrap_or("0"), f.next().unwrap_or("0"));
        if k != Some(key.as_str()) {
            continue;
        }
        match kind {
            Some("s") if tod != "afternoon" => {
                let _ = write!(
                    o,
                    r##"<circle class="star" cx="{x}" cy="{y}" r="{:.1}" fill="#FFFFFF" style="animation-delay:-{:.1}s;animation-duration:{:.1}s"/>"##,
                    r.f(1.0, 2.2),
                    r.f(0.0, 6.0),
                    r.f(3.0, 7.0)
                );
            }
            Some("w") if night || tod == "evening" => {
                // a warm bloom round many lit windows, and some of them flicker
                if r.p(0.45) {
                    let _ = write!(o, r#"<circle cx="{x}" cy="{y}" r="9" fill="url(#sk-lamp)"/>"#);
                }
                if r.p(0.3) {
                    let tone = ["#FFD58A", "#FFC878", "#FFFFFF", "#CFE6FF"][r.pick(0, 3) as usize];
                    let _ = write!(
                        o,
                        r#"<rect class="blink" x="{:.0}" y="{:.0}" width="4" height="5" fill="{tone}" style="animation-delay:-{:.1}s"/>"#,
                        x.parse::<f64>().unwrap_or(0.0) - 2.0,
                        y.parse::<f64>().unwrap_or(0.0) - 2.5,
                        r.f(0.0, 9.0)
                    );
                }
            }
            _ => {}
        }
    }

    // low mist across the city, then the clouds
    for k in 0..2 {
        let _ = write!(
            o,
            r##"<g class="mist" style="animation-delay:-{}s"><ellipse cx="{}" cy="{}" rx="420" ry="16" fill="{haze}" opacity=".24"/></g>"##,
            k * 9,
            300 + k * 560,
            700 + k * 26
        );
    }
    clouds(&mut o, haze, night);
    if night {
        o.push_str(r##"<path class="meteor" d="M900 90L840 130" stroke="#FFFFFF" stroke-width="2" stroke-linecap="round"/>"##);
    }
    if seoul {
        // light on the river
        let g = &mut R(Rng::seeded(5));
        for _ in 0..24 {
            let (x, y, w) = (g.f(0.0, W), g.f(722.0, 800.0), g.f(20.0, 80.0));
            let c = if tod == "afternoon" || tod == "morning" { "#FFFFFF" } else { LIT };
            let _ = write!(
                o,
                r#"<path class="glint" d="M{x:.0} {y:.0}h{w:.0}" stroke="{c}" stroke-width="1.5" opacity=".35" style="animation-delay:-{:.1}s"/>"#,
                g.f(0.0, 5.0)
            );
        }
    } else if !night {
        for _ in 0..6 {
            let (x, y) = (r.f(60.0, W - 60.0), r.f(140.0, 300.0));
            let (sz, d) = (r.f(0.8, 1.3), r.f(0.42, 0.62));
            let _ = write!(
                o,
                r##"<g class="bird" style="animation-delay:-{:.1}s"><g transform="translate({x:.0} {y:.0}) scale({sz:.2})" fill="none" stroke="#3E4D70" stroke-width="2" stroke-linecap="round"><path class="wl" d="M0 0q-8 -9 -16 -1" style="animation-duration:{d:.2}s"/><path class="wr" d="M0 0q8 -9 16 -1" style="animation-duration:{d:.2}s"/></g></g>"##,
                r.f(0.0, 30.0)
            );
        }
    }

    // the train on the viaduct, then the old houses in front of it
    let _ = write!(
        o,
        r#"<g class="ride"><image href="assets/landscape/{city}-train-{tod}.webp" y="{}" width="446" height="63"/></g>"#,
        train_y(seoul)
    );
    let _ = write!(o, r#"<image href="assets/landscape/{city}-front-{tod}.webp" width="{W}" height="{H}"/>"#);
    if !seoul {
        sakura(&mut o, night);
    }
    o.push_str("</svg>");
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_city_and_hour_draws_with_its_pictures() {
        for city in ["tokyo", "seoul"] {
            for tod in ["morning", "afternoon", "evening", "night"] {
                let s = svg(city, tod);
                assert!(s.starts_with("<svg") && s.ends_with("</svg>"));
                assert!(s.contains(&format!("{city}-{tod}.webp")) && s.contains(&format!("{city}-front-{tod}.webp")));
                assert!(s.contains(r#"class="ride""#), "{city} {tod} has no train");
                assert_eq!(s.contains("petal"), city == "tokyo");
                for p in ["", "front-", "train-"] {
                    let f = format!("assets/landscape/{city}-{p}{tod}.webp");
                    assert!(std::path::Path::new(&f).exists(), "{f} is not shipped");
                }
            }
        }
        if std::env::var("SKY_DUMP").is_ok() {
            for city in ["tokyo", "seoul"] {
                for tod in ["morning", "afternoon", "evening", "night"] {
                    std::fs::write(format!("/tmp/sky-{city}-{tod}.svg"), svg(city, tod)).unwrap();
                }
            }
        }
    }
}
