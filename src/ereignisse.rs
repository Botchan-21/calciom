//! One event engine for the whole living world (Gote's five rules).
//! Every happening is recorded once here with its fact, whether it is true,
//! a hoax or still open, who is involved and how important it is. Inbox,
//! media, X, fans and board all read from this record, so they cannot
//! contradict each other. Choices are remembered: deny a rumour and sell the
//! player a week later and the player, the fans and the insider remember it,
//! at a cost to your credibility. Noise is capped: sagas have a cooldown,
//! events carry an importance marker, routine answers can be delegated to
//! staff, and the full-screen press conference is only for big matches.
//! Match results get an FM-style explanation (positives / negatives) from
//! the same facts the media and X react to. The dialog scenes (agent, board,
//! interviews, job talk, big press conference) live here too, so phone and
//! desktop play the identical conversation.
use crate::game::{Action, Career};
use crate::world::MatchResult;
use serde::{Deserialize, Serialize};

pub fn de() -> bool { crate::inhalt::sprache() == crate::inhalt::Sprache::De }
pub fn tt<'a>(en: &'a str, de_text: &'a str) -> &'a str { if de() { de_text } else { en } }

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct EreignisWelt {
    pub id: u64,
    /// geruecht | verkauf | zugang | spiel | saga | wahl | vertrag | dialog
    pub art: String,
    pub tag: u32,
    /// -1 hoax, 0 open, 1 true
    pub wahrheit: i8,
    /// 0 routine, 1 notable, 2 saga / big
    pub wichtig: u8,
    pub spieler: Option<usize>,
    pub verein: Option<usize>,
    /// The canonical fact every channel quotes.
    pub fakt: String,
    /// Channels that already told it: inbox | media | x | fans | board
    pub kanaele: Vec<String>,
    pub status: String,
    /// True once the fact is proven / disproven (wahrheit settled for good).
    #[serde(default)]
    pub aufgeloest: bool,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Wahl {
    pub tag: u32,
    pub art: String,
    pub key: String,
    pub spieler: Option<usize>,
    pub ereignis: u64,
    /// True once this choice has been judged (denial kept/broken, confirm
    /// proven, …) — the single resolution path never judges it twice.
    #[serde(default)]
    pub erledigt: bool,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Dialog {
    pub art: String,
    pub partner: String,
    pub rolle: String,
    pub text: String,
    pub meter_label: String,
    pub meter: f32,
    pub runde: u8,
    pub runden: u8,
    pub optionen: Vec<(String, String)>,
    pub farbe: u32,
    pub stimmung: f32,
    pub ziel: String,
    /// medien.rs journalist index fronting a press dialog (-1 = none).
    #[serde(default = "minus_eins")]
    pub journalist: i32,
    /// The real actor across the table: "agent:<name>" | "board:<name>" |
    /// "spieler:<idx>" | "journalist:<idx>" | "trainer:<club>" | "job:<club>".
    #[serde(default)]
    pub aktor: String,
    #[serde(default)]
    pub thema: String,
    #[serde(default)]
    pub spieler: Option<usize>,
    #[serde(default)]
    pub verein: Option<usize>,
    /// His personality (agent type / board stance / club persona / journalist style).
    #[serde(default)]
    pub persona: String,
    /// Face of the illustration, from the meter: wuetend|angespannt|neutral|offen|begeistert.
    #[serde(default)]
    pub ausdruck: String,
    /// Agent/board talks are offers, not single answers: cards on the table
    /// plus wage and contract-length sliders (dialog_angebot).
    #[serde(default)]
    pub angebot: Option<Angebot>,
}

/// One card that can be put on the negotiation table.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct AngebotKarte { pub key: String, pub label: String, pub detail: String }

/// The offer state of an agent/board dialog. ziel_* is what the other side
/// privately wants; the UI never shows it, only his reaction to the gap.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Angebot {
    pub karten: Vec<AngebotKarte>,
    pub gewaehlt: Vec<String>,
    /// Wage change in percent against the current wage (slider).
    pub gehalt_pct: i32,
    /// Contract length in years on the table (slider).
    pub jahre: i32,
    pub gehalt_label: String,
    pub ziel_pct: i32,
    pub ziel_jahre: i32,
    /// The two cards he keeps mentioning (public: he says it out loud).
    /// The exact private line ziel_* stays hidden; the UI shows these and
    /// a qualitative wage demand instead (redesign ask/offer table).
    pub gefordert: Vec<String>,
    /// His last verdict score 0..100, for the UI meter hint.
    pub bewertung: f32,
}
fn minus_eins() -> i32 { -1 }

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Erklaerung {
    pub szenario: String,
    pub positiv: Vec<String>,
    pub negativ: Vec<String>,
    pub tag: u32,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Geschehen {
    pub ereignisse: Vec<EreignisWelt>,
    pub naechste: u64,
    pub wahlen: Vec<Wahl>,
    /// 0 in old saves = start at 70.
    pub kredibilitaet: f32,
    /// Routine X/media answers are handled by staff.
    pub delegiert: bool,
    pub letzte_saga: u32,
    pub dialog: Option<Dialog>,
    pub erklaerung: Option<Erklaerung>,
    pub insider_treffer: u32,
    pub insider_verfehlt: u32,
    pub vertrag_anfrage: u32,
    /// Posts already answered through X options (post id -> key).
    pub x_beantwortet: Vec<(u64, String)>,
    pub x_eigen_zuletzt: u32,
    /// The insider's public stance per rumour event: (event id, said "real",
    /// public confidence 1..5). Judged when the rumour resolves, so his
    /// track record (insider_treffer/verfehlt) rises and falls honestly.
    #[serde(default)]
    pub insider_stand: Vec<(u64, bool, u8)>,
    /// Staff X answers already given today (abs day, count) — delegation cap.
    #[serde(default)]
    pub staff_x: (u32, u8),
    /// Anti-repeat rotation per outlet/account + category: (key, used indices).
    #[serde(default)]
    pub text_rotation: Vec<(String, Vec<u8>)>,
    /// Living actors (akteure.rs): board people + fan segments with memory.
    #[serde(default)]
    pub board_mem: Vec<crate::akteure::BoardMem>,
    #[serde(default)]
    pub fan_seg: Vec<crate::akteure::FanSeg>,
    /// Dialog anti-farm cooldown per actor+topic: (key, abs day).
    #[serde(default)]
    pub dialog_sperre: Vec<(String, u32)>,
    /// Bumped by a completed takeover: a new board of new people.
    #[serde(default)]
    pub board_generation: u32,
    /// The manager's stance in a running takeover (welcome|resist|lobby|calm).
    #[serde(default)]
    pub uebernahme_haltung: String,
    #[serde(default)]
    pub uebernahme_geplatzt: u32,
    #[serde(default)]
    pub protest_zuletzt: u32,
    #[serde(default)]
    pub owner_zuletzt: u32,
    /// The manager's hand-drawn signature on his contract: strokes of
    /// normalised points (0..1 across the signature box), the day it was
    /// signed and the contract end it belongs to. A new deal asks again.
    #[serde(default)]
    pub unterschrift: Vec<Vec<(f32, f32)>>,
    #[serde(default)]
    pub unterschrift_tag: u32,
    #[serde(default)]
    pub unterschrift_bis: u32,
}

impl Career {
    pub fn x_kredibilitaet(&self) -> f32 {
        if self.geschehen.kredibilitaet <= 0.0 { 70.0 } else { self.geschehen.kredibilitaet }
    }
    fn kred(&mut self, d: f32) {
        let k = self.x_kredibilitaet();
        self.geschehen.kredibilitaet = (k + d).clamp(0.0, 100.0);
    }

    /// Record a happening once. Same kind + player within three days is the
    /// same event (channels share it instead of inventing their own).
    pub fn welt_ereignis(&mut self, art: &str, wahrheit: i8, wichtig: u8, spieler: Option<usize>, verein: Option<usize>, fakt: String) -> u64 {
        let abs = self.abs();
        // Dedup only the identical fact: two matches against the same club, or
        // two different stories about one player, are two events — never let
        // the second one inherit the first one's (stale) fact.
        if let Some(e) = self.geschehen.ereignisse.iter().rev().find(|e| e.art == art && e.spieler == spieler && e.verein == verein && e.fakt == fakt && abs.saturating_sub(e.tag) <= 3) {
            return e.id;
        }
        // Noise cap: a new saga needs five quiet days unless it is truly big.
        let mut wichtig = wichtig;
        if wichtig >= 2 && self.geschehen.letzte_saga > 0 && abs.saturating_sub(self.geschehen.letzte_saga) < 5 && art == "geruecht" {
            wichtig = 1;
        }
        if wichtig >= 2 { self.geschehen.letzte_saga = abs; }
        self.geschehen.naechste += 1;
        let id = self.geschehen.naechste;
        self.geschehen.ereignisse.push(EreignisWelt { id, art: art.into(), tag: abs, wahrheit, wichtig,
            spieler, verein, fakt, kanaele: vec![], status: "offen".into(), aufgeloest: false });
        if self.geschehen.ereignisse.len() > 240 { self.geschehen.ereignisse.drain(..40); }
        id
    }
    pub fn welt_kanal(&mut self, id: u64, kanal: &str) {
        if let Some(e) = self.geschehen.ereignisse.iter_mut().find(|e| e.id == id) {
            if !e.kanaele.iter().any(|k| k == kanal) { e.kanaele.push(kanal.into()); }
        }
    }
    pub fn wahl_merken(&mut self, art: &str, key: &str, spieler: Option<usize>, ereignis: u64) {
        let tag = self.abs();
        self.geschehen.wahlen.push(Wahl { tag, art: art.into(), key: key.into(), spieler, ereignis, erledigt: false });
        if self.geschehen.wahlen.len() > 200 { self.geschehen.wahlen.drain(..40); }
    }

    /// The newest event of a kind about a player (0 = none) — choices link to
    /// the event they are really about, never to "the latest rumour".
    pub fn ereignis_id_fuer(&self, art: &str, spieler: Option<usize>) -> u64 {
        self.geschehen.ereignisse.iter().rev()
            .find(|e| e.art == art && (spieler.is_none() || e.spieler == spieler))
            .map(|e| e.id).unwrap_or(0)
    }
    /// Settle an event's truth once, when the fact is proven. The insider's
    /// public stance on it is judged here and only here: right call, his
    /// record rises; wrong call, it falls. Returns true the first time.
    pub fn welt_aufloesen(&mut self, id: u64, wahrheit: i8, status: &str) -> bool {
        let Some(e) = self.geschehen.ereignisse.iter_mut().find(|e| e.id == id) else { return false };
        if e.aufgeloest { return false; }
        e.wahrheit = wahrheit;
        e.status = status.into();
        e.aufgeloest = true;
        if let Some(pos) = self.geschehen.insider_stand.iter().position(|x| x.0 == id) {
            let (_, sagte_echt, _) = self.geschehen.insider_stand.remove(pos);
            if (sagte_echt && wahrheit > 0) || (!sagte_echt && wahrheit < 0) {
                self.geschehen.insider_treffer += 1;
            } else if wahrheit != 0 {
                self.geschehen.insider_verfehlt += 1;
            }
        }
        true
    }
    /// Settle the newest still-open event of a kind about a player.
    pub fn welt_aufloesen_spieler(&mut self, art: &str, spieler: usize, wahrheit: i8, status: &str) -> bool {
        let id = self.geschehen.ereignisse.iter().rev()
            .find(|e| e.art == art && e.spieler == Some(spieler) && !e.aufgeloest)
            .map(|e| e.id).unwrap_or(0);
        id > 0 && self.welt_aufloesen(id, wahrheit, status)
    }
    /// Settle the newest still-open event of a kind (club-level facts).
    pub fn welt_aufloesen_art(&mut self, art: &str, wahrheit: i8, status: &str) -> bool {
        let id = self.geschehen.ereignisse.iter().rev()
            .find(|e| e.art == art && !e.aufgeloest).map(|e| e.id).unwrap_or(0);
        id > 0 && self.welt_aufloesen(id, wahrheit, status)
    }
    /// Move an open event to a new stage (takeover rumour → due diligence).
    pub fn welt_status(&mut self, art: &str, status: &str) {
        if let Some(e) = self.geschehen.ereignisse.iter_mut().rev().find(|e| e.art == art && !e.aufgeloest) {
            e.status = status.into();
        }
    }
    /// The insider's hit rate so far (0..1); no record yet reads as 65 %.
    pub fn insider_quote(&self) -> f32 {
        let (t, v) = (self.geschehen.insider_treffer, self.geschehen.insider_verfehlt);
        if t + v == 0 { 0.65 } else { t as f32 / (t + v) as f32 }
    }
    /// What the insider says in public about a rumour — from public signals
    /// only (contract running down, a big name, market heat, a denial already
    /// on record), never from the hidden truth. He leans the way the signals
    /// point and is sometimes simply wrong; his confidence (1..5) is the
    /// public level every channel may show. Deterministic per event, so X,
    /// the phone and the desktop all quote the same stance.
    pub fn insider_einschaetzung(&mut self, ev: u64, p: usize) -> (bool, u8) {
        if let Some(x) = self.geschehen.insider_stand.iter().find(|x| x.0 == ev) {
            return (x.1, x.2);
        }
        let (echt, vertrauen) = self.insider_stand_berechnen(ev, p);
        if ev > 0 {
            self.geschehen.insider_stand.push((ev, echt, vertrauen));
            if self.geschehen.insider_stand.len() > 60 { self.geschehen.insider_stand.drain(..20); }
        }
        (echt, vertrauen)
    }
    fn insider_stand_berechnen(&self, ev: u64, p: usize) -> (bool, u8) {
        let pl = &self.world.players[p];
        let mut score = 0.45f32;
        if pl.contract_end <= self.world.season { score += 0.18; }
        else if pl.contract_end == self.world.season + 1 { score += 0.08; }
        if pl.ovr >= self.club().level + 3.0 { score += 0.10; }
        if pl.age >= 30 { score += 0.05; }
        if pl.listed { score += 0.22; }
        score += (self.social_hitze(p) * 1.5).min(0.15);
        if self.geschehen.wahlen.iter().rev().any(|w| w.spieler == Some(p) && w.key == "deny" && !w.erledigt) { score -= 0.10; }
        // his sources are good, not perfect: the roll can flip him either way
        let wurf = crate::mensch::zufall(&["insider", &ev.to_string(), &pl.id.to_string()]);
        let echt = wurf < score.clamp(0.12, 0.88);
        let sicherheit = ((score - 0.5).abs() * 8.0).round().clamp(0.0, 3.0) as u8;
        let vertrauen = (2 + sicherheit).min(5);
        (echt, vertrauen)
    }
    /// Public confidence (1..5) for a rumour about `p`, for phone/desktop:
    /// the insider's stated level — a belief, not the hidden truth.
    pub fn geruecht_vertrauen(&self, p: usize) -> u8 {
        let ev = self.ereignis_id_fuer("geruecht", Some(p));
        if ev == 0 { return 2; }
        if let Some(x) = self.geschehen.insider_stand.iter().find(|x| x.0 == ev) { return x.2; }
        self.insider_stand_berechnen(ev, p).1
    }
    /// THE rumour mill, one source for desktop and phone: the tracked
    /// rumours with the insider's public confidence — never feed headlines
    /// dressed up as rumours, never the hidden truth.
    /// (player, days old, denied, confidence 1..5), newest first.
    pub fn geruechte_muehle(&self) -> Vec<(usize, u32, bool, u8)> {
        let abs = self.abs();
        self.me.geruechte.iter().rev().take(6)
            .map(|&(p, tag, _echt, dementi)| (p, abs.saturating_sub(tag), dementi, self.geruecht_vertrauen(p)))
            .collect()
    }
    /// One big fact, written once and settled at once, then consumed by the
    /// channels named: each channel that has not told it yet reacts from the
    /// same record (X post, inbox note, fans/board mood) and is marked, so
    /// no channel invents its own version and none tells it twice.
    /// `stimmung`: (fans, media, board) the fact carries when fans/board read it.
    pub fn fakt_melden(&mut self, art: &str, wichtig: u8, spieler: Option<usize>, verein: Option<usize>,
                       fakt: String, kanaele: &[&str], stimmung: (f32, f32, f32)) -> u64 {
        let id = self.welt_ereignis(art, 1, wichtig, spieler, verein, fakt);
        self.welt_aufloesen(id, 1, "fakt");
        self.kanal_reaktion(id, kanaele, stimmung);
        id
    }
    /// A big fact with channels the caller already told itself (its own
    /// decision inbox note, its own news article): those are pre-marked so
    /// the chain completes the rest without ever telling it twice.
    pub fn kette_melden(&mut self, art: &str, wichtig: u8, spieler: Option<usize>, verein: Option<usize>,
                        fakt: String, schon: &[&str], stimmung: (f32, f32, f32)) -> u64 {
        let id = self.welt_ereignis(art, 1, wichtig, spieler, verein, fakt);
        self.welt_aufloesen(id, 1, "fakt");
        for k in schon { self.welt_kanal(id, k); }
        self.kanal_reaktion(id, &["x", "media", "fans", "board", "inbox"], stimmung);
        id
    }
    /// A deal that collapsed (medical, hijack, patience ran out, drama):
    /// notable when a star, a saga or real money was involved — then the
    /// full chain quotes the same fact; routine talks stay one quiet note.
    pub fn deal_geplatzt(&mut self, p: usize, grund: &str, media_schon: bool) {
        let Some(pl) = self.world.players.get(p) else { return };
        let (name, star) = (pl.name.clone(), pl.ovr >= self.club().level - 2.0 || pl.value >= 15e6);
        let saga = self.geschehen.ereignisse.iter().rev()
            .any(|e| e.spieler == Some(p) && e.wichtig >= 2 && self.abs().saturating_sub(e.tag) <= 30);
        let fakt = format!("{} {} ({})", tt("The deal for", "Der Wechsel von"), name,
            if grund.is_empty() { tt("has collapsed.", "ist geplatzt.") } else { grund });
        if star || saga {
            self.kette_melden("deal_geplatzt", 2, Some(p), Some(self.own), fakt,
                if media_schon { &["inbox", "media"] } else { &["inbox"] },
                (-1.0, -0.5, -0.5));
        } else {
            self.fakt_melden("deal_geplatzt", 1, Some(p), Some(self.own), fakt,
                &["media", "fans"], (-0.3, 0.0, 0.0));
        }
        // the rumour about him settles as dead, the insider is scored on it
        self.welt_aufloesen_spieler("geruecht", p, -1, "deal_geplatzt");
    }
    /// What the market reads from your public choices about `p` (−1…+1):
    /// a denial still standing cools buyers of your player and invites
    /// rivals onto a target you denied; a rejected bid tells the market
    /// your price; a confirmation heats everything up.
    pub fn markt_signal(&self, p: usize) -> f32 {
        let abs = self.abs();
        let mut s = 0.0f32;
        for w in self.geschehen.wahlen.iter().rev().take(60) {
            if w.spieler != Some(p) || abs.saturating_sub(w.tag) > 60 { continue; }
            let treffer = match w.key.as_str() {
                "deny" | "dementieren" if !w.erledigt => { s -= 0.45; true }
                "confirm" | "bestaetigen" if !w.erledigt => { s += 0.35; true }
                "angebot_abgelehnt" => { s -= 0.25; true }
                "deal_geplatzt" => { s -= 0.2; true }
                _ => false,
            };
            if treffer { break; } // only your newest market word about him counts
        }
        s.clamp(-1.0, 1.0)
    }
    /// Let the named channels consume an event they have not told yet.
    /// THE chain (Batch C): a big fact about our club (wichtig ≥ 2) always
    /// runs the full reaction in canonical order — X → media → fans →
    /// board → inbox — every channel quoting the same recorded fact,
    /// whatever subset the caller named. Routine facts (wichtig ≤ 1) and
    /// other clubs' facts stay with the channels the caller chose, so the
    /// noise cap holds: only what is notable chains in full.
    pub fn kanal_reaktion(&mut self, id: u64, kanaele: &[&str], stimmung: (f32, f32, f32)) {
        let Some(e) = self.geschehen.ereignisse.iter().find(|e| e.id == id).cloned() else { return };
        let eigen = e.verein.is_none() || e.verein == Some(self.own);
        let voll = e.wichtig >= 2 && eigen && e.art != "spiel";
        let reihe: Vec<&str> = ["x", "media", "fans", "board", "inbox"].into_iter()
            .filter(|k| voll || kanaele.contains(k)).collect();
        for kanal in reihe {
            if e.kanaele.iter().any(|k| k == kanal) { continue; }
            match kanal {
                "x" => {
                    let autor = match e.art.as_str() {
                        "preis" | "ffp" | "sponsor" | "takeover" | "krise" | "ruecktritt" | "entlassung"
                        | "deal_geplatzt" | "zusage_gebrochen" | "rueckfall" | "sponsor_abgelehnt" => "media",
                        "juwel" | "debuet" => "fans",
                        _ => "verein",
                    };
                    let post_art = match e.art.as_str() {
                        "zugang" | "verkauf" | "ki_transfer" | "deal_geplatzt" => "transfer",
                        "verletzung" | "rueckfall" => "verletzung",
                        "preis" => "preis",
                        _ => "saga",
                    };
                    self.x_post_system(autor, e.fakt.clone(), post_art, e.wichtig >= 2);
                    if let Some(b) = self.social.beitraege.first_mut() { b.spieler = e.spieler; b.ereignis = id; }
                }
                "inbox" => {
                    // the last link of the chain: the same fact, with the
                    // reaction it already caused named — no second version
                    let body = if e.wichtig >= 2 {
                        format!("{}\n\n{}", e.fakt, tt("X, the media, the fans and the board are all reacting to the same story.",
                            "X, Medien, Fans und Vorstand reagieren alle auf dieselbe Geschichte."))
                    } else { e.fakt.clone() };
                    self.msg(if e.wichtig >= 2 { 4 } else { 3 }, tt("Club", "Verein"),
                        &e.fakt, &body, Action::None);
                    if let Some(m) = self.inbox.first_mut() {
                        if let Some(p) = e.spieler { m.spieler = vec![p]; }
                    }
                }
                "fans" => {
                    if stimmung.0 != 0.0 { self.klima(stimmung.0, 0.0, 0.0, &e.fakt); }
                    self.fan_fakt(&e.fakt.clone(), &e.art.clone(), stimmung.0);
                    // big fact: the stands answer in public, quoting the
                    // same fact — unless the fans account already broke it
                    if e.wichtig >= 2 && eigen && !matches!(e.art.as_str(), "juwel" | "debuet" | "protest") {
                        let bank = if stimmung.0 < -0.2 { KETTE_FANS_SAUER } else { KETTE_FANS };
                        let text = self.bank_text("x:fans:kette", bank, &[("fakt", e.fakt.clone())]);
                        self.x_post_system("fans", text, "saga", false);
                        if let Some(b) = self.social.beitraege.first_mut() { b.spieler = e.spieler; b.ereignis = id; }
                    }
                }
                "board" => {
                    if stimmung.2 != 0.0 { self.klima(0.0, 0.0, stimmung.2, &e.fakt); }
                    self.board_fakt(&e.fakt.clone(), &e.art.clone(), stimmung.2);
                }
                "media" => {
                    if stimmung.1 != 0.0 { self.klima(0.0, stimmung.1, 0.0, &e.fakt); }
                    // facts no other writer turns into an article get one
                    // here, in a rotating outlet's voice (headline + body
                    // banks per paper, anti-repeat per outlet)
                    if (e.wichtig >= 2 && e.art != "spiel") || matches!(e.art.as_str(), "ffp" | "sponsor" | "zusage_gebrochen" | "zusage_gehalten" | "juwel" | "debuet" | "deal_geplatzt" | "rueckfall" | "sponsor_abgelehnt") {
                        let outlet = HEADLINE_OUTLET[self.text_wahl(&format!("news:outlet:{}", e.art), HEADLINE_OUTLET.len())].0;
                        let head_bank = HEADLINE_OUTLET.iter().find(|x| x.0 == outlet).map(|x| x.1).unwrap_or(&[]);
                        let body_bank = BODY_OUTLET.iter().find(|x| x.0 == outlet).map(|x| x.1).unwrap_or(&[]);
                        let vars = [("fakt", e.fakt.clone())];
                        let head = self.bank_text(&format!("news:{outlet}:titel"), head_bank, &vars);
                        let text = self.bank_text(&format!("news:{outlet}:text"), body_bank, &vars);
                        let paper = Self::blatt_name(outlet);
                        self.feed.insert(0, crate::game::News { day: self.world.day, season: self.world.season,
                            paper, medium: String::new(), head, text, sammel: None,
                            verein: e.verein.or(Some(self.own)), transfer: false });
                        if self.feed.len() > 200 { self.feed.truncate(200); }
                    }
                }
                _ => {}
            }
            self.welt_kanal(id, kanal);
        }
    }

    /// Shuffle-bag pick for a text bank, keyed per outlet/account +
    /// category: nothing repeats until the whole bank was used, then the
    /// bag refills without starting on the last text again.
    pub fn text_wahl(&mut self, key: &str, n: usize) -> usize {
        if n <= 1 { return 0; }
        let pos = match self.geschehen.text_rotation.iter().position(|x| x.0 == key) {
            Some(i) => i,
            None => { self.geschehen.text_rotation.push((key.into(), vec![])); self.geschehen.text_rotation.len() - 1 }
        };
        let abs = self.abs();
        let benutzt = &mut self.geschehen.text_rotation[pos].1;
        if benutzt.len() >= n {
            let letzte = benutzt.last().copied();
            benutzt.clear();
            if let Some(l) = letzte { benutzt.push(l); }
        }
        let frei: Vec<usize> = (0..n).filter(|i| !benutzt.contains(&(*i as u8))).collect();
        let wurf = crate::mensch::zufall(&["textbank", key, &abs.to_string(), &benutzt.len().to_string()]);
        let i = frei[(wurf * frei.len() as f32) as usize % frei.len()];
        self.geschehen.text_rotation[pos].1.push(i as u8);
        if self.geschehen.text_rotation.len() > 80 { self.geschehen.text_rotation.drain(..20); }
        i
    }
    /// One text from a bilingual bank, placeholders {name} {fakt} {conf}
    /// {quote} {szenario} {pos} {neg} filled from the event fact.
    pub fn bank_text(&mut self, key: &str, bank: &[(&str, &str)], vars: &[(&str, String)]) -> String {
        let i = self.text_wahl(key, bank.len());
        let mut text = tt(bank[i].0, bank[i].1).to_string();
        for (k, v) in vars { text = text.replace(&format!("{{{k}}}"), v); }
        text
    }
    /// The newest still-unjudged public choice about a player (deny/confirm).
    fn wahl_offen(&self, p: usize, keys: &[&str]) -> Option<(usize, u32, u64)> {
        self.geschehen.wahlen.iter().enumerate().rev()
            .find(|(_, w)| w.spieler == Some(p) && keys.contains(&w.key.as_str()) && !w.erledigt)
            .map(|(i, w)| (i, w.tag, w.ereignis))
    }
    /// THE single resolution path for a denial, judged exactly once:
    /// sold within 45 days → broken, credibility/fans/media/board pay and the
    /// insider's stance is scored; still here after the deadline → the denial
    /// held, credibility is credited (more when the rumour was a hoax, which
    /// also scores the insider). Called by the sale and by medien_tag.
    pub fn dementi_aufloesen(&mut self, p: usize, weg: bool) -> bool {
        let abs = self.abs();
        let Some((i, tag, ev)) = self.wahl_offen(p, &["deny", "dementieren", "bantah"]) else { return false };
        if !weg && abs.saturating_sub(tag) < 45 { return false; }
        self.geschehen.wahlen[i].erledigt = true;
        let name = self.world.players.get(p).map(|x| x.name.clone()).unwrap_or_default();
        // the rumour itself settles now: a sale proves the interest was real;
        // staying settles it with the truth recorded when it broke
        let ev = if ev > 0 { ev } else { self.ereignis_id_fuer("geruecht", Some(p)) };
        let hoax = self.geschehen.ereignisse.iter().find(|e| e.id == ev).map(|e| e.wahrheit < 0).unwrap_or(false);
        if weg && abs.saturating_sub(tag) <= 45 {
            if ev > 0 { self.welt_aufloesen(ev, 1, "dementi_gebrochen"); }
            self.kred(-12.0);
            let grund = tt("Denied it, then it happened", "Dementiert, dann passierte es");
            self.klima(-3.0, -4.0, -2.0, grund);
            if self.world.players.get(p).is_some() { self.beziehung(p, -3.0, grund); }
            let text = format!("{} {} {} {} {}",
                tt("You denied the", "Sie dementierten das"), name,
                tt("rumour", "Gerücht"), abs.saturating_sub(tag),
                tt("days ago. The move has just happened. 📌", "Tage zuvor. Der Wechsel ist jetzt passiert. 📌"));
            self.x_post_system("insider", text, "saga", true);
            if let Some(b) = self.social.beitraege.first_mut() { b.spieler = Some(p); b.ereignis = ev; }
            self.msg(4, "X", tt("Your denial is being quoted back at you", "Ihr Dementi wird zitiert"),
                tt("Fans and media remember the denial; your credibility took a hit.", "Fans und Medien erinnern sich; Ihre Glaubwürdigkeit leidet."), Action::None);
        } else if weg {
            if ev > 0 { self.welt_aufloesen(ev, 1, "verkauft"); }
        } else {
            if ev > 0 { self.welt_aufloesen(ev, if hoax { -1 } else { 1 }, if hoax { "hoax_entlarvt" } else { "dementi_gehalten" }); }
            self.kred(if hoax { 6.0 } else { 3.0 });
            let grund = if hoax { tt("The rumour was a hoax — your denial held", "Das Gerücht war erfunden — Ihr Dementi hielt") }
                else { tt("Denied it, and he stayed", "Dementiert, und er blieb") };
            self.klima(1.5, 2.0, 1.0, grund);
            self.x_post_system("insider", format!("{} {} — {}", name,
                tt("stays. The manager's word held.", "bleibt. Das Wort des Trainers hielt."),
                if hoax { tt("That story never had legs.", "Diese Geschichte hatte nie Substanz.") } else { tt("Interest was there; the answer was no.", "Interesse gab es; die Antwort war nein.") }),
                "saga", hoax);
            if let Some(b) = self.social.beitraege.first_mut() { b.spieler = Some(p); b.ereignis = ev; }
        }
        true
    }
    /// The single resolution path for a confirmation, judged exactly once:
    /// the move happens → honest, credited; nothing happens by the deadline
    /// → the confirmation was hot air.
    pub fn bestaetigung_aufloesen(&mut self, p: usize, gekommen: bool) -> bool {
        let abs = self.abs();
        let Some((i, tag, ev)) = self.wahl_offen(p, &["confirm", "bestaetigen"]) else { return false };
        if !gekommen && abs.saturating_sub(tag) < 45 { return false; }
        self.geschehen.wahlen[i].erledigt = true;
        if gekommen {
            if ev > 0 { self.welt_aufloesen(ev, 1, "bestaetigt_wahr"); }
            self.kred(5.0);
            self.klima(0.5, 2.0, 0.5, tt("You confirmed it, and it happened", "Sie bestätigten es, und es geschah"));
        } else {
            if ev > 0 { self.welt_aufloesen(ev, -1, "bestaetigt_leer"); }
            self.kred(-3.0);
            self.klima(-0.5, -1.5, 0.0, tt("Confirmed talks, nothing came of it", "Gespräche bestätigt, nichts kam dabei heraus"));
        }
        true
    }
    /// Daily sweep (medien_tag): denials/confirmations whose deadline passed
    /// are judged here — the same path the sale/signing use, never twice.
    pub fn wahl_aufloesung_tick(&mut self) {
        let abs = self.abs();
        let faellig: Vec<usize> = self.geschehen.wahlen.iter()
            .filter(|w| !w.erledigt && ["deny", "dementieren", "confirm", "bestaetigen"].contains(&w.key.as_str())
                && abs.saturating_sub(w.tag) >= 45)
            .filter_map(|w| w.spieler).collect();
        for p in faellig {
            let weg = self.world.players.get(p).map(|pl| pl.team != self.own as i32).unwrap_or(true);
            self.dementi_aufloesen(p, weg);
            self.bestaetigung_aufloesen(p, false);
        }
    }

    /// A sale lands: the fact is written and settled, fans/board/media read
    /// it, and any denial/confirmation about him is judged on the one path.
    pub fn verkauf_gedaechtnis(&mut self, p: usize) {
        let name = self.world.players.get(p).map(|x| x.name.clone()).unwrap_or_default();
        let star = self.world.players.get(p).map(|pl| pl.ovr >= self.club().level).unwrap_or(false);
        let dementi_offen = self.wahl_offen(p, &["deny", "dementieren", "bantah"]).is_some();
        let fakt = format!("{} {}", name, tt("has been sold.", "wurde verkauft."));
        self.fakt_melden("verkauf", if dementi_offen || star { 2 } else { 1 }, Some(p), None, fakt,
            &["inbox", "media", "fans", "board"], (if star { -1.5 } else { -0.5 }, 0.5, 0.5));
        self.welt_aufloesen_spieler("geruecht", p, 1, "verkauft");
        self.dementi_aufloesen(p, true);
        self.bestaetigung_aufloesen(p, true);
    }

    /// A signing lands: the fact is written and settled, X/media/fans read
    /// it, earlier confirmations now look honest (credited once), and a
    /// denial of the talks is judged on the same single path.
    pub fn zugang_gedaechtnis(&mut self, p: usize) {
        let name = self.world.players.get(p).map(|x| x.name.clone()).unwrap_or_default();
        let fakt = format!("{} {}", name, tt("has signed.", "hat unterschrieben."));
        self.fakt_melden("zugang", 1, Some(p), Some(self.own), fakt,
            &["media", "fans", "board"], (1.0, 0.5, 0.5));
        self.welt_aufloesen_spieler("geruecht", p, 1, "unterschrieben");
        self.bestaetigung_aufloesen(p, true);
        self.dementi_aufloesen(p, true);
    }

    /// System post into the X feed from the event engine (same archive).
    pub fn x_post_system(&mut self, autor: &str, text: String, art: &str, wichtig: bool) {
        self.social_an();
        self.social.naechste_id += 1;
        let id = self.social.naechste_id;
        let tag = self.abs();
        let likes = 500 + (id % 97) * 130;
        self.social.beitraege.insert(0, crate::social::Beitrag { id, autor: autor.into(), text, foto: None,
            likes, gemocht: false, kommentare: vec![], tag, art: art.into(), ton: String::new(), wichtig, spieler: None, ereignis: 0 });
        self.social_kuerzen();
    }

    // ---------------------------------------------------------- X options
    /// Every post is answered through options; Ignore is always last.
    pub fn x_optionen(&self, beitrag_id: u64) -> Vec<(String, String)> {
        if self.geschehen.x_beantwortet.iter().any(|x| x.0 == beitrag_id) { return vec![]; }
        let Some(b) = self.social.beitraege.iter().find(|b| b.id == beitrag_id) else { return vec![] };
        if b.autor == "ich" { return vec![]; }
        let mut o: Vec<(&str, &str, &str)> = match b.art.as_str() {
            "geruecht" | "saga" => vec![
                ("deny", "Deny the rumour", "Gerücht dementieren"),
                ("confirm", "Confirm talks", "Gespräche bestätigen"),
                ("calm", "Calm the fans", "Fans beruhigen")],
            "spiel" | "derby" => vec![
                ("praise", "Praise the team", "Team loben"),
                ("honest", "Be honest about it", "Ehrlich einordnen"),
                ("fans", "Thank the fans", "Fans danken")],
            "transfer" => vec![
                ("welcome", "Welcome him publicly", "Öffentlich willkommen heißen"),
                ("ambition", "Talk ambition", "Ambitionen zeigen")],
            "verletzung" => vec![
                ("support", "Back the player", "Spieler stärken"),
                ("clarify", "Clarify the situation", "Lage klarstellen")],
            _ => vec![
                ("engage", "Respond warmly", "Freundlich antworten"),
                ("firm", "Respond firmly", "Bestimmt antworten")],
        };
        o.push(("ignore", "Ignore", "Ignorieren"));
        o.into_iter().map(|(k, en, d)| (k.to_string(), tt(en, d).to_string())).collect()
    }

    pub fn x_wahl(&mut self, id: u64, key: &str) -> Result<String, String> {
        self.social_an();
        let Some(b) = self.social.beitraege.iter().find(|b| b.id == id).cloned() else {
            return Err(tt("Post not found.", "Beitrag nicht gefunden.").into());
        };
        if !self.x_optionen(id).iter().any(|o| o.0 == key) {
            return Err(tt("That answer is not available.", "Diese Antwort gibt es nicht.").into());
        }
        self.geschehen.x_beantwortet.push((id, key.into()));
        // Which player does this post concern? The one the post itself is
        // linked to (set when it was written), else its author account —
        // never whatever rumour happened to break last.
        let spieler = b.spieler.or_else(|| self.social_konto(&b.autor).and_then(|k| k.spieler));
        let ev = if b.ereignis > 0 { b.ereignis }
            else { spieler.map(|p| self.ereignis_id_fuer("geruecht", Some(p))).unwrap_or(0) };
        self.wahl_merken("x", key, spieler, ev);
        let name = spieler.and_then(|p| self.world.players.get(p)).map(|p| p.name.clone()).unwrap_or_default();
        let (fans, medien, board, text) = match key {
            "deny" => (1.5, 1.0, 0.5, format!("{} {} {}", tt("There is nothing in the", "Am Gerücht um"), name,
                tt("story. He is our player and he is staying. 🔒", "ist nichts dran. Er ist unser Spieler und bleibt. 🔒"))),
            "confirm" => (-0.5, 1.5, -0.5, format!("{} {}", name,
                tt("is a player we admire. Talks are talks — nothing more for now.", "schätzen wir sehr. Gespräche sind Gespräche — mehr noch nicht."))),
            "calm" => (1.2, 0.4, 0.2, tt("Stay calm. The club knows what it is doing, and so do I. 🤝", "Ruhe bewahren. Der Klub weiß, was er tut — und ich auch. 🤝").into()),
            "praise" => (1.2, 0.6, 0.3, tt("Proud of this group. That is the standard now. 💪", "Stolz auf diese Gruppe. Das ist jetzt der Maßstab. 💪").into()),
            "honest" => (0.4, 1.2, 0.2, tt("No excuses from me. We know exactly what has to improve.", "Keine Ausreden. Wir wissen genau, was besser werden muss.").into()),
            "fans" => (1.8, 0.3, 0.2, tt("You carried us. Thank you. ❤️", "Ihr habt uns getragen. Danke. ❤️").into()),
            "welcome" => (1.4, 0.8, 0.4, format!("{} {}", tt("Welcome to the family,", "Willkommen in der Familie,"), name)),
            "ambition" => (1.0, 0.6, 0.6, tt("This is only the beginning. We are building something serious here.", "Das ist erst der Anfang. Wir bauen hier etwas Ernstes.").into()),
            "support" => (0.8, 0.4, 0.1, format!("{} {}", tt("We are all behind you,", "Wir stehen alle hinter dir,"), name)),
            "clarify" => (0.3, 1.0, 0.3, tt("To be clear on the situation: we will update you when there is news, not before.", "Zur Klarstellung: Wir melden uns, wenn es Neuigkeiten gibt — nicht vorher.").into()),
            "firm" => (-0.3, 0.8, 0.4, tt("I will not be commenting further on that.", "Dazu äußere ich mich nicht weiter.").into()),
            "engage" => (0.7, 0.4, 0.1, tt("Appreciate the support. We keep working. 🙏", "Danke für die Unterstützung. Wir arbeiten weiter. 🙏").into()),
            _ => (0.0, 0.0, 0.0, String::new()), // ignore
        };
        if key == "ignore" {
            // Ignoring a big post is also a choice, and it is remembered.
            if b.wichtig { self.klima(-0.6, -0.4, 0.0, tt("Silence on X", "Schweigen auf X")); }
            return Ok(tt("Ignored.", "Ignoriert.").into());
        }
        self.klima(fans, medien, board, tt("Your post on X", "Ihr Post auf X"));
        if let Some(p) = spieler.filter(|&p| self.world.players.get(p).is_some_and(|pl| pl.team == self.own as i32)) {
            let d = match key { "deny" | "welcome" | "support" | "praise" => 1.5, "confirm" => -1.0, _ => 0.4 };
            self.beziehung(p, d, tt("Your post on X", "Ihr Post auf X"));
            self.moral_wirkung(p, d * 0.6, 0, tt("Your post on X", "Ihr Post auf X"));
        }
        self.x_post_system("ich", text, "eigen", b.wichtig);
        // The chain reaction: pundit quotes you, fans pile in — same fact.
        if b.wichtig || key == "deny" || key == "confirm" {
            let (bank_key, bank) = match key {
                "deny" => ("x:pundit:deny", PUNDIT_DENY),
                "confirm" => ("x:pundit:confirm", PUNDIT_CONFIRM),
                _ => ("x:pundit:generic", PUNDIT_GENERIC),
            };
            let quote = self.bank_text(bank_key, bank, &[]);
            self.x_post_system("pundit", quote, "saga", b.wichtig);
            let fans_text = self.bank_text("x:fans:reaktion", FANS_REAKTION, &[]);
            self.x_post_system("fans", fans_text, "alltag", false);
        }
        Ok(tt("Posted on X.", "Auf X gepostet.").into())
    }

    /// Your own posts are event choices, never free text.
    pub fn x_eigen_optionen(&self) -> Vec<(String, String, String)> {
        let lage = self.social.letzte_lage;
        let mut o = vec![
            ("deny_rumour", tt("Deny a rumour", "Gerücht dementieren"), tt("Strong now, remembered later", "Stark jetzt, erinnert später")),
            ("welcome", tt("Welcome a signing", "Zugang willkommen heißen"), tt("Fans and the player love it", "Fans und Spieler lieben es")),
            ("match_view", tt("Give your view on the match", "Zum Spiel äußern"), tt("Honest beats loud", "Ehrlich schlägt laut")),
            ("praise_player", tt("Praise a player", "Spieler loben"), tt("Morale up", "Moral rauf")),
            ("rally_fans", tt("Rally the fans", "Fans mobilisieren"), tt("Before a big week", "Vor einer großen Woche")),
            ("clarify_injury", tt("Clarify an injury", "Verletzung klarstellen"), tt("Stops speculation", "Stoppt Spekulationen")),
            ("dig_rival", tt("Dig at a rival", "Rivalen sticheln"), tt("Fun, but the board watches", "Spaßig, aber der Vorstand schaut zu")),
        ];
        if lage.is_none() { o.retain(|x| x.0 != "match_view"); }
        o.into_iter().map(|(k, l, h)| (k.into(), l.into(), h.into())).collect()
    }

    /// Which players a statement topic can be about. Empty means the topic
    /// has no player (rally the fans, dig at a rival) — the UI then shows
    /// no player picker at all instead of inventing one.
    pub fn x_eigen_spieler(&self, key: &str) -> Vec<(usize, String, String)> {
        let zeile = |p: usize, warum: String| (p, self.world.players[p].name.clone(), warum);
        let eigene: Vec<usize> = self.squad().into_iter()
            .filter(|&p| self.world.players[p].team == self.own as i32).collect();
        match key {
            "deny_rumour" => {
                let mut out: Vec<(usize, String, String)> = vec![];
                for e in self.geschehen.ereignisse.iter().rev()
                    .filter(|e| e.art == "geruecht" && !e.aufgeloest) {
                    if let Some(p) = e.spieler {
                        if eigene.contains(&p) && !out.iter().any(|x| x.0 == p) {
                            out.push(zeile(p, tt("in the rumours", "in den Gerüchten").into()));
                        }
                    }
                }
                out
            }
            "welcome" => {
                let mut out: Vec<(usize, String, String)> = vec![];
                for e in self.geschehen.ereignisse.iter().rev()
                    .filter(|e| e.art == "zugang" && self.abs().saturating_sub(e.tag) <= 45) {
                    if let Some(p) = e.spieler {
                        if eigene.contains(&p) && !out.iter().any(|x| x.0 == p) {
                            out.push(zeile(p, tt("new signing", "Neuzugang").into()));
                        }
                    }
                }
                out
            }
            "praise_player" | "match_view" => {
                let mut v = eigene.clone();
                v.sort_by(|&a, &b| {
                    let wert = |p: usize| self.world.players[p].form + self.world.players[p].ovr / 10.0;
                    wert(b).partial_cmp(&wert(a)).unwrap_or(std::cmp::Ordering::Equal)
                });
                v.into_iter().take(6).map(|p| {
                    let pl = &self.world.players[p];
                    zeile(p, format!("{} · {} {}", pl.pos, tt("form", "Form"), pl.form.round()))
                }).collect()
            }
            "clarify_injury" => eigene.into_iter()
                .filter(|&p| self.world.players[p].inj > 0)
                .map(|p| zeile(p, format!("{} {}d", tt("out", "fehlt"), self.world.players[p].inj)))
                .collect(),
            _ => vec![],
        }
    }

    pub fn x_eigen(&mut self, key: &str) -> Result<String, String> {
        self.x_eigen_mit(key, None)
    }

    /// Own post about a chosen player (None = the topic's obvious man, or
    /// nobody when the topic has no player).
    pub fn x_eigen_mit(&mut self, key: &str, gewaehlt: Option<usize>) -> Result<String, String> {
        self.social_an();
        let abs = self.abs();
        if self.geschehen.x_eigen_zuletzt == abs + 1 {
            return Err(tt("One statement a day is enough.", "Eine Stellungnahme am Tag reicht.").into());
        }
        let verein = self.club().name.clone();
        let kandidaten = self.x_eigen_spieler(key);
        let gewaehlt = gewaehlt.filter(|p| kandidaten.iter().any(|x| x.0 == *p));
        let star = gewaehlt
            .or_else(|| kandidaten.first().map(|x| x.0))
            .or_else(|| self.squad().into_iter().max_by(|&a, &b| self.world.players[a].ovr.partial_cmp(&self.world.players[b].ovr).unwrap_or(std::cmp::Ordering::Equal)));
        let star_name = star.map(|p| self.world.players[p].name.clone()).unwrap_or_default();
        let (text, fans, medien, board) = match key {
            "deny_rumour" => {
                let p = self.geschehen.ereignisse.iter().rev().find(|e| e.art == "geruecht").and_then(|e| e.spieler);
                let n = p.and_then(|p| self.world.players.get(p)).map(|x| x.name.clone()).unwrap_or(star_name.clone());
                let ev = p.map(|p| self.ereignis_id_fuer("geruecht", Some(p))).unwrap_or(0); self.wahl_merken("x_eigen", "deny", p, ev);
                (format!("{} {} {}", tt("For the last time: ", "Zum letzten Mal:"), n, tt("is not for sale. 🔒", "ist unverkäuflich. 🔒")), 1.5, 1.0, 0.5)
            }
            "welcome" => (if star_name.is_empty() { format!("{} {}", tt("Welcome to", "Willkommen bei"), verein) }
                else { format!("{} {}, {}! {}", tt("Welcome to", "Willkommen bei"), verein, star_name,
                    tt("This is your home now. 🏠", "Das ist jetzt dein Zuhause. 🏠")) }, 1.4, 0.8, 0.4),
            "match_view" => (tt("We take the positives, we own the negatives, and we go again. That is football.", "Wir nehmen das Positive mit, stehen zum Negativen und machen weiter. So ist Fußball.").into(), 0.8, 1.0, 0.3),
            "praise_player" => (format!("{} {}", star_name, tt("— what a professional. A privilege to coach him. ⭐", "— was für ein Profi. Ein Privileg, ihn zu trainieren. ⭐")), 1.0, 0.5, 0.2),
            "rally_fans" => (tt("Big week ahead. We need every single one of you. 🔊", "Große Woche vor uns. Wir brauchen jeden Einzelnen von euch. 🔊").into(), 1.8, 0.3, 0.2),
            "clarify_injury" => (if kandidaten.is_empty() {
                    tt("Injury update: the medical team is on it, and we will not rush anyone back.", "Verletzungs-Update: Die Mediziner sind dran, wir überstürzen nichts.").into()
                } else { format!("{}: {}", star_name,
                    tt("the medical team is on it, and we will not rush him back. 💪", "die Mediziner sind dran, wir überstürzen seine Rückkehr nicht. 💪")) }, 0.4, 0.9, 0.3),
            "dig_rival" => (tt("Some clubs talk. We work. See you on the pitch. 😏", "Manche Klubs reden. Wir arbeiten. Wir sehen uns auf dem Platz. 😏").into(), 1.2, -0.8, -0.6),
            _ => return Err(tt("Unknown statement.", "Unbekannte Stellungnahme.").into()),
        };
        self.geschehen.x_eigen_zuletzt = abs + 1;
        self.wahl_merken("x_eigen", key, star, 0);
        self.klima(fans, medien, board, tt("Your statement on X", "Ihre Stellungnahme auf X"));
        if matches!(key, "praise_player" | "welcome" | "clarify_injury") {
            if let Some(p) = star { self.beziehung(p, 2.0, tt("Named on X", "Auf X genannt")); }
        }
        if key == "dig_rival" { self.social_sembrono_pub(); }
        self.x_post_system("ich", text, "eigen", true);
        self.x_post_system("pundit", tt("The manager sets the agenda again. The replies are... lively.", "Der Trainer setzt wieder die Agenda. Die Antworten sind... lebhaft.").into(), "alltag", false);
        Ok(tt("Posted on X.", "Auf X gepostet.").into())
    }

    /// Staff handle routine posts when delegated — for real: the press
    /// office answers in the club's voice (small fan/media effect, capped
    /// per day), big posts still wait for you, and staff never deny or
    /// confirm a rumour in your name.
    pub fn x_delegation_tick(&mut self) {
        if !self.geschehen.delegiert { return; }
        let abs = self.abs();
        if self.geschehen.staff_x.0 != abs { self.geschehen.staff_x = (abs, 0); }
        let routine: Vec<(u64, String, Option<usize>, u64)> = self.social.beitraege.iter()
            .filter(|b| !b.wichtig && b.autor != "ich" && b.autor != "verein"
                && !self.geschehen.x_beantwortet.iter().any(|x| x.0 == b.id))
            .map(|b| (b.id, b.art.clone(), b.spieler, b.ereignis)).collect();
        for (id, art, spieler, ev) in routine {
            if self.geschehen.staff_x.1 >= 3 { break; }
            self.geschehen.staff_x.1 += 1;
            self.geschehen.x_beantwortet.push((id, "staff".into()));
            let name = spieler.and_then(|p| self.world.players.get(p)).map(|pl| pl.name.clone()).unwrap_or_default();
            let text = match art.as_str() {
                "geruecht" | "saga" => format!("{} {}", self.club().name,
                    tt("do not comment on speculation. Our focus is the next match. 🗞️", "kommentiert keine Spekulationen. Unser Fokus ist das nächste Spiel. 🗞️")),
                "verletzung" => format!("{} {}", name,
                    tt("is in the best hands with our medical team. Updates when there is news. 💪", "ist bei unseren Medizinern in besten Händen. Updates, sobald es Neuigkeiten gibt. 💪")),
                "spiel" | "derby" => tt("Thank you for your support — home and away, you carry this team. ❤️", "Danke für eure Unterstützung — zuhause und auswärts, ihr tragt dieses Team. ❤️").into(),
                _ => tt("Thank you for the messages. We keep working, together. 🤝", "Danke für die Nachrichten. Wir arbeiten weiter, zusammen. 🤝").into(),
            };
            self.x_post_system("verein", text, "eigen", false);
            if let Some(b) = self.social.beitraege.first_mut() { b.spieler = spieler; b.ereignis = ev; }
            self.klima(0.3, 0.3, 0.0, tt("Press office on X", "Pressestelle auf X"));
        }
    }
    pub fn x_delegiert(&self) -> bool { self.geschehen.delegiert }
    pub fn x_delegieren(&mut self, an: bool) {
        self.geschehen.delegiert = an;
        self.co_press = an;
    }

    // ------------------------------------------------- match explanation
    /// FM-style positives/negatives from the same facts media and X use.
    pub fn spiel_erklaeren(&mut self, res: &MatchResult, derby: bool) -> Erklaerung {
        let heim = res.h == self.own;
        let (gf, ga) = if heim { (res.hg, res.ag) } else { (res.ag, res.hg) };
        let opp = if heim { res.a } else { res.h };
        let opp_name = self.world.clubs[opp].name.clone();
        let eigene = if heim { 0u8 } else { 1u8 };
        let tore: Vec<&crate::world::MatchEvent> = res.events.iter().filter(|e| e.kind <= 1).collect();
        // running score from our view for comeback / late drama
        let (mut f, mut a, mut hinten, mut spaet_f, mut spaet_a) = (0i32, 0i32, false, false, false);
        for e in &tore {
            if e.side == eigene { f += 1; if e.min >= 85 { spaet_f = true; } } else { a += 1; if e.min >= 85 { spaet_a = true; } }
            if f < a { hinten = true; }
        }
        let res_chars = self.ergebnisse();
        let streak = |c: char| res_chars.iter().rev().take_while(|&&x| x == c).count();
        let (sieg_serie, sieglos) = (streak('S'), res_chars.iter().rev().take_while(|&&x| x != 'S').count());
        let mut scorer: Vec<(usize, u32)> = vec![];
        for e in res.events.iter().filter(|e| e.kind == 0 && e.side == eigene) {
            match scorer.iter_mut().find(|x| x.0 == e.pid) { Some(x) => x.1 += 1, None => scorer.push((e.pid, 1)) }
        }
        scorer.sort_by_key(|x| std::cmp::Reverse(x.1));
        let hattrick = scorer.first().filter(|x| x.1 >= 3).map(|x| self.world.players[x.0].name.clone());
        let rot = res.events.iter().any(|e| e.kind == 3 && e.side == eigene);
        let szenario = if derby && gf > ga { tt("Derby won", "Derby gewonnen") }
            else if derby && gf < ga { tt("Derby lost", "Derby verloren") }
            else if hinten && gf > ga { tt("Comeback win", "Comeback-Sieg") }
            else if hinten && gf == ga && gf > 0 { tt("Comeback draw", "Comeback-Remis") }
            else if spaet_a && gf <= ga { tt("Late heartbreak", "Später Nackenschlag") }
            else if spaet_f && gf > ga { tt("Late winner", "Später Siegtreffer") }
            else if sieg_serie >= 4 && gf > ga { tt("Winning run rolls on", "Siegesserie läuft") }
            else if sieglos >= 5 && gf < ga { tt("Winless run deepens", "Sieglos-Serie vertieft sich") }
            else if gf > ga { tt("Win", "Sieg") } else if gf < ga { tt("Defeat", "Niederlage") } else { tt("Draw", "Remis") };
        let mut positiv = vec![];
        let mut negativ = vec![];
        if gf > ga { positiv.push(format!("{} {}:{} {}", tt("Beat", "Sieg gegen"), opp_name, gf, ga)); }
        if ga == 0 { positiv.push(tt("Clean sheet — the defensive structure held.", "Zu null — die Defensivstruktur hielt.").into()); }
        if hinten && gf >= ga && gf > 0 { positiv.push(tt("Came from behind; the team refused to fold.", "Rückstand gedreht; das Team gab nicht auf.").into()); }
        if spaet_f { positiv.push(tt("Scored late — fitness and belief told.", "Spät getroffen — Fitness und Glaube zahlten sich aus.").into()); }
        if let Some(n) = &hattrick { positiv.push(format!("{n} {}", tt("scored a hat-trick.", "mit einem Hattrick."))); }
        if sieg_serie >= 3 { positiv.push(format!("{} {}", sieg_serie, tt("wins in a row.", "Siege in Serie."))); }
        // real expected goals (lh/la), never the XI strength (sh/sa)
        let (sh, sa) = if heim { (res.lh, res.la) } else { (res.la, res.lh) };
        if sh > sa + 0.5 { positiv.push(format!("xG {:.1} : {:.1} — {}", sh, sa, tt("created the better chances.", "die besseren Chancen erspielt."))); }
        if gf < ga { negativ.push(format!("{} {}:{} {}", tt("Lost to", "Niederlage gegen"), opp_name, gf, ga)); }
        if gf == 0 { negativ.push(tt("No goal — the final third lacked ideas.", "Kein Tor — im letzten Drittel fehlten Ideen.").into()); }
        if spaet_a { negativ.push(tt("Conceded late — game management cost points.", "Spät kassiert — Spielmanagement kostete Punkte.").into()); }
        if rot { negativ.push(tt("A red card left the team a man down.", "Rot ließ das Team in Unterzahl.").into()); }
        if sieglos >= 4 { negativ.push(format!("{} {}", sieglos, tt("matches without a win.", "Spiele ohne Sieg."))); }
        if sa > sh + 0.5 { negativ.push(format!("xG {:.1} : {:.1} — {}", sh, sa, tt("allowed the better chances.", "die besseren Chancen zugelassen."))); }
        for &(p, tage) in &res.injuries {
            if self.world.players.get(p).is_some_and(|pl| pl.team == self.own as i32) && tage >= 7 {
                negativ.push(format!("{} {} {} {}", self.world.players[p].name, tt("out for", "fällt aus für"), tage, tt("days.", "Tage.")));
            }
        }
        // ---- beyond the scenario: tactics, subs, ratings, shots (Batch C).
        // Every line is read off this match's own numbers, never invented.
        let (schuesse, aufs_tor) = if heim { (res.shots.0, res.on_target.0) } else { (res.shots.1, res.on_target.1) };
        let (schuesse_g, aufs_tor_g) = if heim { (res.shots.1, res.on_target.1) } else { (res.shots.0, res.on_target.0) };
        let ball = if heim { res.possession } else { 100u8.saturating_sub(res.possession) };
        if schuesse >= schuesse_g + 6 {
            positiv.push(format!("{} {}:{} — {}", tt("Shot count", "Torschüsse"), schuesse, schuesse_g,
                tt("the plan created volume, not just moments.", "der Plan erzeugte Volumen, nicht nur Momente.")));
        }
        if schuesse_g >= schuesse + 6 {
            negativ.push(format!("{} {}:{} — {}", tt("Shot count", "Torschüsse"), schuesse, schuesse_g,
                tt("pinned back too long; the press never got set.", "zu lange hinten eingeschnürt; das Pressing griff nie.")));
        }
        if schuesse >= 10 && aufs_tor * 3 < schuesse && gf <= ga {
            negativ.push(format!("{} {}/{} {}", tt("Only", "Nur"), aufs_tor, schuesse,
                tt("shots on target — the finishing, not the creation, failed.", "Schüsse aufs Tor — der Abschluss scheiterte, nicht das Erschaffen.")));
        }
        if aufs_tor_g >= 6 && ga <= 1 {
            positiv.push(format!("{} {} {}", tt("Survived", "Überstanden:"), aufs_tor_g,
                tt("shots on target conceded — the keeper and the block held.", "Schüsse aufs eigene Tor — Torwart und Block hielten.")));
        }
        if ball >= 62 && gf > ga {
            positiv.push(format!("{}% {} — {}", ball, tt("possession", "Ballbesitz"),
                tt("controlled the tempo from start to finish.", "das Tempo von Anfang bis Ende kontrolliert.")));
        } else if ball >= 62 && gf < ga {
            negativ.push(format!("{}% {} {} — {}", ball, tt("possession", "Ballbesitz"),
                tt("and still lost", "und trotzdem verloren"),
                tt("sterile dominance, no penetration.", "sterile Dominanz, keine Durchschlagskraft.")));
        } else if ball <= 38 && gf > ga {
            positiv.push(format!("{}% {} — {}", ball, tt("possession", "Ballbesitz"),
                tt("won it without the ball: compact, patient, ruthless on the break.", "ohne Ball gewonnen: kompakt, geduldig, gnadenlos im Umschalten.")));
        }
        // the tactical read: mentality/pressing against what the numbers say
        let pressing = self.t9.r("pressing");
        if pressing >= 4 && schuesse_g <= 8 && ga == 0 {
            positiv.push(tt("The high press strangled them — they barely shot.",
                "Das hohe Pressing erstickte sie — sie schossen kaum.").into());
        } else if pressing >= 4 && ga >= 3 {
            negativ.push(tt("The high line was played through again and again — the press became the risk.",
                "Die hohe Linie wurde immer wieder überspielt — das Pressing wurde zum Risiko.").into());
        }
        if self.t9.mentalitaet >= 6 && gf == 0 {
            negativ.push(tt("All-out mentality, no goal: bravery without a final pass.",
                "Alles-nach-vorn-Mentalität, kein Tor: Mut ohne letzten Pass.").into());
        } else if self.t9.mentalitaet <= 2 && gf > ga && ga == 0 {
            positiv.push(tt("The cautious setup was the right call — a clean, controlled win.",
                "Die vorsichtige Ausrichtung war die richtige Wahl — ein sauberer, kontrollierter Sieg.").into());
        }
        // substitutes: who came on and changed it (goal/assist after coming on)
        let eigene_xi: Vec<usize> = (if heim { &res.xi_h } else { &res.xi_a }).iter().map(|x| x.1).collect();
        for e in res.events.iter().filter(|e| e.kind == 5 && e.side == eigene) {
            let Some(on) = e.pid2 else { continue };
            let beteiligt = res.events.iter().any(|g| g.kind == 0 && g.side == eigene && g.min >= e.min
                && (g.pid == on || g.pid2 == Some(on)));
            if beteiligt {
                positiv.push(format!("{} {} {}' — {}", self.world.players[on].name,
                    tt("came on in the", "kam in der"), e.min,
                    tt("and was involved in a goal. The bench decided it.", "und war an einem Tor beteiligt. Die Bank entschied es.")));
            }
        }
        let wechsel = res.events.iter().filter(|e| e.kind == 5 && e.side == eigene).count();
        if wechsel == 0 && gf < ga {
            negativ.push(tt("No substitution made — the game drifted away unchanged.",
                "Kein Wechsel vorgenommen — das Spiel glitt unverändert davon.").into());
        }
        // ratings: the best and the weakest of ours, by the match's own grades
        let eigene_noten: Vec<(usize, f32)> = res.ratings.iter().copied()
            .filter(|(p, _)| eigene_xi.contains(p) || res.minutes.iter().any(|m| m.0 == *p)).collect();
        if let Some(&(p, note)) = eigene_noten.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
            if note >= 7.5 {
                positiv.push(format!("{} {:.1} — {}", self.world.players[p].name, note,
                    tt("the outstanding performer.", "der herausragende Spieler.")));
            }
        }
        if let Some(&(p, note)) = eigene_noten.iter().min_by(|a, b| a.1.total_cmp(&b.1)) {
            if note <= 5.8 && gf <= ga {
                negativ.push(format!("{} {:.1} — {}", self.world.players[p].name, note,
                    tt("well below his level; his side of the pitch suffered.", "weit unter seinem Niveau; seine Seite litt darunter.")));
            }
        }
        // the big chance that got away (highest-xG miss of ours)
        if gf <= ga {
            if let Some(s) = res.schuesse.iter().filter(|s| s.side == eigene && s.aus != crate::statistik::TOR)
                .max_by_key(|s| s.xg) {
                if s.xg >= 450 {
                    negativ.push(format!("{} {}' (xG {:.2}) — {}", self.world.players[s.pid].name, s.min,
                        s.xg as f32 / 1000.0,
                        tt("the chance that had to be the goal.", "die Chance, die das Tor sein musste.")));
                }
            }
        }
        if positiv.is_empty() { positiv.push(tt("The team stayed in the game until the end.", "Das Team blieb bis zum Ende im Spiel.").into()); }
        if negativ.is_empty() { negativ.push(tt("Little to criticise — keep the standards.", "Wenig zu kritisieren — Maßstab halten.").into()); }
        let erk = Erklaerung { szenario: szenario.into(), positiv, negativ, tag: self.abs() };
        self.geschehen.erklaerung = Some(erk.clone());
        let fakt = format!("{} {}:{} {} — {}", self.club().name, gf, ga, opp_name, szenario);
        let wichtig = if derby || szenario.contains("Comeback") || spaet_a || spaet_f { 2 } else { 1 };
        let id = self.welt_ereignis("spiel", 1, wichtig, None, Some(opp), fakt);
        self.welt_aufloesen(id, 1, "gespielt");
        // x/media tell it in social.rs from this explanation; fans and board
        // consume the same record here (mood follows the fact, not a meter)
        let stimmung = if gf > ga { (0.5, 0.25, 0.25) } else if gf < ga { (-0.5, -0.25, -0.25) } else { (0.0, 0.0, 0.0) };
        self.kanal_reaktion(id, &["fans", "board", "media"], stimmung);
        self.welt_kanal(id, "x");
        erk
    }
    pub fn letzte_erklaerung(&self) -> Option<(String, Vec<String>, Vec<String>)> {
        self.geschehen.erklaerung.as_ref().map(|e| (e.szenario.clone(), e.positiv.clone(), e.negativ.clone()))
    }
    /// Full-screen press conference only when it matters.
    pub fn presse_gross(&self, derby: bool) -> bool {
        derby || self.geschehen.erklaerung.as_ref().is_some_and(|e| e.tag == self.abs()
            && (e.szenario.contains("Derby") || e.szenario.contains("Comeback") || e.szenario.contains("Late") || e.szenario.contains("Spät")))
    }

    // ------------------------------------------------------------ dialog
    /// A conversation with a REAL actor: the star's actual agent (berater.rs),
    /// the sitting president (praesidium.rs), a medien.rs journalist, the
    /// unhappiest player, the next opponent's manager, or the sporting
    /// director of the club whose job is open. Anti-farm: a cooldown per
    /// actor+topic, and the full press conference only for big occasions.
    /// The actor remembers your last choice and says so.
    pub fn dialog_start(&mut self, art: &str) -> Result<String, String> {
        self.social_an();
        if self.geschehen.dialog.is_some() {
            return Err(tt("A conversation is already open.", "Ein Gespräch ist schon offen.").into());
        }
        let farbe = self.club().c1;
        // press gate: the full conference is for big matches / big facts only
        if art == "presse" {
            let derby = self.next_match().is_some_and(|f| {
                let opp = if f.h == self.own { f.a } else { f.h };
                self.derby_info(opp).is_some()
            });
            let gross_fakt = self.geschehen.ereignisse.iter().rev()
                .any(|e| e.wichtig >= 2 && self.abs().saturating_sub(e.tag) <= 7
                    && matches!(e.art.as_str(), "takeover" | "krise" | "ffp" | "geruecht" | "protest"));
            if !self.presse_gross(derby) && !gross_fakt {
                return Err(tt("No big occasion for a full press conference. A short interview will do.",
                              "Kein großer Anlass für eine volle Pressekonferenz. Ein kurzes Interview reicht.").into());
            }
        }
        let (j_idx, j_name, j_blatt, j_haltung) = if matches!(art, "presse" | "interview_vor" | "interview_nach") {
            let (j, n, b, h) = self.presse_journalist(); (j as i32, n, b, h)
        } else { (-1, String::new(), String::new(), 0.0) };
        let j_meter = (55.0 + j_haltung / 4.0).clamp(15.0, 90.0);
        let j_stil = if j_idx >= 0 {
            match self.me.journalisten.get(j_idx as usize).map(|x| x.1).unwrap_or(0) {
                1 => "boulevard", 2 => "fan-nah", 3 => "kritisch", _ => "serioes",
            }.to_string()
        } else { String::new() };
        let j_rolle = |basis: &str| if j_blatt.is_empty() { basis.to_string() } else { format!("{basis} · {j_blatt}") };

        // (partner, rolle, text, meter_label, meter, ziel, aktor, thema, spieler, verein, persona, sperr_tage)
        let (partner, rolle, text, meter_label, meter, ziel, aktor, thema, spieler, verein, persona, sperre):
            (String, String, String, String, f32, String, String, String, Option<usize>, Option<usize>, String, u32) = match art {
            "agent" => {
                // the best player who actually has an agent — that agent, by name
                let p = self.squad().into_iter()
                    .filter(|&p| crate::berater::person(&self.world.players[p]).is_some())
                    .max_by(|&a, &b| self.world.players[a].ovr.partial_cmp(&self.world.players[b].ovr).unwrap_or(std::cmp::Ordering::Equal))
                    .or_else(|| self.squad().into_iter().max_by(|&a, &b| self.world.players[a].ovr.partial_cmp(&self.world.players[b].ovr).unwrap_or(std::cmp::Ordering::Equal)));
                let Some(p) = p else { return Err(tt("No player to talk about.", "Kein Spieler für ein Gespräch.").into()) };
                let pl = self.world.players[p].clone();
                let (agent, agentur) = crate::berater::person(&pl)
                    .unwrap_or_else(|| (pl.name.clone(), tt("the player himself", "der Spieler selbst").into()));
                let typ = crate::berater::TYPEN[crate::berater::typ(&pl)];
                let rel = self.berater_beziehung(p);
                let geruecht = self.geschehen.ereignisse.iter().rev()
                    .any(|e| e.art == "geruecht" && e.spieler == Some(p) && !e.aufgeloest);
                (agent.clone(),
                 format!("{} {} · {agentur}", tt("Agent of", "Berater von"), pl.name),
                 if geruecht {
                     format!("{} {} {}", tt("Coach, the rumours about", "Trainer, die Gerüchte um"), pl.name,
                         tt("are not coming from us. But they are not hurting his price either.", "kommen nicht von uns. Aber sie schaden seinem Preis auch nicht."))
                 } else {
                     format!("{} {} {}", tt("Coach, my client", "Trainer, mein Klient"), pl.name,
                         tt("is happy here — but happiness has a price. Other clubs are calling.", "ist hier glücklich — aber Glück hat einen Preis. Andere Klubs rufen an."))
                 },
                 tt("Patience", "Geduld").into(),
                 (58.0 + rel * 9.0 + (pl.morale - 50.0) / 5.0).clamp(10.0, 95.0),
                 "vertrag".into(), format!("agent:{agent}"), "vertrag".into(), Some(p), None, typ.into(), 14)
            }
            "board" => {
                self.board_mem_an();
                let pres = self.board_personen(self.own).into_iter().next()
                    .unwrap_or(crate::praesidium::Person { name: tt("The president", "Der Präsident").into(), rolle: 0, haltung: "geduldig".into() });
                let sent = ((self.fans_eff() + self.media) / 2.0).round();
                let letzte = self.geschehen.board_mem.iter().find(|m| m.name == pres.name)
                    .and_then(|m| m.erinnerungen.last()).map(|e| e.1.clone());
                (pres.name.clone(),
                 format!("{} · {}", tt("President", "Präsident"), pres.haltung),
                 match letzte {
                     Some(f) => format!("{} {f} {} {}%. {}", tt("We have not forgotten:", "Wir haben nicht vergessen:"),
                         tt("Fans and media sit around", "Fans und Medien liegen bei"), sent,
                         tt("Convince us the project is on track.", "Überzeugen Sie uns, dass das Projekt auf Kurs ist.")),
                     None => format!("{} {}%. {}", tt("We read the mood out there — fans and media sit around", "Wir lesen die Stimmung — Fans und Medien liegen bei"), sent,
                         tt("Convince us the project is on track.", "Überzeugen Sie uns, dass das Projekt auf Kurs ist.")),
                 },
                 tt("Trust", "Vertrauen").into(),
                 (self.person_stimmung(&pres)).clamp(5.0, 98.0),
                 "vertrauen".into(), format!("board:{}", pres.name), "vertrauen".into(), None, Some(self.own), pres.haltung.clone(), 14)
            }
            "spieler" => {
                // the player who most needs the talk: unhappiest, else the star
                self.psyche_an();
                let p = self.squad().into_iter()
                    .min_by(|&a, &b| (self.world.players[a].morale + self.world.players[a].ps.bez / 2.0)
                        .partial_cmp(&(self.world.players[b].morale + self.world.players[b].ps.bez / 2.0)).unwrap_or(std::cmp::Ordering::Equal));
                let Some(p) = p else { return Err(tt("No player to talk to.", "Kein Spieler für ein Gespräch.").into()) };
                let pl = self.world.players[p].clone();
                let persona_wort = crate::world::personas_t()[(pl.persona as usize) % 5].to_string();
                (pl.name.clone(),
                 format!("{} · {persona_wort}", pl.pos),
                 if pl.morale < 45.0 {
                     tt("Coach, can we talk? I do not feel like part of this any more.", "Trainer, können wir reden? Ich fühle mich nicht mehr als Teil davon.").into()
                 } else {
                     tt("You wanted to see me, coach?", "Sie wollten mich sehen, Trainer?").into()
                 },
                 tt("Trust", "Vertrauen").into(),
                 (50.0 + (pl.morale - 50.0) / 2.0 + pl.ps.bez / 3.0).clamp(5.0, 98.0),
                 "kabine".into(), format!("spieler:{p}"), "vertrauen".into(), Some(p), None,
                 crate::berater::TYPEN[0].to_string(), 14)
            }
            "rivale" => {
                let Some(f) = self.next_match() else {
                    return Err(tt("No next opponent to face.", "Kein nächster Gegner.").into());
                };
                let opp = if f.h == self.own { f.a } else { f.h };
                let pers = self.klub_persoenlichkeit(opp);
                let derby = self.derby_info(opp).is_some();
                (pers.manager.clone(),
                 format!("{} {} · {}", tt("Manager of", "Trainer von"), self.world.clubs[opp].name,
                     crate::verhandlung::charakter_wort(pers.charakter)),
                 if derby {
                     tt("Derby week. Your fans, my fans — and one of us goes quiet on Monday.", "Derbywoche. Ihre Fans, meine Fans — und einer von uns wird am Montag still.").into()
                 } else {
                     format!("{} {}", tt("We meet soon. I have watched your team —", "Wir treffen uns bald. Ich habe Ihr Team gesehen —"),
                         tt("and I know exactly where it hurts.", "und ich weiß genau, wo es wehtut."))
                 },
                 tt("Respect", "Respekt").into(),
                 if derby { 38.0 } else { 52.0 },
                 "rivale".into(), format!("trainer:{opp}"), "duell".into(), None, Some(opp), pers.charakter.into(), 14)
            }
            "interview_vor" => (j_name.clone(), j_rolle(tt("Pre-match interview", "Interview vor dem Spiel")),
                tt("Big match coming up. Are you feeling the pressure, or is this where you thrive?", "Großes Spiel steht an. Spüren Sie den Druck — oder blühen Sie hier auf?").into(),
                tt("Composure", "Gelassenheit").into(), j_meter, "presse".into(),
                format!("journalist:{j_idx}"), "vor".into(), None, None, j_stil.clone(), 3),
            "interview_nach" => {
                let sz = self.geschehen.erklaerung.as_ref().map(|e| e.szenario.clone()).unwrap_or_else(|| tt("That match", "Dieses Spiel").into());
                (j_name.clone(), j_rolle(tt("Post-match interview", "Interview nach dem Spiel")),
                 format!("{sz}. {}", tt("Your verdict, coach — and no clichés, please.", "Ihr Fazit, Trainer — und bitte keine Floskeln.")),
                 tt("Composure", "Gelassenheit").into(), j_meter, "presse".into(),
                 format!("journalist:{j_idx}"), "nach".into(), None, None, j_stil.clone(), 3)
            }
            "job" => {
                // the club whose job is actually open for you, else the biggest
                // vacant post, else the biggest club that could want you
                let ziel_klub = self.mgr.bewerbungen.iter().find(|b| b.frei).map(|b| b.club)
                    .or_else(|| self.mgr.bewerbungen.first().map(|b| b.club))
                    .or_else(|| (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.clubs[c].manager == "Interimstrainer")
                        .max_by(|&a, &b| self.world.clubs[a].rep.partial_cmp(&self.world.clubs[b].rep).unwrap_or(std::cmp::Ordering::Equal)))
                    .or_else(|| (0..self.world.clubs.len()).filter(|&c| c != self.own)
                        .max_by(|&a, &b| self.world.clubs[a].rep.partial_cmp(&self.world.clubs[b].rep).unwrap_or(std::cmp::Ordering::Equal)));
                let Some(c) = ziel_klub else { return Err(tt("No club to talk to.", "Kein Klub für ein Gespräch.").into()) };
                let pers = self.klub_persoenlichkeit(c);
                let sd = self.board_personen(c).into_iter().nth(1)
                    .unwrap_or(crate::praesidium::Person { name: tt("The sporting director", "Der Sportdirektor").into(), rolle: 1, haltung: pers.persona.into() });
                (sd.name.clone(),
                 format!("{} {} · {}", tt("Sporting director,", "Sportdirektor,"), self.world.clubs[c].name,
                     crate::inhalt::t(&format!("tm.persona.{}", pers.persona))),
                 format!("{} {} {}", tt("Why you? At", "Warum Sie? Bei"), self.world.clubs[c].name,
                     tt("we do not hire names, we hire a project. Sell us yours in one breath.", "stellen wir keine Namen ein, sondern ein Projekt. Verkaufen Sie uns Ihres in einem Atemzug.")),
                 tt("Impression", "Eindruck").into(), 50.0, "job".into(),
                 format!("job:{c}"), "bewerbung".into(), None, Some(c), pers.persona.into(), 14)
            }
            "presse" => (j_name.clone(), j_rolle(tt("Press conference", "Pressekonferenz")),
                tt("Coach, the rumours won't stop. Is your best player staying — yes or no?", "Trainer, die Gerüchte hören nicht auf. Bleibt Ihr bester Spieler — ja oder nein?").into(),
                tt("Control of the room", "Kontrolle im Raum").into(), j_meter, "presse".into(),
                format!("journalist:{j_idx}"), "presse".into(), None, None, j_stil.clone(), 7),
            _ => return Err(tt("Unknown conversation.", "Unbekanntes Gespräch.").into()),
        };
        self.dialog_sperre_pruefen(&aktor, &thema, sperre)?;
        // he remembers your last choice with him — and opens with it
        let text = match self.dialog_erinnerung(&aktor) {
            Some(e) => format!("{e} {text}"),
            None => text,
        };
        let angebot = self.dialog_angebot_start(art, spieler, &persona, meter);
        let mut dialog = Dialog { art: art.into(), partner, rolle, text, meter_label, meter,
            runde: 1, runden: 3, optionen: dialog_optionen(art, 1), farbe, stimmung: 0.0, ziel,
            journalist: j_idx, aktor, thema, spieler, verein, persona,
            ausdruck: Self::dialog_ausdruck(meter).into(), angebot };
        // what he keeps mentioning is public; his exact line is not
        if dialog.angebot.is_some() {
            let keys: Vec<String> = dialog.angebot.as_ref().unwrap().karten.iter().map(|k| k.key.clone()).collect();
            let mut werte: Vec<(f32, String)> = keys.iter()
                .map(|k| (self.angebot_karten_wert(&dialog, k), k.clone())).collect();
            werte.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap_or(std::cmp::Ordering::Equal));
            dialog.angebot.as_mut().unwrap().gefordert =
                werte.into_iter().take(2).map(|x| x.1).collect();
        }
        self.geschehen.dialog = Some(dialog);
        Ok(tt("The conversation begins.", "Das Gespräch beginnt.").into())
    }
    pub fn dialog_stand(&self) -> Option<Dialog> { self.geschehen.dialog.clone() }
    pub fn dialog_wahl(&mut self, key: &str) -> Result<String, String> {
        let Some(mut d) = self.geschehen.dialog.clone() else { return Err(tt("No conversation open.", "Kein Gespräch offen.").into()) };
        if !d.optionen.iter().any(|o| o.0 == key) { return Err(tt("That answer is not available.", "Diese Antwort gibt es nicht.").into()); }
        // the choice is remembered against THIS actor and the fact it is about
        let ereignis = d.spieler.map(|p| self.ereignis_id_fuer("geruecht", Some(p))).unwrap_or(0);
        self.wahl_merken("dialog", &format!("{}:{key}", d.aktor), d.spieler, ereignis);
        if key == "deny" && matches!(d.art.as_str(), "presse" | "interview_vor" | "interview_nach") {
            // denying it in the press room is a denial like any other: same
            // memory, same single resolution path
            if let Some(e) = self.geschehen.ereignisse.iter().rev().find(|e| e.art == "geruecht" && !e.aufgeloest).cloned() {
                self.wahl_merken("geruecht", "deny", e.spieler, e.id);
                if let Some(p) = e.spieler {
                    if let Some(g) = self.me.geruechte.iter_mut().rev().find(|g| g.0 == p && !g.3) { g.3 = true; }
                }
            }
        }
        let mut delta = match key {
            "calm" | "honest" | "project" | "respect" => 12.0,
            "firm" | "ambition" | "deny" => 6.0,
            "joke" => 3.0,
            "attack" | "blame" => -14.0,
            "evade" | "ignore" => -8.0,
            _ => 0.0,
        };
        // personality reads the same words differently
        delta += match (d.persona.as_str(), key) {
            ("schlitzohr", "attack") => 6.0,          // a shark respects being called out
            ("schlitzohr", "calm" | "respect") => -4.0, // and smells weakness in softness
            ("familie", "respect" | "project") => 5.0,
            ("familie", "firm" | "attack") => -6.0,
            ("grossagentur", "ambition") => 5.0,
            ("serioes", "honest" | "project") => 4.0,
            ("serioes", "joke" | "evade") => -5.0,
            ("sparsam", "ambition") => -6.0,          // board/job: ambition sounds like spending
            ("sparsam", "project" | "honest") => 4.0,
            ("ehrgeizig", "ambition") => 6.0,
            ("ehrgeizig", "calm") => -3.0,
            ("geduldig", "calm" | "project") => 5.0,
            ("geduldig", "attack" | "firm") => -5.0,
            ("traditionell", "respect" | "project") => 5.0,
            ("traditionell", "joke") => -4.0,
            ("hardliner", "firm") => 4.0,             // rival manager respects a hard line
            ("hardliner", "attack") => -6.0,
            ("pragmatiker", "honest" | "calm") => 4.0,
            ("boulevard", "joke" | "attack") => 4.0,  // tabloid loves a scene
            ("boulevard", "evade") => -4.0,
            ("kritisch", "honest") => 6.0,
            ("kritisch", "evade" | "joke") => -6.0,
            ("fan-nah", "respect") => 5.0,
            _ => 0.0,
        };
        d.meter = (d.meter + delta).clamp(0.0, 100.0);
        d.stimmung += delta;
        d.ausdruck = Self::dialog_ausdruck(d.meter).into();
        if d.runde >= d.runden {
            self.geschehen.dialog = None;
            self.dialog_sperre_setzen(&d.aktor, &d.thema);
            let gut = d.meter >= 60.0;
            let (fans, medien, board) = match d.art.as_str() {
                "board" => (0.0, 0.0, if gut { 3.0 } else { -3.0 }),
                "agent" => (0.0, if gut { 1.0 } else { -1.0 }, if gut { 1.0 } else { -1.0 }),
                "job" => (0.0, if gut { 1.5 } else { -1.0 }, 0.0),
                "spieler" => (0.0, 0.0, 0.0),
                "rivale" => (if gut { 1.0 } else { -0.5 }, if gut { 1.0 } else { -1.0 }, 0.0),
                _ => (if gut { 1.5 } else { -1.5 }, if gut { 2.0 } else { -2.0 }, if gut { 1.0 } else { -1.0 }),
            };
            self.klima(fans, medien, board, tt("The conversation", "Das Gespräch"));
            if d.journalist >= 0 { self.journalist_haltung(d.journalist as usize, d.stimmung / 3.0); }
            if gut { self.kred(2.0); } else { self.kred(-2.0); }
            // the actor himself carries the outcome in his own memory
            match d.art.as_str() {
                "agent" => if let Some(p) = d.spieler {
                    self.berater_merken(p, if gut { 0.7 } else { -0.7 });
                    self.beziehung(p, if gut { 2.0 } else { -2.0 }, tt("Agent talks", "Beratergespräch"));
                },
                "board" => {
                    let fakt = format!("{}: {}", d.partner,
                        if gut { tt("the talk convinced him.", "das Gespräch überzeugte ihn.") }
                        else { tt("the talk did not convince him.", "das Gespräch überzeugte ihn nicht.") });
                    self.board_fakt(&fakt, "dialog", if gut { 2.5 } else { -2.5 });
                }
                "spieler" => if let Some(p) = d.spieler {
                    self.beziehung(p, if gut { 4.0 } else { -4.0 }, tt("The talk", "Das Gespräch"));
                    self.moral_wirkung(p, if gut { 3.0 } else { -3.0 }, 0, tt("The talk", "Das Gespräch"));
                },
                "job" => { self.mgr_rep = (self.mgr_rep + if gut { 1.0 } else { -0.5 }).clamp(5.0, 100.0); }
                _ => {}
            }
            let fakt = format!("{} ({}): {}", d.partner, d.rolle,
                if gut { tt("the conversation ended well.", "das Gespräch endete gut.") }
                else { tt("the conversation ended badly.", "das Gespräch endete schlecht.") });
            let id = self.welt_ereignis("dialog", 1, 1, d.spieler, d.verein, fakt);
            self.welt_aufloesen(id, 1, "gespraech");
            self.welt_kanal(id, "media");
            return Ok(if gut { tt("That landed well.", "Das kam gut an.").into() } else { tt("That did not land.", "Das kam nicht gut an.").into() });
        }
        d.runde += 1;
        d.text = dialog_folge(&d.art, d.runde, delta, d.meter, &d.partner);
        d.optionen = dialog_optionen(&d.art, d.runde);
        self.geschehen.dialog = Some(d);
        Ok(tt("They react…", "Sie reagieren…").into())
    }

    /// The opening table for agent/board talks: cards plus wage/years
    /// sliders, and privately what he wants (persona + context decide it).
    fn dialog_angebot_start(&self, art: &str, spieler: Option<usize>, persona: &str, meter: f32) -> Option<Angebot> {
        let karte = |key: &str, label: &str, detail: &str| AngebotKarte {
            key: key.into(), label: label.into(), detail: detail.into() };
        match art {
            "agent" => {
                let p = spieler?;
                let pl = &self.world.players[p];
                let geruecht = self.geschehen.ereignisse.iter().rev()
                    .any(|e| e.art == "geruecht" && e.spieler == Some(p) && !e.aufgeloest);
                let mut ziel = 18.0 + (pl.ovr - 70.0).max(0.0) * 0.8
                    + if geruecht { 12.0 } else { 0.0 }
                    + if pl.morale < 45.0 { 8.0 } else { 0.0 }
                    + match persona { "schlitzohr" => 14.0, "grossagentur" => 10.0,
                        "familie" => -6.0, _ => 0.0 };
                ziel = ziel.clamp(0.0, 60.0);
                let ziel_jahre = if pl.age >= 31 { 2 } else if persona == "familie" { 4 } else { 3 };
                Some(Angebot {
                    karten: vec![
                        karte("signing_bonus", tt("Signing bonus", "Handgeld"), tt("Cash now, FFP later", "Geld jetzt, FFP später")),
                        karte("release_clause", tt("Release clause", "Ausstiegsklausel"), tt("His door stays open", "Seine Tür bleibt offen")),
                        karte("role", tt("Key-player role", "Schlüsselrolle"), tt("Minutes promised in writing", "Minuten schriftlich versprochen")),
                        karte("loyalty", tt("Loyalty bonus", "Treuebonus"), tt("Paid for staying", "Bezahlt fürs Bleiben")),
                        karte("agent_fee", tt("Agent fee", "Beraterhonorar"), tt("You know how this works", "Sie wissen, wie das läuft")),
                        karte("image", tt("Image rights", "Bildrechte"), tt("His face, his money", "Sein Gesicht, sein Geld")),
                    ],
                    gewaehlt: vec![], gefordert: vec![], gehalt_pct: 10, jahre: 3,
                    gehalt_label: format!("{}: {}", pl.name, crate::world::money(pl.wage)),
                    ziel_pct: ziel.round() as i32, ziel_jahre, bewertung: meter,
                })
            }
            "board" => {
                let ziel: f32 = (if self.mensch.vorstand >= 70.0 { 15.0 }
                    else if self.mensch.vorstand >= 55.0 { 5.0 } else { -5.0 })
                    + match persona { "sparsam" => -10.0, "ehrgeizig" => 8.0, _ => 0.0 };
                Some(Angebot {
                    karten: vec![
                        karte("youth", tt("Youth pathway", "Jugendweg"), tt("Academy minutes, every week", "Akademie-Minuten, jede Woche")),
                        karte("wage_discipline", tt("Wage discipline", "Gehaltsdisziplin"), tt("Squad cost under control", "Kaderkosten unter Kontrolle")),
                        karte("sell_first", tt("Sell before we buy", "Erst verkaufen, dann kaufen"), tt("No net spend without sales", "Keine Nettoausgaben ohne Verkäufe")),
                        karte("cup_run", tt("Cup run", "Pokallauf"), tt("Silverware over rotation", "Titel statt Rotation")),
                        karte("ticket_freeze", tt("Ticket freeze", "Ticketpreise einfrieren"), tt("Fans first, gate second", "Fans zuerst, Einnahmen zweitens")),
                        karte("europe", tt("European push", "Europa-Offensive"), tt("Spend to climb", "Investieren, um zu steigen")),
                    ],
                    gewaehlt: vec![], gefordert: vec![], gehalt_pct: 0, jahre: 2,
                    gehalt_label: format!("{}: {}", tt("Your wage", "Ihr Gehalt"),
                        crate::world::money(self.trainergehalt(self.own))),
                    ziel_pct: ziel.round() as i32,
                    ziel_jahre: if self.mensch.vorstand >= 65.0 { 3 } else { 1 },
                    bewertung: meter,
                })
            }
            _ => None,
        }
    }

    /// How much a card is worth to THIS man (persona + context), 0..20.
    /// His wage demand in words (never the exact private number).
    pub fn angebot_forderung_wort(a: &Angebot) -> &'static str {
        match a.ziel_pct {
            x if x >= 35 => tt("a big rise", "ein großer Sprung"),
            x if x >= 20 => tt("a real rise", "eine echte Erhöhung"),
            x if x >= 8 => tt("a modest rise", "eine moderate Erhöhung"),
            x if x >= 0 => tt("about level", "etwa gleich"),
            _ => tt("a cut is on the table", "eine Kürzung liegt auf dem Tisch"),
        }
    }

    fn angebot_karten_wert(&self, d: &Dialog, key: &str) -> f32 {
        let persona = d.persona.as_str();
        if d.art == "agent" {
            let pl = d.spieler.map(|p| &self.world.players[p]);
            let alt = pl.map(|x| x.age).unwrap_or(26);
            let unzufrieden = pl.map(|x| x.morale < 45.0 || x.benched >= 3).unwrap_or(false);
            match key {
                "signing_bonus" => if persona == "schlitzohr" { 16.0 } else { 11.0 },
                "release_clause" => if persona == "grossagentur" { 16.0 } else if alt <= 24 { 13.0 } else { 6.0 },
                "role" => if unzufrieden { 17.0 } else { 8.0 },
                "loyalty" => if persona == "familie" { 16.0 } else if alt >= 30 { 12.0 } else { 7.0 },
                "agent_fee" => if persona == "schlitzohr" { 15.0 } else { 9.0 },
                "image" => if pl.map(|x| x.ovr >= 80.0).unwrap_or(false) { 13.0 } else { 5.0 },
                _ => 0.0,
            }
        } else {
            let quote = self.ffp_quote() * 100.0;
            let grenze = self.ffp_kaderkosten_grenze().map(|g| g * 100.0).unwrap_or(100.0);
            let fans_wuetend = self.fans_eff() < 45.0;
            match key {
                "youth" => if persona == "traditionell" { 16.0 } else { 10.0 },
                "wage_discipline" => if persona == "sparsam" { 18.0 } else if quote > grenze * 0.9 { 15.0 } else { 8.0 },
                "sell_first" => if persona == "sparsam" { 15.0 } else { 7.0 },
                "cup_run" => if persona == "ehrgeizig" { 15.0 } else { 9.0 },
                "ticket_freeze" => if fans_wuetend { 16.0 } else { 7.0 },
                "europe" => if persona == "ehrgeizig" { 17.0 } else if persona == "sparsam" { -6.0 } else { 8.0 },
                _ => 0.0,
            }
        }
    }

    /// Put an offer on the table: cards + wage slider + years slider. He
    /// judges the combination (not one button), counters by moving the
    /// sliders toward his line, and a good enough package closes the deal
    /// with real effects. Three rounds, like every dialog.
    pub fn dialog_angebot(&mut self, karten: Vec<String>, gehalt_pct: i32, jahre: i32) -> Result<String, String> {
        let Some(mut d) = self.geschehen.dialog.clone() else {
            return Err(tt("No conversation open.", "Kein Gespräch offen.").into()) };
        let Some(mut a) = d.angebot.clone() else {
            return Err(tt("This talk is not an offer.", "Dieses Gespräch ist kein Angebot.").into()) };
        let gueltig: Vec<String> = karten.into_iter()
            .filter(|k| a.karten.iter().any(|x| &x.key == k)).take(4).collect();
        a.gewaehlt = gueltig.clone();
        a.gehalt_pct = gehalt_pct.clamp(-20, 60);
        a.jahre = jahre.clamp(1, 5);
        // score the package: wage gap hurts most, years and cards close it,
        // an insulting wage poisons even good cards
        let lohn_luecke = (a.ziel_pct - a.gehalt_pct) as f32;
        let jahre_luecke = (a.ziel_jahre - a.jahre).abs() as f32;
        let karten_wert: f32 = gueltig.iter().map(|k| self.angebot_karten_wert(&d, k)).sum();
        let mut score = 62.0 - lohn_luecke.max(0.0) * 1.5 + (-lohn_luecke).max(0.0) * 0.4
            - jahre_luecke * 7.0 + karten_wert;
        if a.gehalt_pct < 0 && d.art == "agent" { score -= 18.0; }
        if gueltig.len() > 3 { score -= (gueltig.len() - 3) as f32 * 4.0; } // kitchen sink reads desperate
        score = score.clamp(0.0, 100.0);
        a.bewertung = score;
        let delta = (score - d.meter) * 0.55;
        d.meter = (d.meter + delta).clamp(0.0, 100.0);
        d.stimmung += delta;
        d.ausdruck = Self::dialog_ausdruck(d.meter).into();
        self.wahl_merken("dialog", &format!("{}:angebot:{}:{}:{}", d.aktor,
            gueltig.join("+"), a.gehalt_pct, a.jahre), d.spieler, 0);
        let letzte = d.runde >= d.runden;
        if score >= 78.0 || (letzte && score >= 70.0) {
            // deal: real effects, then the same ending every dialog gets
            self.geschehen.dialog = None;
            self.dialog_sperre_setzen(&d.aktor, &d.thema);
            let msg = self.angebot_abschluss(&d, &a);
            self.klima(0.5, 1.0, 1.5, tt("Deal agreed", "Deal vereinbart"));
            self.kred(2.0);
            let id = self.welt_ereignis("dialog", 1, 2, d.spieler, d.verein,
                format!("{}: {}", d.partner, msg.clone()));
            self.welt_aufloesen(id, 1, "deal");
            self.welt_kanal(id, "media"); self.welt_kanal(id, "x"); self.welt_kanal(id, "board");
            return Ok(msg);
        }
        if letzte {
            self.geschehen.dialog = None;
            self.dialog_sperre_setzen(&d.aktor, &d.thema);
            match d.art.as_str() {
                "agent" => if let Some(p) = d.spieler {
                    self.berater_merken(p, -0.8);
                    self.beziehung(p, -3.0, tt("No deal", "Kein Deal"));
                },
                "board" => self.board_fakt(tt("The offer did not convince the board.",
                    "Das Angebot überzeugte den Vorstand nicht."), "dialog", -2.5),
                _ => {}
            }
            self.klima(0.0, -1.0, -1.5, tt("No deal", "Kein Deal"));
            self.kred(-1.0);
            return Ok(tt("He pushes the paper back. No deal — not at these terms.",
                "Er schiebt das Papier zurück. Kein Deal — nicht zu diesen Bedingungen.").into());
        }
        // counter: he moves the sliders partway to his line and names the gap
        d.runde += 1;
        let luecke = if lohn_luecke > 8.0 {
            tt("The wage is the problem. Cards do not pay rent.", "Das Gehalt ist das Problem. Karten zahlen keine Miete.")
        } else if jahre_luecke >= 2.0 {
            tt("The length does not work for us.", "Die Laufzeit passt für uns nicht.")
        } else if karten_wert < 12.0 {
            tt("There is nothing on this table that speaks to us.", "Auf diesem Tisch spricht uns nichts an.")
        } else {
            tt("Closer. But not there yet.", "Näher dran. Aber noch nicht da.")
        };
        a.gehalt_pct = ((a.gehalt_pct as f32 + a.ziel_pct as f32) / 2.0).round() as i32;
        a.jahre = ((a.jahre + a.ziel_jahre) / 2).clamp(1, 5);
        d.text = format!("{} {} {} {}%, {} {}.", luecke,
            tt("Our line:", "Unsere Linie:"), tt("wage", "Gehalt"), a.gehalt_pct,
            a.jahre, tt("years. Your move.", "Jahre. Ihr Zug."));
        d.angebot = Some(a);
        self.geschehen.dialog = Some(d);
        Ok(tt("He counters…", "Er kontert…").into())
    }

    /// Apply an accepted offer for real.
    fn angebot_abschluss(&mut self, d: &Dialog, a: &Angebot) -> String {
        if d.art == "agent" {
            if let Some(p) = d.spieler {
                let name = self.world.players[p].name.clone();
                let pl = &mut self.world.players[p];
                pl.wage *= 1.0 + a.gehalt_pct as f64 / 100.0;
                let saison = self.world.season;
                pl.contract_end = pl.contract_end.max(saison + a.jahre as u32);
                if a.gewaehlt.iter().any(|k| k == "role") { pl.ps.rolle = pl.ps.rolle.min(2); }
                self.berater_merken(p, 0.9);
                self.beziehung(p, 4.0, tt("New contract", "Neuer Vertrag"));
                self.moral_wirkung(p, 4.0, 0, tt("New contract", "Neuer Vertrag"));
                if a.gewaehlt.iter().any(|k| k == "role") {
                    self.versprechen_geben(p, "rolle");
                }
                let msg = format!("{} {} {} {:+}%, {} {}.", name,
                    tt("signs:", "unterschreibt:"), tt("wage", "Gehalt"), a.gehalt_pct,
                    a.jahre, tt("years. Done deal.", "Jahre. Deal steht."));
                self.x_post_system("verein", format!("✍️ {msg}"), "saga", true);
                return msg;
            }
        }
        // board: your own deal — years, wage, and the promises you tabled
        let abs = self.abs();
        self.mensch.vertrag_bis = self.mensch.vertrag_bis.max(abs) + (a.jahre as u32) * 365;
        self.mgr_wage = self.trainergehalt(self.own) * (1.0 + a.gehalt_pct as f64 / 100.0);
        self.geschehen.unterschrift.clear();
        self.geschehen.unterschrift_bis = 0;
        let fakt = format!("{}: {:+}% {}, {} {}.", d.partner, a.gehalt_pct,
            tt("wage", "Gehalt"), a.jahre, tt("more years agreed.", "weitere Jahre vereinbart."));
        self.board_fakt(&fakt, "dialog", 3.0);
        for k in &a.gewaehlt {
            self.wahl_merken("board_zusage", k, None, 0);
        }
        let msg = format!("{} {:+}%, {} {}. {}", tt("Agreed:", "Vereinbart:"), a.gehalt_pct,
            a.jahre, tt("more years", "weitere Jahre"),
            tt("Sign it on the Contract page.", "Unterschreiben Sie es auf der Vertragsseite."));
        self.x_post_system("verein", format!("✍️ {} {}", self.coach,
            tt("stays. The project continues.", "bleibt. Das Projekt geht weiter.")), "saga", true);
        msg
    }

    // ---------------------------------------------------------- signature
    /// Sign the manager contract by hand (strokes of normalised points).
    /// Stored as evidence in the save; a new deal clears it and asks again.
    pub fn vertrag_unterschreiben(&mut self, striche: Vec<Vec<(f32, f32)>>) -> Result<String, String> {
        let punkte: usize = striche.iter().map(|s| s.len()).sum();
        if punkte < 8 {
            return Err(tt("That is not a signature yet — draw it properly.",
                "Das ist noch keine Unterschrift — zeichnen Sie sie richtig.").into());
        }
        let sauber: Vec<Vec<(f32, f32)>> = striche.into_iter().take(24)
            .map(|s| s.into_iter().take(400)
                .map(|(x, y)| (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))).collect())
            .filter(|s: &Vec<(f32, f32)>| s.len() >= 2).collect();
        if sauber.is_empty() {
            return Err(tt("That is not a signature yet — draw it properly.",
                "Das ist noch keine Unterschrift — zeichnen Sie sie richtig.").into());
        }
        self.geschehen.unterschrift = sauber;
        self.geschehen.unterschrift_tag = self.abs();
        self.geschehen.unterschrift_bis = self.mensch.vertrag_bis;
        self.wahl_merken("vertrag", "unterschrift", None, 0);
        Ok(tt("Signed. The ink is dry — the project is yours.",
            "Unterschrieben. Die Tinte ist trocken — das Projekt gehört Ihnen.").into())
    }
    pub fn vertrag_signiert(&self) -> bool {
        !self.geschehen.unterschrift.is_empty()
            && self.geschehen.unterschrift_bis == self.mensch.vertrag_bis
    }

    // ---------------------------------------------------------- contract
    pub fn vertrag_stand(&self) -> (String, String, String, Vec<String>) {
        let gehalt = self.trainergehalt(self.own);
        let bis = if self.mensch.vertrag_bis > self.abs() {
            let monate = (self.mensch.vertrag_bis - self.abs()) as f32 / 30.4;
            format!("{:.0} {}", monate, tt("months left", "Monate übrig"))
        } else { tt("running out", "läuft aus").into() };
        let mut klauseln = vec![];
        if self.v4.vertrag_bonus > 0.0 { klauseln.push(format!("{}: {}", tt("Goal bonus", "Zielbonus"), crate::world::money(self.v4.vertrag_bonus))); }
        if self.v4.vertrag_abfindung > 0.0 { klauseln.push(format!("{}: {:.0}%", tt("Severance", "Abfindung"), self.v4.vertrag_abfindung * 100.0)); }
        if klauseln.is_empty() { klauseln.push(tt("No special clauses yet.", "Noch keine Sonderklauseln.").into()); }
        (self.club().name.clone(), format!("{} / {}", crate::world::money(gehalt), tt("year", "Jahr")), bis, klauseln)
    }
    pub fn vertrag_aktion(&mut self, key: &str) -> Result<String, String> {
        let abs = self.abs();
        match key {
            "extend" => {
                if abs.saturating_sub(self.geschehen.vertrag_anfrage) < 30 && self.geschehen.vertrag_anfrage > 0 {
                    return Err(tt("You asked recently. Give it time.", "Sie haben kürzlich gefragt. Geben Sie dem Zeit.").into());
                }
                self.geschehen.vertrag_anfrage = abs;
                self.wahl_merken("vertrag", "extend", None, 0);
                if self.mensch.vorstand >= 55.0 {
                    self.mensch.vertrag_bis = self.mensch.vertrag_bis.max(abs) + 365;
                    self.klima(1.0, 1.0, 1.0, tt("Contract extended", "Vertrag verlängert"));
                    let id = self.welt_ereignis("vertrag", 1, 2, None, Some(self.own),
                        format!("{} {}", self.coach, tt("has extended his contract.", "hat seinen Vertrag verlängert.")));
                    self.welt_kanal(id, "x"); self.welt_kanal(id, "media"); self.welt_kanal(id, "board");
                    self.x_post_system("verein", format!("✍️ {} {}", self.coach, tt("stays. The project continues.", "bleibt. Das Projekt geht weiter.")), "saga", true);
                    Ok(tt("The board agreed: one more year.", "Der Vorstand stimmte zu: ein Jahr mehr.").into())
                } else {
                    self.klima(0.0, -1.0, -2.0, tt("Extension refused", "Verlängerung abgelehnt"));
                    Ok(tt("The board wants results first.", "Der Vorstand will erst Ergebnisse sehen.").into())
                }
            }
            "clause" => {
                self.wahl_merken("vertrag", "clause", None, 0);
                if self.mensch.vorstand >= 60.0 {
                    self.v4.vertrag_bonus = (self.trainergehalt(self.own) * 0.25).round();
                    Ok(tt("A goal bonus was written into your contract.", "Ein Zielbonus wurde in Ihren Vertrag geschrieben.").into())
                } else { Ok(tt("Not now, says the board.", "Nicht jetzt, sagt der Vorstand.").into()) }
            }
            "terminate" => {
                // Terminate/resign means resign: the one real path
                // (b4_ruecktritt — reputation, history, job market), not a chat.
                self.wahl_merken("vertrag", "terminate", None, 0);
                self.b4_ruecktritt()
            }
            _ => Err(tt("Unknown action.", "Unbekannte Aktion.").into()),
        }
    }
}

