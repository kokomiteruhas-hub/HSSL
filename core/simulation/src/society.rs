//! Siklus hidup (usia, kematian menurut usia, kelahiran, anak, warisan) dan institusi politik (pemilu, kebijakan, norma).
//! Keduanya opsional (`Config.lifecycle`, `Config.politics`); bila mati, dunia berperilaku seperti sebelum Tahap 5.
use crate::world::*;
use hsl_economy as eco;
use hsl_npc::memory;
use crate::actions::Ctx;
use hsl_shared::{clamp01, clamp11, record, NpcId};
use std::collections::BTreeMap;

/// Usia dewasa: mulai mengambil keputusan, bekerja, dan berpacaran.
pub const ADULT: u32 = 18;
pub const FIRST_ELECTION_DAY: u64 = 90;
pub const TERM_DAYS: u64 = 90;
pub const CAMPAIGN_DAYS: u64 = 7;

record!(
/// Kebijakan yang benar-benar dipakai ekonomi harian: pajak atas kelebihan di atas `tax_free`, bantuan harian bagi yang di bawah `welfare_line`.
pub struct Policy { pub tax_rate: f64, pub tax_free: i64, pub welfare: i64, pub welfare_line: i64 });
impl Policy {
    /// Nilai yang sebelumnya ditanam di kode: pajak (uang−300)/8, bantuan 8 bila uang < 30.
    pub fn standard() -> Self { Policy { tax_rate: 0.125, tax_free: 300, welfare: 8, welfare_line: 30 } }
}

record!(pub struct Candidate { pub npc: NpcId, pub platform: Policy });
record!(pub struct Election {
    pub id: u64, pub day: u64, pub eligible: u32, pub ballots: u32,
    pub incumbent: Option<NpcId>, pub winner: Option<NpcId>,
    /// suara per kandidat
    pub tally: BTreeMap<NpcId, u32>,
    /// dasar pilihan pemilih pemenang, terhitung dari alasan nyata: kebijakan | kenal | kinerja | reputasi
    pub reasons: BTreeMap<String, u32>,
});
record!(pub struct Politics {
    /// kepala desa (jabatan terpilih); kosong sebelum pemilu pertama
    pub head: Option<NpcId>,
    pub term_start_day: u64,
    pub policy: Policy,
    /// idle | campaign
    pub phase: String,
    pub next_election_day: u64,
    pub candidates: Vec<Candidate>,
    pub history: Vec<Election>,
    /// uang rata-rata warga saat jabatan dimulai; dasar penilaian kinerja petahana
    pub baseline_money: f64,
    pub baseline_mood: f64,
    pub last_norm_day: u64,
    /// rata-rata nilai moral orang dewasa saat politik mulai berjalan; norma bergeser mengikuti selisihnya
    pub value_ref: BTreeMap<String, f64>,
});

impl World {
    // ---------------- siklus hidup ----------------

    pub fn age_days(&self, id: NpcId) -> i64 { self.day() as i64 - self.npcs[&id].born }

    /// Peluang meninggal per hari: bentuk Gompertz (laju kematian naik eksponensial menurut usia), dikali kesehatan.
    /// Parameter 0,00002·e^(0,1·usia) per tahun adalah nilai rancangan yang masuk akal, BUKAN hasil penyesuaian pada tabel kematian.
    /// Parameternya dapat diatur lewat `Config.demography` (lihat demography.rs).
    pub fn daily_death_chance(&self, age: u32, health: f64) -> f64 {
        self.config.demography.death_chance(age, health, self.config.year_days)
    }

    /// Pasangan beda jenis dengan perempuan berusia subur (ADULT..=40) yang anaknya belum 3.
    pub(crate) fn can_have_children(&self, a: NpcId, b: NpcId) -> bool {
        let (Some(x), Some(y)) = (self.npcs.get(&a), self.npcs.get(&b)) else { return false };
        let (m, f) = if x.gender == "P" { (y, x) } else { (x, y) };
        f.gender == "P" && m.gender == "L" && (ADULT..=40).contains(&f.age) && self.children_of(f.id).len() < 3
    }

