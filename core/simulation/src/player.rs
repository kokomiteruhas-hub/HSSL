//! Pemain sebagai entitas kelas satu.
//!
//! Pemain bukan NPC: tidak punya `Mind`, tidak memakai `decide()`, dan tidak digerakkan simulasi.
//! Game yang memberi lokasi dan memilih tindakan. Yang disimulasikan di sini adalah **respons NPC**:
//! tiap NPC menilai pemain dari ikatannya, kepribadiannya, emosinya, dan apa yang ia ketahui tentang pemain.
//! NPC bebas menerima, menolak, atau bersikap netral; tidak ada hubungan otomatis.
//! Pengetahuan tentang pemain hanya lahir dari pengalaman langsung, kesaksian di lokasi yang sama, atau cerita
//! (pemain atau NPC lain), dan setiap catatan membawa asal "player:N".
use crate::actions::Ctx;
use crate::integrity::DOMAINS;
use crate::world::*;
use hsl_economy as eco;
use hsl_love::Bond;
use hsl_moral::{Act, Situation, Values};
use hsl_npc::Fact;
use hsl_shared::{clamp01, NpcId, Result, Rng};

pub const ACTIONS: [&str; 9] = ["chat", "gift", "help", "comfort", "insult", "steal", "flirt", "date", "tell"];
const LOG_LIMIT: usize = 2000;

/// Isi kabar yang disampaikan pemain (`tell`).
pub struct Told { pub domain: String, pub topic: String, pub about: Option<NpcId>, pub valence: f64, pub confidence: f64 }

fn neutral() -> Values { Values { empathy: 0.5, honesty: 0.5, fairness: 0.5, loyalty: 0.5, responsibility: 0.5, principle: 0.5 } }

impl World {
    pub fn create_player(&mut self, name: &str, age: u32, gender: &str, attracted_to: &str, location: &str, money: i64) -> Result<NpcId> {
        if name.trim().is_empty() || name.len() > 40 { return Err("nama pemain 1-40 karakter".into()); }
        if !(14..=100).contains(&age) { return Err("usia pemain 14-100".into()); }
        if !["L", "P"].contains(&gender) || !["L", "P", "LP"].contains(&attracted_to) { return Err("gender L|P, attracted_to L|P|LP".into()); }
        if !(0..=100_000).contains(&money) { return Err("uang awal 0-100000".into()); }
        Self::check_location(location)?;
        let id = self.players.keys().next_back().map_or(PLAYER_BASE + 1, |k| k + 1);
        self.players.insert(id, Player { id, name: name.into(), age, gender: gender.into(), attracted_to: attracted_to.into(), location: location.into(), created: self.tick });
        self.economy.mint(&eco::npc(id), money);
        Ok(id)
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
                if let Some(partner) = self.partner_of(t) { return ("rejected", format!("sudah berpasangan dengan {}", self.name(partner)), None); }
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

    /// Validasi isi `tell` dari luar.
    pub fn told(&self, domain: &str, topic: &str, about: Option<NpcId>, valence: f64, confidence: f64, target: NpcId) -> Result<Told> {
        if !DOMAINS.contains(&domain) { return Err(format!("domain harus salah satu: {}", DOMAINS.join(", "))); }
        if topic.is_empty() || topic.len() > 40 { return Err("topic 1-40 karakter".into()); }
        if let Some(a) = about { if !self.is_entity(a) || a == target { return Err("'about' harus NPC/pemain terdaftar selain pendengar".into()); } }
        if !(-1.0..=1.0).contains(&valence) || !(0.05..=1.0).contains(&confidence) { return Err("valence -1..1, confidence 0.05..1".into()); }
        Ok(Told { domain: domain.into(), topic: topic.into(), about, valence, confidence })
    }
}
