use paw_core::motion::{gait_stride, pose, Act, Pose};

fn at(a: Act, t: f32) -> Pose { pose(a, t, 1.0) }

#[test]
fn planted_paws_do_not_slide() {
    for act in [Act::Walk, Act::Run] {
        let n = 400;
        let stride = gait_stride(act);
        assert!(stride > 20.0);
        for leg in 0..4 {
            let mut planted = 0;
            for i in 0..n {
                let (t0, t1) = (i as f32 / n as f32 * act.length(), (i + 1) as f32 / n as f32 * act.length());
                let (p, q) = (at(act, t0).paws[leg], at(act, t1).paws[leg]);
                if p.z < 0.01 && q.z < 0.01 {
                    planted += 1;
                    let slip = (q.x - p.x) + stride / n as f32;
                    assert!(slip.abs() < 0.05, "{act:?} leg {leg} slips {slip}");
                }
            }
            assert!(planted > n / 5, "{act:?} leg {leg} is hardly ever on the ground");
        }
    }
}

#[test]
fn looping_moves_join_up() {
    for act in Act::ALL.into_iter().filter(|a| a.loops()) {
        let (a, b) = (at(act, 0.0), at(act, act.length() - 1e-4));
        assert!((1..20).any(|i| at(act, act.length() * i as f32 / 20.0) != a), "{act:?} never moves");
        for i in 0..4 {
            let d = a.paws[i] - b.paws[i];
            assert!(d.len() < 0.3, "{act:?} paw {i} jumps {d:?}");
        }
        assert!((a.lift - b.lift).abs() < 0.3 && (a.head_pitch - b.head_pitch).abs() < 0.03, "{act:?}");
    }
}

#[test]
fn paws_never_sink_into_the_floor() {
    for act in Act::ALL {
        for i in 0..200 {
            for p in at(act, act.length() * i as f32 / 200.0).paws { assert!(p.z >= -0.001, "{act:?} {p:?}"); }
        }
    }
}

#[test]
fn taps_use_the_paw_they_are_named_after() {
    let reach = |a: Act, leg: usize| (0..100).map(|i| at(a, a.length() * i as f32 / 100.0).paws[leg].z).fold(0.0, f32::max);
    assert!(reach(Act::TapLeft, 0) > 15.0 && reach(Act::TapLeft, 1) < 1.0);
    assert!(reach(Act::TapRight, 1) > 15.0 && reach(Act::TapRight, 0) < 1.0);
}

#[test]
fn tap_reaches_out_quickly() {
    // The paw has to be up within 60 ms of the click, or the cat feels late.
    assert!(at(Act::TapLeft, 0.06).paws[0].z > 12.0);
}

#[test]
fn asleep_means_low_with_closed_eyes() {
    let (s, i) = (at(Act::Sleep, 1.0), at(Act::Idle, 1.0));
    assert!(s.eyes < 0.05 && i.eyes > 0.8);
    assert!(s.chest.z < i.chest.z - 8.0);
}

#[test]
fn blending_ends_where_it_should() {
    let (a, b) = (at(Act::Idle, 0.3), at(Act::Sleep, 0.8));
    assert_ne!(a, b);
    assert_eq!(a.blend(&b, 0.0), a);
    assert_eq!(a.blend(&b, 1.0), b);
}

#[test]
fn running_paws_work_in_pairs_instead_of_pedalling() {
    // Two paws that take turns being ahead and being up go round each other like pedals.
    let poses: Vec<Pose> = (0..100).map(|i| at(Act::Run, Act::Run.length() * i as f32 / 100.0)).collect();
    for (a, b) in [(0, 1), (2, 3)] {
        let ahead = poses.iter().map(|p| (p.paws[a].x - p.paws[b].x).abs()).fold(0.0, f32::max);
        let above = poses.iter().map(|p| (p.paws[a].z - p.paws[b].z).abs()).fold(0.0, f32::max);
        assert!(ahead < 4.5 && above < 3.0, "paws {a} and {b}: {ahead:.1} ahead, {above:.1} above");
        // Not in perfect step either, or it hops like a rabbit.
        assert!(ahead > 1.0, "paws {a} and {b} move as one");
    }
    for leg in 0..4 {
        let range = |f: fn(&Pose, usize) -> f32| { let v: Vec<f32> = poses.iter().map(|p| f(p, leg)).collect(); v.iter().fold(f32::MIN, |m, x| m.max(*x)) - v.iter().fold(f32::MAX, |m, x| m.min(*x)) };
        let (long, high) = (range(|p, l| p.paws[l].x), range(|p, l| p.paws[l].z));
        assert!(high < long * 0.32, "paw {leg} goes round: {long:.1} long, {high:.1} high");
    }
}

