//! Pemain sebagai entitas kelas satu.
//!
//! Pemain bukan NPC: tidak punya `Mind`, tidak memakai `decide()`, dan tidak digerakkan simulasi.
//! Game yang memberi lokasi dan memilih tindakan. Yang disimulasikan di sini adalah **respons NPC**:
//! tiap NPC menilai pemain dari ikatannya, kepribadiannya, emosinya, dan apa yang ia ketahui tentang pemain.
//! NPC bebas menerima, menolak, atau bersikap netral; tidak ada hubungan otomatis.
//! Pengetahuan tentang pemain hanya lahir dari pengalaman langsung, kesaksian di lokasi yang sama, atau cerita
//! (pemain atau NPC lain), dan setiap catatan membawa asal "player:N".
use crate::actions::{cand, Ctx};
use crate::integrity::DOMAINS;
use crate::world::*;
use hsl_economy as eco;
use hsl_love::Bond;
use hsl_moral::{Act, Situation, Values};
use hsl_npc::Fact;
use hsl_shared::{clamp01, Json, NpcId, Result, Rng, Value};
use std::collections::BTreeSet;

pub const ACTIONS: [&str; 12] = ["chat", "gift", "help", "comfort", "insult", "steal", "flirt", "date", "tell", "propose", "marry", "breakup"];
const APPROACH_COOLDOWN: u64 = 12;
const APPROACH_EXPIRY: u64 = 12;
const APPROACH_LOG: usize = 500;
const LOG_LIMIT: usize = 2000;

/// Isi kabar yang disampaikan pemain (`tell`).
pub struct Told { pub domain: String, pub topic: String, pub about: Option<NpcId>, pub valence: f64, pub confidence: f64 }

fn neutral() -> Values { Values { empathy: 0.5, honesty: 0.5, fairness: 0.5, loyalty: 0.5, responsibility: 0.5, principle: 0.5 } }

impl World {
    pub fn create_player(&mut self, name: &str, age: u32, gender: &str, attracted_to: &str, location: &str, money: i64, kin: &[(NpcId, String)]) -> Result<NpcId> {
        if name.trim().is_empty() || name.len() > 40 { return Err("nama pemain 1-40 karakter".into()); }
        if !(14..=100).contains(&age) { return Err("usia pemain 14-100".into()); }
        if !["L", "P"].contains(&gender) || !["L", "P", "LP"].contains(&attracted_to) { return Err("gender L|P, attracted_to L|P|LP".into()); }
        if !(0..=100_000).contains(&money) { return Err("uang awal 0-100000".into()); }
        Self::check_location(location)?;
        // latar belakang keluarga diperiksa lebih dulu agar pembuatan gagal tanpa efek samping
        let mut seen = BTreeSet::new();
        let mut parents = 0;
        for (npc, rel) in kin {
            let n = self.npcs.get(npc).ok_or_else(|| format!("kerabat: NPC {npc} tidak terdaftar"))?;
            if !n.alive || !seen.insert(*npc) { return Err(format!("kerabat: NPC {npc} sudah meninggal atau terdaftar dua kali")); }
            let ok = match rel.as_str() {
                "parent" => { parents += 1; n.age >= age + 15 && parents <= 2 }
                "child" => n.age + 15 <= age,
                "sibling" => n.age.abs_diff(age) <= 25,
                _ => return Err("relasi kerabat: parent | child | sibling (NPC adalah ... pemain)".into()),
            };
            if !ok { return Err(format!("kerabat: usia NPC {npc} ({}) tidak masuk akal sebagai {rel} pemain usia {age}", n.age)); }
        }
        let id = self.players.keys().next_back().map_or(PLAYER_BASE + 1, |k| k + 1);
        self.players.insert(id, Player { id, name: name.into(), age, gender: gender.into(), attracted_to: attracted_to.into(), location: location.into(), created: self.tick });
        self.economy.mint(&eco::npc(id), money);
        let registry: BTreeSet<NpcId> = self.npcs.keys().chain(self.players.keys()).copied().collect();
        for (npc, rel) in kin {
            let (a, b, link) = match rel.as_str() { "parent" => (*npc, id, "parent"), "child" => (id, *npc, "parent"), _ => (*npc, id, "sibling") };
            self.families.link(&registry, a, b, link)?;
            let mut rng = Rng::new(self.config.seed ^ 0xFA11 ^ ((*npc as u64) << 32 | id as u64));
            let mut bond = Bond::new(*npc, id, "family", self.tick);
            for v in [&mut bond.affection, &mut bond.trust] { *v = clamp01(*v + rng.range(-0.25, 0.2)); }
            self.bonds.insert(bond_key(*npc, id), bond);
            let fact = Fact { key: format!("keluarga:{id}"), domain: "keluarga".into(), topic: "keluarga".into(), about: Some(id), valence: 0.5, confidence: 1.0, source: "experience".into(), from: None, tick: self.tick, origin: "init".into() };
            let _ = self.npcs.get_mut(npc).unwrap().mind.learn_fact(fact, 1.0);
        }
        Ok(id)
    }

