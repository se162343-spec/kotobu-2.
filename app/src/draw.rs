//! Drawing practice: trace a thick grey character stroke by stroke, with a coloured guide and arrows.
//! Checking is forgiving: a stroke counts when it starts and ends near the right places and roughly
//! follows the line. After two misses the app draws the stroke for you.
use leptos::prelude::*;

use crate::data::{t, Strokes};

type Pt = (f64, f64);
type Stroke = Vec<Pt>;

// ---------------- Korean: letters built from jamo strokes (1024 box, y down) ----------------

fn ring(cx: f64, cy: f64, rx: f64, ry: f64) -> Stroke {
    (0..=24)
        .map(|i| {
            let a = -std::f64::consts::FRAC_PI_2 - (i as f64 / 24.0) * std::f64::consts::TAU;
            ((cx + a.cos() * rx).round(), (cy + a.sin() * ry).round())
        })
        .collect()
}

fn jamo(c: char) -> Option<Vec<Stroke>> {
    let s = |v: &[&[(i32, i32)]]| Some(v.iter().map(|s| s.iter().map(|&(x, y)| (x as f64, y as f64)).collect()).collect());
    match c {
        'ㄱ' => s(&[&[(200, 250), (800, 250), (800, 520), (770, 800)]]),
        'ㄴ' => s(&[&[(230, 220), (230, 780), (820, 780)]]),
        'ㄷ' => s(&[&[(220, 250), (800, 250)], &[(230, 250), (230, 780), (820, 780)]]),
        'ㄹ' => s(&[&[(220, 220), (790, 220), (790, 490)], &[(230, 490), (790, 490)], &[(230, 490), (230, 800), (820, 800)]]),
        'ㅁ' => s(&[&[(230, 240), (230, 800)], &[(230, 240), (790, 240), (790, 800)], &[(230, 800), (790, 800)]]),
        'ㅂ' => s(&[&[(240, 220), (240, 800)], &[(780, 220), (780, 800)], &[(240, 500), (780, 500)], &[(240, 800), (780, 800)]]),
        'ㅅ' => s(&[&[(520, 220), (440, 480), (200, 800)], &[(490, 470), (650, 640), (820, 800)]]),
        'ㅇ' => Some(vec![ring(512.0, 512.0, 290.0, 290.0)]),
        'ㅈ' => s(&[&[(220, 240), (780, 240)], &[(520, 240), (420, 520), (200, 800)], &[(490, 480), (650, 640), (820, 800)]]),
        'ㅊ' => s(&[
            &[(512, 110), (512, 220)],
            &[(220, 330), (780, 330)],
            &[(520, 330), (420, 590), (200, 850)],
            &[(490, 560), (650, 710), (820, 850)],
        ]),
        'ㅋ' => s(&[&[(200, 250), (800, 250), (800, 520), (770, 800)], &[(220, 500), (790, 500)]]),
        'ㅌ' => s(&[&[(220, 240), (790, 240)], &[(230, 500), (780, 500)], &[(230, 240), (230, 800), (820, 800)]]),
        'ㅍ' => s(&[&[(200, 230), (820, 230)], &[(380, 230), (360, 780)], &[(640, 230), (660, 780)], &[(180, 790), (840, 790)]]),
        'ㅎ' => {
            let mut v: Vec<Stroke> = s(&[&[(512, 110), (512, 220)], &[(220, 310), (800, 310)]])?;
            v.push(ring(512.0, 620.0, 220.0, 200.0));
            Some(v)
        }
        'ㅏ' => s(&[&[(420, 100), (420, 900)], &[(420, 480), (700, 480)]]),
        'ㅑ' => s(&[&[(420, 100), (420, 900)], &[(420, 380), (700, 380)], &[(420, 600), (700, 600)]]),
        'ㅓ' => s(&[&[(300, 480), (580, 480)], &[(580, 100), (580, 900)]]),
        'ㅕ' => s(&[&[(300, 380), (580, 380)], &[(300, 600), (580, 600)], &[(580, 100), (580, 900)]]),
        'ㅣ' => s(&[&[(500, 100), (500, 900)]]),
        'ㅐ' => s(&[&[(330, 100), (330, 900)], &[(330, 480), (560, 480)], &[(700, 100), (700, 900)]]),
        'ㅒ' => s(&[&[(300, 100), (300, 900)], &[(300, 380), (520, 380)], &[(300, 600), (520, 600)], &[(700, 100), (700, 900)]]),
        'ㅔ' => s(&[&[(200, 480), (420, 480)], &[(420, 100), (420, 900)], &[(700, 100), (700, 900)]]),
        'ㅖ' => s(&[&[(180, 380), (420, 380)], &[(180, 600), (420, 600)], &[(420, 100), (420, 900)], &[(700, 100), (700, 900)]]),
        'ㅗ' => s(&[&[(500, 300), (500, 560)], &[(100, 560), (900, 560)]]),
        'ㅛ' => s(&[&[(380, 300), (380, 560)], &[(620, 300), (620, 560)], &[(100, 560), (900, 560)]]),
        'ㅜ' => s(&[&[(100, 420), (900, 420)], &[(500, 420), (500, 720)]]),
        'ㅠ' => s(&[&[(100, 420), (900, 420)], &[(380, 420), (380, 720)], &[(620, 420), (620, 720)]]),
        'ㅡ' => s(&[&[(100, 500), (900, 500)]]),
        _ => None,
    }
}

