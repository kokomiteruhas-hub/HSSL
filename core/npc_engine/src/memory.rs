//! Memori episodik, semantik, dan sosial: penguatan, pelupaan, pengambilan, konsolidasi.
//! Kurva pelupaan hukum-pangkat: retensi = S*H / (H + usia sejak akses terakhir).
use crate::Mind;
use hsl_shared::{clamp01, clamp11, record, NpcId};
use std::collections::BTreeMap;

record!(pub struct Memory {
    pub id: u64,
    pub tick: u64,
    /// jenis pengalaman, mis. "chat", "insult_received"
    pub kind: String,
    pub about: Option<NpcId>,
    pub valence: f64,
    pub importance: f64,
    pub rehearsals: u32,
    pub last_access: u64,
    /// id interaksi/event penyebab
    pub origin: String,
});
record!(pub struct Semantic { pub value: f64, pub count: u32, pub updated: u64 });
record!(pub struct Impression { pub impression: f64, pub interactions: u32, pub last_tick: u64 });
record!(pub struct Recall { pub id: u64, pub score: f64, pub kind: String, pub about: Option<NpcId>, pub valence: f64 });

pub const FORGET_BELOW: f64 = 0.08;
const CAPACITY: usize = 90;

/// Kekuatan memori saat ini (0..1).
pub fn retention(m: &Memory, tick: u64) -> f64 {
    let half = 12.0 * (1.0 + 10.0 * m.importance * m.importance) * (1.0 + 1.5 * m.rehearsals as f64);
    let age = tick.saturating_sub(m.last_access) as f64;
    // hiperbolik dalam akar waktu: salah satu dari empat bentuk yang cocok data (Rubin & Wenzel 1996)
    (0.3 + 0.7 * m.importance) / (1.0 + (age / half).sqrt())
}

pub fn remember(mind: &mut Mind, tick: u64, kind: &str, about: Option<NpcId>, valence: f64, intensity: f64, origin: &str) -> u64 {
    let n = mind.personality.neuroticism;
    let valence = clamp11(valence);
    // pengalaman buruk terasa lebih penting bagi yang neurotik
    let importance = clamp01(intensity * if valence < 0.0 { 1.0 + 0.4 * n } else { 1.0 });
    // pengalaman serupa yang baru saja terjadi menguatkan, bukan menduplikasi
    if let Some(m) = mind.memories.iter_mut().rev().find(|m| m.kind == kind && m.about == about && tick.saturating_sub(m.tick) <= 6) {
        m.rehearsals += 1;
        m.last_access = tick;
        m.importance = m.importance.max(importance);
        m.valence = (m.valence + valence) / 2.0;
        m.origin = origin.to_string();
        let id = m.id;
        note_social(mind, tick, about, valence);
        return id;
    }
    mind.next_memory_id += 1;
    let id = mind.next_memory_id;
    mind.memories.push(Memory { id, tick, kind: kind.into(), about, valence, importance, rehearsals: 0, last_access: tick, origin: origin.into() });
    note_social(mind, tick, about, valence);
    if mind.memories.len() > CAPACITY {
        let weakest = mind.memories.iter().enumerate()
            .min_by(|a, b| retention(a.1, tick).total_cmp(&retention(b.1, tick))).map(|x| x.0);
        if let Some(i) = weakest { let m = mind.memories.remove(i); absorb(mind, &m, tick); mind.forgotten_total += 1; }
    }
    id
}

fn note_social(mind: &mut Mind, tick: u64, about: Option<NpcId>, valence: f64) {
    let Some(other) = about.filter(|&o| o != mind.id) else { return };
    let e = mind.social.entry(other).or_default();
    e.impression = clamp11(e.impression + (valence - e.impression) * 0.15);
    e.interactions += 1;
    e.last_tick = tick;
}

/// Gabungkan jejak episode ke pengetahuan semantik.
fn absorb(mind: &mut Mind, m: &Memory, tick: u64) {
    let key = match m.about { Some(o) => format!("{}:{o}", m.kind), None => m.kind.clone() };
    let s = mind.semantic.entry(key).or_default();
    s.value = clamp11(s.value + (m.valence - s.value) / (s.count as f64 + 1.0));
    s.count += 1;
    s.updated = tick;
}

/// Ambil memori paling relevan. Mengingat kembali menguatkan memori (retrieval practice).
pub fn retrieve(mind: &mut Mind, tick: u64, about: Option<NpcId>, kind: Option<&str>, k: usize) -> Vec<Recall> {
    let mut hits: Vec<(f64, usize)> = mind.memories.iter().enumerate()
        .filter(|(_, m)| about.is_none_or(|a| m.about == Some(a)) && kind.is_none_or(|x| m.kind == x))
        .map(|(i, m)| (retention(m, tick) * (0.5 + m.valence.abs()), i))
        .collect();
    hits.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    hits.truncate(k);
    hits.into_iter().map(|(score, i)| {
        let m = &mut mind.memories[i];
        if tick > m.last_access + 6 { m.rehearsals += 1; m.last_access = tick; }
        Recall { id: m.id, score, kind: m.kind.clone(), about: m.about, valence: m.valence }
    }).collect()
}

/// Perasaan agregat terhadap seseorang dari episode yang masih diingat + kesan sosial.
pub fn sentiment(mind: &Mind, other: NpcId, tick: u64) -> f64 {
    let (mut sum, mut w) = (0.0, 0.0);
    for m in mind.memories.iter().filter(|m| m.about == Some(other)) {
        let r = retention(m, tick);
        sum += m.valence * r;
        w += r;
    }
    let episodic = if w > 0.0 { sum / (w + 0.3) } else { 0.0 };
    clamp11(0.6 * episodic + 0.4 * mind.social.get(&other).map_or(0.0, |s| s.impression))
}

record!(pub struct Consolidation { pub forgotten: u64, pub consolidated: u64, pub kept: u64 });

/// Dijalankan saat tidur/harian: lupakan yang lemah, jadikan pola berulang sebagai pengetahuan semantik.
pub fn consolidate(mind: &mut Mind, tick: u64) -> Consolidation {
    let mut out = Consolidation::default();
    let mut groups: BTreeMap<(String, Option<NpcId>), u32> = BTreeMap::new();
    for m in &mind.memories { *groups.entry((m.kind.clone(), m.about)).or_default() += 1; }
    let old = std::mem::take(&mut mind.memories);
    for m in old {
        let weak = retention(&m, tick) < FORGET_BELOW;
        let routine = groups[&(m.kind.clone(), m.about)] >= 4 && m.importance < 0.5 && tick.saturating_sub(m.tick) > 72;
        if weak || routine {
            absorb(mind, &m, tick);
            if weak { out.forgotten += 1; } else { out.consolidated += 1; }
        } else {
            mind.memories.push(m);
        }
    }
    mind.forgotten_total += out.forgotten;
    out.kept = mind.memories.len() as u64;
    out
}
