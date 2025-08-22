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
    /// Crée une nouvelle partie avec un intervalle `[min, max]` inclusif.
    ///
    /// # Panics
    /// Panique si `min >= max`.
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

    /// Effectue une proposition et retourne le `Verdict`.
    pub fn guess(&mut self, x: u32) -> Verdict {
        self.attempts += 1;
        match x.cmp(&self.secret) {
            Ordering::Less => Verdict::TooSmall,
            Ordering::Greater => Verdict::TooBig,
            Ordering::Equal => Verdict::Equal,
        }
    }

    /// Nombre d'essais effectués.
    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    /// Bornes inclusives utilisées pour la partie.
    pub fn bounds(&self) -> (u32, u32) {
        (self.min, self.max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attempts_increment() {
        let mut g = Game::new(1, 2, Some(1));
        assert_eq!(g.attempts(), 0);
        let _ = g.guess(1);
        assert_eq!(g.attempts(), 1);
    }

    #[test]
    fn bounds_are_respected() {
        let g = Game::new(3, 7, Some(42));
        let (lo, hi) = g.bounds();
        assert_eq!(lo, 3);
        assert_eq!(hi, 7);
    }
}