type Box4 = [f64; 4];

fn bbox(s: &[Stroke]) -> Box4 {
    let mut b: Box4 = [1e9, 1e9, -1e9, -1e9];
    for &(x, y) in s.iter().flatten() {
        b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
    }
    b
}

/// Fit strokes into a box; a flat side (a lone bar) is centred instead of stretched.
fn fit(s: Vec<Stroke>, [x0, y0, x1, y1]: Box4) -> Vec<Stroke> {
    let [a, b, c, d] = bbox(&s);
    let (w, h) = (c - a, d - b);
    s.into_iter()
        .map(|st| {
            st.into_iter()
                .map(|(x, y)| {
                    (
                        if w < 30.0 { (x0 + x1) / 2.0 + (x - (a + c) / 2.0) } else { x0 + (x - a) / w * (x1 - x0) }.round(),
                        if h < 30.0 { (y0 + y1) / 2.0 + (y - (b + d) / 2.0) } else { y0 + (y - b) / h * (y1 - y0) }.round(),
                    )
                })
                .collect()
        })
        .collect()
}

/// Consonants keep their shape (a round ㅇ stays round): one scale, centred in the box.
fn fit_u(s: Vec<Stroke>, [x0, y0, x1, y1]: Box4) -> Vec<Stroke> {
    let [a, b, c, d] = bbox(&s);
    let k = ((x1 - x0) / (c - a).max(1.0)).min((y1 - y0) / (d - b).max(1.0));
    let (ox, oy) = ((x0 + x1) / 2.0 - (a + c) / 2.0 * k, (y0 + y1) / 2.0 - (b + d) / 2.0 * k);
    s.into_iter().map(|st| st.into_iter().map(|(x, y)| ((ox + x * k).round(), (oy + y * k).round())).collect()).collect()
}

fn double(c: char) -> Option<(char, char)> {
    let i = "ㄲㄸㅃㅆㅉㄳㄵㄶㄺㄻㄼㄽㄾㄿㅀㅄ".chars().position(|x| x == c)?;
    let parts: Vec<char> = "ㄱㄱㄷㄷㅂㅂㅅㅅㅈㅈㄱㅅㄴㅈㄴㅎㄹㄱㄹㅁㄹㅂㄹㅅㄹㅌㄹㅍㄹㅎㅂㅅ".chars().collect();
    Some((parts[i * 2], parts[i * 2 + 1]))
}

fn mixed(c: char) -> Option<(char, char)> {
    let i = "ㅘㅙㅚㅝㅞㅟㅢ".chars().position(|x| x == c)?;
    let parts: Vec<char> = "ㅗㅏㅗㅐㅗㅣㅜㅓㅜㅔㅜㅣㅡㅣ".chars().collect();
    Some((parts[i * 2], parts[i * 2 + 1]))
}

