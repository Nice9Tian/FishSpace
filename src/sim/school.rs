//! Fixed-size grid rebuilt from one immutable time slice before every solve.

use super::{Fish, PELAGIC, RADIUS, Response, ease};
use glam::{IVec3, Vec3, ivec3, vec3};

const SIZE: IVec3 = ivec3(24, 10, 24);
const CELLS: usize = (SIZE.x * SIZE.y * SIZE.z) as usize;
const NONE: usize = usize::MAX;

pub(super) struct Grid {
    heads: Vec<usize>,
    next: Vec<usize>,
}

fn cell(p: Vec3) -> IVec3 {
    (p.floor().as_ivec3() + ivec3(12, 3, 12)).clamp(IVec3::ONE, SIZE - IVec3::splat(2))
}

fn index(v: IVec3) -> usize {
    (v.x + SIZE.x * (v.y + SIZE.y * v.z)) as usize
}

impl Grid {
    pub fn new() -> Self {
        Self {
            heads: vec![NONE; CELLS],
            next: Vec::new(),
        }
    }

    pub fn rebuild(&mut self, fish: &[Fish]) {
        self.heads.fill(NONE);
        self.next.clear();
        for (i, f) in fish.iter().enumerate() {
            let bin = index(cell(f.position));
            self.next.push(self.heads[bin]);
            self.heads[bin] = i;
        }
    }

    fn neighbours(&self, i: usize, fish: &[Fish]) -> (Vec3, Vec3, Vec3) {
        let f = &fish[i];
        let centre = cell(f.position);
        let mut alignment = Vec3::ZERO;
        let mut avoid = Vec3::ZERO;
        let mut impulse = Vec3::ZERO;
        let mut n = 0.;
        for z in -1..=1 {
            for y in -1..=1 {
                for x in -1..=1 {
                    let mut j = self.heads[index(centre + ivec3(x, y, z))];
                    while j != NONE {
                        let g = &fish[j];
                        let delta = g.position - f.position;
                        let d2 = delta.length_squared();
                        if i != j && d2 < 1. {
                            let d = d2.sqrt();
                            let same = f.family == g.family;
                            let dir = delta.try_normalize().unwrap_or(if j < i {
                                Vec3::X
                            } else {
                                Vec3::NEG_X
                            });
                            let ahead = f.heading.dot(dir);
                            let w = (1. - d) * (0.6 + 0.4 * ahead) * if same { 2.4 } else { 0.74 };
                            alignment += (g.heading + delta * 1.6) * w;
                            n += w;
                            // Predict close passes; reserve more space nose-to-tail than abreast.
                            let dv = g.velocity - f.velocity;
                            let near = delta
                                + dv * (-delta.dot(dv) / (dv.length_squared() + 0.001))
                                    .clamp(0., 0.32);
                            let clearance = 0.09
                                + 0.16 * (f.length + g.length)
                                + 0.27
                                    * (f.length * ahead.abs()
                                        + g.length * dir.dot(g.heading).abs());
                            // A last line of defence for opposite streams that
                            // cannot turn out of the way within a body length.
                            if d < 0.45 * (f.length + g.length) {
                                impulse -= squeeze(f, g, dir);
                            }
                            let sep = (1. - d / clearance).max(0.);
                            let future = (1. - near.length() / clearance).max(0.);
                            avoid -=
                                dir * sep * 3.6 + near.normalize_or(dir) * future * (1. - d) * 1.65;
                        }
                        j = self.next[j];
                    }
                }
            }
        }
        (alignment / (0.9 + n), avoid.clamp_length_max(4.), impulse)
    }

