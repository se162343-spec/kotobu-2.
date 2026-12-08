//! Beta 18: the stops of a unit on the map. A unit is its lessons, then a Conversation (the role-play scene of
//! its last lesson), then the Unit test (which stamps the map and opens the next unit). Script units (kana,
//! hangul) are their lessons only. The test can be taken at any time: passing it tests out of the unit.
use crate::data::{t, Level, Saved, Unit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Lesson(usize),
    Talk,
    Test,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Done,
    Now,
    /// open but not next (a stop skipped in an earlier unit)
    Open,
    Lock,
}

/// "N5.3" from "N5.3.0".
pub fn unit_key(u: &Unit) -> String {
    u.lessons.first().and_then(|l| l.id.rsplit_once('.')).map(|x| x.0.to_string()).unwrap_or_default()
}

pub fn is_script(u: &Unit) -> bool {
    u.lessons.iter().any(|l| l.kind == "script")
}

pub fn stops(u: &Unit) -> Vec<Kind> {
    let mut v: Vec<Kind> = (0..u.lessons.len()).map(Kind::Lesson).collect();
    if !is_script(u) && !u.lessons.is_empty() {
        v.push(Kind::Talk);
        v.push(Kind::Test);
    }
    v
}

pub fn talk_id(key: &str) -> String {
    format!("{key}.talk")
}

pub fn test_id(key: &str) -> String {
    format!("unit:{key}")
}

pub fn is_done(s: &Saved, u: &Unit, k: Kind) -> bool {
    let key = unit_key(u);
    match k {
        Kind::Lesson(i) => u.lessons.get(i).is_some_and(|l| s.done.contains_key(&l.id)),
        Kind::Talk => s.done.contains_key(&talk_id(&key)),
        Kind::Test => s.passed.contains_key(&test_id(&key)),
    }
}

/// A unit is behind the learner when its test is passed, every stop is done, or a later unit was started.
fn finished(s: &Saved, units: &[&Unit], i: usize) -> bool {
    let u = units[i];
    is_done(s, u, Kind::Test)
        || stops(u).into_iter().all(|k| is_done(s, u, k))
        || units[i + 1..].iter().any(|v| v.lessons.iter().any(|l| s.done.contains_key(&l.id)))
}

/// Where the learner is: (level, unit, stop) of the next stop, None when the whole course is done.
pub fn current(levels: &[Level], s: &Saved) -> Option<(usize, usize, usize)> {
    let all: Vec<(usize, usize, &Unit)> =
        levels.iter().enumerate().flat_map(|(li, l)| l.units.iter().enumerate().map(move |(ui, u)| (li, ui, u))).collect();
    let units: Vec<&Unit> = all.iter().map(|x| x.2).collect();
    let i = (0..units.len()).find(|&i| !finished(s, &units, i))?;
    let (li, ui, u) = all[i];
    let k = stops(u).into_iter().position(|k| !is_done(s, u, k)).unwrap_or(0);
    Some((li, ui, k))
}

/// Each stop's state in a unit, given where the learner is.
pub fn states(levels: &[Level], s: &Saved, li: usize, ui: usize) -> Vec<State> {
    let u = &levels[li].units[ui];
    let here = current(levels, s);
    let order = |a: (usize, usize)| (a.0, a.1);
    stops(u)
        .into_iter()
        .enumerate()
        .map(|(i, k)| {
            if is_done(s, u, k) {
                return State::Done;
            }
            match here {
                Some((cl, cu, ck)) if (cl, cu) == (li, ui) => {
                    if i == ck {
                        State::Now
                    } else if k == Kind::Test {
                        State::Open
                    } else {
                        State::Lock
                    }
                }
                Some((cl, cu, _)) if order((li, ui)) > order((cl, cu)) => {
                    if k == Kind::Test {
                        State::Open
                    } else {
                        State::Lock
                    }
                }
                _ => State::Open,
            }
        })
        .collect()
}

/// The stop's name on the map: the lesson's title, the conversation's scene, or "Unit test".
pub fn title(u: &Unit, k: Kind, ui: &str) -> String {
    match k {
        Kind::Lesson(i) => u.lessons.get(i).map(|l| l.title.get(ui)).unwrap_or_default(),
        Kind::Talk => {
            let sc = u.lessons.iter().rev().map(|l| l.scene.get(ui)).find(|x| !x.is_empty()).unwrap_or_default();
            if sc.is_empty() {
                t("Conversation")
            } else {
                sc
            }
        }
        Kind::Test => t("Unit test"),
    }
}