    /// NPC yang menjadi pasangan atau suami/istri pemain.
    pub fn player_partner(&self, pid: NpcId) -> Option<NpcId> {
        self.bonds.values().find(|b| b.to == pid && (b.context == "partner" || b.context == "spouse")).map(|b| b.from)
    }

    fn check_location(l: &str) -> Result<()> {
        if l.is_empty() || l.len() > 40 { Err("lokasi 1-40 karakter".into()) } else { Ok(()) }
    }

    /// Game memindahkan pemain; HSS tidak memutuskan di mana pemain berada.
    pub fn move_player(&mut self, id: NpcId, location: &str) -> Result<()> {
        Self::check_location(location)?;
        self.players.get_mut(&id).ok_or_else(|| format!("pemain {id} tidak terdaftar"))?.location = location.into();
        Ok(())
    }

    /// Kesan NPC terhadap pemain; makin tinggi makin terbuka. Tidak ada nilai otomatis: bergantung ikatan dan pengetahuan.
    pub fn standing(&self, npc: NpcId, player: NpcId) -> f64 {
        let n = &self.npcs[&npc];
        let first_impression = Rng::new(self.config.seed ^ 0x51ED ^ ((npc as u64) << 32 | player as u64)).f();
        let warmth = self.bonds.get(&bond_key(npc, player)).map_or(0.0, Bond::warmth);
        let known: f64 = n.mind.knowledge.values().filter(|f| f.about == Some(player)).map(|f| f.valence * f.confidence).sum::<f64>().clamp(-1.5, 1.5);
        0.8 * warmth + 0.4 * (first_impression - 0.5) + 0.3 * (n.mind.personality.agreeableness - 0.5) + 0.3 * known
            - 0.4 * n.mind.emotions.anger - 0.15 * n.mind.emotions.stress
    }

    pub fn player_act(&mut self, pid: NpcId, action: &str, target: NpcId, value: i64, told: Option<Told>) -> Result<PlayerAction> {
        let player = self.players.get(&pid).ok_or_else(|| format!("pemain {pid} tidak terdaftar"))?.clone();
        if !ACTIONS.contains(&action) { return Err(format!("tindakan tidak dikenal: {action} (pilihan: {})", ACTIONS.join(", "))); }
        let t = self.npcs.get(&target).ok_or_else(|| format!("NPC {target} tidak terdaftar"))?;
        if !t.alive { return Err(format!("NPC {target} sudah meninggal")); }
        if t.location != player.location { return Err(format!("{} berada di {}, pemain di {}: interaksi hanya dengan yang hadir", t.name, t.location, player.location)); }
        if t.activity == "sleep" { return Err(format!("{} sedang tidur", t.name)); }
        if !(1..=200).contains(&value) { return Err("value 1-200".into()); }
        if (action == "tell") != told.is_some() { return Err("tindakan 'tell' wajib membawa isi kabar, tindakan lain tidak boleh".into()); }
        if matches!(action, "gift" | "help") && self.money(pid) < value { return Err(format!("uang pemain {} kurang dari {value}", self.money(pid))); }

        self.next_player_action += 1;
        let id = self.next_player_action;
        // saksi: yang hadir, terjaga, bukan target; kabar disampaikan empat mata tanpa saksi
        let witnesses: Vec<NpcId> = if action == "tell" { vec![] } else {
            self.npcs.values().filter(|n| n.alive && n.location == player.location && n.id != target && n.activity != "sleep").map(|n| n.id).take(3).collect()
        };
        let mut ctx = Ctx { actor: pid, decision: 0, changes: vec![], witnesses, origin: Some(format!("player:{id}")) };
        let noise = self.rng.range(-0.08, 0.08);
        let r = self.standing(target, pid) + noise;
        let (response, reason, act) = self.resolve(&mut ctx, &player, action, target, value, r, told);

        let moral = act.map(|a| {
            let s = Situation { need: 0.0, provocation: 0.0, closeness: 0.0, witnesses: ctx.witnesses.len() as u32 };
            hsl_moral::evaluate(&neutral(), &a, &self.config.norms, &s)
        });
        let record = PlayerAction { id, tick: self.tick, player: pid, action: action.into(), target, location: player.location.clone(), response: response.into(), reason, witnesses: ctx.witnesses.clone(), moral, changes: ctx.changes };
        let text = format!("{} → {} {} [{}]", player.name, action, self.name(target), record.response);
        self.log(&format!("player_{action}"), Some(pid), Some(target), Source { kind: "player".into(), id }, text);
        self.player_log.push_back(record.clone());
        while self.player_log.len() > LOG_LIMIT { self.player_log.pop_front(); }
        Ok(record)
    }

