//! Social Media (stage 2): a football feed inside the game world. Accounts for
//! the own club, squad players and league stars, fans/ultras, the journalists
//! of medien.rs, the league, your manager and rival managers. Posts are
//! generated from real events (own results, signings/sales, injuries and
//! recoveries, awards/team of the week, transfer rumours, derbies) on the
//! existing day tick and after the own match; posting, liking, following and
//! replying move fans/media/board (klima) and player morale (mensch) a
//! little. State lives in Career with serde defaults, so old saves load and
//! get their accounts and a seeded feed on first use. The archive is pruned
//! to MAX_BEITRAEGE, keeping the important posts. Texts: ui.soc.* (DE+EN).
//! Stage 3 adds the incidents: a playing-time complaint you answer in public,
//! in private or not at all; a rare social-media scandal (player or manager);
//! a rumour that goes viral and heats the market for a fortnight (ask_price
//! and incoming offers read social_hitze); a board warning after repeated
//! reckless digs; and inbox notes for the big posts, deduplicated so the
//! inbox stays quiet. Open incidents expire after five days with the
//! ignoring consequence. Uploaded phone photos live as
//! "social_uploads/<name>" in the career folder (handy/mod.rs upload route),
//! so the desktop feed shows them like gallery pictures.
use crate::game::{Action, Career};
use crate::world::MatchResult;
use serde::{Deserialize, Serialize};

