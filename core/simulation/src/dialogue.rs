//! Penghubung Narrative & Dialogue Runtime (`hsl-dialogue`) dengan dunia simulasi.
//! Dunia menyediakan KONTEKS (keadaan NPC, hubungan, memori, pengetahuan, reputasi, waktu); teks, cerita, dan story flag milik game.
use crate::world::*;
use hsl_dialogue::{HistoryEntry, Library, Selection};
use hsl_shared::{Json, NpcId, Result, Value};

pub const DIALOGUE_LOG: usize = 2000;
/// Memori tentang lawan bicara yang dianggap "baru": 14 hari.
const RECENT_MEMORY_HOURS: u64 = 14 * 24;

fn num(x: f64) -> Value { Value::Num(x) }
fn obj(pairs: Vec<(&str, Value)>) -> Value { Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
fn strs(v: impl Iterator<Item = String>) -> Value { Value::Arr(v.map(Value::Str).collect()) }

impl World {
    fn part_of_day(hour: u64) -> &'static str { match hour { 5..=10 => "pagi", 11..=14 => "siang", 15..=17 => "sore", _ => "malam" } }

    /// Susun konteks dialog pembicara (NPC hidup) terhadap lawan bicara (NPC atau pemain). `flags` adalah story flag milik game.
    pub fn dialogue_context(&self, speaker: NpcId, listener: NpcId, flags: &Value) -> Result<Value> {
        let s = self.npcs.get(&speaker).filter(|n| n.alive).ok_or_else(|| format!("pembicara {speaker} bukan NPC yang hidup"))?;
        if !self.is_entity(listener) || listener == speaker { return Err(format!("lawan bicara {listener} tidak sah")); }
        if self.npcs.get(&listener).is_some_and(|n| !n.alive) { return Err(format!("lawan bicara {listener} sudah meninggal")); }
        let m = &s.mind;
        let bond = self.bonds.get(&bond_key(speaker, listener));
        let is_player = self.players.contains_key(&listener);
        let (l_age, l_gender) = match (self.npcs.get(&listener), self.players.get(&listener)) {
            (Some(n), _) => (n.age, n.gender.clone()), (_, Some(p)) => (p.age, p.gender.clone()), _ => (0, String::new()),
        };
        let rep = |persp: &str| -> Value { strs(self.reputation(listener, persp).map(|r| r.labels).unwrap_or_default().into_iter().map(|l| l.label)) };
        let warmth = bond.map_or(0.0, |b| b.warmth());
        let relationship = obj(vec![
            ("known", Value::Bool(bond.is_some())),
            ("context", Value::Str(bond.map_or("none".to_string(), |b| b.context.clone()))),
            ("affection", num(bond.map_or(0.0, |b| b.affection))), ("trust", num(bond.map_or(0.0, |b| b.trust))),
            ("attraction", num(bond.map_or(0.0, |b| b.attraction))), ("attachment", num(bond.map_or(0.0, |b| b.attachment))),
            ("commitment", num(bond.map_or(0.0, |b| b.commitment))), ("resentment", num(bond.map_or(0.0, |b| b.resentment))),
            ("jealousy", num(bond.map_or(0.0, |b| b.jealousy))), ("grief", num(bond.map_or(0.0, |b| b.grief))),
            ("familiarity", num(bond.map_or(0.0, |b| b.familiarity))), ("warmth", num(warmth)),
            ("love_type", Value::Str(bond.map_or("none", |b| b.love_type()).to_string())),
            ("kin", Value::Str(self.families.relation(speaker, listener).unwrap_or("none").to_string())),
            ("partner", Value::Bool(self.partner_of(speaker) == Some(listener))),
            ("standing", num(if is_player { self.standing(speaker, listener) } else { warmth })),
        ]);
        let recent: Vec<&hsl_npc::Memory> = m.memories.iter().filter(|x| x.about == Some(listener) && self.tick.saturating_sub(x.tick) <= RECENT_MEMORY_HOURS).collect();
        let memory = obj(vec![
            ("keys", strs(recent.iter().map(|x| x.kind.clone()))),
            ("valence", num(recent.iter().map(|x| x.valence * x.importance).sum::<f64>().clamp(-1.0, 1.0))),
            ("recent_count", Value::Int(recent.len() as i64)),
            ("latest", Value::Str(recent.iter().max_by_key(|x| x.tick).map_or(String::new(), |x| x.kind.clone()))),
        ]);
        let about: std::collections::BTreeMap<String, Value> = m.knowledge.values().filter(|f| f.about == Some(listener))
            .map(|f| (f.topic.clone(), obj(vec![("valence", num(f.valence)), ("confidence", num(f.confidence)), ("source", Value::Str(f.source.clone()))]))).collect();
        let knowledge = obj(vec![
            ("about_listener", Value::Obj(about)),
            ("beliefs", Value::Obj(m.beliefs.iter().map(|(k, v)| (k.clone(), num(*v))).collect())),
            ("known_facts", Value::Int(m.knowledge.len() as i64)),
        ]);
        let p = &m.personality;
        let v = &s.values;
        let speaker_v = obj(vec![
            ("id", speaker.to_json()), ("name", Value::Str(s.name.clone())), ("age", s.age.to_json()), ("gender", Value::Str(s.gender.clone())),
            ("activity", Value::Str(s.activity.clone())), ("location", Value::Str(s.location.clone())),
            ("health", num(s.health)), ("guilt", num(s.guilt)), ("money", Value::Int(self.money(speaker))), ("employed", Value::Bool(self.careers.jobs.contains_key(&speaker))),
            ("mood", num(m.emotions.mood())),
            ("emotion", obj(["joy", "sadness", "anger", "fear", "stress"].iter().map(|k| (*k, num(m.emotions.get(k)))).collect())),
            ("need", obj(["energy", "food", "social", "safety", "purpose", "fun"].iter().map(|k| (*k, num(m.needs.get(k)))).collect())),
            ("personality", obj(vec![("openness", num(p.openness)), ("conscientiousness", num(p.conscientiousness)), ("extraversion", num(p.extraversion)), ("agreeableness", num(p.agreeableness)), ("neuroticism", num(p.neuroticism))])),
            ("values", obj(vec![("empathy", num(v.empathy)), ("honesty", num(v.honesty)), ("fairness", num(v.fairness)), ("loyalty", num(v.loyalty)), ("responsibility", num(v.responsibility)), ("principle", num(v.principle))])),
        ]);
        let listener_v = obj(vec![
            ("id", listener.to_json()), ("name", Value::Str(self.name(listener).to_string())), ("is_player", Value::Bool(is_player)),
            ("age", l_age.to_json()), ("gender", Value::Str(l_gender)),
            ("reputation", obj(vec![("society", rep("society")), ("speaker", rep(&format!("npc:{speaker}")))])),
        ]);
        let hour = self.hour();
        Ok(obj(vec![
            ("speaker", speaker_v), ("listener", listener_v), ("relationship", relationship), ("memory", memory), ("knowledge", knowledge),
            ("time", obj(vec![("hour", Value::Int(hour as i64)), ("day", Value::Int(self.day() as i64)), ("part", Value::Str(Self::part_of_day(hour).into())), ("tick", Value::Int(self.tick as i64))])),
            ("world", obj(vec![
                ("rainfall", num(self.weather.rainfall)),
                ("head", self.politics.head.map_or(Value::Null, |h| Value::Str(self.name(h).to_string()))),
                ("tax_rate", num(self.politics.policy.tax_rate)),
            ])),
            ("flags", if matches!(flags, Value::Obj(_)) { flags.clone() } else { Value::Obj(Default::default()) }),
        ]))
    }

    fn dialogue_seed(&self, speaker: NpcId, listener: NpcId) -> u64 {
        self.config.seed ^ self.tick.wrapping_mul(0x9E37_79B1) ^ (speaker as u64) << 40 ^ (listener as u64) << 8 ^ self.dialogue_log.len() as u64
    }

    fn speaker_history(&self, speaker: NpcId) -> Vec<HistoryEntry> {
        self.dialogue_log.iter().filter(|h| h.speaker == speaker).cloned().collect()
    }

    fn record_dialogue(&mut self, e: HistoryEntry) {
        self.dialogue_log.push_back(e);
        while self.dialogue_log.len() > DIALOGUE_LOG { self.dialogue_log.pop_front(); }
    }

    /// Pilih ucapan; `record` menyimpannya ke riwayat (anti-pengulangan). Tanpa record dunia tidak berubah (pengujian/pratinjau).
    pub fn dialogue_say(&mut self, lib: &Library, speaker: NpcId, listener: NpcId, topic: Option<&str>, flags: &Value, record: bool) -> Result<Selection> {
        let ctx = self.dialogue_context(speaker, listener, flags)?;
        let history = self.speaker_history(speaker);
        let sel = hsl_dialogue::select(lib, topic, &ctx, &history, speaker, listener, self.tick, self.dialogue_seed(speaker, listener));
        if record {
            if let Some(l) = &sel.line { self.record_dialogue(HistoryEntry { tick: self.tick, speaker, listener, library: lib.id.clone(), line: l.id.clone(), topic: l.topic.clone(), choice: String::new() }); }
        }
        Ok(sel)
    }

    /// Ikuti pilihan pada baris `line`; pilihan dan baris berikutnya dicatat.
    pub fn dialogue_choose(&mut self, lib: &Library, speaker: NpcId, listener: NpcId, line: &str, choice: &str, flags: &Value, record: bool) -> Result<Selection> {
        let ctx = self.dialogue_context(speaker, listener, flags)?;
        let sel = hsl_dialogue::advance(lib, line, choice, &ctx)?;
        if record {
            let topic = lib.line(line).map(|l| l.topic.clone()).unwrap_or_default();
            self.record_dialogue(HistoryEntry { tick: self.tick, speaker: listener, listener: speaker, library: lib.id.clone(), line: line.into(), topic: topic.clone(), choice: choice.into() });
            if let Some(l) = &sel.line { self.record_dialogue(HistoryEntry { tick: self.tick, speaker, listener, library: lib.id.clone(), line: l.id.clone(), topic: l.topic.clone(), choice: String::new() }); }
        }
        Ok(sel)
    }
}