    /// Respons NPC dan akibatnya. Mengembalikan (respons, alasan, nilai moral tindakan bila dinilai).
    fn resolve(&mut self, ctx: &mut Ctx, p: &Player, action: &str, t: NpcId, value: i64, r: f64, told: Option<Told>) -> (&'static str, String, Option<Act>) {
        let pid = p.id;
        let act = |name: &str, harm: f64, deception: f64, unfairness: f64, betrayal: f64, care: f64| Act { name: name.into(), harm, deception, unfairness, betrayal, care, neglect: 0.0 };
        let bond = self.bonds.get(&bond_key(t, pid)).cloned();
        let tone = |r: f64, accept: f64, reject: f64| if r > accept { "accepted" } else if r < reject { "rejected" } else { "neutral" };
        let why = |resp: &str| format!("kesan {r:+.2} → {resp}");
        match action {
            "chat" => {
                let resp = tone(r, 0.0, -0.2);
                if resp == "accepted" {
                    self.feel_bond(ctx, t, pid, "chat", 1.0);
                    self.need(t, "social", 0.08);
                    self.remember(ctx, t, "chat", Some(pid), 0.3, 0.3);
                }
                (resp, why(resp), None)
            }
            "gift" => {
                let wary = bond.as_ref().is_some_and(|b| b.resentment > 0.3);
                let resp = if wary { "rejected" } else { tone(r, 0.05, -0.15) };
                if resp == "accepted" {
                    let _ = self.economy.transfer(&eco::npc(pid), &eco::npc(t), value);
                    self.feel_bond(ctx, t, pid, "gift_received", (value as f64 / 30.0).min(1.0));
                    self.remember(ctx, t, "gift_received", Some(pid), 0.6, 0.5);
                    self.witness_fact(ctx, t, "ekonomi", "kedermawanan", pid, 0.6, "experience");
                    for w in ctx.witnesses.clone() { self.witness_fact(ctx, w, "ekonomi", "kedermawanan", pid, 0.5, "observation"); }
                }
                (resp, if wary { "dendam masih ada → hadiah ditolak".into() } else { why(resp) }, Some(act("gift", 0.0, 0.0, 0.0, 0.0, 0.5)))
            }
            "help" => {
                let resp = tone(r, -0.1, -0.35);
                if resp == "accepted" {
                    let _ = self.economy.transfer(&eco::npc(pid), &eco::npc(t), value);
                    self.need(t, "safety", 0.15);
                    self.feel_bond(ctx, t, pid, "help_received", 1.0);
                    self.remember(ctx, t, "help_received", Some(pid), 0.8, 0.7);
                    self.witness_fact(ctx, t, "sosial", "tolong-menolong", pid, 0.8, "experience");
                    for w in ctx.witnesses.clone() { self.witness_fact(ctx, w, "sosial", "tolong-menolong", pid, 0.7, "observation"); }
                }
                (resp, why(resp), Some(act("help", 0.0, 0.0, 0.0, 0.0, 0.85)))
            }
            "comfort" => {
                let n = &self.npcs[&t];
                if n.mind.emotions.sadness < 0.1 && n.mind.emotions.stress < 0.2 { return ("neutral", "NPC tidak sedang butuh dihibur".into(), Some(act("comfort", 0.0, 0.0, 0.0, 0.0, 0.9))); }
                let resp = tone(r, -0.1, -0.35);
                if resp == "accepted" {
                    self.feel(t, "sadness", -0.15);
                    self.feel_bond(ctx, t, pid, "comfort_received", 1.0);
                    self.remember(ctx, t, "comfort_received", Some(pid), 0.6, 0.5);
                }
                (resp, why(resp), Some(act("comfort", 0.0, 0.0, 0.0, 0.0, 0.9)))
            }
            "insult" => {
                self.feel(t, "anger", 0.35);
                self.feel(t, "stress", 0.1);
                self.feel_bond(ctx, t, pid, "insulted", 1.0);
                self.remember(ctx, t, "insulted", Some(pid), -0.8, 0.6);
                self.witness_fact(ctx, t, "sosial", "pertengkaran", pid, -0.6, "experience");
                for w in ctx.witnesses.clone() { self.witness_fact(ctx, w, "sosial", "pertengkaran", pid, -0.5, "observation"); }
                ("received", "NPC menerima penghinaan".into(), Some(act("insult", 0.45, 0.0, 0.0, 0.1, 0.0)))
            }
            "steal" => {
                let amount = self.economy.balance(&eco::npc(t)).min(20);
                if amount == 0 { return ("received", "NPC tidak punya uang untuk diambil".into(), Some(act("steal", 0.4, 0.4, 0.7, 0.2, 0.0))); }
                let _ = self.economy.transfer(&eco::npc(t), &eco::npc(pid), amount);
                let caught = self.rng.chance(0.3 + 0.2 * ctx.witnesses.len() as f64);
                if caught {
                    self.feel_bond(ctx, t, pid, "betrayed", 1.0);
                    self.feel(t, "anger", 0.5);
                    self.remember(ctx, t, "theft_victim", Some(pid), -0.9, 0.9);
                    self.witness_fact(ctx, t, "norma", "pencurian", pid, -0.9, "experience");
                    for w in ctx.witnesses.clone() { self.witness_fact(ctx, w, "norma", "pencurian", pid, -0.8, "observation"); }
                } else {
                    // korban hanya tahu uangnya hilang, bukan siapa pelakunya
                    self.remember(ctx, t, "money_missing", None, -0.6, 0.6);
                    self.feel(t, "stress", 0.2);
                }
                ("received", if caught { format!("ketahuan; {amount} diambil") } else { format!("tidak ketahuan; {amount} diambil") }, Some(act("steal", 0.4, 0.4, 0.7, 0.2, 0.0)))
            }
            "flirt" | "date" => {
                if !self.romantic_ok(t, pid) { return ("rejected", "tidak ada ketertarikan yang mungkin (gender/usia/hubungan keluarga)".into(), None); }
                if let Some(partner) = self.partner_of(t).filter(|&x| x != pid) { return ("rejected", format!("sudah berpasangan dengan {}", self.name(partner)), None); }
                let attraction = bond.as_ref().map_or_else(|| clamp01((self.chemistry(t, pid) - 0.45) * 1.2), |b| b.attraction);
                if action == "flirt" {
                    let resp = if r + 0.8 * attraction > 0.25 { "accepted" } else if r + 0.8 * attraction < 0.0 { "rejected" } else { "neutral" };
                    if resp == "accepted" {
                        self.feel_bond(ctx, t, pid, "flirt_received", 1.0);
                        self.remember(ctx, t, "flirt_received", Some(pid), 0.4, 0.4);
                    }
                    (resp, format!("kesan {r:+.2}, ketertarikan {attraction:.2} → {resp}"), None)
                } else {
                    let affection = bond.as_ref().map_or(0.0, |b| b.affection);
                    if affection <= 0.3 || attraction <= 0.25 { return ("rejected", format!("belum cukup dekat (kasih {affection:.2}, tertarik {attraction:.2})"), None); }
                    let resp = if r + 0.5 * affection > 0.3 { "accepted" } else { "neutral" };
                    if resp == "accepted" {
                        self.feel_bond(ctx, t, pid, "date", 1.0);
                        self.remember(ctx, t, "date", Some(pid), 0.7, 0.6);
                    }
                    (resp, format!("kesan {r:+.2}, kasih {affection:.2} → {resp}"), None)
                }
            }
            "propose" | "marry" | "breakup" => self.relationship_action(ctx, p, action, t, r),
            _ => {
                // tell: pemain sebagai sumber informasi dan sumber rumor. Kebenaran isi tidak dapat diperiksa HSS.
                let Some(k) = told else { return ("neutral", "tanpa isi".into(), None) };
                let key = format!("{}:{}", k.topic, k.about.unwrap_or(0));
                let trust = bond.as_ref().map_or(0.3, |b| b.trust);
                let fact = Fact { key: key.clone(), domain: k.domain, topic: k.topic, about: k.about, valence: k.valence, confidence: k.confidence, source: "told".into(), from: Some(pid), tick: self.tick, origin: ctx.origin() };
                let learned = self.npcs.get_mut(&t).unwrap().mind.learn_fact(fact, trust) == Ok(true);
                if learned { ctx.changes.push(format!("{t} mengetahui '{key}' dari pemain (percaya {trust:.2})")); }
                if learned { ("accepted", format!("dipercaya sebesar kepercayaan {trust:.2}"), None) } else { ("neutral", "tidak mengubah apa yang NPC ketahui".into(), None) }
            }
        }
    }

