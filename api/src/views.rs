//! Proyeksi baca-saja untuk klien. Semua angka dihitung dari keadaan simulasi.
use hsl_shared::{Json, NpcId, Result, Value};
use hsl_sim::World;
use std::collections::BTreeMap;

fn s(x: &str) -> Value { Value::Str(x.to_string()) }
fn arr(v: impl Iterator<Item = Value>) -> Value { Value::Arr(v.collect()) }

fn npc_row(w: &World, id: NpcId) -> Value {
    let n = &w.npcs[&id];
    let job = w.careers.jobs.get(&id).and_then(|j| w.careers.employers.get(&j.employer)).map(|e| e.name.clone());
    Value::obj([
        ("id", id.to_json()), ("name", s(&n.name)), ("age", n.age.to_json()), ("gender", s(&n.gender)), ("alive", Value::Bool(n.alive)),
        ("location", s(&n.location)), ("activity", s(&n.activity)), ("mood", n.mind.emotions.mood().to_json()), ("money", w.money(id).to_json()),
        ("job", job.to_json()), ("account", w.platform.accounts.get(&id).map(|a| a.handle.clone()).to_json()),
        ("partner", w.partner_of(id).map(|p| w.name(p).to_string()).to_json()),
    ])
}

fn post(w: &World, p: &hsl_social::Post) -> Value {
    let mut v = p.to_json();
    v.set("author_name", s(w.name(p.author)));
    v.set("handle", s(w.platform.accounts.get(&p.author).map_or("?", |a| &a.handle)));
    v.set("like_count", p.likes.len().to_json());
    v
}

fn names(w: &World) -> Value {
    Value::Obj(w.npcs.values().map(|n| (n.id.to_string(), s(&n.name))).collect())
}

fn npc_arg(w: &World, v: &Value) -> Result<NpcId> {
    let id: NpcId = v.req("id")?;
    if w.npcs.contains_key(&id) { Ok(id) } else { Err(format!("NPC {id} tidak terdaftar")) }
}

fn player_arg(w: &World, v: &Value) -> Result<NpcId> {
    let id: NpcId = v.req("id")?;
    if w.players.contains_key(&id) { Ok(id) } else { Err(format!("pemain {id} tidak terdaftar")) }
}

fn player_row(w: &World, id: NpcId) -> Value {
    let mut x = w.players[&id].to_json();
    x.set("money", w.money(id).to_json());
    x
}

