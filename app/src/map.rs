//! The Learn map: one unit as a stretch of rail line, stations for its lessons, and the
//! neighbourhood drawn around them. A vertical zigzag on a phone, a horizontal one on a PC.
use leptos::prelude::*;

use kotobu_core::Rng;

use crate::data::{t, Art, Unit};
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
    /// streets, as centre lines
    roads: Vec<Vec<Pt>>,
}

const TAU: f64 = std::f64::consts::TAU;

/// A wavy line across the map, along x (or along y when `vertical`).
fn wave(from: f64, to: f64, at: f64, amp: f64, turns: f64, phase: f64, vertical: bool) -> Vec<Pt> {
    let n = ((to - from) / 8.0).ceil() as usize;
    (0..=n)
        .map(|k| {
            let u = from + k as f64 * (to - from) / n as f64;
            let v = at + amp * ((u - from) / (to - from) * TAU * turns + phase).sin();
            if vertical {
                Pt { x: v, y: u }
            } else {
                Pt { x: u, y: v }
            }
        })
        .collect()
}

fn phone(n: usize, w: f64) -> Layout {
    let y = |i: usize| 64.0 + i as f64 * 96.0;
    let x = |i: usize| if i.is_multiple_of(2) { w - 67.0 } else { 67.0 };
    let stations: Vec<Pt> = (0..n).map(|i| Pt { x: x(i), y: y(i) }).collect();
    let segs =
        stations.windows(2).map(|p| Seg([p[0], Pt { x: p[0].x, y: p[0].y + 56.0 }, Pt { x: p[1].x, y: p[0].y + 40.0 }, p[1]])).collect();
    let last = stations[n - 1];
    let tail = Seg([last, Pt { x: last.x, y: last.y + 30.0 }, Pt { x: last.x, y: last.y + 50.0 }, Pt { x: last.x, y: last.y + 90.0 }]);
    let gap = |i: usize| y(i) + 48.0;
    let river = if n > 3 { wave(-20.0, w + 20.0, gap(2), 12.0, 1.1, 0.4, false) } else { Vec::new() };
    let mut roads = vec![wave(-20.0, w + 20.0, gap(0), 7.0, 0.8, 1.0, false)];
    if n > 4 {
        roads.push(wave(-20.0, w + 20.0, gap(4), 7.0, 0.8, 2.6, false));
    }
    Layout { w, h: y(n - 1) + 90.0, wide: false, lead_in: Pt { x: stations[0].x, y: 0.0 }, stations, segs, tail, river, roads }
}

fn desktop(n: usize, w: f64) -> Layout {
    let h = 540.0;
    let gap = (w - 220.0) / (n.max(2) - 1) as f64;
    let x = |i: usize| 110.0 + i as f64 * gap;
    let y = |i: usize| if i.is_multiple_of(2) { 200.0 } else { 360.0 };
    let stations: Vec<Pt> = (0..n).map(|i| Pt { x: x(i), y: y(i) }).collect();
    let segs = stations
        .windows(2)
        .map(|p| Seg([p[0], Pt { x: p[0].x + gap / 2.0, y: p[0].y }, Pt { x: p[1].x - gap / 2.0, y: p[1].y }, p[1]]))
        .collect();
    let last = stations[n - 1];
    let tail = Seg([last, Pt { x: last.x + 40.0, y: last.y }, Pt { x: last.x + 60.0, y: 280.0 }, Pt { x: w + 20.0, y: 260.0 }]);
    let mid = |i: usize| (x(i) + x(i + 1)) / 2.0;
    let river = if n > 3 { wave(-20.0, h + 20.0, mid(2), 16.0, 1.1, 0.4, true) } else { Vec::new() };
    let mut roads = vec![wave(-20.0, w + 20.0, 54.0, 6.0, 1.6, 0.6, false), wave(-20.0, h + 20.0, mid(0), 8.0, 0.9, 1.0, true)];
    if n > 4 {
        roads.push(wave(-20.0, h + 20.0, mid(4), 8.0, 0.9, 2.2, true));
    }
    Layout { w, h, wide: true, lead_in: Pt { x: -20.0, y: stations[0].y }, stations, segs, tail, river, roads }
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
    /// Points along the whole line, with headings, every few pixels.
    fn samples(&self) -> Vec<(Pt, f64)> {
        let (a, b) = (self.lead_in, self.stations[0]);
        let head = (b.y - a.y).atan2(b.x - a.x).to_degrees();
        let mut out: Vec<(Pt, f64)> =
            (0..=8).map(|k| (Pt { x: a.x + (b.x - a.x) * k as f64 / 8.0, y: a.y + (b.y - a.y) * k as f64 / 8.0 }, head)).collect();
        for seg in self.segs.iter().chain(std::iter::once(&self.tail)) {
            out.extend((1..=32).map(|k| seg.at(k as f64 / 32.0)));
        }
        out
    }
}