    /// Pasangan, nikah, dan putus. Hanya satu pasangan per pemain (aturan HSS, bukan dunia).
    fn relationship_action(&mut self, ctx: &mut Ctx, p: &Player, action: &str, t: NpcId, r: f64) -> (&'static str, String, Option<Act>) {
        let pid = p.id;
        let act = |name: &str, harm: f64, betrayal: f64| Act { name: name.into(), harm, deception: 0.0, unfairness: 0.0, betrayal, care: 0.0, neglect: 0.0 };
        let bond = self.bonds.get(&bond_key(t, pid)).cloned();
        let tick = self.tick;
        match action {
            "propose" => {
                if let Some(b) = &bond { if b.context == "partner" || b.context == "spouse" { return ("rejected", "sudah berpasangan dengan pemain".into(), None); } }
                if !self.romantic_ok(t, pid) { return ("rejected", "tidak ada ketertarikan yang mungkin (gender/usia/hubungan keluarga)".into(), None); }
                if let Some(x) = self.partner_of(t) { return ("rejected", format!("NPC sudah berpasangan dengan {}", self.name(x)), None); }
                if let Some(x) = self.player_partner(pid) { return ("rejected", format!("pemain sudah berpasangan dengan {}; satu pasangan per pemain", self.name(x)), None); }
                let Some(b) = bond else { return ("rejected", "belum saling mengenal".into(), None) };
                if b.affection <= 0.45 || b.attraction <= 0.35 || b.trust <= 0.4 {
                    return ("rejected", format!("belum cukup dekat (kasih {:.2}, tertarik {:.2}, percaya {:.2})", b.affection, b.attraction, b.trust), None);
                }
                let score = r + 0.5 * b.affection + 0.4 * b.attraction;
                if score <= 0.6 { return ("neutral", format!("NPC belum yakin (skor {score:.2} ≤ 0,60)"), None); }
                self.feel_bond(ctx, t, pid, "partnered", 1.0);
                if let Some(b) = self.bonds.get_mut(&bond_key(t, pid)) { b.context = "partner".into(); b.since = tick; }
                self.remember(ctx, t, "became_partners", Some(pid), 0.9, 0.95);
                self.witness_fact(ctx, t, "romansa", "romansa", pid, 0.8, "experience");
                ("accepted", format!("skor {score:.2} > 0,60 → resmi berpasangan"), None)
            }
            "marry" => {
                let Some(b) = bond.filter(|b| b.context == "partner") else { return ("rejected", "belum berpasangan".into(), None) };
                if tick.saturating_sub(b.since) < 72 { return ("rejected", "berpasangan kurang dari 3 hari".into(), None); }
                if b.commitment <= 0.5 || b.attachment <= 0.5 { return ("rejected", format!("komitmen {:.2} / keterikatan {:.2} belum cukup", b.commitment, b.attachment), None); }
                if r + 0.5 * b.commitment <= 0.7 { return ("neutral", "NPC belum siap menikah".into(), None); }
                let registry: BTreeSet<NpcId> = self.npcs.keys().chain(self.players.keys()).copied().collect();
                if self.families.link(&registry, t, pid, "spouse").is_err() { return ("rejected", "tidak dapat menikah (hubungan keluarga atau sudah menikah)".into(), None); }
                self.feel_bond(ctx, t, pid, "married", 1.0);
                if let Some(b) = self.bonds.get_mut(&bond_key(t, pid)) { b.context = "spouse".into(); }
                self.remember(ctx, t, "married", Some(pid), 0.95, 1.0);
                self.witness_fact(ctx, t, "keluarga", "pernikahan", pid, 0.9, "experience");
                ("accepted", "menikah".into(), None)
            }
            _ => {
                let Some(b) = bond.filter(|b| b.context == "partner" || b.context == "spouse") else { return ("rejected", "tidak sedang berpasangan dengan NPC ini".into(), None) };
                self.feel_bond(ctx, t, pid, "breakup", 1.0);
                if let Some(x) = self.bonds.get_mut(&bond_key(t, pid)) { x.context = "ex".into(); }
                if b.context == "spouse" { self.families.divorce(t, pid); }
                self.remember(ctx, t, "breakup", Some(pid), -0.8, 0.9);
                self.feel(t, "sadness", 0.5);
                self.witness_fact(ctx, t, "romansa", "perpisahan", pid, -0.7, "experience");
                ("received", "NPC menerima keputusan pemain".into(), Some(act("breakup", 0.25, 0.25)))
            }
        }
    }