pub fn view(w: &mut World, op: &str, v: &Value) -> Result<Value> {
    let limit = v.int_of("limit").unwrap_or(100).clamp(1, 1000) as usize;
    Ok(match op {
        "names" => names(w),
        "dashboard" => {
            let mut emo: BTreeMap<String, f64> = BTreeMap::new();
            let alive: Vec<_> = w.npcs.values().filter(|n| n.alive).collect();
            for n in &alive {
                for k in ["joy", "sadness", "anger", "fear", "stress"] { *emo.entry(k.into()).or_default() += n.mind.emotions.get(k) / alive.len() as f64; }
            }
            Value::obj([
                ("metrics", w.metrics().to_json()), ("emotions", emo.to_json()), ("alive", alive.len().to_json()),
                ("accounts", w.platform.accounts.len().to_json()), ("posts", w.platform.posts.len().to_json()), ("bonds", w.bonds.len().to_json()),
                ("memories", alive.iter().map(|n| n.mind.memories.len()).sum::<usize>().to_json()),
                ("forgotten", w.npcs.values().map(|n| n.mind.forgotten_total).sum::<u64>().to_json()),
                ("actions", w.action_counts.to_json()), ("history", w.history.to_json()),
                ("active_events", w.event_state.active.to_json()), ("trending", w.platform.trending(w.tick, 5).to_json()),
            ])
        }
        "npcs" => arr(w.npcs.keys().map(|&id| npc_row(w, id))),
        "npc" => {
            let id = npc_arg(w, v)?;
            let n = &w.npcs[&id];
            let kin = arr(w.npcs.keys().chain(w.players.keys()).filter_map(|&o| w.families.relation(id, o).map(|r| Value::obj([("id", o.to_json()), ("name", s(w.name(o))), ("relation", s(r))]))));
            let mut detail = n.to_json();
            detail.set("summary", npc_row(w, id));
            detail.set("kin", kin);
            detail.set("groups", arr(w.groups.of(id).iter().map(|g| s(&w.groups.groups[g].name))));
            detail.set("retention", arr(n.mind.memories.iter().map(|m| hsl_npc::memory::retention(m, w.tick).to_json())));
            detail.set("recent", arr(w.activities.iter().rev().filter(|a| a.actor == Some(id) || a.target == Some(id)).take(40).map(Json::to_json)));
            detail
        }
        "relationships" => {
            let id = npc_arg(w, v)?;
            arr(w.bonds.values().filter(|b| b.from == id).map(|b| {
                let back = w.bonds.get(&format!("{}>{}", b.to, id));
                let mut x = b.to_json();
                x.set("to_name", s(w.name(b.to)));
                x.set("love_type", s(b.love_type()));
                x.set("warmth", b.warmth().to_json());
                x.set("their_warmth", back.map(|r| r.warmth()).to_json());
                x.set("their_love_type", back.map(|r| r.love_type().to_string()).to_json());
                x.set("kin", w.families.relation(id, b.to).map(str::to_string).to_json());
                x
            }))
        }
        "feed" => {
            let viewer: Option<NpcId> = v.req("viewer")?;
            match viewer {
                Some(id) => arr(w.platform.feed(id, w.tick, limit).into_iter().map(|p| post(w, p))),
                None => arr(w.platform.posts.values().rev().take(limit).map(|p| post(w, p))),
            }
        }
        "trending" => w.platform.trending(w.tick, limit).to_json(),
        "events" => arr(w.event_log.iter().rev().take(limit).map(|e| {
            let mut x = e.to_json();
            x.set("subject_name", e.subject.map(|i| w.name(i).to_string()).to_json());
            x
        })),
        "activities" => arr(w.activities.iter().rev().take(limit).map(Json::to_json)),
        "inspector" => {
            let id = npc_arg(w, v)?;
            Value::obj([
                ("name", s(w.name(id))), ("personality", w.npcs[&id].mind.personality.to_json()), ("values", w.npcs[&id].values.to_json()),
                ("learned", w.npcs[&id].mind.learned.to_json()),
                ("traces", arr(w.traces.get(&id).into_iter().flat_map(|q| q.iter().rev()).map(Json::to_json))),
            ])
        }
        "population" => w.population_stats(),
        "politics" => {
            let p = &w.politics;
            Value::obj([
                ("enabled", Value::Bool(w.config.politics)),
                ("head", p.head.map_or(Value::Null, |h| Value::obj([("id", h.to_json()), ("name", s(w.name(h)))]))),
                ("phase", s(&p.phase)), ("next_election_day", p.next_election_day.to_json()), ("term_start_day", p.term_start_day.to_json()),
                ("policy", p.policy.to_json()), ("norms", w.norms.to_json()),
                ("candidates", arr(p.candidates.iter().map(|c| Value::obj([("id", c.npc.to_json()), ("name", s(w.name(c.npc))), ("platform", c.platform.to_json())])))),
                ("elections", p.history.len().to_json()),
                ("last_election", p.history.last().map_or(Value::Null, |e| e.to_json())),
            ])
        }
        "elections" => arr(w.politics.history.iter().map(|e| e.to_json())),
        "society_stats" => society_stats(w),
        "engines" => engines(w),
        "player_auto" => player_auto(w, v)?,
        "players" => arr(w.players.keys().map(|&id| player_row(w, id))),
        "player_create" => {
            let mut kin: Vec<(NpcId, String)> = vec![];
            if let Some(Value::Arr(list)) = v.get("kin") {
                for k in list { kin.push((k.int_of("npc").ok_or("kin: npc wajib")? as NpcId, k.str_of("relation").ok_or("kin: relation wajib")?.to_string())); }
            }
            let id = w.create_player(&v.req::<String>("name")?, v.int_of("age").unwrap_or(25) as u32, &v.req::<String>("gender")?, &v.req::<String>("attracted_to")?,
                v.str_of("location").unwrap_or("taman"), v.int_of("money").unwrap_or(50), &kin)?;
            player_row(w, id)
        }
        "player_move" => {
            let id = player_arg(w, v)?;
            w.move_player(id, &v.req::<String>("location")?)?;
            player_row(w, id)
        }
        "player_act" => {
            let id = player_arg(w, v)?;
            let (action, target): (String, NpcId) = (v.req("action")?, v.req("target")?);
            let told = if action == "tell" {
                Some(w.told(&v.req::<String>("domain")?, &v.req::<String>("topic")?, v.int_of("about").map(|a| a as NpcId), v.req::<Option<f64>>("valence")?.unwrap_or(0.0), v.req::<Option<f64>>("confidence")?.unwrap_or(0.7), target)?)
            } else { None };
            w.player_act(id, &action, target, v.int_of("value").unwrap_or(10), told)?.to_json()
        }
        "player_inbox" => {
            let id = player_arg(w, v)?;
            arr(w.approaches.iter().rev().filter(|a| a.player == id).take(limit.min(100)).map(|a| {
                let mut x = a.to_json();
                x.set("npc_name", s(w.name(a.npc)));
                x
            }))
        }
        "player_respond" => {
            let id = player_arg(w, v)?;
            w.respond_approach(id, v.req("approach")?, &v.req::<String>("response")?, v.int_of("value").unwrap_or(12))?.to_json()
        }
        "player" => {
            let id = player_arg(w, v)?;
            let mut x = player_row(w, id);
            x.set("partner", w.player_partner(id).map(|p| w.name(p).to_string()).to_json());
            x.set("kin", arr(w.npcs.keys().filter_map(|&o| w.families.relation(id, o).map(|r| Value::obj([("id", o.to_json()), ("name", s(w.name(o))), ("relation", s(r))])))));
            x.set("pending_approaches", w.approaches.iter().filter(|a| a.player == id && a.status == "pending").count().to_json());
            x.set("known_by", arr(w.npcs.values().filter(|n| n.mind.knowledge.values().any(|f| f.about == Some(id))).map(|n| n.id.to_json())));
            x.set("bonds", arr(w.bonds.values().filter(|b| b.to == id).map(|b| {
                let mut y = b.to_json();
                y.set("from_name", s(w.name(b.from)));
                y.set("love_type", s(b.love_type()));
                y.set("warmth", b.warmth().to_json());
                y
            })));
            x.set("recent", arr(w.player_log.iter().rev().filter(|p| p.player == id).take(limit.min(50)).map(Json::to_json)));
            x.set("reputation", w.reputation(id, "society")?.to_json());
            x
        }
        "reputation" => {
            let id: NpcId = v.req("id")?;
            w.reputation(id, v.str_of("perspective").unwrap_or("society"))?.to_json()
        }
        "config" => w.config.to_json(),
        other => return Err(format!("op tidak dikenal: {other}")),
    })
}

