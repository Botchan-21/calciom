//! Living actors (Batch B): the board and the fans are people/segments with
//! memory and personality, not one climate number; a club has ONE personality
//! (its rival manager + its board) that drives negotiation character and job
//! persona alike; a takeover can fail and the manager's stance matters; an
//! owner behaves by type. Everything reacts to facts from the one event
//! engine (ereignisse.rs) — kanal_reaktion feeds every fans/board fact here,
//! so the actors remember the same story X, media and inbox told.
use crate::ereignisse::tt;
use crate::game::{Action, Career};
use crate::mensch::zufall;
use crate::praesidium::Person;
use crate::rest3::PERSONA;
use serde::{Deserialize, Serialize};

/// One board person's memory: his stance toward the manager (−50…+50) and
/// the engine facts he has personally reacted to (newest last, capped).
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct BoardMem {
    pub name: String,
    pub rolle: u8,
    pub haltung: String,
    pub sikap: f32,
    pub erinnerungen: Vec<(u32, String, f32)>,
}

/// One fan segment (ultras | familie | casual) with its own mood and memory.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct FanSeg {
    pub key: String,
    pub stimmung: f32,
    pub erinnerungen: Vec<(u32, String, f32)>,
}

pub const FAN_SEGMENTE: [&str; 3] = ["ultras", "familie", "casual"];

/// The one club personality: negotiation character + job persona, derived
/// from the club's manager (rival) and its board — never from three hashes.
pub struct KlubPers {
    pub charakter: &'static str, // hardliner | fair | pragmatiker
    pub persona: &'static str,   // traditionell | ehrgeizig | sparsam | geduldig
    pub manager: String,
    pub board_haltung: &'static str,
    pub haerte: f32,
}