/// The line as a measured polyline: where a distance along it falls.
struct Measured {
    pts: Vec<(Pt, f64)>,
    len: Vec<f64>,
}

impl Measured {
    fn new(pts: Vec<(Pt, f64)>) -> Self {
        let mut len = vec![0.0];
        for w in pts.windows(2) {
            len.push(len.last().unwrap() + (w[1].0.x - w[0].0.x).hypot(w[1].0.y - w[0].0.y));
        }
        Measured { pts, len }
    }
    fn total(&self) -> f64 {
        *self.len.last().unwrap()
    }
    /// distance along the line to the sample nearest a point
    fn dist_of(&self, p: Pt) -> f64 {
        let k = (0..self.pts.len()).min_by(|&a, &b| {
            let d = |i: usize| (self.pts[i].0.x - p.x).hypot(self.pts[i].0.y - p.y);
            d(a).total_cmp(&d(b))
        });
        self.len[k.unwrap_or(0)]
    }
    fn at(&self, d: f64) -> (Pt, f64) {
        let d = d.clamp(0.0, self.total());
        let k = self.len.partition_point(|l| *l < d).clamp(1, self.pts.len() - 1);
        let (l0, l1) = (self.len[k - 1], self.len[k]);
        let f = if l1 > l0 { (d - l0) / (l1 - l0) } else { 0.0 };
        let (a, b) = (self.pts[k - 1].0, self.pts[k].0);
        (Pt { x: a.x + (b.x - a.x) * f, y: a.y + (b.y - a.y) * f }, (b.y - a.y).atan2(b.x - a.x).to_degrees())
    }
}

// ---------------- the neighbourhood ----------------

/// A coarse grid of what is already taken, so nothing sits on the line, a name or another piece.
struct Taken {
    w: f64,
    h: f64,
    cols: usize,
    rows: usize,
    cells: Vec<bool>,
}

const CELL: f64 = 4.0;

