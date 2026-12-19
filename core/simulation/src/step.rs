//! Jam simulasi: lokasi, keputusan, peristiwa, dan aturan harian.
use crate::actions::Ctx;
use crate::world::*;
use hsl_economy as eco;
use hsl_events::{Metrics, Occurrence, Subject};
use hsl_npc::{memory, Fact};
use hsl_shared::{clamp01, clamp11, NpcId};
use std::collections::BTreeMap;

impl World {
    /// Maju sejumlah jam simulasi.
    pub fn step(&mut self, hours: u64) {
        for _ in 0..hours { self.step_hour(); }
    }

    fn step_hour(&mut self) {
        self.tick += 1;
        let hour = self.hour();
        let alive: Vec<NpcId> = self.npcs.values().filter(|n| n.alive).map(|n| n.id).collect();
        if hour % 6 == 0 {
            let day = self.day();
            let season = ((day % 60) as f64 - 30.0).abs() / 30.0; // gelombang segitiga 0..1
            let r = self.weather.rainfall;
            self.weather.rainfall = clamp01(r + (0.25 + 0.55 * season - r) * 0.25 + self.rng.range(-0.18, 0.18));
            self.run_events(&alive);
        }
        for &id in &alive {
            let n = self.npcs.get_mut(&id).unwrap();
            n.mind.tick(1.0);
        }
        if hour % 3 == 2 || self.tick == 1 || hour == 8 || hour == 16 { self.relocate(&alive); }
        // anak (< 18 tahun) tidak mengambil keputusan dan tidak menjadi sasaran interaksi dewasa
        let adults: Vec<NpcId> = alive.iter().copied().filter(|id| self.npcs[id].age >= crate::society::ADULT).collect();
        let mut at: BTreeMap<String, Vec<NpcId>> = BTreeMap::new();
        for &id in &adults { at.entry(self.npcs[&id].location.clone()).or_default().push(id); }
        let mut order = adults.clone();
        for i in (1..order.len()).rev() { order.swap(i, self.rng.below(i + 1)); }
        for id in order {
            if !self.npcs[&id].alive { continue; }
            let present = at[&self.npcs[&id].location].clone();
            self.act(id, &present);
        }
        if self.config.politics && self.politics.phase == "campaign" && hour == 18 { self.campaign_round(); }
        if !self.players.is_empty() { self.npc_approaches(); }
        if hour == 0 { self.end_of_day(); }
    }

    fn relocate(&mut self, alive: &[NpcId]) {
        let (hour, day) = (self.hour(), self.day());
        let closed = self.tick < self.weather.outdoor_closed_until;
        for &id in alive {
            let home = format!("home:{}", self.families.household_of(id).unwrap_or(0));
            let p = self.npcs[&id].mind.personality.extraversion;
            let loc = if self.npcs[&id].age < crate::society::ADULT {
                if (9..17).contains(&hour) && !closed && self.rng.chance(0.4) { "taman".to_string() } else { home }
            } else if !(6..22).contains(&hour) {
                home
            } else if let Some(j) = self.careers.jobs.get(&id).filter(|_| (8..16).contains(&hour) && day % 7 < 5) {
                format!("work:{}", j.employer)
            } else if let Some(&g) = self.groups.of(id).first().filter(|_| day % 7 >= 5 && (9..18).contains(&hour)) {
                format!("group:{g}")
            } else if self.rng.chance(0.3 + 0.55 * p) {
                if closed { "warkop".into() } else { ["taman", "pasar", "warkop"][self.rng.below(3)].to_string() }
            } else {
                home
            };
            self.npcs.get_mut(&id).unwrap().location = loc;
        }
    }

    pub fn metrics(&self) -> Metrics {
        let alive: Vec<&Npc> = self.npcs.values().filter(|n| n.alive).collect();
        let count = alive.len().max(1) as f64;
        let trust_n = self.bonds.len().max(1) as f64;
        let biz: i64 = self.careers.employers.keys().map(|&e| self.economy.balance(&eco::business(e))).sum();
        [
            ("day", self.day() as f64),
            ("rainfall", self.weather.rainfall),
            ("avg_mood", alive.iter().map(|n| n.mind.emotions.mood()).sum::<f64>() / count),
            ("avg_trust", self.bonds.values().map(|b| b.trust).sum::<f64>() / trust_n),
            ("unemployment", 1.0 - self.careers.jobs.len() as f64 / count),
            ("price_index", self.economy.price_index),
            ("business_cash", biz as f64 / self.initial_business_cash.max(1) as f64),
        ].into_iter().map(|(k, v)| (k.to_string(), v)).collect()
    }

