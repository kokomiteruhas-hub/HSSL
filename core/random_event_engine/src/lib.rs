//! Random Event Engine: peristiwa acak yang selalu bersyarat, berpenyebab, dan dapat berantai.
//! Host menyediakan metrik dunia dan subjek; engine mengembalikan peristiwa beserta penyebabnya.
use hsl_shared::{record, Json, NpcId, Result, Rng, Value};
use std::collections::BTreeMap;

record!(pub struct Condition { pub metric: String, pub op: String, pub value: f64 });
record!(pub struct Modifier { pub metric: String, pub weight: f64 });
record!(pub struct Effect { pub key: String, pub value: f64 });
record!(pub struct Branch { pub event: String, pub chance: f64, pub delay: u64, pub conditions: Vec<Condition> });

record!(pub struct EventDef {
    pub id: String,
    /// environment | social | economy | personal | community
    pub category: String,
    pub title: String,
    /// world | person
    pub scope: String,
    pub conditions: Vec<Condition>,
    /// peluang per evaluasi; 0 = hanya lewat rantai
    pub chance: f64,
    pub modifiers: Vec<Modifier>,
    pub duration: u64,
    pub cooldown: u64,
    pub effects: Vec<Effect>,
    pub branches: Vec<Branch>,
});

record!(pub struct Observed { pub metric: String, pub actual: f64, pub op: String, pub threshold: f64 });
record!(pub struct Cause { pub kind: String, pub conditions: Vec<Observed>, pub probability: f64, pub roll: f64, pub parent: Option<u64> });
record!(pub struct Occurrence { pub uid: u64, pub def: String, pub category: String, pub title: String, pub subject: Option<NpcId>, pub start: u64, pub end: u64, pub cause: Cause, pub effects: Vec<Effect> });
record!(pub struct Pending { pub def: String, pub due: u64, pub parent: u64, pub subject: Option<NpcId>, pub chance: f64, pub conditions: Vec<Condition> });
record!(pub struct EventState { pub next_uid: u64, pub active: Vec<Occurrence>, pub pending: Vec<Pending>, pub cooldown: BTreeMap<String, u64> });

pub type Metrics = BTreeMap<String, f64>;
record!(pub struct Subject { pub id: NpcId, pub metrics: BTreeMap<String, f64> });

/// Definisi bawaan (data, bukan kode).
pub fn default_defs() -> Vec<EventDef> {
    let v = Value::parse(include_str!("default_events.json")).expect("default_events.json");
    Vec::from_json(&v).expect("skema default_events.json")
}

pub fn validate_defs(defs: &[EventDef]) -> Result<()> {
    for d in defs {
        if d.conditions.is_empty() { return Err(format!("event {} tanpa syarat konteks", d.id)); }
        if !["world", "person"].contains(&d.scope.as_str()) { return Err(format!("event {}: scope tidak valid", d.id)); }
        for c in d.conditions.iter().chain(d.branches.iter().flat_map(|b| &b.conditions)) {
            if ![">", "<"].contains(&c.op.as_str()) { return Err(format!("event {}: operator {}", d.id, c.op)); }
        }
        for b in &d.branches {
            if !defs.iter().any(|x| x.id == b.event) { return Err(format!("event {}: cabang ke {} tidak ada", d.id, b.event)); }
        }
    }
    Ok(())
}

/// Semua syarat harus terpenuhi; metrik yang tidak ada berarti tidak terpenuhi.
fn check(conds: &[Condition], world: &Metrics, person: Option<&Metrics>) -> Option<Vec<Observed>> {
    conds.iter().map(|c| {
        let actual = person.and_then(|p| p.get(&c.metric)).or_else(|| world.get(&c.metric)).copied()?;
        let pass = if c.op == ">" { actual > c.value } else { actual < c.value };
        pass.then(|| Observed { metric: c.metric.clone(), actual, op: c.op.clone(), threshold: c.value })
    }).collect()
}

