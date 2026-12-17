//! Economy System: buku besar tertutup dalam satuan bulat. Total uang hanya berubah lewat mint/burn tercatat.
use hsl_shared::{record, NpcId, Result};
use std::collections::BTreeMap;

record!(pub struct Economy { pub balances: BTreeMap<String, i64>, pub minted: i64, pub burned: i64, pub price_index: f64 });

pub fn npc(id: NpcId) -> String { format!("npc:{id}") }
pub fn business(id: u32) -> String { format!("biz:{id}") }
pub const TREASURY: &str = "treasury";

impl Economy {
    pub fn balance(&self, acct: &str) -> i64 { self.balances.get(acct).copied().unwrap_or(0) }
    pub fn mint(&mut self, to: &str, amount: i64) {
        let a = amount.max(0);
        *self.balances.entry(to.to_string()).or_default() += a;
        self.minted += a;
    }
    pub fn burn(&mut self, from: &str, amount: i64) -> i64 {
        let a = amount.clamp(0, self.balance(from));
        if a > 0 { *self.balances.get_mut(from).unwrap() -= a; self.burned += a; }
        a
    }
    /// Pindahkan uang; gagal bila saldo kurang.
    pub fn transfer(&mut self, from: &str, to: &str, amount: i64) -> Result<()> {
        if amount < 0 || self.balance(from) < amount { return Err(format!("saldo {from} tidak cukup")); }
        if amount == 0 { return Ok(()); }
        *self.balances.get_mut(from).unwrap() -= amount;
        *self.balances.entry(to.to_string()).or_default() += amount;
        Ok(())
    }
    pub fn total(&self) -> i64 { self.balances.values().sum() }
    pub fn balanced(&self) -> bool { self.total() == self.minted - self.burned && self.balances.values().all(|&v| v >= 0) }
}
