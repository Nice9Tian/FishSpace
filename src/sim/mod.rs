//! CPU simulation in SI units. Outputs are immutable between ticks: a camera,
//! the disk and the panorama all see exactly the same poses and daylight.

mod input;
mod school;
mod swimmer;
pub(crate) mod wake;
use wake::Wake;

pub use input::{Current, Performance, Pose, PoseSource, Response};
pub use swimmer::{Fish, Joint, LINKS};

use glam::Vec3;
use input::Listener;
use school::{Grid, Intent};

pub const HZ: u32 = 120;
pub const DT: f32 = 1. / HZ as f32;
pub const RADIUS: f32 = 9.6;
const PELAGIC: usize = 16;
const FISH_PER_FAMILY: usize = 16;
pub const POPULATION: usize = (PELAGIC + 2) * FISH_PER_FAMILY;

fn response(tau: f32) -> f32 {
    1. - (-DT / tau).exp()
}

pub(crate) fn ease(lo: f32, hi: f32, t: f32) -> f32 {
    let v = ((t - lo) / (hi - lo)).clamp(0., 1.);
    v * v * (3. - 2. * v)
}

pub(crate) fn noise(mut seed: u32) -> impl FnMut() -> f32 {
    move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / 16_777_216.
    }
}

pub struct World {
    tick: u64,
    listener: Listener,
    grid: Grid,
    intents: Vec<Intent>,
    fish: Vec<Fish>,
    pub(crate) steps: wake::Steps,
    pub(crate) wakes: Vec<Wake>,
}

impl Default for World {
    fn default() -> Self {
        let mut random = noise(91358);
        Self {
            tick: 0,
            steps: wake::Steps::default(),
            wakes: vec![Wake::default(); POPULATION + 1],
            listener: Listener::default(),
            grid: Grid::new(),
            intents: Vec::with_capacity(POPULATION),
            fish: (0..POPULATION).map(|i| Fish::new(i, &mut random)).collect(),
        }
    }
}

impl World {
    pub fn time(&self) -> f64 {
        self.tick as f64 / HZ as f64
    }
    pub fn response(&self) -> &Response {
        &self.listener.state
    }
    pub fn fish(&self) -> &[Fish] {
        &self.fish
    }

    /// Advance to the nearest fixed tick, never stepping backwards or using wall time.
    pub fn advance(&mut self, seconds: f64, source: &mut impl PoseSource) {
        if !seconds.is_finite() {
            return;
        }
        if self.tick == 0 && self.listener.state.pose.is_none() {
            self.listener.state.pose = source.sample(0.).filter(Pose::valid);
        }
        while self.tick < (seconds * HZ as f64).round() as u64 {
            self.step(source.sample((self.tick + 1) as f64 / HZ as f64));
        }
    }

    pub fn step(&mut self, sample: Option<Pose>) {
        self.tick += 1;
        self.listener.tick(sample);
        self.steps.update(&self.listener.state);
        self.grid.rebuild(&self.fish);
        self.intents.clear();
        let t = self.time() as f32;
        for i in 0..self.fish.len() {
            self.intents
                .push(self.grid.steer(i, &self.fish, self.response(), t));
        }
        for (f, goal) in self.fish.iter_mut().zip(&self.intents) {
            f.visibility += response(0.67) * (goal.show - f.visibility);
            f.velocity += goal.impulse;
            f.swim(goal.direction, goal.speed, t, goal.alarm);
            let r = f.position.with_y(0.);
            if r.length_squared() > RADIUS * RADIUS {
                let n = r.normalize_or(Vec3::X);
                f.position += n * (RADIUS - r.length());
                f.velocity -= n * f.velocity.dot(n).max(0.);
            }
            let y = f.position.y.clamp(-1.16, 3.42);
            if y != f.position.y {
                f.position.y = y;
                f.velocity.y = 0.;
            }
        }
        if self.tick.is_multiple_of(wake::STRIDE) {
            self.wakes[0].hand(&self.listener.state);
            for (trace, f) in self.wakes[1..].iter_mut().zip(&self.fish) {
                trace.tail(f);
            }
        }
    }
}
