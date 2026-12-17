//! Love Engine: ikatan berarah (A→B tidak sama dengan B→A), multidimensi, dengan riwayat.
use hsl_shared::{clamp01, record, Json, NpcId, Result, Value};
use std::collections::{BTreeMap, VecDeque};

record!(
/// Watak pihak yang merasakan.
pub struct Temperament { pub extraversion: f64, pub agreeableness: f64, pub neuroticism: f64, pub openness: f64 });

record!(pub struct Change { pub tick: u64, pub cause: String, pub origin: String, pub deltas: BTreeMap<String, f64> });

record!(pub struct Bond {
    pub from: NpcId,
    pub to: NpcId,
    /// acquaintance | friend | family | partner | spouse | ex
    pub context: String,
    pub affection: f64,
    pub trust: f64,
    pub attraction: f64,
    pub attachment: f64,
    pub commitment: f64,
    pub jealousy: f64,
    pub resentment: f64,
    pub grief: f64,
    pub familiarity: f64,
    pub since: u64,
    pub history: VecDeque<Change>,
});

pub const HISTORY_LIMIT: usize = 16;
pub const DIMENSIONS: [&str; 9] = ["affection", "trust", "attraction", "attachment", "commitment", "jealousy", "resentment", "grief", "familiarity"];

impl Bond {
    pub fn new(from: NpcId, to: NpcId, context: &str, tick: u64) -> Self {
        let mut b = Bond { from, to, context: context.into(), since: tick, trust: 0.3, affection: 0.1, ..Default::default() };
        match context {
            "family" => { b.affection = 0.6; b.trust = 0.65; b.attachment = 0.7; b.commitment = 0.7; b.familiarity = 0.9; }
            "spouse" => { b.affection = 0.7; b.trust = 0.7; b.attraction = 0.65; b.attachment = 0.7; b.commitment = 0.85; b.familiarity = 0.9; }
            _ => {}
        }
        b
    }
    fn slot(&mut self, d: &str) -> Option<&mut f64> {
        Some(match d {
            "affection" => &mut self.affection, "trust" => &mut self.trust, "attraction" => &mut self.attraction,
            "attachment" => &mut self.attachment, "commitment" => &mut self.commitment, "jealousy" => &mut self.jealousy,
            "resentment" => &mut self.resentment, "grief" => &mut self.grief, "familiarity" => &mut self.familiarity,
            _ => return None,
        })
    }
    /// Sikap keseluruhan -1..1; hanya ringkasan, bukan pengganti dimensi.
    pub fn warmth(&self) -> f64 {
        (0.45 * self.affection + 0.3 * self.trust + 0.15 * self.attachment + 0.1 * self.attraction - 0.7 * self.resentment - 0.2 * self.jealousy).clamp(-1.0, 1.0)
    }
    /// Jenis cinta yang dominan.
    pub fn love_type(&self) -> &'static str {
        if self.grief > 0.3 { "berduka/patah hati" }
        else if self.context == "family" { "kasih keluarga" }
        else if self.resentment > 0.45 { "permusuhan" }
        else if self.attraction > 0.5 && self.affection > 0.4 { "cinta romantis" }
        else if self.affection > 0.4 && self.trust > 0.45 { "persahabatan" }
        else { "kenalan" }
    }

    /// Terapkan pengalaman. Perubahan bergantung watak penerima dan keadaan ikatan.
    pub fn apply(&mut self, stimulus: &str, intensity: f64, t: &Temperament, tick: u64, origin: &str) -> Result<()> {
        if origin.is_empty() { return Err("perubahan hubungan wajib punya asal".into()); }
        let i = clamp01(intensity);
        let warm = 0.6 + 0.8 * t.agreeableness;
        let hurt = 0.6 + 0.8 * t.neuroticism;
        let deltas: Vec<(&str, f64)> = match stimulus {
            "chat" => vec![("affection", 0.025 * warm), ("trust", 0.012), ("familiarity", 0.012)],
            "gossip" => vec![("familiarity", 0.01), ("affection", 0.012 * warm), ("trust", -0.008)],
            "help_received" => vec![("trust", 0.07 * warm), ("affection", 0.05 * warm), ("resentment", -0.05)],
            "help_given" => vec![("affection", 0.025 * warm), ("commitment", 0.02)],
            "gift_received" => vec![("affection", 0.06 * warm), ("resentment", -0.04)],
            "comfort_received" => vec![("attachment", 0.07), ("trust", 0.05), ("grief", -0.12), ("affection", 0.04)],
            "flirt_received" => if self.attraction > 0.25 { vec![("attraction", 0.05), ("affection", 0.04), ("familiarity", 0.008)] } else { vec![("trust", -0.02), ("familiarity", 0.02)] },
            "flirt_given" => vec![("attraction", 0.02), ("attachment", 0.02)],
            "date" => vec![("affection", 0.07), ("attraction", 0.05), ("attachment", 0.06), ("commitment", 0.05), ("familiarity", 0.02), ("jealousy", -0.04)],
            "partnered" => vec![("commitment", 0.3), ("attachment", 0.2), ("trust", 0.1)],
            "married" => vec![("commitment", 0.4), ("attachment", 0.2), ("trust", 0.15), ("affection", 0.1)],
            "rejected" => vec![("attraction", -0.12), ("grief", 0.3 * hurt * (0.3 + self.attraction)), ("resentment", 0.06 * hurt)],
            "breakup" => vec![("grief", (0.2 + 0.8 * self.attachment) * hurt), ("commitment", -self.commitment), ("trust", -0.2), ("resentment", 0.15 * hurt), ("attraction", -0.15)],
            "argue" => vec![("affection", -0.05 * hurt), ("trust", -0.035), ("resentment", 0.08 * hurt)],
            "insulted" => vec![("affection", -0.09 * hurt), ("trust", -0.07), ("resentment", 0.14 * hurt)],
            "betrayed" => vec![("trust", -0.35), ("affection", -0.15), ("resentment", 0.3 * hurt)],
            "rival_seen" => vec![("jealousy", (0.1 + 0.3 * self.attachment) * hurt), ("trust", -0.06 * hurt)],
            "apology_received" => vec![("resentment", -0.18 * warm), ("trust", 0.04 * warm)],
            "lost" => vec![("grief", 0.3 + 0.7 * self.attachment.max(self.affection))],
            other => return Err(format!("stimulus tidak dikenal: {other}")),
        };
        let mut applied = BTreeMap::new();
        for (dim, d) in deltas {
            let Some(v) = self.slot(dim) else { continue };
            let before = *v;
            // penambahan positif melambat saat mendekati batas
            let scaled = if d > 0.0 { d * i * (1.0 - 0.6 * before) } else { d * i };
            *v = clamp01(before + scaled);
            if *v != before { applied.insert(dim.to_string(), *v - before); }
        }
        // familiarity 0,5 kira-kira 50 percakapan penuh: pertemanan butuh waktu bersama
        if self.context == "acquaintance" && self.affection > 0.4 && self.trust > 0.42 && self.familiarity >= 0.5 { self.context = "friend".into(); }
        if self.context == "friend" && self.affection < 0.15 { self.context = "acquaintance".into(); }
        if !applied.is_empty() {
            self.history.push_back(Change { tick, cause: stimulus.into(), origin: origin.into(), deltas: applied });
            while self.history.len() > HISTORY_LIMIT { self.history.pop_front(); }
        }
        Ok(())
    }

    /// Pudar karena waktu: emosi sesaat mereda; ikatan tanpa kontak melemah (keluarga lebih tahan).
    pub fn decay(&mut self, days: f64) {
        self.decay_with(days, 0.5);
    }

    /// Seperti `decay`, dengan neurotisisme pemilik ikatan: duka pulih dengan laju berbeda tiap orang.
    pub fn decay_with(&mut self, days: f64, neuroticism: f64) {
        let keep = |v: f64, rate: f64| clamp01(v * (1.0 - (rate * days).min(1.0)));
        self.jealousy = keep(self.jealousy, 0.12);
        self.resentment = keep(self.resentment, 0.1);
        // sebagian kecil orang (neurotisisme tinggi) pulih sangat lambat; besaran keputusan desain
        self.grief = keep(self.grief, 0.003 + 0.06 * (1.0 - clamp01(neuroticism)).powi(2));
        if self.context != "family" && self.context != "spouse" {
            self.affection = keep(self.affection, 0.012 * (1.0 - self.attachment * 0.7));
            self.familiarity = keep(self.familiarity, 0.002);
        }
    }
}