fn pair(a: char, b: char, bx: Box4) -> Option<Vec<Stroke>> {
    let m = bx[0] + (bx[2] - bx[0]) * 0.5;
    let mut s = fit_u(jamo(a)?, [bx[0], bx[1], m - 30.0, bx[3]]);
    s.extend(fit_u(jamo(b)?, [m + 30.0, bx[1], bx[2], bx[3]]));
    Some(s)
}

fn cons(c: char, bx: Box4) -> Option<Vec<Stroke>> {
    match double(c) {
        Some((a, b)) => pair(a, b, bx),
        None => Some(fit_u(jamo(c)?, bx)),
    }
}

/// The strokes of a hangul letter or syllable block.
pub fn ko_strokes(ch: char) -> Option<Vec<Stroke>> {
    if let Some(j) = jamo(ch) {
        return Some(j);
    }
    if let Some((a, b)) = double(ch) {
        return pair(a, b, [90.0, 200.0, 934.0, 824.0]);
    }
    if let Some((a, b)) = mixed(ch) {
        let mut s = fit(jamo(a)?, [80.0, 380.0, 680.0, 760.0]);
        s.extend(fit(jamo(b)?, [700.0, 80.0, 920.0, 940.0]));
        return Some(s);
    }
    if !kotobu_core::lang::korean::is_syllable(ch) {
        return None;
    }
    let (l, v, t) = kotobu_core::lang::korean::split(ch);
    let has_t = t != ' ' && t != '\0';
    let kind = if mixed(v).is_some() {
        2
    } else if "ㅗㅛㅜㅠㅡ".contains(v) {
        1
    } else {
        0
    };
    // boxes for the first consonant, the vowel (or its two halves), and the final consonant
    let (bl, bv, bh): (Box4, Box4, Box4) = match (has_t, kind) {
        (true, 0) => ([110., 110., 500., 500.], [560., 60., 880., 620.], [0.; 4]),
        (true, 1) => ([230., 70., 790., 330.], [90., 380., 930., 580.], [0.; 4]),
        (true, _) => ([130., 70., 560., 320.], [700., 50., 920., 600.], [80., 360., 700., 560.]),
        (false, 0) => ([100., 200., 520., 820.], [560., 120., 880., 910.], [0.; 4]),
        (false, 1) => ([230., 90., 790., 470.], [90., 560., 930., 880.], [0.; 4]),
        (false, _) => ([130., 90., 560., 440.], [700., 110., 920., 910.], [80., 500., 700., 820.]),
    };
    let mut s = cons(l, bl)?;
    match mixed(v) {
        Some((a, b)) => {
            s.extend(fit(jamo(a)?, bh));
            s.extend(fit(jamo(b)?, bv));
        }
        None => s.extend(fit(jamo(v)?, bv)),
    }
    if has_t {
        s.extend(cons(t, [200., 650., 820., 950.])?);
    }
    Some(s)
}

/// A character's strokes: Japanese from the stroke data, Korean composed.
pub fn strokes_of(data: &Strokes, ch: &str) -> Option<Vec<Stroke>> {
    data.get(ch).cloned().or_else(|| ch.chars().next().and_then(ko_strokes)).filter(|s| !s.is_empty())
}

// ---------------- geometry ----------------

fn dist(a: Pt, b: Pt) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn len(s: &[Pt]) -> f64 {
    s.windows(2).map(|w| dist(w[0], w[1])).sum()
}

fn resample(s: &[Pt], n: usize) -> Vec<Pt> {
    if s.len() < 2 {
        return vec![s.first().copied().unwrap_or((0.0, 0.0)); n];
    }
    let step = len(s).max(1.0) / (n - 1) as f64;
    let (mut out, mut acc, mut i, mut prev) = (vec![s[0]], 0.0, 1, s[0]);
    while out.len() < n - 1 && i < s.len() {
        let d = dist(s[i], prev);
        if d > 0.0 && acc + d >= step {
            let k = (step - acc) / d;
            prev = (prev.0 + (s[i].0 - prev.0) * k, prev.1 + (s[i].1 - prev.1) * k);
            out.push(prev);
            acc = 0.0;
        } else {
            acc += d;
            prev = s[i];
            i += 1;
        }
    }
    out.resize(n, s[s.len() - 1]);
    out
}

