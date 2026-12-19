//! Simulation Integrity Checker.
use crate::world::*;
use hsl_shared::{record, NpcId};

record!(pub struct Issue { pub code: String, pub message: String });
record!(pub struct Report { pub ok: bool, pub checked: u64, pub issues: Vec<Issue> });

struct Checker { checked: u64, issues: Vec<Issue> }
impl Checker {
    fn check(&mut self, ok: bool, code: &str, msg: impl FnOnce() -> String) {
        self.checked += 1;
        if !ok && self.issues.len() < 200 { self.issues.push(Issue { code: code.into(), message: msg() }); }
    }
}

pub(crate) const DOMAINS: [&str; 8] = ["keluarga", "persahabatan", "romansa", "ekonomi", "pekerjaan", "sosial", "politik", "norma"];

pub fn check(w: &World) -> Report {
    let mut c = Checker { checked: 0, issues: vec![] };
    let reg = |id: NpcId| w.npcs.contains_key(&id);
    // rujukan (about/from/target/to) boleh NPC atau pemain
    let ent = |id: NpcId| w.is_entity(id);
    let events: std::collections::BTreeMap<u64, &hsl_events::Occurrence> = w.event_log.iter().map(|e| (e.uid, e)).collect();
    // asal "decision:N" | "event:N" | "rule:D" | "init"
    let origin_ok = |o: &str| match o.split_once(':') {
        Some(("decision", n)) => n.parse::<u64>().is_ok_and(|n| n >= 1 && n <= w.next_decision),
        Some(("event", n)) => n.parse::<u64>().is_ok_and(|n| events.contains_key(&n)),
        Some(("rule", n)) => n.parse::<u64>().is_ok_and(|n| n <= w.day()),
        Some(("approach", n)) => n.parse::<u64>().is_ok_and(|n| n >= 1 && n <= w.next_approach),
        Some(("player", n)) => n.parse::<u64>().is_ok_and(|n| n >= 1 && n <= w.next_player_action),
        _ => o == "init",
    };

    for (&id, n) in &w.npcs {
        c.check(n.id == id && n.mind.id == id, "npc_id", || format!("NPC {id}: ID tidak konsisten"));
        let homes = w.families.households.values().filter(|h| h.members.contains(&id)).count();
        c.check(homes == 1, "orphan_npc", || format!("NPC {id} terdaftar di {homes} rumah tangga (harus 1)"));
        for m in &n.mind.memories {
            c.check(m.about.is_none_or(|a| ent(a) && a != id), "memory_ref", || format!("NPC {id} memori {} merujuk NPC tidak sah", m.id));
            c.check(m.tick <= w.tick && m.last_access <= w.tick, "memory_time", || format!("NPC {id} memori {} dari masa depan", m.id));
            c.check(origin_ok(&m.origin), "memory_source", || format!("NPC {id} memori {} asal tidak sah: {}", m.id, m.origin));
        }
        for &o in n.mind.social.keys() { c.check(ent(o) && o != id, "social_memory_ref", || format!("NPC {id} kesan terhadap {o}")); }
        for f in n.mind.knowledge.values() {
            let from_ok = match f.source.as_str() {
                "told" | "read" => f.from.is_some_and(|x| ent(x) && x != id),
                "experience" | "observation" => f.from.is_none(),
                _ => false,
            };
            c.check(from_ok && origin_ok(&f.origin), "knowledge_source", || format!("NPC {id}: pengetahuan {} tanpa sumber sah", f.key));
            c.check(f.about.is_none_or(ent) && DOMAINS.contains(&f.domain.as_str()), "knowledge_ref", || format!("NPC {id}: pengetahuan {} rusak", f.key));
        }
    }
    for (key, b) in &w.bonds {
        c.check(reg(b.from) && ent(b.to) && b.from != b.to && *key == bond_key(b.from, b.to), "bond_ref", || format!("ikatan {key} rusak"));
        let dims = [b.affection, b.trust, b.attraction, b.attachment, b.commitment, b.jealousy, b.resentment, b.grief, b.familiarity];
        c.check(dims.iter().all(|v| (0.0..=1.0).contains(v)), "bond_range", || format!("ikatan {key} di luar rentang"));
        c.check(b.history.iter().all(|h| origin_ok(&h.origin)), "bond_source", || format!("ikatan {key} punya perubahan tanpa asal"));
        if b.context == "partner" || b.context == "spouse" {
            // pemain tidak punya sisi ikatan sendiri: ikatan NPC→pemain berdiri sendiri, tetapi harus tunggal
            if w.players.contains_key(&b.to) {
                let n = w.bonds.values().filter(|x| x.to == b.to && (x.context == "partner" || x.context == "spouse")).count();
                c.check(n == 1 && w.partner_of(b.from) == Some(b.to), "player_partner", || format!("{key}: pemain punya {n} pasangan atau pasangan NPC tidak sinkron"));
            } else {
                let back = w.bonds.get(&bond_key(b.to, b.from));
                c.check(back.is_some_and(|x| x.context == b.context), "desync_partner", || format!("status {} tidak timbal balik", key));
            }
        }
        if b.context == "spouse" { c.check(w.families.spouse(b.from) == Some(b.to), "desync_spouse", || format!("{key}: pasangan nikah tidak ada di Family System")); }
    }
    for h in w.families.households.values() {
        for &m in &h.members { c.check(reg(m), "household_ref", || format!("rumah {} berisi NPC tidak terdaftar {m}", h.id)); }
    }
    for k in &w.families.kin {
        c.check(ent(k.a) && ent(k.b) && k.a != k.b, "kin_ref", || format!("kekerabatan {}-{} rusak", k.a, k.b));
        // kerabat NPC saling berikatan; pemain tidak punya sisi ikatan, jadi hanya arah dari NPC yang diperiksa
        let linked = [(k.a, k.b), (k.b, k.a)].iter().all(|&(x, y)| w.players.contains_key(&x) || w.bonds.contains_key(&bond_key(x, y)));
        c.check(linked, "desync_kin", || format!("keluarga {}-{} tanpa ikatan", k.a, k.b));
    }
    for a in &w.activities {
        c.check(a.actor.is_none_or(ent) && a.target.is_none_or(ent) && a.tick <= w.tick, "activity_ref", || format!("aktivitas {} merujuk NPC tidak sah", a.id));
        let ok = match a.source.kind.as_str() {
            "decision" => w.decisions.get(&a.source.id).is_some_and(|d| Some(d.npc) == a.actor && d.tick == a.tick && d.action == a.kind),
            "event" => events.contains_key(&a.source.id),
            "rule" => a.source.id <= w.day(),
            "approach" => a.source.id >= 1 && a.source.id <= w.next_approach && w.approaches.iter().find(|p| p.id == a.source.id).is_none_or(|p| Some(p.npc) == a.actor && p.tick == a.tick),
            "player" => a.source.id >= 1 && a.source.id <= w.next_player_action && w.player_log.iter().find(|p| p.id == a.source.id).is_none_or(|p| Some(p.player) == a.actor && p.tick == a.tick),
            "init" => a.tick == 0,
            _ => false,
        };
        c.check(ok, "activity_source", || format!("aktivitas {} ({}) tanpa sumber sah", a.id, a.kind));
    }
    for e in &w.event_log {
        let ok = match e.cause.kind.as_str() {
            "conditions" => !e.cause.conditions.is_empty() && e.cause.roll < e.cause.probability,
            "chain" => e.cause.parent.and_then(|p| events.get(&p)).is_some_and(|p| p.start <= e.start && p.uid < e.uid),
            _ => false,
        };
        c.check(ok, "event_cause", || format!("event {} ({}) tanpa penyebab sah", e.uid, e.def));
        c.check(e.subject.is_none_or(ent), "event_ref", || format!("event {}: subjek tidak terdaftar", e.uid));
    }
    let acc = |id: NpcId| w.platform.accounts.contains_key(&id);
    for (&id, a) in &w.platform.accounts {
        c.check(reg(id) && a.npc == id, "account_ref", || format!("akun tanpa NPC: {id}"));
        c.check(a.following.iter().all(|&f| acc(f) && f != id), "follow_ref", || format!("akun {id} follow akun tidak ada"));
    }
    for p in w.platform.posts.values() {
        c.check(acc(p.author) && !p.fact_key.is_empty(), "post_ref", || format!("posting {} tanpa penulis/sumber sah", p.id));
        c.check(p.likes.keys().all(|&l| acc(l)) && p.comments.iter().all(|x| acc(x.author)), "reaction_ref", || format!("posting {} punya reaksi akun bayangan", p.id));
        c.check(p.repost_of.is_none_or(|r| w.platform.posts.contains_key(&r)), "repost_ref", || format!("posting {} repost hilang", p.id));
    }
    c.check(w.economy.balanced(), "money_conservation", || format!("total uang {} != {}", w.economy.total(), w.economy.minted - w.economy.burned));
    for (&n, j) in &w.careers.jobs {
        c.check(w.npcs.get(&n).is_some_and(|x| x.alive) && w.careers.employers.contains_key(&j.employer), "job_ref", || format!("pekerjaan NPC {n} rusak"));
    }
    for g in w.groups.groups.values() {
        for &m in &g.members { c.check(reg(m), "group_ref", || format!("kelompok {} anggota tidak sah {m}", g.id)); }
    }
    // Siklus hidup: usia, anak, kelahiran
    let yd = w.config.year_days as i64;
    let adult = crate::society::ADULT;
    for (&id, n) in &w.npcs {
        c.check(id < PLAYER_BASE && w.economy.balances.contains_key(&hsl_economy::npc(id)), "npc_account", || format!("NPC {id}: ID/akun uang tidak sah"));
        if n.alive && w.config.lifecycle {
            let expect = ((w.day() as i64 - n.born).max(0) / yd) as u32;
            c.check(n.age == expect, "age_born", || format!("NPC {id}: usia {} tidak cocok dengan tanggal lahir (seharusnya {expect})", n.age));
        }
        if n.alive && n.age < adult {
            c.check(!w.careers.jobs.contains_key(&id) && !w.groups.groups.values().any(|g| g.members.contains(&id)) && w.partner_of(id).is_none(),
                "child_state", || format!("NPC {id} (usia {}) belum dewasa tetapi bekerja/berkelompok/berpasangan", n.age));
        }
        if n.born >= 0 {
            let parents: Vec<NpcId> = w.families.kin.iter().filter(|k| k.relation == "parent" && k.b == id).map(|k| k.a).collect();
            let ok = parents.len() == 2 && parents.iter().all(|p| w.npcs.get(p).is_some_and(|x| x.born + adult as i64 * yd <= n.born))
                && parents.iter().filter_map(|p| w.npcs.get(p)).map(|x| x.gender.as_str()).collect::<std::collections::BTreeSet<_>>().len() == 2;
            c.check(ok, "birth_kin", || format!("NPC {id} lahir dalam simulasi tetapi orang tuanya tidak sah ({parents:?})"));
        }
    }
    c.check(w.npcs.values().filter(|n| n.born >= 0).count() as u64 == w.births, "birth_count", || format!("jumlah NPC lahir {} != penghitung {}", w.npcs.values().filter(|n| n.born >= 0).count(), w.births));
    c.check(w.deaths >= w.npcs.values().filter(|n| !n.alive).count() as u64, "death_count", || "penghitung kematian lebih kecil dari NPC yang tidak hidup".to_string());
    // Dialog: riwayat ucapan merujuk entitas sah
    c.check(w.dialogue_log.len() <= crate::dialogue::DIALOGUE_LOG, "dialogue_cap", || "riwayat dialog melebihi batas".to_string());
    for h in &w.dialogue_log {
        c.check(ent(h.speaker) && ent(h.listener) && h.speaker != h.listener && h.tick <= w.tick && !h.line.is_empty() && (!h.choice.is_empty() || reg(h.speaker)),
            "dialogue_ref", || format!("riwayat dialog {}→{} ({}) tidak sah", h.speaker, h.listener, h.line));
    }
    // Politik: pemilu, jabatan, kebijakan
    let pol = &w.politics;
    c.check(pol.policy.tax_rate >= 0.0 && pol.policy.tax_rate <= 0.5 && pol.policy.welfare >= 0 && pol.policy.welfare <= 50, "policy_range", || "kebijakan di luar rentang".to_string());
    c.check(w.config.politics || (pol.history.is_empty() && pol.head.is_none()), "politics_off", || "dunia tanpa politik punya pemilu/kepala".to_string());
    c.check(pol.head.is_none_or(|h| reg(h)), "head_ref", || "kepala desa tidak terdaftar".to_string());
    c.check(pol.phase == "idle" || pol.phase == "campaign", "politics_phase", || format!("fase tidak sah: {}", pol.phase));
    c.check(pol.candidates.iter().all(|k| w.npcs.get(&k.npc).is_some_and(|n| n.age >= crate::society::ADULT)), "candidate_ref", || "calon bukan NPC dewasa".to_string());
    for (i, e) in pol.history.iter().enumerate() {
        let sum: u32 = e.tally.values().sum();
        let rs: u32 = e.reasons.values().sum();
        let top = e.tally.values().max().copied().unwrap_or(0);
        c.check(e.id == i as u64 + 1 && sum == e.ballots && rs == e.ballots && e.ballots <= e.eligible && e.day <= w.day()
            && e.winner.is_some_and(|x| e.tally.get(&x) == Some(&top) && reg(x)) && e.tally.keys().all(|&k| reg(k)),
            "election_tally", || format!("pemilu {}: hitungan suara tidak konsisten", e.id));
    }
    if let (Some(h), Some(last)) = (pol.head, pol.history.last()) {
        c.check(last.winner == Some(h) || !w.npcs[&h].alive || pol.head != last.winner, "head_winner", || "kepala desa bukan pemenang pemilu terakhir".to_string());
    }
    // Player/NPC: registri, akun uang, sinkronisasi ikatan
    for (&id, p) in &w.players {
        c.check(p.id == id && id > PLAYER_BASE && !w.npcs.contains_key(&id), "player_id", || format!("pemain {id}: ID tidak sah"));
        c.check(!p.location.is_empty() && w.economy.balances.contains_key(&hsl_economy::npc(id)), "player_state", || format!("pemain {id}: lokasi/akun uang hilang"));
    }
    for a in &w.approaches {
        let ok = reg(a.npc) && w.players.contains_key(&a.player) && ["chat", "flirt", "ask_help", "argue", "thank", "breakup"].contains(&a.kind.as_str())
            && ["pending", "accepted", "declined", "apologized", "ignored", "notice"].contains(&a.status.as_str()) && a.tick <= w.tick && (a.status == "pending") == a.resolved.is_none();
        c.check(ok, "approach_ref", || format!("pendekatan {} rusak", a.id));
        let src_ok = a.source == "npc" || a.source.split_once(':').is_some_and(|(k, n)| k == "event" && n.parse::<u64>().is_ok_and(|n| events.contains_key(&n)));
        c.check(src_ok, "approach_source", || format!("pendekatan {} tanpa sumber sah: {}", a.id, a.source));
    }
    c.check(w.player_log.iter().all(|p| w.players.contains_key(&p.player) && reg(p.target) && p.witnesses.iter().all(|&x| reg(x) && x != p.target)), "player_log_ref", || "log pemain merujuk entitas tidak sah".into());
    // asal pengetahuan tentang pemain: NPC hanya tahu bila hadir (target/saksi) atau diberi tahu
    for (&id, n) in &w.npcs {
        for f in n.mind.knowledge.values().filter(|f| f.about.is_some_and(|a| w.players.contains_key(&a))) {
            let ok = match (f.source.as_str(), f.origin.split_once(':')) {
                ("experience" | "observation", Some(("player", num))) => {
                    let num: u64 = num.parse().unwrap_or(0);
                    // catatan lama dapat sudah terbuang dari log; yang masih ada wajib memuat NPC ini
                    w.player_log.iter().find(|p| p.id == num).is_none_or(|p| Some(p.player) == f.about && (p.target == id || p.witnesses.contains(&id)))
                }
                ("told" | "read", _) => true,
                // dari pendekatan NPC: NPC itu sendiri pelakunya; dari event tentang pemain; dari latar keluarga saat pembuatan
                ("experience", Some(("approach", num))) => {
                    let num: u64 = num.parse().unwrap_or(0);
                    w.approaches.iter().find(|p| p.id == num).is_none_or(|p| p.npc == id && Some(p.player) == f.about)
                }
                ("experience", Some(("event", num))) => num.parse::<u64>().ok().and_then(|n| events.get(&n)).is_some_and(|e| e.subject == f.about),
                ("experience", None) if f.origin == "init" => f.about.is_some_and(|a| w.families.relation(id, a).is_some()),
                _ => false,
            };
            c.check(ok, "player_knowledge", || format!("NPC {id} tahu '{}' tentang pemain tanpa hadir/diberi tahu", f.key));
        }
    }
    // bukti reputasi: tiap label punya bukti yang benar-benar ada pada pemegangnya
    for &sid in w.npcs.keys().chain(w.players.keys()) {
        let Ok(rep) = w.reputation(sid, "society") else { continue };
        for l in &rep.labels {
            let ok = !l.evidence.is_empty() && l.evidence.iter().all(|e| {
                w.npcs.get(&e.holder).and_then(|n| n.mind.knowledge.get(&e.fact_key)).is_some_and(|f| f.about == Some(sid) && f.source == e.source && f.origin == e.origin)
            });
            c.check(ok, "reputation_evidence", || format!("reputasi {sid} label {} tanpa bukti sah", l.label));
        }
    }
    Report { ok: c.issues.is_empty(), checked: c.checked, issues: c.issues }
}