impl Career {
    /// The board's stance of a club: stable while the board sits, new after a
    /// takeover installs a new board (board_generation). The president of the
    /// own club carries exactly this stance (praesidium.rs).
    pub fn board_haltung_von(&self, c: usize) -> &'static str {
        let gen = if c == self.own { self.geschehen.board_generation } else { 0 };
        let cid = self.world.clubs[c].id.to_string();
        // generation 0 keeps the old vision seed: existing saves keep their board stance
        if gen == 0 {
            PERSONA[(zufall(&["2026", crate::id("vision"), &cid]) * 4.0) as usize % 4]
        } else {
            PERSONA[(zufall(&["2026", crate::id("vision"), &cid, &gen.to_string()]) * 4.0) as usize % 4]
        }
    }

    /// How hard the club's manager is at a table (−1 soft … +1 hard), from
    /// the real Trainer record (tags, idea, pressing, fame, persona); the
    /// name hash only breaks ties, so a new manager really changes behaviour.
    fn manager_haerte(&self, c: usize) -> (f32, String) {
        let cl = &self.world.clubs[c];
        if c == self.own { return (0.0, self.coach.clone()); } // you are not your own rival
        let mut h = 0.0f32;
        let mut name = cl.manager.clone();
        if let Some(t) = &cl.trainer {
            if !t.name.is_empty() { name = t.name.clone(); }
            let tag = |x: &str| t.tags.iter().any(|y| y == x);
            if tag(crate::id("defensivorientiert")) || tag(crate::id("kompakt")) || tag(crate::id("diszipliniert")) { h += 0.30; }
            if tag(crate::id("offensiv")) || tag(crate::id("gegenpressing")) { h -= 0.15; }
            if t.idee == "konter" || t.idee == "pragmatisch" { h += 0.20; }
            if t.idee == "ballbesitz" { h -= 0.10; }
            if t.pressing == "tief" { h += 0.15; }
            if t.pressing == "hoch" { h -= 0.10; }
            if t.fame >= 4 { h += 0.20; } // a big name does not fold at the table
            if t.fame <= 1 { h -= 0.10; }
            let p = t.persona.to_lowercase();
            if p.contains("hart") || p.contains("hard") || p.contains("streng") { h += 0.25; }
            if p.contains("ruhig") || p.contains("calm") || p.contains("diplomat") { h -= 0.20; }
        }
        // tie-breaker only (±0.2): two unknown managers still differ a little
        h += (zufall(&["manager_haerte", &name]) - 0.5) * 0.4;
        (h.clamp(-1.0, 1.0), name)
    }

    /// ONE personality per club: board stance + manager hardness decide both
    /// the negotiation character (club_charakter) and the job persona
    /// (persona_von / vision). Sack the rival manager and his club negotiates
    /// and hires differently from the next day.
    pub fn klub_persoenlichkeit(&self, c: usize) -> KlubPers {
        let board = self.board_haltung_von(c);
        let (mh, manager) = self.manager_haerte(c);
        let board_haerte = match board {
            "sparsam" => 0.35, "ehrgeizig" => 0.20, "traditionell" => 0.10, _ => -0.25, // geduldig
        };
        let haerte = (board_haerte + mh * 0.7).clamp(-1.0, 1.0);
        let charakter = if haerte > 0.45 { crate::id("hardliner") }
            else if haerte < -0.25 { crate::id("pragmatiker") } else { crate::id("fair") };
        // persona: the board leads, the manager pulls — an attacking big-name
        // coach makes even a patient board ambitious; a defensive pragmatist
        // makes an ambitious board count the money first.
        let mut score = [0.0f32; 4]; // traditionell, ehrgeizig, sparsam, geduldig
        score[PERSONA.iter().position(|p| *p == board).unwrap_or(3)] += 1.0;
        if mh < -0.25 { score[1] += 0.8; }        // attacking manager → ehrgeizig
        if mh > 0.45 { score[2] += 0.8; }         // hard/defensive → sparsam
        if mh > 0.1 && mh <= 0.45 { score[3] += 0.4; }
        if let Some(t) = &self.world.clubs[c].trainer {
            if t.fame >= 4 { score[1] += 0.5; }
            if t.idee == "ballbesitz" { score[0] += 0.3; }
        }
        let persona = PERSONA[score.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|x| x.0).unwrap_or(3)];
        KlubPers { charakter, persona, manager, board_haltung: board, haerte }
    }

    /// The three board people of any club. The own club's are the real
    /// praesidium people; another club's are generated once from its id +
    /// board generation, so a job talk faces named people, not "the board".
    pub fn board_personen(&self, c: usize) -> Vec<Person> {
        if c == self.own && self.praesidium.len() == 3 && self.praesidium_verein == self.club().id {
            return self.praesidium.clone();
        }
        let cid = self.world.clubs[c].id;
        let gen = if c == self.own { self.geschehen.board_generation } else { 0 };
        let nat = self.world.land_nat(self.world.clubs[c].league);
        let namen: Vec<&String> = self.world.players.iter().filter(|p| p.db && p.nat == nat).map(|p| &p.name).take(300).collect();
        let haltungen: Vec<&str> = crate::regeln::wert("praesidium", "personen.haltungen").as_array()
            .map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
        (0..3u8).map(|r| {
            let s = if gen == 0 { format!("praesidium:{cid}:{r}") } else { format!("praesidium:{cid}:{gen}:{r}") };
            let vor = namen.get((zufall(&[&s, "v"]) * namen.len().max(1) as f32) as usize)
                .and_then(|n| n.split_whitespace().next()).unwrap_or("Klaus");
            let nach = namen.get((zufall(&[&s, "n"]) * namen.len().max(1) as f32) as usize)
                .and_then(|n| n.split_whitespace().last()).unwrap_or("Becker");
            let haltung = if r == 0 { self.board_haltung_von(c).to_string() }
                else if haltungen.is_empty() { "geduldig".into() }
                else { haltungen[(zufall(&[&s, crate::id("h")]) * haltungen.len() as f32) as usize % haltungen.len()].to_string() };
            Person { name: format!("{vor} {nach}"), rolle: r, haltung }
        }).collect()
    }

    // ------------------------------------------------------------ board memory
    /// Sync the memory with the sitting board: new people start neutral,
    /// people who left take their memory with them.
    pub fn board_mem_an(&mut self) {
        // fast path (called on every board fact): already synced
        if self.geschehen.board_mem.len() == 3 && self.praesidium.len() == 3
            && self.geschehen.board_mem.iter().all(|m| self.praesidium.iter().any(|p| p.name == m.name)) {
            return;
        }
        self.praesidium_an();
        let personen = self.praesidium.clone();
        self.geschehen.board_mem.retain(|m| personen.iter().any(|p| p.name == m.name));
        for p in &personen {
            if !self.geschehen.board_mem.iter().any(|m| m.name == p.name) {
                self.geschehen.board_mem.push(BoardMem { name: p.name.clone(), rolle: p.rolle,
                    haltung: p.haltung.clone(), sikap: 0.0, erinnerungen: vec![] });
            }
        }
    }
    pub fn board_sikap(&self, name: &str) -> f32 {
        self.geschehen.board_mem.iter().find(|m| m.name == name).map(|m| m.sikap).unwrap_or(0.0)
    }
    /// A fact reaches the board: each person reacts by role and stance and
    /// remembers it. Sporting director cares about transfers/results, the
    /// finance director about money facts, the president about everything.
    pub fn board_fakt(&mut self, fakt: &str, art: &str, stimmung: f32) {
        if stimmung == 0.0 && !matches!(art, "takeover" | "ffp" | "krise" | "ruecktritt" | "entlassung") { return; }
        self.board_mem_an();
        let tag = self.abs();
        for m in self.geschehen.board_mem.iter_mut() {
            let rolle_w = match (m.rolle, art) {
                (1, "zugang" | "verkauf" | "spiel" | "juwel" | "debuet" | "verletzung") => 1.4,
                (1, _) => 0.6,
                (2, "ffp" | "sponsor" | "takeover" | "vertrag") => 1.5,
                (2, _) => 0.5,
                _ => 1.0,
            };
            let haltung_w = match (m.haltung.as_str(), art) {
                ("sparsam", "ffp" | "sponsor" | "takeover") => 1.5,
                ("ehrgeizig", "spiel" | "preis") => 1.4,
                ("fanpraesident", "protest" | "verkauf") => 1.5,
                ("investor", "takeover" | "sponsor") => 1.4,
                ("traditionell", "juwel" | "debuet" | "verkauf") => 1.3,
                ("geduldig", _) if stimmung < 0.0 => 0.6,
                _ => 1.0,
            };
            let d = stimmung * rolle_w * haltung_w;
            m.sikap = (m.sikap + d).clamp(-50.0, 50.0);
            if d.abs() >= 0.3 || stimmung == 0.0 {
                m.erinnerungen.push((tag, fakt.to_string(), d));
                if m.erinnerungen.len() > 8 { m.erinnerungen.drain(..2); }
            }
        }
    }
    /// (name, role, stance, sikap, last remembered fact) per board person — UI.
    pub fn board_stand(&self) -> Vec<(String, u8, String, f32, String)> {
        self.board_personen(self.own).into_iter().map(|p| {
            let mem = self.geschehen.board_mem.iter().find(|m| m.name == p.name);
            (p.name.clone(), p.rolle, p.haltung.clone(),
             mem.map(|m| m.sikap).unwrap_or(0.0),
             mem.and_then(|m| m.erinnerungen.last()).map(|e| e.1.clone()).unwrap_or_default())
        }).collect()
    }

    // ------------------------------------------------------------ fan segments
    pub fn fan_seg_an(&mut self) {
        if self.geschehen.fan_seg.len() == 3 { return; }
        let basis = self.fans_eff();
        self.geschehen.fan_seg = FAN_SEGMENTE.iter().enumerate().map(|(i, k)| FanSeg {
            key: k.to_string(),
            stimmung: (basis + [4.0, 2.0, -2.0][i]).clamp(0.0, 100.0),
            erinnerungen: vec![],
        }).collect();
    }
    /// A fact reaches the stands: ultras burn for identity (sales of stars,
    /// takeovers, derbies, protests), families for academy/sponsors/prices,
    /// casuals for results and signings. Each segment remembers the fact.
    pub fn fan_fakt(&mut self, fakt: &str, art: &str, stimmung: f32) {
        if stimmung == 0.0 && !matches!(art, "takeover" | "protest") { return; }
        self.fan_seg_an();
        let tag = self.abs();
        for s in self.geschehen.fan_seg.iter_mut() {
            let w = match (s.key.as_str(), art) {
                ("ultras", "verkauf" | "takeover" | "protest" | "spiel") => 1.6,
                ("ultras", "sponsor" | "ffp") => 1.2,
                ("familie", "juwel" | "debuet" | "sponsor" | "preis") => 1.4,
                ("familie", "protest") => 0.5,
                ("casual", "spiel" | "zugang" | "preis") => 1.4,
                ("casual", "takeover" | "ffp") => 0.6,
                _ => 1.0,
            };
            let d = stimmung * w;
            s.stimmung = (s.stimmung + d).clamp(0.0, 100.0);
            if d.abs() >= 0.3 || stimmung == 0.0 {
                s.erinnerungen.push((tag, fakt.to_string(), d));
                if s.erinnerungen.len() > 8 { s.erinnerungen.drain(..2); }
            }
        }
    }
    /// (key, label, mood, last remembered fact) per segment — UI, both platforms.
    pub fn fan_seg_stand(&self) -> Vec<(String, String, f32, String)> {
        FAN_SEGMENTE.iter().map(|k| {
            let s = self.geschehen.fan_seg.iter().find(|x| x.key == *k);
            (k.to_string(),
             tt(match *k { "ultras" => "Ultras", "familie" => "Families", _ => "Casual fans" },
                match *k { "ultras" => "Ultras", "familie" => "Familien", _ => "Gelegenheitsfans" }).to_string(),
             s.map(|x| x.stimmung).unwrap_or_else(|| self.fans_eff()),
             s.and_then(|x| x.erinnerungen.last()).map(|e| e.1.clone()).unwrap_or_default())
        }).collect()
    }
    pub fn fan_seg_stimmung(&self, key: &str) -> f32 {
        self.geschehen.fan_seg.iter().find(|x| x.key == key).map(|x| x.stimmung).unwrap_or_else(|| self.fans_eff())
    }

    // ------------------------------------------------------------ daily actors
    /// Daily: segments drift slowly toward the overall mood (memory fades,
    /// it does not vanish), a protest erupts when the ultras boil over, and
    /// an owner behaves by his type once a month. Called from b4_tag.
    pub fn akteure_tag(&mut self) {
        if self.fired { return; }
        self.fan_seg_an();
        let ziel = self.fans_eff();
        for s in self.geschehen.fan_seg.iter_mut() {
            s.stimmung = (s.stimmung + (ziel - s.stimmung) * 0.01).clamp(0.0, 100.0);
        }
        self.protest_pruefen();
        self.owner_verhalten();
    }

    /// Protest reaches X, inbox and board — from the segment's memory, with
    /// a choice for the manager. Capped: at most one protest per 35 days.
    fn protest_pruefen(&mut self) {
        let abs = self.abs();
        if abs.saturating_sub(self.geschehen.protest_zuletzt) < 35 && self.geschehen.protest_zuletzt > 0 { return; }
        let ultras = self.fan_seg_stimmung("ultras");
        if self.protest_stufe() < 3 && ultras >= 25.0 { return; }
        self.geschehen.protest_zuletzt = abs.max(1);
        let grund = self.geschehen.fan_seg.iter().find(|s| s.key == "ultras")
            .and_then(|s| s.erinnerungen.iter().rev().find(|e| e.2 < 0.0)).map(|e| e.1.clone())
            .unwrap_or_else(|| tt("the run of results", "die Ergebniskrise").into());
        let fakt = format!("{} {}: {}", tt("Fan protest at", "Fanprotest bei"), self.club().name, grund);
        let id = self.fakt_melden("protest", 2, None, Some(self.own), fakt.clone(),
            &["x", "media", "fans", "board"], (-2.0, -1.5, -2.0));
        self.welt_kanal(id, "inbox");
        self.x_post_system("ultras", format!("🏴 {} — {}", tt("We were here before you. We will be here after. Answer us.", "Wir waren vor euch da. Wir bleiben nach euch. Antwortet uns."), grund), "saga", true);
        if let Some(b) = self.social.beitraege.first_mut() { b.ereignis = id; }
        self.msg(5, tt("Ultras", "Ultras"), tt("The ultras demand a meeting", "Die Ultras fordern ein Treffen"),
            &format!("{} {}", fakt, tt("Banners are up. How do you answer?", "Die Banner hängen. Wie antworten Sie?")),
            Action::Wahl { art: "fans_protest".into(), bezug: vec![], optionen: vec![
                ("meet".into(), tt("Meet the fan representatives", "Fanvertreter treffen").into()),
                ("promise".into(), tt("Promise change, in public", "Öffentlich Wandel versprechen").into()),
                ("ignore".into(), tt("Ignore the protest", "Protest ignorieren").into()),
            ] });
    }
    pub fn fans_protest_antwort(&mut self, key: &str) -> String {
        let ev = self.ereignis_id_fuer("protest", None);
        self.wahl_merken("fans", key, None, ev);
        match key {
            "meet" => {
                self.fan_fakt(tt("The manager met the ultras.", "Der Trainer traf die Ultras."), "protest", 3.0);
                self.klima(2.0, 0.5, -0.5, tt("Met the ultras", "Ultras getroffen"));
                tt("A long night, hard words — and a truce. The banners come down.", "Eine lange Nacht, harte Worte — und ein Waffenstillstand. Die Banner kommen runter.").into()
            }
            "promise" => {
                self.fan_fakt(tt("The manager promised change.", "Der Trainer versprach Wandel."), "protest", 1.5);
                self.klima(1.0, 1.0, 0.0, tt("Promised the fans change", "Fans Wandel versprochen"));
                tt("Your promise is on record now. They will quote it back.", "Ihr Versprechen steht jetzt im Protokoll. Sie werden es zitieren.").into()
            }
            _ => {
                self.fan_fakt(tt("The protest was ignored.", "Der Protest wurde ignoriert."), "protest", -2.5);
                self.klima(-2.0, -1.0, -1.0, tt("Ignored the protest", "Protest ignoriert"));
                tt("Silence. The next banner will be bigger.", "Schweigen. Das nächste Banner wird größer.").into()
            }
        }
    }

    // ------------------------------------------------------------ takeover stance
    /// The manager's public stance while a takeover circles — a real choice
    /// with effects on fans, board and the chance the deal completes.
    pub fn takeover_haltung_wahl(&mut self, key: &str) -> String {
        if self.v4.uebernahme == 0 { return tt("No takeover is running.", "Keine Übernahme läuft.").into(); }
        let ev = self.ereignis_id_fuer("takeover", None);
        self.geschehen.uebernahme_haltung = key.to_string();
        self.wahl_merken("takeover", key, None, ev);
        let name = self.v4.uebernahme_name.clone();
        match key {
            "welcome" => {
                self.fan_fakt(&format!("{name} {}", tt("was welcomed by the manager.", "wurde vom Trainer begrüßt.")), "takeover", -1.5);
                self.board_fakt(tt("The manager welcomed the investor.", "Der Trainer begrüßte den Investor."), "takeover", 2.0);
                self.klima(-1.0, 1.0, 2.0, tt("Welcomed the takeover", "Übernahme begrüßt"));
                self.x_post_system("ultras", tt("The manager rolls out the red carpet for money. Noted. 🏴", "Der Trainer rollt dem Geld den roten Teppich aus. Notiert. 🏴").into(), "saga", true);
                tt("You welcomed them. The board is pleased; the ultras are not.", "Sie haben sie begrüßt. Der Vorstand freut sich; die Ultras nicht.").into()
            }
            "resist" => {
                self.fan_fakt(tt("The manager resisted the takeover.", "Der Trainer widersetzte sich der Übernahme."), "takeover", 2.5);
                self.board_fakt(tt("The manager resisted the investor.", "Der Trainer widersetzte sich dem Investor."), "takeover", -2.5);
                self.klima(2.0, 0.5, -2.0, tt("Resisted the takeover", "Übernahme widersetzt"));
                self.x_post_system("fans", tt("Our manager stands with the badge, not the chequebook. ❤️", "Unser Trainer steht zum Wappen, nicht zum Scheckbuch. ❤️").into(), "saga", true);
                tt("You resisted in public. The fans love it; the board does not.", "Sie haben öffentlich widersprochen. Die Fans lieben es; der Vorstand nicht.").into()
            }
            "lobby" => {
                let trust = self.mensch.vorstand;
                self.board_fakt(tt("The manager lobbied the board on the takeover.", "Der Trainer warb beim Vorstand für die Übernahme."), "takeover",
                    if trust >= 50.0 { 1.5 } else { -1.0 });
                self.klima(0.0, 0.0, if trust >= 50.0 { 1.0 } else { -1.0 }, tt("Lobbied the board", "Beim Vorstand geworben"));
                tt("Quiet words in the boardroom. Whether they landed, you will see.", "Leise Worte im Vorstandszimmer. Ob sie ankamen, wird sich zeigen.").into()
            }
            _ => { // calm
                self.fan_fakt(tt("The manager calmed the fans over the takeover.", "Der Trainer beruhigte die Fans zur Übernahme."), "takeover", 1.5);
                self.klima(1.5, 0.5, 0.5, tt("Calmed the fans", "Fans beruhigt"));
                tt("You calmed the stands without promising anything. For now it holds.", "Sie haben die Ränge beruhigt, ohne etwas zu versprechen. Vorerst hält es.").into()
            }
        }
    }

    /// Chance the running takeover completes: debt and a friendly board help
    /// it, fan anger and public resistance hurt it, the owner type matters
    /// (a state fund rarely walks, private equity walks over price).
    pub fn takeover_chance(&self) -> f32 {
        let mut p = 0.62f32;
        if self.club().balance < 0.0 { p += 0.15; }
        let sikap: f32 = if self.geschehen.board_mem.is_empty() { 0.0 }
            else { self.geschehen.board_mem.iter().map(|m| m.sikap).sum::<f32>() / self.geschehen.board_mem.len() as f32 };
        p += (sikap / 100.0).clamp(-0.12, 0.12);
        p += match self.geschehen.uebernahme_haltung.as_str() {
            "welcome" => 0.12, "lobby" => if self.mensch.vorstand >= 50.0 { 0.10 } else { -0.04 },
            "resist" => -0.18, "calm" => 0.03, _ => 0.0,
        };
        if self.fan_seg_stimmung("ultras") < 30.0 { p -= 0.10; }
        p += match self.v4.uebernahme_typ { 0 => 0.12, 1 => -0.08, 3 => 0.05, _ => 0.0 };
        p.clamp(0.08, 0.95)
    }

    /// The takeover collapses: settled as a hoax-that-never-was in the engine,
    /// every channel hears the same fact, the investor slot stays free and
    /// no new suitor circles for half a year.
    pub fn uebernahme_scheitern(&mut self) {
        let name = std::mem::take(&mut self.v4.uebernahme_name);
        self.v4.uebernahme = 0;
        self.v4.uebernahme_typ = -1;
        self.geschehen.uebernahme_geplatzt = self.abs().max(1);
        self.geschehen.uebernahme_haltung.clear();
        self.welt_aufloesen_art("takeover", -1, "geplatzt");
        let fakt = format!("{name} {} {} — {}", tt("has walked away from", "ist abgesprungen bei"),
            self.club().name, tt("the takeover has collapsed.", "die Übernahme ist geplatzt."));
        self.fakt_melden("takeover", 2, None, Some(self.own), fakt.clone(),
            &["x", "media", "fans", "board"], (2.0, 1.0, -2.0));
        self.news(&format!("{}: {}", self.club().name, tt("takeover collapses", "Übernahme geplatzt")), &fakt);
        self.msg(5, tt("Board", "Vorstand"), tt("The takeover has collapsed", "Die Übernahme ist geplatzt"), &fakt, Action::None);
    }

    // ------------------------------------------------------------ owner behaviour
    /// Once a month the owner acts by type: a state fund spends and demands,
    /// private equity extracts, an Asian group markets, a local entrepreneur
    /// invests in academy and fans. Bounded, remembered, never silent.
    fn owner_verhalten(&mut self) {
        let Some(inv) = self.wi.investor.clone() else { return };
        let abs = self.abs();
        if abs.saturating_sub(inv.seit) < 30 { return; }
        if self.geschehen.owner_zuletzt > 0 && abs.saturating_sub(self.geschehen.owner_zuletzt) < 30 { return; }
        self.geschehen.owner_zuletzt = abs;
        let umsatz = self.umsatz_prognose();
        let (fakt, fans, board) = match inv.typ {
            0 => { // state fund: money in, ambition up, patience down
                let summe = crate::world::round_money(umsatz * 0.03);
                self.book(tt("Owner injection", "Eigentümer-Zuschuss"), summe);
                self.transfer_budget += summe * 0.6;
                (format!("{} {} ({})", inv.name, tt("injected more money and demands Europe.", "schoss Geld nach und fordert Europa."), crate::world::money(summe)), 1.0, 1.0)
            }
            1 => { // private equity: dividend out, costs down
                let summe = crate::world::round_money(umsatz * 0.02);
                self.book(tt("Owner dividend", "Eigentümer-Dividende"), -summe);
                self.transfer_budget = (self.transfer_budget - summe * 0.5).max(0.0);
                (format!("{} {} ({})", inv.name, tt("took a dividend out of the club.", "nahm eine Dividende aus dem Klub."), crate::world::money(summe)), -2.5, 0.5)
            }
            2 => { // Asian group: marketing push, media up, ultras wary
                (format!("{} {}", inv.name, tt("launched a global marketing push for the club.", "startete eine globale Marketing-Offensive für den Klub.")), -0.5, 1.0)
            }
            _ => { // local entrepreneur: academy + fans
                let summe = crate::world::round_money(umsatz * 0.015);
                self.book(tt("Owner academy investment", "Eigentümer-Akademieinvestition"), summe);
                (format!("{} {} ({})", inv.name, tt("invested in the academy and the fan zones.", "investierte in Akademie und Fanzonen."), crate::world::money(summe)), 2.0, 1.0)
            }
        };
        self.fakt_melden("owner", 1, None, Some(self.own), fakt.clone(), &["media", "fans", "board"], (fans, 0.5, board));
        if inv.typ == 1 {
            self.x_post_system("ultras", format!("🏴 {} {}", inv.name, tt("takes money OUT. This is what we warned about.", "nimmt Geld RAUS. Genau davor haben wir gewarnt.")), "saga", true);
        }
    }

    // ------------------------------------------------------------ dialog helpers
    /// Expression from the meter — the illustration follows the talk.
    pub fn dialog_ausdruck(meter: f32) -> &'static str {
        if meter >= 78.0 { "begeistert" } else if meter >= 60.0 { "offen" }
        else if meter >= 42.0 { "neutral" } else if meter >= 25.0 { "angespannt" } else { "wuetend" }
    }
    /// Anti-farm cooldown per actor + topic. Err carries the wait in days.
    pub fn dialog_sperre_pruefen(&self, aktor: &str, thema: &str, tage: u32) -> Result<(), String> {
        let key = format!("{aktor}:{thema}");
        if let Some((_, tag)) = self.geschehen.dialog_sperre.iter().find(|x| x.0 == key) {
            let vorbei = self.abs().saturating_sub(*tag);
            if vorbei < tage {
                return Err(format!("{} {} {}",
                    tt("That conversation needs air. Try again in", "Dieses Gespräch braucht Luft. Wieder in"),
                    tage - vorbei, tt("days.", "Tagen.")));
            }
        }
        Ok(())
    }
    pub fn dialog_sperre_setzen(&mut self, aktor: &str, thema: &str) {
        let key = format!("{aktor}:{thema}");
        let abs = self.abs();
        match self.geschehen.dialog_sperre.iter_mut().find(|x| x.0 == key) {
            Some(x) => x.1 = abs,
            None => self.geschehen.dialog_sperre.push((key, abs)),
        }
        if self.geschehen.dialog_sperre.len() > 60 { self.geschehen.dialog_sperre.drain(..20); }
    }
    /// What this actor remembers of your last dialog choice with him — read
    /// back at the start of the next talk (choices are remembered).
    pub fn dialog_erinnerung(&self, aktor: &str) -> Option<String> {
        let prefix = format!("{aktor}:");
        self.geschehen.wahlen.iter().rev()
            .find(|w| w.art == "dialog" && w.key.starts_with(&prefix))
            .map(|w| {
                let key = w.key.rsplit(':').next().unwrap_or("");
                let tage = self.abs().saturating_sub(w.tag);
                let was = match key {
                    "attack" | "blame" => tt("you attacked him", "Sie griffen ihn an"),
                    "ignore" | "evade" => tt("you dodged him", "Sie wichen ihm aus"),
                    "firm" | "deny" => tt("you held a hard line", "Sie hielten eine harte Linie"),
                    "ambition" => tt("you promised ambition", "Sie versprachen Ambition"),
                    "project" => tt("you sold him the project", "Sie verkauften ihm das Projekt"),
                    _ => tt("you parted on decent terms", "Sie trennten sich anständig"),
                };
                format!("{} {} {} {} {}.", tt("Last time,", "Letztes Mal"), was,
                    tt("—", "—"), tage, tt("days ago. He has not forgotten.", "Tage her. Er hat es nicht vergessen."))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") }

    #[test]
    fn klub_persoenlichkeit_eine_quelle_managerwechsel() {
        let mut c = karriere();
        let rival = (0..c.world.clubs.len()).find(|&x| x != c.own).unwrap();
        // a defensive big-name manager makes his club hard; an attacking
        // unknown makes the same board softer — character AND persona follow
        let mk = |name: &str, idee: &str, pressing: &str, fame: u8, tags: Vec<String>| crate::trainerbank::Trainer {
            name: name.into(), idee: idee.into(), pressing: pressing.into(), fame, tags, ..Default::default() };
        c.world.clubs[rival].trainer = Some(mk("Hard Man", "konter", "tief", 5, vec!["defensivorientiert".into()]));
        let hart = c.klub_persoenlichkeit(rival);
        assert_eq!(c.club_charakter(rival), hart.charakter);
        assert_eq!(c.persona_von(rival), hart.persona);
        c.world.clubs[rival].trainer = Some(mk("Soft Touch", "ballbesitz", "hoch", 1, vec!["offensiv".into(), "gegenpressing".into()]));
        let weich = c.klub_persoenlichkeit(rival);
        assert!(weich.haerte < hart.haerte - 0.5, "{} vs {}", weich.haerte, hart.haerte);
        assert_ne!(hart.charakter, weich.charakter, "manager change changes negotiation character");
        assert_eq!(c.club_charakter(rival), weich.charakter);
        assert_eq!(c.persona_von(rival), weich.persona);
        // board stance itself is stable across the manager change
        assert_eq!(hart.board_haltung, weich.board_haltung);
    }

    #[test]
    fn board_und_fans_erinnern_fakten() {
        let mut c = karriere();
        c.social_an();
        c.board_mem_an();
        assert_eq!(c.geschehen.board_mem.len(), 3);
        let vorher: Vec<f32> = c.geschehen.board_mem.iter().map(|m| m.sikap).collect();
        c.fakt_melden("ffp", 2, None, Some(c.own), "FFP sanction.".into(), &["fans", "board"], (-2.0, 0.0, -3.0));
        // finance director (rolle 2) reacts hardest to an FFP fact
        let fin = c.geschehen.board_mem.iter().find(|m| m.rolle == 2).unwrap();
        let praes = c.geschehen.board_mem.iter().find(|m| m.rolle == 0).unwrap();
        assert!(fin.sikap < praes.sikap, "finance {} vs president {}", fin.sikap, praes.sikap);
        assert!(fin.erinnerungen.iter().any(|e| e.1.contains("FFP")));
        assert!(c.geschehen.board_mem.iter().zip(&vorher).all(|(m, v)| m.sikap <= *v));
        // segments: ultras react harder to a star sale than casuals
        c.fan_seg_an();
        let u0 = c.fan_seg_stimmung("ultras");
        let ca0 = c.fan_seg_stimmung("casual");
        c.fakt_melden("verkauf", 2, None, None, "Star sold.".into(), &["fans"], (-3.0, 0.0, 0.0));
        assert!(u0 - c.fan_seg_stimmung("ultras") > ca0 - c.fan_seg_stimmung("casual"));
        assert!(c.fan_seg_stand().iter().any(|s| s.3.contains("Star sold")));
    }

    #[test]
    fn protest_erreicht_x_inbox_board_und_wahl() {
        let mut c = karriere();
        c.social_an();
        c.fan_seg_an();
        for s in c.geschehen.fan_seg.iter_mut() { if s.key == "ultras" { s.stimmung = 10.0; } }
        c.akteure_tag();
        assert!(c.social.beitraege.iter().any(|b| b.autor == "ultras"), "protest on X");
        assert!(c.inbox.iter().any(|m| matches!(&m.action, Action::Wahl { art, .. } if art == "fans_protest")), "protest choice in inbox");
        assert!(c.geschehen.ereignisse.iter().any(|e| e.art == "protest" && e.kanaele.contains(&"board".to_string())));
        let u = c.fan_seg_stimmung("ultras");
        let antwort = c.fans_protest_antwort("meet");
        assert!(!antwort.is_empty() && c.fan_seg_stimmung("ultras") > u);
        assert!(c.geschehen.wahlen.iter().any(|w| w.art == "fans" && w.key == "meet"));
        // cooldown: no second protest tomorrow
        let n = c.geschehen.ereignisse.iter().filter(|e| e.art == "protest").count();
        c.world.day += 1;
        c.akteure_tag();
        assert_eq!(c.geschehen.ereignisse.iter().filter(|e| e.art == "protest").count(), n);
    }

    #[test]
    fn takeover_haltung_und_scheitern() {
        let mut c = karriere();
        c.social_an();
        c.v4.uebernahme = 2;
        c.v4.uebernahme_name = "Test Capital".into();
        c.v4.uebernahme_typ = 1; // private equity walks easier
        let ev = c.welt_ereignis("takeover", 0, 2, None, Some(c.own), "circling".into());
        let chance_neutral = c.takeover_chance();
        c.takeover_haltung_wahl("resist");
        assert!(c.takeover_chance() < chance_neutral, "resistance lowers completion");
        assert!(c.geschehen.wahlen.iter().any(|w| w.art == "takeover" && w.key == "resist" && w.ereignis == ev));
        c.uebernahme_scheitern();
        assert_eq!(c.v4.uebernahme, 0);
        assert!(c.wi.investor.is_none(), "investor slot stays free");
        let e = c.geschehen.ereignisse.iter().find(|e| e.id == ev).unwrap();
        assert!(e.aufgeloest && e.wahrheit == -1 && e.status == "geplatzt");
        assert!(c.geschehen.uebernahme_geplatzt > 0);
    }

    #[test]
    fn dialog_sperre_und_erinnerung() {
        let mut c = karriere();
        assert!(c.dialog_sperre_pruefen("board:X", "vertrauen", 14).is_ok());
        c.dialog_sperre_setzen("board:X", "vertrauen");
        assert!(c.dialog_sperre_pruefen("board:X", "vertrauen", 14).is_err(), "anti-farm");
        assert!(c.dialog_sperre_pruefen("board:Y", "vertrauen", 14).is_ok(), "per actor");
        c.world.day += 15;
        assert!(c.dialog_sperre_pruefen("board:X", "vertrauen", 14).is_ok());
        c.wahl_merken("dialog", "board:X:attack", None, 0);
        assert!(c.dialog_erinnerung("board:X").is_some());
        assert_eq!(Career::dialog_ausdruck(90.0), "begeistert");
        assert_eq!(Career::dialog_ausdruck(10.0), "wuetend");
    }
}