fn probability(d: &EventDef, world: &Metrics, person: Option<&Metrics>) -> f64 {
    let m: f64 = d.modifiers.iter()
        .map(|m| m.weight * person.and_then(|p| p.get(&m.metric)).or_else(|| world.get(&m.metric)).copied().unwrap_or(0.0))
        .sum();
    (d.chance * (1.0 + m).max(0.0)).min(1.0)
}

impl EventState {
    pub fn is_active(&self, def: &str) -> bool { self.active.iter().any(|a| a.def == def) }

    fn fire(&mut self, d: &EventDef, subject: Option<NpcId>, tick: u64, cause: Cause) -> Occurrence {
        self.next_uid += 1;
        let o = Occurrence {
            uid: self.next_uid, def: d.id.clone(), category: d.category.clone(), title: d.title.clone(),
            subject, start: tick, end: tick + d.duration, cause, effects: d.effects.clone(),
        };
        self.cooldown.insert(key(&d.id, subject), tick + d.duration + d.cooldown);
        for b in &d.branches {
            self.pending.push(Pending { def: b.event.clone(), due: tick + b.delay, parent: o.uid, subject, chance: b.chance, conditions: b.conditions.clone() });
        }
        self.active.push(o.clone());
        o
    }

    /// Satu evaluasi: akhiri yang selesai, proses cabang jatuh tempo, lalu peristiwa spontan.
    pub fn step(&mut self, defs: &[EventDef], world: &Metrics, subjects: &[Subject], tick: u64, rng: &mut Rng) -> Vec<Occurrence> {
        self.active.retain(|a| a.end > tick);
        let mut out = Vec::new();
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending).into_iter().partition(|p| p.due <= tick);
        self.pending = later;
        for p in due {
            let Some(d) = defs.iter().find(|d| d.id == p.def) else { continue };
            let person = p.subject.and_then(|s| subjects.iter().find(|x| x.id == s)).map(|x| &x.metrics);
            if p.subject.is_some() && person.is_none() { continue; }
            let Some(mut obs) = check(&p.conditions, world, person) else { continue };
            // syarat milik event anak juga tetap berlaku
            let Some(own) = check(&d.conditions, world, person) else { continue };
            obs.extend(own);
            let roll = rng.f();
            if roll < p.chance {
                out.push(self.fire(d, p.subject, tick, Cause { kind: "chain".into(), conditions: obs, probability: p.chance, roll, parent: Some(p.parent) }));
            }
        }
        for d in defs.iter().filter(|d| d.chance > 0.0) {
            let targets: Vec<Option<&Subject>> = if d.scope == "world" { vec![None] } else { subjects.iter().map(Some).collect() };
            for t in targets {
                let subject = t.map(|s| s.id);
                if self.cooldown.get(&key(&d.id, subject)).is_some_and(|&until| tick < until) { continue; }
                let person = t.map(|s| &s.metrics);
                let Some(obs) = check(&d.conditions, world, person) else { continue };
                let p = probability(d, world, person);
                let roll = rng.f();
                if roll < p {
                    out.push(self.fire(d, subject, tick, Cause { kind: "conditions".into(), conditions: obs, probability: p, roll, parent: None }));
                }
            }
        }
        out
    }
}

fn key(def: &str, subject: Option<NpcId>) -> String {
    match subject { Some(s) => format!("{def}#{s}"), None => def.to_string() }
}

pub fn dispatch(req: &Value) -> Result<Value> {
    match req.req::<String>("op")?.as_str() {
        "default_defs" => Ok(default_defs().to_json()),
        "step" => {
            let defs: Vec<EventDef> = req.req("defs")?;
            validate_defs(&defs)?;
            let mut state: EventState = req.req("state")?;
            let mut rng = Rng::new(req.req("seed")?);
            let fired = state.step(&defs, &req.req("world")?, &req.req::<Vec<Subject>>("subjects")?, req.req("tick")?, &mut rng);
            Ok(Value::obj([("state", state.to_json()), ("fired", fired.to_json()), ("seed", rng.to_json())]))
        }
        other => Err(format!("op Event Engine tidak dikenal: {other}")),
    }
}

hsl_shared::export_engine!(hsl_events_call, hsl_events_free, dispatch);