    fn children_of(&self, parent: NpcId) -> Vec<NpcId> {
        self.families.kin.iter().filter(|k| k.relation == "parent" && k.a == parent).map(|k| k.b).collect()
    }

    pub(crate) fn lifecycle_day(&mut self, day: u64) {
        let yd = self.config.year_days;
        let ids: Vec<NpcId> = self.npcs.values().filter(|n| n.alive).map(|n| n.id).collect();
        for &id in &ids {
            let n = self.npcs.get_mut(&id).unwrap();
            let new_age = ((day as i64 - n.born).max(0) / yd as i64) as u32;
            let grew = new_age > n.age;
            n.age = new_age.max(n.age);
            let (age, health) = (n.age, n.health);
            if grew && age == ADULT { self.come_of_age(id, day); }
            if self.rng.chance(self.daily_death_chance(age, health)) { self.die(id, day); }
        }
        self.family_care(day);
        self.births_today(day);
    }

    /// Orang tua merawat anak di rumah: ikatan keluarga tetap hidup walau anak belum mengambil keputusan sendiri.
    fn family_care(&mut self, day: u64) {
        let tick = self.tick;
        let pairs: Vec<(NpcId, NpcId)> = self.families.kin.iter()
            .filter(|k| k.relation == "parent" && self.npcs.get(&k.a).is_some_and(|p| p.alive) && self.npcs.get(&k.b).is_some_and(|c| c.alive && c.age < ADULT))
            .map(|k| (k.a, k.b)).collect();
        let origin = format!("rule:{day}");
        for (p, c) in pairs {
            for (from, to) in [(p, c), (c, p)] {
                let t = temperament(&self.npcs[&from].mind.personality);
                if let Some(b) = self.bonds.get_mut(&bond_key(from, to)) { let _ = b.apply("chat", 1.0, &t, tick, &origin); }
            }
        }
    }

    fn come_of_age(&mut self, id: NpcId, day: u64) {
        let tick = self.tick;
        let employers: Vec<u32> = self.careers.employers.keys().copied().collect();
        if !employers.is_empty() && self.rng.chance(self.config.employment_rate) {
            let e = employers[self.rng.below(employers.len())];
            if self.careers.hire(id, e, tick).is_err() {
                if let Some(v) = self.careers.vacancy() { let _ = self.careers.hire(id, v, tick); }
            }
        }
        if self.rng.chance(self.config.social_media_rate) {
            let first = self.npcs[&id].name.split(' ').next().unwrap_or("warga").to_lowercase();
            self.platform.accounts.insert(id, hsl_social::Account { npc: id, handle: format!("{first}{id}"), following: Default::default() });
        }
        let text = format!("{} menjadi dewasa", self.name(id));
        self.log("comes_of_age", Some(id), None, Source { kind: "rule".into(), id: day }, text);
    }

    /// Ibu yang saat ini memenuhi syarat melahirkan beserta ayahnya dan peluang tahunannya.
    /// Syarat: usia 18..=42, menikah dengan pria dewasa hidup, jarak kelahiran terpenuhi, uang rumah tangga ≥ 80.
    fn birth_candidates(&self, day: u64) -> Vec<(NpcId, NpcId, f64)> {
        let yd = self.config.year_days as f64;
        let mut out = vec![];
        for m in self.npcs.values().filter(|n| n.alive && n.gender == "P" && (ADULT..=42).contains(&n.age)).map(|n| n.id) {
            let Some(f) = self.families.spouse(m).filter(|f| self.npcs.get(f).is_some_and(|x| x.alive && x.gender == "L" && x.age >= ADULT)) else { continue };
            let kids = self.children_of(m);
            let youngest = kids.iter().filter_map(|k| self.npcs.get(k)).map(|k| k.born).max();
            if youngest.is_some_and(|b| (day as i64 - b) < (self.config.demography.birth_gap_years * yd) as i64) { continue; }
            if self.money(m) + self.money(f) < self.config.demography.birth_min_money { continue; }
            out.push((m, f, self.config.demography.annual_birth(kids.len(), self.npcs[&m].age)));
        }
        out
    }