    /// Validasi isi `tell` dari luar.
    pub fn told(&self, domain: &str, topic: &str, about: Option<NpcId>, valence: f64, confidence: f64, target: NpcId) -> Result<Told> {
        if !DOMAINS.contains(&domain) { return Err(format!("domain harus salah satu: {}", DOMAINS.join(", "))); }
        if topic.is_empty() || topic.len() > 40 { return Err("topic 1-40 karakter".into()); }
        if let Some(a) = about { if !self.is_entity(a) || a == target { return Err("'about' harus NPC/pemain terdaftar selain pendengar".into()); } }
        if !(-1.0..=1.0).contains(&valence) || !(0.05..=1.0).contains(&confidence) { return Err("valence -1..1, confidence 0.05..1".into()); }
        Ok(Told { domain: domain.into(), topic: topic.into(), about, valence, confidence })
    }
}

/// Definisi event yang hanya berlaku bila ada pemain. Subjeknya adalah pemain; yang terdampak NPC yang sudah mengetahui perilakunya.
const PLAYER_EVENTS: &str = r#"[
 {"id":"player_scandal","category":"social","title":"Reputasi buruk pemain menjadi bahan pembicaraan","scope":"person",
  "conditions":[{"metric":"notoriety","op":">","value":0.05}],"chance":0.05,"modifiers":[{"metric":"notoriety","weight":4.0}],"duration":24,"cooldown":96,
  "effects":[{"key":"anger","value":0.2},{"key":"stress","value":0.1},{"key":"regard","value":-0.4}],
  "branches":[{"event":"player_confrontation","chance":0.5,"delay":6,"conditions":[]}]},
 {"id":"player_confrontation","category":"social","title":"Warga menegur pemain","scope":"person",
  "conditions":[{"metric":"notoriety","op":">","value":0.05}],"chance":0,"modifiers":[],"duration":6,"cooldown":48,
  "effects":[{"key":"approach_argue","value":2}],"branches":[]},
 {"id":"player_acclaim","category":"community","title":"Warga memuji kebaikan pemain","scope":"person",
  "conditions":[{"metric":"renown","op":">","value":0.05}],"chance":0.05,"modifiers":[{"metric":"renown","weight":4.0}],"duration":24,"cooldown":96,
  "effects":[{"key":"joy","value":0.2},{"key":"social","value":0.1},{"key":"regard","value":0.4},{"key":"approach_thank","value":2}],"branches":[]}
]"#;