// ---------------------------------------------------------- text banks
// Fact-bound, personality-bound variants (Batch A template expansion).
// Every bank is picked through text_wahl with a per-account/outlet key, so
// the same voice never repeats itself until its whole bank has run.
// Placeholders: {name} {fakt} {conf} {quote} {szenario} {pos} {neg} {tage}

pub const INSIDER_ECHT: &[(&str, &str)] = &[
    ("🚨 {name} — talks are real, I am told. More soon. ({conf}/5 · {quote}% record) ⏳", "🚨 {name} — Gespräche sind echt, höre ich. Bald mehr. ({conf}/5 · {quote}% Trefferquote) ⏳"),
    ("{name}: the interest is concrete, not agent noise. Watch this space. ({conf}/5)", "{name}: Das Interesse ist konkret, kein Beraterrauschen. Dranbleiben. ({conf}/5)"),
    ("Hearing {name} is genuinely on the move list. Clubs are circling with intent. ({conf}/5 · {quote}%)", "Höre, {name} steht wirklich auf der Wechselliste. Klubs kreisen mit Absicht. ({conf}/5 · {quote}%)"),
    ("{name} update: contact has happened. This one has legs. ({conf}/5)", "{name}-Update: Kontakt gab es. Diese Geschichte hat Substanz. ({conf}/5)"),
    ("Don't sleep on {name}. The numbers being discussed are serious. ({conf}/5 · {quote}% record)", "Unterschätzt {name} nicht. Die Summen im Gespräch sind ernst. ({conf}/5 · {quote}% Trefferquote)"),
    ("{name} — my sources keep saying the same name. That usually means something. ({conf}/5)", "{name} — meine Quellen nennen immer denselben Namen. Das heißt meist etwas. ({conf}/5)"),
    ("Saga watch: {name}. Quiet now, loud later. ({conf}/5)", "Saga-Wache: {name}. Jetzt leise, später laut. ({conf}/5)"),
    ("{name} is wanted, and wanted properly. Expect movement. ({conf}/5 · {quote}%)", "{name} ist gefragt, und zwar richtig. Bewegung erwarten. ({conf}/5 · {quote}%)"),
];
pub const INSIDER_ZWEIFEL: &[(&str, &str)] = &[
    ("{name} — nothing concrete yet. Agents at work, as always. ({conf}/5 · {quote}% record)", "{name} — noch nichts Konkretes. Berater am Werk, wie immer. ({conf}/5 · {quote}% Trefferquote)"),
    ("{name} links? Smells like a contract lever from here. ({conf}/5)", "{name}-Gerüchte? Riecht von hier nach Vertragshebel. ({conf}/5)"),
    ("Cool it on {name}. No bid, no talks, just noise so far. ({conf}/5 · {quote}%)", "Abkühlen bei {name}. Kein Angebot, keine Gespräche, nur Rauschen. ({conf}/5 · {quote}%)"),
    ("{name}: every window, same story. I need more before I believe it. ({conf}/5)", "{name}: Jedes Fenster dieselbe Geschichte. Ich brauche mehr, bevor ich es glaube. ({conf}/5)"),
    ("Not buying the {name} story yet. The money does not add up. ({conf}/5)", "Kaufe die {name}-Geschichte noch nicht. Das Geld passt nicht. ({conf}/5)"),
    ("{name} — a name being shopped around, nothing more. For now. ({conf}/5 · {quote}% record)", "{name} — ein Name wird herumgereicht, mehr nicht. Vorerst. ({conf}/5 · {quote}% Trefferquote)"),
    ("If {name} moves, it will not be for the reasons in today's headlines. ({conf}/5)", "Wenn {name} geht, dann nicht aus den Gründen der heutigen Schlagzeilen. ({conf}/5)"),
    ("{name} rumour rating: smoke, no fire. ({conf}/5)", "{name}-Gerücht: Rauch, kein Feuer. ({conf}/5)"),
];
pub const SAGA_UPDATE: &[(&str, &str)] = &[
    ("Day {tage} of the {name} saga: still no denial that convinces anyone. 👀", "Tag {tage} der {name}-Saga: immer noch kein Dementi, das jemanden überzeugt. 👀"),
    ("{name} saga, day {tage}: the silence is doing the talking now.", "{name}-Saga, Tag {tage}: Das Schweigen spricht jetzt."),
    ("{tage} days on, {name} is still the name on every shortlist. This is not going away.", "{tage} Tage später ist {name} immer noch der Name auf jeder Liste. Das verschwindet nicht."),
    ("Saga check — {name}: no bid yet, but nobody is closing the door either. Day {tage}.", "Saga-Check — {name}: noch kein Angebot, aber niemand schließt die Tür. Tag {tage}."),
    ("{name}, day {tage}: fans refreshing, agents smiling, club saying nothing.", "{name}, Tag {tage}: Fans aktualisieren, Berater lächeln, der Klub sagt nichts."),
    ("The {name} story refuses to die. Day {tage} and counting. ⏳", "Die {name}-Geschichte stirbt nicht. Tag {tage} und weiter. ⏳"),
];
pub const PUNDIT_DENY: &[(&str, &str)] = &[
    ("Strong words from the manager. If he leaves now, this post comes back. 📌", "Klare Worte des Trainers. Geht er jetzt, kommt dieser Post zurück. 📌"),
    ("A denial that firm usually means one of two things. We will know soon.", "Ein so festes Dementi heißt meist eines von zwei Dingen. Bald wissen wir es."),
    ("He has nailed his colours to the mast. Brave — or he knows something we don't.", "Er hat sich festgelegt. Mutig — oder er weiß etwas, das wir nicht wissen."),
    ("Screenshot this. Denials age badly in this league.", "Screenshot machen. Dementis altern schlecht in dieser Liga."),
    ("The manager protects his player. The market will test that protection.", "Der Trainer schützt seinen Spieler. Der Markt wird diesen Schutz testen."),
    ("No wiggle room left in that statement. Respect the clarity, fear the consequences.", "Kein Spielraum in dieser Aussage. Respekt für die Klarheit, Angst vor den Folgen."),
];
pub const PUNDIT_CONFIRM: &[(&str, &str)] = &[
    ("He said the quiet part out loud. This saga just moved. 👀", "Er hat es offen gesagt. Diese Saga bewegt sich. 👀"),
    ("Confirming talks is a negotiation tactic and a headline in one. Clever or costly?", "Gespräche zu bestätigen ist Verhandlungstaktik und Schlagzeile in einem. Klug oder teuer?"),
    ("Once a manager admits admiration, the price goes up. Everyone knows the game now.", "Gibt ein Trainer Bewunderung zu, steigt der Preis. Jetzt kennen alle das Spiel."),
    ("That is not a denial, that is an invitation. The selling club just smiled.", "Das ist kein Dementi, das ist eine Einladung. Der verkaufende Klub lächelt gerade."),
    ("Honesty from the manager — refreshing, and it puts the board on the clock.", "Ehrlichkeit vom Trainer — erfrischend, und sie setzt den Vorstand unter Zeitdruck."),
    ("Talks confirmed. Now the only question is the number.", "Gespräche bestätigt. Jetzt ist nur noch die Zahl die Frage."),
];
pub const PUNDIT_GENERIC: &[(&str, &str)] = &[
    ("The manager has spoken. The timeline has opinions.", "Der Trainer hat gesprochen. Die Timeline hat Meinungen."),
    ("Measured words. The dressing room will have noted every syllable.", "Abgewogene Worte. Die Kabine hat jede Silbe notiert."),
    ("That is a manager who knows exactly which fires to feed and which to starve.", "Ein Trainer, der genau weiß, welche Feuer er füttert und welche er aushungert."),
    ("Nothing accidental in that post. Everything is positioning now.", "Nichts Zufälliges an diesem Post. Alles ist jetzt Positionierung."),
    ("The fans will love it, the board will parse it, rivals will screenshot it.", "Die Fans werden es lieben, der Vorstand wird es zerlegen, Rivalen machen Screenshots."),
    ("A small post with a long shadow. Watch the next team sheet.", "Ein kleiner Post mit langem Schatten. Auf die nächste Aufstellung achten."),
];
pub const FANS_REAKTION: &[(&str, &str)] = &[
    ("Our manager. That's the post. ❤️", "Unser Trainer. Mehr muss man nicht sagen. ❤️"),
    ("He gets it. He actually gets it. 🔊", "Er versteht es. Er versteht es wirklich. 🔊"),
    ("This is why we back him home and away.", "Deshalb stehen wir zuhause und auswärts hinter ihm."),
    ("Print it. Frame it. Sing it on Saturday.", "Ausdrucken. Einrahmen. Am Samstag singen."),
    ("The gaffer speaks, the away end answers. See you there.", "Der Trainer spricht, der Gästeblock antwortet. Wir sehen uns dort."),
    ("Trust the process, trust the man. 🤝", "Vertraut dem Prozess, vertraut dem Mann. 🤝"),
];
/// The stands quoting a big engine fact back (chain link fans → X).
pub const KETTE_FANS: &[(&str, &str)] = &[
    ("{fakt} This is our club. We stand behind it. ❤️", "{fakt} Das ist unser Klub. Wir stehen dahinter. ❤️"),
    ("{fakt} Heard it here first, singing it on Saturday. 🔊", "{fakt} Hier zuerst gehört, am Samstag singen wir es. 🔊"),
    ("{fakt} The away end approves this message.", "{fakt} Der Gästeblock genehmigt diese Nachricht."),
    ("{fakt} Whatever comes next, we are here. Home and away.", "{fakt} Was auch kommt, wir sind da. Zuhause und auswärts."),
    ("{fakt} Print it, frame it, put it on a banner.", "{fakt} Ausdrucken, einrahmen, aufs Banner damit."),
    ("{fakt} This is why you never write this club off.", "{fakt} Darum schreibt man diesen Klub nie ab."),
];
pub const KETTE_FANS_SAUER: &[(&str, &str)] = &[
    ("{fakt} We deserve better than this. Sort it out.", "{fakt} Wir verdienen Besseres. Bringt das in Ordnung."),
    ("{fakt} The stands are not happy. The banners will say the rest.", "{fakt} Die Ränge sind nicht glücklich. Die Banner sagen den Rest."),
    ("{fakt} How many times? The fans are keeping count.", "{fakt} Wie oft noch? Die Fans zählen mit."),
    ("{fakt} Loyalty is not a blank cheque. Answers, please.", "{fakt} Treue ist kein Blankoscheck. Antworten, bitte."),
    ("{fakt} We travel, we pay, we sing — and this is the return?", "{fakt} Wir reisen, wir zahlen, wir singen — und das ist die Gegenleistung?"),
    ("{fakt} Angry is not the word. Disappointed is worse.", "{fakt} Wütend ist nicht das Wort. Enttäuscht ist schlimmer."),
];
pub const MEDIA_MATCH: &[(&str, &str)] = &[
    ("📰 {szenario} — {fakt} {pos} {neg}", "📰 {szenario} — {fakt} {pos} {neg}"),
    ("📰 {fakt} The story of the day: {szenario}. {pos}", "📰 {fakt} Die Geschichte des Tages: {szenario}. {pos}"),
    ("📰 {szenario}. {fakt} What worked: {pos} What did not: {neg}", "📰 {szenario}. {fakt} Was lief: {pos} Was nicht: {neg}"),
    ("📰 Full-time verdict — {szenario}. {fakt} {neg}", "📰 Abpfiff-Fazit — {szenario}. {fakt} {neg}"),
    ("📰 {fakt} Behind the scoreline: {pos} {neg}", "📰 {fakt} Hinter dem Ergebnis: {pos} {neg}"),
    ("📰 {szenario} at full time. {fakt} The numbers and the noise agree for once. {pos}", "📰 {szenario} zum Abpfiff. {fakt} Zahlen und Lärm sind sich ausnahmsweise einig. {pos}"),
];
pub const PUNDIT_MATCH: &[(&str, &str)] = &[
    ("{szenario}. {neg} That is the bit the manager has to fix.", "{szenario}. {neg} Das muss der Trainer beheben."),
    ("Watch the positives first: {pos} Then ask about the rest.", "Erst die Positiven: {pos} Dann nach dem Rest fragen."),
    ("{szenario} — and the explanation is right there in the details. {pos}", "{szenario} — und die Erklärung steht in den Details. {pos}"),
    ("I keep coming back to this: {neg} It decided the afternoon.", "Ich komme immer wieder darauf zurück: {neg} Das entschied den Nachmittag."),
    ("{pos} If that becomes the habit, this team climbs. {szenario}.", "{pos} Wird das zur Gewohnheit, klettert dieses Team. {szenario}."),
    ("No hiding from it: {neg} The table does not care about excuses.", "Kein Verstecken: {neg} Die Tabelle interessiert sich nicht für Ausreden."),
];
/// Headlines per outlet personality for an engine fact: (outlet, bank).
pub const HEADLINE_OUTLET: &[(&str, &[(&str, &str)])] = &[
    ("boulevard", &[
        ("SHOCK AT THE CLUB: {fakt}", "SCHOCK BEIM KLUB: {fakt}"),
        ("{fakt} — and nobody saw it coming!", "{fakt} — und niemand sah es kommen!"),
        ("BOMBSHELL: {fakt}", "BOMBE: {fakt}"),
        ("{fakt} The fans are furious, the board is silent", "{fakt} Die Fans sind wütend, der Vorstand schweigt"),
    ]),
    ("qualitaet", &[
        ("{fakt}", "{fakt}"),
        ("What it means: {fakt}", "Was es bedeutet: {fakt}"),
        ("{fakt} — the context the club cannot escape", "{fakt} — der Kontext, dem der Klub nicht entkommt"),
        ("Analysis: {fakt}", "Analyse: {fakt}"),
    ]),
    ("regional", &[
        ("{fakt} — what it means for our club", "{fakt} — was es für unseren Klub bedeutet"),
        ("Local view: {fakt}", "Lokale Sicht: {fakt}"),
        ("{fakt} Supporters here deserve answers", "{fakt} Die Anhänger hier verdienen Antworten"),
        ("Our club, our story: {fakt}", "Unser Klub, unsere Geschichte: {fakt}"),
    ]),
    ("fan", &[
        ("{fakt} We need to talk about this.", "{fakt} Darüber müssen wir reden."),
        ("From the stands: {fakt}", "Von den Rängen: {fakt}"),
        ("{fakt} — the away end has questions", "{fakt} — der Gästeblock hat Fragen"),
        ("This club is ours: {fakt}", "Dieser Klub gehört uns: {fakt}"),
    ]),
    ("ticker", &[
        ("+++ {fakt} +++", "+++ {fakt} +++"),
        ("BREAKING: {fakt}", "EILMELDUNG: {fakt}"),
        ("{fakt} More to follow.", "{fakt} Mehr folgt."),
        ("Confirmed: {fakt}", "Bestätigt: {fakt}"),
    ]),
];
/// Body closers per outlet personality (the fact itself leads).
pub const BODY_OUTLET: &[(&str, &[(&str, &str)])] = &[
    ("boulevard", &[
        ("{fakt} Insiders say the dressing room is stunned, and the phones have not stopped since.", "{fakt} Insider sagen, die Kabine ist geschockt, und die Telefone stehen seitdem nicht still."),
        ("{fakt} One source called it \"the moment everything changed\". The club declined to comment.", "{fakt} Eine Quelle nannte es „den Moment, in dem sich alles änderte“. Der Klub lehnte einen Kommentar ab."),
        ("{fakt} Supporters flooded social media within minutes. This story is not finished.", "{fakt} Anhänger fluteten binnen Minuten die sozialen Medien. Diese Geschichte ist nicht zu Ende."),
        ("{fakt} Rivals are already circling. Expect a reaction before the weekend.", "{fakt} Rivalen kreisen bereits. Eine Reaktion vor dem Wochenende ist zu erwarten."),
    ]),
    ("qualitaet", &[
        ("{fakt} The numbers behind the decision matter as much as the headline: this is a structural story, not a one-day wonder.", "{fakt} Die Zahlen hinter der Entscheidung zählen so viel wie die Schlagzeile: eine strukturelle Geschichte, keine Eintagsfliege."),
        ("{fakt} It follows weeks of signals that, in hindsight, pointed one way. The club now has to show its working.", "{fakt} Es folgt auf Wochen von Signalen, die im Rückblick in eine Richtung zeigten. Der Klub muss jetzt seine Arbeit zeigen."),
        ("{fakt} Whether it proves wise depends on what happens next — and on who is accountable if it does not.", "{fakt} Ob es sich als weise erweist, hängt davon ab, was als Nächstes geschieht — und wer verantwortlich ist, wenn nicht."),
        ("{fakt} The board's room for manoeuvre narrows from here. Every next step will be read against this one.", "{fakt} Der Spielraum des Vorstands wird von hier enger. Jeder nächste Schritt wird an diesem gemessen."),
    ]),
    ("regional", &[
        ("{fakt} For supporters who have followed this club through leaner years, the question is simple: what happens to us now?", "{fakt} Für Anhänger, die diesen Klub durch magerere Jahre begleitet haben, ist die Frage einfach: Was wird jetzt aus uns?"),
        ("{fakt} Around the ground this morning, the mood was a mix of disbelief and grim familiarity.", "{fakt} Rund ums Stadion war die Stimmung heute Morgen eine Mischung aus Unglauben und düsterer Vertrautheit."),
        ("{fakt} Local businesses, season-ticket holders and the academy all feel the ripple from a day like this.", "{fakt} Lokale Geschäfte, Dauerkarteninhaber und die Akademie spüren alle die Wellen eines solchen Tages."),
        ("{fakt} The club belongs to this place. That is why a day like today lands differently here.", "{fakt} Der Klub gehört zu diesem Ort. Darum trifft ein Tag wie heute hier anders."),
    ]),
    ("fan", &[
        ("{fakt} We were here before the money and we will be here after it. But do not take that loyalty for granted.", "{fakt} Wir waren vor dem Geld da und werden nach ihm da sein. Aber nehmt diese Treue nicht als selbstverständlich."),
        ("{fakt} The banners on Saturday will tell you exactly how the stands feel about this.", "{fakt} Die Banner am Samstag werden euch genau sagen, wie die Ränge darüber denken."),
        ("{fakt} Sing louder, ask harder questions. That is the deal from our side.", "{fakt} Lauter singen, härtere Fragen stellen. Das ist der Deal von unserer Seite."),
        ("{fakt} Players come and go, owners come and go. The badge stays — and so do we.", "{fakt} Spieler kommen und gehen, Eigentümer kommen und gehen. Das Wappen bleibt — und wir auch."),
    ]),
    ("ticker", &[
        ("{fakt} Official confirmation received. Reaction to follow.", "{fakt} Offizielle Bestätigung erhalten. Reaktion folgt."),
        ("{fakt} Developing story.", "{fakt} Geschichte in Entwicklung."),
        ("{fakt} Club statement expected shortly.", "{fakt} Klubstatement in Kürze erwartet."),
        ("{fakt} No further details at this time.", "{fakt} Keine weiteren Details zu diesem Zeitpunkt."),
    ]),
];
/// Press questions bound to a recent engine fact ({fakt}).
pub const PRESS_FAKT_FRAGEN: &[(&str, &str)] = &[
    ("Coach, the headline everywhere is this: {fakt} Your reaction?", "Trainer, die Schlagzeile überall lautet: {fakt} Ihre Reaktion?"),
    ("{fakt} Did you see that coming, or were you as surprised as the rest of us?", "{fakt} Haben Sie das kommen sehen, oder waren Sie so überrascht wie wir alle?"),
    ("Fans are asking who is accountable here. {fakt} What do you say to them?", "Fans fragen, wer hier verantwortlich ist. {fakt} Was sagen Sie ihnen?"),
    ("{fakt} How does that change your plans for the coming weeks?", "{fakt} Wie verändert das Ihre Pläne für die kommenden Wochen?"),
    ("Some call it a turning point: {fakt} Do you agree?", "Manche nennen es einen Wendepunkt: {fakt} Stimmen Sie zu?"),
    ("{fakt} What did the dressing room make of it when the news broke?", "{fakt} Was machte die Kabine daraus, als die Nachricht kam?"),
    ("The board has been quiet since this broke: {fakt} Have they backed you privately?", "Der Vorstand ist seitdem still: {fakt} Hat er Sie privat gestützt?"),
    ("{fakt} Is there anything about that story you want to correct on the record?", "{fakt} Gibt es an dieser Geschichte etwas, das Sie offiziell korrigieren möchten?"),
    ("Rival managers are already commenting. {fakt} Does that noise reach your players?", "Rivalisierende Trainer kommentieren bereits. {fakt} Erreicht dieser Lärm Ihre Spieler?"),
    ("{fakt} If you could rewind one decision that led here, which would it be?", "{fakt} Wenn Sie eine Entscheidung zurückspulen könnten, die hierher führte, welche wäre es?"),
    ("Supporters paid good money this season. {fakt} Do they deserve an apology?", "Anhänger haben diese Saison gutes Geld gezahlt. {fakt} Verdienen sie eine Entschuldigung?"),
    ("{fakt} What is the very next step — today, not in theory?", "{fakt} Was ist der allererste Schritt — heute, nicht in der Theorie?"),
];

