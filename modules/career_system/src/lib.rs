//! Career System: tempat kerja, lowongan, kinerja, promosi, pemutusan kerja.
use hsl_shared::{clamp01, record, NpcId, Result};
use std::collections::BTreeMap;

record!(pub struct Employer { pub id: u32, pub name: String, pub wage: i64, pub slots: u32 });
record!(pub struct Job { pub employer: u32, pub level: u32, pub performance: f64, pub since: u64 });
record!(pub struct Careers { pub employers: BTreeMap<u32, Employer>, pub jobs: BTreeMap<NpcId, Job> });

impl Careers {
    pub fn staff(&self, employer: u32) -> usize { self.jobs.values().filter(|j| j.employer == employer).count() }
    pub fn vacancy(&self) -> Option<u32> {
        // satu lintasan atas `jobs` (sebelumnya satu lintasan per tempat kerja); hasil sama: tempat kerja pertama menurut id yang masih punya slot
        let mut staff: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
        for j in self.jobs.values() { *staff.entry(j.employer).or_default() += 1; }
        self.employers.values().find(|e| staff.get(&e.id).copied().unwrap_or(0) < e.slots).map(|e| e.id)
    }
    pub fn hire(&mut self, npc: NpcId, employer: u32, tick: u64) -> Result<()> {
        let e = self.employers.get(&employer).ok_or("tempat kerja tidak ada")?;
        if self.jobs.contains_key(&npc) { return Err("sudah bekerja".into()); }
        if self.staff(employer) as u32 >= e.slots { return Err("tidak ada lowongan".into()); }
        self.jobs.insert(npc, Job { employer, level: 1, performance: 0.5, since: tick });
        Ok(())
    }
    pub fn fire(&mut self, npc: NpcId) -> bool { self.jobs.remove(&npc).is_some() }
    pub fn worked(&mut self, npc: NpcId, quality: f64) {
        if let Some(j) = self.jobs.get_mut(&npc) { j.performance = clamp01(j.performance + (quality - j.performance) * 0.05); }
    }
    pub fn promote(&mut self, npc: NpcId) {
        if let Some(j) = self.jobs.get_mut(&npc) { j.level = (j.level + 1).min(5); }
    }
    pub fn pay(&self, npc: NpcId) -> i64 {
        self.jobs.get(&npc).and_then(|j| self.employers.get(&j.employer).map(|e| e.wage + e.wage * (j.level as i64 - 1) / 4)).unwrap_or(0)
    }
}