    pub fn steer(&self, i: usize, fish: &[Fish], s: &Response, t: f32) -> Intent {
        let f = &fish[i];
        let p = f.position;
        let pose = s.pose.unwrap_or_default();
        let centre = pose.pelvis.with_y(0.);
        let family = f.family as f32;
        let phase = family * 2.4 + t * 0.49;
        let outward = p.with_y(0.).normalize_or(Vec3::X);
        let (alignment, avoid, mut impulse) = self.neighbours(i, fish);
        let join = ease(f.order, f.order + 0.064, s.stillness);
        let alarm = 1. - ease(0.45, 2.2 + f.lane, s.startled);
        let local = (p - centre).with_y(0.);
        let d = local.length();
        let radial = local.normalize_or(outward);
        let mut speed = 0.65 + 0.18 * f.seed + 0.13 * phase.sin();
        let mut desire =
            outward.cross(Vec3::Y) + outward * (7.73 + f.lane - p.with_y(0.).length()) * 1.5;
        let mut height = f.depth + 0.31 * (phase + f.seed).sin();
        if join > 0. {
            // A streaming field instead of point targets: arriving shoals shear
            // past the visitor on different tides and turn back into one another.
            let curl = radial.cross(Vec3::Y);
            let orbit = s.orbit;
            let ring = 1.38 + 1.46 * f.lane + 0.23 * (phase * 0.7).sin();
            let shoal_height = 1.17
                + 0.41 * (1.23 * family + radial.x - phase * 0.36).sin()
                + 0.42 * (2. * f.seed - 1.);
            height += (shoal_height - height) * orbit * if f.family % 5 == 1 { 0.32 } else { 0.84 };
            let radius = 2.28 + 1.07 * phase.cos() + 0.87 * (2. * f.lane - 1.);
            let path = radius + (ring - radius) * orbit;
            let sign = if f.family % 5 == 2 { -1. } else { 1. };
            let swirl = sign + (1. - sign) * orbit;
            let tide = vec3(phase.sin(), 0., phase.cos()) * (1. - orbit) * 0.57;
            let mut aim = curl * swirl
                + radial * ((path - d) * (0.96 + orbit * 1.52)).clamp(-2.4, 1.55)
                + tide;
            let mut pace =
                0.54 + f.seed * 0.25 + orbit * 0.36 + (d - path - 0.54).clamp(0., 0.82) * 0.97;
            if s.walking > 0.01 {
                let tail = (p - centre + s.drift * 2.3).with_y(0.);
                let escort = s.drift * 2.75
                    - tail.normalize_or_zero() * (tail.length() - ring * 0.81) * 1.35
                    + curl * 0.48;
                aim = aim.lerp(escort, s.walking);
                pace += s.walking * (d - 1.).clamp(0., 1.) * 0.3;
            }
            // Family affinity leaves a few stray schools outside the gesture.
            let affinity = if f.family % 4 == 3 {
                0.12
            } else {
                0.78 + 0.22 * f.seed
            };
            let mut focus = pose.hands[s.hand] + s.velocity * 0.85;
            let mut lead = s.guiding;
            let mut launch = 0.;
            if let Some(c) = s.release {
                launch = 1. - ease(2.85, 5.45, c.age);
                let lag = c.age.min(1.4 * f.lane + 0.49 * f.seed);
                focus = super::Current {
                    age: c.age - lag,
                    ..c
                }
                .position();
                lead = launch;
                aim += c.direction * 0.62 * launch;
            }
            if lead > 0.001 {
                let delta = focus - p;
                let r = delta.with_y(0.).length();
                let dir = delta.with_y(0.).normalize_or(Vec3::X);
                let lane = 0.43 + f.lane * 1.29;
                let attraction =
                    dir * ((r - lane) * 1.82).clamp(-1.1, 3.6) - dir.cross(Vec3::Y) * 0.72;
                let strength = affinity * lead;
                aim = aim.lerp(attraction, strength);
                height += (focus.y - 0.15 + 0.54 * (height - 0.84) - height) * strength;
                pace += (0.55 + 0.85 * (r - lane).clamp(0., 1.) + launch * (0.19 + 0.21 * f.seed)
                    - pace)
                    * strength;
            }
            if f.family >= PELAGIC {
                // Smaller sand skimmers take the same cue through the soles
                // or the shadow of a hand, staying below the crossing schools.
                let shoal = 0.96 + f.lane * 0.91 + phase.cos() * 0.26;
                let current = curl + radial * ((shoal - d) * 2.4).clamp(-2.5, 1.88);
                let offset = (focus - centre).with_y(0.).clamp_length_max(2.9);
                aim = current + offset * lead * 0.86 + s.drift * s.walking * 1.87;
                height = f.depth + 0.21 * (phase + f.seed).sin() + 0.29 * lead;
                pace = 0.61 + f.seed * 0.18 + 0.3 * orbit + (d - shoal - 0.48).clamp(0., 0.66);
            }
            desire = desire.lerp(aim, join);
            speed += (pace - speed) * join;
        }
        desire.y = (height - p.y) * 1.28;
        if alarm > 0. {
            let scatter =
                radial + vec3(f.seed * 2. - 1., (f.lane - 0.5) * 1.4, (family * 4.6).sin()) * 0.57;
            desire = desire.lerp(scatter * 2.65, alarm);
            speed += alarm * (1.86 + 0.55 * f.seed);
        }
        desire += alignment * (0.87 - alarm * 0.77) + avoid;
        if d < 0.8 && p.y > -0.34 {
            desire += radial * (0.8 - d) * 6.;
        }
        if let Some(pose) = s.pose {
            let vertical = (p.y - pose.pelvis.y).clamp(-0.72, 0.64);
            let delta = p - pose.pelvis - Vec3::Y * vertical;
            impulse += deflect(delta, f, 0.3);
            for k in 0..2 {
                let a = pose.elbows[k];
                let arm = pose.hands[k] - a;
                let u = (p - a).dot(arm) / arm.length_squared().max(0.001);
                impulse += deflect(p - a - arm * u.clamp(0., 1.26), f, 0.087);
            }
        }
        let r = p.with_y(0.).length();
        desire -= outward * ease(RADIUS - 1.55, RADIUS, r) * 5.6;
        desire.y += 3. * (ease(0.85, 1.14, -p.y) - ease(2.72, 3.37, p.y));
        let flat = desire.with_y(0.).length().max(0.6);
        desire.y = desire.y.clamp(-0.55 * flat, 0.55 * flat);
        let show =
            join.max(f.visibility * (1. - ease(1.4, 4., s.startled)) * (1. - ease(5.5, 8.6, r)));
        Intent {
            direction: desire.normalize_or(f.heading),
            speed,
            alarm,
            show,
            // Widen the pressure shells before limiting the per-tick impulse.
            // A near pass should bend over several beats, not snap sideways.
            impulse: impulse.clamp_length_max(0.092),
        }
    }
}

