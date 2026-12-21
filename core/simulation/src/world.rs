//! Keadaan dunia dan pembentukan populasi awal.
use crate::demography::Demography;
use hsl_career::{Careers, Employer};
use hsl_economy::{self as eco, Economy};
use hsl_events::{EventDef, EventState, Occurrence};
use hsl_family::Families;
use hsl_groups::Groups;
use hsl_love::{Bond, Temperament};
use hsl_moral::{Norms, Values, Verdict};
use hsl_npc::{Mind, Personality, Recall, Scored};
use hsl_shared::{record, NpcId, Result, Rng, SCHEMA_VERSION};
use hsl_social::{Account, Platform};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub seed: u64,
    pub population: u32,
    pub employment_rate: f64,
    pub social_media_rate: f64,
    pub start_rainfall: f64,
    pub norms: Norms,
    /// kosong = definisi bawaan engine
    pub events: Vec<EventDef>,
    /// siklus hidup: usia bertambah, kematian menurut usia, kelahiran, warisan (mati = perilaku lama)
    pub lifecycle: bool,
    /// institusi politik: pemilu dan kebijakan pajak/bantuan, evolusi norma (mati = perilaku lama)
    pub politics: bool,
    /// hari per tahun simulasi (30..720)
    pub year_days: u32,
    /// parameter kelahiran dan kematian (hanya berlaku bila `lifecycle`). Tidak ditulis ke JSON bila sama dengan `standar`,
    /// sehingga dunia dan simpanan lama tetap identik dan tidak perlu migrasi skema.
    pub demography: Demography,
}

impl Default for Config { fn default() -> Self { Config::standard(1, 100) } }

