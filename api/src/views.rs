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
