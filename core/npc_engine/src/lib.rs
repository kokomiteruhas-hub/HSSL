//! NPC Engine: kepribadian, kebutuhan, emosi, memori, pengetahuan, pembelajaran, dan Utility AI.
//! Engine ini tidak mengenal Love/Moral/Event Engine: hasil mereka masuk sebagai angka pada kandidat aksi.
pub mod memory;
mod api;
pub use api::dispatch;
pub use memory::{Memory, Recall};
use hsl_shared::{clamp01, clamp11, record, NpcId, Result, Rng};
use std::collections::BTreeMap;

record!(pub struct Personality { pub openness: f64, pub conscientiousness: f64, pub extraversion: f64, pub agreeableness: f64, pub neuroticism: f64 });

impl Personality {
    pub fn random(rng: &mut Rng) -> Self {
        let mut t = || (rng.f() + rng.f()) / 2.0; // distribusi segitiga, pusat 0.5
        Personality { openness: t(), conscientiousness: t(), extraversion: t(), agreeableness: t(), neuroticism: t() }
    }
    pub fn get(&self, k: &str) -> f64 {
        match k {
            "openness" => self.openness, "conscientiousness" => self.conscientiousness,
            "extraversion" => self.extraversion, "agreeableness" => self.agreeableness,
            "neuroticism" => self.neuroticism, _ => 0.5,
        }
    }
}

record!(
/// Semua nilai adalah tingkat pemenuhan: 1 = terpenuhi, 0 = sangat kekurangan.
pub struct Needs { pub energy: f64, pub food: f64, pub social: f64, pub safety: f64, pub purpose: f64, pub fun: f64 });

impl Needs {
    pub fn get(&self, k: &str) -> f64 {
        match k { "energy" => self.energy, "food" => self.food, "social" => self.social, "safety" => self.safety, "purpose" => self.purpose, "fun" => self.fun, _ => 1.0 }
    }
    pub fn add(&mut self, k: &str, d: f64) {
        let slot = match k { "energy" => &mut self.energy, "food" => &mut self.food, "social" => &mut self.social, "safety" => &mut self.safety, "purpose" => &mut self.purpose, "fun" => &mut self.fun, _ => return };
        *slot = clamp01(*slot + d);
    }
}

record!(pub struct Emotions { pub joy: f64, pub sadness: f64, pub anger: f64, pub fear: f64, pub stress: f64 });

impl Emotions {
    pub fn get(&self, k: &str) -> f64 {
        match k { "joy" => self.joy, "sadness" => self.sadness, "anger" => self.anger, "fear" => self.fear, "stress" => self.stress, _ => 0.0 }
    }
    pub fn add(&mut self, k: &str, d: f64) {
        let slot = match k { "joy" => &mut self.joy, "sadness" => &mut self.sadness, "anger" => &mut self.anger, "fear" => &mut self.fear, "stress" => &mut self.stress, _ => return };
        *slot = clamp01(*slot + d);
    }
    pub fn mood(&self) -> f64 { clamp11(self.joy - (self.sadness + self.anger + self.fear + self.stress) / 2.5) }
}

record!(
/// Sesuatu yang diketahui NPC, selalu dengan asal-usul.
pub struct Fact {
    pub key: String,
    /// keluarga | persahabatan | romansa | ekonomi | pekerjaan | sosial | politik | norma
    pub domain: String,
    pub topic: String,
    pub about: Option<NpcId>,
    pub valence: f64,
    pub confidence: f64,
    /// experience | observation | told | read
    pub source: String,
    pub from: Option<NpcId>,
    pub tick: u64,
    /// id event/interaksi asal
    pub origin: String,
});

record!(pub struct Goal { pub kind: String, pub priority: f64, pub progress: f64 });

record!(pub struct Mind {
    pub id: NpcId,
    pub personality: Personality,
    pub needs: Needs,
    pub emotions: Emotions,
    pub memories: Vec<Memory>,
    pub next_memory_id: u64,
    pub semantic: BTreeMap<String, memory::Semantic>,
    pub social: BTreeMap<NpcId, memory::Impression>,
    pub knowledge: BTreeMap<String, Fact>,
    /// sikap terhadap topik (-1..1), terbentuk dari fakta yang diterima
    pub beliefs: BTreeMap<String, f64>,
    /// nilai aksi yang dipelajari dari hasil (-1..1)
    pub learned: BTreeMap<String, f64>,
    pub goals: Vec<Goal>,
    pub forgotten_total: u64,
});

impl Mind {
    pub fn new(id: NpcId, rng: &mut Rng) -> Self {
        let personality = Personality::random(rng);
        let mut r = || rng.range(0.55, 0.95);
        let needs = Needs { energy: r(), food: r(), social: r(), safety: r(), purpose: r(), fun: r() };
        let mut goals = vec![Goal { kind: "stability".into(), priority: 0.4 + 0.5 * personality.conscientiousness, progress: 0.0 }];
        goals.push(Goal { kind: "friendship".into(), priority: 0.3 + 0.4 * personality.extraversion, progress: 0.0 });
        if rng.chance(0.3 + 0.4 * personality.agreeableness) { goals.push(Goal { kind: "romance".into(), priority: rng.range(0.4, 0.9), progress: 0.0 }); }
        if personality.openness > 0.6 { goals.push(Goal { kind: "growth".into(), priority: personality.openness, progress: 0.0 }); }
        Mind { id, personality, needs, goals, emotions: Emotions { joy: 0.4, ..Default::default() }, ..Default::default() }
    }