fn dialog_optionen(art: &str, runde: u8) -> Vec<(String, String)> {
    let o: Vec<(&str, &str, &str)> = match (art, runde) {
        ("agent", 1) => vec![("respect", "He is central to my project", "Er ist zentral für mein Projekt"), ("firm", "The contract is the contract", "Vertrag ist Vertrag"), ("evade", "Let's talk later", "Reden wir später")],
        ("agent", 2) => vec![("project", "Show him the project plan", "Projektplan zeigen"), ("ambition", "Promise ambition, not money", "Ambition versprechen, kein Geld"), ("attack", "Call the bluff", "Bluff aufdecken")],
        ("agent", _) => vec![("calm", "Shake hands on trust", "Per Handschlag: Vertrauen"), ("firm", "Final word: he stays", "Letztes Wort: Er bleibt"), ("ignore", "End the meeting", "Treffen beenden")],
        ("board", 1) => vec![("project", "Present the project", "Projekt vorstellen"), ("honest", "Own the problems", "Probleme eingestehen"), ("blame", "Blame the squad", "Kader beschuldigen")],
        ("board", 2) => vec![("ambition", "Ask for backing", "Rückendeckung fordern"), ("calm", "Ask for patience", "Um Geduld bitten"), ("attack", "Threaten to walk", "Mit Abgang drohen")],
        ("board", _) => vec![("respect", "Thank them, commit", "Danken und zusagen"), ("firm", "My way or no way", "Mein Weg oder keiner"), ("ignore", "Say nothing", "Nichts sagen")],
        ("job", 1) => vec![("project", "Pitch the project", "Projekt pitchen"), ("ambition", "Pitch ambition", "Ambition pitchen"), ("joke", "Break the ice", "Eis brechen")],
        ("job", 2) => vec![("honest", "Honest about weaknesses", "Ehrlich zu Schwächen"), ("firm", "Demand control", "Kontrolle fordern"), ("evade", "Dodge the question", "Frage ausweichen")],
        ("job", _) => vec![("respect", "Close with respect", "Respektvoll schließen"), ("ambition", "Close with fire", "Mit Feuer schließen"), ("ignore", "Shrug", "Schultern zucken")],
        ("spieler", 1) => vec![("respect", "You are part of my plan", "Du bist Teil meines Plans"), ("honest", "Honest: your form must rise", "Ehrlich: Deine Form muss steigen"), ("blame", "Blame his attitude", "Seine Einstellung beschuldigen")],
        ("spieler", 2) => vec![("project", "Show him his role", "Ihm seine Rolle zeigen"), ("ambition", "Promise him minutes", "Ihm Minuten versprechen"), ("evade", "Change the subject", "Thema wechseln")],
        ("spieler", _) => vec![("calm", "Shake hands, move on", "Handschlag, weiter"), ("firm", "Final word: earn it", "Letztes Wort: Verdien es dir"), ("ignore", "End the talk", "Gespräch beenden")],
        ("rivale", 1) => vec![("respect", "Respect, then rivalry", "Respekt, dann Rivalität"), ("firm", "We fear nobody", "Wir fürchten niemanden"), ("joke", "Mind games with a smile", "Psychospiele mit Lächeln")],
        ("rivale", 2) => vec![("honest", "Honest about his team", "Ehrlich über sein Team"), ("attack", "Attack his style", "Seinen Stil angreifen"), ("evade", "Give nothing away", "Nichts verraten")],
        ("rivale", _) => vec![("respect", "Shake hands", "Handschlag"), ("firm", "See you on the pitch", "Wir sehen uns auf dem Platz"), ("ignore", "Walk past him", "An ihm vorbeigehen")],
        (_, 1) => vec![("calm", "Stay calm and clear", "Ruhig und klar"), ("honest", "Be honest", "Ehrlich sein"), ("attack", "Attack the question", "Frage angreifen")],
        (_, 2) => vec![("deny", "Deny it flatly", "Klar dementieren"), ("joke", "Deflect with humour", "Mit Humor ablenken"), ("evade", "No comment", "Kein Kommentar")],
        (_, _) => vec![("respect", "Thank them and go", "Danken und gehen"), ("firm", "Last word is mine", "Letztes Wort gehört mir"), ("ignore", "Walk out", "Rausgehen")],
    };
    o.into_iter().map(|(k, en, d)| (k.into(), tt(en, d).into())).collect()
}
fn dialog_folge(art: &str, runde: u8, delta: f32, meter: f32, partner: &str) -> String {
    let gut = delta > 0.0;
    // the reaction follows the meter band, not just the last answer
    let band = if meter >= 70.0 { 2 } else if meter >= 42.0 { 1 } else { 0 };
    let name = partner.split_whitespace().next().unwrap_or(partner);
    match (art, runde, gut, band) {
        ("agent", 2, true, _) => tt("He softens. \"Show me this project of yours, then.\"", "Er wird weicher. „Dann zeigen Sie mir Ihr Projekt.“").into(),
        ("agent", 2, false, _) => tt("His smile thins. \"Careful, coach. Phones ring both ways.\"", "Sein Lächeln wird dünn. „Vorsicht, Trainer. Telefone klingeln in beide Richtungen.“").into(),
        ("agent", _, _, 2) => tt("A handshake is close. One more push.", "Ein Handschlag ist nah. Noch ein Schritt.").into(),
        ("agent", _, _, 0) => tt("He stands up. \"We will see what the summer brings.\"", "Er steht auf. „Wir sehen, was der Sommer bringt.“").into(),
        ("board", 2, true, _) => tt("Nods around the table. \"And what do you need from us?\"", "Nicken am Tisch. „Und was brauchen Sie von uns?“").into(),
        ("board", 2, false, _) => tt("Silence. The president folds his arms.", "Stille. Der Präsident verschränkt die Arme.").into(),
        ("board", _, _, 2) => tt("The room is with you. Close it.", "Der Raum ist bei Ihnen. Schließen Sie es ab.").into(),
        ("board", _, _, 0) => tt("\"Results, coach. Soon.\" The meeting is nearly over.", "„Ergebnisse, Trainer. Bald.“ Das Treffen ist fast vorbei.").into(),
        ("spieler", 2, true, _) => format!("{name} {}", tt("looks up. \"And where do I fit in that?\"", "schaut auf. „Und wo passe ich da hinein?“")),
        ("spieler", 2, false, _) => format!("{name} {}", tt("stares at the floor. \"Right. I see.\"", "starrt auf den Boden. „Verstehe. Alles klar.“")),
        ("spieler", _, _, 2) => tt("Shoulders drop, a small nod. He is back with you.", "Die Schultern sinken, ein kleines Nicken. Er ist wieder bei Ihnen.").into(),
        ("spieler", _, _, 0) => tt("He is already at the door in his head. One last chance.", "Im Kopf ist er schon an der Tür. Eine letzte Chance.").into(),
        ("rivale", 2, true, _) => tt("A thin smile. \"Careful, coach. Respect is not points.\"", "Ein dünnes Lächeln. „Vorsicht, Trainer. Respekt sind keine Punkte.“").into(),
        ("rivale", 2, false, _) => tt("His jaw tightens. The cameras love it.", "Sein Kiefer spannt sich. Die Kameras lieben es.").into(),
        ("rivale", _, _, 2) => tt("He offers a hand. The duel stays on the pitch.", "Er reicht die Hand. Das Duell bleibt auf dem Platz.").into(),
        ("rivale", _, _, 0) => tt("He turns away. This one is personal now.", "Er dreht sich weg. Das ist jetzt persönlich.").into(),
        ("job", 2, true, _) => tt("They lean in. \"And your weaknesses?\"", "Sie lehnen sich vor. „Und Ihre Schwächen?“").into(),
        ("job", 2, false, _) => tt("A glance is exchanged. \"Hm. Continue.\"", "Ein Blick wird gewechselt. „Hm. Weiter.“").into(),
        ("job", _, _, 2) => tt("You can feel it turning. Finish strong.", "Es dreht sich. Stark schließen.").into(),
        ("job", _, _, 0) => tt("The pen stops moving. One last chance.", "Der Stift hält an. Eine letzte Chance.").into(),
        (_, 2, true, _) => tt("The room settles. The next question comes softer.", "Der Raum beruhigt sich. Die nächste Frage kommt weicher.").into(),
        (_, 2, false, _) => tt("Cameras click faster. They smell blood.", "Kameras klicken schneller. Sie riechen Blut.").into(),
        (_, _, _, 2) => tt("You own the room now. Land it.", "Der Raum gehört Ihnen. Landen Sie es.").into(),
        (_, _, _, 0) => tt("One last question, shouted over the noise.", "Eine letzte Frage, über den Lärm gerufen.").into(),
        _ => tt("They react, and the talk moves on.", "Sie reagieren, und das Gespräch geht weiter.").into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") }
    #[test]
    fn dementi_dann_verkauf_wird_erinnert() {
        let mut c = karriere();
        c.social_an();
        let p = c.squad()[0];
        let ev = c.welt_ereignis("geruecht", 1, 2, Some(p), None, "rumour".into());
        c.geschehen.insider_stand.push((ev, true, 4)); // insider said real
        c.wahl_merken("x", "deny", Some(p), ev);
        let vorher = c.x_kredibilitaet();
        c.world.day += 7;
        c.verkauf_gedaechtnis(p);
        assert!(c.x_kredibilitaet() < vorher - 5.0);
        assert_eq!(c.geschehen.insider_treffer, 1);
        assert!(c.social.beitraege.iter().any(|b| b.autor == "insider"));
        // same fact in inbox and event record
        assert!(c.geschehen.ereignisse.iter().any(|e| e.art == "verkauf" && e.kanaele.contains(&"inbox".to_string())));
    }
    #[test]
    fn x_optionen_ignore_zuletzt_und_eigen_event() {
        let mut c = karriere();
        c.social_an();
        let id = c.social.beitraege.first().map(|b| b.id).unwrap_or(0);
        let o = c.x_optionen(id);
        assert_eq!(o.last().map(|x| x.0.as_str()), Some("ignore"));
        assert!(c.x_wahl(id, "ignore").is_ok());
        assert!(c.x_optionen(id).is_empty());
        assert!(c.x_eigen("rally_fans").is_ok());
        assert!(c.x_eigen("welcome").is_err()); // one statement a day
    }
    #[test]
    fn dialog_drei_runden_und_erklaerung() {
        let mut c = karriere();
        c.dialog_start("board").unwrap();
        for _ in 0..3 {
            let d = c.dialog_stand().unwrap();
            c.dialog_wahl(&d.optionen[0].0.clone()).unwrap();
        }
        assert!(c.dialog_stand().is_none());
        let mut res = MatchResult::default();
        res.h = c.own; res.a = (c.own + 1) % c.world.clubs.len(); res.hg = 2; res.ag = 1;
        res.events = vec![
            crate::world::MatchEvent { min: 10, side: 1, kind: 0, pid: 0, pid2: None },
            crate::world::MatchEvent { min: 70, side: 0, kind: 0, pid: 1, pid2: None },
            crate::world::MatchEvent { min: 88, side: 0, kind: 0, pid: 1, pid2: None },
        ];
        let e = c.spiel_erklaeren(&res, false);
        assert!(e.szenario.contains("Comeback") || e.szenario.contains("Late"));
        assert!(!e.positiv.is_empty() && !e.negativ.is_empty());
    }
    #[test]
    fn insider_kann_falsch_liegen_und_wird_einmal_gewertet() {
        let mut c = karriere();
        let p = c.squad()[0];
        // a hoax the insider called real: resolution counts a miss, once
        let ev = c.welt_ereignis("geruecht", -1, 2, Some(p), None, "hoax".into());
        c.geschehen.insider_stand.push((ev, true, 4));
        assert!(c.welt_aufloesen(ev, -1, "hoax_entlarvt"));
        assert_eq!(c.geschehen.insider_verfehlt, 1);
        assert_eq!(c.geschehen.insider_treffer, 0);
        assert!(!c.welt_aufloesen(ev, 1, "nochmal"), "settled once only");
        assert_eq!(c.geschehen.insider_verfehlt, 1);
        // stance comes from public signals only: same player, same answer
        // regardless of the hidden truth flag on the event
        let ev2 = c.welt_ereignis("geruecht", 1, 2, Some(p), None, "x".into());
        let a = c.insider_stand_berechnen(ev2, p);
        let ev3 = c.welt_ereignis("geruecht", -1, 2, Some(p), None, "y".into());
        let _ = ev3;
        assert_eq!(a, c.insider_stand_berechnen(ev2, p));
        assert!((1..=5).contains(&c.geruecht_vertrauen(p)));
    }
    #[test]
    fn dementi_gehalten_gibt_kredit_und_hoax_wird_entlarvt() {
        let mut c = karriere();
        c.social_an();
        let p = c.squad()[0];
        let ev = c.welt_ereignis("geruecht", -1, 2, Some(p), None, "hoax".into());
        c.geschehen.insider_stand.push((ev, true, 5));
        c.wahl_merken("x", "deny", Some(p), ev);
        let vorher = c.x_kredibilitaet();
        c.world.day += 46;
        c.wahl_aufloesung_tick();
        assert!(c.x_kredibilitaet() > vorher, "denial held: credit");
        assert_eq!(c.geschehen.insider_verfehlt, 1, "insider was wrong");
        let e = c.geschehen.ereignisse.iter().find(|e| e.id == ev).unwrap();
        assert!(e.aufgeloest && e.wahrheit == -1 && e.status == "hoax_entlarvt");
        // a second sweep judges nothing again
        let nach = c.x_kredibilitaet();
        c.wahl_aufloesung_tick();
        assert_eq!(c.x_kredibilitaet(), nach);
    }
    #[test]
    fn x_wahl_haengt_am_post_nicht_am_letzten_geruecht() {
        let mut c = karriere();
        c.social_an();
        let (p1, p2) = (c.squad()[0], c.squad()[1]);
        let ev1 = c.welt_ereignis("geruecht", 1, 2, Some(p1), None, "r1".into());
        let _ev2 = c.welt_ereignis("geruecht", 1, 2, Some(p2), None, "r2".into());
        c.x_post_system("insider", "post about p1".into(), "geruecht", true);
        let id = c.social.beitraege.first().unwrap().id;
        if let Some(b) = c.social.beitraege.first_mut() { b.spieler = Some(p1); b.ereignis = ev1; }
        c.x_wahl(id, "deny").unwrap();
        let w = c.geschehen.wahlen.iter().find(|w| w.art == "x" && w.key == "deny").unwrap();
        assert_eq!(w.spieler, Some(p1));
        assert_eq!(w.ereignis, ev1);
    }
    #[test]
    fn dedup_spiel_und_xg_echt() {
        let mut c = karriere();
        let mut res = MatchResult::default();
        res.h = c.own; res.a = (c.own + 1) % c.world.clubs.len();
        res.hg = 1; res.ag = 0; res.sh = 30.0; res.sa = 2.0; res.lh = 0.8; res.la = 1.9;
        let e = c.spiel_erklaeren(&res, false);
        let texte = format!("{:?} {:?}", e.positiv, e.negativ);
        assert!(texte.contains("0.8") && texte.contains("1.9"), "real xG lh/la: {texte}");
        assert!(!texte.contains("30"), "shot count is not xG");
        // a second, different match against the same opponent is its own fact
        res.hg = 0; res.ag = 2;
        c.spiel_erklaeren(&res, false);
        let spiele: Vec<_> = c.geschehen.ereignisse.iter().filter(|e| e.art == "spiel").collect();
        assert_eq!(spiele.len(), 2);
        assert!(spiele.iter().all(|e| e.aufgeloest));
    }
    #[test]
    fn textbank_rotiert_ohne_wiederholung() {
        let mut c = karriere();
        let mut gesehen = std::collections::HashSet::new();
        for _ in 0..INSIDER_ECHT.len() {
            let i = c.text_wahl("x:insider:echt", INSIDER_ECHT.len());
            assert!(gesehen.insert(i), "no repeat until the bank ran through");
        }
        // another account has its own bag
        let _ = c.text_wahl("x:pundit:deny", PUNDIT_DENY.len());
        assert!(c.geschehen.text_rotation.iter().any(|x| x.0 == "x:pundit:deny"));
    }
    #[test]
    fn dialog_echte_akteure_cooldown_und_presse_gate() {
        let mut c = karriere();
        // agent dialog faces the star's real agent, not "The agent"
        c.dialog_start("agent").unwrap();
        let d = c.dialog_stand().unwrap();
        assert!(d.aktor.starts_with("agent:") && d.spieler.is_some());
        assert!(!d.partner.is_empty() && d.partner != "The agent" && d.partner != "Der Berater");
        assert!(!d.ausdruck.is_empty());
        let partner = d.partner.clone();
        for _ in 0..3 { let d = c.dialog_stand().unwrap(); c.dialog_wahl(&d.optionen[0].0.clone()).unwrap(); }
        assert!(c.dialog_stand().is_none());
        // anti-farm: same actor+topic is locked now
        assert!(c.dialog_start("agent").is_err(), "cooldown per actor/topic");
        // choices were remembered against the actor and read back later
        assert!(c.geschehen.wahlen.iter().any(|w| w.art == "dialog" && w.key.starts_with("agent:")));
        c.world.day += 15;
        c.dialog_start("agent").unwrap();
        let d2 = c.dialog_stand().unwrap();
        assert_eq!(d2.partner, partner);
        assert!(d2.text.contains("Last time") || d2.text.contains("Letztes Mal"), "{}", d2.text);
        for _ in 0..3 { let d = c.dialog_stand().unwrap(); c.dialog_wahl(&d.optionen[0].0.clone()).unwrap(); }
        // board dialog faces the sitting president by name
        c.dialog_start("board").unwrap();
        let d = c.dialog_stand().unwrap();
        assert!(d.aktor.starts_with("board:"));
        assert_eq!(d.partner, c.board_personen(c.own)[0].name);
        for _ in 0..3 { let d = c.dialog_stand().unwrap(); c.dialog_wahl(&d.optionen[0].0.clone()).unwrap(); }
        assert!(c.dialog_start("board").is_err(), "board talk cannot be farmed");
        // player + rival manager dialogs exist with real partners
        c.dialog_start("spieler").unwrap();
        assert!(c.dialog_stand().unwrap().spieler.is_some());
        for _ in 0..3 { let d = c.dialog_stand().unwrap(); c.dialog_wahl(&d.optionen[0].0.clone()).unwrap(); }
        if c.next_match().is_some() {
            c.dialog_start("rivale").unwrap();
            let d = c.dialog_stand().unwrap();
            assert!(d.aktor.starts_with("trainer:") && d.verein.is_some());
            for _ in 0..3 { let d = c.dialog_stand().unwrap(); c.dialog_wahl(&d.optionen[0].0.clone()).unwrap(); }
        }
        // job dialog faces a named sporting director of a real club
        c.dialog_start("job").unwrap();
        let d = c.dialog_stand().unwrap();
        assert!(d.aktor.starts_with("job:") && d.verein.is_some() && !d.persona.is_empty());
        for _ in 0..3 { let d = c.dialog_stand().unwrap(); c.dialog_wahl(&d.optionen[0].0.clone()).unwrap(); }
        // full press conference needs a big occasion
        let mut c2 = karriere();
        assert!(c2.dialog_start("presse").is_err(), "no big match, no full press conference");
        c2.fakt_melden("takeover", 2, None, Some(c2.own), "Takeover!".into(), &["media"], (0.0, 0.0, 0.0));
        assert!(c2.dialog_start("presse").is_ok(), "big fact opens the press room");
        let d = c2.dialog_stand().unwrap();
        assert!(d.journalist >= 0 && d.aktor.starts_with("journalist:"));
    }
    #[test]
    fn fakt_melden_kanaele_und_artikel() {
        let mut c = karriere();
        c.social_an();
        let id = c.fakt_melden("sponsor", 2, None, Some(c.own),
            "A new sponsor deal was signed.".into(), &["x", "media", "fans", "board"], (1.0, 1.0, 1.0));
        let e = c.geschehen.ereignisse.iter().find(|e| e.id == id).unwrap().clone();
        assert!(e.aufgeloest && e.wahrheit == 1);
        for k in ["x", "media", "fans", "board"] { assert!(e.kanaele.contains(&k.to_string()), "{k}"); }
        assert!(c.social.beitraege.iter().any(|b| b.ereignis == id));
        assert!(c.feed.iter().any(|n| n.head.contains("sponsor") || n.text.contains("sponsor")));
        // consuming again tells nothing twice
        let posts = c.social.beitraege.len();
        c.kanal_reaktion(id, &["x", "media"], (0.0, 0.0, 0.0));
        assert_eq!(c.social.beitraege.len(), posts);
    }
    #[test]
    fn kette_voll_fuer_grosse_fakten_routine_bleibt_leise() {
        let mut c = karriere();
        c.social_an();
        // caller names one channel; a big own fact still chains in full
        let id = c.fakt_melden("krise", 2, None, Some(c.own),
            "Crisis meeting at the club.".into(), &["media"], (-1.0, 1.0, 0.0));
        let e = c.geschehen.ereignisse.iter().find(|e| e.id == id).unwrap().clone();
        for k in ["x", "media", "fans", "board", "inbox"] {
            assert!(e.kanaele.contains(&k.to_string()), "chain link {k}");
        }
        // every channel quotes the same fact
        assert!(c.social.beitraege.iter().any(|b| b.ereignis == id && b.text.contains("Crisis meeting")));
        assert!(c.social.beitraege.iter().any(|b| b.autor == "fans" && b.text.contains("Crisis meeting")));
        assert!(c.feed.iter().any(|n| n.text.contains("Crisis meeting")));
        assert!(c.inbox.iter().any(|m| m.title.contains("Crisis meeting")));
        assert!(c.geschehen.fan_seg.iter().any(|s| s.erinnerungen.iter().any(|x| x.1.contains("Crisis"))));
        // routine fact: only the named channel, no chain noise
        let posts = c.social.beitraege.len();
        let id2 = c.fakt_melden("sponsor", 1, None, Some(c.own),
            "A small sponsor renewed.".into(), &["media"], (0.0, 0.0, 0.0));
        let e2 = c.geschehen.ereignisse.iter().find(|e| e.id == id2).unwrap().clone();
        assert_eq!(e2.kanaele, vec!["media".to_string()]);
        assert_eq!(c.social.beitraege.len(), posts);
        // another club's big fact does not chain into our fans/board/inbox
        let fremd = (0..c.world.clubs.len()).find(|&x| x != c.own).unwrap();
        let id3 = c.fakt_melden("ffp", 2, None, Some(fremd),
            "Foreign FFP sanction.".into(), &["media"], (0.0, 0.0, 0.0));
        let e3 = c.geschehen.ereignisse.iter().find(|e| e.id == id3).unwrap().clone();
        assert_eq!(e3.kanaele, vec!["media".to_string()]);
    }
    #[test]
    fn markt_liest_dementi_und_ablehnung() {
        let mut c = karriere();
        let p = c.squad()[0];
        assert_eq!(c.markt_signal(p), 0.0);
        c.wahl_merken("x", "deny", Some(p), 0);
        assert!(c.markt_signal(p) < -0.3, "denial cools buyers");
        c.wahl_merken("angebot", "angebot_abgelehnt", Some(p), 0);
        assert!(c.markt_signal(p) < 0.0 && c.markt_signal(p) > -0.4, "newest word counts");
        let q = c.squad()[1];
        c.wahl_merken("x", "confirm", Some(q), 0);
        assert!(c.markt_signal(q) > 0.3, "confirmation heats the market");
    }
    #[test]
    fn erklaerung_liest_taktik_subs_noten_schuesse() {
        let mut c = karriere();
        let xi = c.squad()[..11].to_vec();
        let bank = c.squad()[11];
        let mut res = MatchResult::default();
        res.h = c.own; res.a = (c.own + 1) % c.world.clubs.len(); res.hg = 1; res.ag = 2;
        res.xi_h = xi.iter().map(|&p| ("ST".into(), p)).collect();
        res.shots = (18, 7); res.on_target = (4, 5); res.possession = 65;
        res.lh = 2.4; res.la = 1.1;
        res.ratings = xi.iter().map(|&p| (p, 6.5)).collect();
        res.ratings[0].1 = 8.1; res.ratings[1].1 = 5.4;
        res.minutes = xi.iter().map(|&p| (p, 90)).collect();
        res.events = vec![
            crate::world::MatchEvent { min: 60, side: 0, kind: 5, pid: xi[2], pid2: Some(bank) },
            crate::world::MatchEvent { min: 75, side: 0, kind: 0, pid: bank, pid2: None },
        ];
        res.schuesse = vec![crate::statistik::Schuss { min: 88, side: 0, pid: xi[3], xg: 720, aus: 0, art: 0, vor: None }];
        let e = c.spiel_erklaeren(&res, false);
        let alle = format!("{} {}", e.positiv.join(" | "), e.negativ.join(" | "));
        assert!(alle.contains("18:7"), "shots: {alle}");
        assert!(alle.contains("65%"), "possession: {alle}");
        assert!(alle.contains(&c.world.players[bank].name), "sub impact: {alle}");
        assert!(alle.contains("8.1") && alle.contains("5.4"), "ratings: {alle}");
        assert!(alle.contains("0.72"), "big chance: {alle}");
    }
    #[test]
    fn angebot_karten_slider_werden_bewertet_und_abgeschlossen() {
        // a rich package closes the agent deal and really changes the wage
        let mut c = karriere();
        c.dialog_start("agent").unwrap();
        let d = c.dialog_stand().unwrap();
        let a = d.angebot.clone().expect("agent talk has an offer table");
        assert_eq!(a.karten.len(), 6);
        // redesign ask/offer: two demanded cards are public, exact line is not
        assert_eq!(a.gefordert.len(), 2);
        assert!(a.gefordert.iter().all(|k| a.karten.iter().any(|x| &x.key == k)));
        assert!(!Career::angebot_forderung_wort(&a).is_empty());
        let p = d.spieler.unwrap();
        let lohn_vorher = c.world.players[p].wage;
        let msg = c.dialog_angebot(
            vec!["signing_bonus".into(), "role".into(), "loyalty".into()],
            55, a.ziel_jahre).unwrap();
        assert!(c.dialog_stand().is_none(), "deal closes the talk: {msg}");
        assert!(c.world.players[p].wage > lohn_vorher * 1.4, "wage slider applied");
        // an insulting package counters instead of closing, sliders move
        let mut c2 = karriere();
        c2.dialog_start("board").unwrap();
        let ziel = c2.dialog_stand().unwrap().angebot.unwrap().ziel_pct;
        c2.dialog_angebot(vec![], 60, 5).unwrap();
        let d2 = c2.dialog_stand().expect("board counters a greedy ask");
        assert_eq!(d2.runde, 2);
        assert!(d2.angebot.unwrap().gehalt_pct < 60, "counter moves toward his line {ziel}");
    }
    #[test]
    fn unterschrift_wird_gespeichert_und_neuer_deal_fragt_neu() {
        let mut c = karriere();
        assert!(!c.vertrag_signiert());
        assert!(c.vertrag_unterschreiben(vec![vec![(0.1, 0.5)]]).is_err(), "a dot is no signature");
        let strich: Vec<(f32, f32)> = (0..20).map(|i| (i as f32 / 20.0, 0.5 + (i as f32).sin() * 0.2)).collect();
        c.vertrag_unterschreiben(vec![strich]).unwrap();
        assert!(c.vertrag_signiert());
        // serde round-trip keeps the ink (save evidence)
        let json = serde_json::to_string(&c.geschehen).unwrap();
        let back: Geschehen = serde_json::from_str(&json).unwrap();
        assert_eq!(back.unterschrift.len(), 1);
    }
    #[test]
    fn x_post_spielerwahl_nur_wenn_thema_einen_hat() {
        let mut c = karriere();
        c.social_an();
        assert!(c.x_eigen_spieler("rally_fans").is_empty(), "no player, empty picker");
        assert!(c.x_eigen_spieler("dig_rival").is_empty());
        assert!(!c.x_eigen_spieler("praise_player").is_empty());
        let p = c.x_eigen_spieler("praise_player")[0].0;
        let name = c.world.players[p].name.clone();
        c.x_eigen_mit("praise_player", Some(p)).unwrap();
        assert!(c.social.beitraege.iter().any(|b| b.autor == "ich" && b.text.contains(&name)),
            "chosen player is named in the post");
        // injured topic without injured players stays empty
        for pl in c.world.players.iter_mut() { pl.inj = 0; }
        assert!(c.x_eigen_spieler("clarify_injury").is_empty());
    }
}