    fn births_today(&mut self, day: u64) {
        let yd = self.config.year_days as f64;
        for (m, f, annual) in self.birth_candidates(day) {
            if self.rng.chance(annual / yd) { self.give_birth(m, f, day); }
        }
    }

    /// Proyeksi kelahiran dari keadaan sekarang: (kelahiran yang diharapkan per tahun, ibu yang memenuhi syarat, perempuan usia 18-42).
    /// Dipakai untuk menyetel parameter tanpa menunggu bertahun-tahun simulasi.
    pub fn birth_outlook(&self) -> (f64, usize, usize) {
        let c = self.birth_candidates(self.day());
        let women = self.npcs.values().filter(|n| n.alive && n.gender == "P" && (ADULT..=42).contains(&n.age)).count();
        (c.iter().map(|x| x.2).sum(), c.len(), women)
    }

    fn give_birth(&mut self, mother: NpcId, father: NpcId, day: u64) {
        let id = self.npcs.keys().next_back().copied().unwrap_or(0) + 1;
        if id >= PLAYER_BASE { return; }
        let tick = self.tick;
        let gender = if self.rng.chance(0.5) { "L" } else { "P" };
        let surname = self.npcs[&father].name.split(' ').next_back().unwrap_or("").to_string();
        let first = {
            const MALE: [&str; 8] = ["Arya", "Bayu", "Damar", "Raka", "Satria", "Tirta", "Yoga", "Zaki"];
            const FEMALE: [&str; 8] = ["Alya", "Bella", "Dara", "Kirana", "Nadia", "Salsa", "Tiara", "Zahra"];
            if gender == "L" { MALE[self.rng.below(8)] } else { FEMALE[self.rng.below(8)] }
        };
        let mut mind = hsl_npc::Mind::new(id, &mut self.rng);
        // pewarisan: separuh dari rata-rata orang tua, separuh acak (nilai rancangan; kembaran-studi melaporkan heritabilitas sifat sekitar separuh)
        let (pm, pf) = (self.npcs[&mother].mind.personality.clone(), self.npcs[&father].mind.personality.clone());
        let blend = |own: f64, a: f64, b: f64| clamp01(0.5 * (a + b) / 2.0 + 0.5 * own);
        let own = mind.personality.clone();
        mind.personality = hsl_npc::Personality {
            openness: blend(own.openness, pm.openness, pf.openness), conscientiousness: blend(own.conscientiousness, pm.conscientiousness, pf.conscientiousness),
            extraversion: blend(own.extraversion, pm.extraversion, pf.extraversion), agreeableness: blend(own.agreeableness, pm.agreeableness, pf.agreeableness),
            neuroticism: blend(own.neuroticism, pm.neuroticism, pf.neuroticism),
        };
        let mut values = hsl_moral::Values::random(&mut self.rng, mind.personality.agreeableness, mind.personality.conscientiousness);
        let (vm, vf) = (self.npcs[&mother].values.clone(), self.npcs[&father].values.clone());
        values.empathy = blend(values.empathy, vm.empathy, vf.empathy);
        values.honesty = blend(values.honesty, vm.honesty, vf.honesty);
        values.fairness = blend(values.fairness, vm.fairness, vf.fairness);
        values.loyalty = blend(values.loyalty, vm.loyalty, vf.loyalty);
        values.responsibility = blend(values.responsibility, vm.responsibility, vf.responsibility);
        values.principle = blend(values.principle, vm.principle, vf.principle);
        let attracted = if self.rng.chance(0.06) { "LP".to_string() } else if self.rng.chance(0.04) { gender.to_string() } else if gender == "L" { "P".into() } else { "L".into() };
        let household = self.families.household_of(mother).unwrap_or(0);
        self.npcs.insert(id, Npc {
            id, name: format!("{first} {surname}"), age: 0, born: day as i64, gender: gender.into(), attracted_to: attracted, alive: true,
            health: 1.0, guilt: 0.0, location: format!("home:{household}"), activity: "idle".into(), values, mind,
        });
        self.economy.mint(&eco::npc(id), 0);
        self.families.move_to(id, household);
        let registry: std::collections::BTreeSet<NpcId> = self.npcs.keys().copied().collect();
        let siblings = self.children_of(mother);
        for p in [mother, father] { let _ = self.families.link(&registry, p, id, "parent"); }
        for &s in &siblings {
            let _ = self.families.link(&registry, id, s, "sibling");
            for (from, to) in [(id, s), (s, id)] {
                let mut b = hsl_love::Bond::new(from, to, "family", tick);
                b.affection = 0.5; b.trust = 0.55; b.familiarity = 0.5;
                self.bonds.insert(bond_key(from, to), b);
            }
        }
        for p in [mother, father] {
            for (from, to) in [(p, id), (id, p)] {
                let mut b = hsl_love::Bond::new(from, to, "family", tick);
                b.affection = if from == p { 0.8 } else { 0.55 };
                b.trust = if from == p { 0.8 } else { 0.55 };
                b.familiarity = 0.6;
                self.bonds.insert(bond_key(from, to), b);
            }
        }
        let origin = format!("rule:{day}");
        for p in [mother, father] {
            let mind = &mut self.npcs.get_mut(&p).unwrap().mind;
            mind.emotions.add("joy", 0.5);
            memory::remember(mind, tick, "child_born", Some(id), 0.9, 1.0, &origin);
        }
        self.births += 1;
        let text = format!("{} lahir dari {} dan {}", self.name(id), self.name(mother), self.name(father));
        self.log("birth", Some(id), None, Source { kind: "rule".into(), id: day }, text);
    }

