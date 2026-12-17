//! SplitMix64: kecil, deterministik, state dapat disimpan.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Rng { pub state: u64 }

impl Rng {
    pub fn new(seed: u64) -> Self { Rng { state: seed } }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Seragam pada [0, 1).
    pub fn f(&mut self) -> f64 { (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.f() }
    pub fn below(&mut self, n: usize) -> usize { if n == 0 { 0 } else { (self.next_u64() % n as u64) as usize } }
    pub fn chance(&mut self, p: f64) -> bool { self.f() < p }
}

impl crate::Json for Rng {
    fn to_json(&self) -> crate::Value { crate::Value::Str(self.state.to_string()) }
    fn from_json(v: &crate::Value) -> Result<Self, String> {
        String::from_json(v)?.parse().map(Rng::new).map_err(|_| "state RNG tidak valid".into())
    }
}