pub const MAX_BEITRAEGE: usize = 300;
/// Generated posts per day at most (match posts included), so the feed breathes.
const MAX_JE_TAG: u8 = 5;
pub const TOENE: [&str; 4] = ["motivation", "dank", "stichelei", "klarstellung"]; // roh

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Konto {
    /// Stable id: "ich", "verein", "fans", "ultras", "liga", "spieler:<idx>",
    /// "journalist:<i>", "trainer:<club idx>".
    pub id: String,
    /// ich | verein | spieler | fans | ultras | journalist | liga | trainer
    pub art: String,
    pub name: String,
    pub handle: String,
    pub spieler: Option<usize>,
    pub verein: Option<usize>,
    pub follower: u64,
    pub farbe: u32,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Kommentar {
    pub autor: String, // account id
    pub text: String,
    pub tag: u32, // abs day
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Beitrag {
    pub id: u64,
    pub autor: String, // account id
    pub text: String,
    /// Gallery picture (ingamebilder datei) attached to the post.
    pub foto: Option<String>,
    pub likes: u64,
    pub gemocht: bool, // liked by you
    pub kommentare: Vec<Kommentar>,
    pub tag: u32, // abs day
    /// spiel | derby | transfer | verletzung | genesung | preis | geruecht |
    /// vorschau | alltag | eigen | meilenstein | start
    pub art: String,
    pub ton: String, // your posts: one of TOENE, else ""
    /// Kept when the archive is pruned (your posts, derbies, signings, awards…).
    pub wichtig: bool,
    /// The player / event-engine record this post is about (x_wahl links the
    /// answer to exactly these, never to the newest rumour).
    #[serde(default)]
    pub spieler: Option<usize>,
    #[serde(default)]
    pub ereignis: u64,
}

/// An open social-media incident (stage 3): klage (playing-time complaint),
/// skandal_spieler or skandal_trainer. Answered from the inbox choice, the
/// phone or the desktop feed; `wahl` keeps the answer that was given.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Ereignis {
    pub id: u64,
    pub art: String,
    pub spieler: Option<usize>,
    pub beitrag: u64, // the feed post it hangs on
    pub tag: u32,     // abs day it broke
    pub erledigt: bool,
    pub wahl: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Social {
    pub konten: Vec<Konto>,
    pub beitraege: Vec<Beitrag>, // newest first
    pub folgt: Vec<String>,      // account ids you follow
    pub naechste_id: u64,
    /// Accounts and the event snapshots stand (false in old saves).
    pub bereit: bool,
    // event snapshots for the generator's diffs
    pub kader_ids: Vec<u32>,
    pub verletzt: Vec<(u32, bool)>, // player id -> injured
    pub ehrungen_gesehen: usize,
    pub preise_gesehen: usize,
    pub geruechte_gesehen: Vec<(usize, u32)>,
    pub ergebnisse_gesehen: usize,
    pub derby_gemeldet: Vec<(usize, u32)>, // (opponent club, fixture abs day)
    /// (abs day, generated posts that day)
    pub tag_stand: (u32, u8),
    /// Last own result for the tone effects: (abs day, goals for, against, derby).
    pub letzte_lage: Option<(u32, u8, u8, bool)>,
    /// (abs day, posts, likes, follows, replies) with an effect that day.
    pub wirkung: (u32, u8, u8, u8, u8),
    /// Posts/accounts whose like/follow already had its effect (no farming).
    pub belohnt: Vec<u64>,
    pub folgt_belohnt: Vec<String>,
    pub meilensteine: Vec<String>,
    // stage 3: incidents, viral-rumour heat, reckless posts, inbox notes
    pub ereignisse: Vec<Ereignis>,
    pub ereignis_nr: u64,
    /// (player, heat until abs day, price/interest factor 0.03..0.15)
    pub hitze: Vec<(usize, u32, f32)>,
    /// abs days of reckless posts of yours (digs that landed badly)
    pub sembrono: Vec<u32>,
    pub board_warnungen: u32,
    pub board_warnung_zuletzt: u32,
    /// inbox-note keys already sent (no spam), oldest first
    pub notifiziert: Vec<String>,
    /// (abs day, info notes that day); choice incidents are not counted
    pub melden_stand: (u32, u8),
    /// (player id, abs day of his last complaint)
    pub klage_zuletzt: Vec<(u32, u32)>,
    pub skandal_zuletzt: u32,
}

fn t(k: &str) -> &'static str { crate::inhalt::t(k) }

/// Deterministic 0..1 from text parts (no rng draw, so other systems keep
/// their sequence; same day, same post).
fn hash(teile: &[&str]) -> f32 {
    let mut h: u64 = 1469598103934665603;
    for s in teile { for b in s.bytes() { h ^= b as u64; h = h.wrapping_mul(1099511628211); } h ^= 0xff; }
    (h % 100000) as f32 / 100000.0
}
fn variante(basis: &str, salz: &str) -> String {
    let n = crate::inhalt::varianten(basis);
    if n <= 1 { return basis.to_string(); }
    let i = (hash(&[basis, salz]) * n as f32) as usize % n;
    crate::inhalt::variante_key(basis, i)
}
pub fn slug(name: &str) -> String {
    let mut s = String::new();
    for ch in name.chars() {
        match ch {
            'ä' | 'Ä' => s.push_str("ae"), 'ö' | 'Ö' => s.push_str("oe"), 'ü' | 'Ü' => s.push_str("ue"),
            'ß' => s.push_str("ss"), 'é' | 'è' | 'ê' => s.push('e'), 'á' | 'à' => s.push('a'),
            'í' | 'ì' => s.push('i'), 'ó' | 'ò' => s.push('o'), 'ú' | 'ù' => s.push('u'),
            'ñ' => s.push('n'), 'ç' => s.push('c'),
            c if c.is_ascii_alphanumeric() => s.push(c.to_ascii_lowercase()),
            _ => {}
        }
    }
    if s.is_empty() { "konto".into() } else { s }
}
/// 1234567 -> "1.2M", 12345 -> "12.3k" (display only).
pub fn follower_text(n: u64) -> String {
    if n >= 1_000_000 { format!("{:.1}M", n as f64 / 1e6) }
    else if n >= 10_000 { format!("{:.1}k", n as f64 / 1e3) }
    else { format!("{n}") }
}

impl Career {
    pub fn social_konto(&self, id: &str) -> Option<&Konto> { self.social.konten.iter().find(|k| k.id == id) }
    pub fn social_folgt(&self, id: &str) -> bool { self.social.folgt.iter().any(|x| x == id) }

    fn konto_setzen(&mut self, k: Konto) {
        match self.social.konten.iter_mut().find(|x| x.id == k.id) {
            // name/handle/colour follow the world; followers are the saved state
            Some(alt) => { let f = alt.follower.max(k.follower.min(alt.follower.max(1))); alt.name = k.name; alt.handle = k.handle; alt.art = k.art; alt.spieler = k.spieler; alt.verein = k.verein; alt.farbe = k.farbe; if alt.follower == 0 { alt.follower = f; } }
            None => self.social.konten.push(k),
        }
    }

    /// Accounts for everyone who belongs in the feed, refreshed from the world:
    /// you, the club, fans/ultras, the league, the journalists, the best of
    /// your squad, league stars and rival managers. First use also snapshots
    /// the event state (old saves get no backlog) and seeds the feed.
    pub fn social_an(&mut self) {
        self.journalisten_an();
        let cl = self.club().clone();
        let liga_name = self.world.leagues[self.league()].anzeige();
        let verein_follower = ((cl.rep / 10.0).powi(3) * 1000.0) as u64 + 5000;
        let ich_follower = ((self.trainerruf() / 10.0).powi(3) * 400.0) as u64 + 2000;
        let konten = vec![
            Konto { id: "ich".into(), art: "ich".into(), name: self.coach.clone(), handle: slug(&self.coach), spieler: None, verein: Some(self.own), follower: ich_follower, farbe: cl.c1 },
            Konto { id: "verein".into(), art: "verein".into(), name: cl.name.clone(), handle: slug(&cl.short), spieler: None, verein: Some(self.own), follower: verein_follower, farbe: cl.c1 },
            Konto { id: "fans".into(), art: "fans".into(), name: crate::tf!("ui.soc.fans_name", cl.short), handle: format!("{}fans", slug(&cl.short)), spieler: None, verein: Some(self.own), follower: verein_follower / 20 + 800, farbe: cl.c2 },
            Konto { id: "ultras".into(), art: "ultras".into(), name: crate::tf!("ui.soc.ultras_name", cl.short), handle: format!("{}ultras", slug(&cl.short)), spieler: None, verein: Some(self.own), follower: verein_follower / 50 + 300, farbe: 0x141414 },
            Konto { id: "liga".into(), art: "liga".into(), name: liga_name.clone(), handle: slug(&liga_name), spieler: None, verein: None, follower: verein_follower * 3 + 100_000, farbe: 0x37003c },
        ];
        for k in konten { self.konto_setzen(k); }
        for (i, (name, _, _)) in self.me.journalisten.clone().into_iter().enumerate().take(6) {
            let f = 30_000 + (hash(&["journalist", &name]) * 270_000.0) as u64;
            self.konto_setzen(Konto { id: format!("journalist:{i}"), art: "journalist".into(), name: name.clone(), handle: slug(&name), spieler: None, verein: None, follower: f, farbe: 0x555555 });
        }
        // your best players, then the league's stars
        let mut eigene = self.squad();
        eigene.sort_by(|&a, &b| self.world.players[b].ovr.partial_cmp(&self.world.players[a].ovr).unwrap_or(std::cmp::Ordering::Equal));
        let liga_vereine = self.world.leagues[self.league()].teams.clone();
        let mut sterne: Vec<usize> = self.world.players.iter().enumerate()
            .filter(|(_, p)| p.team >= 0 && p.team != self.own as i32 && p.youth == 0 && liga_vereine.contains(&(p.team as usize)))
            .map(|(i, _)| i).collect();
        sterne.sort_by(|&a, &b| self.world.players[b].ovr.partial_cmp(&self.world.players[a].ovr).unwrap_or(std::cmp::Ordering::Equal));
        for p in eigene.into_iter().take(14).chain(sterne.into_iter().take(5)) {
            let pl = &self.world.players[p];
            let (name, ovr, team) = (pl.name.clone(), pl.ovr, pl.team);
            let farbe = if team >= 0 { self.world.clubs[team as usize].c1 } else { 0x888888 };
            let f = (((ovr - 45.0).max(1.0)).powi(2) * 220.0) as u64 + 1000;
            self.konto_setzen(Konto { id: format!("spieler:{p}"), art: "spieler".into(), name: name.clone(), handle: slug(&name), spieler: Some(p), verein: (team >= 0).then_some(team as usize), follower: f, farbe });
        }
        // rival managers: the next opponent, derby/rival clubs, the league's biggest
        let mut gegner: Vec<usize> = vec![];
        if let Some(f) = self.next_match() { gegner.push(if f.h == self.own { f.a } else { f.h }); }
        for r in &self.rivalen { if !gegner.contains(&r.verein) { gegner.push(r.verein); } }
        let mut gross = liga_vereine.clone();
        gross.sort_by(|&a, &b| self.world.clubs[b].rep.partial_cmp(&self.world.clubs[a].rep).unwrap_or(std::cmp::Ordering::Equal));
        for g in gross { if g != self.own && !gegner.contains(&g) { gegner.push(g); } }
        let gegner: Vec<usize> = gegner.into_iter().filter(|&g| g != self.own && g < self.world.clubs.len()).take(4).collect();
        for g in gegner.clone() {
            let c = &self.world.clubs[g];
            if c.manager.is_empty() { continue; }
            let (name, kurz, rep, farbe) = (c.manager.clone(), c.short.clone(), c.rep, c.c1);
            let f = ((rep / 10.0).powi(3) * 350.0) as u64 + 1500;
            self.konto_setzen(Konto { id: format!("trainer:{g}"), art: "trainer".into(), name: name.clone(), handle: format!("{}{}", slug(&name), slug(&kurz)), spieler: None, verein: Some(g), follower: f, farbe });
        }
        // X (stage 4): pundit, transfer insider, super-agent, media outlet, rival clubs
        let x_konten = vec![
            Konto { id: "pundit".into(), art: "pundit".into(), name: "The Pundit".into(), handle: "thepundit".into(), spieler: None, verein: None, follower: 2_400_000, farbe: 0x1d9bf0 },
            Konto { id: "insider".into(), art: "insider".into(), name: "Transfer Insider".into(), handle: "transferinsider".into(), spieler: None, verein: None, follower: 8_900_000, farbe: 0x111111 },
            Konto { id: "agent".into(), art: "agent".into(), name: "Super Agent".into(), handle: "superagent".into(), spieler: None, verein: None, follower: 640_000, farbe: 0x7c3aed },
            Konto { id: "media".into(), art: "media".into(), name: "Football Daily".into(), handle: "footballdaily".into(), spieler: None, verein: None, follower: 5_100_000, farbe: 0xc8102e },
        ];
        for k in x_konten { self.konto_setzen(k); }
        for g in gegner.iter().take(3) {
            let c = &self.world.clubs[*g];
            let (name, kurz, rep, farbe) = (c.name.clone(), c.short.clone(), c.rep, c.c1);
            let f = ((rep / 10.0).powi(3) * 900.0) as u64 + 4000;
            self.konto_setzen(Konto { id: format!("verein:{g}"), art: "verein".into(), name, handle: slug(&kurz), spieler: None, verein: Some(*g), follower: f, farbe });
        }
        if self.social.meilensteine.is_empty() {
            // milestones already standing in an old save are marked, not posted
            for id in ["verein", "ich"] {
                if let Some(k) = self.social_konto(id).cloned() {
                    for stufe in [10_000u64, 25_000, 50_000, 100_000, 250_000, 500_000, 1_000_000, 2_500_000, 5_000_000, 10_000_000] {
                        if k.follower >= stufe { self.social.meilensteine.push(format!("{id}:{stufe}")); }
                    }
                }
            }
        }
        if !self.social.bereit {
            self.social.bereit = true;
            self.social.kader_ids = self.squad().iter().map(|&p| self.world.players[p].id).collect();
            self.social.verletzt = self.squad().iter().map(|&p| (self.world.players[p].id, self.world.players[p].inj > 0)).collect();
            self.social.ehrungen_gesehen = self.ehrungen.len();
            self.social.preise_gesehen = self.preise.len();
            self.social.geruechte_gesehen = self.me.geruechte.iter().map(|g| (g.0, g.1)).collect();
            self.social.ergebnisse_gesehen = self.results.len();
            if self.social.beitraege.is_empty() { self.social_start(); }
        }
        self.social_kuerzen();
    }

    /// The seeded feed of a fresh/old save: club, fans and your best player,
    /// all from the real state (next match, table place, top scorer).
    fn social_start(&mut self) {
        let abs = self.abs();
        let platz = self.world.rank_of(self.own);
        let naechstes = self.next_match().map(|f| {
            let g = if f.h == self.own { f.a } else { f.h };
            self.world.clubs[g].name.clone()
        }).unwrap_or_default();
        let verein = self.club().name.clone();
        let salz = abs.to_string();
        let texte = [
            ("verein", crate::tf!(&variante("ui.soc.start.verein", &salz), verein.clone(), naechstes.clone()), "start"),
            ("fans", crate::tf!(&variante("ui.soc.start.fans", &salz), verein.clone(), platz), "start"),
        ];
        for (autor, text, art) in texte { self.beitrag(autor, text, None, art, true); }
        if let Some(&p) = self.squad().iter().max_by(|&&a, &&b| self.world.players[a].ovr.partial_cmp(&self.world.players[b].ovr).unwrap_or(std::cmp::Ordering::Equal)) {
            let text = crate::tf!(&variante("ui.soc.start.spieler", &salz), verein);
            self.beitrag(&format!("spieler:{p}"), text, None, "start", false);
        }
        if !self.letzte_elf.is_empty() {
            let namen: Vec<String> = self.letzte_elf.iter().take(5).filter_map(|id| self.world.players.iter().find(|p| p.id == *id).map(|p| p.name.clone())).collect();
            if !namen.is_empty() {
                let text = crate::tf!("ui.soc.elf_der_woche", namen.join(", "));
                self.beitrag("liga", text, None, "preis", true);
            }
        }
    }

    fn tag_zaehlen(&mut self) -> bool {
        let abs = self.abs();
        if self.social.tag_stand.0 != abs { self.social.tag_stand = (abs, 0); }
        if self.social.tag_stand.1 >= MAX_JE_TAG { return false; }
        self.social.tag_stand.1 += 1;
        true
    }

    /// One generated post (newest first), with fan comments on the big ones.
    fn beitrag(&mut self, autor: &str, text: String, foto: Option<String>, art: &str, wichtig: bool) -> Option<u64> {
        if text.trim().is_empty() { return None; }
        self.social.naechste_id += 1;
        let id = self.social.naechste_id;
        let follower = self.social_konto(autor).map(|k| k.follower).unwrap_or(1000);
        let likes = (follower as f32 * (0.01 + hash(&["likes", &id.to_string(), &text]) * 0.05)) as u64;
        let abs = self.abs();
        let mut kommentare = vec![];
        if wichtig && autor != "fans" && autor != "ultras" {
            let gut = !matches!(art, "verletzung");
            for i in 0..2 {
                let key = if gut { "ui.soc.kommentar.gut" } else { "ui.soc.kommentar.sorge" };
                kommentare.push(Kommentar { autor: if i == 0 { "fans".into() } else { "ultras".into() },
                    text: t(&variante(key, &format!("{id}:{i}"))).to_string(), tag: abs });
            }
        }
        self.social.beitraege.insert(0, Beitrag { id, autor: autor.into(), text, foto, likes, gemocht: false,
            kommentare, tag: abs, art: art.into(), ton: String::new(), wichtig, spieler: None, ereignis: 0 });
        self.social_kuerzen();
        Some(id)
    }

    /// Link a post to the player and event it is about.
    pub fn beitrag_verknuepfen(&mut self, id: u64, spieler: Option<usize>, ereignis: u64) {
        if let Some(b) = self.social.beitraege.iter_mut().find(|b| b.id == id) {
            b.spieler = spieler; b.ereignis = ereignis;
        }
    }
    /// Archive cap: over MAX_BEITRAEGE the oldest unimportant posts go first,
    /// then the oldest at all. Accounts stay bounded the same way.
    pub fn social_kuerzen(&mut self) {
        while self.social.beitraege.len() > MAX_BEITRAEGE {
            let pos = self.social.beitraege.iter().rposition(|b| !b.wichtig && !b.gemocht)
                .unwrap_or(self.social.beitraege.len() - 1);
            self.social.beitraege.remove(pos);
        }
        if self.social.konten.len() > 80 {
            let wichtig: Vec<String> = self.social.beitraege.iter().filter(|b| b.wichtig).map(|b| b.autor.clone()).collect();
            let folgt = self.social.folgt.clone();
            let mut i = self.social.konten.len();
            while self.social.konten.len() > 80 && i > 0 {
                i -= 1;
                let k = &self.social.konten[i];
                if k.art == "spieler" && !folgt.contains(&k.id) && !wichtig.contains(&k.id) { self.social.konten.remove(i); }
            }
        }
    }

    fn follower_wachsen(&mut self, anteil: f32, grund: &str) {
        // club and manager grow (or shrink a little) with results and standing;
        // a milestone only posts when it is actually crossed now
        const STUFEN: [u64; 10] = [10_000, 25_000, 50_000, 100_000, 250_000, 500_000, 1_000_000, 2_500_000, 5_000_000, 10_000_000];
        let vorher: Vec<(&str, u64)> = ["verein", "ich"].iter()
            .map(|id| (*id, self.social_konto(id).map(|k| k.follower).unwrap_or(0))).collect();
        for id in ["verein", "ich"] {
            if let Some(k) = self.social.konten.iter_mut().find(|k| k.id == id) {
                let delta = (k.follower as f32 * anteil) as i64;
                k.follower = (k.follower as i64 + delta).max(100) as u64;
            }
        }
        let _ = grund;
        for (id, alt) in vorher {
            let Some(k) = self.social_konto(id).cloned() else { continue };
            for stufe in STUFEN {
                let key = format!("{id}:{stufe}");
                if alt < stufe && k.follower >= stufe && !self.social.meilensteine.contains(&key) {
                    self.social.meilensteine.push(key);
                    let text = crate::tf!("ui.soc.meilenstein", k.name.clone(), follower_text(stufe));
                    if self.tag_zaehlen() { self.beitrag("liga", text.clone(), None, "meilenstein", true); }
                    self.klima(0.5, 0.5, 0.0, t("ui.soc.grund.meilenstein"));
                    self.social_melden(&format!("meilenstein:{id}:{stufe}"), 4, t("ui.soc.seite"),
                        crate::tf!("ui.soc.melden.meilenstein.titel", k.name.clone()), text, Action::None, vec![]);
                }
            }
        }
    }

    /// After the own match (apply_own_match): club result post, the scorer or
    /// best player, the fans (derby louder), an injured player's word, and
    /// follower growth by the result. Friendlies stay quiet.
    pub fn social_nach_spiel(&mut self, res: &MatchResult, derby: bool, freundschaft: bool) {
        self.social_an();
        let heim = res.h == self.own;
        let (gf, ga) = if heim { (res.hg, res.ag) } else { (res.ag, res.hg) };
        let opp = if heim { res.a } else { res.h };
        self.social.letzte_lage = Some((self.abs(), gf, ga, derby));
        self.social.ergebnisse_gesehen = self.results.len();
        if freundschaft { return; }
        let erk = self.spiel_erklaeren(res, derby);
        if self.tag_zaehlen() {
            // the media account writes the match scenario, rotating its
            // own bank so the same voice never repeats itself
            let vars = [("szenario", erk.szenario.clone()),
                ("fakt", format!("{} {}:{} {}", self.club().name, gf, ga, self.world.clubs[opp].name)),
                ("pos", erk.positiv.first().cloned().unwrap_or_default()),
                ("neg", erk.negativ.first().cloned().unwrap_or_default())];
            let text = self.bank_text("x:media:spiel", crate::ereignisse::MEDIA_MATCH, &vars);
            self.beitrag("media", text, None, "spiel", derby);
        }
        if self.tag_zaehlen() {
            let vars = [("szenario", erk.szenario.clone()),
                ("pos", erk.positiv.first().cloned().unwrap_or_default()),
                ("neg", erk.negativ.first().cloned().unwrap_or_default())];
            let text = self.bank_text("x:pundit:spiel", crate::ereignisse::PUNDIT_MATCH, &vars);
            self.beitrag("pundit", text, None, "spiel", false);
        }
        let salz = format!("{}:{opp}", self.abs());
        let (verein, gegner) = (self.club().name.clone(), self.world.clubs[opp].name.clone());
        let ergebnis = format!("{gf}:{ga}");
        let foto = self.ingame_bilder.iter().rev().find(|b| b.abs == self.abs()).map(|b| b.datei.clone());
        let art = if derby { "derby" } else { "spiel" };
        if self.tag_zaehlen() {
            let key = if derby && gf > ga { "ui.soc.spiel.derby_sieg" } else if derby && gf < ga { "ui.soc.spiel.derby_niederlage" }
                else if gf > ga { "ui.soc.spiel.sieg" } else if gf < ga { "ui.soc.spiel.niederlage" } else { "ui.soc.spiel.remis" };
            let text = crate::tf!(&variante(key, &salz), verein.clone(), gegner.clone(), ergebnis.clone());
            self.beitrag("verein", text, foto, art, derby || gf != ga);
        }
        // the scorer with the most goals of ours, else our best-rated player
        let eigene_seite = if heim { 0u8 } else { 1u8 };
        let mut tore: Vec<(usize, u32)> = vec![];
        for e in res.events.iter().filter(|e| e.kind == 0 && e.side == eigene_seite) {
            match tore.iter_mut().find(|x| x.0 == e.pid) { Some(x) => x.1 += 1, None => tore.push((e.pid, 1)) }
        }
        tore.sort_by_key(|x| std::cmp::Reverse(x.1));
        if gf > 0 && self.tag_zaehlen() {
            if let Some(&(p, n)) = tore.first() {
                if self.social_konto(&format!("spieler:{p}")).is_some() || self.world.players[p].team == self.own as i32 {
                    let key = if n >= 2 { "ui.soc.spiel.tore" } else { "ui.soc.spiel.tor" };
                    let text = crate::tf!(&variante(key, &salz), gegner.clone(), ergebnis.clone(), n);
                    self.beitrag(&format!("spieler:{p}"), text, None, art, n >= 2 || derby);
                }
            }
        }
        if self.tag_zaehlen() {
            let key = if derby { if gf > ga { "ui.soc.fans.derby_sieg" } else if gf < ga { "ui.soc.fans.derby_niederlage" } else { "ui.soc.fans.remis" } }
                else if gf > ga { "ui.soc.fans.sieg" } else if gf < ga { "ui.soc.fans.niederlage" } else { "ui.soc.fans.remis" };
            let text = crate::tf!(&variante(key, &salz), verein.clone(), gegner.clone(), ergebnis.clone());
            self.beitrag(if derby { "ultras" } else { "fans" }, text, None, art, derby);
        }
        for &(p, tage) in &res.injuries {
            if self.world.players[p].team == self.own as i32 {
                if let Some(e) = self.social.verletzt.iter_mut().find(|x| x.0 == self.world.players[p].id) { e.1 = true; }
                if tage >= 14 && self.tag_zaehlen() {
                    let text = crate::tf!(&variante("ui.soc.verletzung.spieler", &salz), self.ausfall_schaetzung(p));
                    if let Some(id) = self.beitrag(&format!("spieler:{p}"), text, None, "verletzung", true) {
                        self.beitrag_verknuepfen(id, Some(p), self.ereignis_id_fuer("verletzung", Some(p)));
                    }
                }
            }
        }
        let anteil = if gf > ga { if derby { 0.02 } else { 0.008 } } else if gf == ga { 0.002 } else if derby { -0.006 } else { -0.002 };
        self.follower_wachsen(anteil, "spiel");
        if derby && gf != ga {
            self.social_melden(&format!("derby:{}:{opp}", self.abs()), 4, t("ui.soc.seite"),
                crate::tf!("ui.soc.melden.derby.titel", gegner.clone()),
                crate::tf!("ui.soc.melden.derby.body", gegner, ergebnis), Action::None, vec![]);
        }
    }

    /// The daily generator on the existing tick (end_day, after medien_tag):
    /// signings/sales, injuries/recoveries, awards and team of the week,
    /// rumours, derby build-up and a little everyday life. Capped per day.
    pub fn social_tick(&mut self) {
        self.social_an();
        let abs = self.abs();
        let salz = abs.to_string();
        // signings and sales: the squad against yesterday's snapshot
        let kader = self.squad();
        let ids: Vec<u32> = kader.iter().map(|&p| self.world.players[p].id).collect();
        let neu: Vec<usize> = kader.iter().copied().filter(|&p| !self.social.kader_ids.contains(&self.world.players[p].id)).collect();
        let weg: Vec<u32> = self.social.kader_ids.iter().copied().filter(|id| !ids.contains(id)).collect();
        for p in neu.into_iter().take(2) {
            if !self.tag_zaehlen() { break; }
            let pl = &self.world.players[p];
            let (name, jung) = (pl.name.clone(), pl.age <= 19 && pl.joined == 0);
            let verein = self.club().name.clone();
            let key = if jung { "ui.soc.transfer.jugend" } else { "ui.soc.transfer.zugang" };
            let text = crate::tf!(&variante(key, &salz), name.clone(), verein.clone());
            if let Some(id) = self.beitrag("verein", text, None, "transfer", true) {
                self.beitrag_verknuepfen(id, Some(p), self.ereignis_id_fuer("zugang", Some(p)));
            }
            if self.tag_zaehlen() {
                let text = crate::tf!(&variante("ui.soc.transfer.willkommen", &salz), verein);
                self.beitrag(&format!("spieler:{p}"), text, None, "transfer", false);
            }
            self.follower_wachsen(0.004, "transfer");
        }
        for id in weg.into_iter().take(2) {
            if !self.tag_zaehlen() { break; }
            if let Some(pl) = self.world.players.iter().find(|p| p.id == id) {
                let text = crate::tf!(&variante("ui.soc.transfer.abgang", &salz), pl.name.clone(), self.club().name.clone());
                self.beitrag("verein", text, None, "transfer", true);
            }
        }
        self.social.kader_ids = ids;
        // injuries and recoveries
        let mut stand: Vec<(u32, bool)> = vec![];
        let mut ereignisse: Vec<(usize, bool, u32)> = vec![]; // player, now injured, days
        for &p in &kader {
            let pl = &self.world.players[p];
            stand.push((pl.id, pl.inj > 0));
            let vorher = self.social.verletzt.iter().find(|x| x.0 == pl.id).map(|x| x.1);
            if let Some(vorher) = vorher {
                if vorher != (pl.inj > 0) { ereignisse.push((p, pl.inj > 0, pl.inj.max(0) as u32)); }
            }
        }
        self.social.verletzt = stand;
        for (p, verletzt, tage) in ereignisse.into_iter().take(2) {
            if !self.tag_zaehlen() { break; }
            let name = self.world.players[p].name.clone();
            if verletzt {
                let text = crate::tf!(&variante("ui.soc.verletzung.verein", &salz), name, self.ausfall_schaetzung(p));
                if let Some(id) = self.beitrag("verein", text, None, "verletzung", tage >= 28) {
                    self.beitrag_verknuepfen(id, Some(p), self.ereignis_id_fuer("verletzung", Some(p)));
                }
            } else {
                let text = crate::tf!(&variante("ui.soc.genesung", &salz), name);
                self.beitrag(&format!("spieler:{p}"), text, None, "genesung", false);
            }
        }
        // awards and team of the week (ehrungen), prizes (preise)
        if self.ehrungen.len() > self.social.ehrungen_gesehen {
            for e in self.ehrungen[self.social.ehrungen_gesehen..].to_vec().into_iter().take(2) {
                if !self.tag_zaehlen() { break; }
                let key = if e.art == "woche" { "ui.soc.elf_der_woche_titel" } else { "ui.soc.preis" };
                let text = crate::tf!(&variante(key, &salz), e.titel.clone());
                if let Some(id) = self.beitrag("liga", text, None, "preis", true) {
                    let p = e.pid.and_then(|pid| self.world.players.iter().position(|pl| pl.id == pid));
                    self.beitrag_verknuepfen(id, p, p.map(|p| self.ereignis_id_fuer("preis", Some(p))).unwrap_or(0));
                }
                if e.club == Some(self.own) { self.follower_wachsen(0.006, "preis"); }
            }
            self.social.ehrungen_gesehen = self.ehrungen.len();
        }
        if self.preise.len() > self.social.preise_gesehen {
            if self.tag_zaehlen() {
                if let Some(spieler) = self.preise.last().map(|p| p.spieler) {
                    let wer = spieler.and_then(|i| self.world.players.get(i)).map(|x| x.name.clone()).unwrap_or_default();
                    let text = crate::tf!(&variante("ui.soc.preis", &salz), wer);
                    if let Some(id) = self.beitrag("liga", text, None, "preis", true) {
                        self.beitrag_verknuepfen(id, spieler,
                            spieler.map(|sp| self.ereignis_id_fuer("preis", Some(sp))).unwrap_or(0));
                    }
                }
            }
            self.social.preise_gesehen = self.preise.len();
        }
        // transfer rumours (medien.rs): a journalist posts, reliability by style
        let neue_geruechte: Vec<(usize, u32)> = self.me.geruechte.iter().map(|g| (g.0, g.1))
            .filter(|g| g.1 == abs && !self.social.geruechte_gesehen.contains(g)).collect();
        for (p, _) in neue_geruechte.into_iter().take(1) {
            if !self.tag_zaehlen() { break; }
            let (j, _, _, _) = self.presse_journalist();
            let name = self.world.players.get(p).map(|x| x.name.clone()).unwrap_or_default();
            let ev = self.ereignis_id_fuer("geruecht", Some(p));
            let text = crate::tf!(&variante("ui.soc.geruecht", &salz), name.clone(), self.club().name.clone());
            if let Some(id) = self.beitrag(&format!("journalist:{j}"), text, None, "geruecht", false) {
                self.beitrag_verknuepfen(id, Some(p), ev);
            }
            if self.tag_zaehlen() {
                // the insider speaks from public signals with a confidence
                // level — sometimes wrong, judged when the rumour resolves;
                // the hidden truth never reaches the feed
                let (sagt_echt, vertrauen) = self.insider_einschaetzung(ev, p);
                let quote = (self.insider_quote() * 100.0).round();
                let vars = [("name", name.clone()), ("conf", vertrauen.to_string()), ("quote", format!("{quote:.0}"))];
                let text = if sagt_echt {
                    self.bank_text("x:insider:echt", crate::ereignisse::INSIDER_ECHT, &vars)
                } else {
                    self.bank_text("x:insider:zweifel", crate::ereignisse::INSIDER_ZWEIFEL, &vars)
                };
                if let Some(id) = self.beitrag("insider", text, None, "geruecht", vertrauen >= 4) {
                    self.beitrag_verknuepfen(id, Some(p), ev);
                }
                if ev > 0 { self.welt_kanal(ev, "x"); }
            }
            // sometimes the rumour catches fire and heats his market (stage 3)
            if hash(&["viral", &salz, &p.to_string()]) < 0.45 {
                let faktor = 0.05 + hash(&["viral-staerke", &salz]) * 0.07;
                self.social_geruecht_viral(p, faktor);
            }
        }
        self.social.geruechte_gesehen = self.me.geruechte.iter().map(|g| (g.0, g.1)).collect();
        // saga follow-ups: an unresolved rumour gets an insider update on
        // day 3 and day 7 — the same event, told again with its age
        {
            let abs = self.abs();
            let sagas: Vec<(u64, usize, u32)> = self.geschehen.ereignisse.iter()
                .filter(|e| e.art == "geruecht" && !e.aufgeloest && matches!(abs.saturating_sub(e.tag), 3 | 7))
                .filter_map(|e| e.spieler.map(|p| (e.id, p, abs - e.tag))).take(1).collect();
            for (ev, p, tage) in sagas {
                if !self.tag_zaehlen() { break; }
                let name = self.world.players.get(p).map(|x| x.name.clone()).unwrap_or_default();
                let text = self.bank_text("x:insider:saga", crate::ereignisse::SAGA_UPDATE,
                    &[("name", name), ("tage", tage.to_string())]);
                if let Some(id) = self.beitrag("insider", text, None, "geruecht", false) {
                    self.beitrag_verknuepfen(id, Some(p), ev);
                }
            }
        }
        // derby build-up and rival mind games before the next match
        if let Some(f) = self.next_match() {
            let opp = if f.h == self.own { f.a } else { f.h };
            let tage = f.day.saturating_sub(self.world.day);
            let heiss = self.world.derby(self.own, opp).is_some() || self.rivale_verein(opp).is_some();
            let fixture_tag = crate::game::abs_day(self.world.season, f.day);
            if heiss && tage <= 2 && !self.social.derby_gemeldet.contains(&(opp, fixture_tag)) {
                self.social.derby_gemeldet.push((opp, fixture_tag));
                if self.tag_zaehlen() {
                    let text = crate::tf!(&variante("ui.soc.derby.vorschau", &salz), self.world.clubs[opp].name.clone(), tage.max(1));
                    self.beitrag("ultras", text, None, "derby", true);
                }
                if self.tag_zaehlen() && self.social_konto(&format!("trainer:{opp}")).is_some() {
                    let text = crate::tf!(&variante("ui.soc.derby.rivale", &salz), self.club().name.clone());
                    self.beitrag(&format!("trainer:{opp}"), text, None, "derby", true);
                }
            } else if tage == 1 && hash(&["mindgames", &salz]) < 0.35 && self.social_konto(&format!("trainer:{opp}")).is_some() && self.tag_zaehlen() {
                let text = crate::tf!(&variante("ui.soc.rivale.vorschau", &salz), self.club().name.clone());
                self.beitrag(&format!("trainer:{opp}"), text, None, "vorschau", false);
            }
        }
        self.social.derby_gemeldet.retain(|x| x.1 + 30 >= abs);
        // everyday life: at most a post or two, and not every day
        let heute = if self.social.tag_stand.0 == abs { self.social.tag_stand.1 } else { 0 };
        if heute < 2 && hash(&["alltag", &salz, &self.club().id.to_string()]) < 0.55 && self.tag_zaehlen() {
            self.social_alltag(&salz);
        }
        // slow drift with the mood of fans and media
        let drift = ((self.fans_eff() - 50.0) + (self.media - 50.0)) / 100.0 * 0.001;
        self.follower_wachsen(drift, "alltag");
        self.social_ereignisse_tick();
        self.x_delegation_tick();
    }

    fn social_alltag(&mut self, salz: &str) {
        let wahl = hash(&["alltag-wahl", salz]);
        let verein = self.club().name.clone();
        if wahl < 0.4 {
            // a squad player at work; the unhappy one is heard too, sometimes
            let kader = self.squad();
            if kader.is_empty() { return; }
            let unzufrieden: Vec<usize> = kader.iter().copied().filter(|&p| self.world.players[p].unhappy_days > 3 || self.world.players[p].morale < 40.0).collect();
            if !unzufrieden.is_empty() && !self.social.ereignisse.iter().any(|e| e.art == "klage" && !e.erledigt) && hash(&["klage", salz]) < 0.5 {
                let p = unzufrieden[(hash(&["klage-wer", salz]) * unzufrieden.len() as f32) as usize % unzufrieden.len()];
                let text = t(&variante("ui.soc.alltag.klage", salz)).to_string();
                self.beitrag(&format!("spieler:{p}"), text, None, "alltag", false);
                return;
            }
            let p = kader[(hash(&["alltag-wer", salz]) * kader.len() as f32) as usize % kader.len()];
            let text = crate::tf!(&variante("ui.soc.alltag.training", salz), verein);
            self.beitrag(&format!("spieler:{p}"), text, None, "alltag", false);
        } else if wahl < 0.65 {
            let platz = self.world.rank_of(self.own);
            let text = crate::tf!(&variante("ui.soc.alltag.fans", salz), verein, platz);
            self.beitrag("fans", text, None, "alltag", false);
        } else if wahl < 0.85 {
            let j = (hash(&["alltag-j", salz]) * 6.0) as usize % self.me.journalisten.len().max(1);
            let platz = self.world.rank_of(self.own);
            let text = crate::tf!(&variante("ui.soc.alltag.journalist", salz), verein, platz);
            self.beitrag(&format!("journalist:{j}"), text, None, "alltag", false);
        } else {
            // a league star, or the league itself with the top scorer
            let sterne: Vec<String> = self.social.konten.iter().filter(|k| k.art == "spieler" && k.verein != Some(self.own)).map(|k| k.id.clone()).collect();
            if sterne.is_empty() { return; }
            let id = sterne[(hash(&["alltag-stern", salz]) * sterne.len() as f32) as usize % sterne.len()].clone();
            let text = t(&variante("ui.soc.alltag.stern", salz)).to_string();
            self.beitrag(&id, text, None, "alltag", false);
        }
    }

    fn wirkung_zaehlen(&mut self, was: usize) -> u8 {
        let abs = self.abs();
        if self.social.wirkung.0 != abs { self.social.wirkung = (abs, 0, 0, 0, 0); }
        let z = match was { 0 => &mut self.social.wirkung.1, 1 => &mut self.social.wirkung.2, 2 => &mut self.social.wirkung.3, _ => &mut self.social.wirkung.4 };
        *z += 1;
        *z
    }

    /// Your own post: free text (or the tone's template when empty), a tone and
    /// an optional gallery picture by index. The tone and the last result
    /// decide what it does to fans, media, board and the dressing room.
    pub fn social_posten(&mut self, text: &str, ton: &str, foto: Option<usize>) -> Result<String, String> {
        self.social_an();
        let foto_datei = match foto {
            None => None,
            Some(i) => Some(self.ingame_bilder.get(i).map(|b| b.datei.clone()).ok_or_else(|| t("ui.soc.fehler.foto").to_string())?),
        };
        self.social_posten_datei(text, ton, foto_datei)
    }

    /// Your post with a picture file of the career folder: a gallery picture
    /// or an uploaded phone photo ("social_uploads/<name>", stage 3).
    pub fn social_posten_datei(&mut self, text: &str, ton: &str, foto_datei: Option<String>) -> Result<String, String> {
        self.social_an();
        if !TOENE.contains(&ton) { return Err(t("ui.soc.fehler.ton").into()); }
        let salz = format!("{}:{}", self.abs(), self.social.naechste_id);
        let mut text = text.trim().chars().take(280).collect::<String>();
        if text.is_empty() {
            text = crate::tf!(&variante(&format!("ui.soc.eigen.{ton}"), &salz), self.club().name.clone());
        }
        let n = self.wirkung_zaehlen(0);
        let faktor = match n { 1 => 1.0, 2 => 0.5, _ => 0.0 };
        let lage = self.social.letzte_lage.filter(|l| self.abs().saturating_sub(l.0) <= 3);
        let (sieg, niederlage, derby) = lage.map(|l| (l.1 > l.2, l.1 < l.2, l.3)).unwrap_or((false, false, false));
        let geruecht_offen = self.me.geruechte.iter().any(|g| !g.3 && self.abs() < g.1 + 21);
        let (fans, medien, vorstand, geist) = match ton {
            "dank" => (if niederlage { 1.8 } else { 1.2 }, if niederlage { 0.8 } else { 0.3 }, 0.2, 0.3),
            "motivation" => (if niederlage { 0.6 } else { 0.4 }, 0.2, 0.0, if niederlage { 1.0 } else { 0.6 }),
            "stichelei" => {
                if derby && sieg { (2.0, -0.5, -0.3, 0.8) }
                else if niederlage { (-1.5, -1.5, -1.0, -0.5) }
                else if sieg { (1.0, -0.8, -0.4, 0.5) }
                else { (-0.3, -1.0, -0.6, 0.0) }
            }
            _ => { // klarstellung
                if geruecht_offen { (0.5, 1.5, 0.4, 0.2) } else { (0.1, 0.3, 0.0, 0.0) }
            }
        };
        if faktor > 0.0 {
            self.klima(fans * faktor, medien * faktor, vorstand * faktor, t(&format!("ui.soc.grund.{ton}")));
            if geist != 0.0 {
                self.mensch.teamgeist = (self.mensch.teamgeist + geist * faktor).clamp(0.0, 100.0);
                self.grund(t("ui.soc.grund.kabine"), t("ui.soc.grund.teamgeist"), geist * faktor, t(&format!("ui.soc.grund.{ton}")));
            }
        }
        self.social.naechste_id += 1;
        let id = self.social.naechste_id;
        let follower = self.social_konto("ich").map(|k| k.follower).unwrap_or(1000);
        let likes = (follower as f32 * (0.02 + hash(&["eigen-likes", &id.to_string()]) * 0.06)) as u64;
        let abs = self.abs();
        let mut kommentare = vec![Kommentar { autor: "fans".into(),
            text: t(&variante(if niederlage && ton == "stichelei" { "ui.soc.kommentar.kritik" } else { "ui.soc.kommentar.gut" }, &salz)).to_string(), tag: abs }];
        if ton == "stichelei" || niederlage {
            kommentare.push(Kommentar { autor: format!("journalist:{}", (hash(&["eigen-j", &salz]) * 6.0) as usize % self.me.journalisten.len().max(1)),
                text: t(&variante("ui.soc.kommentar.presse", &salz)).to_string(), tag: abs });
        }
        self.social.beitraege.insert(0, Beitrag { id, autor: "ich".into(), text, foto: foto_datei, likes,
            gemocht: false, kommentare, tag: abs, art: "eigen".into(), ton: ton.into(), wichtig: true, spieler: None, ereignis: 0 });
        self.social_kuerzen();
        self.follower_wachsen(0.001, "eigen");
        // a dig that lands badly is remembered; three in a month and the
        // board writes to you (stage 3)
        if ton == "stichelei" && (niederlage || !derby) { self.social_sembrono(); }
        Ok(t("ui.soc.ok.post").into())
    }

    /// Like/unlike a post. The first like of a post can lift its author: an own
    /// player's morale, the fans, a journalist's stance. Toggling never farms.
    pub fn social_like(&mut self, id: u64) -> Result<String, String> {
        self.social_an();
        let Some(b) = self.social.beitraege.iter_mut().find(|b| b.id == id) else { return Err(t("ui.soc.fehler.beitrag").into()) };
        b.gemocht = !b.gemocht;
        let (gemocht, autor) = (b.gemocht, b.autor.clone());
        b.likes = if gemocht { b.likes + 1 } else { b.likes.saturating_sub(1) };
        if gemocht && !self.social.belohnt.contains(&id) {
            self.social.belohnt.push(id);
            let n = self.wirkung_zaehlen(1);
            if n <= 3 {
                let konto = self.social_konto(&autor).cloned();
                if let Some(k) = konto {
                    match k.art.as_str() {
                        "spieler" => if let Some(p) = k.spieler.filter(|&p| self.world.players.get(p).is_some_and(|pl| pl.team == self.own as i32)) {
                            self.moral_wirkung(p, 0.8, 0, t("ui.soc.grund.like"));
                            self.beziehung(p, 0.5, t("ui.soc.grund.like"));
                        },
                        "fans" | "ultras" => self.klima(0.3, 0.0, 0.0, t("ui.soc.grund.like")),
                        "journalist" => {
                            self.klima(0.0, 0.2, 0.0, t("ui.soc.grund.like"));
                            if let Some(j) = autor.strip_prefix("journalist:").and_then(|s| s.parse::<usize>().ok()) {
                                if let Some(e) = self.me.journalisten.get_mut(j) { e.2 = (e.2 + 1.0).clamp(-100.0, 100.0); }
                            }
                        }
                        "verein" => self.klima(0.2, 0.0, 0.0, t("ui.soc.grund.like")),
                        _ => {}
                    }
                }
            }
        }
        Ok(t(if gemocht { "ui.soc.ok.like" } else { "ui.soc.ok.unlike" }).into())
    }

    /// Follow/unfollow an account, with the same one-time small effect.
    pub fn social_folgen(&mut self, konto_id: &str) -> Result<String, String> {
        self.social_an();
        if konto_id == "ich" { return Err(t("ui.soc.fehler.selbst").into()); }
        let Some(k) = self.social_konto(konto_id).cloned() else { return Err(t("ui.soc.fehler.konto").into()) };
        if let Some(pos) = self.social.folgt.iter().position(|x| x == konto_id) {
            self.social.folgt.remove(pos);
            if k.art == "spieler" {
                if let Some(p) = k.spieler.filter(|&p| self.world.players.get(p).is_some_and(|pl| pl.team == self.own as i32)) {
                    self.moral_wirkung(p, -0.3, 0, t("ui.soc.grund.entfolgen"));
                }
            }
            return Ok(crate::tf!("ui.soc.ok.entfolgt", k.name));
        }
        self.social.folgt.push(konto_id.to_string());
        if !self.social.folgt_belohnt.contains(&konto_id.to_string()) {
            self.social.folgt_belohnt.push(konto_id.to_string());
            let n = self.wirkung_zaehlen(2);
            if n <= 3 {
                match k.art.as_str() {
                    "spieler" => if let Some(p) = k.spieler.filter(|&p| self.world.players.get(p).is_some_and(|pl| pl.team == self.own as i32)) {
                        self.moral_wirkung(p, 1.0, 0, t("ui.soc.grund.folgen"));
                        self.beziehung(p, 1.0, t("ui.soc.grund.folgen"));
                    },
                    "fans" | "ultras" => self.klima(0.5, 0.0, 0.0, t("ui.soc.grund.folgen")),
                    "journalist" => {
                        self.klima(0.0, 0.4, 0.0, t("ui.soc.grund.folgen"));
                        if let Some(j) = konto_id.strip_prefix("journalist:").and_then(|s| s.parse::<usize>().ok()) {
                            if let Some(e) = self.me.journalisten.get_mut(j) { e.2 = (e.2 + 2.0).clamp(-100.0, 100.0); }
                        }
                    }
                    "trainer" => self.klima(0.2, 0.2, -0.1, t("ui.soc.grund.folgen_rivale")),
                    "verein" => self.klima(0.3, 0.0, 0.1, t("ui.soc.grund.folgen")),
                    _ => {}
                }
            }
        }
        Ok(crate::tf!("ui.soc.ok.gefolgt", k.name))
    }

    /// A short reply under a post; the author answers, an own player feels seen.
    pub fn social_antworten(&mut self, id: u64, text: &str) -> Result<String, String> {
        self.social_an();
        let text = text.trim().chars().take(200).collect::<String>();
        if text.is_empty() { return Err(t("ui.soc.fehler.leer").into()); }
        let Some(pos) = self.social.beitraege.iter().position(|b| b.id == id) else { return Err(t("ui.soc.fehler.beitrag").into()) };
        let autor = self.social.beitraege[pos].autor.clone();
        let abs = self.abs();
        self.social.beitraege[pos].kommentare.push(Kommentar { autor: "ich".into(), text, tag: abs });
        if autor != "ich" {
            let antwort = t(&variante("ui.soc.kommentar.antwort", &format!("{id}:{abs}"))).to_string();
            self.social.beitraege[pos].kommentare.push(Kommentar { autor: autor.clone(), text: antwort, tag: abs });
            let n = self.wirkung_zaehlen(3);
            if n <= 3 {
                if let Some(k) = self.social_konto(&autor).cloned() {
                    match k.art.as_str() {
                        "spieler" => if let Some(p) = k.spieler.filter(|&p| self.world.players.get(p).is_some_and(|pl| pl.team == self.own as i32)) {
                            self.moral_wirkung(p, 0.5, 0, t("ui.soc.grund.antwort"));
                        },
                        "fans" | "ultras" => self.klima(0.4, 0.0, 0.0, t("ui.soc.grund.antwort")),
                        "journalist" => self.klima(0.0, 0.3, 0.0, t("ui.soc.grund.antwort")),
                        _ => {}
                    }
                }
            }
        }
        Ok(t("ui.soc.ok.antwort").into())
    }
    // ------------------------------------------------------------ stage 3: incidents

    /// An inbox note about a big post, at most once per key and (for plain
    /// info notes) twice a day, so the inbox never spams. Choice incidents
    /// (Action::Wahl) always go through; their key dedupes them.
    pub fn social_melden(&mut self, key: &str, cat: u8, from: &str, title: String, body: String, action: Action, spieler: Vec<usize>) -> bool {
        if self.social.notifiziert.iter().any(|k| k == key) { return false; }
        let wahl = matches!(action, Action::Wahl { .. });
        if !wahl {
            let abs = self.abs();
            if self.social.melden_stand.0 != abs { self.social.melden_stand = (abs, 0); }
            if self.social.melden_stand.1 >= 2 { return false; }
            self.social.melden_stand.1 += 1;
        }
        self.social.notifiziert.push(key.to_string());
        if self.social.notifiziert.len() > 200 { self.social.notifiziert.drain(..50); }
        self.msg(cat, from, &title, &body, action);
        if let Some(m) = self.inbox.first_mut() { m.spieler = spieler; }
        true
    }

    /// The answers an incident offers, as (key, label) for inbox/phone/desktop.
    pub fn ereignis_optionen(art: &str) -> Vec<(String, String)> {
        let keys: &[&str] = match art {
            "klage" => &["oeffentlich", "privat", "ignorieren"],
            "skandal_spieler" => &["entschuldigen", "verteidigen", "strafe"],
            _ => &["entschuldigen", "verteidigen", "schweigen"],
        };
        let familie = if art == "klage" { "klage" } else { "skandal" };
        keys.iter().map(|k| (k.to_string(), t(&format!("ui.soc.ev.{familie}.opt.{k}")).to_string())).collect()
    }

    fn ereignis_neu(&mut self, art: &str, spieler: Option<usize>, beitrag: u64) -> u64 {
        self.social.ereignis_nr += 1;
        let id = self.social.ereignis_nr;
        let tag = self.abs();
        self.social.ereignisse.push(Ereignis { id, art: art.into(), spieler, beitrag, tag, erledigt: false, wahl: String::new() });
        if self.social.ereignisse.len() > 60 {
            // settled history is pruned first, open incidents never
            if let Some(pos) = self.social.ereignisse.iter().position(|e| e.erledigt) { self.social.ereignisse.remove(pos); }
        }
        id
    }

    /// A playing-time complaint breaks (forced; the tick decides when): the
    /// player's post, an open incident and the inbox choice. None when one
    /// is already open or he complained within the last three weeks.
    pub fn social_klage_ausloesen(&mut self, p: usize) -> Option<u64> {
        self.social_an();
        let abs = self.abs();
        let pl = self.world.players.get(p)?;
        if pl.team != self.own as i32 { return None; }
        let (name, pid) = (pl.name.clone(), pl.id);
        if self.social.ereignisse.iter().any(|e| e.art == "klage" && !e.erledigt) { return None; }
        if self.social.klage_zuletzt.iter().any(|x| x.0 == pid && abs < x.1 + 21) { return None; }
        self.social.klage_zuletzt.retain(|x| x.0 != pid);
        self.social.klage_zuletzt.push((pid, abs));
        let salz = format!("klage:{abs}:{pid}");
        let text = t(&variante("ui.soc.ev.klage.post", &salz)).to_string();
        let beitrag = self.beitrag(&format!("spieler:{p}"), text.clone(), None, "klage", true)?;
        if let Some(b) = self.social.beitraege.iter_mut().find(|b| b.id == beitrag) { b.likes = b.likes.saturating_mul(3) + 500; }
        let id = self.ereignis_neu("klage", Some(p), beitrag);
        let optionen = Self::ereignis_optionen("klage");
        self.social_melden(&format!("klage:{id}"), 4, t("ui.soc.seite"),
            crate::tf!("ui.soc.ev.klage.titel", name.clone()),
            crate::tf!("ui.soc.ev.klage.body", name, text),
            Action::Wahl { art: format!("sozial:klage:{id}"), bezug: vec![p], optionen }, vec![p]);
        Some(id)
    }

    /// A rare social-media scandal breaks (forced; the tick decides when):
    /// Some(p) an own player, None you yourself. The first hit lands at
    /// once (fans/media/board), the answer decides the rest.
    pub fn social_skandal_ausloesen(&mut self, spieler: Option<usize>) -> Option<u64> {
        self.social_an();
        let abs = self.abs();
        if self.social.ereignisse.iter().any(|e| e.art.starts_with("skandal") && !e.erledigt) { return None; }
        let (art, name) = match spieler {
            Some(p) => {
                let pl = self.world.players.get(p)?;
                if pl.team != self.own as i32 { return None; }
                ("skandal_spieler", pl.name.clone())
            }
            None => ("skandal_trainer", self.coach.clone()),
        };
        self.social.skandal_zuletzt = abs;
        let salz = format!("skandal:{abs}:{name}");
        let key = if spieler.is_some() { "ui.soc.ev.skandal.spieler.post" } else { "ui.soc.ev.skandal.trainer.post" };
        let text = crate::tf!(&variante(key, &salz), name.clone());
        let j = (hash(&["skandal-j", &salz]) * 6.0) as usize % self.me.journalisten.len().max(1);
        let beitrag = self.beitrag(&format!("journalist:{j}"), text.clone(), None, "skandal", true)?;
        if let Some(b) = self.social.beitraege.iter_mut().find(|b| b.id == beitrag) { b.likes = b.likes.saturating_mul(5) + 2000; }
        let id = self.ereignis_neu(art, spieler, beitrag);
        if spieler.is_some() { self.klima(-1.5, -2.0, -1.0, t("ui.soc.grund.skandal")); }
        else { self.klima(-1.0, -2.5, -1.5, t("ui.soc.grund.skandal")); }
        self.follower_wachsen(-0.004, "skandal");
        let optionen = Self::ereignis_optionen(art);
        self.social_melden(&format!("skandal:{id}"), 4, t("ui.soc.seite"),
            crate::tf!("ui.soc.ev.skandal.titel", name.clone()),
            crate::tf!("ui.soc.ev.skandal.body", name, text),
            Action::Wahl { art: format!("sozial:{art}:{id}"), bezug: spieler.into_iter().collect(), optionen },
            spieler.into_iter().collect());
        Some(id)
    }

    /// The viral heat on a player (0 when none): ask_price and incoming
    /// offers multiply by 1 + this while it lasts.
    pub fn social_hitze(&self, p: usize) -> f32 {
        let abs = self.abs();
        self.social.hitze.iter().filter(|x| x.0 == p && abs <= x.1).map(|x| x.2).fold(0.0, f32::max)
    }

    /// A rumour about `p` goes viral: his market heats up for a fortnight
    /// (asking price and offers rise by `faktor`), an open negotiation's ask
    /// rises at once, the feed and the inbox hear about it. Returns the
    /// factor that stands, 0 when he is already hot.
    pub fn social_geruecht_viral(&mut self, p: usize, faktor: f32) -> f32 {
        self.social_an();
        let abs = self.abs();
        if self.social_hitze(p) > 0.0 || self.world.players.get(p).is_none() { return 0.0; }
        let faktor = faktor.clamp(0.03, 0.15);
        self.social.hitze.retain(|x| x.0 != p && abs <= x.1);
        self.social.hitze.push((p, abs + 14, faktor));
        // an open negotiation feels it immediately: the seller asks more
        for n in self.negs.iter_mut().filter(|n| n.pid == p && n.stage == 0 && !n.renew) {
            n.ask = crate::world::round_money(n.ask * (1.0 + faktor as f64));
        }
        let name = self.world.players[p].name.clone();
        let prozent = (faktor * 100.0).round() as u32;
        let salz = format!("viral:{abs}:{p}");
        let text = crate::tf!(&variante("ui.soc.ev.viral.post", &salz), name.clone(), prozent);
        let j = (hash(&["viral-j", &salz]) * 6.0) as usize % self.me.journalisten.len().max(1);
        if let Some(bid) = self.beitrag(&format!("journalist:{j}"), text, None, "viral", true) {
            if let Some(b) = self.social.beitraege.iter_mut().find(|b| b.id == bid) { b.likes = b.likes.saturating_mul(4) + 1000; }
        }
        self.social_melden(&format!("viral:{p}:{}", abs / 14), 2, t("ui.soc.seite"),
            crate::tf!("ui.soc.ev.viral.titel", name.clone()),
            crate::tf!("ui.soc.ev.viral.body", name, prozent), Action::None, vec![p]);
        faktor
    }

    /// One reckless post of yours is remembered; the third within a month
    /// brings the board's warning (inbox, board confidence, a club post).
    pub fn social_sembrono_pub(&mut self) { self.social_sembrono(); }
    fn social_sembrono(&mut self) {
        let abs = self.abs();
        self.social.sembrono.retain(|&d| abs < d + 30);
        self.social.sembrono.push(abs);
        if self.social.sembrono.len() < 3 { return; }
        if self.social.board_warnung_zuletzt > 0 && abs < self.social.board_warnung_zuletzt + 30 { return; }
        let anzahl = self.social.sembrono.len();
        self.social.sembrono.clear();
        self.social.board_warnungen += 1;
        self.social.board_warnung_zuletzt = abs;
        let schaerfe = if self.social.board_warnungen >= 2 { 3.0 } else { 2.0 };
        self.klima(0.0, -0.5, -schaerfe, t("ui.soc.grund.board_warnung"));
        self.beitrag("verein", t("ui.soc.ev.board.post").to_string(), None, "board", true);
        self.social_melden(&format!("board:{abs}"), 5, t("ui.soc.ev.board.titel"),
            t("ui.soc.ev.board.titel").to_string(),
            crate::tf!("ui.soc.ev.board.body", anzahl), Action::None, vec![]);
    }

    /// Answer an open incident (inbox choice, phone and desktop buttons all
    /// land here). Returns the words for the inbox/toast.
    pub fn social_ereignis_antworten(&mut self, id: u64, wahl: &str) -> Result<String, String> {
        self.social_an();
        let Some(pos) = self.social.ereignisse.iter().position(|e| e.id == id && !e.erledigt) else {
            return Err(t("ui.soc.fehler.ereignis").into());
        };
        let ev = self.social.ereignisse[pos].clone();
        if !Self::ereignis_optionen(&ev.art).iter().any(|o| o.0 == wahl) && wahl != "verfallen" {
            return Err(t("ui.soc.fehler.ereignis").into());
        }
        self.social.ereignisse[pos].erledigt = true;
        self.social.ereignisse[pos].wahl = wahl.to_string();
        let p = ev.spieler.filter(|&p| self.world.players.get(p).is_some_and(|pl| pl.team == self.own as i32));
        let name = match ev.spieler {
            Some(p) => self.world.players.get(p).map(|pl| pl.name.clone()).unwrap_or_default(),
            None => self.coach.clone(),
        };
        let abs = self.abs();
        let antwort = match (ev.art.as_str(), wahl) {
            ("klage", "oeffentlich") => {
                if let Some(p) = p { self.moral_wirkung(p, 2.5, 0, t("ui.soc.grund.klage")); self.beziehung(p, 2.0, t("ui.soc.grund.klage")); }
                self.klima(0.8, 0.5, -0.3, t("ui.soc.grund.klage"));
                // your public reply hangs under his post
                if let Some(b) = self.social.beitraege.iter_mut().find(|b| b.id == ev.beitrag) {
                    b.kommentare.push(Kommentar { autor: "ich".into(), text: t("ui.soc.ev.klage.kommentar").to_string(), tag: abs });
                }
                crate::tf!("ui.soc.ev.klage.antwort.oeffentlich", name)
            }
            ("klage", "privat") => {
                if let Some(p) = p { self.moral_wirkung(p, 1.5, 0, t("ui.soc.grund.klage")); self.beziehung(p, 1.0, t("ui.soc.grund.klage")); }
                self.klima(0.0, 0.3, 0.3, t("ui.soc.grund.klage"));
                crate::tf!("ui.soc.ev.klage.antwort.privat", name)
            }
            ("klage", _) => { // ignorieren or verfallen
                let hart = if wahl == "verfallen" { 1.5 } else { 1.0 };
                if let Some(p) = p { self.moral_wirkung(p, -2.0 * hart, 0, t("ui.soc.grund.klage")); self.beziehung(p, -3.0 * hart, t("ui.soc.grund.klage")); }
                self.klima(-0.5 * hart, -0.5 * hart, 0.0, t("ui.soc.grund.klage"));
                self.mensch.teamgeist = (self.mensch.teamgeist - 0.5 * hart).clamp(0.0, 100.0);
                crate::tf!(&format!("ui.soc.ev.klage.antwort.{wahl}"), name)
            }
            (_, "entschuldigen") => {
                if ev.art == "skandal_spieler" {
                    if let Some(p) = p { self.moral_wirkung(p, -1.0, 0, t("ui.soc.grund.skandal")); self.beziehung(p, -1.0, t("ui.soc.grund.skandal")); }
                    self.klima(-0.3, 1.0, 0.5, t("ui.soc.grund.skandal"));
                } else {
                    self.klima(-0.5, 1.5, 1.0, t("ui.soc.grund.skandal"));
                }
                crate::tf!("ui.soc.ev.skandal.antwort.entschuldigen", name)
            }
            (_, "verteidigen") => {
                if ev.art == "skandal_spieler" {
                    if let Some(p) = p { self.moral_wirkung(p, 2.0, 0, t("ui.soc.grund.skandal")); self.beziehung(p, 2.0, t("ui.soc.grund.skandal")); }
                    self.klima(0.8, -1.2, -0.8, t("ui.soc.grund.skandal"));
                } else {
                    self.klima(1.0, -1.5, -1.5, t("ui.soc.grund.skandal"));
                }
                crate::tf!("ui.soc.ev.skandal.antwort.verteidigen", name)
            }
            (_, "strafe") => {
                if let Some(p) = p {
                    let m = self.world.players[p].wage / 12.0 * 0.1;
                    self.book(t("ui.mensch.geldstrafen"), m);
                    self.moral_wirkung(p, -3.0, 0, t("ui.soc.grund.skandal"));
                    self.beziehung(p, -4.0, t("ui.soc.grund.skandal"));
                }
                self.klima(-0.5, 0.5, 1.0, t("ui.soc.grund.skandal"));
                self.mensch.teamgeist = (self.mensch.teamgeist + 0.3).clamp(0.0, 100.0);
                crate::tf!("ui.soc.ev.skandal.antwort.strafe", name)
            }
            _ => { // schweigen or verfallen
                let hart = if wahl == "verfallen" { 1.5 } else { 1.0 };
                self.klima(-0.8 * hart, -1.0 * hart, -1.0 * hart, t("ui.soc.grund.skandal"));
                crate::tf!(&format!("ui.soc.ev.skandal.antwort.{wahl}"), name)
            }
        };
        Ok(antwort)
    }

    /// The inbox choice route (mensch::wahl "sozial:<art>:<id>").
    pub fn social_wahl(&mut self, sub: &str, key: &str) -> String {
        let id = sub.rsplit(':').next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
        self.social_ereignis_antworten(id, key).unwrap_or_else(|e| e)
    }

    /// Daily stage-3 life: open incidents expire after five days, an unhappy
    /// player may complain in public, a scandal is rare, and a rumour about
    /// a target (open talks or shortlist) may catch fire.
    fn social_ereignisse_tick(&mut self) {
        let abs = self.abs();
        let salz = abs.to_string();
        self.social.hitze.retain(|x| abs <= x.1);
        let verfallen: Vec<u64> = self.social.ereignisse.iter()
            .filter(|e| !e.erledigt && abs > e.tag + 5).map(|e| e.id).collect();
        for id in verfallen { let _ = self.social_ereignis_antworten(id, "verfallen"); }
        // playing-time complaint: a real ground (spielzeit_grund) or a mood
        // that has tipped, at most one open, three weeks of quiet per player
        if !self.social.ereignisse.iter().any(|e| e.art == "klage" && !e.erledigt) {
            let kand: Vec<usize> = self.squad().into_iter().filter(|&p| {
                let pl = &self.world.players[p];
                pl.youth == 0 && pl.inj == 0 && (self.spielzeit_grund(p) || (pl.unhappy_days > 5 && pl.morale < 45.0))
            }).collect();
            if !kand.is_empty() && hash(&["klage-tag", &salz, &self.club().id.to_string()]) < 0.22 {
                let p = kand[(hash(&["klage-wer2", &salz]) * kand.len() as f32) as usize % kand.len()];
                self.social_klage_ausloesen(p);
            }
        }
        // scandal: rare, at most one in six weeks
        if abs >= self.social.skandal_zuletzt + 45
            && !self.social.ereignisse.iter().any(|e| e.art.starts_with("skandal") && !e.erledigt)
            && hash(&["skandal-tag", &salz, &self.club().id.to_string()]) < 0.004 {
            if hash(&["skandal-wer", &salz]) < 0.3 {
                self.social_skandal_ausloesen(None);
            } else {
                let kader: Vec<usize> = self.squad().into_iter().filter(|&p| self.world.players[p].youth == 0).collect();
                if !kader.is_empty() {
                    // the unhappy and the famous draw the storm
                    let p = kader.iter().copied().max_by(|&a, &b| {
                        let w = |p: usize| self.world.players[p].ovr + (50.0 - self.world.players[p].morale).max(0.0);
                        w(a).partial_cmp(&w(b)).unwrap_or(std::cmp::Ordering::Equal)
                    }).unwrap();
                    self.social_skandal_ausloesen(Some(p));
                }
            }
        }
        // a target rumour catches fire: open talks first, then the shortlist
        let mut ziele: Vec<usize> = self.negs.iter().filter(|n| !n.renew && n.stage < 2).map(|n| n.pid).collect();
        for &p in &self.merkliste {
            if self.world.players.get(p).is_some_and(|pl| pl.team >= 0 && pl.team != self.own as i32) && !ziele.contains(&p) {
                ziele.push(p);
            }
        }
        for p in ziele {
            if self.social_hitze(p) > 0.0 { continue; }
            if hash(&["viral-ziel", &salz, &p.to_string()]) < 0.06 {
                let faktor = 0.05 + hash(&["viral-ziel-staerke", &salz]) * 0.07;
                self.social_geruecht_viral(p, faktor);
                break;
            }
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") }

    #[test]
    fn konten_und_startfeed() {
        let mut c = karriere();
        c.social_an();
        for id in ["ich", "verein", "fans", "ultras", "liga"] { assert!(c.social_konto(id).is_some(), "{id}"); }
        assert!(c.social.konten.iter().any(|k| k.art == "spieler" && k.verein == Some(c.own)), "squad accounts");
        assert!(c.social.konten.iter().any(|k| k.art == "journalist"), "journalists from medien.rs");
        assert!(c.social.konten.iter().any(|k| k.art == "trainer"), "rival managers");
        assert!(!c.social.beitraege.is_empty(), "seeded feed");
        assert!(c.social_konto("verein").unwrap().follower > 0 && c.social_konto("ich").unwrap().follower > 0);
        let n = c.social.beitraege.len();
        c.social_an();
        assert_eq!(c.social.beitraege.len(), n, "no re-seeding");
    }

    #[test]
    fn generator_ereignisse() {
        let mut c = karriere();
        c.social_an();
        // signing: a league player joins the squad snapshot diff
        let fremd = c.world.players.iter().position(|p| p.team >= 0 && p.team != c.own as i32 && p.youth == 0).unwrap();
        let alt_team = c.world.players[fremd].team;
        c.world.clubs[alt_team as usize].squad.retain(|&x| x != fremd);
        c.world.players[fremd].team = c.own as i32;
        c.world.clubs[c.own].squad.push(fremd);
        // injury + rumour + award on the same tick
        let p = c.squad()[0];
        c.world.players[p].inj = 21;
        c.me.geruechte.push((p, c.abs(), true, false));
        c.ehrungen.push(crate::ehrungen::Ehrung { season: c.world.season, art: "woche".into(), pid: Some(c.world.players[p].id), club: Some(c.own), titel: "Team of the week".into() });
        let vorher = c.social.beitraege.len();
        c.social_tick();
        let neu: Vec<&str> = c.social.beitraege[..c.social.beitraege.len() - vorher].iter().map(|b| b.art.as_str()).collect();
        assert!(neu.contains(&"transfer"), "{neu:?}");
        assert!(neu.contains(&"verletzung"), "{neu:?}");
        assert!(neu.contains(&"geruecht"), "{neu:?}");
        assert!(neu.contains(&"preis"), "{neu:?}");
        assert!(neu.len() <= MAX_JE_TAG as usize, "daily cap: {neu:?}");
        // recovery the next day
        c.world.day += 1;
        c.world.players[p].inj = 0;
        c.social_tick();
        assert!(c.social.beitraege.iter().any(|b| b.art == "genesung"));
        // sale
        c.world.day += 1;
        c.world.clubs[c.own].squad.retain(|&x| x != fremd);
        c.world.players[fremd].team = -1;
        c.social_tick();
        assert!(c.social.beitraege.iter().filter(|b| b.art == "transfer").count() >= 3);
    }

    #[test]
    fn spiel_und_derby() {
        let mut c = karriere();
        c.social_an();
        let opp = c.world.leagues[c.league()].teams.iter().copied().find(|&x| x != c.own).unwrap();
        let follower_vorher = c.social_konto("verein").unwrap().follower;
        let res = MatchResult { h: c.own, a: opp, hg: 3, ag: 1, ..Default::default() };
        c.social_nach_spiel(&res, true, false);
        assert!(c.social.beitraege.iter().any(|b| b.art == "derby" && b.autor == "verein" && b.wichtig));
        assert!(c.social.beitraege.iter().any(|b| b.autor == "ultras"));
        assert!(c.social_konto("verein").unwrap().follower > follower_vorher, "followers grow with a derby win");
        assert_eq!(c.social.letzte_lage.map(|l| (l.1, l.2, l.3)), Some((3, 1, true)));
    }

    #[test]
    fn posten_like_folgen_antwort_wirkung() {
        let mut c = karriere();
        c.social_an();
        c.fans = 50.0; c.media = 50.0; c.mensch.vorstand = 50.0;
        // after a derby defeat, thanks lifts the fans, a dig hurts everywhere
        c.social.letzte_lage = Some((c.abs(), 0, 2, true));
        assert!(c.social_posten("", "dank", None).is_ok());
        assert!(c.fans > 51.0, "thanks after a defeat: {}", c.fans);
        assert_eq!(c.social.beitraege[0].autor, "ich");
        let (fans, medien, vorstand) = (c.fans, c.media, c.mensch.vorstand);
        c.social.wirkung = (0, 0, 0, 0, 0); // a fresh day for the full effect
        assert!(c.social_posten("We go again.", "stichelei", None).is_ok());
        assert!(c.fans < fans && c.media < medien && c.mensch.vorstand < vorstand, "dig after a derby defeat");
        assert!(c.social_posten("x", "gibtsnicht", None).is_err());
        assert!(c.social_posten("x", "dank", Some(99999)).is_err());
        // like an own player's post: morale effect once, toggling does not farm
        let p = c.squad()[0];
        c.beitrag(&format!("spieler:{p}"), "Training done.".into(), None, "alltag", false);
        let id = c.social.beitraege[0].id;
        let gruende = c.mensch.gruende.len();
        assert!(c.social_like(id).is_ok() && c.social.beitraege[0].gemocht);
        assert!(c.mensch.gruende.len() > gruende, "morale reason recorded");
        c.social_like(id).unwrap();
        let gruende = c.mensch.gruende.len();
        c.social_like(id).unwrap();
        assert_eq!(c.mensch.gruende.len(), gruende, "re-like does not farm");
        // follow the fans and a journalist, then unfollow
        let fans_vorher = c.fans;
        assert!(c.social_folgen("fans").is_ok() && c.social_folgt("fans") && c.fans > fans_vorher);
        assert!(c.social_folgen("journalist:0").is_ok());
        assert!(c.social_folgen("fans").is_ok() && !c.social_folgt("fans"));
        assert!(c.social_folgen("ich").is_err() && c.social_folgen("gibtsnicht").is_err());
        // reply: comment plus the author's answer
        assert!(c.social_antworten(id, "Keep going!").is_ok());
        let b = c.social.beitraege.iter().find(|b| b.id == id).unwrap();
        assert!(b.kommentare.iter().any(|k| k.autor == "ich") && b.kommentare.len() >= 2);
        assert!(c.social_antworten(id, "  ").is_err());
    }

    #[test]
    fn archiv_pangkas_und_save_alt() {
        let mut c = karriere();
        c.social_an();
        for i in 0..350 {
            c.beitrag("fans", format!("post {i}"), None, "alltag", i % 50 == 0);
        }
        assert!(c.social.beitraege.len() <= MAX_BEITRAEGE);
        assert!(c.social.beitraege.iter().filter(|b| b.wichtig).count() >= 7, "important posts kept");
        // old save: no social field at all -> serde default, then accounts stand
        let mut v: serde_json::Value = serde_json::to_value(&c).unwrap();
        v.as_object_mut().unwrap().remove("social");
        let mut alt: Career = serde_json::from_value(v).unwrap();
        assert!(alt.social.konten.is_empty() && !alt.social.bereit);
        alt.social_an();
        assert!(alt.social_konto("verein").is_some() && !alt.social.beitraege.is_empty());
        // round trip keeps the feed
        let s = serde_json::to_string(&c).unwrap();
        let c2: Career = serde_json::from_str(&s).unwrap();
        assert_eq!(c2.social.beitraege.len(), c.social.beitraege.len());
    }
    #[test]
    fn klage_drei_antworten() {
        // public backing lifts morale and relation, the reply hangs on the post
        let mut c = karriere();
        c.social_an();
        c.fans = 50.0; c.media = 50.0;
        let p = c.squad()[0];
        let id = c.social_klage_ausloesen(p).expect("complaint breaks");
        assert!(c.social.beitraege.iter().any(|b| b.art == "klage" && b.wichtig));
        assert!(c.inbox.iter().any(|m| matches!(&m.action, Action::Wahl { art, .. } if art.starts_with("sozial:klage"))), "inbox choice");
        assert!(c.social_klage_ausloesen(c.squad()[1]).is_none(), "only one open complaint");
        let fans = c.fans;
        let r = c.social_ereignis_antworten(id, "oeffentlich").unwrap();
        assert!(!r.is_empty() && c.fans > fans);
        assert!(c.social.beitraege.iter().find(|b| b.art == "klage").unwrap().kommentare.iter().any(|k| k.autor == "ich"));
        assert!(c.social_ereignis_antworten(id, "privat").is_err(), "settled stays settled");
        assert!(c.social_klage_ausloesen(p).is_none(), "three quiet weeks for him");
        // private talk: smaller, calmer
        let mut c = karriere();
        c.social_an();
        let p = c.squad()[0];
        let id = c.social_klage_ausloesen(p).unwrap();
        let gruende = c.mensch.gruende.len();
        assert!(c.social_ereignis_antworten(id, "privat").is_ok());
        assert!(c.mensch.gruende.len() > gruende, "morale/relation reasons recorded");
        // ignoring hurts morale, relation and the room; via the inbox route
        let mut c = karriere();
        c.social_an();
        c.fans = 50.0;
        let p = c.squad()[0];
        let id = c.social_klage_ausloesen(p).unwrap();
        let geist = c.mensch.teamgeist;
        let r = c.social_wahl(&format!("klage:{id}"), "ignorieren");
        assert!(!r.is_empty() && c.fans < 50.0 && c.mensch.teamgeist < geist);
        // an unanswered complaint expires harder after five days
        let mut c = karriere();
        c.social_an();
        let p = c.squad()[0];
        c.social_klage_ausloesen(p).unwrap();
        c.world.day += 7;
        c.social_ereignisse_tick();
        assert!(c.social.ereignisse.iter().all(|e| e.erledigt && e.wahl == "verfallen"));
    }

    #[test]
    fn skandal_spieler_und_trainer() {
        let mut c = karriere();
        c.social_an();
        c.fans = 60.0; c.media = 60.0; c.mensch.vorstand = 60.0;
        let p = c.squad()[0];
        let id = c.social_skandal_ausloesen(Some(p)).expect("player scandal");
        assert!(c.fans < 60.0 && c.media < 60.0 && c.mensch.vorstand < 60.0, "first hit lands at once");
        assert!(c.social.beitraege.iter().any(|b| b.art == "skandal" && b.wichtig));
        assert!(c.inbox.iter().any(|m| matches!(&m.action, Action::Wahl { art, .. } if art.starts_with("sozial:skandal_spieler"))));
        assert!(c.social_skandal_ausloesen(None).is_none(), "one scandal at a time");
        // defending him: dressing room and fans up, press and board down
        let (fans, medien, vorstand) = (c.fans, c.media, c.mensch.vorstand);
        assert!(c.social_ereignis_antworten(id, "verteidigen").is_ok());
        assert!(c.fans > fans && c.media < medien && c.mensch.vorstand < vorstand);
        // fining: money in, board pleased
        let mut c = karriere();
        c.social_an();
        let p = c.squad()[0];
        let id = c.social_skandal_ausloesen(Some(p)).unwrap();
        let (kasse, vorstand) = (c.world.clubs[c.own].balance, c.mensch.vorstand);
        assert!(c.social_ereignis_antworten(id, "strafe").is_ok());
        assert!(c.world.clubs[c.own].balance > kasse && c.mensch.vorstand > vorstand, "fine booked, board approves");
        // your own scandal: apologising repairs board and media
        let mut c = karriere();
        c.social_an();
        let id = c.social_skandal_ausloesen(None).expect("manager scandal");
        let (medien, vorstand) = (c.media, c.mensch.vorstand);
        assert!(c.social_ereignis_antworten(id, "entschuldigen").is_ok());
        assert!(c.media > medien && c.mensch.vorstand > vorstand);
        assert!(c.social_ereignis_antworten(id, "strafe").is_err(), "no fining yourself, and settled");
    }

    #[test]
    fn geruecht_viral_heizt_markt() {
        let mut c = karriere();
        c.social_an();
        // a target at another club: the asking price rises measurably
        let ziel = c.world.players.iter().position(|p| p.team >= 0 && p.team != c.own as i32 && p.youth == 0).unwrap();
        let vorher = c.ask_price(ziel);
        assert!(vorher > 0.0 && c.social_hitze(ziel) == 0.0);
        let faktor = c.social_geruecht_viral(ziel, 0.10);
        assert!((faktor - 0.10).abs() < 0.001 && (c.social_hitze(ziel) - 0.10).abs() < 0.001);
        let nachher = c.ask_price(ziel);
        assert!(nachher > vorher * 1.05, "ask price heated: {vorher} -> {nachher}");
        assert_eq!(c.social_geruecht_viral(ziel, 0.10), 0.0, "already hot, no stacking");
        assert!(c.social.beitraege.iter().any(|b| b.art == "viral"));
        assert!(c.inbox.iter().any(|m| m.spieler == vec![ziel]), "inbox note about him");
        // an open negotiation's ask rises at once
        let mut c = karriere();
        c.social_an();
        let ziel = c.world.players.iter().position(|p| p.team >= 0 && p.team != c.own as i32 && p.youth == 0).unwrap();
        let ni = c.neg_anlegen(ziel);
        let ask = c.negs[ni].ask;
        assert!(ask > 0.0);
        c.social_geruecht_viral(ziel, 0.10);
        assert!(c.negs[ni].ask > ask * 1.05, "open ask heated: {ask} -> {}", c.negs[ni].ask);
        // the heat cools after a fortnight
        c.world.day += 20;
        assert_eq!(c.social_hitze(ziel), 0.0);
        // own player: heat stands for the offer machinery (chance and fee)
        let mut c = karriere();
        c.social_an();
        let p = c.squad()[0];
        assert!(c.social_geruecht_viral(p, 0.08) > 0.0 && c.social_hitze(p) > 0.0);
    }

    #[test]
    fn board_warnung_und_meldungen() {
        let mut c = karriere();
        c.social_an();
        c.mensch.vorstand = 60.0;
        // digs after a defeat are reckless; the third in a month warns
        c.social.letzte_lage = Some((c.abs(), 0, 2, true));
        for i in 0..2 {
            c.social.wirkung = (0, 0, 0, 0, 0);
            assert!(c.social_posten(&format!("dig {i}"), "stichelei", None).is_ok());
        }
        assert_eq!(c.social.board_warnungen, 0, "two digs, no warning yet");
        c.social.wirkung = (0, 0, 0, 0, 0);
        let vorstand = c.mensch.vorstand;
        assert!(c.social_posten("one dig too many", "stichelei", None).is_ok());
        assert_eq!(c.social.board_warnungen, 1);
        assert!(c.mensch.vorstand < vorstand - 1.0, "warning costs board confidence");
        assert!(c.inbox.iter().any(|m| m.cat == 5), "board note in the inbox");
        assert!(c.social.beitraege.iter().any(|b| b.art == "board"));
        // a dig after a derby win is not reckless
        let mut c = karriere();
        c.social_an();
        c.social.letzte_lage = Some((c.abs(), 3, 0, true));
        assert!(c.social_posten("city is ours", "stichelei", None).is_ok());
        assert!(c.social.sembrono.is_empty());
        // milestone and derby notes land once, info notes are capped per day
        let mut c = karriere();
        c.social_an();
        if let Some(k) = c.social.konten.iter_mut().find(|k| k.id == "ich") { k.follower = 9_999; }
        c.social.meilensteine.retain(|m| !m.starts_with("ich:"));
        let vorher = c.inbox.len();
        c.follower_wachsen(0.01, "test");
        assert!(c.inbox.len() > vorher, "milestone note");
        assert!(!c.social_melden("meilenstein:ich:10000", 4, "x", "t".into(), "b".into(), Action::None, vec![]), "no duplicate note");
        let opp = c.world.leagues[c.league()].teams.iter().copied().find(|&x| x != c.own).unwrap();
        let res = MatchResult { h: c.own, a: opp, hg: 2, ag: 0, ..Default::default() };
        let vorher = c.inbox.len();
        c.social_nach_spiel(&res, true, false);
        assert!(c.inbox.len() > vorher, "derby note");
        // the daily info cap: two notes, then quiet (choices still go through)
        let mut c = karriere();
        c.social_an();
        assert!(c.social_melden("a", 4, "x", "t".into(), "b".into(), Action::None, vec![]));
        assert!(c.social_melden("b", 4, "x", "t".into(), "b".into(), Action::None, vec![]));
        assert!(!c.social_melden("c", 4, "x", "t".into(), "b".into(), Action::None, vec![]), "third info note held back");
        assert!(c.social_melden("d", 4, "x", "t".into(), "b".into(),
            Action::Wahl { art: "sozial:klage:99".into(), bezug: vec![], optionen: vec![] }, vec![]), "a choice always lands");
    }

    #[test]
    fn upload_foto_im_beitrag() {
        let mut c = karriere();
        c.social_an();
        assert!(c.social_posten_datei("From my phone", "dank", Some("social_uploads/upload-1-abcdef.jpg".into())).is_ok());
        assert_eq!(c.social.beitraege[0].foto.as_deref(), Some("social_uploads/upload-1-abcdef.jpg"));
        // old saves without the stage-3 fields load and stand
        let mut v: serde_json::Value = serde_json::to_value(&c).unwrap();
        let so = v["social"].as_object_mut().unwrap();
        for k in ["ereignisse", "hitze", "sembrono", "notifiziert", "klage_zuletzt", "skandal_zuletzt", "board_warnungen"] { so.remove(k); }
        let alt: Career = serde_json::from_value(v).unwrap();
        assert!(alt.social.ereignisse.is_empty() && alt.social.hitze.is_empty());
    }

}