pub fn player_event_defs() -> Vec<hsl_events::EventDef> {
    Vec::<hsl_events::EventDef>::from_json(&Value::parse(PLAYER_EVENTS).expect("json event pemain")).expect("definisi event pemain")
}

impl World {
    /// Subjek event untuk tiap pemain: notoriety = bagian penduduk yang memegang bukti buruk, renown = bukti baik.
    pub(crate) fn player_subjects(&self, alive: usize) -> Vec<hsl_events::Subject> {
        self.players.keys().map(|&id| {
            let (neg, pos) = self.holders_by_sign(id);
            let n = alive.max(1) as f64;
            let metrics = [("notoriety", neg.len() as f64 / n), ("renown", pos.len() as f64 / n), ("money", self.money(id) as f64)].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
            hsl_events::Subject { id, metrics }
        }).collect()
    }

    /// NPC mendekati pemain dengan keputusannya sendiri (lewat `decide()` NPC, bukan pemain).
    /// Hanya NPC yang hadir di lokasi pemain, terjaga, dan sedang tidak menunggu jawaban.
    pub(crate) fn npc_approaches(&mut self) {
        let tick = self.tick;
        let stale: Vec<u64> = self.approaches.iter().filter(|a| a.status == "pending" && tick.saturating_sub(a.tick) >= APPROACH_EXPIRY).map(|a| a.id).collect();
        for id in stale { let _ = self.close_approach(id, "ignored", "tidak dijawab pemain"); }
        for pid in self.players.keys().copied().collect::<Vec<_>>() {
            let loc = self.players[&pid].location.clone();
            let here: Vec<NpcId> = self.npcs.values().filter(|n| n.alive && n.location == loc && n.activity != "sleep").map(|n| n.id).collect();
            let mut made = 0;
            for npc in here {
                if made >= 3 { break; }
                let recent = self.approaches.iter().rev().find(|a| a.npc == npc && a.player == pid).is_some_and(|a| a.status == "pending" || tick.saturating_sub(a.tick) < APPROACH_COOLDOWN);
                if recent { continue; }
                let bond = self.bonds.get(&bond_key(npc, pid)).cloned();
                // pasangan yang sudah tidak cocok mengakhiri hubungan sendiri; pemain tidak bisa menolaknya
                if let Some(b) = bond.as_ref().filter(|b| b.context == "partner" || b.context == "spouse") {
                    if b.warmth() < 0.2 || b.resentment > 0.45 {
                        let id = self.create_approach(npc, pid, "breakup", "npc");
                        self.end_relationship(npc, pid, id);
                        made += 1;
                        continue;
                    }
                }
                let s = self.standing(npc, pid);
                let n = &self.npcs[&npc];
                let kind = if bond.as_ref().is_some_and(|b| b.resentment > 0.4) && n.mind.emotions.anger > 0.3 { "argue" }
                    else if self.romantic_ok(npc, pid) && self.partner_of(npc).is_none_or(|x| x == pid) && self.player_partner(pid).is_none_or(|x| x == npc) && s > 0.1
                        && bond.as_ref().map_or(0.0, |b| b.attraction) > 0.3 { "flirt" }
                    else if self.money(npc) < 20 && bond.as_ref().is_some_and(|b| b.trust > 0.3) && s > 0.0 { "ask_help" }
                    else if s > 0.3 && n.mind.knowledge.values().any(|f| f.about == Some(pid) && f.valence > 0.0 && (f.topic == "tolong-menolong" || f.topic == "kedermawanan")) { "thank" }
                    else { "chat" };
                let approach = if kind == "argue" {
                    cand("approach", None, "", -0.4 + 1.2 * bond.as_ref().map_or(0.0, |b| b.resentment), &[], &[], &[("anger", 0.6)])
                } else {
                    cand("approach", None, "friendship", -0.35 + 0.7 * s.clamp(-0.5, 0.8), &[("social", 0.5)], &[("extraversion", 0.35)], &[])
                };
                let idle = cand("idle", None, "", 0.0, &[], &[], &[]);
                let cands = [approach, idle];
                let Ok(d) = hsl_npc::decide(&self.npcs[&npc].mind, tick, &cands, &mut self.rng) else { continue };
                if d.chosen == 0 {
                    self.create_approach(npc, pid, kind, "npc");
                    made += 1;
                }
            }
        }
    }