/// Kata kerja Indonesia untuk laporan yang mudah dibaca.
fn verb(action: &str) -> &'static str {
    match action {
        "chat" => "mengobrol dengan", "gift" => "memberi hadiah kepada", "help" => "menolong", "comfort" => "menghibur", "insult" => "menghina",
        "steal" => "mencuri dari", "flirt" => "merayu", "date" => "mengajak kencan", "propose" => "menyatakan cinta kepada", "marry" => "melamar menikah",
        "breakup" => "memutuskan hubungan dengan", "tell" => "mengabari", _ => "berinteraksi dengan",
    }
}
fn outcome(r: &str) -> &'static str {
    match r { "accepted" => "diterima", "rejected" => "ditolak", "neutral" => "biasa saja", _ => "diterima apa adanya" }
}

/// Pemain otomatis: aturan sederhana dan deterministik di atas API pemain yang sudah ada (tidak mengubah engine).
/// Menjawab pendekatan NPC, pindah ke lokasi yang ramai, lalu berinteraksi dengan NPC yang paling akrab.
fn player_auto(w: &mut World, v: &Value) -> Result<Value> {
    let pid = player_arg(w, v)?;
    let steps = v.int_of("steps").unwrap_or(1).clamp(1, 20);
    let mut lines: Vec<Value> = vec![];
    let line = |w: &World, kind: &str, text: String| Value::obj([("tick", w.tick.to_json()), ("kind", s(kind)), ("text", s(&text))]);
    for step in 0..steps {
        // 1. jawab pendekatan NPC
        let pending: Vec<(u64, String, NpcId)> = w.approaches.iter().filter(|a| a.player == pid && a.status == "pending").map(|a| (a.id, a.kind.clone(), a.npc)).collect();
        for (id, kind, npc) in pending {
            let resp = match kind.as_str() { "argue" => "apologize", "ask_help" if w.money(pid) < 30 => "decline", "flirt" if w.player_partner(pid).is_some() => "decline", _ => "accept" };
            match w.respond_approach(pid, id, resp, 10) {
                Ok(a) => lines.push(line(w, "pendekatan", format!("{} mendekati pemain ({}); pemain menjawab {} → {}", w.name(npc), kind, resp, a.status))),
                Err(e) => lines.push(line(w, "info", format!("pendekatan #{id} tidak dapat dijawab: {e}"))),
            }
        }
        // 2. pastikan ada NPC terjaga di lokasi; bila tidak, pindah ke lokasi paling ramai
        let here = w.players[&pid].location.clone();
        let mut crowd: BTreeMap<String, usize> = BTreeMap::new();
        for n in w.npcs.values().filter(|n| n.alive && n.activity != "sleep" && n.age >= 12) { *crowd.entry(n.location.clone()).or_default() += 1; }
        if crowd.get(&here).copied().unwrap_or(0) == 0 {
            if let Some((loc, c)) = crowd.iter().max_by_key(|(_, c)| **c).map(|(l, c)| (l.clone(), *c)) {
                w.move_player(pid, &loc)?;
                lines.push(line(w, "pindah", format!("Pemain pindah ke {loc} ({c} orang terjaga di sana)")));
            } else { lines.push(line(w, "info", "Semua NPC sedang tidur; pemain menunggu.".into())); break; }
        }
        let here = w.players[&pid].location.clone();
        let present: Vec<NpcId> = w.npcs.values().filter(|n| n.alive && n.activity != "sleep" && n.location == here && n.age >= 12).map(|n| n.id).collect();
        if present.is_empty() { continue; }
        // 3. target: pasangan bila hadir, kalau tidak yang paling akrab
        let partner = w.player_partner(pid);
        let target = partner.filter(|p| present.contains(p)).unwrap_or_else(|| {
            *present.iter().max_by(|&&a, &&b| w.standing(a, pid).partial_cmp(&w.standing(b, pid)).unwrap_or(std::cmp::Ordering::Equal)).unwrap()
        });
        let bond = w.bonds.get(&format!("{target}>{pid}")).cloned();
        let warm = bond.as_ref().map_or(0.0, |b| b.warmth());
        let spouse = bond.as_ref().is_some_and(|b| b.context == "spouse");
        let is_partner = bond.as_ref().is_some_and(|b| b.context == "partner");
        let variant = (w.tick as i64 + step) % 3;
        let can_pay = w.money(pid) >= 10;
        let action = if spouse { ["chat", "comfort", "gift"][variant as usize] }
            else if is_partner {
                let b = bond.as_ref().unwrap();
                if b.commitment > 0.5 && b.attachment > 0.5 && w.tick.saturating_sub(b.since) >= 72 && variant == 0 { "marry" } else { ["date", "chat", "gift"][variant as usize] }
            } else if partner.is_none() && bond.as_ref().is_some_and(|b| b.affection > 0.45 && b.attraction > 0.35 && b.trust > 0.4) && variant != 1 { "propose" }
            else if partner.is_none() && warm > 0.35 { ["flirt", "date", "chat"][variant as usize] }
            else if warm > 0.2 { ["chat", "help", "gift"][variant as usize] }
            else { "chat" };
        let action = if matches!(action, "gift" | "help") && !can_pay { "chat" } else { action };
        match w.player_act(pid, action, target, 10, None) {
            Ok(r) => lines.push(line(w, action, format!("Pemain {} {} → {} ({})", verb(action), w.name(target), outcome(&r.response), r.reason))),
            Err(e) => lines.push(line(w, "info", format!("Pemain gagal {} {}: {e}", verb(action), w.name(target)))),
        }
    }
    Ok(Value::obj([("lines", Value::Arr(lines))]))
}

