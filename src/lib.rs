use rand::{Rng, SeedableRng, rngs::StdRng};
use std::cmp::Ordering;

pub struct Game {
    secret: u32,
    min: u32,
    max: u32,
    attempts: u32,
}

pub enum Verdict {
    TooSmall,
    TooBig,
    Equal,
}

impl Game {
    pub fn new(min: u32, max: u32, seed: Option<u64>) -> Self {
        let mut rng = match seed {
            Some(s) => StdRng::seed_from_u64(s),
            None => StdRng::from_entropy(),
        };
        let secret = rng.gen_range(min..=max);
        Self {
            secret,
            min,
            max,
            attempts: 0,
        }
    }
    pub fn guess(&mut self, x: u32) -> Verdict {
        self.attempts += 1;
        match x.cmp(&self.secret) {
            Ordering::Less => Verdict::TooSmall,
            Ordering::Greater => Verdict::TooBig,
            Ordering::Equal => Verdict::Equal,
        }
    }
    pub fn attempts(&self) -> u32 {
        self.attempts
    }
    pub fn bounds(&self) -> (u32, u32) {
        (self.min, self.max)
    }
}
