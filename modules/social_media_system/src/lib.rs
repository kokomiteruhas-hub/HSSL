//! Social Media: akun, posting, komentar, like, repost, follow, feed, tren.
//! Semua angka dihitung dari aktivitas tersimpan.
use hsl_shared::{record, NpcId, Result};
use std::collections::{BTreeMap, BTreeSet};

record!(pub struct Account { pub npc: NpcId, pub handle: String, pub following: BTreeSet<NpcId> });
record!(pub struct Comment { pub author: NpcId, pub tick: u64, pub valence: f64 });
record!(pub struct Post {
    pub id: u64,
    pub author: NpcId,
    pub tick: u64,
    pub topic: String,
    pub text: String,
    pub valence: f64,
    /// kunci pengetahuan penulis yang menjadi sumber posting
    pub fact_key: String,
    pub repost_of: Option<u64>,
    pub likes: BTreeMap<NpcId, u64>,
    pub comments: Vec<Comment>,
});
record!(pub struct Platform { pub accounts: BTreeMap<NpcId, Account>, pub posts: BTreeMap<u64, Post>, pub next_post: u64 });
record!(pub struct Trend { pub topic: String, pub score: f64, pub posts: u32, pub comments: u32, pub likes: u32, pub authors: u32, pub opinion: f64, pub growth: f64 });

const KEEP_POSTS: usize = 3000;

impl Platform {
    fn need(&self, id: NpcId) -> Result<()> {
        if self.accounts.contains_key(&id) { Ok(()) } else { Err(format!("NPC {id} tidak punya akun")) }
    }
    pub fn follow(&mut self, who: NpcId, whom: NpcId) -> Result<bool> {
        self.need(who)?;
        self.need(whom)?;
        if who == whom { return Err("tidak bisa follow diri sendiri".into()); }
        Ok(self.accounts.get_mut(&who).unwrap().following.insert(whom))
    }
    pub fn post(&mut self, mut p: Post) -> Result<u64> {
        self.need(p.author)?;
        if p.fact_key.is_empty() { return Err("posting tanpa sumber pengetahuan".into()); }
        if p.repost_of.is_some_and(|r| !self.posts.contains_key(&r)) { return Err("repost ke posting yang tidak ada".into()); }
        self.next_post += 1;
        p.id = self.next_post;
        self.posts.insert(p.id, p);
        while self.posts.len() > KEEP_POSTS {
            let Some(old) = self.posts.keys().next().copied() else { break };
            self.posts.remove(&old);
            for q in self.posts.values_mut() { if q.repost_of == Some(old) { q.repost_of = None; } }
        }
        Ok(self.next_post)
    }
    pub fn like(&mut self, who: NpcId, post: u64, tick: u64) -> Result<bool> {
        self.need(who)?;
        let p = self.posts.get_mut(&post).ok_or("posting tidak ada")?;
        if p.likes.contains_key(&who) { return Ok(false); }
        p.likes.insert(who, tick);
        Ok(true)
    }
    pub fn comment(&mut self, who: NpcId, post: u64, tick: u64, valence: f64) -> Result<()> {
        self.need(who)?;
        self.posts.get_mut(&post).ok_or("posting tidak ada")?.comments.push(Comment { author: who, tick, valence });
        Ok(())
    }
    /// Feed: posting 72 jam terakhir dari yang diikuti, ditambah yang ramai.
    pub fn feed(&self, viewer: NpcId, now: u64, limit: usize) -> Vec<&Post> {
        let Some(a) = self.accounts.get(&viewer) else { return vec![] };
        let mut items: Vec<(f64, &Post)> = self.posts.values().rev().take_while(|p| p.tick + 72 >= now)
            .filter(|p| p.author != viewer)
            .filter_map(|p| {
                let followed = a.following.contains(&p.author);
                let pop = (p.likes.len() + 2 * p.comments.len()) as f64;
                (followed || pop >= 1.0 || now.saturating_sub(p.tick) <= 6)
                    .then(|| ((if followed { 10.0 } else { 0.0 } + pop) / (1.0 + now.saturating_sub(p.tick) as f64 / 12.0), p))
            }).collect();
        items.sort_by(|x, y| y.0.total_cmp(&x.0).then(y.1.id.cmp(&x.1.id)));
        items.into_iter().take(limit).map(|x| x.1).collect()
    }
    /// Tren jendela 48 jam, dibandingkan 48 jam sebelumnya.
    pub fn trending(&self, now: u64, limit: usize) -> Vec<Trend> {
        let recent = |t: u64| t + 48 > now;
        let prior = |t: u64| t + 96 > now && t + 48 <= now;
        let mut acc: BTreeMap<&str, (Trend, BTreeSet<NpcId>, f64, f64)> = BTreeMap::new();
        for p in self.posts.values() {
            let e = acc.entry(&p.topic).or_default();
            if recent(p.tick) { e.0.posts += 1; e.1.insert(p.author); e.2 += p.valence; e.0.score += 3.0; }
            if prior(p.tick) { e.3 += 3.0; }
            for c in &p.comments {
                if recent(c.tick) { e.0.comments += 1; e.1.insert(c.author); e.0.score += 2.0; }
                if prior(c.tick) { e.3 += 2.0; }
            }
            for &t in p.likes.values() {
                if recent(t) { e.0.likes += 1; e.0.score += 1.0; }
                if prior(t) { e.3 += 1.0; }
            }
        }
        let mut out: Vec<Trend> = acc.into_iter().filter(|(_, e)| e.0.score > 0.0).map(|(topic, (mut t, authors, val, before))| {
            t.topic = topic.to_string();
            t.authors = authors.len() as u32;
            t.opinion = if t.posts > 0 { val / t.posts as f64 } else { 0.0 };
            t.growth = t.score - before;
            t
        }).collect();
        out.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.topic.cmp(&b.topic)));
        out.truncate(limit);
        out
    }
}