    /// Warisan: harta orang yang meninggal ke pasangan, atau anak-anaknya sama rata, atau kas negara. Hanya bila siklus hidup aktif.
    pub(crate) fn settle_estate(&mut self, id: NpcId) {
        let money = self.money(id);
        if money <= 0 { return; }
        let alive = |w: &World, x: NpcId| w.npcs.get(&x).is_some_and(|n| n.alive && x != id);
        let mut heirs: Vec<NpcId> = self.families.spouse(id).into_iter().filter(|&s| alive(self, s)).collect();
        if heirs.is_empty() { heirs = self.children_of(id).into_iter().filter(|&c| alive(self, c)).collect(); }
        let acct = eco::npc(id);
        if heirs.is_empty() { let _ = self.economy.transfer(&acct, eco::TREASURY, money); return; }
        let each = money / heirs.len() as i64;
        for &h in &heirs { let _ = self.economy.transfer(&acct, &eco::npc(h), each); }
        let rest = self.money(id);
        let _ = self.economy.transfer(&acct, &eco::npc(heirs[0]), rest);
    }

    /// Penanggung biaya hidup anak: orang tua kandung yang masih hidup dan berpenghasilan terbanyak; yatim piatu ditanggung kas negara.
    pub(crate) fn cost_payer(&self, id: NpcId) -> String {
        let parents = self.families.kin.iter().filter(|k| k.relation == "parent" && k.b == id)
            .map(|k| k.a).filter(|p| self.npcs.get(p).is_some_and(|n| n.alive));
        parents.max_by_key(|&p| self.money(p)).map_or(eco::TREASURY.to_string(), eco::npc)
    }

