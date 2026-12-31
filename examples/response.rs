//! Emit measurable consequences of the performance, not renderer metadata.
use fishspace::sim::{Performance, World};
use glam::{Vec3, Vec3Swizzles};
fn main() {
    let mut w = World::default();
    println!(
        "time,daylight,stillness,lead,release_s,walk,orbit,startle_s,visible,mean_x,mean_z,radius,hand_count,mean_speed,circulation"
    );
    for k in 1..=Performance::SECONDS * 4 {
        let t = k as f64 * 0.25;
        w.advance(t, &mut Performance);
        let s = w.response();
        let body = s.pose.unwrap();
        let h = body.hands[s.hand];
        let mut centre = Vec3::ZERO;
        let mut dist = 0.;
        let mut speed = 0.;
        let mut near = 0;
        let mut circle = 0.;
        let n = w.fish().len() as f32;
        for f in w.fish() {
            centre += f.position / n;
            let d = f.position - body.pelvis;
            dist += d.xz().length() / n;
            speed += f.velocity.length() / n;
            near += usize::from(h.distance(f.position) < 1.5 && f.visibility > 0.25);
            circle += d.cross(Vec3::Y).normalize_or_zero().dot(f.heading) / n;
        }
        let count = w.fish().iter().filter(|f| f.visibility > 0.25).count();
        println!(
            "{t:.2},{:.3},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{count},{:.2},{:.2},{dist:.2},{near},{speed:.2},{circle:.2}",
            s.daylight,
            s.stillness,
            s.guiding,
            s.release.map_or(-1., |c| c.age),
            s.walking,
            s.orbit,
            s.startled,
            centre.x,
            centre.z
        );
    }
}