/// A smooth path through the points.
fn path_of(s: &[Pt]) -> String {
    match s {
        [] => String::new(),
        [a] => format!("M{} {}l0.1 0", a.0, a.1),
        [a, b] => format!("M{} {}L{} {}", a.0, a.1, b.0, b.1),
        _ => {
            let mut d = format!("M{} {}", s[0].0, s[0].1);
            for i in 1..s.len() - 1 {
                d += &format!("Q{} {} {} {}", s[i].0, s[i].1, (s[i].0 + s[i + 1].0) / 2.0, (s[i].1 + s[i + 1].1) / 2.0);
            }
            let e = s[s.len() - 1];
            d + &format!("L{} {}", e.0, e.1)
        }
    }
}

/// Forgiving: start and end near the right places, and on average close to the line.
pub fn matches(user: &[Pt], med: &[Pt], tol: f64) -> bool {
    if (user.len() < 2 || len(user) < tol * 0.35) && len(med) > tol * 0.9 {
        return false;
    }
    let (a, b) = (resample(user, 24), resample(med, 24));
    let avg = a.iter().zip(&b).map(|(p, q)| dist(*p, *q)).sum::<f64>() / 24.0;
    dist(a[0], b[0]) < tol && dist(a[23], b[23]) < tol * 1.15 && avg < tol * 0.8
}

/// A chevron at `p` pointing along `ang`.
fn arrow(p: Pt, ang: f64, s: f64) -> String {
    let t = (p.0 + ang.cos() * s * 0.55, p.1 + ang.sin() * s * 0.55);
    let side = |d: f64| (t.0 - (ang + d).cos() * s, t.1 - (ang + d).sin() * s);
    let (l, r) = (side(-0.62), side(0.62));
    format!("M{:.0} {:.0}L{:.0} {:.0}L{:.0} {:.0}", l.0, l.1, t.0, t.1, r.0, r.1)
}

// ---------------- the board ----------------