    /// Perubahan pasif seiring waktu.
    pub fn tick(&mut self, hours: f64) {
        let p = self.personality.clone();
        let n = &mut self.needs;
        n.add("energy", -0.040 * hours);
        n.add("food", -0.055 * hours);
        n.add("social", -(0.022 + 0.006 * p.extraversion) * hours);
        n.add("fun", -(0.012 + 0.016 * p.openness) * hours);
        n.add("purpose", -(0.006 + 0.014 * p.conscientiousness) * hours);
        n.add("safety", 0.01 * hours); // rasa aman pulih sendiri
        // emosi meluruh; neurotisisme memperlambat pemulihan emosi negatif
        let slow = 0.02 + 0.05 * (1.0 - p.neuroticism);
        // sedih paling lama (urutan Verduyn & Lavrijsen 2015); besaran pengali adalah keputusan desain
        for (k, factor) in [("sadness", 0.6), ("anger", 1.5), ("fear", 1.5), ("stress", 1.0)] {
            self.emotions.add(k, -self.emotions.get(k) * (slow * factor * hours).min(1.0));
        }
        self.emotions.joy = clamp01(self.emotions.joy + (0.3 - self.emotions.joy) * (0.05 * hours).min(1.0));
        if self.needs.food < 0.2 || self.needs.energy < 0.15 { self.emotions.add("stress", 0.03 * hours); }
    }

    /// Terima informasi. Sumber "told"/"read" wajib menyebut pemberi informasi.
    pub fn learn_fact(&mut self, mut fact: Fact, trust_in_source: f64) -> Result<bool> {
        match fact.source.as_str() {
            "experience" | "observation" => {}
            "told" | "read" => {
                if fact.from.is_none() || fact.from == Some(self.id) { return Err("fakta dari orang lain harus punya pemberi yang valid".into()); }
                fact.confidence = clamp01(fact.confidence * (0.4 + 0.6 * trust_in_source));
            }
            s => return Err(format!("sumber pengetahuan tidak valid: {s}")),
        }
        if fact.origin.is_empty() { return Err("fakta tanpa asal (origin)".into()); }
        if self.knowledge.get(&fact.key).is_some_and(|old| old.confidence >= fact.confidence) { return Ok(false); }
        let pull = fact.confidence * (0.08 + 0.22 * self.personality.openness);
        let stance = self.beliefs.entry(fact.topic.clone()).or_insert(0.0);
        *stance = clamp11(*stance + (fact.valence - *stance) * pull);
        self.knowledge.insert(fact.key.clone(), fact);
        if self.knowledge.len() > 120 {
            // lupakan fakta paling lama
            if let Some(k) = self.knowledge.values().min_by_key(|f| (f.tick, f.key.clone())).map(|f| f.key.clone()) { self.knowledge.remove(&k); }
        }
        Ok(true)
    }

    /// Perubahan perilaku: nilai aksi bergerak menuju hasil yang dialami.
    pub fn learn(&mut self, action: &str, reward: f64) {
        let rate = 0.08 + 0.12 * self.personality.openness;
        let v = self.learned.entry(action.to_string()).or_insert(0.0);
        *v = clamp11(*v + rate * (clamp11(reward) - *v));
    }
}

record!(
/// Pilihan yang tersedia bagi NPC. Disusun oleh host dari hal yang dapat diamati NPC.
pub struct Candidate {
    pub action: String,
    pub target: Option<NpcId>,
    /// perkiraan pemenuhan kebutuhan
    pub gains: BTreeMap<String, f64>,
    /// bobot sifat Big Five (dikalikan deviasi dari 0.5)
    pub traits: BTreeMap<String, f64>,
    /// bobot emosi
    pub moods: BTreeMap<String, f64>,
    pub goal: String,
    /// perasaan terhadap target menurut host (mis. Love Engine), -1..1
    pub affinity: f64,
    /// evaluasi moral (mis. Moral Engine), -1..1
    pub moral: f64,
    pub base: f64,
});

record!(pub struct Scored { pub action: String, pub target: Option<NpcId>, pub total: f64, pub parts: BTreeMap<String, f64> });
record!(pub struct Decision { pub chosen: usize, pub ranked: Vec<Scored> });

/// Setengah lebar simpangan keadaan sesaat dari sifat (keputusan desain; simpangan baku ≈ 0,17 mengikuti skala Fleeson & Gallagher).
pub const STATE_SPREAD: f64 = 0.3;