/// API JSON stateless: `{"op":"apply","bond":…}`.
pub fn dispatch(req: &Value) -> Result<Value> {
    let op: String = req.req("op")?;
    if op == "new_bond" {
        let (from, to): (NpcId, NpcId) = (req.req("from")?, req.req("to")?);
        if from == to { return Err("ikatan ke diri sendiri tidak diizinkan".into()); }
        return Ok(Bond::new(from, to, &req.req::<String>("context")?, req.req("tick")?).to_json());
    }
    let mut bond: Bond = req.req("bond")?;
    match op.as_str() {
        "apply" => bond.apply(&req.req::<String>("stimulus")?, req.req("intensity")?, &req.req("temperament")?, req.req("tick")?, &req.req::<String>("origin")?)?,
        "decay" => match req.get("temperament") {
            Some(_) => bond.decay_with(req.req("days")?, req.req::<Temperament>("temperament")?.neuroticism),
            None => bond.decay(req.req("days")?),
        },
        "describe" => {}
        other => return Err(format!("op Love Engine tidak dikenal: {other}")),
    }
    Ok(Value::obj([("love_type", bond.love_type().to_string().to_json()), ("warmth", bond.warmth().to_json()), ("bond", bond.to_json())]))
}

hsl_shared::export_engine!(hsl_love_call, hsl_love_free, dispatch);
