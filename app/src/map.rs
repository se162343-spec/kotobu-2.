//! The Learn map: one unit as a stretch of rail line, stations for its lessons, and the
//! neighbourhood drawn around them. A vertical zigzag on a phone, a horizontal one on a PC.
use leptos::prelude::*;

use kotobu_core::Rng;

use crate::data::{Art, Unit};
use crate::icons::icon;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Done,
    Now,
    Todo,
}

#[derive(Clone, Copy, Debug)]
struct Pt {
    x: f64,
    y: f64,
}

/// One cubic segment of the line.
#[derive(Clone, Copy, Debug)]
struct Seg([Pt; 4]);

impl Seg {
    fn d(&self) -> String {
        let [_, a, b, c] = self.0;
        format!("C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", a.x, a.y, b.x, b.y, c.x, c.y)
    }
    /// point and heading (degrees) at t
    fn at(&self, t: f64) -> (Pt, f64) {
        let [p0, p1, p2, p3] = self.0;
        let u = 1.0 - t;
        let x = u * u * u * p0.x + 3.0 * u * u * t * p1.x + 3.0 * u * t * t * p2.x + t * t * t * p3.x;
        let y = u * u * u * p0.y + 3.0 * u * u * t * p1.y + 3.0 * u * t * t * p2.y + t * t * t * p3.y;
        let dx = 3.0 * u * u * (p1.x - p0.x) + 6.0 * u * t * (p2.x - p1.x) + 3.0 * t * t * (p3.x - p2.x);
        let dy = 3.0 * u * u * (p1.y - p0.y) + 6.0 * u * t * (p2.y - p1.y) + 3.0 * t * t * (p3.y - p2.y);
        (Pt { x, y }, dy.atan2(dx).to_degrees())
    }
}

/// Where everything goes, worked out without the DOM.
struct Layout {
    w: f64,
    h: f64,
    wide: bool,
    stations: Vec<Pt>,
    lead_in: Pt,
    segs: Vec<Seg>,
    tail: Seg,
    /// the river's centre line, crossing between the third and fourth stops
    river: Vec<Pt>,
}

fn phone(n: usize, w: f64) -> Layout {
    let y = |i: usize| 52.0 + i as f64 * 88.0;
    let x = |i: usize| if i.is_multiple_of(2) { w - 47.0 } else { 47.0 };
    let stations: Vec<Pt> = (0..n).map(|i| Pt { x: x(i), y: y(i) }).collect();
    let segs =
        stations.windows(2).map(|p| Seg([p[0], Pt { x: p[0].x, y: p[0].y + 50.0 }, Pt { x: p[1].x, y: p[0].y + 38.0 }, p[1]])).collect();
    let last = stations[n - 1];
    let tail = Seg([last, Pt { x: last.x, y: last.y + 30.0 }, Pt { x: last.x, y: last.y + 50.0 }, Pt { x: last.x, y: last.y + 70.0 }]);
    let river = if n > 3 {
        let mid = y(2) + 44.0;
        (0..=((w + 40.0) / 8.0) as usize)
            .map(|k| {
                let x = -20.0 + k as f64 * 8.0;
                Pt { x, y: mid + 6.0 - 14.0 * ((x + 20.0) / (w + 40.0) * std::f64::consts::TAU * 1.1).sin() }
            })
            .collect()
    } else {
        Vec::new()
    };
    Layout { w, h: y(n - 1) + 72.0, wide: false, lead_in: Pt { x: stations[0].x, y: 0.0 }, stations, segs, tail, river }
}