#[test]
fn a_mirrored_pose_is_the_other_way_round_and_back_again() {
    let p = at(Act::TapLeft, 0.12);
    let m = p.mirror();
    assert_eq!(m.mirror(), p);
    assert!((m.paws[1] - at(Act::TapRight, 0.12).paws[1]).len() < 0.01);
}

#[test]
fn both_paws_come_down_together() {
    let up = at(Act::TapBoth, 0.06);
    assert!(up.paws[0].z > 12.0 && up.paws[1].z > 12.0);
    let down = at(Act::TapBoth, 0.18);
    for (p, q) in down.paws[..2].iter().zip(STANDING) { assert!(p.x > q + 15.0 && p.z < 6.0, "{p:?}"); }
}
const STANDING: [f32; 2] = [13.0, 13.0];

#[test]
fn a_roll_goes_once_round_and_ends_on_its_feet() {
    let tips: Vec<f32> = (0..=60).map(|i| at(Act::Roll, Act::Roll.length() * i as f32 / 60.0).tip).collect();
    assert!(tips[0].abs() < 0.01 && (tips[60] + std::f32::consts::TAU).abs() < 0.01, "{} to {}", tips[0], tips[60]);
    for w in tips.windows(2) { assert!(w[1] <= w[0] + 1e-4 && w[0] - w[1] < 0.35, "jerks from {} to {}", w[0], w[1]); }
    let (first, last) = (at(Act::Roll, 0.0), at(Act::Roll, Act::Roll.length()));
    for i in 0..4 { assert!((first.paws[i] - last.paws[i]).len() < 0.5 && first.paws[i].z < 0.5); }
}

#[test]
fn hanging_on_it_reaches_out_with_both_front_paws_and_its_feet_dangle() {
    for i in 0..20 {
        let p = at(Act::Hold, Act::Hold.length() * i as f32 / 20.0);
        assert!((p.paws[0] - p.paws[1]).len() < 12.0 && p.paws[0].z > 25.0 && p.paws[0].x > p.chest.x + 12.0, "{:?}", p.paws);
        assert!(p.chest.z > p.hip.z + 12.0 && p.paws[2].z < p.hip.z - 12.0 && p.aloft > 0.9);
    }
    // The front paws hold still, for that is where the pointer is.
    let still: Vec<Pose> = (0..20).map(|i| at(Act::Hold, i as f32 * 0.05)).collect();
    assert!(still.windows(2).all(|w| w[0].paws[0] == w[1].paws[0]) && still.windows(2).any(|w| w[0].paws[2] != w[1].paws[2]));
}

#[test]
fn purring_smiles_with_closed_eyes() {
    let p = at(Act::Purr, 0.4);
    assert!(p.eyes < 0.1 && p.joy > 0.9);
}

#[test]
fn a_dizzy_cat_falls_over_and_gets_up_again() {
    let len = Act::Dizzy.length();
    let down = at(Act::Dizzy, len * 0.5);
    assert!(down.lean.abs() > 1.0 && down.dizzy > 0.9 && down.eyes > 0.8);
    let (first, last) = (at(Act::Dizzy, 0.0), at(Act::Dizzy, len));
    for p in [first, last] { assert!(p.lean.abs() < 0.05 && p.dizzy < 0.05, "{p:?}"); }
    let leans: Vec<f32> = (0..=200).map(|i| at(Act::Dizzy, len * i as f32 / 200.0).lean).collect();
    assert!(leans.windows(2).all(|w| (w[0] - w[1]).abs() < 0.12));
}