#[component]
pub fn Board(
    ch: String,
    strokes: Vec<Stroke>,
    on_done: Callback<()>,
    /// Beta 15: write from memory: no grey letter and no guide, until a miss shows the stroke
    #[prop(optional)]
    memory: bool,
) -> impl IntoView {
    let n = strokes.len();
    let w = (118.0 - n as f64 * 4.2).clamp(46.0, 104.0);
    let tol = (250.0 - n as f64 * 4.0).max(150.0) * if memory { 1.3 } else { 1.0 };
    let strokes = StoredValue::new(strokes);
    let k = RwSignal::new(0usize);
    let misses = RwSignal::new(0u32);
    let ink = RwSignal::new(None::<Stroke>);
    let shake = RwSignal::new(false);
    let svg = NodeRef::<leptos::svg::Svg>::new();

    let pt = move |e: &web_sys::PointerEvent| -> Pt {
        let Some(el) = svg.get_untracked() else { return (0.0, 0.0) };
        let r = el.get_bounding_client_rect();
        (((e.client_x() as f64 - r.left()) / r.width() * 1024.0).round(), ((e.client_y() as f64 - r.top()) / r.height() * 1024.0).round())
    };
    let ok = move || {
        misses.set(0);
        k.update(|k| *k += 1);
        if k.get_untracked() >= n {
            set_timeout(move || on_done.run(()), std::time::Duration::from_millis(450));
        }
    };
    let down = move |e: web_sys::PointerEvent| {
        if k.get_untracked() >= n {
            return;
        }
        e.prevent_default();
        if let Some(el) = svg.get_untracked() {
            let _ = el.set_pointer_capture(e.pointer_id());
        }
        ink.set(Some(vec![pt(&e)]));
    };
    let mv = move |e: web_sys::PointerEvent| {
        let p = pt(&e);
        ink.update(|i| {
            if let Some(v) = i {
                if v.last().is_none_or(|q| dist(*q, p) > 6.0) {
                    v.push(p);
                }
            }
        });
    };
    let up = move |_| {
        let Some(user) = ink.get_untracked() else { return };
        ink.set(None);
        let i = k.get_untracked();
        if i >= n {
            return;
        }
        if strokes.with_value(|s| matches(&user, &s[i], tol)) || misses.get_untracked() >= 1 {
            ok();
        } else {
            misses.update(|m| *m += 1);
            shake.set(true);
            set_timeout(move || shake.set(false), std::time::Duration::from_millis(320));
        }
    };

    let ghost = (!memory).then(|| strokes.with_value(|s| s.iter().map(|st| view! { <path d=path_of(st) stroke-width=w/> }).collect_view()));
    let done = move || {
        strokes.with_value(|s| {
            s.iter().take(k.get()).map(|st| view! { <path class="ok" d=path_of(st) stroke-width=w * 0.78/> }).collect_view()
        })
    };
    let guide = move || {
        if memory && misses.get() == 0 {
            return None;
        }
        strokes.with_value(|s| {
            let st = s.get(k.get())?;
            let (a, b) = (st[0], *st.get(1).unwrap_or(&st[0]));
            let (e, f) = (st[st.len() - 1], st[st.len().saturating_sub(2)]);
            let sz = (w * 0.9).max(70.0);
            let ua = (b.1 - a.1).atan2(b.0 - a.0);
            let ue = (e.1 - f.1).atan2(e.0 - f.0);
            Some(view! {
                <path class="line" d=path_of(st)/>
                <path class="arrow" d=arrow((a.0 - ua.cos() * sz * 1.25, a.1 - ua.sin() * sz * 1.25), ua, sz)/>
                <path class="arrow" d=arrow((e.0 + ue.cos() * sz * 0.35, e.1 + ue.sin() * sz * 0.35), ue, sz)/>
                <circle class="start" cx=a.0 cy=a.1 r=(w * 0.22).max(16.0)/>
            })
        })
    };
    let label = t("Write {x}").replace("{x}", &ch);
    view! {
        <svg node_ref=svg class="board" class:shake=move || shake.get() viewBox="0 0 1024 1024" role="img" aria-label=label
            on:pointerdown=down on:pointermove=mv on:pointerup=up on:pointercancel=move |_| ink.set(None)>
            <g class="grid"><rect x="8" y="8" width="1008" height="1008" rx="64"/><path d="M512 40V984M40 512H984"/></g>
            <g class="ghost">{ghost}</g>
            <g class="done">{done}</g>
            <g class="guide">{guide}</g>
            <g class="ink">{move || ink.get().map(|i| view! { <path d=path_of(&i) stroke-width=w * 0.62/> })}</g>
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hangul_blocks_are_built_from_their_letters() {
        assert_eq!(ko_strokes('가').unwrap().len(), 3); // ㄱ 1 + ㅏ 2
        assert_eq!(ko_strokes('한').unwrap().len(), 6); // ㅎ 3 + ㅏ 2 + ㄴ 1
        assert_eq!(ko_strokes('뭐').unwrap().len(), 7); // ㅁ 3 + ㅜ 2 + ㅓ 2
        assert_eq!(ko_strokes('값').unwrap().len(), 9); // ㄱ 1 + ㅏ 2 + ㅂ 4 + ㅅ 2
        assert!(ko_strokes('a').is_none());
        for s in ko_strokes('꽃').unwrap().iter().flatten() {
            assert!((0.0..=1024.0).contains(&s.0) && (0.0..=1024.0).contains(&s.1));
        }
    }

    #[test]
    fn a_stroke_is_judged_kindly_but_not_blindly() {
        let bar: Stroke = vec![(100.0, 500.0), (900.0, 500.0)];
        let wobbly: Stroke = vec![(140.0, 540.0), (500.0, 460.0), (860.0, 530.0)];
        assert!(matches(&wobbly, &bar, 200.0));
        let backwards: Stroke = wobbly.iter().rev().copied().collect();
        assert!(!matches(&backwards, &bar, 200.0));
        assert!(!matches(&[(100.0, 500.0)], &bar, 200.0)); // a tap is not a long stroke
    }
}