    pub fn population_stats(&self) -> hsl_shared::Value {
        use hsl_shared::{Json, Value};
        let alive: Vec<&Npc> = self.npcs.values().filter(|n| n.alive).collect();
        let bucket = |lo: u32, hi: u32| alive.iter().filter(|n| (lo..=hi).contains(&n.age)).count();
        let mean = alive.iter().map(|n| n.age as f64).sum::<f64>() / alive.len().max(1) as f64;
        let adults = alive.iter().filter(|n| n.age >= ADULT).count();
        Value::obj([
            ("alive", alive.len().to_json()), ("registered", self.npcs.len().to_json()),
            ("births", self.births.to_json()), ("deaths", self.deaths.to_json()),
            ("age_0_17", bucket(0, 17).to_json()), ("age_18_39", bucket(18, 39).to_json()),
            ("age_40_64", bucket(40, 64).to_json()), ("age_65_plus", bucket(65, 200).to_json()),
            ("mean_age", mean.to_json()),
            ("dependency_ratio", ((alive.len() - adults + bucket(65, 200).min(adults)) as f64 / adults.max(1) as f64).to_json()),
            ("year_days", self.config.year_days.to_json()), ("lifecycle", Value::Bool(self.config.lifecycle)),
            ("demography_preset", self.config.demography.preset.to_json()),
            ("expected_births_per_year", self.birth_outlook().0.to_json()),
            ("projected_tfr", (self.birth_outlook().0 / self.birth_outlook().2.max(1) as f64 * 25.0).to_json()),
        ])
    }

    // ---------------- politik ----------------

    fn adults(&self) -> Vec<NpcId> { self.npcs.values().filter(|n| n.alive && n.age >= ADULT).map(|n| n.id).collect() }

    /// Persentil kekayaan 0 (termiskin) .. 1 (terkaya) di antara orang dewasa.
    fn wealth_pct(&self, adults: &[NpcId]) -> BTreeMap<NpcId, f64> {
        let mut by: Vec<(i64, NpcId)> = adults.iter().map(|&i| (self.money(i), i)).collect();
        by.sort();
        let d = (by.len().max(2) - 1) as f64;
        by.iter().enumerate().map(|(r, &(_, i))| (i, r as f64 / d)).collect()
    }

    /// Kebijakan yang diinginkan seseorang: dari kepentingan sendiri (kekayaan) dan nilai (empati, keadilan). Dipakai calon dan pemilih.
    fn preferred_policy(&self, id: NpcId, pct: f64) -> Policy {
        let v = &self.npcs[&id].values;
        let base = Policy::standard();
        Policy {
            tax_rate: (base.tax_rate + 0.15 * (0.5 - pct) + 0.05 * (v.fairness - 0.5)).clamp(0.03, 0.30),
            welfare: (8.0 + 10.0 * (v.empathy - 0.5) + 6.0 * (0.5 - pct)).round().clamp(2.0, 20.0) as i64,
            ..base
        }
    }

    pub(crate) fn politics_day(&mut self, day: u64) {
        // jabatan kosong karena kepala meninggal: pemilu dipercepat
        if let Some(h) = self.politics.head {
            if !self.npcs.get(&h).is_some_and(|n| n.alive) {
                self.politics.head = None;
                self.politics.next_election_day = self.politics.next_election_day.min(day + CAMPAIGN_DAYS + 1);
                let text = format!("{} meninggal; jabatan kepala desa kosong, pemilu dipercepat", self.name(h));
                self.log("office_vacant", Some(h), None, Source { kind: "rule".into(), id: day }, text);
            }
        }
        if self.politics.value_ref.is_empty() { self.record_value_reference(); }
        if self.politics.phase == "idle" && day + CAMPAIGN_DAYS >= self.politics.next_election_day { self.start_campaign(day); }
        else if self.politics.phase == "campaign" && day >= self.politics.next_election_day { self.hold_election(day); }
        if day >= self.politics.last_norm_day + 30 { self.evolve_norms(day); }
    }

