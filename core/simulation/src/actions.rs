//! Menyusun pilihan yang dapat diamati NPC, meminta keputusan, lalu menjalankan akibatnya.
use crate::world::*;
use hsl_economy as eco;
use hsl_love::Bond;
use hsl_moral::{Act, Situation, Verdict};
use hsl_npc::{memory, Fact};
use hsl_shared::{clamp01, clamp11, NpcId};
use hsl_social::Post;
use std::collections::VecDeque;

/// Pasangan nama→bobot tanpa alokasi, terurut menurut kunci (sama seperti BTreeMap pada `Candidate`; urutan memengaruhi bit hasil).
#[derive(Clone, Copy)]
pub(crate) struct Pairs { a: [(&'static str, f64); 4], n: usize }

impl Pairs {
    fn new(v: &[(&'static str, f64)]) -> Pairs {
        assert!(v.len() <= 4, "kandidat memuat paling banyak 4 pasangan");
        let mut p = Pairs { a: [("", 0.0); 4], n: 0 };
        for &(k, x) in v {
            let mut at = p.n;
            while at > 0 && p.a[at - 1].0 > k { p.a[at] = p.a[at - 1]; at -= 1; }
            p.a[at] = (k, x);
            p.n += 1;
        }
        p
    }
    fn iter(&self) -> impl Iterator<Item = (&str, f64)> { self.a[..self.n].iter().copied() }
}

/// Kandidat ringan (Tahap 8): isi sama dengan `hsl_npc::Candidate` tetapi tanpa String/peta (profil: ±40% waktu di alokasi).
#[derive(Clone, Copy)]
pub(crate) struct Lite { pub action: &'static str, pub target: Option<NpcId>, goal: &'static str, base: f64, pub affinity: f64, pub moral: f64, gains: Pairs, traits: Pairs, moods: Pairs }

impl hsl_npc::Cand for Lite {
    fn action(&self) -> &str { self.action }
    fn target(&self) -> Option<NpcId> { self.target }
    fn goal(&self) -> &str { self.goal }
    fn gains(&self) -> impl Iterator<Item = (&str, f64)> { self.gains.iter() }
    fn traits(&self) -> impl Iterator<Item = (&str, f64)> { self.traits.iter() }
    fn moods(&self) -> impl Iterator<Item = (&str, f64)> { self.moods.iter() }
    fn affinity(&self) -> f64 { self.affinity }
    fn moral(&self) -> f64 { self.moral }
    fn base(&self) -> f64 { self.base }
}

pub(crate) fn cand(action: &'static str, target: Option<NpcId>, goal: &'static str, base: f64, gains: &[(&'static str, f64)], traits: &[(&'static str, f64)], moods: &[(&'static str, f64)]) -> Lite {
    Lite { action, target, goal, base, affinity: 0.0, moral: 0.0, gains: Pairs::new(gains), traits: Pairs::new(traits), moods: Pairs::new(moods) }
}

struct Option_ { c: Lite, verdict: Option<Verdict> }

/// Konteks satu keputusan yang sedang dijalankan.
pub(crate) struct Ctx { pub actor: NpcId, pub decision: u64, pub changes: Vec<String>, pub witnesses: Vec<NpcId>, pub origin: Option<String> }

impl Ctx {
    pub(crate) fn origin(&self) -> String { self.origin.clone().unwrap_or_else(|| format!("decision:{}", self.decision)) }
}

impl World {
    pub(crate) fn bond(&self, a: NpcId, b: NpcId) -> Option<&Bond> { self.bonds.pair(a, b) }

    pub(crate) fn romantic_ok(&self, a: NpcId, b: NpcId) -> bool {
        let x = &self.npcs[&a];
        // pihak kedua bisa NPC atau pemain
        let (y_age, y_gender) = match (self.npcs.get(&b), self.players.get(&b)) {
            (Some(y), _) => (y.age, y.gender.clone()),
            (_, Some(p)) => (p.age, p.gender.clone()),
            _ => return false,
        };
        x.age >= 18 && y_age >= 18 && x.attracted_to.contains(&y_gender) && self.families.relation(a, b).is_none_or(|r| r == "spouse")
    }

    /// Kecocokan tetap per pasangan berarah, agar ketertarikan tidak seragam.
    pub(crate) fn chemistry(&self, a: NpcId, b: NpcId) -> f64 {
        let h = hsl_shared::Rng::new(self.config.seed ^ ((a as u64) << 32 | b as u64)).f();
        // pemain tidak punya kepribadian: kemiripan netral
        let similar = match (self.npcs.get(&a), self.npcs.get(&b)) {
            (Some(x), Some(y)) => { let (p, q) = (&x.mind.personality, &y.mind.personality); 1.0 - ((p.openness - q.openness).abs() + (p.extraversion - q.extraversion).abs()) / 2.0 }
            _ => 0.5,
        };
        0.9 * h + 0.1 * similar
    }

    pub(crate) fn judge(&self, actor: NpcId, target: Option<NpcId>, act: Act, witnesses: usize) -> Verdict {
        let n = &self.npcs[&actor];
        let bond = target.and_then(|t| self.bond(actor, t));
        let need = clamp01((40 - self.money(actor)) as f64 / 40.0).max(clamp01((0.35 - n.mind.needs.food) * 3.0));
        let s = Situation {
            need,
            provocation: clamp01(bond.map_or(0.0, |b| b.resentment) + 0.4 * n.mind.emotions.anger),
            closeness: bond.map_or(0.0, Bond::warmth),
            witnesses: witnesses as u32,
        };
        hsl_moral::evaluate(&n.values, &act, &self.norms, &s)
    }

    fn social_targets(&mut self, actor: NpcId, present: &[NpcId]) -> Vec<NpcId> {
        let mut rest: Vec<NpcId> = present.iter().copied().filter(|&t| t != actor && self.npcs[&t].alive && self.npcs[&t].activity != "sleep").collect();
        let partner = self.partner_of(actor);
        // skor dihitung sekali per calon (sebelumnya di dalam pembanding: O(n log n) pencarian ikatan)
        let mut keyed: Vec<(f64, NpcId)> = rest.iter().map(|&t| (if Some(t) == partner { 3.0 } else { self.bond(actor, t).map_or(0.0, |x| x.warmth().abs() + x.attraction * 0.5 + x.familiarity * 0.2) }, t)).collect();
        keyed.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        rest = keyed.into_iter().map(|x| x.1).collect();
        let mut out: Vec<NpcId> = rest.drain(..rest.len().min(3)).collect();
        // satu orang acak agar bisa berkenalan
        if !rest.is_empty() { out.push(rest[self.rng.below(rest.len())]); }
        out
    }

    fn options(&mut self, id: NpcId, present: &[NpcId]) -> Vec<Option_> {
        let targets = self.social_targets(id, present);
        let n = &self.npcs[&id];
        let (hour, day, money) = (self.hour(), self.day(), self.money(id));
        let night = !(6..22).contains(&hour);
        let evening = if (17..22).contains(&hour) { 0.4 } else { 0.0 };
        let meal = [7, 12, 19].contains(&hour);
        let price = (3.0 * self.economy.price_index).round() as i64;
        let poverty = clamp01((40 - money) as f64 / 40.0);
        // kesenjangan kedewasaan: pelanggaran lebih menarik bagi yang muda (usia 19 → 1, usia 50+ → 0)
        let youth = clamp01((50.0 - n.age as f64) / 30.0);
        let witnesses = present.len().saturating_sub(2);
        let partner = self.partner_of(id);
        let mut v: Vec<Lite> = vec![
            cand("sleep", None, "", if night { 0.9 } else { -0.45 }, &[("energy", 0.9)], &[], &[("sadness", 0.2)]),
            cand("leisure", None, "", 0.05, &[("fun", 0.6)], &[("openness", 0.3)], &[("stress", 0.4)]),
            cand("study", None, "growth", -0.2, &[("purpose", 0.4)], &[("openness", 0.8), ("conscientiousness", 0.4)], &[]),
        ];
        if money >= price { v.push(cand("eat", None, "", if meal { 0.25 } else { -0.1 }, &[("food", 0.9)], &[], &[])); }
        else { v.push(cand("forage", None, "", -0.15, &[("food", 0.45)], &[], &[])); }
        if let Some(job) = self.careers.jobs.get(&id) {
            if (8..16).contains(&hour) && day % 7 < 5 && n.location == format!("work:{}", job.employer) {
                v.push(cand("work", None, "stability", 0.75 + 0.3 * poverty, &[("purpose", 0.35)], &[("conscientiousness", 0.8)], &[("sadness", -0.3)]));
            }
        } else if (8..17).contains(&hour) {
            v.push(cand("job_seek", None, "stability", 0.15 + 0.5 * poverty, &[("purpose", 0.4), ("safety", 0.3)], &[("conscientiousness", 0.6)], &[("stress", 0.2)]));
        }
        if self.groups.of(id).is_empty() && !night {
            v.push(cand("join_group", None, "friendship", -0.3, &[("social", 0.35)], &[("extraversion", 0.3), ("openness", 0.4)], &[]));
        }
        if !night && self.platform.accounts.contains_key(&id) {
            v.push(cand("browse", None, "", -0.05 + evening, &[("fun", 0.25), ("social", 0.2)], &[("openness", 0.3)], &[("sadness", 0.2)]));
            if !n.mind.knowledge.is_empty() {
                v.push(cand("post", None, "", -0.2 + evening, &[("social", 0.3), ("purpose", 0.1)], &[("extraversion", 0.45)], &[("anger", 0.5), ("joy", 0.2), ("fear", 0.3)]));
            }
        }
        let mut out: Vec<Option_> = v.drain(..).map(|c| Option_ { c, verdict: None }).collect();

        for t in targets {
            let o = &self.npcs[&t];
            let b = self.bond(id, t);
            let warmth = b.map_or(0.0, Bond::warmth);
            let resent = b.map_or(0.0, |b| b.resentment);
            let chem = self.chemistry(id, t);
            let attraction = b.map_or(0.0, |b| b.attraction);
            let mut list: Vec<(Lite, Option<Act>)> = Vec::new();
            let act = |name: &str, harm: f64, deception: f64, unfairness: f64, betrayal: f64, care: f64| Act { name: name.into(), harm, deception, unfairness, betrayal, care, neglect: 0.0 };
            list.push((cand("chat", Some(t), "friendship", -0.05, &[("social", 0.55), ("fun", 0.15)], &[("extraversion", 0.35)], &[("anger", -0.5)]), None));
            if n.mind.knowledge.values().any(|f| f.about != Some(t)) {
                list.push((cand("gossip", Some(t), "", 0.0, &[("social", 0.4), ("fun", 0.2)], &[("extraversion", 0.3), ("conscientiousness", -0.5)], &[("fear", 0.3), ("anger", 0.3)]), Some(act("gossip", 0.15, 0.1, 0.05, 0.1, 0.0))));
            }
            // saldo orang lain tidak terlihat: hanya tanda lapar yang tampak, atau kabar PHK yang sudah diketahui
            let heard_jobless = n.mind.knowledge.get(&format!("pekerjaan:{t}")).is_some_and(|f| f.valence < 0.0);
            if money >= 25 && (o.mind.needs.food < 0.45 || heard_jobless) {
                list.push((cand("help", Some(t), "friendship", -0.1, &[("purpose", 0.45), ("social", 0.2)], &[("agreeableness", 1.2)], &[]), Some(act("help", 0.0, 0.0, 0.0, 0.0, 0.85))));
            }
            if o.mind.emotions.sadness > 0.25 || o.mind.emotions.stress > 0.4 {
                list.push((cand("comfort", Some(t), "friendship", -0.05, &[("purpose", 0.3), ("social", 0.3)], &[("agreeableness", 1.0)], &[]), Some(act("comfort", 0.0, 0.0, 0.0, 0.0, 0.9))));
            }
            if money >= 80 && warmth > 0.35 {
                list.push((cand("gift", Some(t), "friendship", -0.45, &[("social", 0.3)], &[("agreeableness", 0.6)], &[("joy", 0.3)]), Some(act("gift", 0.0, 0.0, 0.0, 0.0, 0.5))));
            }
            if self.romantic_ok(id, t) && (chem > 0.55 || attraction > 0.3) {
                let cheating = partner.is_some_and(|p| p != t);
                // keinginan berkeluarga (hanya bila siklus hidup aktif): pasangan beda jenis dengan perempuan subur ingin menikah dan beranak
                let wish = if self.config.lifecycle && self.can_have_children(id, t) { 0.35 } else { 0.0 };
                let romance = |name: &'static str, base: f64, social: f64| cand(name, Some(t), "romance", base + 0.5 * (chem - 0.6) + 0.6 * attraction, &[("social", social), ("fun", 0.2)], &[("extraversion", 0.4)], &[("joy", 0.2)]);
                let wrong = |name: &str| cheating.then(|| act(name, 0.3, 0.7, 0.3, 0.95, 0.0));
                let flirted = b.is_some_and(|b| b.history.iter().any(|h| h.cause == "flirt_given" && self.tick.saturating_sub(h.tick) < 48));
                if !flirted { list.push((romance("flirt", -0.7, 0.35), wrong("flirt"))); }
                if let Some(b) = b {
                    // paling sering sekali per tiga hari, sore hari
                    let recently = b.history.iter().any(|h| h.cause == "date" && self.tick.saturating_sub(h.tick) < 72);
                    if evening > 0.0 && !recently && (b.context == "partner" || b.context == "spouse" || (b.attraction > 0.3 && b.familiarity > 0.2)) {
                        list.push((romance("date", -0.45, 0.5), wrong("date")));
                    }
                    if partner.is_none() && b.attraction > 0.4 && b.affection > 0.35 {
                        list.push((romance("ask_partner", -0.35 + wish, 0.3), None));
                    }
                    if b.context == "partner" && b.commitment > 0.4 && self.tick.saturating_sub(b.since) > 120 {
                        list.push((romance("propose", -0.6 + wish, 0.3), None));
                    }
                }
            }
            if let Some(b) = b {
                if (b.context == "partner" || b.context == "spouse") && (warmth < 0.2 || b.resentment > 0.45) {
                    list.push((cand("breakup", Some(t), "", 0.0 + resent - warmth - if b.context == "spouse" { 0.6 } else { 0.2 }, &[("safety", 0.2)], &[("neuroticism", 0.5)], &[("anger", 0.6)]), Some(act("breakup", 0.35, 0.0, 0.0, 0.2, 0.0))));
                }
            }
            let anger = n.mind.emotions.anger;
            if resent > 0.08 || anger > 0.2 || n.mind.emotions.stress > 0.45 {
                list.push((cand("argue", Some(t), "", -0.75 + 1.3 * resent + 0.15 * youth, &[], &[("agreeableness", -1.1), ("neuroticism", 0.5)], &[("anger", 1.4), ("stress", 0.5)]), Some(act("argue", 0.4, 0.0, 0.1, 0.0, 0.0))));
            }
            if resent > 0.2 || anger > 0.35 {
                list.push((cand("insult", Some(t), "", -1.05 + 1.3 * resent + 0.3 * youth, &[("fun", 0.1)], &[("agreeableness", -1.4)], &[("anger", 1.8)]), Some(act("insult", 0.7, 0.0, 0.2, 0.1, 0.0))));
            }
            if n.mind.memories.iter().any(|m| m.about == Some(t) && (m.kind == "argue_done" || m.kind == "insult_done" || m.kind == "theft_done")) {
                list.push((cand("apologize", Some(t), "friendship", -0.35 + 0.9 * n.guilt, &[("purpose", 0.2), ("social", 0.2)], &[("agreeableness", 1.0), ("conscientiousness", 0.4)], &[("stress", 0.3)]), Some(act("apologize", 0.0, 0.0, 0.0, 0.0, 0.6))));
            }
            if poverty > 0.2 || resent > 0.4 {
                list.push((cand("steal", Some(t), "", -0.65 + 1.4 * poverty + 0.3 * youth, &[("food", 0.35), ("safety", 0.25)], &[("conscientiousness", -0.8), ("agreeableness", -0.6)], &[("stress", 0.5), ("anger", 0.3)]), Some(act("steal", 0.6, 0.6, 0.9, 0.2, 0.0))));
            }
            for (mut c, a) in list {
                // tindakan bermusuhan justru terdorong oleh rasa tidak suka
                c.affinity = if ["argue", "insult", "steal", "breakup"].contains(&c.action) { -warmth } else { warmth };
                let verdict = a.map(|a| self.judge(id, Some(t), a, witnesses));
                c.moral = verdict.as_ref().map_or(0.0, |v| v.score);
                out.push(Option_ { c, verdict });
            }
        }
        out
    }

    pub(crate) fn act(&mut self, id: NpcId, present: &[NpcId]) {
        let options = self.options(id, present);
        let cands: Vec<Lite> = options.iter().map(|o| o.c).collect();
        let tick = self.tick;
        let Ok(d) = hsl_npc::decide_with(&self.npcs[&id].mind, tick, &cands, &mut self.rng) else { return };
        let c = cands[d.chosen];
        let verdict = options[d.chosen].verdict.clone();
        let considered: Vec<Considered> = options.iter().filter(|o| o.verdict.as_ref().is_some_and(|v| v.score < -0.1)).take(3)
            .map(|o| Considered { action: o.c.action.to_string(), target: o.c.target, verdict: o.verdict.clone().unwrap() }).collect();

        self.next_decision += 1;
        let decision = self.next_decision;
        let mut ctx = Ctx { actor: id, decision, changes: vec![], witnesses: present.iter().copied().filter(|&w| w != id && Some(w) != c.target && self.npcs[&w].activity != "sleep").take(3).collect(), origin: None };
        // mengingat pengalaman dengan target menguatkan memorinya
        let recalled = match c.target {
            Some(t) => memory::retrieve(&mut self.npcs.get_mut(&id).unwrap().mind, tick, Some(t), None, 3),
            None => vec![],
        };
        self.npcs.get_mut(&id).unwrap().activity = c.action.to_string();
        *self.action_counts.entry(c.action.to_string()).or_default() += 1;
        let before = self.npcs[&id].mind.needs.clone();

        let outcome = match c.target { Some(t) => self.interact(&mut ctx, &c.action, t), None => { self.solo(&mut ctx, &c.action); 0.0 } };

        // akibat moral
        let mut guilt = 0.0;
        if let Some(v) = &verdict {
            let n = self.npcs.get_mut(&id).unwrap();
            let a = hsl_moral::aftermath(&n.values, v, ctx.witnesses.len() as u32);
            guilt = a.guilt;
            if a.guilt > 0.02 {
                n.guilt = clamp01(n.guilt + a.guilt);
                n.mind.emotions.add("stress", a.guilt * 0.5);
                n.mind.emotions.add("sadness", a.guilt * 0.3);
                ctx.changes.push(format!("rasa bersalah +{:.2}", a.guilt));
            }
            n.mind.emotions.add("joy", a.pride * 0.3);
            if a.reputation < -0.02 {
                for w in ctx.witnesses.clone() { self.remember(&mut ctx, w, "saw_wrongdoing", Some(id), a.reputation * 3.0, 0.4); }
            }
        }
        // belajar dari hasil
        let after = &self.npcs[&id].mind.needs;
        let gained: f64 = ["energy", "food", "social", "safety", "purpose", "fun"].iter().map(|k| after.get(k) - before.get(k)).sum();
        let reward = clamp11(gained + outcome - guilt);
        self.npcs.get_mut(&id).unwrap().mind.learn(&c.action, reward);

        let text = match c.target {
            Some(t) => format!("{} → {} {}", self.name(id), c.action, self.name(t)),
            None => format!("{} {}", self.name(id), c.action),
        };
        // rutinitas solo tidak dicatat sebagai aktivitas agar riwayat tetap bermakna
        if c.target.is_some() || ["post", "job_seek", "join_group"].contains(&c.action) {
            self.decisions.insert(decision, DecisionRef { npc: id, tick, action: c.action.to_string() });
            self.log(&c.action, Some(id), c.target, Source { kind: "decision".into(), id: decision }, text);
        }
        if c.target.is_some() { self.interactions_today += 1; }

        // simpan jejak; kuota rutinitas dan interaksi terpisah agar "tidur" tidak menghapus jejak sosial
        let q = self.traces.entry(id).or_insert_with(VecDeque::new);
        q.push_back(Trace { decision, tick, action: c.action.to_string(), target: c.target, ranked: d.ranked, moral: verdict, considered, recalled, changes: ctx.changes });
        let social = c.target.is_some();
        while q.iter().filter(|t| t.target.is_some() == social).count() > TRACES_PER_NPC {
            let Some(i) = q.iter().position(|t| t.target.is_some() == social) else { break };
            q.remove(i);
        }
    }

    pub(crate) fn need(&mut self, id: NpcId, key: &str, d: f64) { self.npcs.get_mut(&id).unwrap().mind.needs.add(key, d); }
    pub(crate) fn feel(&mut self, id: NpcId, key: &str, d: f64) { self.npcs.get_mut(&id).unwrap().mind.emotions.add(key, d); }

    pub(crate) fn remember(&mut self, ctx: &mut Ctx, who: NpcId, kind: &str, about: Option<NpcId>, valence: f64, intensity: f64) {
        let tick = self.tick;
        let origin = ctx.origin();
        let m = &mut self.npcs.get_mut(&who).unwrap().mind;
        memory::remember(m, tick, kind, about, valence, intensity, &origin);
        ctx.changes.push(format!("memori {who}: {kind} ({valence:+.1})"));
    }

    pub(crate) fn feel_bond(&mut self, ctx: &mut Ctx, from: NpcId, to: NpcId, stimulus: &str, intensity: f64) {
        let tick = self.tick;
        let origin = ctx.origin();
        let t = temperament(&self.npcs[&from].mind.personality);
        let chem = self.chemistry(from, to);
        let romantic = self.romantic_ok(from, to);
        let b = self.bonds.get_or_insert_with(from, to, || {
            let mut b = Bond::new(from, to, "acquaintance", tick);
            if romantic { b.attraction = clamp01((chem - 0.45) * 1.2); }
            b
        });
        if b.apply(stimulus, intensity, &t, tick, &origin).is_ok() {
            if let Some(ch) = b.history.back().filter(|h| h.tick == tick && h.origin == origin) {
                let s: Vec<String> = ch.deltas.iter().map(|(k, v)| format!("{k} {v:+.3}")).collect();
                ctx.changes.push(format!("ikatan {from}→{to} [{stimulus}]: {}", s.join(", ")));
            }
        }
    }

    pub(crate) fn tell(&mut self, ctx: &mut Ctx, listener: NpcId, mut fact: Fact, speaker: NpcId, source: &str) {
        if fact.about == Some(listener) { return; }
        let trust = self.bond(listener, speaker).map_or(0.3, |b| b.trust);
        fact.source = source.into();
        fact.from = Some(speaker);
        fact.tick = self.tick;
        fact.confidence *= 0.85;
        let key = fact.key.clone();
        let mind = &mut self.npcs.get_mut(&listener).unwrap().mind;
        if mind.learn_fact(fact, trust) == Ok(true) { ctx.changes.push(format!("{listener} mengetahui '{key}' dari {speaker}")); }
    }

    pub(crate) fn witness_fact(&mut self, ctx: &mut Ctx, who: NpcId, domain: &str, topic: &str, about: NpcId, valence: f64, source: &str) {
        let tick = self.tick;
        let origin = ctx.origin();
        let fact = Fact { key: format!("{topic}:{about}"), domain: domain.into(), topic: topic.into(), about: Some(about), valence, confidence: 0.95, source: source.into(), from: None, tick, origin };
        if self.npcs.get_mut(&who).unwrap().mind.learn_fact(fact, 1.0) == Ok(true) { ctx.changes.push(format!("{who} menyaksikan {topic}")); }
    }

    /// Fakta yang paling layak dibicarakan (baru dan bermuatan emosi).
    fn newsworthy(&mut self, id: NpcId, exclude: Option<NpcId>) -> Option<Fact> {
        let tick = self.tick;
        let mut f: Vec<Fact> = self.npcs[&id].mind.knowledge.values().filter(|f| exclude.is_none() || f.about != exclude).cloned().collect();
        let score = |f: &Fact| (0.3 + f.valence.abs()) * f.confidence * 48.0 / (48.0 + tick.saturating_sub(f.tick) as f64);
        f.sort_by(|a, b| score(b).total_cmp(&score(a)).then(a.key.cmp(&b.key)));
        f.truncate(3);
        if f.is_empty() { return None; }
        let i = self.rng.below(f.len());
        Some(f.swap_remove(i))
    }

    fn solo(&mut self, ctx: &mut Ctx, action: &str) {
        let id = ctx.actor;
        match action {
            "sleep" => self.need(id, "energy", 0.16),
            "eat" => {
                let price = (3.0 * self.economy.price_index).round() as i64;
                let shop = 1 + self.rng.below(self.careers.employers.len()) as u32;
                if self.economy.transfer(&eco::npc(id), &eco::business(shop), price).is_ok() { self.need(id, "food", 0.65); }
            }
            "forage" => self.need(id, "food", 0.3),
            "leisure" => {
                let wet = self.tick < self.weather.outdoor_closed_until;
                self.need(id, "fun", if wet { 0.12 } else { 0.28 });
                self.need(id, "energy", 0.02);
                self.feel(id, "stress", -0.05);
                self.feel(id, "joy", 0.03);
            }
            "study" => { self.need(id, "purpose", 0.15); self.need(id, "fun", 0.03); }
            "work" => {
                let Some(job) = self.careers.jobs.get(&id).cloned() else { return };
                let n = &self.npcs[&id];
                let quality = clamp01(0.35 + 0.4 * n.mind.personality.conscientiousness + 0.25 * n.mind.needs.energy - 0.2 * n.mind.emotions.stress + self.rng.range(-0.1, 0.1));
                self.careers.worked(id, quality);
                let pay = self.careers.pay(id);
                if self.economy.transfer(&eco::business(job.employer), &eco::npc(id), pay).is_err() {
                    self.feel(id, "stress", 0.05);
                    ctx.changes.push("upah tidak terbayar".into());
                }
                self.need(id, "purpose", 0.07);
                self.need(id, "social", 0.015);
                self.feel(id, "stress", 0.008);
            }
            "job_seek" => {
                if let Some(e) = self.careers.vacancy() {
                    let p = 0.05 + 0.1 * self.npcs[&id].mind.personality.conscientiousness;
                    if self.rng.chance(p) && self.careers.hire(id, e, self.tick).is_ok() {
                        self.need(id, "safety", 0.3);
                        self.need(id, "purpose", 0.3);
                        self.remember(ctx, id, "hired", None, 0.8, 0.8);
                        self.witness_fact(ctx, id, "pekerjaan", "pekerjaan", id, 0.8, "experience");
                    }
                }
            }
            "join_group" => {
                let p = self.npcs[&id].mind.personality.clone();
                let best = self.groups.groups.values().max_by(|a, b| p.get(&a.trait_key).total_cmp(&p.get(&b.trait_key)).then(b.id.cmp(&a.id))).map(|g| g.id);
                if let Some(g) = best {
                    self.groups.groups.get_mut(&g).unwrap().members.insert(id);
                    self.need(id, "social", 0.2);
                    ctx.changes.push(format!("bergabung dengan kelompok {g}"));
                }
            }
            "post" => self.make_post(ctx),
            "browse" => self.browse(ctx),
            _ => {}
        }
    }

    fn make_post(&mut self, ctx: &mut Ctx) {
        let id = ctx.actor;
        let Some(f) = self.newsworthy(id, None) else { return };
        // tidak membahas hal yang sama dua kali dalam tiga hari
        if self.platform.posts.values().rev().take_while(|p| p.tick + 72 > self.tick).any(|p| p.author == id && p.fact_key == f.key) { return; }
        let mind = &self.npcs[&id].mind;
        let stance = mind.beliefs.get(&f.topic).copied().unwrap_or(f.valence);
        let tone = if stance > 0.2 { "senang/setuju" } else if stance < -0.2 { "kecewa/menolak" } else { "bertanya-tanya" };
        let rumor = if f.source == "told" || f.source == "read" { " (katanya)" } else { "" };
        let about = f.about.filter(|&a| a != id).map_or(String::new(), |a| format!(" soal {}", self.name(a)));
        let text = format!("{}{about}: {tone}{rumor}", f.topic);
        let post = Post { author: id, tick: self.tick, topic: f.topic.clone(), text, valence: stance, fact_key: f.key, ..Default::default() };
        if let Ok(pid) = self.platform.post(post) {
            self.need(id, "social", 0.12);
            self.need(id, "purpose", 0.04);
            ctx.changes.push(format!("membuat posting #{pid}"));
        }
    }

    fn browse(&mut self, ctx: &mut Ctx) {
        let id = ctx.actor;
        let tick = self.tick;
        self.need(id, "fun", 0.1);
        let seen: Vec<Post> = self.platform.feed(id, tick, 4).into_iter().cloned().collect();
        for p in seen {
            let n = &self.npcs[&id];
            let stance = n.mind.beliefs.get(&p.topic).copied().unwrap_or(0.0);
            let agree = 1.0 - (stance - p.valence).abs();
            let warmth = self.bond(id, p.author).map_or(0.0, Bond::warmth);
            let x = n.mind.personality.extraversion;
            // pelajari informasi dari posting (fakta milik penulis)
            if let Some(f) = self.npcs[&p.author].mind.knowledge.get(&p.fact_key).cloned() {
                self.tell(ctx, id, f, p.author, "read");
            }
            if self.rng.chance(clamp01(0.15 + 0.35 * agree + 0.4 * warmth)) && self.platform.like(id, p.id, tick) == Ok(true) {
                self.need(p.author, "social", 0.04);
                self.feel(p.author, "joy", 0.04);
                ctx.changes.push(format!("like posting #{}", p.id));
            }
            if self.rng.chance(clamp01(0.04 + 0.2 * x + 0.1 * (stance - p.valence).abs() - 0.1)) && self.platform.comment(id, p.id, tick, clamp11(agree)).is_ok() {
                self.need(id, "social", 0.06);
                ctx.changes.push(format!("komentar di #{}", p.id));
                if p.author != id { self.feel_bond(ctx, p.author, id, if agree < 0.2 { "argue" } else { "chat" }, 0.3); }
            }
            if agree > 0.6 && p.repost_of.is_none() && self.rng.chance(0.08 * x) && self.npcs[&id].mind.knowledge.contains_key(&p.fact_key) {
                let re = Post { author: id, tick, repost_of: Some(p.id), likes: Default::default(), comments: vec![], ..p.clone() };
                if self.platform.post(re).is_ok() { ctx.changes.push(format!("repost #{}", p.id)); }
            }
            if warmth > 0.15 || agree > 0.7 {
                if self.platform.follow(id, p.author) == Ok(true) { ctx.changes.push(format!("follow {}", p.author)); }
            }
        }
    }

    /// Jalankan interaksi; kembalikan hasil (-1..1) yang dirasakan pelaku.
    fn interact(&mut self, ctx: &mut Ctx, action: &str, t: NpcId) -> f64 {
        let a = ctx.actor;
        let t_warm = self.bond(t, a).map_or(0.0, Bond::warmth);
        let t_attr = self.bond(t, a).map_or_else(|| clamp01((self.chemistry(t, a) - 0.45) * 1.2), |b| b.attraction);
        let t_agree = self.npcs[&t].mind.personality.agreeableness;
        match action {
            "chat" | "gossip" => {
                let cold = t_warm < -0.15 || self.npcs[&t].mind.emotions.anger > 0.45 || self.rng.chance(0.18 * (1.0 - t_agree));
                if cold {
                    self.feel_bond(ctx, a, t, "argue", 0.25);
                    self.feel_bond(ctx, t, a, "argue", 0.15);
                    self.remember(ctx, a, "cold_reply", Some(t), -0.35, 0.3);
                    return -0.3;
                }
                // tiap pihak menikmati percakapan yang sama secara berbeda
                for (x, y) in [(a, t), (t, a)] {
                    self.need(x, "social", 0.2);
                    let liking = 0.7 * self.chemistry(x, y) + 0.3 * self.npcs[&x].mind.personality.agreeableness;
                    if liking < 0.38 {
                        self.feel_bond(ctx, x, y, "argue", 0.8);
                        self.feel(x, "anger", 0.08);
                        self.remember(ctx, x, "irritated", Some(y), -0.4, 0.3);
                    } else {
                        // kedekatan cenderung menuju tingkat kesukaan sendiri (bukan terus naik): pihak yang kurang cocok berhenti di bawah ambang teman
                        let room = clamp01(1.0 - self.bond(x, y).map_or(0.0, |b| b.affection) / (0.85 * liking));
                        self.feel_bond(ctx, x, y, action, (liking - 0.38) * 4.0 * room);
                        self.need(x, "fun", 0.05);
                        let val = liking - 0.35 + 0.3 * self.bond(x, y).map_or(0.0, Bond::warmth);
                        self.remember(ctx, x, action, Some(y), val, 0.2);
                    }
                }
                if action == "gossip" || self.rng.chance(0.3) {
                    if let Some(f) = self.newsworthy(a, Some(t)) { self.tell(ctx, t, f, a, "told"); }
                }
                0.15
            }
            "help" => {
                if self.economy.transfer(&eco::npc(a), &eco::npc(t), 12).is_err() { return 0.0; }
                self.need(t, "safety", 0.15);
                self.need(a, "purpose", 0.25);
                self.feel_bond(ctx, t, a, "help_received", 1.0);
                self.feel_bond(ctx, a, t, "help_given", 1.0);
                self.remember(ctx, t, "help_received", Some(a), 0.8, 0.7);
                self.remember(ctx, a, "help_done", Some(t), 0.4, 0.4);
                self.witness_fact(ctx, t, "sosial", "tolong-menolong", a, 0.8, "experience");
                for w in ctx.witnesses.clone() { self.witness_fact(ctx, w, "sosial", "tolong-menolong", a, 0.7, "observation"); }
                0.35
            }
            "comfort" => {
                self.feel(t, "sadness", -0.15);
                self.feel(t, "stress", -0.15);
                self.need(t, "social", 0.2);
                self.need(a, "purpose", 0.15);
                self.need(a, "social", 0.1);
                self.feel_bond(ctx, t, a, "comfort_received", 1.0);
                self.feel_bond(ctx, a, t, "help_given", 0.5);
                self.remember(ctx, t, "comfort_received", Some(a), 0.7, 0.6);
                0.3
            }
            "gift" => {
                let shop = 1 + self.rng.below(self.careers.employers.len()) as u32;
                if self.economy.transfer(&eco::npc(a), &eco::business(shop), 15).is_err() { return 0.0; }
                self.need(a, "social", 0.1);
                self.feel(t, "joy", 0.2);
                self.feel_bond(ctx, t, a, "gift_received", 1.0);
                self.remember(ctx, t, "gift_received", Some(a), 0.7, 0.5);
                0.2
            }
            "flirt" => {
                self.feel_bond(ctx, a, t, "flirt_given", 1.0);
                self.feel_bond(ctx, t, a, "flirt_received", 1.0);
                self.jealousy_check(ctx, a, t);
                let welcomed = t_attr > 0.25 && self.romantic_ok(t, a);
                self.remember(ctx, t, "flirt_received", Some(a), if welcomed { 0.5 } else { -0.25 }, 0.35);
                self.need(a, "social", 0.1);
                if welcomed { self.feel(a, "joy", 0.1); 0.3 } else { -0.2 }
            }
            "date" | "ask_partner" | "propose" => {
                let taken = self.partner_of(t).is_some_and(|p| p != a);
                let ready = self.romantic_ok(t, a) && match action {
                    "date" => t_attr * 0.8 + t_warm * 0.6 > 0.3 && (!taken || self.npcs[&t].values.loyalty < 0.35),
                    "ask_partner" => !taken && self.partner_of(a).is_none() && t_attr > 0.35 && t_warm > 0.2,
                    _ => self.partner_of(t) == Some(a) && self.bond(t, a).is_some_and(|b| b.commitment > 0.35) && t_warm > 0.3,
                };
                if !ready {
                    self.feel_bond(ctx, a, t, "rejected", 1.0);
                    self.feel(a, "sadness", 0.25);
                    self.remember(ctx, a, "rejected", Some(t), -0.6, 0.6);
                    return -0.5;
                }
                match action {
                    "date" => {
                        for (x, y) in [(a, t), (t, a)] {
                            self.feel_bond(ctx, x, y, "date", 1.0);
                            self.need(x, "social", 0.3);
                            self.need(x, "fun", 0.2);
                            self.remember(ctx, x, "date", Some(y), 0.7, 0.55);
                        }
                        self.jealousy_check(ctx, a, t);
                    }
                    "ask_partner" => {
                        for (x, y) in [(a, t), (t, a)] {
                            self.feel_bond(ctx, x, y, "partnered", 1.0);
                            let tick = self.tick;
                            if let Some(b) = self.bonds.get_mut(&bond_key(x, y)) { b.context = "partner".into(); b.since = tick; }
                            self.feel(x, "joy", 0.5);
                            self.remember(ctx, x, "became_partners", Some(y), 0.9, 0.95);
                            self.witness_fact(ctx, x, "romansa", "romansa", y, 0.8, "experience");
                        }
                    }
                    _ => {
                        let registry = self.npcs.keys().copied().collect();
                        if self.families.link(&registry, a, t, "spouse").is_err() { return 0.0; }
                        for (x, y) in [(a, t), (t, a)] {
                            self.feel_bond(ctx, x, y, "married", 1.0);
                            if let Some(b) = self.bonds.get_mut(&bond_key(x, y)) { b.context = "spouse".into(); }
                            self.feel(x, "joy", 0.6);
                            self.remember(ctx, x, "married", Some(y), 1.0, 1.0);
                            self.witness_fact(ctx, x, "keluarga", "pernikahan", y, 0.9, "experience");
                        }
                        let home = self.families.household_of(a).unwrap_or(1);
                        self.families.move_to(t, home);
                    }
                }
                0.6
            }
            "breakup" => {
                self.feel_bond(ctx, t, a, "breakup", 1.0);
                self.feel_bond(ctx, a, t, "breakup", 0.4);
                for (x, y) in [(a, t), (t, a)] {
                    if let Some(b) = self.bonds.get_mut(&bond_key(x, y)) { b.context = "ex".into(); }
                    self.remember(ctx, x, "breakup", Some(y), -0.8, 0.9);
                }
                if self.families.spouse(a) == Some(t) {
                    self.families.divorce(a, t);
                    let new_home = self.families.households.keys().next_back().copied().unwrap_or(0) + 1;
                    self.families.move_to(a, new_home);
                }
                self.feel(t, "sadness", 0.5);
                self.feel(a, "sadness", 0.2);
                self.witness_fact(ctx, t, "romansa", "perpisahan", a, -0.7, "experience");
                0.0
            }
            "argue" | "insult" => {
                let (mine, theirs, kind) = if action == "insult" { ("argue", "insulted", "insulted") } else { ("argue", "argue", "argue") };
                self.feel_bond(ctx, a, t, mine, 0.7);
                self.feel_bond(ctx, t, a, theirs, 1.0);
                self.feel(a, "anger", -0.15);
                self.feel(t, "anger", if action == "insult" { 0.35 } else { 0.2 });
                self.feel(t, "stress", 0.1);
                self.remember(ctx, a, &format!("{action}_done"), Some(t), -0.4, 0.45);
                self.remember(ctx, t, kind, Some(a), if action == "insult" { -0.8 } else { -0.5 }, 0.6);
                for w in ctx.witnesses.clone() { self.witness_fact(ctx, w, "sosial", "pertengkaran", a, -0.5, "observation"); }
                -0.1
            }
            "apologize" => {
                let n = self.npcs.get_mut(&a).unwrap();
                n.guilt *= 0.4;
                n.mind.memories.retain(|m| !(m.about == Some(t) && m.kind.ends_with("_done") && m.kind != "help_done"));
                let accepted = self.rng.chance(clamp01(0.3 + 0.6 * t_agree + 0.3 * t_warm));
                if accepted {
                    self.feel_bond(ctx, t, a, "apology_received", 1.0);
                    self.feel(t, "anger", -0.2);
                    self.remember(ctx, t, "apology_received", Some(a), 0.5, 0.5);
                }
                self.need(a, "purpose", 0.1);
                if accepted { 0.4 } else { -0.2 }
            }
            "steal" => {
                let amount = self.economy.balance(&eco::npc(t)).min(20);
                if amount == 0 {
                    // korban ternyata tidak punya apa-apa
                    self.remember(ctx, a, "theft_failed", Some(t), -0.3, 0.4);
                    return -0.4;
                }
                if self.economy.transfer(&eco::npc(t), &eco::npc(a), amount).is_err() { return 0.0; }
                self.remember(ctx, a, "theft_done", Some(t), -0.3, 0.75);
                if self.rng.chance(0.3 + 0.2 * ctx.witnesses.len() as f64) {
                    self.feel_bond(ctx, t, a, "betrayed", 1.0);
                    self.feel(t, "anger", 0.5);
                    self.remember(ctx, t, "theft_victim", Some(a), -0.9, 0.9);
                    self.witness_fact(ctx, t, "norma", "pencurian", a, -0.9, "experience");
                    for w in ctx.witnesses.clone() { self.witness_fact(ctx, w, "norma", "pencurian", a, -0.8, "observation"); }
                } else {
                    // korban hanya tahu uangnya hilang, tidak tahu pelakunya
                    self.remember(ctx, t, "money_missing", None, -0.6, 0.6);
                    self.feel(t, "stress", 0.2);
                }
                0.25
            }
            _ => 0.0,
        }
    }

    /// Pasangan yang hadir dan melihat kedekatan romantis merasa cemburu.
    fn jealousy_check(&mut self, ctx: &mut Ctx, a: NpcId, t: NpcId) {
        for (subject, other) in [(a, t), (t, a)] {
            if let Some(p) = self.partner_of(subject).filter(|&p| p != other && self.npcs.contains_key(&p)) {
                let here = self.npcs[&p].location == self.npcs[&subject].location;
                if here && self.npcs[&p].alive && self.npcs[&p].activity != "sleep" {
                    self.feel_bond(ctx, p, subject, "rival_seen", 1.0);
                    self.feel(p, "anger", 0.2);
                    self.remember(ctx, p, "saw_partner_flirt", Some(subject), -0.7, 0.75);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Config, World};

    /// Pilihan yang dipertimbangkan NPC tidak boleh berubah karena saldo rahasia orang lain.
    #[test]
    fn options_do_not_leak_hidden_money() {
        let mut base = World::new(Config::standard(8, 20)).unwrap();
        base.step(200);
        let ids: Vec<u32> = base.npcs.keys().copied().collect();
        for &actor in &ids {
            let list = |w: &World| {
                let mut w = w.clone();
                w.options(actor, &ids).into_iter().map(|o| (o.c.action, o.c.target)).collect::<Vec<_>>()
            };
            let mut other = base.clone();
            for &t in ids.iter().filter(|&&t| t != actor) { other.economy.balances.insert(format!("npc:{t}"), 0); }
            assert_eq!(list(&base), list(&other), "NPC {actor}");
        }
    }
}