impl hsl_shared::Json for Config {
    fn to_json(&self) -> hsl_shared::Value {
        use hsl_shared::Json;
        let mut pairs = vec![("seed", self.seed.to_json()), ("population", self.population.to_json()), ("employment_rate", self.employment_rate.to_json()),
            ("social_media_rate", self.social_media_rate.to_json()), ("start_rainfall", self.start_rainfall.to_json()), ("norms", self.norms.to_json()),
            ("events", self.events.to_json()), ("lifecycle", self.lifecycle.to_json()), ("politics", self.politics.to_json()), ("year_days", self.year_days.to_json())];
        if self.demography != Demography::standard() { pairs.push(("demography", self.demography.to_json())); }
        hsl_shared::Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    fn from_json(v: &hsl_shared::Value) -> std::result::Result<Self, String> {
        Ok(Config {
            seed: v.req("seed")?, population: v.req("population")?, employment_rate: v.req("employment_rate")?, social_media_rate: v.req("social_media_rate")?,
            start_rainfall: v.req("start_rainfall")?, norms: v.req("norms")?, events: v.req("events")?, lifecycle: v.req("lifecycle")?, politics: v.req("politics")?,
            year_days: v.req("year_days")?,
            demography: match v.get("demography") { Some(d) => hsl_shared::Json::from_json(d)?, None => Demography::standard() },
        })
    }
}

impl Config {
    pub fn standard(seed: u64, population: u32) -> Self {
        Config { seed, population, employment_rate: 0.75, social_media_rate: 0.7, start_rainfall: 0.45, norms: Norms::standard(), events: vec![], lifecycle: false, politics: false, year_days: 360, demography: Demography::standard() }
    }
    pub fn validate(&self) -> Result<()> {
        if !(2..=2000).contains(&self.population) { return Err("populasi harus 2..2000".into()); }
        if !(30..=720).contains(&self.year_days) { return Err("year_days harus 30..720".into()); }
        for (k, v) in [("employment_rate", self.employment_rate), ("social_media_rate", self.social_media_rate), ("start_rainfall", self.start_rainfall)] {
            if !(0.0..=1.0).contains(&v) { return Err(format!("{k} harus 0..1")); }
        }
        self.demography.validate()?;
        hsl_events::validate_defs(&self.event_defs())
    }
    pub fn event_defs(&self) -> Vec<EventDef> {
        if self.events.is_empty() { hsl_events::default_defs() } else { self.events.clone() }
    }
}

record!(pub struct Npc {
    pub id: NpcId,
    pub name: String,
    pub age: u32,
    /// hari kelahiran (bisa negatif untuk penghuni awal); usia = (hari − born) / year_days saat siklus hidup aktif
    pub born: i64,
    /// "L" | "P"
    pub gender: String,
    /// "L" | "P" | "LP"
    pub attracted_to: String,
    pub alive: bool,
    pub health: f64,
    pub guilt: f64,
    pub location: String,
    pub activity: String,
    pub values: Values,
    pub mind: Mind,
});

record!(
/// Asal setiap aktivitas: "decision" | "event" | "init" | "rule".
pub struct Source { pub kind: String, pub id: u64 });
record!(pub struct Activity { pub id: u64, pub tick: u64, pub kind: String, pub actor: Option<NpcId>, pub target: Option<NpcId>, pub source: Source, pub text: String });
record!(pub struct DecisionRef { pub npc: NpcId, pub tick: u64, pub action: String });
record!(pub struct Considered { pub action: String, pub target: Option<NpcId>, pub verdict: Verdict });
record!(pub struct Trace {
    pub decision: u64,
    pub tick: u64,
    pub action: String,
    pub target: Option<NpcId>,
    pub ranked: Vec<Scored>,
    pub moral: Option<Verdict>,
    /// tindakan bermasalah secara moral yang ikut dipertimbangkan
    pub considered: Vec<Considered>,
    pub recalled: Vec<Recall>,
    pub changes: Vec<String>,
});
/// Id pemain dimulai di sini agar tidak pernah bentrok dengan id NPC (ruang id yang sama dipakai ikatan, memori, dan pengetahuan).
pub const PLAYER_BASE: NpcId = 1_000_000;

record!(
/// Pemain: entitas kelas satu, bukan NPC. Tidak punya Mind dan tidak memakai `decide()`; game yang mengendalikannya.
pub struct Player { pub id: NpcId, pub name: String, pub age: u32, pub gender: String, pub attracted_to: String, pub location: String, pub created: u64 });
record!(
/// Catatan satu tindakan pemain beserta respons NPC. Menjadi asal ("player:N") semua memori, ikatan, dan pengetahuan akibatnya.
pub struct PlayerAction {
    pub id: u64, pub tick: u64, pub player: NpcId, pub action: String, pub target: NpcId, pub location: String,
    /// accepted | neutral | rejected | received (tindakan yang tak bisa ditolak target)
    pub response: String,
    pub reason: String,
    pub witnesses: Vec<NpcId>,
    /// penilaian moral masyarakat atas tindakan (norma dunia, nilai netral); kosong bila tidak dinilai
    pub moral: Option<Verdict>,
    pub changes: Vec<String>,
});

record!(
/// NPC yang mendekati pemain (atas kemauan NPC sendiri atau dipicu event). Pemain menjawab lewat `player_respond`.
pub struct Approach {
    pub id: u64, pub tick: u64, pub player: NpcId, pub npc: NpcId,
    /// chat | flirt | ask_help | argue | thank | breakup
    pub kind: String,
    /// pending | accepted | declined | apologized | ignored | notice
    pub status: String,
    pub reason: String,
    /// "npc" atau "event:N"
    pub source: String,
    pub resolved: Option<u64>,
    /// penilaian moral atas tindakan NPC (hanya untuk argue)
    pub moral: Option<Verdict>,
    pub changes: Vec<String>,
});

record!(pub struct DayStat { pub day: u64, pub avg_mood: f64, pub avg_trust: f64, pub unemployment: f64, pub price_index: f64, pub posts: u64, pub interactions: u64, pub events: u64, pub partners: u64, pub forgotten: u64 });
record!(pub struct Weather { pub rainfall: f64, pub demand: f64, pub outdoor_closed_until: u64 });

record!(pub struct World {
    pub schema_version: i64,
    pub config: Config,
    pub tick: u64,
    pub rng: Rng,
    pub npcs: BTreeMap<NpcId, Npc>,
    /// ikatan berarah, kunci "dari>ke"
    pub bonds: crate::bonds::Bonds,
    pub families: Families,
    pub platform: Platform,
    pub economy: Economy,
    pub careers: Careers,
    pub groups: Groups,
    pub event_state: EventState,
    pub event_log: Vec<Occurrence>,
    pub activities: VecDeque<Activity>,
    pub decisions: BTreeMap<u64, DecisionRef>,
    pub traces: BTreeMap<NpcId, VecDeque<Trace>>,
    pub history: Vec<DayStat>,
    pub weather: Weather,
    pub next_activity: u64,
    pub next_decision: u64,
    pub interactions_today: u64,
    pub initial_business_cash: i64,
    pub action_counts: BTreeMap<String, u64>,
    pub players: BTreeMap<NpcId, Player>,
    pub player_log: VecDeque<PlayerAction>,
    pub next_player_action: u64,
    pub approaches: VecDeque<Approach>,
    pub next_approach: u64,
    /// norma masyarakat yang berlaku; awalnya sama dengan config.norms dan bergeser bila politics aktif
    pub norms: Norms,
    pub politics: crate::society::Politics,
    pub births: u64,
    pub deaths: u64,
    /// riwayat dialog yang diucapkan lewat runtime (untuk anti-pengulangan); dibatasi
    pub dialogue_log: VecDeque<hsl_dialogue::HistoryEntry>,
});

pub const MAX_ACTIVITIES: usize = 20_000;
pub const TRACES_PER_NPC: usize = 5;

pub fn bond_key(a: NpcId, b: NpcId) -> String { format!("{a}>{b}") }

pub fn temperament(p: &Personality) -> Temperament {
    Temperament { extraversion: p.extraversion, agreeableness: p.agreeableness, neuroticism: p.neuroticism, openness: p.openness }
}

const MALE: [&str; 20] = ["Adi", "Budi", "Candra", "Dimas", "Eko", "Fajar", "Gilang", "Hadi", "Irfan", "Joko", "Krisna", "Lukman", "Made", "Nanda", "Oki", "Putra", "Rizki", "Surya", "Teguh", "Wahyu"];
const FEMALE: [&str; 20] = ["Ayu", "Bunga", "Citra", "Dewi", "Eka", "Fitri", "Gita", "Hana", "Intan", "Jihan", "Kartika", "Lestari", "Maya", "Nur", "Okta", "Putri", "Ratna", "Sari", "Tari", "Wulan"];
const FAMILY: [&str; 25] = ["Pratama", "Wijaya", "Santoso", "Hidayat", "Saputra", "Lubis", "Siregar", "Nugroho", "Kusuma", "Halim", "Rahman", "Gunawan", "Setiawan", "Simanjuntak", "Utami", "Maharani", "Permana", "Situmorang", "Wibowo", "Anggraini", "Hakim", "Susanto", "Tanjung", "Yuliana", "Firmansyah"];

impl World {
    pub fn new(config: Config) -> Result<World> {
        config.validate()?;
        let mut rng = Rng::new(config.seed);
        let mut w = World {
            schema_version: SCHEMA_VERSION,
            weather: Weather { rainfall: config.start_rainfall, demand: 1.0, outdoor_closed_until: 0 },
            economy: Economy { price_index: 1.0, ..Default::default() },
            groups: Groups::standard(),
            norms: config.norms.clone(),
            config,
            ..Default::default()
        };
        let pop = w.config.population;
        let yd = w.config.year_days as i64;
        let mut next: NpcId = 1;
        let mut household = 0u32;
        while next <= pop {
            household += 1;
            let size = (1 + rng.below(4) as u32).min(pop - next + 1);
            let surname = FAMILY[rng.below(FAMILY.len())];
            let with_parent = size >= 2 && rng.chance(0.6);
            let mut members = Vec::new();
            for i in 0..size {
                let id = next;
                next += 1;
                // semua NPC dewasa (>= 19 tahun)
                let (age, gender) = if with_parent {
                    match i { 0 => (45 + rng.below(18) as u32, "L"), 1 if size > 2 => (43 + rng.below(16) as u32, "P"), _ => (19 + rng.below(9) as u32, if rng.chance(0.5) { "L" } else { "P" }) }
                } else {
                    (20 + rng.below(40) as u32, if rng.chance(0.5) { "L" } else { "P" })
                };
                let first = if gender == "L" { MALE[rng.below(20)] } else { FEMALE[rng.below(20)] };
                let attracted = if rng.chance(0.06) { "LP" } else if rng.chance(0.04) { gender } else if gender == "L" { "P" } else { "L" };
                let mind = Mind::new(id, &mut rng);
                let values = Values::random(&mut rng, mind.personality.agreeableness, mind.personality.conscientiousness);
                w.npcs.insert(id, Npc {
                    id, name: format!("{first} {surname}"), age, born: -(age as i64 * yd) - (id as i64 * 37 % yd), gender: gender.into(), attracted_to: attracted.into(), alive: true,
                    health: rng.range(0.75, 1.0), guilt: 0.0, location: format!("home:{household}"), activity: "idle".into(), values, mind,
                });
                members.push(id);
                w.families.move_to(id, household);
            }
            w.link_household(&members, with_parent, &mut rng)?;
        }
        w.init_economy(&mut rng);
        let ids: Vec<NpcId> = w.npcs.keys().copied().collect();
        for &id in &ids {
            if rng.chance(w.config.social_media_rate) {
                let first = w.npcs[&id].name.split(' ').next().unwrap_or("warga").to_lowercase();
                w.platform.accounts.insert(id, Account { npc: id, handle: format!("{first}{id}"), following: BTreeSet::new() });
            }
        }
        w.politics.policy = crate::society::Policy::standard();
        w.politics.phase = "idle".into();
        w.politics.next_election_day = crate::society::FIRST_ELECTION_DAY;
        w.rng = rng;
        w.log("world_init", None, None, Source { kind: "init".into(), id: 0 }, format!("Dunia dibuat: {pop} NPC, {household} rumah tangga"));
        Ok(w)
    }

