//! Op API Narrative & Dialogue Runtime. Pustaka dialog milik game: disimpan di sesi API (bukan di simpanan dunia) dan diimpor ulang saat sesi baru.
//! Riwayat ucapan (anti-pengulangan) ikut tersimpan di dunia.
use crate::Api;
use hsl_dialogue::{Library, Selection};
use hsl_shared::{Json, NpcId, Result, Value};
use std::collections::BTreeMap;

fn s(x: &str) -> Value { Value::Str(x.to_string()) }

impl Api {
    fn lib(&self, v: &Value) -> Result<Library> {
        let id: String = v.req("library")?;
        self.libs.get(&id).cloned().ok_or_else(|| format!("pustaka dialog '{id}' belum diimpor (dialogue_import)"))
    }

    fn flags(v: &Value) -> Value { v.get("flags").cloned().unwrap_or(Value::Obj(BTreeMap::new())) }

    fn selection_view(&self, sel: &Selection) -> Value {
        let mut x = sel.to_json();
        x.set("spoken", Value::Bool(sel.line.is_some()));
        x
    }

    pub(crate) fn dialogue(&mut self, op: &str, v: &Value) -> Result<Value> {
        match op {
            "dialogue_validate" | "dialogue_import" => {
                let lib = Library::parse(v.get("library").ok_or("field 'library' wajib")?).map_err(|e| e.join("; "))?;
                let (errs, warns) = lib.validate();
                if op == "dialogue_validate" {
                    return Ok(Value::obj([("ok", Value::Bool(errs.is_empty())), ("errors", errs.to_json()), ("warnings", warns.to_json()), ("lines", lib.lines.len().to_json())]));
                }
                if !errs.is_empty() { return Err(format!("pustaka ditolak: {}", errs.join("; "))); }
                let (id, n) = (lib.id.clone(), lib.lines.len());
                self.libs.insert(id.clone(), lib);
                Ok(Value::obj([("id", s(&id)), ("lines", n.to_json()), ("warnings", warns.to_json())]))
            }
            "dialogue_libraries" => Ok(Value::Arr(self.libs.values().map(|l| Value::obj([("id", s(&l.id)), ("version", l.version.to_json()), ("lines", l.lines.len().to_json())])).collect())),
            "dialogue_context" => {
                let w = self.world()?;
                w.dialogue_context(v.req("speaker")?, v.req("listener")?, &Self::flags(v))
            }
            "dialogue_say" => {
                let lib = self.lib(v)?;
                let topic = v.str_of("topic").map(str::to_string);
                let record = !matches!(v.get("record"), Some(Value::Bool(false)));
                let (sp, li): (NpcId, NpcId) = (v.req("speaker")?, v.req("listener")?);
                let sel = self.world()?.dialogue_say(&lib, sp, li, topic.as_deref(), &Self::flags(v), record)?;
                Ok(self.selection_view(&sel))
            }
            "dialogue_choose" => {
                let lib = self.lib(v)?;
                let record = !matches!(v.get("record"), Some(Value::Bool(false)));
                let (sp, li): (NpcId, NpcId) = (v.req("speaker")?, v.req("listener")?);
                let (line, choice): (String, String) = (v.req("line")?, v.req("choice")?);
                let sel = self.world()?.dialogue_choose(&lib, sp, li, &line, &choice, &Self::flags(v), record)?;
                Ok(self.selection_view(&sel))
            }
            "dialogue_history" => {
                let limit = v.int_of("limit").unwrap_or(50).clamp(1, 500) as usize;
                let who = v.int_of("npc").map(|n| n as NpcId);
                let w = self.world()?;
                let rows: Vec<Value> = w.dialogue_log.iter().rev().filter(|h| who.is_none_or(|n| h.speaker == n || h.listener == n)).take(limit).map(|h| {
                    let mut x = h.to_json();
                    x.set("speaker_name", s(w.name(h.speaker)));
                    x.set("listener_name", s(w.name(h.listener)));
                    x
                }).collect();
                Ok(Value::Arr(rows))
            }
            "dialogue_explain" => {
                let lib = self.lib(v)?;
                let topic = v.str_of("topic").map(str::to_string);
                let (sp, li): (NpcId, NpcId) = (v.req("speaker")?, v.req("listener")?);
                let w = self.world()?;
                let ctx = w.dialogue_context(sp, li, &Self::flags(v))?;
                let hist: Vec<_> = w.dialogue_log.iter().filter(|h| h.speaker == sp).cloned().collect();
                Ok(Value::Arr(hsl_dialogue::explain(&lib, topic.as_deref(), &ctx, &hist, sp, li, w.tick)))
            }
            "dialogue_test" => self.dialogue_coverage(v),
            _ => Err(format!("op dialog tidak dikenal: {op}")),
        }
    }

