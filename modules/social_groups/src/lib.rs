//! Social Groups: perkumpulan berdasarkan minat.
use hsl_shared::{record, NpcId};
use std::collections::{BTreeMap, BTreeSet};

record!(pub struct Group {
    pub id: u32,
    pub name: String,
    /// sifat Big Five yang paling menarik minat anggota
    pub trait_key: String,
    pub members: BTreeSet<NpcId>,
});
record!(pub struct Groups { pub groups: BTreeMap<u32, Group> });

impl Groups {
    pub fn standard() -> Self {
        let mk = |id: u32, name: &str, t: &str| (id, Group { id, name: name.into(), trait_key: t.into(), members: BTreeSet::new() });
        Groups { groups: [mk(1, "Klub Baca", "openness"), mk(2, "Karang Taruna", "extraversion"), mk(3, "Relawan Warga", "agreeableness")].into() }
    }
    pub fn of(&self, npc: NpcId) -> Vec<u32> { self.groups.values().filter(|g| g.members.contains(&npc)).map(|g| g.id).collect() }
}