fn desktop(n: usize, w: f64) -> Layout {
    let h = 520.0;
    let gap = (w - 188.0) / (n.max(2) - 1) as f64;
    let x = |i: usize| 94.0 + i as f64 * gap;
    let y = |i: usize| if i.is_multiple_of(2) { 190.0 } else { 350.0 };
    let stations: Vec<Pt> = (0..n).map(|i| Pt { x: x(i), y: y(i) }).collect();
    let segs = stations
        .windows(2)
        .map(|p| Seg([p[0], Pt { x: p[0].x + gap / 2.0, y: p[0].y }, Pt { x: p[1].x - gap / 2.0, y: p[1].y }, p[1]]))
        .collect();
    let last = stations[n - 1];
    let tail = Seg([last, Pt { x: last.x + 40.0, y: last.y }, Pt { x: last.x + 60.0, y: 270.0 }, Pt { x: w + 20.0, y: 250.0 }]);
    let river = if n > 3 {
        let mid = (x(2) + x(3)) / 2.0;
        (0..=((h + 40.0) / 8.0) as usize)
            .map(|k| {
                let y = -20.0 + k as f64 * 8.0;
                Pt { x: mid + 10.0 - 18.0 * ((y + 20.0) / (h + 40.0) * std::f64::consts::TAU * 1.1).sin(), y }
            })
            .collect()
    } else {
        Vec::new()
    };
    Layout { w, h, wide: true, lead_in: Pt { x: -20.0, y: stations[0].y }, stations, segs, tail, river }
}

impl Layout {
    fn path(&self, upto: usize) -> String {
        let s = &self.stations;
        let mut d = format!("M{:.1} {:.1}L{:.1} {:.1}", self.lead_in.x, self.lead_in.y, s[0].x, s[0].y);
        for seg in self.segs.iter().take(upto) {
            d += &seg.d();
        }
        d
    }
    fn full(&self) -> String {
        self.path(self.segs.len()) + &self.tail.d()
    }
    /// Points along the whole line, with headings, for keeping the scenery off it.
    fn samples(&self) -> Vec<(Pt, f64)> {
        let mut out: Vec<(Pt, f64)> = (0..=8)
            .map(|k| {
                let (a, b) = (self.lead_in, self.stations[0]);
                let t = k as f64 / 8.0;
                (Pt { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t }, (b.y - a.y).atan2(b.x - a.x).to_degrees())
            })
            .collect();
        for seg in self.segs.iter().chain(std::iter::once(&self.tail)) {
            out.extend((1..=24).map(|k| seg.at(k as f64 / 24.0)));
        }
        out
    }
    /// The train: just before the next stop, or at the end of the line when the unit is done.
    fn train(&self, now: Option<usize>) -> (Pt, f64) {
        match now {
            Some(0) => {
                let s = self.stations[0];
                let (a, b) = (self.lead_in, s);
                (Pt { x: a.x + (b.x - a.x) * 0.55, y: a.y + (b.y - a.y) * 0.55 }, (b.y - a.y).atan2(b.x - a.x).to_degrees())
            }
            Some(k) => self.segs[k - 1].at(0.55),
            None => self.tail.at(0.6),
        }
    }
}

// ---------------- the neighbourhood ----------------

/// A coarse grid of what is already taken, so nothing sits on the line, a name or another piece.
struct Taken {
    w: f64,
    h: f64,
    cols: usize,
    cells: Vec<bool>,
}

const CELL: f64 = 4.0;

impl Taken {
    fn new(w: f64, h: f64) -> Self {
        let cols = (w / CELL).ceil() as usize + 1;
        Taken { w, h, cols, cells: vec![false; cols * ((h / CELL).ceil() as usize + 1)] }
    }
    fn range(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> impl Iterator<Item = usize> + '_ {
        let rows = self.cells.len() / self.cols;
        let c0 = (x0.max(0.0) / CELL) as usize;
        let c1 = ((x1.min(self.w) / CELL) as usize).min(self.cols - 1);
        let r0 = (y0.max(0.0) / CELL) as usize;
        let r1 = ((y1.min(self.h) / CELL) as usize).min(rows - 1);
        (r0..=r1)
            .flat_map(move |r| (c0..=c1).map(move |c| r * self.cols + c))
            .filter(move |_| x1 >= 0.0 && y1 >= 0.0 && c0 <= c1 && r0 <= r1)
    }
    fn fill(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        let idx: Vec<usize> = self.range(x0, y0, x1, y1).collect();
        for i in idx {
            self.cells[i] = true;
        }
    }
    fn free(&self, x: f64, y: f64, w: f64, h: f64) -> bool {
        x >= 2.0 && y >= 0.0 && x + w <= self.w - 2.0 && y + h <= self.h && !self.range(x, y, x + w, y + h).any(|i| self.cells[i])
    }
}