    fn link_household(&mut self, m: &[NpcId], with_parent: bool, rng: &mut Rng) -> Result<()> {
        let registry: BTreeSet<NpcId> = self.npcs.keys().copied().collect();
        let mut pairs: Vec<(NpcId, NpcId, &str)> = Vec::new();
        if with_parent {
            let parents = if m.len() > 2 { 2 } else { 1 };
            if parents == 2 { pairs.push((m[0], m[1], "spouse")); }
            for (i, &child) in m.iter().enumerate().skip(parents) {
                for &p in &m[..parents] { pairs.push((p, child, "parent")); }
                for &s in &m[i + 1..] { pairs.push((child, s, "sibling")); }
            }
        } else if m.len() >= 2 && rng.chance(0.5) {
            pairs.push((m[0], m[1], "spouse"));
        }
        for (a, b, rel) in pairs {
            self.families.link(&registry, a, b, rel)?;
            if rel == "spouse" {
                let (ga, gb) = (self.npcs[&a].gender.clone(), self.npcs[&b].gender.clone());
                self.npcs.get_mut(&a).unwrap().attracted_to = gb;
                self.npcs.get_mut(&b).unwrap().attracted_to = ga;
            }
            for (from, to) in [(a, b), (b, a)] {
                let mut bond = Bond::new(from, to, if rel == "spouse" { "spouse" } else { "family" }, 0);
                // asimetri awal: tiap pihak merasakan berbeda
                for v in [&mut bond.affection, &mut bond.trust] { *v = hsl_shared::clamp01(*v + rng.range(-0.25, 0.2)); }
                self.bonds.insert(bond_key(from, to), bond);
            }
        }
        Ok(())
    }

