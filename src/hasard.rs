//! Tirages au hasard (xorshift64*, sans dépendance). `PECHERIE_GRAINE=n` fixe la graine (tests).

use bevy::prelude::*;

#[derive(Resource)]
pub struct Hasard(u64);

impl Default for Hasard {
    fn default() -> Self {
        let graine = std::env::var("PECHERIE_GRAINE").ok().and_then(|g| g.parse().ok()).unwrap_or_else(|| {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1)
        });
        Self(graine | 1)
    }
}

impl Hasard {
    fn suivant(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Entre 0 et 1 (1 exclu).
    pub fn f(&mut self) -> f32 {
        (self.suivant() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn entre(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }

    /// Un indice tiré selon les poids donnés.
    pub fn pondere(&mut self, poids: &[f32]) -> usize {
        let total: f32 = poids.iter().sum();
        let mut x = self.f() * total;
        for (i, p) in poids.iter().enumerate() {
            if x < *p {
                return i;
            }
            x -= p;
        }
        poids.len() - 1
    }
}
