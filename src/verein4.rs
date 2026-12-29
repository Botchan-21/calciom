//! Batch 4 (club & career): what the engines did not have yet — season snapshots for the five-year
//! comparison, the end-of-season documentary, board meetings, the satellite-club request, resigning,
//! owner takeovers (own club and AI clubs), the big-match ticket surcharge and retired shirt numbers.
//! Board trust/ultimatum/requests (praesidium.rs, mensch.rs), applications and interviews
//! (bewerbung.rs), the manager contract talks (jobverhandlung.rs), sponsors (wirtschaft.rs) and
//! ticket prices (stadionbetrieb.rs) already exist; the phone pages sit on top of them.
use crate::game::*;
use crate::inhalt::t;
use crate::mensch::zufall;
use crate::world::money;
use serde::{Deserialize, Serialize};

fn minus_eins() -> i32 { -1 }

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Snapshot {
    pub season: u32, pub club: String, pub umsatz: f64, pub gehaelter: f64, pub kaderwert: f64,
    pub saldo: f64, pub platz: usize, pub punkte: u32, pub tore: i32, pub gegentore: i32,
    pub zuschauer: f64, pub titel: usize,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Doku { pub season: u32, pub club: String, pub kapitel: Vec<(String, String)> }

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Verein4 {
    pub snapshots: Vec<Snapshot>,
    pub dokus: Vec<Doku>,
    /// A board meeting waits for its answer; the abs day of the last one.
    pub sitzung_offen: bool,
    pub sitzung_zuletzt: u32,
    /// Takeover of the own club: 0 none, 1 rumour, 2 due diligence; ends on this abs day.
    pub uebernahme: u8,
    pub uebernahme_bis: u32,
    pub uebernahme_name: String,
    /// Owner kind of the running takeover (wirtschaft Investor typ), -1 none.
    #[serde(default = "minus_eins")]
    pub uebernahme_typ: i32,
    /// The owner's ambition once a takeover is done: 0 frugal, 1 steady, 2 ambitious.
    pub owner_ambition: u8,
    /// Big-match ticket surcharge in percent (-20…50), applied in stadionbetrieb heimspiel_heute.
    pub ticket_top: i32,
    /// Retired shirt numbers of this club: (number, player name).
    pub nummern: Vec<(u8, String)>,
    /// Manager contract clauses agreed in the talks (bonus for the goal, severance share).
    pub vertrag_bonus: f64,
    pub vertrag_abfindung: f64,
}

impl Career {
    /// The season's figures as they stand now (also the projection while the season runs).
    pub fn b4_snapshot(&self) -> Snapshot {
        let tab = self.world.table(self.league());
        let row = tab.iter().find(|r| r.club == self.own);
        let heim: Vec<f64> = self.wi.heimspiele.iter().rev().take(19).map(|x| x.1 as f64).collect();
        Snapshot {
            season: self.world.season, club: self.club().name.clone(),
            umsatz: self.umsatz_prognose(),
            gehaelter: self.squad().iter().map(|&p| self.world.players[p].wage).sum(),
            kaderwert: self.squad().iter().map(|&p| self.world.players[p].value).sum(),
            saldo: self.club().balance,
            platz: tab.iter().position(|r| r.club == self.own).map(|i| i + 1).unwrap_or(0),
            punkte: row.map(|r| r.pts.max(0) as u32).unwrap_or(0),
            tore: row.map(|r| r.gf).unwrap_or(0), gegentore: row.map(|r| r.ga).unwrap_or(0),
            zuschauer: if heim.is_empty() { 0.0 } else { heim.iter().sum::<f64>() / heim.len() as f64 },
            titel: self.world.titles.iter().filter(|x| x.club == self.own && x.season == self.world.season).count(),
        }
    }

    /// The documentary: ONE film. Its chapters come from the season review
    /// (saisonrueckblick.rs) once that exists; while the season runs, from
    /// the snapshot figures; and always with the event engine's remembered
    /// moments (denials, takeovers, sanctions, awards) as a chapter.
    pub fn b4_doku(&self) -> Doku {
        if let Some(r) = self.rueckblick.saisons.last().filter(|r| r.season + 1 >= self.world.season) {
            let mut k: Vec<(String, String)> = r.kapitel.iter().map(|kap| {
                (crate::inhalt::t(&format!("ui.rb.k.{}", kap.id)).to_string(),
                 kap.saetze.iter().map(crate::saisonrueckblick::satz).collect::<Vec<_>>().join(" "))
            }).filter(|x| !x.1.is_empty()).collect();
            if !k.is_empty() {
                k.push(self.doku_momente(r.season));
                return Doku { season: r.season, club: self.club().name.clone(), kapitel: k };
            }
        }
        self.b4_doku_laufend()
    }
    fn doku_momente(&self, season: u32) -> (String, String) {
        let momente: Vec<String> = self.geschehen.ereignisse.iter()
            .filter(|e| e.wichtig >= 2 && e.tag / crate::date::SEASON_DAYS == season)
            .map(|e| e.fakt.clone()).collect();
        (crate::ereignisse::tt("The moments everyone remembers", "Die Momente, an die sich alle erinnern").into(),
         if momente.is_empty() {
             crate::ereignisse::tt("A quiet season off the pitch.", "Eine ruhige Saison neben dem Platz.").into()
         } else { momente.join(" · ") })
    }
    fn b4_doku_laufend(&self) -> Doku {
        let season = self.world.season;
        let sp: Vec<_> = self.spiele.iter().filter(|s| s.season == season && !s.freundschaft).collect();
        let (mut w, mut d, mut l) = (0, 0, 0);
        for s in &sp { if s.tore > s.gegentore { w += 1 } else if s.tore == s.gegentore { d += 1 } else { l += 1 } }
        let snap = self.b4_snapshot();
        let mut k: Vec<(String, String)> = vec![];
        k.push((t("ui.b4.doku.1").into(), crate::tf!("ui.b4.doku.1t", self.club().name.clone(), crate::date::season_label(season), snap.platz, snap.punkte)));
        // the turning point: the longest unbeaten run, or the heaviest defeat
        let (mut run, mut best) = (0, 0);
        for s in &sp { if s.tore >= s.gegentore { run += 1; best = best.max(run) } else { run = 0 } }
        let pleite = sp.iter().max_by_key(|s| s.gegentore as i32 - s.tore as i32);
        k.push((t("ui.b4.doku.2").into(), match pleite.filter(|s| s.gegentore > s.tore + 1) {
            Some(s) => crate::tf!("ui.b4.doku.2t", s.tore, s.gegentore, self.world.clubs[s.gegner].name.clone(), best),
            None => crate::tf!("ui.b4.doku.2b", best),
        }));
        let derbys: Vec<_> = sp.iter().filter(|s| s.derby).collect();
        k.push((t("ui.b4.doku.3").into(), if derbys.is_empty() { t("ui.b4.doku.3b").into() } else {
            derbys.iter().map(|s| format!("{}:{} {}", s.tore, s.gegentore, self.world.clubs[s.gegner].name)).collect::<Vec<_>>().join(" · ")
        }));
        let scorer = self.squad().into_iter().max_by_key(|&p| self.world.players[p].goals);
        k.push((t("ui.b4.doku.4").into(), match scorer {
            Some(p) if self.world.players[p].goals > 0 => crate::tf!("ui.b4.doku.4t", self.world.players[p].name.clone(), self.world.players[p].goals, w, d, l),
            _ => crate::tf!("ui.b4.doku.4b", w, d, l),
        }));
        k.push((t("ui.b4.doku.5").into(), crate::tf!("ui.b4.doku.5t", money(snap.saldo), money(snap.kaderwert), snap.titel)));
        k.push(self.doku_momente(season));
        Doku { season, club: self.club().name.clone(), kapitel: k }
    }

    /// Season end (game.rs season_end, before anything is reset): keep the snapshot and the film.
    pub fn b4_saisonende(&mut self) {
        if self.fired { return; }
        let snap = self.b4_snapshot();
        self.v4.snapshots.retain(|s| !(s.season == snap.season && s.club == snap.club));
        self.v4.snapshots.push(snap);
        if self.v4.snapshots.len() > 12 { self.v4.snapshots.remove(0); }
        let doku = self.b4_doku();
        self.v4.dokus.retain(|d| !(d.season == doku.season && d.club == doku.club));
        self.v4.dokus.push(doku);
        if self.v4.dokus.len() > 8 { self.v4.dokus.remove(0); }
        // one film, one announcement: the season review opens by itself;
        // only without it does the documentary announce itself here
        if !self.feature("saisonrueckblick") {
            self.msg(5, t("ui.b4.doku.absender"), t("ui.b4.doku.betreff"), t("ui.b4.doku.text"), Action::None);
        }
    }

    /// Daily: board meetings about every quarter, takeover stages, an AI club changing owner now
    /// and then. Cheap and deterministic; called from end_day.
    pub fn b4_tag(&mut self) {
        let abs = self.abs();
        self.akteure_tag(); // fan segments, protest, owner behaviour (akteure.rs)
        if !self.fired && !self.v4.sitzung_offen && abs > self.v4.sitzung_zuletzt + 90 && self.world.day > 20 {
            self.v4.sitzung_offen = true;
            self.msg(5, t("meldung.absender.praesident"), t("ui.b4.sitzung.betreff"), t("ui.b4.sitzung.text"), Action::None);
        }
        // takeover of the own club
        if self.v4.uebernahme > 0 && abs >= self.v4.uebernahme_bis {
            if self.v4.uebernahme == 1 {
                // even the rumour stage can die: price, politics, your resistance
                let wurf = zufall(&["b4_takeover_dd", &self.v4.uebernahme_name, &abs.to_string()]);
                if wurf > self.takeover_chance() + 0.25 {
                    self.uebernahme_scheitern();
                    return;
                }
                self.v4.uebernahme = 2;
                self.v4.uebernahme_bis = abs + 21;
                self.welt_status("takeover", "due_diligence");
                self.news(&crate::tf!("ui.b4.uebernahme.dd", self.club().name.clone()), &crate::tf!("ui.b4.uebernahme.dd_text", self.v4.uebernahme_name.clone()));
                self.msg(5, t("meldung.absender.praesident"), t("ui.b4.uebernahme.betreff"), &crate::tf!("ui.b4.uebernahme.dd_text", self.v4.uebernahme_name.clone()), Action::None);
            } else {
                // due diligence ends: the deal can still collapse (akteure.rs chance)
                let wurf = zufall(&["b4_takeover_ende", &self.v4.uebernahme_name, &abs.to_string()]);
                if wurf > self.takeover_chance() {
                    self.uebernahme_scheitern();
                } else {
                    self.b4_uebernahme_abschluss();
                }
            }
        } else if self.v4.uebernahme == 0 && self.wi.investor.is_none() && !self.fired && self.world.day % 30 == 0
            && (self.geschehen.uebernahme_geplatzt == 0 || abs.saturating_sub(self.geschehen.uebernahme_geplatzt) >= 180) {
            let z = zufall(&["b4_takeover", &self.club().name, &(abs / 30).to_string()]);
            let chance = if self.club().balance < 0.0 { 0.05 } else { 0.012 };
            if z < chance {
                let namen = crate::regeln::wert("laufbahn", "erfunden.investoren").as_array().cloned().unwrap_or_default();
                let name = namen.get((z * 997.0) as usize % namen.len().max(1)).and_then(|x| x.as_str()).unwrap_or("—").to_string();
                self.v4.uebernahme = 1;
                self.v4.uebernahme_bis = abs + 28;
                self.v4.uebernahme_name = name.clone();
                // who they are is fixed from the first rumour (0 state fund,
                // 1 private equity, 2 Asian group, 3 local entrepreneur)
                self.v4.uebernahme_typ = (zufall(&["b4_owner_typ", &name]) * 4.0) as i32 % 4;
                self.geschehen.uebernahme_haltung.clear();
                self.news(&crate::tf!("ui.b4.uebernahme.geruecht", self.club().name.clone()), &crate::tf!("ui.b4.uebernahme.geruecht_text", name.clone()));
                // one open takeover event, settled when it completes (or not)
                let fakt = format!("{name} {} {}", crate::ereignisse::tt("is circling", "kreist um"), self.club().name);
                let id = self.welt_ereignis("takeover", 0, 2, None, Some(self.own), fakt.clone());
                // own news + stance inbox below; chain adds X/fans/board
                self.welt_kanal(id, "media");
                self.welt_kanal(id, "inbox");
                self.kanal_reaktion(id, &["x", "fans", "board"], (-2.0, 2.0, 0.0));
                // your stance is a real choice, remembered against the event
                self.msg(5, crate::ereignisse::tt("Board", "Vorstand"),
                    crate::ereignisse::tt("A takeover is circling — your stance?", "Eine Übernahme kreist — Ihre Haltung?"),
                    &format!("{fakt} {}", crate::ereignisse::tt(
                        "Nothing is signed. What you say now will be remembered either way.",
                        "Nichts ist unterschrieben. Was Sie jetzt sagen, wird so oder so erinnert.")),
                    Action::Wahl { art: "takeover".into(), bezug: vec![], optionen: vec![
                        ("welcome".into(), crate::ereignisse::tt("Welcome the investor", "Investor begrüßen").into()),
                        ("resist".into(), crate::ereignisse::tt("Resist in public", "Öffentlich widersprechen").into()),
                        ("lobby".into(), crate::ereignisse::tt("Lobby the board quietly", "Leise beim Vorstand werben").into()),
                        ("calm".into(), crate::ereignisse::tt("Calm the fans", "Fans beruhigen").into()),
                    ] });
            }
        }
        // an AI club changes owner (the investor shopping tour itself lives in weltgeschehen.rs)
        if self.world.day % 30 == 15 && self.world.clubs.len() > 4 {
            let z = zufall(&["b4_ki_owner", &(abs / 30).to_string()]);
            if z < 0.25 {
                let c = ((z * 10007.0) as usize) % self.world.clubs.len();
                if c != self.own {
                    let ambition = (z * 3.0) as u8 % 3;
                    let cn = self.world.clubs[c].name.clone();
                    match ambition {
                        2 => { self.world.clubs[c].balance += self.world.revenue(c) * 0.25; self.world.clubs[c].rep = (self.world.clubs[c].rep + 3.0).min(97.0); }
                        0 => { self.world.clubs[c].balance -= self.world.revenue(c) * 0.08; }
                        _ => {}
                    }
                    self.fakt_melden("takeover", 1, None, Some(c),
                        format!("{cn}: {}", crate::ereignisse::tt("new owner.", "neuer Eigentümer.")), &["media"], (0.0, 0.0, 0.0));
                    self.news(&crate::tf!("ui.b4.ki_owner", cn.clone()), t(&format!("ui.b4.ki_owner.{ambition}")));
                }
            }
        }
    }

    fn b4_uebernahme_abschluss(&mut self) {
        let name = std::mem::take(&mut self.v4.uebernahme_name);
        self.v4.uebernahme = 0;
        let typ = if self.v4.uebernahme_typ >= 0 { self.v4.uebernahme_typ as u8 } else { 3 };
        self.v4.uebernahme_typ = -1;
        self.geschehen.uebernahme_haltung.clear();
        // ambition follows the owner kind: state fund spends, private equity
        // extracts, Asian group builds the brand, local stays steady
        let ambition: u8 = match typ { 0 => 2, 1 => 0, 2 => 1, _ => 1 };
        self.v4.owner_ambition = ambition;
        let umsatz = self.umsatz_prognose();
        // the injection is capped so FFP stays a real wall: a club already sanctioned gets less
        let anteil: f64 = [0.05, 0.18, 0.4][ambition as usize];
        let kappe = if self.wi.ffp.stufe > 0 { 0.12 } else { 0.45 };
        let summe = crate::world::round_money(umsatz * anteil.min(kappe));
        self.wi.investor = Some(crate::wirtschaft::Investor { name: name.clone(), typ, summe, anteil: 100, seit: self.abs() });
        if summe > 0.0 { self.book(t("ui.b4.uebernahme.buchung"), summe); self.transfer_budget += summe * 0.6; }
        // a new board of NEW people (generation bump), old memories leave
        // with the old board; an ambitious owner raises the target
        self.geschehen.board_generation += 1;
        self.geschehen.board_mem.clear();
        self.praesidium.clear();
        self.praesidium_an();
        self.board_mem_an();
        if ambition == 2 { self.world.clubs[self.own].goal_pos = self.club().goal_pos.saturating_sub(2).max(1); }
        if ambition == 0 { self.world.clubs[self.own].goal_pos += 1; }
        self.welt_aufloesen_art("takeover", 1, "abgeschlossen");
        let fakt = format!("{name} {} {} ({})", crate::ereignisse::tt("has taken over", "hat übernommen"),
            self.club().name, money(summe));
        self.kette_melden("takeover", 2, None, Some(self.own), fakt, &["inbox", "media"],
            ([-4.0, 2.0, 6.0][ambition as usize], 3.0, [0.0, 2.0, 4.0][ambition as usize]));
        self.news(&crate::tf!("ui.b4.uebernahme.fertig", self.club().name.clone()), &crate::tf!("ui.b4.uebernahme.fertig_text", name.clone(), money(summe), t(&format!("ui.b4.owner.{ambition}"))));
        self.msg(5, &name, t("ui.b4.uebernahme.betreff"), &crate::tf!("ui.b4.uebernahme.fertig_text", name, money(summe), t(&format!("ui.b4.owner.{ambition}"))), Action::None);
    }

    /// Answer the board meeting: 0 confident plan, 1 ask for patience, 2 blame the squad.
    pub fn b4_sitzung_antwort(&mut self, wahl: usize) -> Result<String, String> {
        if !self.v4.sitzung_offen { return Err(t("ui.b4.sitzung.keine").into()); }
        self.v4.sitzung_offen = false;
        self.v4.sitzung_zuletzt = self.abs();
        let gut = self.confidence() >= 50.0;
        let (dv, key) = match (wahl.min(2), gut) {
            (0, true) => (4.0, "ui.b4.sitzung.a0gut"), (0, false) => (1.0, "ui.b4.sitzung.a0schlecht"),
            (1, true) => (1.0, "ui.b4.sitzung.a1gut"), (1, false) => (3.0, "ui.b4.sitzung.a1schlecht"),
            (_, true) => (-2.0, "ui.b4.sitzung.a2gut"), (_, false) => (-5.0, "ui.b4.sitzung.a2schlecht"),
        };
        self.klima(0.0, 0.0, dv, t("ui.b4.sitzung.grund"));
        if wahl == 2 { for &p in &self.xi.clone() { self.moral_wirkung(p, -2.0, 0, t("ui.b4.sitzung.grund")); } }
        Ok(t(key).into())
    }

    /// Ask the board for a satellite/partner club (the fourth request beside vorstand_bitte 0…2).
    pub fn b4_bitte_satelit(&mut self) -> Result<String, String> {
        let abs = self.abs();
        if self.bitten.iter().any(|x| x.1 == 3 && abs < x.0 + 90) { return Err(t("ui.bitte.zu_frueh").into()); }
        let bereit = self.mensch.vorstand / 100.0 + self.vereins_ppg().unwrap_or(1.3) / 6.0;
        self.bitten.push((abs, 3, if bereit >= 0.9 { 1.0 } else { 0.0 }));
        if bereit < 0.9 {
            self.klima(0.0, 0.0, -1.0, t("ui.bitte.titel"));
            return Ok(t("ui.b4.satelit.nein").into());
        }
        // the smallest club of a lower league in the same country becomes the partner (farm.rs keeps the rest)
        let land = self.world.leagues[self.league()].land.clone();
        let partner = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.leagues[self.world.clubs[c].league].land == land)
            .min_by(|&a, &b| self.world.clubs[a].rep.partial_cmp(&self.world.clubs[b].rep).unwrap());
        match partner {
            Some(c) => {
                let n = self.world.clubs[c].name.clone();
                self.news(&crate::tf!("ui.b4.satelit.news", self.club().name.clone(), n.clone()), t("ui.b4.satelit.news_text"));
                Ok(crate::tf!("ui.b4.satelit.ja", n))
            }
            None => Ok(t("ui.b4.satelit.nein").into()),
        }
    }

    /// Resign: farewell press conference, reputation by the standing, then the job market.
    pub fn b4_ruecktritt(&mut self) -> Result<String, String> {
        if self.fired { return Err(t("ui.b4.ruecktritt.keiner").into()); }
        let cn = self.club().name.clone();
        { let fakt = format!("{} {} {}", self.coach, crate::ereignisse::tt("has resigned at", "ist zurückgetreten bei"), cn);
          self.kette_melden("ruecktritt", 2, None, Some(self.own), fakt, &["inbox", "media"], (-1.0, 1.0, -1.0)); }
        let rank = self.world.rank_of(self.own);
        let ziel = self.club().goal_pos;
        self.mgr_rep = (self.mgr_rep + if rank <= ziel { 2.0 } else { -3.0 }).clamp(5.0, 100.0);
        self.history.push(crate::tf!("ui.b4.ruecktritt.historie", crate::date::long(self.world.season, self.world.day), cn.clone()));
        self.news(&crate::tf!("ui.b4.ruecktritt.news", self.coach.clone(), cn.clone()), t("ui.b4.ruecktritt.news_text"));
        self.msg(5, &cn, t("ui.b4.ruecktritt.betreff"), t("ui.b4.ruecktritt.text"), Action::None);
        self.fired = true;
        self.bleibt_bis = 0;
        self.ultimatum = None;
        self.ultimatum_ab = None;
        self.world.clubs[self.own].manager = "Interimstrainer".into(); // roh
        self.bewerbungen_ohne_verein();
        Ok(crate::tf!("ui.b4.ruecktritt.ok", cn))
    }

    /// Staff ticket recommendation from recent filling: (seat level, reason key).
    pub fn b4_ticket_empfehlung(&self) -> (u8, &'static str) {
        let e = self.einst();
        let sitz = e[crate::stadionbetrieb::P_SITZ];
        let max = (crate::stadionbetrieb::stufenzahl(crate::stadionbetrieb::P_SITZ) - 1) as u8;
        let letzte: Vec<f32> = self.wi.heimspiele.iter().rev().take(6).map(|x| x.2).collect();
        if letzte.is_empty() { return (sitz, "ui.b4.ticket.empf_neutral"); }
        let aus = letzte.iter().sum::<f32>() / letzte.len() as f32;
        if aus > 0.92 && sitz < max { (sitz + 1, "ui.b4.ticket.empf_rauf") }
        else if aus < 0.55 && sitz > 0 { (sitz - 1, "ui.b4.ticket.empf_runter") }
        else { (sitz, "ui.b4.ticket.empf_neutral") }
    }

    /// Set the big-match surcharge; the fans answer at once.
    pub fn b4_ticket_top(&mut self, prozent: i32) -> String {
        let alt = self.v4.ticket_top;
        self.v4.ticket_top = prozent.clamp(-20, 50);
        let diff = (self.v4.ticket_top - alt) as f32;
        if diff > 10.0 { self.klima(-3.0, -1.0, 0.0, t("ui.b4.ticket.grund")); }
        if diff < -10.0 { self.klima(2.0, 0.0, 0.0, t("ui.b4.ticket.grund")); }
        crate::tf!("ui.b4.ticket.top_ok", self.v4.ticket_top)
    }

    /// Retire a shirt number for a hall-of-fame player of this club.
    pub fn b4_nummer_pensionieren(&mut self, p: usize) -> Result<String, String> {
        let pl = &self.world.players[p];
        if pl.no == 0 { return Err(t("ui.b4.nummer.keine").into()); }
        if self.v4.nummern.iter().any(|x| x.0 == pl.no) { return Err(t("ui.b4.nummer.schon").into()); }
        let (nr, n) = (pl.no, pl.name.clone());
        self.v4.nummern.push((nr, n.clone()));
        self.klima(2.0, 1.0, 0.0, t("ui.b4.nummer.grund"));
        self.news(&crate::tf!("ui.b4.nummer.news", nr, n.clone()), &crate::tf!("ui.b4.nummer.news_text", self.club().name.clone()));
        Ok(crate::tf!("ui.b4.nummer.ok", nr, n))
    }

    /// Sponsor fair value for FFP: what a club of this revenue may book per category; the excess of
    /// an owner-related sponsor is flagged (it does not count towards the FFP revenue).
    pub fn b4_sponsor_fair(&self, art: u8, jahr: f64) -> (f64, bool) {
        let anteil = [0.09, 0.05, 0.04, 0.02, 0.008][(art as usize).min(4)];
        let fair = self.umsatz_prognose() * anteil;
        (fair, jahr > fair * 1.3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.wirtschaft_an();
        c
    }
    #[test]
    fn snapshot_und_doku_aus_echten_daten() {
        let mut c = karriere();
        let s = c.b4_snapshot();
        assert_eq!(s.club, c.club().name);
        assert!(s.platz >= 1);
        let d = c.b4_doku();
        assert!(d.kapitel.len() >= 5, "snapshot chapters + remembered moments: {}", d.kapitel.len());
        c.b4_saisonende();
        assert_eq!(c.v4.snapshots.len(), 1);
        assert_eq!(c.v4.dokus.len(), 1);
        c.b4_saisonende(); // same season again: replaced, not doubled
        assert_eq!(c.v4.snapshots.len(), 1);
    }
    #[test]
    fn sitzung_und_ruecktritt() {
        let mut c = karriere();
        assert!(c.b4_sitzung_antwort(0).is_err());
        c.v4.sitzung_offen = true;
        let vorher = c.mensch.vorstand;
        c.b4_sitzung_antwort(2).unwrap(); // blaming the squad never helps
        assert!(c.mensch.vorstand < vorher || vorher <= 0.0);
        assert!(!c.v4.sitzung_offen);
        let ok = c.b4_ruecktritt().unwrap();
        assert!(c.fired && ok.contains(&c.club().name));
        assert!(c.b4_ruecktritt().is_err());
    }
    #[test]
    fn ticket_empfehlung_und_zuschlag() {
        let mut c = karriere();
        let (stufe, _) = c.b4_ticket_empfehlung();
        assert_eq!(stufe, c.einst()[crate::stadionbetrieb::P_SITZ]);
        c.wi.heimspiele = (0..6).map(|i| (i, 30000, 0.97, 0.0)).collect();
        let (rauf, grund) = c.b4_ticket_empfehlung();
        assert!(rauf >= stufe && grund.contains("rauf") || rauf == stufe);
        let fans = c.fans;
        c.b4_ticket_top(50);
        assert_eq!(c.v4.ticket_top, 50);
        assert!(c.fans <= fans);
        c.b4_ticket_top(999);
        assert_eq!(c.v4.ticket_top, 50);
    }
    #[test]
    fn uebernahme_gedeckelt_und_nummer() {
        let mut c = karriere();
        c.v4.uebernahme = 2;
        c.v4.uebernahme_name = "Test Capital".into();
        c.wi.ffp.stufe = 2; // sanctioned: the cap must bite
        let umsatz = c.umsatz_prognose();
        c.b4_uebernahme_abschluss();
        assert_eq!(c.v4.uebernahme, 0);
        let inv = c.wi.investor.clone().unwrap();
        assert!(inv.summe <= umsatz * 0.12 + 1.0, "{} vs {}", inv.summe, umsatz);
        let p = c.squad()[0];
        if c.world.players[p].no > 0 {
            c.b4_nummer_pensionieren(p).unwrap();
            assert!(c.b4_nummer_pensionieren(p).is_err());
        }
        let (fair, drueber) = c.b4_sponsor_fair(0, umsatz);
        assert!(fair < umsatz && drueber);
    }
}