fn tree_svg() -> String {
    r#"<ellipse cx="11" cy="22" rx="7.2" ry="2.4" fill="var(--m-shadow)"/><rect x="9.8" y="12" width="2.4" height="10" fill="var(--m-roof)"/><circle cx="11" cy="10" r="8" fill="var(--m-tree)"/><circle cx="8.6" cy="8" r="4.4" fill="var(--m-tree2)"/>"#.into()
}

fn trees_svg() -> String {
    format!(r#"<g transform="translate(0 2) scale(1.15)">{}</g><g transform="translate(15 6)">{}</g>"#, tree_svg(), pine_svg())
}

fn pine_svg() -> String {
    r#"<rect x="8.8" y="16" width="2.4" height="5.4" fill="var(--m-roof)"/><path d="M1.9 17L10 7.9L18.1 17Z" fill="var(--m-tree)"/><path d="M3.7 11.5L10 2.5L16.3 11.5Z" fill="var(--m-tree2)"/>"#.into()
}

struct Scene {
    /// all the pieces, as one SVG layer
    art: String,
    river: String,
    bridge: String,
}

/// Lays out the neighbourhood: a big piece in the open corners between stops, small ones near the
/// stops, then trees wherever there is room. Pieces past the next stop are drawn dim.
fn scene(lay: &Layout, pool: &[(String, u32, u32, String)], label_w: &[f64], reached: usize, seed: u32) -> Scene {
    let mut g = Taken::new(lay.w, lay.h);
    let line = lay.samples();
    for (p, _) in &line {
        g.fill(p.x - 15.0, p.y - 15.0, p.x + 15.0, p.y + 15.0);
    }
    for (i, s) in lay.stations.iter().enumerate() {
        g.fill(s.x - 41.0, s.y - 41.0, s.x + 41.0, s.y + 41.0);
        let lw = label_w[i];
        if lay.wide {
            let (y0, y1) = if i.is_multiple_of(2) { (s.y - 96.0, s.y - 30.0) } else { (s.y + 30.0, s.y + 96.0) };
            g.fill(s.x - lw / 2.0 - 6.0, y0, s.x + lw / 2.0 + 6.0, y1);
        } else if i.is_multiple_of(2) {
            g.fill(s.x - 37.0 - lw - 6.0, s.y - 24.0, s.x, s.y + 24.0);
        } else {
            g.fill(s.x, s.y - 24.0, s.x + 37.0 + lw + 6.0, s.y + 24.0);
        }
    }

    // the river, and a bridge where the line crosses it
    let (mut river, mut bridge) = (String::new(), String::new());
    if !lay.river.is_empty() {
        let d: String =
            lay.river.iter().enumerate().map(|(k, p)| format!("{}{:.1} {:.1}", if k == 0 { "M" } else { "L" }, p.x, p.y)).collect();
        river = format!(
            r#"<path d="{d}" stroke="var(--m-river1)" stroke-width="30" stroke-linejoin="round"/><path d="{d}" stroke="var(--m-river2)" stroke-width="16" stroke-linejoin="round" opacity=".7"/><path d="{d}" stroke="var(--m-sleeper)" stroke-width="1.4" stroke-dasharray="3 14" opacity=".6"/>"#
        );
        for p in &lay.river {
            g.fill(p.x - 18.0, p.y - 18.0, p.x + 18.0, p.y + 18.0);
        }
        let near = |q: &Pt| lay.river.iter().map(|r| (r.x - q.x).hypot(r.y - q.y)).fold(f64::MAX, f64::min);
        if let Some((p, a)) = line.iter().min_by(|a, b| near(&a.0).total_cmp(&near(&b.0))) {
            if near(p) < 12.0 {
                let posts: String = [-20, -12, -4, 4, 12, 20]
                    .iter()
                    .map(|x| format!(r#"<rect x="{}" y="-15" width="2" height="4" fill="var(--m-roof)"/><rect x="{}" y="11" width="2" height="4" fill="var(--m-roof)"/>"#, x - 1, x - 1))
                    .collect();
                bridge = format!(
                    r#"<g transform="translate({:.1} {:.1}) rotate({:.1})"><rect x="-26" y="-14" width="52" height="28" rx="3" fill="var(--m-stone)"/>{posts}<rect x="-26" y="-14" width="52" height="2" fill="var(--m-roof)" opacity=".5"/><rect x="-26" y="12" width="52" height="2" fill="var(--m-roof)" opacity=".5"/></g>"#,
                    p.x, p.y, a
                );
            }
        }
    }

    let mut rng = Rng::seeded(seed);
    let mut big: Vec<&(String, u32, u32, String)> = pool.iter().filter(|p| p.1 > 60).collect();
    let small: Vec<&(String, u32, u32, String)> = pool.iter().filter(|p| p.1 <= 60).collect();
    rng.shuffle(&mut big);
    let tree = ("tree".to_string(), 26, 30, format!(r#"<g transform="scale(1.15)">{}</g>"#, tree_svg()));
    let pine = ("trees".to_string(), 36, 32, trees_svg());
    let mut art = String::new();
    let nearest = |x: f64, y: f64| {
        lay.stations
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1.x - x).hypot(a.1.y - y).total_cmp(&(b.1.x - x).hypot(b.1.y - y)))
            .map_or(0, |(i, _)| i)
    };
    let mut try_at = |g: &mut Taken, piece: &(String, u32, u32, String), cx: f64, cy: f64, reach: f64| -> bool {
        let (w, h) = (piece.1 as f64, piece.2 as f64);
        let mut best: Option<(f64, f64)> = None;
        let mut bd = f64::MAX;
        let (mut y, mut x);
        y = cy - reach - h / 2.0;
        while y <= cy + reach - h / 2.0 {
            x = cx - reach - w / 2.0;
            while x <= cx + reach - w / 2.0 {
                let d = (x + w / 2.0 - cx).hypot(y + h / 2.0 - cy);
                if d < bd && g.free(x, y, w, h) {
                    bd = d;
                    best = Some((x, y));
                }
                x += 4.0;
            }
            y += 4.0;
        }
        let Some((x, y)) = best else { return false };
        g.fill(x - 3.0, y - 3.0, x + w + 3.0, y + h + 3.0);
        let dim = if nearest(x + w / 2.0, y + h / 2.0) > reached { " class=\"dim\"" } else { "" };
        art += &format!(r#"<g transform="translate({x:.0} {y:.0})"{dim}>{}</g>"#, piece.3);
        true
    };

    let n = lay.stations.len();
    let mut bi = 0;
    // big pieces: the open corners between each pair of stops
    for k in 0..n {
        let s = lay.stations[k];
        let corners: Vec<(f64, f64)> = if lay.wide {
            let nx = lay.stations.get(k + 1).map_or(s.x + 140.0, |p| p.x);
            let mx = (s.x + nx) / 2.0;
            if k.is_multiple_of(2) {
                vec![(s.x, s.y + 110.0), (mx, 70.0)]
            } else {
                vec![(s.x, s.y - 110.0), (mx, lay.h - 70.0)]
            }
        } else {
            let cy = s.y + 44.0;
            let left = s.x < lay.w / 2.0;
            vec![(if left { lay.w - 56.0 } else { 56.0 }, cy - 14.0), (if left { 56.0 } else { lay.w - 56.0 }, cy + 14.0)]
        };
        for (side, (cx, cy)) in corners.into_iter().enumerate() {
            if side == 1 && rng.float() < 0.35 {
                continue;
            }
            for t in 0..big.len() {
                if try_at(&mut g, big[(bi + t) % big.len()], cx, cy, if lay.wide { 64.0 } else { 44.0 }) {
                    bi = (bi + t + 1) % big.len();
                    break;
                }
            }
        }
    }
    // small pieces beside each stop, and a tree across from it
    for (k, s) in lay.stations.iter().enumerate() {
        let left = s.x < lay.w / 2.0;
        if let Some(p) = small.get((k + bi) % small.len().max(1)) {
            let (cx, cy) = if lay.wide {
                (s.x + 60.0, s.y + if k.is_multiple_of(2) { 60.0 } else { -60.0 })
            } else {
                (if left { 34.0 } else { lay.w - 34.0 }, s.y)
            };
            try_at(&mut g, p, cx, cy, 34.0);
        }
        let (cx, cy) = if lay.wide { (s.x - 60.0, s.y) } else { (if left { lay.w - 30.0 } else { 30.0 }, s.y + 50.0) };
        try_at(&mut g, &tree, cx, cy, 30.0);
    }
    // then trees wherever there is room
    let extra = if lay.wide { 14 } else { 7 };
    for k in 0..extra {
        let (cx, cy) = (rng.float() * lay.w, rng.float() * lay.h);
        try_at(&mut g, if k % 2 == 0 { &tree } else { &pine }, cx, cy, 50.0);
    }
    Scene { art, river, bridge }
}

#[component]
pub fn RailMap(
    unit: Unit,
    unit_index: usize,
    states: Vec<State>,
    lang: String,
    ui: String,
    width: f64,
    wide: bool,
    train_src: String,
    on_open: Callback<String>,
) -> impl IntoView {
    let art = expect_context::<StoredValue<Art>>();
    let n = unit.lessons.len().max(1);
    let lay = if wide { desktop(n, width) } else { phone(n, width) };
    let now = states.iter().position(|s| *s == State::Now);
    let reached = now.unwrap_or(n - 1);
    let done_upto = if states.iter().all(|s| *s == State::Done) { n - 1 } else { now.unwrap_or(0) };
    let base = lay.full();
    let gold = lay.path(done_upto);
    let show_gold = states.first().is_some_and(|s| *s == State::Done);
    let (tp, ang) = lay.train(now);
    // the sprite faces right; mirror it when the line runs left
    let flip = ang.abs() > 90.0;
    let rot = if flip { -(180.0 - ang.abs()) * ang.signum() } else { ang };
    let train_style = format!(
        "left: {:.0}px; top: {:.0}px; transform: rotate({:.1}deg){}",
        tp.x - 48.0,
        tp.y - 7.0,
        rot,
        if flip { " scaleX(-1)" } else { "" }
    );

    // label widths, estimated from the text, so the scenery keeps clear of the names
    let label_w: Vec<f64> = unit
        .lessons
        .iter()
        .map(|l| {
            let chars = l.title.get(&ui).chars().count().max(16) as f64;
            (chars * if wide { 7.8 } else { 8.8 }).min(if wide { 180.0 } else { width - 120.0 })
        })
        .collect();
    let seed = 7 + unit.lessons.first().map_or(0, |l| l.id.bytes().fold(0u32, |a, c| a.wrapping_mul(31).wrapping_add(c as u32)) % 9973);
    let sc = art.with_value(|a| scene(&lay, a.pieces(&lang), &label_w, reached, seed));
    let _ = unit_index;

    let stations = unit
        .lessons
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let st = states.get(i).copied().unwrap_or(State::Todo);
            let p = lay.stations[i];
            let title = l.title.get(&ui);
            let sub = match st {
                State::Done => format!("Stop {} · done", i + 1),
                State::Now => format!("Next stop · {} min", l.minutes),
                State::Todo => format!("Stop {} · {} min", i + 1, l.minutes),
            };
            let size = if st == State::Now { 62.0 } else { 46.0 };
            let (class, style) = if wide {
                let up = i.is_multiple_of(2);
                let top = if up { p.y - size / 2.0 - 62.0 } else { p.y - size / 2.0 };
                (format!("st v{}", if up { " up" } else { "" }), format!("left: {:.0}px; top: {:.0}px", p.x - 90.0, top))
            } else if i.is_multiple_of(2) {
                (
                    "st r".to_string(),
                    format!("right: {:.0}px; top: {:.0}px; max-width: {:.0}px", lay.w - p.x - size / 2.0, p.y - size / 2.0, lay.w - 60.0),
                )
            } else {
                (
                    "st".to_string(),
                    format!("left: {:.0}px; top: {:.0}px; max-width: {:.0}px", p.x - size / 2.0, p.y - size / 2.0, lay.w - 60.0),
                )
            };
            let class = format!(
                "{class} {}",
                match st {
                    State::Done => "done",
                    State::Now => "now",
                    State::Todo => "todo",
                }
            );
            let tile = match st {
                State::Done => view! { <span class="tile done">{icon("check")}</span> }.into_any(),
                State::Now => view! { <span class="tile now">{i + 1}</span> }.into_any(),
                State::Todo => view! { <span class="tile">{i + 1}</span> }.into_any(),
            };
            let id = l.id.clone();
            let label = format!("{title}, {sub}");
            view! {
                <button class=class style=style aria-label=label on:click=move |_| on_open.run(id.clone())>
                    {tile}
                    <div aria-hidden="true"><p class="nm">{title.clone()}</p><p class="sub">{sub.clone()}</p></div>
                </button>
            }
        })
        .collect_view();

    let h = lay.h;
    view! {
        <div class="map" style=format!("height: {h:.0}px")>
            <svg class="tk" aria-hidden="true" viewBox=format!("0 0 {:.0} {h:.0}", lay.w) width=format!("{:.0}", lay.w) height=format!("{h:.0}")>
                <ellipse cx=lay.w * 0.18 cy="70" rx="70" ry="40" fill="var(--m-park)"/>
                <ellipse cx=lay.w * 0.82 cy=h * 0.6 rx="64" ry="38" fill="var(--m-park)"/>
                <g inner_html=sc.river></g>
                <g inner_html=sc.bridge></g>
                <path d=base.clone() stroke="var(--m-casing)" stroke-width="18"/>
                <path d=base.clone() stroke="var(--m-track)" stroke-width="12"/>
                <path d=base stroke="var(--m-sleeper)" stroke-width="8" stroke-dasharray="2 8" stroke-linecap="butt"/>
                {show_gold.then(|| view! {
                    <path d=gold.clone() stroke="var(--accent)" stroke-width="12" opacity="0.16"/>
                    <path d=gold stroke="var(--accent)" stroke-width="4"/>
                })}
                <g class="art" inner_html=sc.art></g>
            </svg>
            <img class="mtrain" src=train_src alt="" style=train_style/>
            {stations}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_stations_zigzag_and_fit() {
        let l = phone(6, 350.0);
        assert_eq!(l.stations.len(), 6);
        assert_eq!(l.stations[0].x, 303.0);
        assert_eq!(l.stations[1].x, 47.0);
        assert!(l.h > l.stations[5].y);
        assert_eq!(l.segs.len(), 5);
    }

    #[test]
    fn segments_meet_the_stations() {
        let l = desktop(6, 1144.0);
        for (i, s) in l.segs.iter().enumerate() {
            let (a, _) = s.at(0.0);
            let (b, _) = s.at(1.0);
            assert!((a.x - l.stations[i].x).abs() < 1e-9 && (b.y - l.stations[i + 1].y).abs() < 1e-9);
        }
    }

    #[test]
    fn scenery_fills_in_and_keeps_off_the_line() {
        let l = phone(6, 350.0);
        let pool = vec![("block".to_string(), 70, 50, "<rect/>".to_string()), ("grove".to_string(), 50, 32, "<rect/>".to_string())];
        let sc = scene(&l, &pool, &[120.0; 6], 1, 7);
        assert!(sc.art.matches("<g ").count() >= 8, "too few pieces: {}", sc.art);
        assert!(!sc.bridge.is_empty(), "the line should cross the river on a bridge");
        // every piece's box stays clear of the track's centre line
        for g in sc.art.split("translate(").skip(1) {
            let nums: Vec<f64> = g.split(')').next().unwrap().split(' ').map(|n| n.parse().unwrap()).collect();
            for (p, _) in l.samples() {
                assert!(!(p.x > nums[0] + 4.0 && p.x < nums[0] + 30.0 && p.y > nums[1] + 4.0 && p.y < nums[1] + 26.0));
            }
        }
    }

    #[test]
    fn train_waits_before_the_next_stop() {
        let l = phone(6, 350.0);
        let (p, _) = l.train(Some(1));
        assert!(p.y > l.stations[0].y && p.y < l.stations[1].y);
        let (p, _) = l.train(Some(0));
        assert!(p.y < l.stations[0].y);
    }
}
