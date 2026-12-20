//! Family System: rumah tangga dan kekerabatan antar NPC terdaftar.
use hsl_shared::{record, NpcId, Result};
use std::collections::{BTreeMap, BTreeSet};

record!(pub struct Household { pub id: u32, pub members: BTreeSet<NpcId> });
record!(
/// relation: "parent" (a orang tua b) | "sibling" | "spouse"
pub struct Kin { pub a: NpcId, pub b: NpcId, pub relation: String });
record!(pub struct Families { pub households: BTreeMap<u32, Household>, pub kin: Vec<Kin> });

impl Families {
    pub fn link(&mut self, registry: &BTreeSet<NpcId>, a: NpcId, b: NpcId, relation: &str) -> Result<()> {
        if a == b || !registry.contains(&a) || !registry.contains(&b) { return Err(format!("relasi keluarga tidak valid: {a}-{b}")); }
        if !["parent", "sibling", "spouse"].contains(&relation) { return Err(format!("jenis relasi: {relation}")); }
        if self.relation(a, b).is_some() { return Err(format!("{a} dan {b} sudah berkerabat")); }
        if relation == "spouse" && (self.spouse(a).is_some() || self.spouse(b).is_some()) { return Err("sudah menikah".into()); }
        self.kin.push(Kin { a, b, relation: relation.into() });
        Ok(())
    }
    /// Hubungan b dilihat dari a: "child" | "parent" | "sibling" | "spouse".
    pub fn relation(&self, a: NpcId, b: NpcId) -> Option<&'static str> {
        self.kin.iter().find_map(|k| {
            let forward = k.a == a && k.b == b;
            if !forward && !(k.a == b && k.b == a) { return None; }
            Some(match k.relation.as_str() { "parent" => if forward { "child" } else { "parent" }, "sibling" => "sibling", _ => "spouse" })
        })
    }
    pub fn spouse(&self, a: NpcId) -> Option<NpcId> {
        // cocokkan id dulu (murah) baru jenis relasi; hasil sama dengan menyaring "spouse" lebih dulu
        self.kin.iter().find_map(|k| {
            let other = if k.a == a { k.b } else if k.b == a { k.a } else { return None };
            (k.relation == "spouse").then_some(other)
        })
    }
    pub fn divorce(&mut self, a: NpcId, b: NpcId) {
        self.kin.retain(|k| !(k.relation == "spouse" && ((k.a == a && k.b == b) || (k.a == b && k.b == a))));
    }
    pub fn household_of(&self, id: NpcId) -> Option<u32> {
        self.households.values().find(|h| h.members.contains(&id)).map(|h| h.id)
    }
    pub fn move_to(&mut self, id: NpcId, household: u32) {
        for h in self.households.values_mut() { h.members.remove(&id); }
        self.households.entry(household).or_insert_with(|| Household { id: household, ..Default::default() }).members.insert(id);
        self.households.retain(|_, h| !h.members.is_empty());
    }
}
