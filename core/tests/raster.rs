use paw_core::math::{v2, v3};
use paw_core::pack::Color;
use paw_core::raster::{ALL, NONE, JOINT, render, Cone, Decal, Limb, Paint, Part, Scene, Shape, View};

const RED: Color = Color { r: 200, g: 0, b: 0 };
const BLUE: Color = Color { r: 0, g: 0, b: 200 };

fn part(cones: Vec<Cone>, fill: Color) -> Part {
    let limbs = cones.into_iter().map(|c| Limb { cones: vec![Cone { ca: fill, cb: fill, ..c }], tag: false, trunk: NONE, own: NONE, fade: None }).collect();
    Part { limbs, blend: 0.0, joint: JOINT, light: 0.0, crease: 0.0, contact: 0.0, form: None, fuzz: None, paints: vec![], decals: vec![] }
}
fn ball(x: f32, y: f32, r: f32) -> Cone { ball3(x, y, 0.0, r) }
fn ball3(x: f32, y: f32, z: f32, r: f32) -> Cone { Cone { a: v3(x, y, z), b: v3(x, y, z), ra: r, rb: r, ca: RED, cb: RED } }
fn scene(parts: Vec<Part>) -> Scene {
    Scene { parts, outline: 0.0, outline_color: Color { r: 255, g: 255, b: 255 }, shadows: vec![] }
}
/// 64x64, one pixel per unit, origin in the middle.
fn draw(s: &Scene) -> Vec<u32> {
    let mut px = vec![0xDEAD_BEEF; 64 * 64];
    render(s, View { scale: 1.0, origin: v2(32.0, 32.0) }, &mut px, 64, 64);
    px
}
fn at(px: &[u32], x: i32, y: i32) -> [u8; 4] { // units, y up -> r,g,b,a
    let p = px[((31 - y) * 64 + 32 + x) as usize];
    [(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]
}

#[test]
fn empty_scene_clears_old_pixels() {
    assert!(draw(&scene(vec![])).iter().all(|&p| p == 0));
}

#[test]
fn ball_has_its_colour_inside_and_nothing_outside() {
    let px = draw(&scene(vec![part(vec![ball(0.0, 0.0, 10.0)], RED)]));
    assert_eq!(at(&px, 0, 0), [200, 0, 0, 255]);
    assert_eq!(at(&px, 14, 0), [0, 0, 0, 0]);
}

#[test]
fn covered_area_matches_the_circle() {
    let px = draw(&scene(vec![part(vec![ball(0.3, -0.2, 12.0)], RED)]));
    let area: f32 = px.iter().map(|p| (p >> 24) as f32 / 255.0).sum();
    let want = std::f32::consts::PI * 144.0;
    assert!((area - want).abs() < want * 0.02, "{area} vs {want}");
}

#[test]
fn y_points_up() {
    let px = draw(&scene(vec![part(vec![ball(0.0, 15.0, 5.0)], RED)]));
    assert_eq!(at(&px, 0, 15)[3], 255);
    assert_eq!(at(&px, 0, -15)[3], 0);
}

#[test]
fn tapered_cone_is_wider_at_the_big_end() {
    let c = Cone { a: v3(-15.0, 0.0, 0.0), b: v3(15.0, 0.0, 0.0), ra: 10.0, rb: 3.0, ca: RED, cb: RED };
    let px = draw(&scene(vec![part(vec![c], RED)]));
    assert_eq!(at(&px, -15, 8)[3], 255);
    assert_eq!(at(&px, 15, 8)[3], 0);
    assert_eq!(at(&px, 0, 0)[3], 255);
}

#[test]
fn outline_surrounds_the_shape_only() {
    let mut s = scene(vec![part(vec![ball(0.0, 0.0, 10.0)], RED)]);
    s.outline = 4.0;
    let px = draw(&s);
    assert_eq!(at(&px, 12, 0), [255, 255, 255, 255]);
    assert_eq!(at(&px, 0, 0), [200, 0, 0, 255]);
    assert_eq!(at(&px, 17, 0)[3], 0);
}

#[test]
fn later_parts_cover_earlier_ones() {
    let px = draw(&scene(vec![part(vec![ball(0.0, 0.0, 10.0)], RED), part(vec![ball3(5.0, 0.0, 4.0, 6.0)], BLUE)]));
    assert_eq!(at(&px, 5, 0), [0, 0, 200, 255]);
    assert_eq!(at(&px, -7, 0), [200, 0, 0, 255]);
}

#[test]
fn decal_never_leaves_its_part() {
    let mut p = part(vec![ball(0.0, 0.0, 10.0)], RED);
    p.decals.push(Decal { at: v2(9.0, 0.0), u: v2(6.0, 0.0), v: v2(0.0, 6.0), color: BLUE, alpha: 1.0, shape: Shape::Disc });
    let px = draw(&scene(vec![p]));
    assert_eq!(at(&px, 7, 0), [0, 0, 200, 255]);
    assert_eq!(at(&px, 13, 0)[3], 0);
}

#[test]
fn pixels_are_premultiplied() {
    let mut s = scene(vec![part(vec![ball(0.4, 0.0, 9.5)], Color { r: 255, g: 255, b: 255 })]);
    s.outline = 2.0;
    for p in draw(&s) {
        let a = p >> 24;
        assert!((p >> 16 & 255) <= a && (p >> 8 & 255) <= a && (p & 255) <= a, "{p:08x}");
    }
}

#[test]
fn tile_edges_leave_no_seams() {
    // The same drawing moved by whole pixels must be the same picture, wherever tiles fall.
    let make = |dx: f32| {
        let mut p = part(vec![ball(-6.0 + dx, 0.0, 9.0), ball(6.0 + dx, 3.0, 8.0)], RED);
        p.blend = 5.0;
        p.contact = 1.0;
        let mut s = scene(vec![p]);
        s.outline = 3.0;
        draw(&s)
    };
    let (a, b) = (make(0.0), make(7.0));
    assert_eq!(at(&a, 0, 0)[3], 255);
    for y in 0..64usize {
        for x in 0..57usize {
            let (p, q) = (a[y * 64 + x], b[y * 64 + x + 7]);
            for sh in [0, 8, 16, 24] {
                let d = (p >> sh & 255) as i32 - (q >> sh & 255) as i32;
                assert!(d.abs() <= 1, "({x},{y}) {p:08x} {q:08x}");
            }
        }
    }
}

#[test]
fn within_a_part_the_nearer_limb_shows_whatever_the_order() {
    let two = |z0: f32, z1: f32| {
        let mut p = part(vec![ball3(0.0, 0.0, z0, 8.0), ball3(0.0, 0.0, z1, 8.0)], RED);
        for c in &mut p.limbs[1].cones { c.ca = BLUE; c.cb = BLUE; }
        at(&draw(&scene(vec![p])), 0, 0)
    };
    assert_eq!(two(0.0, 10.0), [0, 0, 200, 255]);
    assert_eq!(two(10.0, 0.0), [200, 0, 0, 255]);
}

#[test]
fn colours_of_joined_limbs_run_into_each_other() {
    let mut p = part(vec![ball(-5.0, 0.0, 10.0), ball(5.0, 0.0, 10.0)], RED);
    for c in &mut p.limbs[1].cones { c.ca = BLUE; c.cb = BLUE; }
    p.blend = 6.0;
    let px = draw(&scene(vec![p]));
    let row: Vec<i32> = (-10..10).map(|x| at(&px, x, 0)[2] as i32).collect();
    assert!(row[0] < 10 && row[19] > 150);
    assert!(row.windows(2).all(|w| (w[1] - w[0]).abs() < 70), "{row:?}");
}

#[test]
fn paint_stays_at_its_depth() {
    let egg = |z: f32| {
        let mut p = part(vec![ball(0.0, 0.0, 10.0)], RED);
        p.paints.push(Paint { at: v3(0.0, 0.0, z), axes: [v3(4.0, 0.0, 0.0), v3(0.0, 4.0, 0.0), v3(0.0, 0.0, 4.0)], color: BLUE, alpha: 1.0, soft: 0.0, tagged: false, trunk: false, wedge: false, taper: 0.0, mask: None });
        at(&draw(&scene(vec![p])), 0, 0)
    };
    assert_eq!(egg(10.0), [0, 0, 200, 255]); // on the front of the ball
    assert_eq!(egg(-10.0), [200, 0, 0, 255]); // behind it
}

#[test]
fn a_nearer_part_hides_a_farther_one_whatever_the_order() {
    let near = part(vec![ball3(0.0, 0.0, 20.0, 8.0)], RED);
    let far = part(vec![ball3(0.0, 0.0, 0.0, 14.0)], BLUE);
    for parts in [vec![near.clone(), far.clone()], vec![far, near]] {
        let px = draw(&scene(parts));
        assert_eq!(at(&px, 0, 0), [200, 0, 0, 255]);
        assert_eq!(at(&px, -11, 0), [0, 0, 200, 255]);
    }
}

#[test]
fn a_part_shades_only_what_is_behind_it() {
    // A ball above a wide one: its shadow falls down onto the wide one, unless that one is nearer.
    let below = |z: f32| {
        let mut top = part(vec![ball3(0.0, 14.0, 0.0, 8.0)], BLUE);
        top.contact = 1.0;
        at(&draw(&scene(vec![part(vec![ball3(0.0, -4.0, z, 12.0)], RED), top])), 0, 3)[0]
    };
    assert!(below(-14.0) < 170, "{}", below(-14.0));
    assert_eq!(below(14.0), 200);
}

#[test]
fn a_cone_pointing_at_the_viewer_has_no_gap() {
    // An ear seen almost end on in front of a skull: from its thick root to its tip it must stay in front.
    let ear = Cone { a: v3(0.0, 0.0, 5.0), b: v3(5.0, 0.0, 25.0), ra: 9.0, rb: 2.0, ca: RED, cb: RED };
    let px = draw(&scene(vec![part(vec![ear], RED), part(vec![ball3(0.0, 0.0, -22.0, 20.0)], BLUE)]));
    for x in -8..7 { let p = at(&px, x, 0); assert!(p[2] == 0, "{p:?} at {x}"); }
}

#[test]
fn two_legs_melt_into_the_body_but_not_into_each_other() {
    let leg = |x: f32, z: f32| ball3(x, -14.0, z, 5.0);
    let draw_legs = |z: f32, gap: f32| {
        let mut p = part(vec![ball3(0.0, 6.0, 0.0, 9.0), leg(-gap, 0.0), leg(gap, z)], RED);
        p.blend = 6.0;
        p.crease = 1.0;
        draw(&scene(vec![p]))
    };
    // Side by side with a sliver between them, the sliver stays open.
    assert_eq!(at(&draw_legs(0.0, 6.0), 0, -14)[3], 0);
    // One in front of the other: the one behind is darker right next to the edge.
    let px = draw_legs(12.0, 3.0);
    let (edge, away) = (at(&px, -3, -14)[0], at(&px, -6, -14)[0]);
    assert!(edge + 12 < away, "no line between the legs: {edge} beside {away}");
}

#[test]
fn a_wedge_widens_in_a_straight_line() {
    let mut p = part(vec![ball(0.0, 0.0, 28.0)], RED);
    // The tip is at the top; 20 units further down it is 16 wide on either side.
    p.paints.push(Paint { at: v3(0.0, 10.0, 20.0), axes: [v3(16.0, 0.0, 0.0), v3(0.0, -20.0, 0.0), v3(0.0, 0.0, 30.0)], color: BLUE, alpha: 1.0, soft: 0.0, tagged: false, trunk: false, wedge: true, taper: 0.0, mask: None });
    let px = draw(&scene(vec![p]));
    let wide = |y: i32| (-20..20).filter(|&x| at(&px, x, y)[2] > 80).count() as i32;
    assert_eq!(wide(12), 0);
    for (y, want) in [(4, 9), (0, 15), (-5, 23)] { assert!((wide(y) - want).abs() <= 2, "{} wide at {y}, wanted {want}", wide(y)); }
    assert_eq!(wide(-13), 0);
}

#[test]
fn a_tapered_shape_is_one_smooth_skin_around_two_balls() {
    let mut p = part(vec![ball(0.0, 0.0, 28.0)], RED);
    // 8 wide on either side at the bottom, 14 at the top.
    p.paints.push(Paint { at: v3(0.0, -10.0, 26.0), axes: [v3(8.0, 0.0, 0.0), v3(0.0, 16.0, 0.0), v3(0.0, 0.0, 8.0)], color: BLUE, alpha: 1.0, soft: 0.0, tagged: false, trunk: false, wedge: false, taper: 1.75, mask: None });
    let px = draw(&scene(vec![p]));
    let wide: Vec<i32> = (-24..24).map(|y| (-26..26).filter(|&x| at(&px, x, y)[2] > 80).count() as i32).filter(|&w| w > 0).collect();
    assert!(wide[wide.len() / 4] >= 12 && *wide.iter().max().unwrap() >= 22, "{wide:?}");
    // It never narrows and widens again.
    assert!(wide.windows(3).all(|w| w[1] + 1 >= w[0].min(w[2])), "{wide:?}");
    let top = wide.iter().position(|w| w == wide.iter().max().unwrap()).unwrap();
    assert!(wide[..top].windows(2).all(|w| w[1] >= w[0]), "{wide:?}");
}

#[test]
fn trunk_paint_stays_off_a_limb_in_front() {
    let mut p = part(vec![ball(0.0, 0.0, 16.0), ball3(6.0, 0.0, 22.0, 5.0)], RED);
    p.limbs[0].trunk = ALL;
    p.paints.push(Paint { at: v3(0.0, 0.0, 15.0), axes: [v3(30.0, 0.0, 0.0), v3(0.0, 30.0, 0.0), v3(0.0, 0.0, 30.0)], color: BLUE, alpha: 1.0, soft: 0.0, tagged: false, trunk: true, wedge: false, taper: 0.0, mask: None });
    let px = draw(&scene(vec![p]));
    assert!(at(&px, -8, 0)[2] > 150, "the torso takes the paint: {:?}", at(&px, -8, 0));
    assert!(at(&px, 6, 0)[2] < 20, "the leg in front does not: {:?}", at(&px, 6, 0));
}

/// Pixels are worked out four at a time, but a picture may be of any width and height.
#[test]
fn a_narrower_picture_is_the_same_picture_cut_off() {
    let s = scene(vec![part(vec![ball(6.0, 4.0, 22.0), ball(-14.0, -9.0, 11.0)], RED)]);
    let whole = draw(&s);
    for (w, h) in [(57, 64), (58, 64), (59, 61), (60, 62), (61, 63), (63, 57), (3, 5), (1, 1)] {
        let mut px = vec![0xDEAD_BEEF; w * h];
        render(&s, View { scale: 1.0, origin: v2(32.0, 32.0) }, &mut px, w, h);
        for y in 0..h { assert_eq!(px[y * w..][..w], whole[(y + 64 - h) * 64..][..w], "{w}x{h}, row {y}"); }
    }
}