/// Pandangan baca-saja atas satu kandidat. `Candidate` (kontrak JSON publik) mengimplementasikannya; host Rust yang peka-performa
/// dapat memakai tipe ringan tanpa alokasi (Tahap 8). Iterasi `gains/traits/moods` HARUS berurutan menurut kunci, seperti BTreeMap,
/// karena urutan penjumlahan memengaruhi bit hasil.
pub trait Cand {
    fn action(&self) -> &str;
    fn target(&self) -> Option<NpcId>;
    fn goal(&self) -> &str;
    fn gains(&self) -> impl Iterator<Item = (&str, f64)>;
    fn traits(&self) -> impl Iterator<Item = (&str, f64)>;
    fn moods(&self) -> impl Iterator<Item = (&str, f64)>;
    fn affinity(&self) -> f64;
    fn moral(&self) -> f64;
    fn base(&self) -> f64;
}

impl Cand for Candidate {
    fn action(&self) -> &str { &self.action }
    fn target(&self) -> Option<NpcId> { self.target }
    fn goal(&self) -> &str { &self.goal }
    fn gains(&self) -> impl Iterator<Item = (&str, f64)> { self.gains.iter().map(|(k, v)| (k.as_str(), *v)) }
    fn traits(&self) -> impl Iterator<Item = (&str, f64)> { self.traits.iter().map(|(k, v)| (k.as_str(), *v)) }
    fn moods(&self) -> impl Iterator<Item = (&str, f64)> { self.moods.iter().map(|(k, v)| (k.as_str(), *v)) }
    fn affinity(&self) -> f64 { self.affinity }
    fn moral(&self) -> f64 { self.moral }
    fn base(&self) -> f64 { self.base }
}

/// Utility AI. `ranked[0]` adalah pilihan; `chosen` adalah indeksnya pada daftar kandidat.
pub fn decide(mind: &Mind, tick: u64, candidates: &[Candidate], rng: &mut Rng) -> Result<Decision> { decide_with(mind, tick, candidates, rng) }

/// `decide` untuk sembarang tipe kandidat; hasilnya identik dengan `decide` bila isinya sama.
pub fn decide_with<C: Cand>(mind: &Mind, tick: u64, candidates: &[C], rng: &mut Rng) -> Result<Decision> {
    if candidates.is_empty() { return Err("tidak ada kandidat aksi".into()); }
    let conscience = 0.6 + 0.8 * mind.personality.conscientiousness + 0.4 * mind.personality.agreeableness;
    // Profil (Tahap 8): membangun BTreeMap<String,f64> untuk setiap kandidat lalu membuang semuanya kecuali 5 teratas menghabiskan
    // sekitar seperempat waktu simulasi. Komponen dihitung sebagai larik tetap berurutan abjad (urutan penjumlahan BTreeMap lama,
    // jadi total identik bit-demi-bit) dan peta `parts` hanya dibuat untuk yang masuk `ranked`.
    const NAMES: [&str; 10] = ["dasar", "emosi", "hubungan", "ingatan", "kebutuhan", "kepribadian", "moral", "pembelajaran", "tujuan", "variasi"];
    let mut scored: Vec<(usize, f64, [f64; 10])> = candidates.iter().enumerate().map(|(i, c)| {
        let need: f64 = c.gains().map(|(k, g)| {
            let lack = 1.0 - mind.needs.get(k);
            g * lack * lack * 3.0
        }).sum();
        // keadaan sesaat = sifat + simpangan yang berganti tiap 4 jam (variasi dalam-orang melebihi sebagian variasi antar-orang)
        let state = |k: &str| {
            let mut r = Rng::new(mind.id as u64 * 1_000_003 + tick / 4 * 7919 + k.len() as u64 * 104_729 + k.as_bytes()[0] as u64);
            (mind.personality.get(k) + r.range(-STATE_SPREAD, STATE_SPREAD)).clamp(0.0, 1.0)
        };
        let personality: f64 = c.traits().map(|(k, w)| w * (state(k) - 0.5)).sum();
        let emotion: f64 = c.moods().map(|(k, w)| w * mind.emotions.get(k)).sum();
        let goal: f64 = mind.goals.iter().filter(|g| g.kind == c.goal()).map(|g| 0.25 * g.priority).sum();
        let past = c.target().map_or(0.0, |t| memory::sentiment(mind, t, tick));
        let hostile = matches!(c.action(), "argue" | "insult" | "steal" | "breakup");
        let v = [
            c.base(), emotion, 0.45 * c.affinity(), if hostile { -past * 0.2 } else { past * 0.2 }, need, personality,
            c.moral() * conscience * if c.moral() < 0.0 { 1.0 } else { 0.25 }, 0.3 * mind.learned.get(c.action()).copied().unwrap_or(0.0), goal,
            rng.range(-0.18, 0.18),
        ];
        let total = v.iter().sum();
        (i, total, v)
    }).collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let chosen = scored[0].0;
    let ranked = scored.into_iter().take(5).map(|(i, total, v)| Scored {
        action: candidates[i].action().to_string(), target: candidates[i].target(), total,
        parts: NAMES.iter().zip(v).map(|(k, x)| (k.to_string(), x)).collect(),
    }).collect();
    Ok(Decision { chosen, ranked })
}

hsl_shared::export_engine!(hsl_npc_call, hsl_npc_free, dispatch);
