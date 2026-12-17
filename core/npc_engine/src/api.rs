//! API JSON stateless: kirim `mind`, terima `mind` yang telah diperbarui.
use crate::*;
use hsl_shared::{Json, Value};

pub fn dispatch(req: &Value) -> Result<Value> {
    let op: String = req.req("op")?;
    if op == "new_mind" {
        let mut rng = Rng::new(req.req("seed")?);
        return Ok(Mind::new(req.req("id")?, &mut rng).to_json());
    }
    let mut mind: Mind = req.req("mind")?;
    let mut out = Value::obj([]);
    match op.as_str() {
        "tick" => mind.tick(req.req("hours")?),
        "experience" => {
            let kind: String = req.req("kind")?;
            let id = memory::remember(&mut mind, req.req("tick")?, &kind, req.req("about")?, req.req("valence")?, req.req("intensity")?, &req.req::<String>("origin")?);
            out.set("memory_id", id.to_json());
        }
        "retrieve" => {
            let kind: Option<String> = req.req("kind")?;
            let hits = memory::retrieve(&mut mind, req.req("tick")?, req.req("about")?, kind.as_deref(), req.req("limit")?);
            out.set("memories", hits.to_json());
        }
        "consolidate" => out.set("report", memory::consolidate(&mut mind, req.req("tick")?).to_json()),
        "learn" => mind.learn(&req.req::<String>("action")?, req.req("reward")?),
        "learn_fact" => {
            let added = mind.learn_fact(req.req("fact")?, req.req("trust")?)?;
            out.set("accepted", added.to_json());
        }
        "decide" => {
            let c: Vec<Candidate> = req.req("candidates")?;
            let mut rng = Rng::new(req.req("seed")?);
            out.set("decision", decide(&mind, req.req("tick")?, &c, &mut rng)?.to_json());
        }
        other => return Err(format!("op NPC Engine tidak dikenal: {other}")),
    }
    out.set("mind", mind.to_json());
    Ok(out)
}