impl Taken {
    fn new(w: f64, h: f64) -> Self {
        let cols = (w / CELL).ceil() as usize + 1;
        let rows = (h / CELL).ceil() as usize + 1;
        Taken { w, h, cols, rows, cells: vec![false; cols * rows] }
    }
    fn cells_in(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<usize> {
        if x1 < 0.0 || y1 < 0.0 || x0 > self.w || y0 > self.h {
            return Vec::new();
        }
        let c = |v: f64, max: usize| ((v.max(0.0) / CELL) as usize).min(max - 1);
        let (c0, c1, r0, r1) = (c(x0, self.cols), c(x1, self.cols), c(y0, self.rows), c(y1, self.rows));
        (r0..=r1).flat_map(|r| (c0..=c1).map(move |c| r * self.cols + c)).collect()
    }
    fn fill(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        for i in self.cells_in(x0, y0, x1, y1) {
            self.cells[i] = true;
        }
    }
    fn fill_line(&mut self, pts: &[Pt], r: f64) {
        for p in pts {
            self.fill(p.x - r, p.y - r, p.x + r, p.y + r);
        }
    }
    fn free(&self, x: f64, y: f64, w: f64, h: f64) -> bool {
        x >= 4.0
            && y >= 4.0
            && x + w <= self.w - 4.0
            && y + h <= self.h - 4.0
            && !self.cells_in(x, y, x + w, y + h).iter().any(|i| self.cells[*i])
    }
    /// the free spot for a w×h box closest to (cx, cy), within reach
    fn spot(&self, w: f64, h: f64, cx: f64, cy: f64, reach: f64) -> Option<(f64, f64)> {
        let mut best = None;
        let mut bd = f64::MAX;
        let mut y = cy - reach - h / 2.0;
        while y <= cy + reach - h / 2.0 {
            let mut x = cx - reach - w / 2.0;
            while x <= cx + reach - w / 2.0 {
                let d = (x + w / 2.0 - cx).hypot(y + h / 2.0 - cy);
                if d < bd && self.free(x, y, w, h) {
                    bd = d;
                    best = Some((x, y));
                }
                x += 4.0;
            }
            y += 4.0;
        }
        best
    }
}

fn tree_svg(x: f64, y: f64, r: f64, blossom: bool) -> String {
    let (c1, c2) = if blossom { ("var(--m-blossom)", "var(--m-blossom2)") } else { ("var(--m-tree)", "var(--m-tree2)") };
    format!(
        r#"<ellipse cx="{x:.1}" cy="{:.1}" rx="{:.1}" ry="{:.1}" fill="var(--m-shadow)"/><rect x="{:.1}" y="{y:.1}" width="2.2" height="{:.1}" fill="var(--m-roof)"/><circle cx="{x:.1}" cy="{:.1}" r="{r:.1}" fill="{c1}"/><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{c2}"/>"#,
        y + r + 1.5,
        r * 0.95,
        r * 0.3,
        x - 1.1,
        r + 1.5,
        y - 1.5,
        x - r * 0.32,
        y - r * 0.5,
        r * 0.5
    )
}

/// An organic blob through points around an ellipse, smoothed.
fn blob(cx: f64, cy: f64, rx: f64, ry: f64, rng: &mut Rng) -> String {
    let pts: Vec<Pt> = (0..9)
        .map(|k| {
            let a = k as f64 / 9.0 * TAU;
            let j = 0.82 + rng.float() * 0.3;
            Pt { x: cx + a.cos() * rx * j, y: cy + a.sin() * ry * j }
        })
        .collect();
    let mid = |a: Pt, b: Pt| Pt { x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0 };
    let m0 = mid(pts[8], pts[0]);
    let mut d = format!("M{:.1} {:.1}", m0.x, m0.y);
    for k in 0..9 {
        let (p, q) = (pts[k], pts[(k + 1) % 9]);
        let m = mid(p, q);
        d += &format!("Q{:.1} {:.1} {:.1} {:.1}", p.x, p.y, m.x, m.y);
    }
    d + "Z"
}

fn poly(pts: &[Pt]) -> String {
    pts.iter().enumerate().map(|(k, p)| format!("{}{:.1} {:.1}", if k == 0 { "M" } else { "L" }, p.x, p.y)).collect()
}

struct Scene {
    /// ground: parks, river, streets, bridge (under the line)
    under: String,
    /// buildings, trees and lamps (over the line)
    over: String,
}

/// Lays out the neighbourhood around the line. Nothing may sit on the line, a station, a name,
/// the river or a street: big buildings take the open corners between stops, parks fill the
/// larger gaps with trees, and lamps light the streets. What lies past the next stop is dim.
fn scene(lay: &Layout, pool: &[(String, u32, u32, String)], label_w: &[f64], reached: usize, seed: u32) -> Scene {
    let mut g = Taken::new(lay.w, lay.h);
    let line: Vec<Pt> = lay.samples().into_iter().map(|(p, _)| p).collect();
    g.fill_line(&line, 17.0);
    for (i, s) in lay.stations.iter().enumerate() {
        g.fill(s.x - 46.0, s.y - 46.0, s.x + 46.0, s.y + 46.0);
        let lw = label_w[i];
        if lay.wide {
            let (y0, y1) = if i.is_multiple_of(2) { (s.y - 100.0, s.y - 30.0) } else { (s.y + 30.0, s.y + 100.0) };
            g.fill(s.x - lw / 2.0 - 8.0, y0, s.x + lw / 2.0 + 8.0, y1);
        } else if i.is_multiple_of(2) {
            g.fill(s.x - 37.0 - lw - 8.0, s.y - 26.0, s.x, s.y + 26.0);
        } else {
            g.fill(s.x, s.y - 26.0, s.x + 37.0 + lw + 8.0, s.y + 26.0);
        }
    }
    let nearest = |x: f64, y: f64| {
        lay.stations
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1.x - x).hypot(a.1.y - y).total_cmp(&(b.1.x - x).hypot(b.1.y - y)))
            .map_or(0, |(i, _)| i)
    };
    let dim = |x: f64, y: f64| if nearest(x, y) > reached { r#" class="dim""# } else { "" };
    let mut rng = Rng::seeded(seed);
    let (mut under, mut over) = (String::new(), String::new());

    // streets, with a dashed centre line and lamps
    for road in &lay.roads {
        let d = poly(road);
        under += &format!(
            r#"<path d="{d}" stroke="var(--m-road-edge)" stroke-width="18" stroke-linejoin="round"/><path d="{d}" stroke="var(--m-road)" stroke-width="14" stroke-linejoin="round"/><path d="{d}" stroke="var(--m-roadline)" stroke-width="1.2" stroke-dasharray="6 8"/>"#
        );
        g.fill_line(road, 12.0);
    }

    // the river, with a shore, ripples, and a bridge where the line crosses it
    if !lay.river.is_empty() {
        let d = poly(&lay.river);
        under += &format!(
            r#"<path d="{d}" stroke="var(--m-shore)" stroke-width="52" stroke-linejoin="round"/><path d="{d}" stroke="var(--m-river1)" stroke-width="42" stroke-linejoin="round"/><path d="{d}" stroke="var(--m-river2)" stroke-width="18" stroke-linejoin="round" opacity=".55"/><path d="{d}" stroke="var(--m-sleeper)" stroke-width="1.4" stroke-dasharray="2 18" opacity=".7" transform="translate(0 -6)"/><path d="{d}" stroke="var(--m-sleeper)" stroke-width="1.4" stroke-dasharray="2 22" opacity=".5" transform="translate(4 6)"/>"#
        );
        g.fill_line(&lay.river, 30.0);
        let samples = lay.samples();
        let near = |q: &Pt| lay.river.iter().map(|r| (r.x - q.x).hypot(r.y - q.y)).fold(f64::MAX, f64::min);
        if let Some((p, _)) = samples.iter().min_by(|a, b| near(&a.0).total_cmp(&near(&b.0))) {
            // the deck follows the track itself across the water (a straight slab looked skewed on curves):
            // railings with posts on both sides, piers in the water and an abutment on each bank
            let mm = Measured::new(samples.clone());
            let dc = mm.dist_of(*p);
            if near(p) < 16.0 {
                let pts: Vec<Pt> = (0..=24).map(|k| mm.at(dc - 36.0 + k as f64 * 3.0).0).collect();
                let d = poly(&pts);
                let block = |dd: f64, w: f64, h: f64| {
                    let (q, a) = mm.at(dd);
                    format!(
                        r#"<g transform="translate({:.1} {:.1}) rotate({a:.1})"><rect x="{:.1}" y="{:.1}" width="{w}" height="{h}" rx="2" fill="var(--m-stone)" stroke="var(--m-roof)" stroke-opacity=".45"/></g>"#,
                        q.x,
                        q.y,
                        -w / 2.0,
                        -h / 2.0
                    )
                };
                let pier = |dd: f64| {
                    let (q, a) = mm.at(dd);
                    format!(
                        r#"<g transform="translate({:.1} {:.1}) rotate({a:.1})"><ellipse rx="5" ry="21" fill="var(--m-shadow)" transform="translate(3 6)"/></g>"#,
                        q.x, q.y
                    )
                };
                under += &pier(dc - 13.0);
                under += &pier(dc + 13.0);
                under += &format!(
                    r#"<g fill="none" stroke-linecap="butt"><path d="{d}" stroke="var(--m-shadow)" stroke-width="40" transform="translate(2 5)"/><path d="{d}" stroke="var(--m-roof)" stroke-width="41" stroke-dasharray="3 6" opacity=".9"/><path d="{d}" stroke="var(--m-roof)" stroke-width="37" opacity=".85"/><path d="{d}" stroke="var(--m-stone)" stroke-width="33"/></g>"#
                );
                under += &block(dc - 38.0, 9.0, 46.0);
                under += &block(dc + 38.0, 9.0, 46.0);
            }
        }
    }

    // parks: green ground with a cluster of trees and blossom in it
    let parks = if lay.wide { 4 } else { 3 };
    let (pw, ph) = if lay.wide { (130.0, 74.0) } else { (104.0, 62.0) };
    for k in 0..parks {
        let (cx, cy) = (lay.w * (0.15 + 0.7 * rng.float()), lay.h * ((k as f64 + 0.5) / parks as f64));
        let Some((x, y)) = g.spot(pw, ph, cx, cy, if lay.wide { 160.0 } else { 90.0 }) else { continue };
        g.fill(x, y, x + pw, y + ph);
        let (mx, my) = (x + pw / 2.0, y + ph / 2.0);
        let dm = dim(mx, my);
        let mut trees = String::new();
        // trees on a loose grid inside the ellipse, nudged so it doesn't look planted
        let mut spots: Vec<Pt> = Vec::new();
        let step = 15.0;
        let mut row = 0;
        let mut yy = y + 14.0;
        while yy < y + ph - 10.0 {
            let mut xx = x + 12.0 + if row % 2 == 0 { 0.0 } else { step / 2.0 };
            while xx < x + pw - 10.0 {
                let (ex, ey) = ((xx - mx) / (pw / 2.0 - 9.0), (yy - my) / (ph / 2.0 - 7.0));
                if ex * ex + ey * ey < 1.0 && rng.float() < 0.8 {
                    spots.push(Pt { x: xx + rng.float() * 5.0 - 2.5, y: yy + rng.float() * 5.0 - 2.5 });
                }
                xx += step;
            }
            yy += 11.0;
            row += 1;
        }
        spots.sort_by(|a, b| a.y.total_cmp(&b.y));
        for t in &spots {
            trees += &tree_svg(t.x, t.y - 4.0, 7.0 + rng.float() * 3.0, rng.float() < 0.18);
        }
        over += &format!(
            r#"<g{dm}><path d="{}" fill="var(--m-park)"/><path d="{}" fill="none" stroke="var(--m-park-edge)" stroke-width="1.2"/>{trees}</g>"#,
            blob(mx, my, pw / 2.0, ph / 2.0, &mut rng),
            blob(mx, my, pw / 2.0 - 1.0, ph / 2.0 - 1.0, &mut Rng::seeded(seed + k as u32))
        );
    }

    // big pieces: the open corners between each pair of stops, each standing on its lot
    let mut big: Vec<&(String, u32, u32, String)> = pool.iter().filter(|p| p.1 > 60).collect();
    let small: Vec<&(String, u32, u32, String)> = pool.iter().filter(|p| p.1 <= 60).collect();
    rng.shuffle(&mut big);
    let scale = if lay.wide { 1.25 } else { 1.0 };
    let put = |g: &mut Taken, piece: &(String, u32, u32, String), cx: f64, cy: f64, reach: f64, lot: bool, over: &mut String| -> bool {
        let (w, h) = (piece.1 as f64 * scale, piece.2 as f64 * scale);
        let Some((x, y)) = g.spot(w + 8.0, h + 6.0, cx, cy, reach) else { return false };
        let (x, y) = (x + 4.0, y + 3.0);
        g.fill(x - 6.0, y - 4.0, x + w + 6.0, y + h + 6.0);
        let pad = if lot {
            format!(r#"<rect x="-6" y="{:.0}" width="{:.0}" height="18" rx="7" fill="var(--m-lot)"/>"#, h / scale - 13.0, w / scale + 12.0)
        } else {
            String::new()
        };
        *over +=
            &format!(r#"<g transform="translate({x:.0} {y:.0}) scale({scale})"{}>{pad}{}</g>"#, dim(x + w / 2.0, y + h / 2.0), piece.3);
        true
    };
    let n = lay.stations.len();
    let mut bi = 0;
    for k in 0..n {
        let s = lay.stations[k];
        let corners: Vec<(f64, f64)> = if lay.wide {
            let nx = lay.stations.get(k + 1).map_or(s.x + 160.0, |p| p.x);
            let mx = (s.x + nx) / 2.0;
            if k.is_multiple_of(2) {
                vec![(s.x + 10.0, s.y + 116.0), (mx, 110.0)]
            } else {
                vec![(s.x + 10.0, s.y - 120.0), (mx, lay.h - 90.0)]
            }
        } else {
            let cy = s.y + 48.0;
            let left = s.x < lay.w / 2.0;
            vec![(if left { lay.w - 62.0 } else { 62.0 }, cy - 12.0), (if left { 62.0 } else { lay.w - 62.0 }, cy + 16.0)]
        };
        for (side, (cx, cy)) in corners.into_iter().enumerate() {
            if side == 1 && rng.float() < 0.3 {
                continue;
            }
            for t in 0..big.len() {
                if put(&mut g, big[(bi + t) % big.len()], cx, cy, if lay.wide { 70.0 } else { 46.0 }, true, &mut over) {
                    bi = (bi + t + 1) % big.len();
                    break;
                }
            }
        }
    }
    // small pieces near the stops
    for (k, s) in lay.stations.iter().enumerate() {
        let Some(p) = small.get((k + bi) % small.len().max(1)) else { break };
        let (cx, cy) = if lay.wide {
            (s.x + 70.0, s.y + if k.is_multiple_of(2) { 70.0 } else { -70.0 })
        } else {
            (if s.x < lay.w / 2.0 { 40.0 } else { lay.w - 40.0 }, s.y + 4.0)
        };
        put(&mut g, p, cx, cy, 36.0, false, &mut over);
    }
    // street trees and lamps, alternating along each street where there is room
    for road in &lay.roads {
        let mut k = 0;
        while k < road.len() {
            let p = road[k];
            for side in [-1.0, 1.0] {
                let vertical = (road[road.len() - 1].y - road[0].y).abs() > (road[road.len() - 1].x - road[0].x).abs();
                let (ox, oy) = if vertical { (side * 24.0, 0.0) } else { (0.0, side * 24.0) };
                let (x, y) = (p.x + ox, p.y + oy);
                if g.free(x - 9.0, y - 13.0, 18.0, 22.0) {
                    if (k / 5) % 2 == 0 {
                        over += &format!(r#"<g{}>{}</g>"#, dim(x, y), tree_svg(x, y - 3.0, 8.0, false));
                        g.fill(x - 9.0, y - 12.0, x + 9.0, y + 10.0);
                    } else {
                        over += &format!(
                            r#"<g{}><circle cx="{x:.1}" cy="{y:.1}" r="9" fill="var(--m-lit)" opacity=".14"/><circle cx="{x:.1}" cy="{y:.1}" r="4" fill="var(--m-lit)" opacity=".22"/><circle cx="{x:.1}" cy="{y:.1}" r="1.8" fill="var(--m-lit)"/></g>"#,
                            dim(x, y)
                        );
                    }
                }
            }
            k += 4;
        }
    }
    // trees in what is left
    // groves of three or four trees in what is left
    let extra = if lay.wide { 22 } else { 8 };
    for _ in 0..extra {
        let (cx, cy) = (rng.float() * lay.w, rng.float() * lay.h);
        let (gw, gh) = if lay.wide { (48.0, 40.0) } else { (36.0, 32.0) };
        if let Some((x, y)) = g.spot(gw, gh, cx, cy, 40.0) {
            g.fill(x, y, x + gw, y + gh);
            let blossom = rng.float() < 0.3;
            let f = gw / 48.0;
            over += &format!(
                r#"<g{}>{}{}{}{}</g>"#,
                dim(x + gw / 2.0, y + gh / 2.0),
                tree_svg(x + 16.0 * f, y + 12.0 * f, 9.0 * f, false),
                tree_svg(x + 33.0 * f, y + 14.0 * f, 8.0 * f, blossom),
                tree_svg(x + 10.0 * f, y + 24.0 * f, 7.5 * f, false),
                tree_svg(x + 27.0 * f, y + 27.0 * f, 9.5 * f, false)
            );
        }
    }
    Scene { under, over }
}

/// The learner's train, drawn from above: two cars in the line's colour, lit windows, a headlight.
fn train(m: &Measured, front: f64) -> String {
    // seen from above: an ivory bullet train with the line's colour along the roof, window rows on both sides
    // and a tapered nose on the lead car
    let car = |d: f64, lead: bool| {
        let (p, a) = m.at(d);
        let (body, light) = if lead {
            (
                "M-21 -8.5H10C20 -8.5 27 -4 27 0C27 4 20 8.5 10 8.5H-21Q-23 8.5 -23 6.5V-6.5Q-23 -8.5 -21 -8.5Z",
                r#"<path d="M26 -5L60 -18V18L26 5Z" fill="var(--m-lit)" opacity=".14"/><circle cx="24" cy="-2.8" r="1.4" fill="var(--m-lit)"/><circle cx="24" cy="2.8" r="1.4" fill="var(--m-lit)"/>"#,
            )
        } else {
            ("M-21 -8.5H21Q23 -8.5 23 -6.5V6.5Q23 8.5 21 8.5H-21Q-23 8.5 -23 6.5V-6.5Q-23 -8.5 -21 -8.5Z", "")
        };
        let nose =
            if lead { r##"<path d="M14 -3.2C19 -3.2 23 -1.6 24 0C23 1.6 19 3.2 14 3.2Z" fill="#20242B" opacity=".75"/>"## } else { "" };
        format!(
            r##"<g transform="translate({:.1} {:.1}) rotate({a:.1})">{light}<path d="{body}" fill="var(--m-shadow)" transform="translate(1.5 3)"/><path d="{body}" fill="#F4F2EC" stroke="#20242B" stroke-opacity=".28" stroke-width=".8"/><path d="M-19 -6.2H12M-19 6.2H12" stroke="#20242B" stroke-width="2" stroke-dasharray="4 1.6" opacity=".62"/><rect x="-21" y="-1.6" width="{}" height="3.2" rx="1.6" fill="var(--line-c)"/>{nose}</g>"##,
            p.x,
            p.y,
            if lead { 34 } else { 42 }
        )
    };
    car(front - 47.0, false) + &car(front, true)
}

#[component]
pub fn RailMap(
    unit: Unit,
    states: Vec<State>,
    lang: String,
    ui: String,
    width: f64,
    wide: bool,
    on_open: Callback<String>,
) -> impl IntoView {
    let art = expect_context::<StoredValue<Art>>();
    let n = unit.lessons.len().max(1);
    let lay = if wide { desktop(n, width) } else { phone(n, width) };
    let now = states.iter().position(|s| *s == State::Now);
    let reached = now.unwrap_or(n - 1);
    let all_done = states.iter().all(|s| *s == State::Done);
    let done_upto = if all_done { n - 1 } else { now.unwrap_or(0) };
    let base = lay.full();
    let gold = lay.path(done_upto);
    let show_gold = states.first().is_some_and(|s| *s == State::Done);
    let m = Measured::new(lay.samples());
    // the train waits just before the next stop, or at the end of the line once the unit is done
    let front = match now {
        Some(k) => m.dist_of(lay.stations[k]) - 62.0,
        None => m.total() - 24.0,
    };

    // label widths, estimated from the text, so the scenery keeps clear of the names
    let label_w: Vec<f64> = unit
        .lessons
        .iter()
        .map(|l| {
            let chars = l.title.get(&ui).chars().count().max(14) as f64;
            (chars * if wide { 8.0 } else { 8.8 }).min(if wide { 180.0 } else { width - 140.0 })
        })
        .collect();
    let seed = 7 + unit.lessons.first().map_or(0, |l| l.id.bytes().fold(0u32, |a, c| a.wrapping_mul(31).wrapping_add(c as u32)) % 9973);
    let sc = art.with_value(|a| scene(&lay, a.pieces(&lang), &label_w, reached, seed));
    let tr = train(&m, front);

    let stations = unit
        .lessons
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let st = states.get(i).copied().unwrap_or(State::Todo);
            let p = lay.stations[i];
            let title = l.title.get(&ui);
            let sub = match st {
                State::Done => t("Stop {n} · done").replace("{n}", &(i + 1).to_string()),
                State::Now => t("Next stop · {n} min").replace("{n}", &l.minutes.to_string()),
                State::Todo => t("Stop {n} · {m} min").replace("{n}", &(i + 1).to_string()).replace("{m}", &l.minutes.to_string()),
            };
            let size = if st == State::Now { 62.0 } else { 46.0 };
            let (class, style) = if wide {
                let up = i.is_multiple_of(2);
                let top = if up { p.y - size / 2.0 - 64.0 } else { p.y - size / 2.0 };
                (format!("st v{}", if up { " up" } else { "" }), format!("left: {:.0}px; top: {:.0}px", p.x - 90.0, top))
            } else if i.is_multiple_of(2) {
                (
                    "st r".to_string(),
                    format!("right: {:.0}px; top: {:.0}px; max-width: {:.0}px", lay.w - p.x - size / 2.0, p.y - size / 2.0, lay.w - 80.0),
                )
            } else {
                (
                    "st".to_string(),
                    format!("left: {:.0}px; top: {:.0}px; max-width: {:.0}px", p.x - size / 2.0, p.y - size / 2.0, lay.w - 80.0),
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
                    <div class="lbl" aria-hidden="true"><p class="nm">{title.clone()}</p><p class="sub">{sub.clone()}</p></div>
                </button>
            }
        })
        .collect_view();

    let (w, h) = (lay.w, lay.h);
    view! {
        <div class="map" style=format!("height: {h:.0}px; width: {w:.0}px; margin-left: calc(50% - {:.0}px); margin-right: calc(50% - {:.0}px)", w / 2.0, w / 2.0)>
            <svg class="tk" aria-hidden="true" viewBox=format!("0 0 {w:.0} {h:.0}") width=format!("{w:.0}") height=format!("{h:.0}")>
                <defs>
                    <pattern id="ground-dots" width="14" height="14" patternUnits="userSpaceOnUse">
                        <circle cx="2" cy="2" r="0.9" fill="var(--m-street)"/>
                        <circle cx="9" cy="9" r="0.7" fill="var(--m-street)"/>
                    </pattern>
                </defs>
                <rect width=w height=h fill="var(--m-ground)"/>
                <rect width=w height=h fill="url(#ground-dots)"/>
                <g inner_html=sc.under></g>
                // the track: ballast, two rails with sleepers between, and the stretch already travelled lit gold
                <path d=base.clone() stroke="var(--m-casing)" stroke-width="22"/>
                <path d=base.clone() stroke="var(--m-ballast)" stroke-width="18"/>
                <path d=base.clone() stroke="var(--m-sleeper)" stroke-width="15" stroke-dasharray="2.5 5" stroke-linecap="butt"/>
                <path d=base.clone() stroke="var(--m-rail)" stroke-width="10"/>
                <path d=base.clone() stroke="var(--m-ballast)" stroke-width="7"/>
                <path d=base stroke="var(--m-sleeper)" stroke-width="7" stroke-dasharray="2.5 5" stroke-linecap="butt"/>
                {show_gold.then(|| view! {
                    <path d=gold.clone() stroke="var(--accent)" stroke-width="26" opacity="0.10"/>
                    <path d=gold.clone() stroke="var(--accent)" stroke-width="10"/>
                    <path d=gold stroke="var(--m-ballast)" stroke-width="7" opacity="0.55"/>
                })}
                <g class="art" inner_html=sc.over></g>
                <g class="train" inner_html=tr></g>
            </svg>
            {stations}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_stations_zigzag_and_fit() {
        let l = phone(6, 390.0);
        assert_eq!(l.stations.len(), 6);
        assert_eq!(l.stations[0].x, 323.0);
        assert_eq!(l.stations[1].x, 67.0);
        assert!(l.h > l.stations[5].y + 60.0);
        assert_eq!(l.segs.len(), 5);
        assert_eq!(l.roads.len(), 2);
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
    fn measuring_the_line_finds_the_stations() {
        let l = phone(6, 390.0);
        let m = Measured::new(l.samples());
        let d1 = m.dist_of(l.stations[1]);
        let (p, _) = m.at(d1);
        assert!((p.x - 67.0).abs() < 1.0 && (p.y - l.stations[1].y).abs() < 1.0);
        assert!(m.dist_of(l.stations[2]) > d1);
        // the train waits before stop 2, between stops 1 and 2
        let (t, _) = m.at(d1 - 62.0);
        assert!(t.y < l.stations[1].y && t.y > l.stations[0].y);
    }

    #[test]
    fn scenery_fills_in_and_keeps_off_the_line() {
        for (l, min) in [(phone(6, 390.0), 5), (desktop(6, 1144.0), 15)] {
            let pool = vec![("block".to_string(), 70, 50, "<rect/>".to_string()), ("grove".to_string(), 50, 32, "<rect/>".to_string())];
            let sc = scene(&l, &pool, &[120.0; 6], 1, 7);
            assert!(sc.over.matches("<g").count() >= min, "too few pieces: {}", sc.over.matches("<g").count());
            assert!(sc.under.contains("rotate("), "the line should cross the river on a bridge");
            // every placed building stays clear of the track
            for g in sc.over.split("<g transform=\"translate(").skip(1) {
                let nums: Vec<f64> = g.split(')').next().unwrap().split(' ').map(|n| n.parse().unwrap()).collect();
                for (p, _) in l.samples() {
                    assert!(
                        !(p.x > nums[0] && p.x < nums[0] + 50.0 && p.y > nums[1] && p.y < nums[1] + 32.0),
                        "piece on the line at {nums:?}"
                    );
                }
            }
        }
    }
}