    /// Uji cakupan narasi pada dunia yang berjalan: berapa sering tiap baris tersedia/terpilih, baris yang tidak pernah tersedia,
    /// dan topik yang sering tidak mendapat ucapan. Tidak mengubah dunia.
    fn dialogue_coverage(&mut self, v: &Value) -> Result<Value> {
        let lib = self.lib(v)?;
        let samples = v.int_of("samples").unwrap_or(150).clamp(1, 2000) as usize;
        let topic = v.str_of("topic").map(str::to_string);
        let flags = Self::flags(v);
        let fixed_listener = v.int_of("listener").map(|n| n as NpcId);
        let w = self.world()?;
        let speakers: Vec<NpcId> = w.npcs.values().filter(|n| n.alive && n.age >= 18).map(|n| n.id).collect();
        if speakers.len() < 2 { return Err("butuh minimal 2 NPC dewasa".into()); }
        let mut available: BTreeMap<String, u32> = lib.lines.iter().map(|l| (l.id.clone(), 0)).collect();
        let mut chosen = available.clone();
        let mut per_topic: BTreeMap<String, (u32, u32, u64)> = BTreeMap::new(); // (konteks, tanpa ucapan, total eligible)
        let mut tested = 0u32;
        for i in 0..samples {
            let sp = speakers[i % speakers.len()];
            let li = fixed_listener.unwrap_or_else(|| speakers[(i * 7 + 1) % speakers.len()]);
            if li == sp { continue; }
            let Ok(ctx) = w.dialogue_context(sp, li, &flags) else { continue };
            tested += 1;
            let topics: Vec<String> = match &topic { Some(t) => vec![t.clone()], None => { let mut t: Vec<String> = lib.lines.iter().map(|l| l.topic.clone()).collect(); t.sort(); t.dedup(); t } };
            for t in topics {
                let sel = hsl_dialogue::select(&lib, Some(&t), &ctx, &[], sp, li, w.tick, i as u64 * 2654435761);
                let e = per_topic.entry(t.clone()).or_default();
                e.0 += 1;
                e.2 += sel.eligible as u64;
                match &sel.line { Some(l) => *chosen.get_mut(&l.id).unwrap() += 1, None => e.1 += 1 }
                for ex in hsl_dialogue::explain(&lib, Some(&t), &ctx, &[], sp, li, w.tick) {
                    if matches!(ex.get("passed"), Some(Value::Bool(true))) { *available.get_mut(ex.str_of("line").unwrap_or("")).unwrap() += 1; }
                }
            }
        }
        let unreachable: Vec<String> = available.iter().filter(|(_, &n)| n == 0).map(|(k, _)| k.clone()).collect();
        let never_chosen: Vec<String> = chosen.iter().filter(|(k, &n)| n == 0 && available[*k] > 0).map(|(k, _)| k.clone()).collect();
        Ok(Value::obj([
            ("contexts", tested.to_json()),
            ("lines", Value::Obj(lib.lines.iter().map(|l| (l.id.clone(), Value::obj([("topic", s(&l.topic)), ("available", available[&l.id].to_json()), ("chosen", chosen[&l.id].to_json())]))).collect())),
            ("unreachable", unreachable.to_json()),
            ("available_but_never_chosen", never_chosen.to_json()),
            ("topics", Value::Obj(per_topic.into_iter().map(|(t, (n, none, el))| (t, Value::obj([
                ("contexts", n.to_json()), ("no_line_rate", (none as f64 / n.max(1) as f64).to_json()), ("mean_eligible", (el as f64 / n.max(1) as f64).to_json())]))).collect())),
        ]))
    }
}