pub fn minutes(k: Kind) -> u32 {
    match k {
        Kind::Lesson(_) => 4,
        Kind::Talk => 5,
        Kind::Test => 8,
    }
}

/// The small line under a stop's name.
pub fn sub(k: Kind, st: State, n: usize) -> String {
    let m = minutes(k).to_string();
    match (st, k) {
        (State::Done, _) => t("Done · replay"),
        (State::Now, _) => t("Up next · {n} min").replace("{n}", &m),
        (_, Kind::Test) => t("Unit test · {n} min").replace("{n}", &m),
        (_, Kind::Talk) => t("Conversation · {n} min").replace("{n}", &m),
        (_, Kind::Lesson(i)) => t("Lesson {n} · {m} min").replace("{n}", &(i + 1).to_string()).replace("{m}", &m).replace("{x}", &n.to_string()),
    }
}

/// The unit a test or conversation key names.
pub fn find_unit(levels: &[Level], key: &str) -> Option<(usize, usize)> {
    levels.iter().enumerate().find_map(|(li, l)| l.units.iter().position(|u| unit_key(u) == key).map(|ui| (li, ui)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{LessonRef, Tr};
    use chrono::NaiveDate;

    fn unit(key: &str, kind: &str) -> Unit {
        let lessons = (0..6)
            .map(|i| LessonRef {
                id: format!("{key}.{i}"),
                kind: kind.into(),
                minutes: 4,
                phrases: 4,
                story: None,
                title: Tr { en: format!("L{i}"), ..Tr::default() },
                scene: Tr::default(),
                goal: Tr::default(),
            })
            .collect();
        Unit { title: Tr::default(), lessons }
    }

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 8).unwrap()
    }

    #[test]
    fn a_unit_is_lessons_then_conversation_then_test() {
        let u = unit("N5.0", "phrases");
        assert_eq!(stops(&u).len(), 8);
        assert_eq!(stops(&u)[6], Kind::Talk);
        assert_eq!(stops(&u)[7], Kind::Test);
        assert_eq!(stops(&unit("KANA.0", "script")).len(), 6);
    }

    #[test]
    fn the_next_stop_moves_along_and_the_test_opens_the_next_unit() {
        let levels = vec![Level { id: "N5".into(), units: vec![unit("N5.0", "phrases"), unit("N5.1", "phrases")] }];
        let mut s = Saved::default();
        assert_eq!(current(&levels, &s), Some((0, 0, 0)));
        for i in 0..6 {
            s.done.insert(format!("N5.0.{i}"), day());
        }
        assert_eq!(current(&levels, &s), Some((0, 0, 6)), "the conversation is next");
        s.done.insert(talk_id("N5.0"), day());
        assert_eq!(current(&levels, &s), Some((0, 0, 7)), "then the test");
        let st = states(&levels, &s, 0, 1);
        assert_eq!(st[0], State::Lock);
        assert_eq!(st[7], State::Open, "a later unit's test can always be taken");
        s.passed.insert(test_id("N5.0"), day());
        assert_eq!(current(&levels, &s), Some((0, 1, 0)));
    }

    #[test]
    fn learners_from_before_keep_their_place() {
        // lessons done in a later unit (Beta 16) mean the earlier units are behind, conversation or not
        let levels = vec![Level { id: "N5".into(), units: vec![unit("N5.0", "phrases"), unit("N5.1", "phrases")] }];
        let mut s = Saved::default();
        for i in 0..6 {
            s.done.insert(format!("N5.0.{i}"), day());
        }
        s.done.insert("N5.1.0".into(), day());
        assert_eq!(current(&levels, &s), Some((0, 1, 1)));
        assert_eq!(states(&levels, &s, 0, 0)[6], State::Open);
    }

    #[test]
    fn one_free_pass_comes_each_week() {
        let mon = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let mut s = Saved::default();
        s.weekly_freeze(mon + chrono::Duration::days(2));
        assert_eq!(s.progress.streak.freeze, 1);
        s.progress.streak.freeze = 0;
        s.weekly_freeze(mon + chrono::Duration::days(6));
        assert_eq!(s.progress.streak.freeze, 0, "only one a week");
        s.weekly_freeze(mon + chrono::Duration::days(7));
        assert_eq!(s.progress.streak.freeze, 1, "a new week brings a new one");
    }

    #[test]
    fn ink_is_the_default_once() {
        let mut s = Saved { theme: "light".into(), look: 1, ..Saved::default() };
        s.sumi_once();
        assert_eq!(s.theme, "dark");
        s.theme = "light".into();
        s.sumi_once();
        assert_eq!(s.theme, "light", "their own choice stands after the move");
    }
}