fn society_stats(w: &World) -> Value {
    let alive: Vec<&hsl_sim::Npc> = w.npcs.values().filter(|n| n.alive).collect();
    let mut married: Vec<(NpcId, NpcId)> = vec![];
    for n in &alive {
        if let Some(o) = w.families.spouse(n.id) { if n.id < o && w.npcs.get(&o).is_some_and(|x| x.alive) { married.push((n.id, o)); } }
    }
    let in_pair: std::collections::BTreeSet<NpcId> = married.iter().flat_map(|&(a, b)| [a, b]).collect();
    let mut dating = 0usize;
    let mut seen = std::collections::BTreeSet::new();
    for n in &alive {
        if in_pair.contains(&n.id) { continue; }
        if let Some(p) = w.partner_of(n.id) { if !in_pair.contains(&p) && seen.insert((n.id.min(p), n.id.max(p))) { dating += 1; } }
    }
    let adults: Vec<_> = alive.iter().filter(|n| n.age >= 18).collect();
    let singles = adults.iter().filter(|n| !in_pair.contains(&n.id) && w.partner_of(n.id).is_none()).count();
    let count = |k: &str| w.action_counts.get(k).copied().unwrap_or(0);
    let key = ["birth", "death", "marry", "player_marry", "breakup", "player_breakup", "comes_of_age", "promotion", "election"];
    let recent: Vec<Value> = w.activities.iter().rev().filter(|a| key.contains(&a.kind.as_str())).take(25)
        .map(|a| Value::obj([("tick", a.tick.to_json()), ("kind", s(&a.kind)), ("text", s(&a.text))])).collect();
    let dead = w.npcs.values().filter(|n| !n.alive).count();
    Value::obj([
        ("alive", alive.len().to_json()), ("dead", dead.to_json()), ("births", w.births.to_json()), ("deaths", w.deaths.to_json()),
        ("children", alive.iter().filter(|n| n.age < 18).count().to_json()), ("adults", adults.len().to_json()),
        ("married_couples", married.len().to_json()), ("dating_couples", dating.to_json()), ("singles", singles.to_json()),
        ("marriages_recorded", (count("marry") + w.activities.iter().filter(|a| a.kind == "player_marry").count() as u64).to_json()),
        ("breakups_recorded", (count("breakup") + w.activities.iter().filter(|a| a.kind == "player_breakup").count() as u64).to_json()),
        ("lifecycle", Value::Bool(w.config.lifecycle)),
        ("couples", arr(married.iter().take(40).map(|&(a, b)| Value::obj([("a", s(w.name(a))), ("b", s(w.name(b)))])))),
        ("recent", Value::Arr(recent)),
    ])
}

