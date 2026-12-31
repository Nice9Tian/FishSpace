use fishspace::sim::{DT, HZ, LINKS, Performance, PoseSource, RADIUS, World};
use glam::{Vec3, Vec3Swizzles};

fn radius(world: &World) -> f32 {
    let centre = world.response().pose.unwrap().pelvis.xz();
    world
        .fish()
        .iter()
        .map(|f| f.position.xz().distance(centre))
        .sum::<f32>()
        / world.fish().len() as f32
}
fn centre_x(world: &World) -> f32 {
    world.fish().iter().map(|f| f.position.x).sum::<f32>() / world.fish().len() as f32
}

#[test]
fn the_score_moves_fish_not_just_flags() {
    let mut w = World::default();
    w.advance(1., &mut Performance);
    assert_eq!(w.response().daylight, 1.);
    assert!(w.fish().iter().all(|f| f.visibility == 0.));
    w.advance(9., &mut Performance);
    assert!((0.38..0.6).contains(&w.response().daylight));
    assert!(radius(&w) > 5.);
    w.advance(17., &mut Performance);
    assert!(radius(&w) < 4. && w.response().daylight < 0.01);
    w.advance(23., &mut Performance);
    let s = w.response();
    assert!(s.guiding > 0.9);
    let h = s.pose.unwrap().hands[s.hand];
    assert!(
        w.fish()
            .iter()
            .filter(|f| f.position.distance(h) < 1.5)
            .count()
            > 80
    );
    w.advance(24., &mut Performance);
    let cast = w.response().release.unwrap();
    assert!(cast.direction.x > 0.6);
    w.advance(28., &mut Performance);
    assert!(centre_x(&w) > h.x + 1.);
    w.advance(32., &mut Performance);
    assert!(w.response().walking > 0.9 && w.response().release.is_none());
    let x = centre_x(&w);
    w.advance(35., &mut Performance);
    assert!(centre_x(&w) < x - 0.8 && radius(&w) < 2.6);
    w.advance(43., &mut Performance);
    let p = w.response().pose.unwrap().pelvis;
    assert!(w.response().orbit > 0.95);
    let circling = w
        .fish()
        .iter()
        .filter(|f| (f.position - p).cross(Vec3::Y).dot(f.heading) > 0.)
        .count();
    assert!(circling > w.fish().len() * 4 / 5);
    w.advance(44.5, &mut Performance);
    assert!(w.response().startled < 0.1 && w.response().guiding == 0.);
    assert!(radius(&w) > 2.65 && w.response().daylight < 0.01);
    let mut light = w.response().daylight;
    for _ in 0..8 * HZ {
        w.advance(w.time() + DT as f64, &mut Performance);
        let next = w.response().daylight;
        assert!(next >= light && next - light < 0.003);
        light = next;
        for f in w.fish() {
            assert!(f.position.xz().length() < RADIUS + 0.0001);
            assert!(f.velocity.is_finite() && f.heading.is_normalized());
        }
    }
    assert!(radius(&w) > 6. && light == 1.);
}

#[test]
fn replay_cadence_and_length_constraints() {
    let mut a = World::default();
    let mut b = World::default();
    a.advance(1., &mut Performance);
    for k in 1..=29 {
        b.advance(k as f64 / 29., &mut Performance);
    }
    for (x, y) in a.fish().iter().zip(b.fish()) {
        assert_eq!(x.position, y.position);
        for pair in x.joints().windows(2) {
            assert!((pair[0].p.distance(pair[1].p) - x.length / LINKS as f32).abs() < 0.00001);
            assert!(pair[0].side.dot(pair[0].dorsal).abs() < 0.00001);
        }
    }
}

#[test]
fn dropout_is_not_stillness_or_a_startle() {
    let mut w = World::default();
    w.advance(0.5, &mut Performance);
    let mut p = Performance.sample(0.).unwrap();
    p.hands[1].x = f32::NAN;
    for _ in 0..HZ {
        w.step(Some(p));
    }
    assert!(w.response().pose.is_none());
    assert_eq!(w.response().stillness, 0.);
    w.step(Performance.sample(42.));
    assert!(w.response().startled.is_infinite());
}
