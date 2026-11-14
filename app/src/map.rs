//! The Learn map: one unit as a stretch of rail line, stations for its lessons, and the
//! neighbourhood drawn around them. A vertical zigzag on a phone, a horizontal one on a PC.
use leptos::prelude::*;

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
    stations: Vec<Pt>,
    lead_in: Pt,
    segs: Vec<Seg>,
    tail: Seg,
    river: String,
}

fn phone(n: usize, w: f64) -> Layout {
    let y = |i: usize| 52.0 + i as f64 * 88.0;
    let x = |i: usize| if i.is_multiple_of(2) { w - 47.0 } else { 47.0 };
    let stations: Vec<Pt> = (0..n).map(|i| Pt { x: x(i), y: y(i) }).collect();
    let segs =
        stations.windows(2).map(|p| Seg([p[0], Pt { x: p[0].x, y: p[0].y + 50.0 }, Pt { x: p[1].x, y: p[0].y + 38.0 }, p[1]])).collect();
    let last = stations[n - 1];
    let tail = Seg([last, Pt { x: last.x, y: last.y + 30.0 }, Pt { x: last.x, y: last.y + 50.0 }, Pt { x: last.x, y: last.y + 70.0 }]);
    let ry = if n > 3 { y(2) + 30.0 } else { -500.0 };
    let river = format!("M-20 {:.0}L{:.0} {:.0}L{:.0} {:.0}L-20 {:.0}Z", ry + 26.0, w + 20.0, ry, w + 20.0, ry + 24.0, ry + 54.0);
    Layout { w, h: y(n - 1) + 72.0, lead_in: Pt { x: stations[0].x, y: 0.0 }, stations, segs, tail, river }
}

fn desktop(n: usize, w: f64) -> Layout {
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
    let rx = if n > 3 { (x(2) + x(3)) / 2.0 } else { -500.0 };
    let river = format!("M{:.0} -20L{:.0} -20L{:.0} 560L{:.0} 560Z", rx - 6.0, rx + 24.0, rx - 18.0, rx - 48.0);
    Layout { w, h: 520.0, lead_in: Pt { x: -20.0, y: stations[0].y }, stations, segs, tail, river }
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

fn piece_html(svg: &str, w: u32, h: u32, scale: f64) -> String {
    format!(r#"<svg viewBox="0 0 {w} {h}" width="{:.0}" height="{:.0}" aria-hidden="true">{svg}</svg>"#, w as f64 * scale, h as f64 * scale)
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

    // the neighbourhood: one big piece beside each station, on the side away from its name
    let pieces = art.with_value(|a| {
        let pool = a.pieces(&lang);
        let big: Vec<_> = pool.iter().filter(|p| p.1 > 60).collect();
        let small: Vec<_> = pool.iter().filter(|p| p.1 <= 60).collect();
        let mut out = Vec::new();
        for (i, s) in lay.stations.iter().enumerate() {
            let (_, w, h, svg) = big[(unit_index * 3 + i) % big.len()];
            let dim = i > reached;
            let (x, y, scale) = if wide {
                let sc = 1.05;
                let y = if i.is_multiple_of(2) { s.y + 64.0 } else { s.y - 126.0 - *h as f64 * sc };
                ((s.x - *w as f64 * sc / 2.0 - 60.0).clamp(8.0, lay.w - *w as f64 * sc - 8.0), y, sc)
            } else {
                let sc = (88.0 / *w as f64).min(1.0);
                let x = if i.is_multiple_of(2) { 2.0 } else { lay.w - *w as f64 * sc - 2.0 };
                (x, s.y - *h as f64 * sc / 2.0 - 4.0, sc)
            };
            out.push((piece_html(svg, *w, *h, scale), x, y, dim));
            if !small.is_empty() && (wide || i + 1 < lay.stations.len()) {
                let (_, w, h, svg) = small[(unit_index + i) % small.len()];
                let (x, y) = if wide {
                    (s.x + 40.0, if i.is_multiple_of(2) { s.y - 150.0 } else { s.y + 96.0 })
                } else {
                    (if i.is_multiple_of(2) { lay.w - *w as f64 - 6.0 } else { 6.0 }, s.y + 30.0)
                };
                out.push((piece_html(svg, *w, *h, 1.0), x, y, dim));
            }
        }
        out
    });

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
                <path d=lay.river.clone() fill="var(--m-river1)"/>
                <ellipse cx=lay.w * 0.18 cy="70" rx="70" ry="40" fill="var(--m-park)"/>
                <ellipse cx=lay.w * 0.82 cy=h * 0.6 rx="64" ry="38" fill="var(--m-park)"/>
                <path d=base.clone() stroke="var(--m-casing)" stroke-width="18"/>
                <path d=base.clone() stroke="var(--m-track)" stroke-width="12"/>
                <path d=base stroke="var(--m-sleeper)" stroke-width="8" stroke-dasharray="2 8" stroke-linecap="butt"/>
                {show_gold.then(|| view! {
                    <path d=gold.clone() stroke="var(--accent)" stroke-width="12" opacity="0.16"/>
                    <path d=gold stroke="var(--accent)" stroke-width="4"/>
                })}
            </svg>
            {pieces.into_iter().map(|(html, x, y, dim)| view! {
                <div class=if dim { "piece dim" } else { "piece" } style=format!("left: {x:.0}px; top: {y:.0}px") inner_html=html></div>
            }).collect_view()}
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
    fn train_waits_before_the_next_stop() {
        let l = phone(6, 350.0);
        let (p, _) = l.train(Some(1));
        assert!(p.y > l.stations[0].y && p.y < l.stations[1].y);
        let (p, _) = l.train(Some(0));
        assert!(p.y < l.stations[0].y);
    }
}