fn engines(w: &World) -> Value {
    // ---- Love Engine ----
    let mut by_type: BTreeMap<String, u64> = BTreeMap::new();
    let mut by_ctx: BTreeMap<String, u64> = BTreeMap::new();
    let mut dim: BTreeMap<&str, f64> = BTreeMap::new();
    for b in w.bonds.values() {
        *by_type.entry(b.love_type().to_string()).or_default() += 1;
        *by_ctx.entry(b.context.clone()).or_default() += 1;
        for (k, x) in [("affection", b.affection), ("trust", b.trust), ("attraction", b.attraction), ("attachment", b.attachment), ("commitment", b.commitment), ("jealousy", b.jealousy), ("resentment", b.resentment), ("grief", b.grief)] { *dim.entry(k).or_default() += x; }
    }
    let nb = w.bonds.len().max(1) as f64;
    let mut strongest: Vec<&hsl_love::Bond> = w.bonds.values().filter(|b| b.context == "partner" || b.context == "spouse").collect();
    strongest.sort_by(|a, b| b.warmth().partial_cmp(&a.warmth()).unwrap_or(std::cmp::Ordering::Equal));
    let love = Value::obj([
        ("bonds", w.bonds.len().to_json()), ("by_type", by_type.to_json()), ("by_context", by_ctx.to_json()),
        ("average", Value::Obj(dim.iter().map(|(k, x)| (k.to_string(), (x / nb).to_json())).collect())),
        ("strongest", arr(strongest.iter().take(8).map(|b| Value::obj([("from", s(w.name(b.from))), ("to", s(w.name(b.to))), ("context", s(&b.context)), ("warmth", b.warmth().to_json()), ("commitment", b.commitment.to_json())])))),
    ]);
    // ---- Moral Engine (dari jejak keputusan yang masih disimpan) ----
    let (mut n, mut conflicts, mut justified, mut sum) = (0u64, 0u64, 0u64, 0.0);
    let mut bad: BTreeMap<String, (u64, f64)> = BTreeMap::new();
    let mut considered = 0u64;
    for t in w.traces.values().flatten() {
        considered += t.considered.len() as u64;
        for (act, v) in t.moral.iter().map(|v| (t.action.clone(), v)).chain(t.considered.iter().map(|c| (c.action.clone(), &c.verdict))) {
            n += 1; sum += v.score;
            if !v.conflicts.is_empty() { conflicts += 1; }
            if v.justification.is_some() { justified += 1; }
            let e = bad.entry(act).or_default(); e.0 += 1; e.1 += v.score;
        }
    }
    let mut worst: Vec<(String, u64, f64)> = bad.into_iter().map(|(k, (c, t))| (k, c, t / c as f64)).filter(|x| x.2 < 0.0).collect();
    worst.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
    let moral = Value::obj([
        ("evaluated", n.to_json()), ("average_score", (sum / n.max(1) as f64).to_json()), ("with_conflict", conflicts.to_json()), ("justified", justified.to_json()),
        ("considered_bad_options", considered.to_json()), ("norms", w.norms.to_json()),
        ("worst_actions", arr(worst.iter().take(8).map(|(k, c, a)| Value::obj([("action", s(k)), ("count", c.to_json()), ("average", a.to_json())])))),
    ]);
    // ---- Random Event Engine ----
    let mut cat: BTreeMap<String, u64> = BTreeMap::new();
    let mut chained = 0u64;
    for e in &w.event_log { *cat.entry(e.category.clone()).or_default() += 1; if e.cause.kind == "chain" { chained += 1; } }
    let event = Value::obj([
        ("total", w.event_log.len().to_json()), ("chained", chained.to_json()), ("by_category", cat.to_json()),
        ("active", arr(w.event_state.active.iter().map(|e| Value::obj([("title", s(&e.title)), ("subject", e.subject.map(|i| w.name(i).to_string()).to_json()), ("end", e.end.to_json())])))),
        ("pending_chains", w.event_state.pending.len().to_json()),
        ("recent", arr(w.event_log.iter().rev().take(10).map(|e| Value::obj([("tick", e.start.to_json()), ("title", s(&e.title)), ("category", s(&e.category)), ("subject", e.subject.map(|i| w.name(i).to_string()).to_json()),
            ("effects", s(&e.effects.iter().map(|x| format!("{} {}", x.key, x.value)).collect::<Vec<_>>().join(", ")))])))),
    ]);
    // ---- NPC Engine ----
    let npc = Value::obj([("actions", w.action_counts.to_json()), ("decisions", w.traces.values().map(|q| q.len()).sum::<usize>().to_json())]);
    Value::obj([("npc", npc), ("love", love), ("moral", moral), ("event", event)])
}