pub(super) struct Intent {
    pub direction: Vec3,
    pub speed: f32,
    pub alarm: f32,
    pub show: f32,
    pub impulse: Vec3,
}

// Four overlapping pressure spheres cover the core, excluding the veils. Apply
// a non-bouncing normal impulse to each swimmer from the same time slice.
fn squeeze(f: &Fish, g: &Fish, fallback: Vec3) -> Vec3 {
    let body = f.length + g.length;
    let mut distance = 0.153 * body + 0.016;
    let mut axis = Vec3::ZERO;
    let points = [-0.298, -0.134, 0.03, 0.16];
    for u in points {
        let p = f.position + f.heading * (u * f.length);
        for v in points {
            let delta = g.position + g.heading * (v * g.length) - p;
            if delta.length_squared() < distance * distance {
                distance = delta.length();
                axis = delta.normalize_or(fallback);
            }
        }
    }
    let closing = axis.dot(f.velocity - g.velocity);
    let push = closing + ((0.133 * body + 0.012) - distance) * 22.;
    axis * push.max(0.) * (g.length / body)
}

fn deflect(delta: Vec3, f: &Fish, radius: f32) -> Vec3 {
    let clearance = radius + f.length * 0.36;
    if delta.length_squared() > clearance * clearance {
        return Vec3::ZERO;
    }
    let n = delta.normalize_or(Vec3::X);
    n * ((clearance - delta.length()) * 14. - n.dot(f.velocity)).max(0.)
}