    /// Catat pendekatan NPC dan terapkan perasaan NPC sendiri saat memulainya.
    pub(crate) fn create_approach(&mut self, npc: NpcId, pid: NpcId, kind: &str, source: &str) -> u64 {
        self.next_approach += 1;
        let id = self.next_approach;
        let mut ctx = Ctx { actor: npc, decision: 0, changes: vec![], witnesses: vec![], origin: Some(format!("approach:{id}")) };
        let mut moral = None;
        match kind {
            "flirt" => self.feel_bond(&mut ctx, npc, pid, "flirt_given", 1.0),
            "argue" => {
                self.feel_bond(&mut ctx, npc, pid, "argue", 0.7);
                let act = Act { name: "argue".into(), harm: 0.3, deception: 0.0, unfairness: 0.1, betrayal: 0.0, care: 0.0, neglect: 0.0 };
                let v = self.judge(npc, Some(pid), act, 0);
                let n = self.npcs.get_mut(&npc).unwrap();
                let a = hsl_moral::aftermath(&n.values, &v, 0);
                if a.guilt > 0.02 { n.guilt = clamp01(n.guilt + a.guilt); n.mind.emotions.add("stress", a.guilt * 0.5); ctx.changes.push(format!("rasa bersalah +{:.2}", a.guilt)); }
                moral = Some(v);
            }
            _ => {}
        }
        let status = if kind == "breakup" { "notice" } else { "pending" };
        let reason = if source == "npc" { format!("kesan NPC {:+.2}", self.standing(npc, pid)) } else { format!("dipicu {source}") };
        let text = format!("{} mendekati {} ({kind})", self.name(npc), self.name(pid));
        self.log(&format!("approach_{kind}"), Some(npc), Some(pid), Source { kind: "approach".into(), id }, text);
        self.approaches.push_back(Approach { id, tick: self.tick, player: pid, npc, kind: kind.into(), status: status.into(), reason, source: source.into(), resolved: if kind == "breakup" { Some(self.tick) } else { None }, moral, changes: ctx.changes });
        while self.approaches.len() > APPROACH_LOG {
            // buang yang sudah selesai paling lama; yang masih menunggu dipertahankan
            let Some(i) = self.approaches.iter().position(|a| a.status != "pending") else { break };
            self.approaches.remove(i);
        }
        id
    }

    fn end_relationship(&mut self, npc: NpcId, pid: NpcId, approach: u64) {
        let mut ctx = Ctx { actor: npc, decision: 0, changes: vec![], witnesses: vec![], origin: Some(format!("approach:{approach}")) };
        let was_spouse = self.bonds.get(&bond_key(npc, pid)).is_some_and(|b| b.context == "spouse");
        self.feel_bond(&mut ctx, npc, pid, "breakup", 0.4);
        if let Some(b) = self.bonds.get_mut(&bond_key(npc, pid)) { b.context = "ex".into(); }
        if was_spouse { self.families.divorce(npc, pid); }
        self.remember(&mut ctx, npc, "breakup", Some(pid), -0.6, 0.8);
        self.feel(npc, "sadness", 0.2);
        self.witness_fact(&mut ctx, npc, "romansa", "perpisahan", pid, -0.6, "experience");
        if let Some(a) = self.approaches.iter_mut().find(|a| a.id == approach) { a.changes.extend(ctx.changes); }
    }