    fn subjects(&self, alive: &[NpcId]) -> Vec<Subject> {
        alive.iter().map(|&id| {
            let n = &self.npcs[&id];
            let metrics = [
                ("health", n.health), ("energy", n.mind.needs.energy), ("stress", n.mind.emotions.stress), ("social", n.mind.needs.social),
                ("money", self.money(id) as f64), ("employed", self.careers.jobs.contains_key(&id) as u8 as f64),
                ("performance", self.careers.jobs.get(&id).map_or(0.0, |j| j.performance)), ("age_factor", (n.age as f64 - 40.0).max(0.0) / 30.0),
            ].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
            Subject { id, metrics }
        }).collect()
    }

    fn run_events(&mut self, alive: &[NpcId]) {
        let mut defs = self.config.event_defs();
        if !self.players.is_empty() { defs.extend(crate::player::player_event_defs()); }
        let metrics = self.metrics();
        let mut subjects = self.subjects(alive);
        subjects.extend(self.player_subjects(alive.len()));
        let tick = self.tick;
        let fired = self.event_state.step(&defs, &metrics, &subjects, tick, &mut self.rng);
        for o in fired {
            self.apply_event(&o, alive);
            self.event_log.push(o);
        }
    }

    fn apply_event(&mut self, o: &Occurrence, alive: &[NpcId]) {
        let src = Source { kind: "event".into(), id: o.uid };
        let text = match o.subject { Some(s) => format!("{}: {}", self.name(s), o.title), None => o.title.clone() };
        self.log("event", o.subject, None, src, text);
        let player_subject = o.subject.filter(|s| self.players.contains_key(s));
        // peristiwa tentang pemain menimpa NPC yang sudah mengetahui perilaku pemain, bukan semua orang
        let targets: Vec<NpcId> = match (player_subject, o.subject) {
            (Some(p), _) => {
                let positive = o.effects.iter().any(|e| e.value > 0.0 && (e.key == "regard" || e.key == "approach_thank"));
                let (neg, pos) = self.holders_by_sign(p);
                if positive { pos } else { neg }
            }
            (_, Some(s)) => vec![s],
            _ => alive.to_vec(),
        };
        let tick = self.tick;
        let origin = format!("event:{}", o.uid);
        let mut tone = 0.0;
        for e in &o.effects {
            let v = e.value;
            match e.key.as_str() {
                "outdoor_closed" => self.weather.outdoor_closed_until = o.end,
                "demand" => self.weather.demand = (self.weather.demand + v).clamp(0.5, 1.5),
                "price" => self.economy.price_index = (self.economy.price_index * (1.0 + v)).clamp(0.7, 2.0),
                "regard" if player_subject.is_some() => {
                    let p = player_subject.unwrap();
                    let mut ctx = Ctx { actor: p, decision: 0, changes: vec![], witnesses: vec![], origin: Some(origin.clone()) };
                    for &h in &targets { self.feel_bond(&mut ctx, h, p, if v > 0.0 { "gift_received" } else { "insulted" }, v.abs()); }
                }
                "approach_argue" | "approach_thank" if player_subject.is_some() => {
                    let p = player_subject.unwrap();
                    let kind = if e.key == "approach_argue" { "argue" } else { "thank" };
                    let mut chosen = targets.clone();
                    chosen.retain(|h| !self.approaches.iter().any(|a| a.npc == *h && a.player == p && a.status == "pending"));
                    for &h in chosen.iter().take(v as usize) { self.create_approach(h, p, kind, &format!("event:{}", o.uid)); }
                }
                "layoff" => {
                    let mut jobs: Vec<(NpcId, f64)> = self.careers.jobs.iter().map(|(&n, j)| (n, j.performance)).collect();
                    jobs.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
                    let count = (v as usize).max(alive.len() / 33).min(jobs.len());
                    for &(n, _) in jobs.iter().take(count) { self.lose_job(n, &origin, o.uid); }
                }
                _ => {
                    for &id in &targets {
                        let money = self.money(id);
                        let n = self.npcs.get_mut(&id).unwrap();
                        match e.key.as_str() {
                            "safety" | "purpose" | "social" | "fun" | "energy" => n.mind.needs.add(&e.key, v),
                            "mood_fun" => n.mind.needs.add("fun", v),
                            "joy" | "fear" | "stress" | "sadness" | "anger" => n.mind.emotions.add(&e.key, v * (0.6 + 0.8 * n.mind.personality.neuroticism)),
                            "health" => n.health = clamp01(n.health + v * self.rng.range(0.5, 1.5)),
                            "money" => self.economy.mint(&eco::npc(id), v as i64),
                            "damage" => { self.economy.burn(&eco::npc(id), (v as i64).min(money / 5)); }
                            "promotion" => self.careers.promote(id),
                            _ => {}
                        }
                    }
                    if ["safety", "joy", "purpose", "fun", "money"].contains(&e.key.as_str()) { tone += v.signum(); }
                    if ["fear", "stress", "sadness", "health", "damage", "anger"].contains(&e.key.as_str()) { tone -= 1.0; }
                }
            }
        }
        // hanya yang mengalami/mendengar langsung yang tahu
        let policy = o.effects.iter().any(|e| e.key == "policy_news");
        let topic = if policy { "subsidi".to_string() } else { o.def.clone() };
        for &id in &targets {
            if policy && !self.rng.chance(0.3) { continue; }
            let n = self.npcs.get_mut(&id).unwrap();
            let valence = if policy { clamp11((n.mind.personality.openness - 0.5) * 2.0 + if money_low(&self.economy, id) { 0.6 } else { -0.2 }) } else { clamp11(tone * 0.5) };
            memory::remember(&mut n.mind, tick, &format!("event:{}", o.def), None, valence, if o.subject.is_some() { 0.7 } else { 0.5 }, &origin);
            let domain = match o.category.as_str() { "economy" => "ekonomi", "community" => "sosial", _ if policy => "politik", "personal" => "keluarga", _ => "sosial" };
            let fact = Fact {
                key: if o.subject.is_some() { format!("{topic}:{id}") } else { format!("{topic}:{}", o.uid) },
                domain: domain.into(), topic: topic.clone(), about: o.subject, valence, confidence: 0.95,
                source: "experience".into(), from: None, tick, origin: origin.clone(),
            };
            let _ = n.mind.learn_fact(fact, 1.0);
        }
    }