    fn start_campaign(&mut self, day: u64) {
        let adults = self.adults();
        if adults.len() < 6 { self.politics.next_election_day = day + TERM_DAYS; return; }
        let pct = self.wealth_pct(&adults);
        let mut scored: Vec<(f64, NpcId)> = adults.iter().map(|&id| {
            let p = &self.npcs[&id].mind.personality;
            let liked = self.bonds.values().filter(|b| b.to == id && b.warmth() > 0.3).count() as f64;
            let standing = (liked / 10.0).min(1.0);
            let incumbent = if self.politics.head == Some(id) { 0.1 } else { 0.0 };
            (0.35 * p.extraversion + 0.25 * p.conscientiousness + 0.2 * p.agreeableness + 0.2 * standing + incumbent + self.rng.range(-0.05, 0.05), id)
        }).collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let cands: Vec<Candidate> = scored.iter().take(3).map(|&(_, id)| Candidate { npc: id, platform: self.preferred_policy(id, pct[&id]) }).collect();
        for c in &cands {
            let text = format!("{} mencalonkan diri (pajak {:.1}%, bantuan {}/hari)", self.name(c.npc), c.platform.tax_rate * 100.0, c.platform.welfare);
            self.log("candidacy", Some(c.npc), None, Source { kind: "rule".into(), id: day }, text);
        }
        self.politics.candidates = cands;
        self.politics.phase = "campaign".into();
    }

    /// Dipanggil tiap petang saat masa kampanye: calon menemui warga di pasar. Informasi menyebar hanya lewat pertemuan nyata.
    pub(crate) fn campaign_round(&mut self) {
        let day = self.day();
        let eid = self.politics.history.len() as u64 + 1;
        let cands = self.politics.candidates.clone();
        for c in cands {
            if !self.npcs.get(&c.npc).is_some_and(|n| n.alive) { continue; }
            self.npcs.get_mut(&c.npc).unwrap().location = "pasar".into();
            let mut audience: Vec<NpcId> = self.npcs.values()
                .filter(|n| n.alive && n.age >= ADULT && n.id != c.npc && n.location == "pasar" && n.activity != "sleep").map(|n| n.id).collect();
            for i in (1..audience.len()).rev() { audience.swap(i, self.rng.below(i + 1)); }
            audience.truncate(8);
            let origin = format!("rule:{day}");
            let tick = self.tick;
            for v in audience {
                let trust = self.bond(v, c.npc).map_or(0.4, |b| b.trust.max(0.2));
                let fact = hsl_npc::Fact {
                    key: format!("kampanye:{eid}:{}", c.npc), domain: "politik".into(), topic: "kampanye".into(), about: Some(c.npc),
                    valence: 0.5, confidence: 0.6, source: "told".into(), from: Some(c.npc), tick, origin: origin.clone(),
                };
                let _ = self.npcs.get_mut(&v).unwrap().mind.learn_fact(fact, trust);
                let mut ctx = Ctx { actor: c.npc, decision: 0, changes: vec![], witnesses: vec![], origin: Some(origin.clone()) };
                self.feel_bond(&mut ctx, v, c.npc, "chat", 0.6);
            }
        }
    }

