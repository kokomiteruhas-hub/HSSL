//! Penyuntingan dunia untuk HSS Lab: membuat NPC baru dan mengubah kepribadian/nilai.
//! Perubahan ini disengaja oleh pengguna dan dicatat sebagai aktivitas "lab_edit"; tidak ada yang tersembunyi.
use crate::world::*;
use hsl_economy as eco;
use hsl_shared::{clamp01, NpcId, Result, Value};

const PERSONALITY: [&str; 5] = ["openness", "conscientiousness", "extraversion", "agreeableness", "neuroticism"];
const VALUES: [&str; 6] = ["empathy", "honesty", "fairness", "loyalty", "responsibility", "principle"];

fn read_traits(given: Option<&Value>, allowed: &[&str], what: &str) -> Result<Vec<(String, f64)>> {
    let Some(v) = given else { return Ok(vec![]) };
    let Value::Obj(m) = v else { return Err(format!("{what} harus objek")) };
    let mut out = vec![];
    for (k, x) in m {
        if !allowed.contains(&k.as_str()) { return Err(format!("{what}: sifat tidak dikenal '{k}' (pilihan: {})", allowed.join(", "))); }
        let n = match x { Value::Num(n) => *n, Value::Int(i) => *i as f64, _ => return Err(format!("{what}.{k} harus angka")) };
        if !(0.0..=1.0).contains(&n) { return Err(format!("{what}.{k} harus 0..1, diberi {n}")); }
        out.push((k.clone(), n));
    }
    Ok(out)
}

impl World {
    fn apply_traits(&mut self, id: NpcId, p: &[(String, f64)], v: &[(String, f64)]) {
        let n = self.npcs.get_mut(&id).unwrap();
        for (k, x) in p {
            let x = clamp01(*x);
            match k.as_str() {
                "openness" => n.mind.personality.openness = x, "conscientiousness" => n.mind.personality.conscientiousness = x,
                "extraversion" => n.mind.personality.extraversion = x, "agreeableness" => n.mind.personality.agreeableness = x,
                _ => n.mind.personality.neuroticism = x,
            }
        }
        for (k, x) in v {
            let x = clamp01(*x);
            match k.as_str() {
                "empathy" => n.values.empathy = x, "honesty" => n.values.honesty = x, "fairness" => n.values.fairness = x,
                "loyalty" => n.values.loyalty = x, "responsibility" => n.values.responsibility = x, _ => n.values.principle = x,
            }
        }
    }

    /// Ubah kepribadian dan/atau nilai moral satu NPC. Semua masukan divalidasi sebelum ada yang berubah.
    pub fn edit_npc(&mut self, id: NpcId, personality: Option<&Value>, values: Option<&Value>, health: Option<f64>) -> Result<()> {
        if !self.npcs.contains_key(&id) { return Err(format!("NPC {id} tidak terdaftar")); }
        let p = read_traits(personality, &PERSONALITY, "personality")?;
        let v = read_traits(values, &VALUES, "values")?;
        if let Some(h) = health { if !(0.0..=1.0).contains(&h) { return Err("health harus 0..1".into()); } }
        if p.is_empty() && v.is_empty() && health.is_none() { return Err("tidak ada perubahan (personality, values, atau health)".into()); }
        self.apply_traits(id, &p, &v);
        if let Some(h) = health { self.npcs.get_mut(&id).unwrap().health = h; }
        let text = format!("Lab: {} disunting ({})", self.npcs[&id].name, p.iter().chain(v.iter()).map(|(k, x)| format!("{k}={x:.2}")).chain(health.map(|h| format!("health={h:.2}"))).collect::<Vec<_>>().join(", "));
        self.log("lab_edit", Some(id), None, Source { kind: "rule".into(), id: 0 }, text);
        Ok(())
    }

    /// Tambah satu warga dewasa baru (rumah tangga sendiri, tanpa ikatan; ikatan terbentuk lewat simulasi).
    #[allow(clippy::too_many_arguments)]
    pub fn create_npc(&mut self, name: &str, age: u32, gender: &str, attracted_to: &str, money: i64, personality: Option<&Value>, values: Option<&Value>) -> Result<NpcId> {
        if name.trim().is_empty() || name.len() > 40 { return Err("nama 1-40 karakter".into()); }
        if !(18..=100).contains(&age) { return Err("usia NPC buatan Lab 18-100".into()); }
        if !["L", "P"].contains(&gender) || !["L", "P", "LP"].contains(&attracted_to) { return Err("gender L|P, attracted_to L|P|LP".into()); }
        if !(0..=100_000).contains(&money) { return Err("uang awal 0-100000".into()); }
        let p = read_traits(personality, &PERSONALITY, "personality")?;
        let v = read_traits(values, &VALUES, "values")?;
        let id = self.npcs.keys().next_back().copied().unwrap_or(0) + 1;
        if id >= PLAYER_BASE { return Err("ruang id NPC habis".into()); }
        let household = self.npcs.keys().filter_map(|&n| self.families.household_of(n)).max().unwrap_or(0) + 1;
        let yd = self.config.year_days as i64;
        let mind = hsl_npc::Mind::new(id, &mut self.rng);
        let values_default = hsl_moral::Values::random(&mut self.rng, mind.personality.agreeableness, mind.personality.conscientiousness);
        self.npcs.insert(id, Npc {
            id, name: name.trim().into(), age, born: self.day() as i64 - age as i64 * yd, gender: gender.into(), attracted_to: attracted_to.into(), alive: true,
            health: 1.0, guilt: 0.0, location: format!("home:{household}"), activity: "idle".into(), values: values_default, mind,
        });
        self.economy.mint(&eco::npc(id), money);
        self.families.move_to(id, household);
        self.apply_traits(id, &p, &v);
        self.log("lab_edit", Some(id), None, Source { kind: "rule".into(), id: 0 }, format!("Lab: warga baru {} ({age} th) dibuat", name.trim()));
        Ok(id)
    }
}