    fn lose_job(&mut self, id: NpcId, origin: &str, event: u64) {
        if !self.careers.fire(id) { return; }
        let tick = self.tick;
        let m = &mut self.npcs.get_mut(&id).unwrap().mind;
        m.needs.add("safety", -0.4);
        m.emotions.add("stress", 0.3);
        m.emotions.add("sadness", 0.2);
        memory::remember(m, tick, "lost_job", None, -0.9, 0.95, origin);
        let _ = m.learn_fact(Fact { key: format!("pekerjaan:{id}"), domain: "pekerjaan".into(), topic: "pekerjaan".into(), about: Some(id), valence: -0.8, confidence: 1.0, source: "experience".into(), from: None, tick, origin: origin.into() }, 1.0);
        let source = if event > 0 { Source { kind: "event".into(), id: event } } else { Source { kind: "rule".into(), id: self.day() } };
        let text = format!("{} kehilangan pekerjaan", self.name(id));
        self.log("lost_job", Some(id), None, source, text);
    }

    fn end_of_day(&mut self) {
        let day = self.day();
        let ids: Vec<NpcId> = self.npcs.values().filter(|n| n.alive).map(|n| n.id).collect();
        let employers: Vec<u32> = self.careers.employers.keys().copied().collect();
        let mut forgotten = 0;
        for &id in &ids {
            let tick = self.tick;
            let n = self.npcs.get_mut(&id).unwrap();
            forgotten += memory::consolidate(&mut n.mind, tick).forgotten;
            n.guilt *= 0.85;
            n.health = clamp01(n.health + 0.025 * n.mind.needs.food);
            let dead = n.health <= 0.04;
            let adult = n.age >= crate::society::ADULT;
            // biaya hidup (anak ditanggung orang tua, atau kas negara bila yatim piatu)
            let shop = employers[self.rng.below(employers.len())];
            let cost = (9.0 * self.economy.price_index).round() as i64;
            let payer = if adult { eco::npc(id) } else { self.cost_payer(id) };
            let paid = self.economy.transfer(&payer, &eco::business(shop), cost).is_ok();
            if !paid && adult { self.npcs.get_mut(&id).unwrap().mind.needs.add("safety", -0.2); }
            // pajak progresif dan bantuan sosial (hanya dewasa); angka dari kebijakan yang berlaku
            let money = self.money(id);
            let pol = if self.config.politics { self.politics.policy.clone() } else { crate::society::Policy::standard() };
            if !adult {}
            else if money > pol.tax_free { let _ = self.economy.transfer(&eco::npc(id), eco::TREASURY, ((money - pol.tax_free) as f64 * pol.tax_rate) as i64); }
            else if money < pol.welfare_line { let _ = self.economy.transfer(eco::TREASURY, &eco::npc(id), pol.welfare); }
            if let Some(j) = self.careers.jobs.get(&id).cloned() {
                if j.performance > 0.68 && self.tick - j.since > 240 && j.level < 3 && self.rng.chance(0.03) {
                    self.careers.promote(id);
                    let text = format!("{} naik jabatan", self.name(id));
                    self.log("promotion", Some(id), None, Source { kind: "rule".into(), id: day }, text);
                } else if j.performance < 0.3 && self.rng.chance(0.1) {
                    self.lose_job(id, &format!("rule:{day}"), 0);
                }
            }
            if dead { self.die(id, day); }
        }
        for b in self.bonds.values_mut() {
            let n = self.npcs.get(&b.from).map_or(0.5, |n| n.mind.personality.neuroticism);
            b.decay_with(1.0, n);
        }
        // pasar luar: permintaan lemah/kuat mengurangi atau menambah kas usaha
        for &e in &employers {
            let acct = eco::business(e);
            let cash = self.economy.balance(&acct);
            let delta = (cash as f64 * 0.04 * (self.weather.demand - 1.0)) as i64;
            if delta > 0 { self.economy.mint(&acct, delta); } else { self.economy.burn(&acct, -delta); }
            if self.economy.balance(&acct) < self.initial_business_cash / (4 * employers.len() as i64) {
                let t = self.economy.balance(eco::TREASURY) / 4;
                let _ = self.economy.transfer(eco::TREASURY, &acct, t);
            }
        }
        // bagi hasil: kelebihan kas usaha kembali ke pekerja dan kas negara agar uang berputar
        let base = self.initial_business_cash / employers.len() as i64;
        for &e in &employers {
            let acct = eco::business(e);
            let share = (self.economy.balance(&acct) - base).max(0) / 5;
            let staff: Vec<NpcId> = self.careers.jobs.iter().filter(|(_, j)| j.employer == e).map(|(&id, _)| id).collect();
            let each = share / 2 / staff.len().max(1) as i64;
            for id in staff { let _ = self.economy.transfer(&acct, &eco::npc(id), each); }
            let _ = self.economy.transfer(&acct, eco::TREASURY, share / 2);
        }
        let treasury = self.economy.balance(eco::TREASURY);
        let reserve = ids.len() as i64 * 60;
        if treasury > reserve {
            let share = (treasury - reserve) / employers.len() as i64;
            for &e in &employers { let _ = self.economy.transfer(eco::TREASURY, &eco::business(e), share); }
        }
        self.weather.demand += (1.0 - self.weather.demand) * 0.15;
        self.economy.price_index += (1.0 - self.economy.price_index) * 0.04;
        if self.config.lifecycle { self.lifecycle_day(day); }
        if self.config.politics { self.politics_day(day); }
        let m = self.metrics();
        let partners = self.bonds.values().filter(|b| self.npcs.contains_key(&b.to) && (b.context == "partner" || b.context == "spouse")).count() as u64 / 2;
        let since = self.tick - 24;
        self.history.push(DayStat {
            day, avg_mood: m["avg_mood"], avg_trust: m["avg_trust"], unemployment: m["unemployment"], price_index: m["price_index"],
            posts: self.platform.posts.values().filter(|p| p.tick > since).count() as u64,
            interactions: std::mem::take(&mut self.interactions_today),
            events: self.event_log.iter().filter(|e| e.start > since).count() as u64,
            partners, forgotten,
        });
    }