    fn init_economy(&mut self, rng: &mut Rng) {
        let pop = self.npcs.len() as u32;
        let employers = pop / 15 + 1;
        let names = ["Pabrik Tekstil", "Pasar Induk", "Bengkel Jaya", "Koperasi Tani", "Toko Bangunan", "Klinik Sehat", "Sekolah Warga", "Percetakan"];
        // kapasitas lapangan kerja mengikuti tingkat kerja; bawaan 0,75 tetap 0,85 seperti sebelumnya
        let capacity = (self.config.employment_rate + 0.1).min(1.0);
        let slots = ((pop as f64 * capacity / employers as f64) + 1.0) as u32;
        for i in 1..=employers {
            let wage = 3 + rng.below(2) as i64;
            self.careers.employers.insert(i, Employer { id: i, name: format!("{} {i}", names[(i as usize - 1) % names.len()]), wage, slots });
            self.economy.mint(&eco::business(i), wage * slots as i64 * 60);
        }
        self.initial_business_cash = (1..=employers).map(|i| self.economy.balance(&eco::business(i))).sum();
        let ids: Vec<NpcId> = self.npcs.keys().copied().collect();
        for id in ids {
            self.economy.mint(&eco::npc(id), 40 + rng.below(220) as i64);
            if rng.chance(self.config.employment_rate) {
                let e = 1 + rng.below(employers as usize) as u32;
                if self.careers.hire(id, e, 0).is_err() {
                    if let Some(v) = self.careers.vacancy() { let _ = self.careers.hire(id, v, 0); }
                }
            }
        }
        self.economy.mint(eco::TREASURY, pop as i64 * 30);
    }

    pub fn log(&mut self, kind: &str, actor: Option<NpcId>, target: Option<NpcId>, source: Source, text: String) {
        self.next_activity += 1;
        self.activities.push_back(Activity { id: self.next_activity, tick: self.tick, kind: kind.into(), actor, target, source, text });
        while self.activities.len() > MAX_ACTIVITIES {
            if let Some(a) = self.activities.pop_front() {
                if a.source.kind == "decision" && self.activities.front().is_none_or(|n| n.source != a.source) {
                    self.decisions.remove(&a.source.id);
                }
            }
        }
    }

    pub fn name(&self, id: NpcId) -> &str {
        self.npcs.get(&id).map(|n| n.name.as_str()).or_else(|| self.players.get(&id).map(|p| p.name.as_str())).unwrap_or("?")
    }
    /// NPC atau pemain terdaftar.
    pub fn is_entity(&self, id: NpcId) -> bool { self.npcs.contains_key(&id) || self.players.contains_key(&id) }
    pub fn money(&self, id: NpcId) -> i64 { self.economy.balance(&eco::npc(id)) }
    pub fn day(&self) -> u64 { self.tick / 24 }
    pub fn hour(&self) -> u64 { self.tick % 24 }

    /// Pasangan romantis (pacar/nikah) yang masih hidup.
    pub fn partner_of(&self, id: NpcId) -> Option<NpcId> {
        self.families.spouse(id).or_else(|| {
            self.bonds.outgoing(id).find(|b| b.context == "partner").map(|b| b.to)
        })
    }
}
