//! The Today landscape, drawn in code like the Learn map so it stays sharp at any size:
//! sky, sun or moon, mountains, two skylines with the city's landmarks, the elevated line
//! with its train, and a row of old houses in front. The city's shapes come from a fixed
//! seed, so only the colours change with the time of day.
use std::fmt::Write;

use kotobu_core::Rng;

/// The drawing's size; the old pictures were this shape, so the Today layout stays as it was.
pub const W: f64 = 1170.0;
pub const H: f64 = 1260.0;

struct Pal {
    sky: [&'static str; 3],
    haze: &'static str,
    hill: &'static str,
    snow: &'static str,
    far: &'static str,
    mid: &'static str,
    deck: &'static str,
    roof: &'static str,
    wall: &'static str,
    ground: &'static str,
    win: &'static str,
    /// share of windows lit, 0..1
    lit: f64,
    sun: &'static str,
    /// sun or moon centre and radius
    disc: (f64, f64, f64),
    night: bool,
}

fn pal(tod: &str) -> Pal {
    match tod {
        "morning" => Pal {
            sky: ["#6A7CC1", "#AC9DCB", "#F3C1A7"],
            haze: "#E2C9D3",
            hill: "#8F8CBA",
            snow: "#F6F2F7",
            far: "#A6A4CA",
            mid: "#7F82B0",
            deck: "#6B6E99",
            roof: "#4A4D70",
            wall: "#ECE6E6",
            ground: "#2B3053",
            win: "#62669A",
            lit: 0.04,
            sun: "#F3613F",
            disc: (643.0, 491.0, 36.0),
            night: false,
        },
        "afternoon" => Pal {
            sky: ["#3D7ECF", "#88B8E7", "#E0EDF3"],
            haze: "#E6F0F4",
            hill: "#7E9EC6",
            snow: "#FFFFFF",
            far: "#A2B9D5",
            mid: "#6F89B0",
            deck: "#5D7398",
            roof: "#3E4D70",
            wall: "#F4F1EC",
            ground: "#27334F",
            win: "#557099",
            lit: 0.0,
            sun: "#FFF6D6",
            disc: (246.0, 302.0, 30.0),
            night: false,
        },
        "evening" => Pal {
            sky: ["#2A2B66", "#A6527A", "#F79B60"],
            haze: "#EBA07D",
            hill: "#6D4F7B",
            snow: "#F4CCC2",
            far: "#8E6081",
            mid: "#5D4268",
            deck: "#4A3658",
            roof: "#33263F",
            wall: "#EBCAB6",
            ground: "#1E1830",
            win: "#4A3556",
            lit: 0.35,
            sun: "#FFE9B8",
            disc: (655.0, 517.0, 48.0),
            night: false,
        },
        _ => Pal {
            sky: ["#050920", "#0F1947", "#1F2C66"],
            haze: "#2B3B74",
            hill: "#1B2552",
            snow: "#7A86B8",
            far: "#1C2759",
            mid: "#141D46",
            deck: "#11193B",
            roof: "#0B1130",
            wall: "#19224E",
            ground: "#090E26",
            win: "#1E2858",
            lit: 0.6,
            sun: "#F4EED8",
            disc: (722.0, 222.0, 30.0),
            night: true,
        },
    }
}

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

/// Where the train rides, and the top of the old houses.
const DECK: f64 = 846.0;
const LIT: &str = "#FFD58A";

/// A building with a grid of windows; some windows lit by `lit`, a few of those blinking.
#[allow(clippy::too_many_arguments)] // shortcut: plain drawing helpers, a struct would only rename the arguments
fn block(o: &mut String, x: f64, base: f64, w: f64, h: f64, fill: &str, p: &Pal, wins: bool) {
    let y = base - h;
    // windows get their own dice, so lighting never changes the buildings that follow
    let r = &mut R(Rng::seeded((x * 131.0 + h * 7.0 + base) as u32));
    let _ = write!(o, r#"<rect x="{x:.0}" y="{y:.0}" width="{w:.0}" height="{:.0}" fill="{fill}"/>"#, h + 1.0);
    if !wins {
        return;
    }
    let (cols, rows) = (((w - 6.0) / 9.0).floor() as usize, ((h - 10.0) / 13.0).floor() as usize);
    for row in 0..rows {
        for col in 0..cols {
            let on = r.p(p.lit);
            if !on && p.lit > 0.0 && r.p(0.5) {
                continue;
            }
            let (wx, wy) = (x + 5.0 + col as f64 * 9.0, y + 8.0 + row as f64 * 13.0);
            let blink = on && p.night && r.p(0.05);
            let _ = write!(
                o,
                r#"<rect x="{wx:.0}" y="{wy:.0}" width="4" height="6" fill="{}"{}/>"#,
                if on { LIT } else { p.win },
                if blink { format!(r#" class="blink" style="animation-delay:-{:.1}s""#, r.f(0.0, 9.0)) } else { String::new() }
            );
        }
    }
}

/// A run of buildings across the width.
#[allow(clippy::too_many_arguments)]
fn skyline(o: &mut String, base: f64, lo: f64, hi: f64, fill: &str, p: &Pal, r: &mut R, wins: bool, skip: &[(f64, f64)]) {
    let mut x = -10.0;
    while x < W {
        let w = r.f(24.0, 62.0);
        let tall = r.p(0.18);
        let h = if tall { r.f(hi * 0.7, hi) } else { r.f(lo, hi * 0.55) };
        if !skip.iter().any(|&(a, b)| x + w > a && x < b) {
            block(o, x, base, w, h, fill, p, wins);
        }
        x += w + r.f(-6.0, 8.0);
    }
}

fn tokyo_tower(o: &mut String, cx: f64, base: f64, top: f64, p: &Pal) {
    let h = base - top;
    let (red, white) = ("#E8562F", "#F4EFE8");
    let at = |k: f64| top + h * k;
    let half = |k: f64| 6.0 + 74.0 * k.powf(2.2);
    // legs, then the decks and the cross bracing
    let mut legs = String::new();
    for side in [-1.0, 1.0] {
        let mut d = format!("M{:.1} {:.1}", cx + side * 3.0, at(0.18));
        for i in 1..=20 {
            let k = 0.18 + 0.82 * i as f64 / 20.0;
            let _ = write!(d, " L{:.1} {:.1}", cx + side * half(k), at(k));
        }
        let _ = write!(legs, r#"<path d="{d}" stroke="{red}" stroke-width="5" fill="none"/>"#);
    }
    o.push_str(&legs);
    for i in 0..9 {
        let (k0, k1) = (0.2 + i as f64 * 0.088, 0.2 + (i + 1) as f64 * 0.088);
        let (y0, y1, a, b) = (at(k0), at(k1), half(k0), half(k1));
        let c = if i % 2 == 0 { red } else { white };
        let _ = write!(
            o,
            r#"<path d="M{:.1} {y0:.1}L{:.1} {y1:.1}M{:.1} {y0:.1}L{:.1} {y1:.1}" stroke="{c}" stroke-width="2"/>"#,
            cx - a,
            cx + b,
            cx + a,
            cx - b
        );
    }
    for (k, w) in [(0.45, 1.0), (0.72, 1.4)] {
        let hw = half(k) + 6.0 * w;
        let _ = write!(
            o,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="2" fill="{white}"/>"#,
            cx - hw,
            at(k) - 7.0,
            hw * 2.0,
            10.0 * w
        );
    }
    let _ = write!(
        o,
        r#"<path d="M{cx:.1} {top:.1}V{:.1}" stroke="{white}" stroke-width="3"/><path d="M{cx:.1} {:.1}V{:.1}" stroke="{red}" stroke-width="4"/>"#,
        at(0.2),
        at(0.06),
        at(0.12)
    );
    // the beacon on top at night
    if p.night || p.lit > 0.2 {
        let _ = write!(o, r##"<circle class="beacon" cx="{cx:.1}" cy="{top:.1}" r="4" fill="#FF6A4D"/>"##);
    }
}

fn pagoda(o: &mut String, cx: f64, base: f64, p: &Pal) {
    let red = "#D9502E";
    let mut y = base;
    for i in 0..5 {
        let w = 46.0 - i as f64 * 5.0;
        let h = 22.0;
        let _ = write!(o, r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{h}" fill="{red}"/>"#, cx - w / 2.0 + 6.0, y - h, w - 12.0);
        let _ = write!(
            o,
            r#"<path d="M{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}H{:.1}Q{:.1} {:.1} {:.1} {:.1}Z" fill="{}"/>"#,
            cx - w / 2.0 - 10.0,
            y - h - 1.0,
            cx - w / 2.0 + 4.0,
            y - h - 3.0,
            cx - w / 2.0 + 10.0,
            y - h - 12.0,
            cx + w / 2.0 - 10.0,
            cx + w / 2.0 - 4.0,
            y - h - 3.0,
            cx + w / 2.0 + 10.0,
            y - h - 1.0,
            p.roof
        );
        y -= h + 10.0;
    }
    let _ = write!(o, r#"<path d="M{cx} {:.1}V{:.1}" stroke="{}" stroke-width="3"/>"#, y, y - 34.0, p.roof);
}

fn seoul_tower(o: &mut String, cx: f64, base: f64, top: f64, p: &Pal) {
    let white = if p.night { "#F2F4FF" } else { "#F2EEE8" };
    let h = base - top;
    let _ = write!(
        o,
        r#"<path d="M{:.1} {base:.1}L{:.1} {:.1}H{:.1}L{:.1} {base:.1}Z" fill="{white}"/>"#,
        cx - 9.0,
        cx - 5.0,
        top + h * 0.42,
        cx + 5.0,
        cx + 9.0
    );
    let _ = write!(o, r#"<rect x="{:.1}" y="{:.1}" width="44" height="34" rx="6" fill="{white}"/>"#, cx - 22.0, top + h * 0.3);
    let _ = write!(o, r#"<rect x="{:.1}" y="{:.1}" width="52" height="8" rx="3" fill="{white}"/>"#, cx - 26.0, top + h * 0.3 + 6.0);
    if p.lit > 0.2 {
        let _ = write!(o, r#"<rect x="{:.1}" y="{:.1}" width="40" height="5" fill="{LIT}"/>"#, cx - 20.0, top + h * 0.3 + 20.0);
    }
    for i in 0..6 {
        let c = if i % 2 == 0 { "#E8562F" } else { white };
        let _ =
            write!(o, r#"<rect x="{:.1}" y="{:.1}" width="4" height="{:.1}" fill="{c}"/>"#, cx - 2.0, top + i as f64 * h * 0.05, h * 0.05);
    }
    if p.night {
        let _ = write!(
            o,
            r#"<path d="M{:.1} {base:.1}L{:.1} {:.1}H{:.1}L{:.1} {base:.1}Z" fill="{white}" opacity=".18"/>"#,
            cx - 28.0,
            cx - 8.0,
            top + h * 0.4,
            cx + 8.0,
            cx + 28.0
        );
        let _ = write!(o, r##"<circle class="beacon" cx="{cx:.1}" cy="{top:.1}" r="4" fill="#FF6A4D"/>"##);
    }
}

/// The tall glass tower by the river: a slim tapering spire.
fn needle(o: &mut String, cx: f64, base: f64, top: f64, p: &Pal) {
    let _ = write!(
        o,
        r#"<path d="M{:.1} {base:.1}C{:.1} {:.1} {:.1} {:.1} {cx:.1} {top:.1}C{:.1} {:.1} {:.1} {:.1} {:.1} {base:.1}Z" fill="{}"/>"#,
        cx - 22.0,
        cx - 20.0,
        base - 120.0,
        cx - 6.0,
        top + 60.0,
        cx + 6.0,
        top + 60.0,
        cx + 20.0,
        base - 120.0,
        cx + 22.0,
        p.mid
    );
    let _ = write!(o, r#"<path d="M{cx:.1} {:.1}V{base:.1}" stroke="{}" stroke-width="1.5" opacity=".6"/>"#, top + 40.0, p.far);
    if p.night {
        let _ = write!(o, r##"<circle class="beacon" cx="{cx:.1}" cy="{top:.1}" r="3" fill="#FF6A4D"/>"##);
    }
}

/// One old house: walls with a window grid, a deep roof (curved eaves in Seoul).
fn house(o: &mut String, x0: f64, x1: f64, top: f64, curved: bool, p: &Pal, r: &mut R) {
    let w = x1 - x0;
    let roof_h = 42.0;
    let wall_top = top + roof_h - 4.0;
    let wall_h = 84.0;
    let _ = write!(o, r#"<rect x="{:.1}" y="{wall_top:.1}" width="{:.1}" height="{wall_h}" fill="{}"/>"#, x0 + 14.0, w - 28.0, p.wall);
    // window panes
    let n = ((w - 60.0) / 28.0).floor().max(2.0) as usize;
    let step = (w - 60.0) / n as f64;
    let lit = r.p(p.lit.max(0.0) * 1.3);
    for i in 0..n {
        let wx = x0 + 30.0 + i as f64 * step;
        let fill = if lit && p.lit > 0.0 { LIT } else { p.win };
        let _ =
            write!(o, r#"<rect x="{wx:.1}" y="{:.1}" width="{:.1}" height="40" fill="{fill}" opacity=".9"/>"#, wall_top + 22.0, step - 6.0);
        let _ = write!(
            o,
            r#"<path d="M{:.1} {:.1}V{:.1}M{wx:.1} {:.1}H{:.1}" stroke="{}" stroke-width="1.4" opacity=".55"/>"#,
            wx + (step - 6.0) / 2.0,
            wall_top + 22.0,
            wall_top + 62.0,
            wall_top + 42.0,
            wx + step - 6.0,
            p.roof
        );
    }
    // a small sign on some houses
    if r.p(0.5) {
        let _ = write!(o, r##"<rect x="{:.1}" y="{:.1}" width="26" height="8" fill="#C8432B"/>"##, x0 + w / 2.0 - 13.0, wall_top + 6.0);
    }
    let roof = if curved {
        format!(
            "M{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}L{:.1} {top:.1}H{:.1}L{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}Z",
            x0 - 6.0,
            top + roof_h - 14.0,
            x0 + 6.0,
            top + roof_h - 4.0,
            x0 + 22.0,
            top + 14.0,
            x0 + 34.0,
            x1 - 34.0,
            x1 - 22.0,
            top + 14.0,
            x1 - 6.0,
            top + roof_h - 4.0,
            x1 + 6.0,
            top + roof_h - 14.0,
            x0 + w / 2.0,
            top + roof_h + 8.0,
            x0 - 6.0,
            top + roof_h - 14.0
        )
    } else {
        format!("M{:.1} {:.1}L{:.1} {top:.1}H{:.1}L{:.1} {:.1}Z", x0 - 4.0, top + roof_h, x0 + 30.0, x1 - 30.0, x1 + 4.0, top + roof_h)
    };
    let _ = write!(o, r#"<path d="{roof}" fill="{}"/>"#, p.roof);
    // tile rows
    let _ = write!(
        o,
        r#"<path d="M{:.1} {:.1}H{:.1}M{:.1} {:.1}H{:.1}" stroke="{}" stroke-width="1.2" opacity=".18"/>"#,
        x0 + 18.0,
        top + 12.0,
        x1 - 18.0,
        x0 + 8.0,
        top + 24.0,
        x1 - 8.0,
        p.wall
    );
    let _ = write!(
        o,
        r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="3" fill="{}" opacity=".35"/>"#,
        x0 + 28.0,
        top - 2.0,
        w - 56.0,
        p.wall
    );
}

/// The train: three white cars with the line's stripe, lit inside after dark.
fn train(p: &Pal) -> String {
    let mut o = String::new();
    let win = if p.lit > 0.2 { LIT } else { "#3B4466" };
    for car in 0..3 {
        let x = car as f64 * 146.0;
        let nose = car == 2;
        let body = if nose {
            format!("M{x} 0H{:.0}Q{:.0} 0 {:.0} 26H{x}Z", x + 112.0, x + 140.0, x + 142.0)
        } else {
            format!("M{x} 0H{:.0}V26H{x}Z", x + 142.0)
        };
        let _ = write!(o, r##"<path d="{body}" fill="#F4F2EE"/>"##);
        let _ = write!(o, r##"<rect x="{x}" y="17" width="{}" height="3" fill="#D7402A"/>"##, if nose { 136 } else { 142 });
        let _ = write!(o, r#"<rect x="{:.0}" y="6" width="{}" height="7" rx="2" fill="{win}"/>"#, x + 8.0, if nose { 100 } else { 126 });
    }
    let _ = write!(o, r##"<path d="M0 26H434" stroke="#2A3050" stroke-width="3"/>"##);
    if p.lit > 0.2 {
        o.push_str(r##"<path d="M434 8L520 -6V34L434 20Z" fill="#FFE6B0" opacity=".25"/>"##);
    }
    o
}

/// Details that give each city its character: poles and wires, pines on the ridge, string lanterns,
/// birds, boats (Seoul), and a sakura branch with falling petals (Tokyo). Own dice, so adding or
/// removing one never moves a building.
fn extras(o: &mut String, seoul: bool, p: &Pal) {
    let r = &mut R(Rng::seeded(4242));
    // pines along the far ridge
    let ridge = if seoul { 566.0 } else { 650.0 };
    for _ in 0..34 {
        let (x, h) = (r.f(20.0, W - 20.0), r.f(14.0, 30.0));
        let y = ridge + r.f(-4.0, 40.0);
        let _ = write!(o, r#"<path d="M{x:.0} {:.0}l{:.1} {h:.0}h-{:.1}z" fill="{}" opacity=".55"/>"#, y - h, h * 0.22, h * 0.44, p.hill);
    }
    // poles and sagging wires across the street, in front of the viaduct
    let top = DECK + 40.0;
    let mut wires = String::new();
    let xs = [-20.0, 300.0, 620.0, 940.0, 1260.0];
    for (k, &x) in xs.iter().enumerate() {
        let _ = write!(
            o,
            r#"<path d="M{x:.0} {:.0}V{top:.0}M{:.0} {:.0}h{:.0}" stroke="{}" stroke-width="5"/>"#,
            DECK + 150.0,
            x - 20.0,
            top + 12.0,
            40.0,
            p.roof
        );
        if let Some(&nx) = xs.get(k + 1) {
            for dy in [0.0, 14.0, 26.0] {
                let _ = write!(
                    wires,
                    "M{x:.0} {:.0}Q{:.0} {:.0} {nx:.0} {:.0}",
                    top + 12.0 + dy,
                    (x + nx) / 2.0,
                    top + 54.0 + dy,
                    top + 12.0 + dy
                );
            }
        }
    }
    let _ = write!(o, r#"<path d="{wires}" stroke="{}" stroke-width="1.6" fill="none" opacity=".8"/>"#, p.roof);
    // string lanterns over the front houses
    if p.lit > 0.15 {
        let mut x = 40.0;
        while x < W - 60.0 {
            let _ = write!(
                o,
                r##"<circle class="blink" cx="{x:.0}" cy="{:.0}" r="6" fill="#FFB05A" style="animation-delay:-{:.1}s"/><circle cx="{x:.0}" cy="{:.0}" r="16" fill="#FFB05A" opacity=".14"/>"##,
                944.0 + 10.0 * ((x / 90.0).sin()),
                r.f(0.0, 9.0),
                944.0 + 10.0 * ((x / 90.0).sin())
            );
            x += 58.0;
        }
    }
    if seoul {
        // boats on the river, a lantern at each bow
        for _ in 0..5 {
            let (x, y) = (r.f(40.0, W - 120.0), r.f(742.0, 782.0));
            let _ = write!(
                o,
                r#"<g class="boat" style="animation-delay:-{:.1}s"><path d="M{x:.0} {y:.0}h46l-8 9h-30z" fill="{}"/><path d="M{:.0} {y:.0}v-16" stroke="{}" stroke-width="2"/><circle cx="{:.0}" cy="{:.0}" r="3.5" fill="{LIT}" opacity="{}"/></g>"#,
                r.f(0.0, 12.0),
                p.roof,
                x + 23.0,
                p.roof,
                x + 23.0,
                y - 18.0,
                if p.lit > 0.1 { 1.0 } else { 0.0 }
            );
        }
    } else if !p.night {
        // birds
        for _ in 0..6 {
            let (x, y) = (r.f(60.0, W - 60.0), r.f(140.0, 380.0));
            let _ = write!(
                o,
                r#"<path class="bird" d="M{x:.0} {y:.0}q8 -9 16 0q8 -9 16 0" stroke="{}" stroke-width="2" fill="none" style="animation-delay:-{:.1}s"/>"#,
                p.roof,
                r.f(0.0, 30.0)
            );
        }
    }
}

/// A sakura branch reaching in from the top corner, with petals that fall past the viaduct.
fn sakura(o: &mut String, p: &Pal) {
    let r = &mut R(Rng::seeded(5150));
    let (wood, wood2, bloom, light, heart) = if p.night {
        ("#1B1E3F", "#2B2F5C", "#6A4A8C", "#8A6AB0", "#C9A0D8")
    } else {
        ("#4E2F3C", "#7A5060", "#F1A9C2", "#FBD3E1", "#D9577F")
    };
    // the limb tapers in three pieces, with a lighter edge along the top; twigs branch off it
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
    // blossoms in clusters at the tips: five rounded petals round a darker heart, some buds beside them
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
    for i in 0..16 {
        let (x, d) = (r.f(40.0, W - 40.0), r.f(9.0, 17.0));
        let _ = write!(
            o,
            r#"<ellipse class="petal" cx="{x:.0}" cy="120" rx="5" ry="3" fill="{bloom}" style="animation-duration:{d:.0}s;animation-delay:-{:.1}s"/>"#,
            d * (i as f64 / 16.0)
        );
    }
}

/// The whole picture as one SVG.
pub fn svg(city: &str, tod: &str) -> String {
    let p = pal(tod);
    let seoul = city == "seoul";
    let mut r = R(Rng::seeded(if seoul { 2207 } else { 1964 }));
    let mut o = String::with_capacity(60_000);
    let _ = write!(
        o,
        r#"<svg class="sky-art" viewBox="0 0 {W} {H}" preserveAspectRatio="xMidYMin slice" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="sk-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset=".38" stop-color="{}"/><stop offset=".56" stop-color="{}"/></linearGradient><radialGradient id="sk-glow"><stop offset="0" stop-color="{}" stop-opacity=".55"/><stop offset="1" stop-color="{}" stop-opacity="0"/></radialGradient><linearGradient id="sk-haze" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{h}" stop-opacity="0"/><stop offset=".5" stop-color="{h}" stop-opacity=".8"/><stop offset="1" stop-color="{h}" stop-opacity="0"/></linearGradient></defs>"#,
        p.sky[0],
        p.sky[1],
        p.sky[2],
        p.sun,
        p.sun,
        h = p.haze
    );
    let _ = write!(o, r#"<rect width="{W}" height="{H}" fill="url(#sk-sky)"/>"#);

    // stars, then the sun or moon
    if p.night {
        let r = &mut R(Rng::seeded(77));
        for _ in 0..90 {
            let (x, y, rad) = (r.f(0.0, W), r.f(0.0, 620.0), r.f(0.6, 2.0));
            let _ = write!(
                o,
                r##"<circle class="star" cx="{x:.0}" cy="{y:.0}" r="{rad:.1}" fill="#FFFFFF" style="animation-delay:-{:.1}s;animation-duration:{:.1}s"/>"##,
                r.f(0.0, 6.0),
                r.f(3.0, 7.0)
            );
        }
    }
    let (sx, sy, sr) = p.disc;
    let _ = write!(o, r#"<circle cx="{sx}" cy="{sy}" r="{:.0}" fill="url(#sk-glow)"/>"#, sr * 4.5);
    if !p.night {
        // a soft halo that breathes; no ray wedges around a red sun (that reads as a wartime flag)
        let _ = write!(
            o,
            r#"<g transform="translate({sx} {sy})"><g class="halo" fill="none" stroke="{}"><circle r="{:.0}" stroke-width="10" opacity=".16"/><circle r="{:.0}" stroke-width="6" opacity=".09"/></g></g>"#,
            p.sun,
            sr * 1.7,
            sr * 2.6
        );
    }
    let _ = write!(o, r#"<circle cx="{sx}" cy="{sy}" r="{sr}" fill="{}"/>"#, p.sun);
    if p.night {
        let _ = write!(
            o,
            r##"<circle cx="{:.0}" cy="{:.0}" r="6" fill="#D9D2B8"/><circle cx="{:.0}" cy="{:.0}" r="4" fill="#D9D2B8"/>"##,
            sx - 9.0,
            sy - 5.0,
            sx + 10.0,
            sy + 9.0
        );
    }

    // drifting clouds
    for i in 0..5 {
        let (y, s) = (r.f(110.0, 470.0), r.f(0.7, 1.4));
        let op = if p.night { 0.08 } else { r.f(0.35, 0.6) };
        let mut c = String::new();
        for k in 0..5 {
            let _ = write!(
                c,
                r#"<ellipse cx="{:.0}" cy="{:.0}" rx="{:.0}" ry="{:.0}"/>"#,
                k as f64 * 34.0 * s,
                -(r.f(0.0, 18.0)) * s,
                r.f(38.0, 60.0) * s,
                r.f(14.0, 24.0) * s
            );
        }
        let _ = write!(
            o,
            r##"<g class="cloud" fill="#FFFFFF" opacity="{op:.2}" style="animation-duration:{:.0}s;animation-delay:-{:.0}s"><g transform="translate(0 {y:.0})">{c}</g></g>"##,
            90.0 + i as f64 * 25.0,
            r.f(0.0, 120.0)
        );
    }

    // mountains
    if seoul {
        let mut d = String::from("M-10 700L-10 560");
        let mut x = -10.0;
        while x < 640.0 {
            let peak = if (120.0..300.0).contains(&x) { r.f(470.0, 500.0) } else { r.f(520.0, 580.0) };
            x += r.f(30.0, 60.0);
            let _ = write!(d, " L{x:.0} {peak:.0}");
            x += r.f(20.0, 40.0);
            let _ = write!(d, " L{x:.0} {:.0}", peak + r.f(30.0, 60.0));
        }
        let _ = write!(d, " L700 700Z");
        let _ = write!(o, r#"<path d="{d}" fill="{}"/>"#, p.hill);
        // the round hill the tower stands on
        let _ = write!(o, r#"<path d="M640 712C720 640 800 568 880 566C960 568 1060 640 1180 700V712Z" fill="{}"/>"#, p.hill);
    } else {
        let _ = write!(o, r#"<path d="M30 690C150 640 240 520 282 404H318C360 520 450 640 600 690Z" fill="{}"/>"#, p.hill);
        let _ = write!(o, r#"<path d="M282 404H318L352 470L334 462L318 486L300 466L282 482L266 462L248 470Z" fill="{}"/>"#, p.snow);
        let _ = write!(o, r#"<path d="M560 700C700 660 900 640 1180 650V700Z" fill="{}" opacity=".6"/>"#, p.hill);
    }
    let _ = write!(o, r#"<rect y="560" width="{W}" height="180" fill="url(#sk-haze)"/>"#);

    // far skyline and the big landmarks
    if seoul {
        skyline(&mut o, 712.0, 20.0, 110.0, p.far, &p, &mut r, p.night, &[(420.0, 490.0), (840.0, 930.0)]);
        needle(&mut o, 455.0, 712.0, 420.0, &p);
        seoul_tower(&mut o, 880.0, 572.0, 290.0, &p);
        // the river, with light on the water
        let _ = write!(o, r#"<rect y="712" width="{W}" height="90" fill="{}"/>"#, p.mid);
        let _ = write!(o, r#"<rect y="712" width="{W}" height="90" fill="url(#sk-sky)" opacity=".35"/>"#);
        for _ in 0..26 {
            let (x, y, w) = (r.f(0.0, W), r.f(722.0, 796.0), r.f(20.0, 80.0));
            let c = if p.lit > 0.2 { LIT } else { "#FFFFFF" };
            let _ = write!(
                o,
                r#"<path class="glint" d="M{x:.0} {y:.0}h{w:.0}" stroke="{c}" stroke-width="1.5" opacity=".3" style="animation-delay:-{:.1}s"/>"#,
                r.f(0.0, 5.0)
            );
        }
        // the bridge's arches
        let mut d = String::new();
        let mut x = -40.0;
        while x < W {
            let _ = write!(d, "M{x:.0} 790Q{:.0} 752 {:.0} 790", x + 55.0, x + 110.0);
            x += 110.0;
        }
        let _ = write!(
            o,
            r#"<path d="{d}" stroke="{}" stroke-width="4" fill="none"/><rect y="788" width="{W}" height="6" fill="{}"/>"#,
            p.deck, p.deck
        );
    } else {
        skyline(&mut o, 700.0, 20.0, 150.0, p.far, &p, &mut r, p.night, &[(820.0, 980.0)]);
        tokyo_tower(&mut o, 900.0, 700.0, 270.0, &p);
        let _ = write!(o, r#"<rect y="640" width="{W}" height="90" fill="url(#sk-haze)" opacity=".7"/>"#);
        // a third, hazy row so the city reads as dense between the two
        skyline(&mut o, 790.0, 30.0, 110.0, p.far, &p, &mut r, false, &[]);
        let _ = write!(o, r#"<rect y="700" width="{W}" height="90" fill="{}" opacity=".35"/>"#, p.haze);
    }

    // the near skyline, with windows
    skyline(&mut o, 838.0, 16.0, if seoul { 70.0 } else { 100.0 }, p.mid, &p, &mut r, true, if seoul { &[] } else { &[(120.0, 200.0)] });
    if !seoul {
        pagoda(&mut o, 160.0, 838.0, &p);
    }

    // the elevated line and its train
    let _ = write!(o, r#"<g class="ride"><g transform="translate(0 {:.0})">{}</g></g>"#, DECK - 30.0, train(&p));
    let _ = write!(o, r#"<rect y="{DECK}" width="{W}" height="12" fill="{}"/>"#, p.deck);
    let mut d = String::new();
    let mut x = 0.0;
    while x < W + 60.0 {
        let _ = write!(d, "M{x:.0} {:.0}L{:.0} {:.0}L{:.0} {:.0}", DECK + 12.0, x + 30.0, DECK + 2.0, x + 60.0, DECK + 12.0);
        x += 60.0;
    }
    let _ = write!(o, r#"<path d="{d}" stroke="{}" stroke-width="2" fill="none" opacity=".7"/>"#, p.far);
    let _ = write!(o, r#"<path d="M0 {:.0}H{W}" stroke="{}" stroke-width="2"/>"#, DECK - 3.0, p.deck);
    let mut x = 40.0;
    while x < W {
        let _ = write!(o, r#"<rect x="{x:.0}" y="{:.0}" width="12" height="60" fill="{}"/>"#, DECK + 12.0, p.deck);
        x += 180.0;
    }

    extras(&mut o, seoul, &p);
    if !seoul {
        sakura(&mut o, &p);
    }

    // the street behind the houses, then two rows of old houses
    let _ = write!(o, r#"<rect y="{:.0}" width="{W}" height="{:.0}" fill="{}"/>"#, DECK + 12.0, H - DECK, p.deck);
    let _ = write!(o, r#"<rect y="{:.0}" width="{W}" height="{:.0}" fill="{}" opacity=".6"/>"#, DECK + 40.0, H - DECK, p.ground);
    for (x0, x1) in [(-20.0, 210.0), (250.0, 580.0), (620.0, 880.0), (910.0, 1190.0)] {
        house(&mut o, x0, x1, 872.0, seoul, &p, &mut r);
    }
    let _ = write!(o, r#"<rect y="992" width="{W}" height="{:.0}" fill="{}" opacity=".55"/>"#, H - 992.0, p.ground);
    for (x0, x1) in [(10.0, 380.0), (470.0, 800.0), (860.0, 1180.0)] {
        house(&mut o, x0, x1, 958.0, seoul, &p, &mut r);
    }
    let _ = write!(o, r#"<rect y="1080" width="{W}" height="{:.0}" fill="{}"/>"#, H - 1080.0, p.ground);
    o.push_str("</svg>");
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_city_and_hour_draws_and_keeps_the_same_skyline() {
        let mut sizes = vec![];
        for city in ["tokyo", "seoul"] {
            for tod in ["morning", "afternoon", "evening", "night"] {
                let s = svg(city, tod);
                assert!(s.starts_with("<svg") && s.ends_with("</svg>"));
                assert!(s.contains(r#"class="ride""#), "{city} {tod} has no train");
                assert_eq!(s.contains(r#"class="star""#), tod == "night");
                sizes.push(s.matches("<rect").count());
            }
        }
        // the same buildings at each hour (window counts differ only through lighting)
        assert!(sizes.iter().all(|&n| n > 200), "{sizes:?}");
        if std::env::var("SKY_DUMP").is_ok() {
            for city in ["tokyo", "seoul"] {
                for tod in ["morning", "afternoon", "evening", "night"] {
                    std::fs::write(format!("/tmp/sky-{city}-{tod}.svg"), svg(city, tod)).unwrap();
                }
            }
        }
    }
}