    /// NPC meninggal tetap terdaftar (riwayat sah), tetapi keluar dari peran aktif.
    pub(crate) fn die(&mut self, id: NpcId, day: u64) {
        let tick = self.tick;
        self.deaths += 1;
        if self.config.lifecycle { self.settle_estate(id); }
        self.npcs.get_mut(&id).unwrap().alive = false;
        self.careers.fire(id);
        for g in self.groups.groups.values_mut() { g.members.remove(&id); }
        if let Some(s) = self.families.spouse(id) { self.families.divorce(id, s); }
        for b in self.bonds.values_mut() {
            if (b.from == id || b.to == id) && (b.context == "partner" || b.context == "spouse") { b.context = "ex".into(); }
        }
        let mourners: Vec<NpcId> = self.bonds.values().filter(|b| b.to == id && b.warmth() > 0.2).map(|b| b.from).collect();
        for m in mourners {
            if !self.npcs[&m].alive { continue; }
            let t = temperament(&self.npcs[&m].mind.personality);
            let origin = format!("rule:{day}");
            if let Some(b) = self.bonds.get_mut(&bond_key(m, id)) { let _ = b.apply("lost", 1.0, &t, tick, &origin); }
            let mind = &mut self.npcs.get_mut(&m).unwrap().mind;
            mind.emotions.add("sadness", 0.6);
            memory::remember(mind, tick, "bereavement", Some(id), -0.9, 1.0, &origin);
        }
        let text = format!("{} meninggal dunia", self.name(id));
        self.log("death", Some(id), None, Source { kind: "rule".into(), id: day }, text);
    }
}

fn money_low(e: &eco::Economy, id: NpcId) -> bool { e.balance(&eco::npc(id)) < 100 }