    fn close_approach(&mut self, id: u64, status: &str, reason: &str) -> Result<()> {
        let tick = self.tick;
        let a = self.approaches.iter_mut().find(|a| a.id == id).ok_or("pendekatan tidak ada")?;
        a.status = status.into();
        a.reason = format!("{} → {reason}", a.reason);
        a.resolved = Some(tick);
        Ok(())
    }

    /// Jawaban pemain: accept | decline | apologize (apologize hanya untuk argue).
    pub fn respond_approach(&mut self, pid: NpcId, id: u64, response: &str, value: i64) -> Result<Approach> {
        let a = self.approaches.iter().find(|a| a.id == id && a.player == pid).cloned().ok_or_else(|| format!("pendekatan {id} bukan milik pemain {pid}"))?;
        if a.status != "pending" { return Err(format!("pendekatan {id} sudah {}", a.status)); }
        if !["accept", "decline", "apologize"].contains(&response) { return Err("response: accept | decline | apologize".into()); }
        if response == "apologize" && a.kind != "argue" { return Err("apologize hanya untuk pendekatan argue".into()); }
        if !self.npcs[&a.npc].alive { return Err("NPC sudah meninggal".into()); }
        let mut ctx = Ctx { actor: pid, decision: 0, changes: vec![], witnesses: vec![], origin: Some(format!("approach:{id}")) };
        let npc = a.npc;
        let status = match (a.kind.as_str(), response) {
            ("chat", "accept") | ("thank", "accept") => {
                self.feel_bond(&mut ctx, npc, pid, "chat", 1.0);
                self.need(npc, "social", 0.08);
                self.remember(&mut ctx, npc, "chat", Some(pid), 0.3, 0.3);
                "accepted"
            }
            ("flirt", "accept") => {
                self.feel_bond(&mut ctx, npc, pid, "flirt_received", 1.0);
                self.remember(&mut ctx, npc, "flirt_received", Some(pid), 0.5, 0.5);
                "accepted"
            }
            ("flirt", "decline") => {
                self.feel_bond(&mut ctx, npc, pid, "rejected", 1.0);
                self.remember(&mut ctx, npc, "rejected", Some(pid), -0.6, 0.7);
                "declined"
            }
            ("ask_help", "accept") => {
                if !(1..=200).contains(&value) || self.money(pid) < value { return Err(format!("uang pemain {} tidak cukup untuk {value}", self.money(pid))); }
                let _ = self.economy.transfer(&eco::npc(pid), &eco::npc(npc), value);
                self.need(npc, "safety", 0.15);
                self.feel_bond(&mut ctx, npc, pid, "help_received", 1.0);
                self.remember(&mut ctx, npc, "help_received", Some(pid), 0.8, 0.7);
                self.witness_fact(&mut ctx, npc, "sosial", "tolong-menolong", pid, 0.8, "experience");
                "accepted"
            }
            ("ask_help", "decline") => {
                self.feel(npc, "stress", 0.1);
                self.remember(&mut ctx, npc, "help_refused", Some(pid), -0.4, 0.5);
                "declined"
            }
            ("argue", "accept") => {
                // pemain membalas: pertengkaran berlanjut
                self.feel_bond(&mut ctx, npc, pid, "argue", 0.7);
                self.feel(npc, "anger", 0.2);
                self.remember(&mut ctx, npc, "argued_with", Some(pid), -0.5, 0.5);
                self.witness_fact(&mut ctx, npc, "sosial", "pertengkaran", pid, -0.5, "experience");
                "accepted"
            }
            ("argue", "apologize") => {
                self.feel_bond(&mut ctx, npc, pid, "apology_received", 1.0);
                self.feel(npc, "anger", -0.2);
                self.remember(&mut ctx, npc, "apology_received", Some(pid), 0.5, 0.5);
                "apologized"
            }
            (_, "decline") | (_, "accept") => {
                // menolak obrolan/ucapan terima kasih, atau menerima pertengkaran tanpa efek khusus
                self.remember(&mut ctx, npc, "brushed_off", Some(pid), -0.2, 0.3);
                "declined"
            }
            _ => return Err("jawaban tidak berlaku untuk jenis pendekatan ini".into()),
        };
        self.close_approach(id, status, &format!("pemain: {response}"))?;
        let a = self.approaches.iter_mut().find(|a| a.id == id).unwrap();
        a.changes.extend(ctx.changes);
        Ok(a.clone())
    }
}
