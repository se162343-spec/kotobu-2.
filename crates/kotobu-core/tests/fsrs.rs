use kotobu_core::fsrs::{Model, DEFAULT_WEIGHTS};
use kotobu_core::Memory;

fn m() -> Model {
    Model::default()
}

#[test]
fn recall_chance_is_90_percent_after_exactly_stability_days() {
    for s in [0.5, 3.0, 20.0, 365.0] {
        assert!((m().retrievability(s, s) - 0.9).abs() < 1e-12);
    }
    assert_eq!(m().retrievability(0.0, 10.0), 1.0);
}

#[test]
fn interval_for_is_the_inverse_of_retrievability() {
    for s in [1.0, 7.0, 90.0] {
        for r in [0.85, 0.9, 0.95] {
            assert!((m().retrievability(m().interval_for(s, r), s) - r).abs() < 1e-9);
        }
    }
}

#[test]
fn first_answer_stability_comes_straight_from_the_weights() {
    for g in 1..=4u8 {
        assert_eq!(m().step(None, g, 0.0).s, DEFAULT_WEIGHTS[g as usize - 1]);
    }
    // easier first answers mean lower difficulty
    let d: Vec<f64> = (1..=4).map(|g| m().step(None, g, 0.0).d).collect();
    assert!(d.windows(2).all(|w| w[0] >= w[1]));
}

#[test]
fn a_new_card_returns_in_1_1_3_16_days_at_90_percent() {
    assert_eq!(m().intervals(None, 0.0, 0.9, 730), [0, 1, 1, 3, 16]);
}

#[test]
fn intervals_are_always_ordered() {
    for i in 0..2000 {
        let f = i as f64;
        let mem = Memory { s: 0.1 + (f * 7.31) % 300.0, d: 1.0 + (f * 3.7) % 9.0 };
        let iv = m().intervals(Some(mem), (f * 1.9) % 200.0, [0.85, 0.9, 0.95][i % 3], 730);
        let lt = |x: u32, y: u32| x < y || y == 730; // equal only at the cap
        assert!(iv[1] <= iv[2] && lt(iv[2], iv[3]) && lt(iv[3], iv[4]), "{mem:?} {iv:?}");
    }
}

#[test]
fn forgetting_never_raises_stability_remembering_does() {
    let mem = Memory { s: 20.0, d: 5.0 };
    assert!(m().step(Some(mem), 1, 20.0).s <= 20.0);
    for g in [2, 3, 4] {
        assert!(m().step(Some(mem), g, 20.0).s > 20.0);
    }
}

#[test]
fn difficulty_stays_within_1_to_10() {
    let mut mem = None;
    for _ in 0..50 {
        let n = m().step(mem, 1, 1.0);
        assert!((1.0..=10.0).contains(&n.d));
        mem = Some(n);
    }
    for _ in 0..50 {
        let n = m().step(mem, 4, mem.unwrap().s);
        assert!((1.0..=10.0).contains(&n.d));
        mem = Some(n);
    }
}

#[test]
fn a_higher_memory_goal_gives_shorter_intervals() {
    let mem = Some(Memory { s: 30.0, d: 5.0 });
    let g = |r| m().intervals(mem, 30.0, r, 730)[3];
    assert!(g(0.95) < g(0.9) && g(0.9) < g(0.85));
}

#[test]
fn intervals_are_capped_at_max_interval() {
    let iv = m().intervals(Some(Memory { s: 5000.0, d: 1.0 }), 5000.0, 0.9, 365);
    assert_eq!(&iv[2..], &[365, 365, 365]);
}

#[test]
fn a_bad_weight_list_is_rejected() {
    assert!(Model::new(&[1.0, 2.0, 3.0]).is_err());
    assert!(Model::new(&DEFAULT_WEIGHTS).is_ok());
}
