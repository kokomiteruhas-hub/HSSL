//! Reputasi: pandangan orang lain terhadap seseorang (NPC atau pemain), diturunkan dari pengetahuan nyata mereka.
//!
//! Tidak ada angka reputasi yang disimpan terpisah. Setiap label membawa **bukti** (fakta yang diketahui pemegangnya),
//! **sumber** (pengalaman, kesaksian, cerita dari siapa) dan **perspektif** (satu NPC, satu kelompok, atau masyarakat).
//! Karena diturunkan, reputasi tidak bisa menyimpang dari pengetahuan, dan NPC yang tidak tahu tidak punya pendapat.
use crate::world::*;
use hsl_shared::{record, NpcId, Result};
use std::collections::BTreeSet;

record!(pub struct Evidence {
    pub holder: NpcId, pub fact_key: String, pub topic: String,
    /// experience | observation | told | read
    pub source: String, pub from: Option<NpcId>, pub tick: u64, pub origin: String, pub valence: f64, pub confidence: f64,
});
record!(pub struct Label { pub label: String, pub score: f64, pub holders: u32, pub evidence: Vec<Evidence> });
record!(pub struct Reputation { pub subject: NpcId, pub perspective: String, pub labels: Vec<Label> });

/// (label, topik, tanda valence, ambang pemegang berbeda). Label dengan ambang > 1 menuntut banyak pihak sepakat.
const RULES: [(&str, &str, f64, usize); 7] = [
    ("Thief", "pencurian", -1.0, 1),
    ("Criminal", "pencurian", -1.0, 3),
    ("Aggressive", "pertengkaran", -1.0, 1),
    ("Dangerous", "pertengkaran", -1.0, 3),
    ("Helpful", "tolong-menolong", 1.0, 1),
    ("Hero", "tolong-menolong", 1.0, 3),
    ("Generous", "kedermawanan", 1.0, 1),
];
/// Bukti dengan keyakinan di bawah ini tidak dihitung.
const MIN_CONFIDENCE: f64 = 0.3;

impl World {
    /// NPC yang memegang bukti negatif / positif tentang `subject` (dipakai event dan hitungan notoriety).
    pub(crate) fn holders_by_sign(&self, subject: NpcId) -> (Vec<NpcId>, Vec<NpcId>) {
        let (mut neg, mut pos) = (vec![], vec![]);
        for (&h, n) in self.npcs.iter().filter(|(&h, _)| h != subject) {
            let facts = || n.mind.knowledge.values().filter(|f| f.about == Some(subject) && f.confidence >= MIN_CONFIDENCE);
            if facts().any(|f| RULES.iter().any(|(_, t, sign, _)| *t == f.topic && f.valence * sign > 0.0 && *sign < 0.0)) { neg.push(h); }
            if facts().any(|f| RULES.iter().any(|(_, t, sign, _)| *t == f.topic && f.valence * sign > 0.0 && *sign > 0.0)) { pos.push(h); }
        }
        (neg, pos)
    }

    /// `perspective`: "society" | "npc:ID" | "group:ID".
    pub fn reputation(&self, subject: NpcId, perspective: &str) -> Result<Reputation> {
        if !self.is_entity(subject) { return Err(format!("{subject} tidak terdaftar")); }
        let holders: BTreeSet<NpcId> = match perspective.split_once(':') {
            None if perspective == "society" => self.npcs.keys().copied().collect(),
            Some(("npc", id)) => {
                let id: NpcId = id.parse().map_err(|_| "id NPC tidak valid")?;
                if !self.npcs.contains_key(&id) { return Err(format!("NPC {id} tidak terdaftar")); }
                BTreeSet::from([id])
            }
            Some(("group", id)) => {
                let g = self.groups.groups.values().find(|g| g.id.to_string() == id).ok_or_else(|| format!("kelompok {id} tidak ada"))?;
                g.members.iter().copied().collect()
            }
            _ => return Err("perspektif: society | npc:ID | group:ID".into()),
        };
        let mut labels = Vec::new();
        for (label, topic, sign, min_holders) in RULES {
            let mut evidence = Vec::new();
            for &h in holders.iter().filter(|&&h| h != subject) {
                let Some(n) = self.npcs.get(&h) else { continue };
                for f in n.mind.knowledge.values().filter(|f| f.about == Some(subject) && f.topic == topic && f.valence * sign > 0.0 && f.confidence >= MIN_CONFIDENCE) {
                    evidence.push(Evidence { holder: h, fact_key: f.key.clone(), topic: f.topic.clone(), source: f.source.clone(), from: f.from, tick: f.tick, origin: f.origin.clone(), valence: f.valence, confidence: f.confidence });
                }
            }
            let distinct = evidence.iter().map(|e| e.holder).collect::<BTreeSet<_>>().len();
            if evidence.is_empty() || distinct < min_holders { continue; }
            let score = evidence.iter().map(|e| e.confidence * e.valence.abs()).sum();
            labels.push(Label { label: label.into(), score, holders: distinct as u32, evidence });
        }
        labels.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.label.cmp(&b.label)));
        Ok(Reputation { subject, perspective: perspective.into(), labels })
    }
}
