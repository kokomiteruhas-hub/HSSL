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

const DOMAINS: [&str; 8] = ["keluarga", "persahabatan", "romansa", "ekonomi", "pekerjaan", "sosial", "politik", "norma"];

pub fn check(w: &World) -> Report {
    let mut c = Checker { checked: 0, issues: vec![] };
    let reg = |id: NpcId| w.npcs.contains_key(&id);
    let events: std::collections::BTreeMap<u64, &hsl_events::Occurrence> = w.event_log.iter().map(|e| (e.uid, e)).collect();
    // asal "decision:N" | "event:N" | "rule:D" | "init"
    let origin_ok = |o: &str| match o.split_once(':') {
        Some(("decision", n)) => n.parse::<u64>().is_ok_and(|n| n >= 1 && n <= w.next_decision),
        Some(("event", n)) => n.parse::<u64>().is_ok_and(|n| events.contains_key(&n)),
        Some(("rule", n)) => n.parse::<u64>().is_ok_and(|n| n <= w.day()),
        _ => o == "init",
    };

    for (&id, n) in &w.npcs {
        c.check(n.id == id && n.mind.id == id, "npc_id", || format!("NPC {id}: ID tidak konsisten"));
        let homes = w.families.households.values().filter(|h| h.members.contains(&id)).count();
        c.check(homes == 1, "orphan_npc", || format!("NPC {id} terdaftar di {homes} rumah tangga (harus 1)"));
        for m in &n.mind.memories {
            c.check(m.about.is_none_or(|a| reg(a) && a != id), "memory_ref", || format!("NPC {id} memori {} merujuk NPC tidak sah", m.id));
            c.check(m.tick <= w.tick && m.last_access <= w.tick, "memory_time", || format!("NPC {id} memori {} dari masa depan", m.id));
            c.check(origin_ok(&m.origin), "memory_source", || format!("NPC {id} memori {} asal tidak sah: {}", m.id, m.origin));
        }
        for &o in n.mind.social.keys() { c.check(reg(o) && o != id, "social_memory_ref", || format!("NPC {id} kesan terhadap {o}")); }
        for f in n.mind.knowledge.values() {
            let from_ok = match f.source.as_str() {
                "told" | "read" => f.from.is_some_and(|x| reg(x) && x != id),
                "experience" | "observation" => f.from.is_none(),
                _ => false,
            };
            c.check(from_ok && origin_ok(&f.origin), "knowledge_source", || format!("NPC {id}: pengetahuan {} tanpa sumber sah", f.key));
            c.check(f.about.is_none_or(reg) && DOMAINS.contains(&f.domain.as_str()), "knowledge_ref", || format!("NPC {id}: pengetahuan {} rusak", f.key));
        }
    }
    for (key, b) in &w.bonds {
        c.check(reg(b.from) && reg(b.to) && b.from != b.to && *key == bond_key(b.from, b.to), "bond_ref", || format!("ikatan {key} rusak"));
        let dims = [b.affection, b.trust, b.attraction, b.attachment, b.commitment, b.jealousy, b.resentment, b.grief, b.familiarity];
        c.check(dims.iter().all(|v| (0.0..=1.0).contains(v)), "bond_range", || format!("ikatan {key} di luar rentang"));
        c.check(b.history.iter().all(|h| origin_ok(&h.origin)), "bond_source", || format!("ikatan {key} punya perubahan tanpa asal"));
        if b.context == "partner" || b.context == "spouse" {
            let back = w.bonds.get(&bond_key(b.to, b.from));
            c.check(back.is_some_and(|x| x.context == b.context), "desync_partner", || format!("status {} tidak timbal balik", key));
        }
        if b.context == "spouse" { c.check(w.families.spouse(b.from) == Some(b.to), "desync_spouse", || format!("{key}: pasangan nikah tidak ada di Family System")); }
    }
    for h in w.families.households.values() {
        for &m in &h.members { c.check(reg(m), "household_ref", || format!("rumah {} berisi NPC tidak terdaftar {m}", h.id)); }
    }
    for k in &w.families.kin {
        c.check(reg(k.a) && reg(k.b) && k.a != k.b, "kin_ref", || format!("kekerabatan {}-{} rusak", k.a, k.b));
        c.check(w.bonds.contains_key(&bond_key(k.a, k.b)) && w.bonds.contains_key(&bond_key(k.b, k.a)), "desync_kin", || format!("keluarga {}-{} tanpa ikatan", k.a, k.b));
    }
    for a in &w.activities {
        c.check(a.actor.is_none_or(reg) && a.target.is_none_or(reg) && a.tick <= w.tick, "activity_ref", || format!("aktivitas {} merujuk NPC tidak sah", a.id));
        let ok = match a.source.kind.as_str() {
            "decision" => w.decisions.get(&a.source.id).is_some_and(|d| Some(d.npc) == a.actor && d.tick == a.tick && d.action == a.kind),
            "event" => events.contains_key(&a.source.id),
            "rule" => a.source.id <= w.day(),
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
        c.check(e.subject.is_none_or(reg), "event_ref", || format!("event {}: subjek tidak terdaftar", e.uid));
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
    Report { ok: c.issues.is_empty(), checked: c.checked, issues: c.issues }
}