    fn hold_election(&mut self, day: u64) {
        let eid = self.politics.history.len() as u64 + 1;
        let cands: Vec<Candidate> = self.politics.candidates.iter().filter(|c| self.npcs.get(&c.npc).is_some_and(|n| n.alive)).cloned().collect();
        let tick = self.tick;
        if cands.len() < 2 {
            self.politics.phase = "idle".into();
            self.politics.candidates.clear();
            self.politics.next_election_day = day + CAMPAIGN_DAYS + 1;
            return;
        }
        let voters = self.adults();
        let pct = self.wealth_pct(&voters);
        let mean_money = voters.iter().map(|&v| self.money(v) as f64).sum::<f64>() / voters.len().max(1) as f64;
        let mood = self.metrics()["avg_mood"];
        let incumbent = self.politics.head;
        let perf = clamp11((mean_money - self.politics.baseline_money) / self.politics.baseline_money.max(50.0)) * 0.8
            + clamp11((mood - self.politics.baseline_mood) * 3.0) * 0.5;
        let mut tally: BTreeMap<NpcId, u32> = cands.iter().map(|c| (c.npc, 0)).collect();
        let mut reasons: BTreeMap<String, u32> = BTreeMap::new();
        let mut choice: Vec<(NpcId, NpcId)> = vec![];
        for &v in &voters {
            let n = &self.npcs[&v];
            let turnout = (0.3 + 0.45 * n.mind.personality.conscientiousness + 0.15 * n.mind.personality.extraversion).clamp(0.0, 0.95);
            if !self.rng.chance(turnout) { continue; }
            let pref = self.preferred_policy(v, pct[&v]);
            // komponen tiap calon: [kebijakan, kenal, reputasi, kinerja]
            let comps: Vec<[f64; 4]> = cands.iter().map(|c| {
                let fit = -((pref.tax_rate - c.platform.tax_rate).abs() / 0.15 + (pref.welfare - c.platform.welfare).abs() as f64 / 10.0);
                let warmth = if c.npc == v { 1.0 } else { self.bond(v, c.npc).map_or(0.0, |b| b.warmth()) };
                let rep = (self.npcs[&v].mind.knowledge.values().filter(|f| f.about == Some(c.npc)).map(|f| f.valence * f.confidence).sum::<f64>()).clamp(-1.0, 1.0) * 0.8;
                [fit, warmth, rep, if Some(c.npc) == incumbent { perf } else { 0.0 }]
            }).collect();
            let mean_fit = comps.iter().map(|c| c[0]).sum::<f64>() / comps.len() as f64;
            let noise: Vec<f64> = cands.iter().map(|_| self.rng.range(-0.15, 0.15)).collect();
            let (bi, bu) = comps.iter().enumerate().map(|(i, c)| (i, c.iter().sum::<f64>() + noise[i])).fold((0, f64::MIN), |a, x| if x.1 > a.1 { x } else { a });
            if bu < -1.2 { continue; } // semua calon terlalu jauh dari keinginan: golput
            let c = comps[bi];
            let why = [("kebijakan", c[0] - mean_fit), ("kenal", c[1]), ("reputasi", c[2]), ("kinerja", c[3])].into_iter().fold(("kebijakan", f64::MIN), |a, x| if x.1 > a.1 { x } else { a }).0;
            *reasons.entry(why.into()).or_default() += 1;
            *tally.get_mut(&cands[bi].npc).unwrap() += 1;
            choice.push((v, cands[bi].npc));
        }
        let ballots = choice.len() as u32;
        let winner = tally.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|(&id, _)| id).unwrap();
        let platform = cands.iter().find(|c| c.npc == winner).unwrap().platform.clone();
        let origin = format!("rule:{day}");
        for &(v, c) in &choice {
            let mind = &mut self.npcs.get_mut(&v).unwrap().mind;
            let about = if v == winner { None } else { Some(winner) };
            if c == winner { mind.emotions.add("joy", 0.1); memory::remember(mind, tick, "candidate_won", about, 0.3, 0.4, &origin); }
            else { mind.emotions.add("anger", 0.05); memory::remember(mind, tick, "candidate_lost", about, -0.2, 0.4, &origin); }
        }
        for c in &cands {
            let mind = &mut self.npcs.get_mut(&c.npc).unwrap().mind;
            if c.npc == winner { mind.emotions.add("joy", 0.4); memory::remember(mind, tick, "won_election", None, 0.8, 0.9, &origin); }
            else { mind.emotions.add("sadness", 0.2); memory::remember(mind, tick, "lost_election", None, -0.6, 0.8, &origin); }
        }
        let old = self.politics.policy.clone();
        self.politics.policy = Policy { tax_rate: platform.tax_rate, welfare: platform.welfare, ..old.clone() };
        self.politics.head = Some(winner);
        self.politics.term_start_day = day;
        self.politics.baseline_money = mean_money;
        self.politics.baseline_mood = mood;
        self.politics.next_election_day = day + TERM_DAYS;
        self.politics.phase = "idle".into();
        self.politics.candidates.clear();
        self.politics.history.push(Election { id: eid, day, eligible: voters.len() as u32, ballots, incumbent, winner: Some(winner), tally: tally.clone(), reasons });
        let text = format!("Pemilu {eid}: {} terpilih ({} dari {} suara, partisipasi {:.0}%); pajak {:.1}%→{:.1}%, bantuan {}→{}",
            self.name(winner), tally[&winner], ballots, 100.0 * ballots as f64 / voters.len().max(1) as f64, old.tax_rate * 100.0, platform.tax_rate * 100.0, old.welfare, platform.welfare);
        self.log("election", Some(winner), None, Source { kind: "rule".into(), id: day }, text);
    }

    const NORM_MAP: [(&'static str, &'static str); 6] = [("harm", "empathy"), ("deception", "honesty"), ("unfairness", "fairness"), ("betrayal", "loyalty"), ("neglect", "responsibility"), ("care", "empathy")];

    fn value_means(&self) -> BTreeMap<String, f64> {
        let adults = self.adults();
        let n = adults.len().max(1) as f64;
        let get = |k: &str, v: &hsl_moral::Values| match k { "empathy" => v.empathy, "honesty" => v.honesty, "fairness" => v.fairness, "loyalty" => v.loyalty, _ => v.responsibility };
        ["empathy", "honesty", "fairness", "loyalty", "responsibility"].iter()
            .map(|k| (k.to_string(), adults.iter().map(|i| get(k, &self.npcs[i].values)).sum::<f64>() / n)).collect()
    }

    fn record_value_reference(&mut self) {
        self.politics.value_ref = self.value_means();
        self.politics.last_norm_day = self.day();
        self.politics.baseline_money = { let a = self.adults(); a.iter().map(|&i| self.money(i) as f64).sum::<f64>() / a.len().max(1) as f64 };
        self.politics.baseline_mood = self.metrics()["avg_mood"];
    }

    /// Norma mengikuti nilai warga: tiap 30 hari bergerak 20% menuju (norma awal + 0,8 × selisih rata-rata nilai orang dewasa dari acuan).
    /// Tanpa pergantian generasi nilai warga tetap, sehingga norma nyaris tidak bergeser; model ini sengaja sederhana (konformitas saja).
    fn evolve_norms(&mut self, day: u64) {
        self.politics.last_norm_day = day;
        let now = self.value_means();
        let init = &self.config.norms;
        let mut moved = vec![];
        for (nk, vk) in Self::NORM_MAP {
            let shift = now[vk] - self.politics.value_ref[vk];
            let initial = match nk { "harm" => init.harm, "deception" => init.deception, "unfairness" => init.unfairness, "betrayal" => init.betrayal, "neglect" => init.neglect, _ => init.care };
            let cur = match nk { "harm" => &mut self.norms.harm, "deception" => &mut self.norms.deception, "unfairness" => &mut self.norms.unfairness, "betrayal" => &mut self.norms.betrayal, "neglect" => &mut self.norms.neglect, _ => &mut self.norms.care };
            let target = clamp01(initial + 0.8 * shift);
            let next = *cur + 0.2 * (target - *cur);
            if (next - *cur).abs() >= 0.002 { moved.push(format!("{nk} {:.3}→{:.3}", *cur, next)); }
            *cur = next;
        }
        if !moved.is_empty() {
            let text = format!("Norma bergeser: {}", moved.join(", "));
            self.log("norm_shift", None, None, Source { kind: "rule".into(), id: day }, text);
        }
    }
}
