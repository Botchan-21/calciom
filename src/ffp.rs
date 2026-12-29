//! Financial fair play of the own club and of every AI club, wage limits per league and TV money by table place
//! (ligaregeln.toml: `verlustgrenze`, `kaderkosten`, `kaderkosten_sperre`, `gehaltsquote`, `gehaltsdeckel`,
//! `deckel_ausnahmen`, `tv_spreizung`). Three switches: ffp, gehaltsgrenzen, tv_platz. A sale counts with its
//! profit over the remaining book value, a first breach can be settled, and AI clubs face the same sanctions.
use crate::game::*;
use crate::inhalt::t;
use crate::regeln::f;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// The account of the own club; it starts anew at a new club (part of Wirtschaft).
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Ffp {
    /// Result and revenue of the last three seasons.
    pub jahre: Vec<(f64, f64)>,
    /// Fees paid: player, fee, first season, years of the contract; spread over the contract.
    pub kaeufe: Vec<(usize, f64, u32, u32)>,
    /// 0 clean, 1 fine, 2 purchase ban for the summer, 3 ban for both windows and a points deduction.
    pub stufe: u8,
    pub sperre_bis: u32,
    /// Points to lose when the next season starts.
    pub abzug: i32,
    pub gewarnt: u32,
    /// Prize money of last season (counts as income until this season's is higher).
    pub praemien: f64,
    /// Book value written off by this season's sales (the sale itself is booked in full; only the profit counts).
    pub verkauf_buchwert: f64,
    /// Settlement with the league/UEFA: squad-cost target for the season `vergleich_bis`, 0 = none.
    pub vergleich_ziel: f64,
    pub vergleich_bis: u32,
    /// The rest of the fine, due when the settlement offer is turned down.
    pub vergleich_rest: f64,
    /// New signings who may not be registered while the purchase ban runs.
    pub nicht_registriert: Vec<usize>,
}

/// What a signing (or a new contract) does to the fair-play account, before it is signed.
#[derive(Clone, Copy, Debug, Default)]
pub struct FfpPrognose {
    pub quote_vorher: f64,
    pub quote_nachher: f64,
    pub grenze: Option<f64>,
    pub ergebnis_vorher: f64,
    pub ergebnis_nachher: f64,
    /// Loss of the last three seasons including this one, after the signing.
    pub verlust3_nachher: f64,
    pub verlust_grenze: Option<f64>,
    pub ok: bool,
}

fn r(k: &str) -> f64 { f("praemien", &format!("ffp.{k}")) as f64 } // roh
/// TV weight of a place: 1 on average, the first gets `s` times the last.
pub fn tv_gewicht(platz: usize, n: usize, s: f64) -> f64 {
    if n < 2 { return 1.0; }
    2.0 / (1.0 + s) * (1.0 + (s - 1.0) * (n - platz.clamp(1, n)) as f64 / (n - 1) as f64)
}

impl Career {
    fn im_europapokal(&self) -> bool { (0..self.world.cups.len()).any(|k| (1..=3).contains(&self.world.cups[k].kind) && self.world.europa_dabei(k, self.own)) }
    /// The squad cost limit (wages and spread fees as a share of the revenue) that counts for the own club; the stricter of league and UEFA.
    pub fn ffp_kaderkosten_grenze(&self) -> Option<f64> {
        let liga = self.world.finanz(self.league()).kaderkosten;
        let uefa = if self.im_europapokal() { self.world.ligaregeln.uefa.finanz.kaderkosten } else { None };
        match (liga, uefa) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }
    }
    /// Allowed loss over three seasons, as a share of one season's revenue.
    pub fn ffp_verlustgrenze(&self) -> Option<f64> {
        let liga = self.world.finanz(self.league()).verlustgrenze;
        let uefa = if self.im_europapokal() { self.world.ligaregeln.uefa.finanz.verlustgrenze } else { None };
        match (liga, uefa) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }
    }
    /// This season's share of the fees paid for players who are still here.
    pub fn ffp_abschreibung(&self) -> f64 {
        let s = self.world.season;
        self.wi.ffp.kaeufe.iter().filter(|k| s < k.2 + k.3 && self.world.players[k.0].team == self.own as i32).map(|k| k.1 / k.3.max(1) as f64).sum()
    }
    pub fn ffp_kauf(&mut self, p: usize, fee: f64, jahre: u32) {
        if fee > 0.0 { let s = self.world.season; self.wi.ffp.kaeufe.push((p, fee, s, jahre.max(1))); }
    }
    /// What is left of the fee paid for `p` on the books: the share of the contract years still to run.
    pub fn ffp_buchwert(&self, p: usize) -> f64 {
        let s = self.world.season;
        self.wi.ffp.kaeufe.iter().filter(|k| k.0 == p && s < k.2 + k.3)
            .map(|k| k.1 * (k.2 + k.3 - s) as f64 / k.3.max(1) as f64).sum()
    }
    /// A sale of our player for `fee`: only the profit over the book value counts for fair play, so the book
    /// value is written off against the season's result. Academy and free players have a book value of 0.
    /// Returns the profit.
    pub fn ffp_verkauf(&mut self, p: usize, fee: f64) -> f64 {
        let buchwert = self.ffp_buchwert(p);
        self.wi.ffp.verkauf_buchwert += buchwert;
        self.wi.ffp.kaeufe.retain(|k| k.0 != p);
        fee - buchwert
    }
    /// The fair-play effect of paying `fee` over `jahre` contract years and `gehalt` a year instead of
    /// `alt_gehalt` (0 for a new signing, the old wage for a renewal).
    pub fn ffp_prognose(&self, fee: f64, gehalt: f64, jahre: u32, alt_gehalt: f64) -> FfpPrognose {
        let umsatz = self.ffp_umsatz();
        let amort = fee.max(0.0) / jahre.max(1) as f64;
        let quote_vorher = self.ffp_quote();
        let quote_nachher = quote_vorher + (gehalt - alt_gehalt + amort) / umsatz;
        let ergebnis_vorher = self.ffp_ergebnis();
        let ergebnis_nachher = ergebnis_vorher - (gehalt - alt_gehalt) - amort;
        // the three-year window with this season in place of the oldest completed one
        let alt: Vec<&(f64, f64)> = self.wi.ffp.jahre.iter().rev().take(2).collect();
        let verlust3_nachher = -(alt.iter().map(|x| x.0).sum::<f64>() + ergebnis_nachher);
        let mittel = (alt.iter().map(|x| x.1).sum::<f64>() + umsatz) / (alt.len() + 1) as f64;
        let grenze = self.ffp_kaderkosten_grenze();
        let verlust_grenze = self.ffp_verlustgrenze().map(|g| g * mittel);
        let ok = grenze.is_none_or(|g| quote_nachher <= g) && verlust_grenze.is_none_or(|g| verlust3_nachher <= g);
        FfpPrognose { quote_vorher, quote_nachher, grenze, ergebnis_vorher, ergebnis_nachher, verlust3_nachher, verlust_grenze, ok }
    }
    fn buch(&self, k: &str) -> f64 { let n = t(k); self.book.iter().filter(|b| b.0 == n).map(|b| b.1).sum() }
    fn preisgeld(&self) -> f64 { ["ui.game.siegpraemien", "ui.game.praemien_europapokal", "vw.art.praemie_wettbewerb"].iter().map(|k| self.buch(k)).sum() } // roh
    /// Sponsor income above the fair value (verein4 b4_sponsor_fair, +30 %
    /// tolerance) does not count for FFP — the claim on the sponsor page and
    /// the calculation are the same number now.
    pub fn sponsor_ueberschuss(&self) -> f64 {
        self.wi.vertraege.iter().map(|sp| {
            let (fair, _) = self.b4_sponsor_fair(sp.art, sp.jahr);
            (sp.jahr - fair * 1.3).max(0.0)
        }).sum()
    }
    pub fn ffp_umsatz(&self) -> f64 {
        (self.umsatz_prognose() - self.sponsor_ueberschuss() + self.preisgeld().max(self.wi.ffp.praemien)).max(1.0)
    }
    /// Squad cost as a share of the revenue.
    pub fn ffp_quote(&self) -> f64 { (self.gehaelter_netto() + self.ffp_abschreibung()) / self.ffp_umsatz() }
    /// The season's result for fair play: fees spread over the contracts, a sale with its profit over the
    /// book value; buildings and loans do not count.
    pub fn ffp_ergebnis(&self) -> f64 {
        let saldo: f64 = self.book.iter().map(|b| b.1).sum();
        let ohne: f64 = ["vw.art.ausbau", "vw.art.umbau", "nb.buchung", "kr.auszahlung", "kr.tilgung", "ui.game.abloesen_kauf", "ui.ffp.buchung"].iter().map(|k| self.buch(k)).sum(); // roh
        saldo - ohne - self.ffp_abschreibung() - self.wi.ffp.verkauf_buchwert
    }
    /// Bought players are blocked until this day (free transfers, loans and contract extensions stay possible).
    pub fn ffp_sperre(&self) -> Option<u32> { (self.feature("ffp") && self.abs() < self.wi.ffp.sperre_bis).then_some(self.wi.ffp.sperre_bis) } // roh
    /// January: a word of warning when the limit is near, while there is still time to sell.
    pub fn ffp_monat(&mut self) {
        if !self.feature("ffp") || self.fired || !(153..=213).contains(&self.world.day) || self.wi.ffp.gewarnt == self.world.season + 1 { return; } // roh
        let (Some(g), q) = (self.ffp_kaderkosten_grenze(), self.ffp_quote()) else { return };
        if q < g * r("warnung_ab") { return; }
        self.wi.ffp.gewarnt = self.world.season + 1;
        self.msg(3, t("vw.figur.finanz"), t("ui.ffp.warnung.titel"), &crate::tf!("ui.ffp.warnung.text", prozent(q), prozent(g)), Action::None);
    }
    /// Season end: the result goes into the three-year account, a breach leads to the next sanction, a clean
    /// season one step back. A first breach can be settled: half the fine and a squad-cost target for the
    /// next season; breaking the settlement escalates the sanction at once.
    pub fn ffp_saison(&mut self) {
        if !self.feature("ffp") || self.fired { return; } // roh
        let u = self.ffp_umsatz();
        let erg = self.ffp_ergebnis();
        let q = self.ffp_quote();
        self.wi.ffp.jahre.push((erg, u));
        if self.wi.ffp.jahre.len() > 3 { self.wi.ffp.jahre.remove(0); }
        let n = self.wi.ffp.jahre.len() as f64;
        let verlust = -self.wi.ffp.jahre.iter().map(|x| x.0).sum::<f64>();
        let mittel = self.wi.ffp.jahre.iter().map(|x| x.1).sum::<f64>() / n;
        let zu_teuer = self.ffp_kaderkosten_grenze().map_or(0.0, |g| ((q - g) * u).max(0.0));
        let zu_rot = self.ffp_verlustgrenze().map_or(0.0, |g| (verlust - g * mittel).max(0.0));
        let drueber = zu_teuer.max(zu_rot);
        self.wi.ffp.praemien = self.preisgeld();
        self.wi.ffp.verkauf_buchwert = 0.0;
        let s = self.world.season;
        self.wi.ffp.kaeufe.retain(|k| s + 1 < k.2 + k.3);
        if self.ffp_sperre().is_none() { self.wi.ffp.nicht_registriert.clear(); }
        // a running settlement is judged on its target, whatever the general limits say
        let vergleich = self.wi.ffp.vergleich_ziel > 0.0 && self.wi.ffp.vergleich_bis == s;
        if vergleich && q <= self.wi.ffp.vergleich_ziel && zu_rot <= 0.0 {
            self.wi.ffp.vergleich_ziel = 0.0;
            self.wi.ffp.stufe = 0;
            self.msg(3, t("vw.figur.finanz"), t("ui.ffp.vergleich_erfuellt.titel"), &crate::tf!("ui.ffp.vergleich_erfuellt.text", prozent(q)), Action::None);
            let fakt = format!("{}: {}", self.club().name, crate::ereignisse::tt("FFP settlement fulfilled.", "FFP-Vergleich erfüllt."));
            self.fakt_melden("ffp", 1, None, Some(self.own), fakt, &["media", "fans", "board"], (1.0, 2.0, -r("vorstand") as f32));
            return;
        }
        if drueber <= 0.0 {
            if self.wi.ffp.stufe > 0 {
                self.msg(3, t("vw.figur.finanz"), t("ui.ffp.sauber.titel"), &crate::tf!("ui.ffp.sauber.text", prozent(q)), Action::None);
                self.klima(0.5, 1.0, -r("vorstand") as f32 / 2.0, t("ui.ffp.sauber.titel"));
            }
            self.wi.ffp.stufe = self.wi.ffp.stufe.saturating_sub(1);
            return;
        }
        let erste = self.wi.ffp.stufe == 0 && !vergleich;
        self.wi.ffp.stufe = if vergleich { (self.wi.ffp.stufe + 1).max(2).min(3) } else { (self.wi.ffp.stufe + 1).min(3) };
        if vergleich { self.wi.ffp.vergleich_ziel = 0.0; }
        let st = self.wi.ffp.stufe;
        let voll = round_money((drueber * r("strafe_anteil")).min(u * r("strafe_max")));
        // a first breach is offered as a settlement: half the fine now, the rest only if the offer is refused
        let strafe = if erste { round_money(voll * r("vergleich_strafe_anteil")) } else { voll };
        if strafe > 0.0 { self.book(t("ui.ffp.buchung"), -strafe); }
        if st >= 2 { self.wi.ffp.sperre_bis = abs_day(s + 1, if st == 2 { WINDOWS[0].1 } else { WINDOWS[1].1 } + 1); }
        if st >= 3 { self.wi.ffp.abzug = r(crate::id("punktabzug")) as i32; }
        let grund = if zu_teuer >= zu_rot { crate::tf!("ui.ffp.grund.kader", prozent(q), prozent(self.ffp_kaderkosten_grenze().unwrap_or(0.0))) } else { crate::tf!("ui.ffp.grund.verlust", money(verlust), money(self.ffp_verlustgrenze().unwrap_or(0.0) * mittel)) };
        let folge = match st { 1 => t("ui.ffp.folge.1").to_string(), 2 => t("ui.ffp.folge.2").to_string(), _ => crate::tf!("ui.ffp.folge.3", r(crate::id("punktabzug")) as i32) };
        let text = format!("{grund} {} {folge}", crate::tf!("ui.ffp.strafe", money(strafe)));
        if erste {
            self.wi.ffp.vergleich_rest = voll - strafe;
            let ziel = self.ffp_kaderkosten_grenze().unwrap_or(q) * r("vergleich_ziel_anteil");
            let opts = vec![(crate::id("annehmen").to_string(), crate::tf!("ui.ffp.vergleich.ja", prozent(ziel))), (crate::id("ablehnen").to_string(), crate::tf!("ui.ffp.vergleich.nein", money(self.wi.ffp.vergleich_rest)))];
            let angebot = crate::tf!("ui.ffp.vergleich.text", prozent(ziel), money(strafe));
            self.msg(5, t("vw.figur.finanz"), t("ui.ffp.titel"), &format!("{text}\n\n{angebot}"), Action::Wahl { art: "ffp:vergleich".into(), bezug: vec![], optionen: opts });
        } else {
            self.msg(5, t("vw.figur.finanz"), t("ui.ffp.titel"), &text, Action::None);
        }
        let fakt = format!("{}: {} ({})", self.club().name,
            crate::ereignisse::tt("FFP sanction", "FFP-Sanktion"), money(strafe));
        self.kette_melden("ffp", 2, None, Some(self.own), fakt, &["inbox"],
            (-1.0, -2.0, r("vorstand") as f32));
    }
    /// The answer to the settlement offer (inbox choice "ffp:vergleich").
    pub fn ffp_vergleich_antwort(&mut self, key: &str) -> String {
        if key == crate::id("annehmen") {
            let ziel = self.ffp_kaderkosten_grenze().unwrap_or(0.7) * r("vergleich_ziel_anteil");
            self.wi.ffp.vergleich_ziel = ziel;
            self.wi.ffp.vergleich_bis = self.world.season + 1;
            self.wi.ffp.vergleich_rest = 0.0;
            self.klima(0.0, 1.0, -r("vorstand") as f32 / 2.0, t("ui.ffp.vergleich.titel"));
            crate::tf!("ui.ffp.vergleich.angenommen", prozent(ziel))
        } else {
            let rest = std::mem::take(&mut self.wi.ffp.vergleich_rest);
            if rest > 0.0 { self.book(t("ui.ffp.buchung"), -rest); }
            self.klima(0.0, -1.0, r("vorstand") as f32 / 2.0, t("ui.ffp.vergleich.titel"));
            crate::tf!("ui.ffp.vergleich.abgelehnt", money(rest))
        }
    }
    /// May this new signing not be registered while the purchase ban runs?
    pub fn ffp_registrierung_gesperrt(&self, p: usize) -> bool {
        self.ffp_sperre().is_some() && self.wi.ffp.nicht_registriert.contains(&p)
    }

    // ------------------------------------------------------------ AI clubs under the same rules
    /// The fair-play account of AI club `c`, created on first use.
    fn ffp_ki_konto(&mut self, c: usize) -> &mut Ffp {
        if self.ffp_ki.len() <= c { self.ffp_ki.resize_with(c + 1, Ffp::default); }
        &mut self.ffp_ki[c]
    }
    /// Is AI club `c` under a purchase ban?
    pub fn ffp_ki_sperre(&self, c: usize) -> Option<u32> {
        if !self.feature("ffp") { return None; } // roh
        self.ffp_ki.get(c).and_then(|k| (self.abs() < k.sperre_bis).then_some(k.sperre_bis))
    }
    /// Squad cost share of AI club `c`: wages plus the spread fees of the squad (from the last fees paid).
    pub fn ffp_ki_quote(&self, c: usize) -> f64 {
        let umsatz = self.world.revenue(c).max(1.0);
        (self.world.wage_bill(c) + self.ffp_ki_abschreibung(c)) / umsatz
    }
    fn ffp_ki_abschreibung(&self, c: usize) -> f64 {
        let s = self.world.season;
        self.world.clubs[c].squad.iter().map(|&p| {
            let pl = &self.world.players[p];
            let fee = self.world.abloese.get(&p).copied().unwrap_or(0.0);
            if fee <= 0.0 || pl.youth != 0 { return 0.0; }
            let rest = (pl.contract_end + 1).saturating_sub(s).max(1);
            let her = (self.abs().saturating_sub(pl.joined) / crate::date::SEASON_DAYS).min(6);
            fee / (rest + her) as f64
        }).sum()
    }
    /// How an AI club behaves near the limit, from its one personality
    /// (akteure.rs): the thrifty sell early, the ambitious gamble.
    /// Returns (label, share of the limit at which it acts).
    pub fn ffp_ki_haltung(&self, c: usize) -> (&'static str, f64) {
        let pers = self.klub_persoenlichkeit(c);
        let basis = match pers.persona {
            "sparsam" => ("cautious", 0.92),
            "geduldig" => ("patient", 0.97),
            "ehrgeizig" => ("gambler", 1.08),
            _ => ("balanced", 1.0),
        };
        (basis.0, basis.1 + if pers.charakter == "hardliner" { 0.03 } else { 0.0 })
    }
    /// Monthly, proactive compliance (Batch C): an AI club drifting over
    /// its squad-cost limit is warned while there is still time — and,
    /// unless its personality gambles, sells a high earner to get back
    /// under the line before the season-end sanction. Same-league clubs
    /// are reported; a rival's fire sale chains like any big fact.
    pub fn ffp_ki_monat(&mut self) {
        if !self.feature("ffp") { return; } // roh
        let monat = self.abs() / 30;
        let mut taten: Vec<(usize, usize, usize, f64, f64, &'static str)> = vec![]; // club, player, buyer, fee, quote, haltung
        let mut warnungen: Vec<(usize, f64, &'static str)> = vec![];
        for c in 0..self.world.clubs.len() {
            if c == self.own || self.world.erste_von(c).is_some() || self.world.amateur(c) { continue; }
            let Some(grenze) = self.world.finanz(self.world.clubs[c].league).kaderkosten else { continue };
            let quote = self.ffp_ki_quote(c);
            let (haltung, schwelle) = self.ffp_ki_haltung(c);
            if quote <= grenze * schwelle { continue; }
            if self.ffp_ki.get(c).is_some_and(|k| k.gewarnt == monat + 1) { continue; }
            self.ffp_ki_konto(c).gewarnt = monat + 1;
            if haltung == "gambler" || self.world.clubs[c].squad.len() <= 19 {
                if self.world.clubs[c].league == self.league() { warnungen.push((c, quote, haltung)); }
                continue;
            }
            // the compliance sale: highest wage among the fringe (below
            // team level or listed), to a club that can pay and use him
            let level = self.world.clubs[c].level;
            let kandidat = self.world.clubs[c].squad.iter().copied()
                .filter(|&p| { let pl = &self.world.players[p];
                    pl.youth == 0 && pl.leihe.is_none() && (pl.ovr < level || pl.listed) && pl.value > 0.0 })
                .max_by(|&a, &b| self.world.players[a].wage.total_cmp(&self.world.players[b].wage));
            let Some(p) = kandidat else {
                if self.world.clubs[c].league == self.league() { warnungen.push((c, quote, haltung)); }
                continue;
            };
            let fee = round_money(self.world.players[p].value * 0.8);
            let kaeufer = (0..self.world.clubs.len()).filter(|&k| k != c && k != self.own
                && self.world.erste_von(k).is_none() && !self.world.amateur(k)
                && self.world.clubs[k].balance > fee
                && (self.world.clubs[k].level - self.world.players[p].ovr).abs() <= 6.0
                && self.ffp_ki_sperre(k).is_none())
                .max_by(|&a, &b| self.world.clubs[a].balance.total_cmp(&self.world.clubs[b].balance));
            match kaeufer {
                Some(k) => taten.push((c, p, k, fee, quote, haltung)),
                None => if self.world.clubs[c].league == self.league() { warnungen.push((c, quote, haltung)); },
            }
        }
        for (c, quote, haltung) in warnungen.into_iter().take(3) {
            let name = self.world.clubs[c].name.clone();
            self.fakt_melden("ffp", 1, None, Some(c),
                format!("{name}: {} ({:.0}%)", crate::ereignisse::tt(
                    "FFP warning — squad costs over the line.", "FFP-Warnung — Kaderkosten über der Grenze."),
                    quote * 100.0),
                &["media", "inbox"], (0.0, 0.0, 0.0));
            let _ = haltung;
        }
        for (c, p, k, fee, quote, haltung) in taten {
            let (cn, kn, pn) = (self.world.clubs[c].name.clone(), self.world.clubs[k].name.clone(),
                self.world.players[p].name.clone());
            self.world.clubs[c].squad.retain(|&x| x != p);
            self.world.clubs[k].squad.push(p);
            self.world.clubs[c].balance += fee;
            self.world.clubs[k].balance -= fee;
            self.world.abloese.insert(p, fee);
            let (season, lv, abs) = (self.world.season, self.world.lohnniveau(k), self.abs());
            let pl = &mut self.world.players[p];
            pl.team = k as i32;
            pl.joined = abs;
            pl.listed = false;
            pl.contract_end = season + crate::world::contract_years(pl.age) - 1;
            pl.wage = crate::world::fair_wage(pl, lv);
            let fakt = format!("{cn}: {} {pn} → {kn} ({})", crate::ereignisse::tt(
                "FFP compliance sale —", "FFP-Verkauf zur Einhaltung —"), money(fee));
            let rival = self.world.derby(self.own, c).is_some();
            let eigen_liga = self.world.clubs[c].league == self.league();
            if rival {
                self.fakt_melden("ffp", 2, Some(p), Some(c), fakt,
                    &["x", "media", "fans", "board", "inbox"], (1.0, 0.5, 0.5));
            } else if eigen_liga {
                self.fakt_melden("ffp", 1, Some(p), Some(c), fakt, &["media", "inbox"], (0.0, 0.0, 0.0));
            }
            let _ = (quote, haltung);
        }
        self.world.refresh_levels();
    }
    /// Season end for the AI clubs: the same account and sanctions as ours, computed once a season.
    /// Their result is estimated: revenue less running costs, wages and spread fees, plus sale profits.
    pub fn ffp_saison_ki(&mut self) {
        if !self.feature("ffp") { return; } // roh
        let s = self.world.season;
        let mut meldungen: Vec<(usize, u8, f64)> = vec![];
        for c in 0..self.world.clubs.len() {
            if c == self.own || self.world.erste_von(c).is_some() || self.world.amateur(c) { continue; }
            let l = self.world.clubs[c].league;
            let regel = self.world.finanz(l);
            if regel.kaderkosten.is_none() && regel.verlustgrenze.is_none() { continue; }
            let umsatz = self.world.revenue(c).max(1.0);
            let quote = self.ffp_ki_quote(c);
            let verkauf: f64 = self.world.wechsel.iter()
                .filter(|w| w.von == c as i32 && w.fee > 0.0 && w.abs >= abs_day(s, 0))
                .map(|w| w.fee * 0.5).sum();
            let erg = umsatz * (1.0 - r("ki_betriebskosten")) - self.world.wage_bill(c) - self.ffp_ki_abschreibung(c) + verkauf;
            let konto = self.ffp_ki_konto(c);
            konto.jahre.push((erg, umsatz));
            if konto.jahre.len() > 3 { konto.jahre.remove(0); }
            let n = konto.jahre.len() as f64;
            let verlust = -konto.jahre.iter().map(|x| x.0).sum::<f64>();
            let mittel = konto.jahre.iter().map(|x| x.1).sum::<f64>() / n;
            let zu_teuer = regel.kaderkosten.map_or(0.0, |g| ((quote - g) * umsatz).max(0.0));
            let zu_rot = regel.verlustgrenze.map_or(0.0, |g| (verlust - g * mittel).max(0.0));
            let drueber = zu_teuer.max(zu_rot);
            if drueber <= 0.0 { konto.stufe = konto.stufe.saturating_sub(1); continue; }
            konto.stufe = (konto.stufe + 1).min(3);
            let st = konto.stufe;
            let strafe = round_money((drueber * r("strafe_anteil")).min(umsatz * r("strafe_max")));
            if st >= 2 { konto.sperre_bis = abs_day(s + 1, if st == 2 { WINDOWS[0].1 } else { WINDOWS[1].1 } + 1); }
            if st >= 3 { konto.abzug = r(crate::id("punktabzug")) as i32; }
            self.world.clubs[c].balance -= strafe;
            if l == self.league() || st >= 2 { meldungen.push((c, st, quote)); }
        }
        for (c, st, quote) in meldungen.into_iter().take(6) {
            let name = self.world.clubs[c].name.clone();
            self.fakt_melden("ffp", if st >= 2 { 2 } else { 1 }, None, Some(c),
                format!("{name}: {}", crate::ereignisse::tt("FFP sanction.", "FFP-Sanktion.")), &["media"], (0.0, 0.0, 0.0));
            let folge = match st { 1 => t("ui.ffp.ki.folge.1").to_string(), 2 => t("ui.ffp.ki.folge.2").to_string(), _ => crate::tf!("ui.ffp.ki.folge.3", r(crate::id("punktabzug")) as i32) };
            self.msg(4, t("zentrale.k.medien"), &crate::tf!("ui.ffp.ki.titel", name), &format!("{} {folge}", crate::tf!("ui.ffp.ki.text", name, prozent(quote))), Action::None);
        }
    }
    /// After the new season's tables are set up: the points deduction.
    pub fn ffp_abzug_setzen(&mut self) {
        if !self.feature("ffp") { return; } // roh
        let a = std::mem::take(&mut self.wi.ffp.abzug);
        if a > 0 { let (l, own) = (self.league(), self.own); self.world.leagues[l].deduct.push((own, a)); }
        for c in 0..self.ffp_ki.len() {
            let a = std::mem::take(&mut self.ffp_ki[c].abzug);
            if a > 0 && c < self.world.clubs.len() { let l = self.world.clubs[c].league; self.world.leagues[l].deduct.push((c, a)); }
        }
    }

    // ------------------------------------------------------------ wage limits
    /// Highest share of the income for wages: the club's own frame, or the league's rule where it is stricter.
    pub fn gehaltsquote(&self) -> f64 {
        // what the club can put into wages without a loss (vereinsgeld.rs); a save from before keeps the old share
        let eigen = if self.world.geld > 0 { self.world.lohn_grenze(self.own) } else { f("vereinswelt", "budget.gehaltsquote") as f64 };
        if !self.feature("gehaltsgrenzen") { return eigen; } // roh
        self.world.finanz(self.league()).gehaltsquote.map_or(eigen, |g| g.min(eigen))
    }
    /// Wages of a club that count against the cap (the best paid outside it), with one wage swapped for another.
    fn deckel_summe(&self, c: usize, ausnahmen: usize, neu: f64, alt: f64) -> f64 {
        let mut v: Vec<f64> = self.world.clubs[c].squad.iter().filter(|&&p| self.world.players[p].youth == 0).map(|&p| self.world.players[p].wage).collect();
        if alt > 0.0 { if let Some(i) = v.iter().position(|&x| x == alt) { v.remove(i); } }
        if neu > 0.0 { v.push(neu); }
        v.sort_by(|a, b| b.total_cmp(a));
        v.iter().skip(ausnahmen).sum()
    }
    /// The league's salary cap in the game's money: so many times the average of the other clubs.
    pub fn gehaltsdeckel(&self, c: usize) -> Option<(f64, usize)> {
        if !self.feature("gehaltsgrenzen") { return None; } // roh
        let l = self.world.clubs[c].league;
        let r = self.world.finanz(l);
        let (faktor, aus) = (r.gehaltsdeckel?, r.deckel_ausnahmen.unwrap_or(0));
        let v: Vec<f64> = self.world.leagues[l].teams.iter().filter(|&&x| x != c).map(|&x| self.deckel_summe(x, aus, 0.0, 0.0)).collect();
        (!v.is_empty()).then(|| (v.iter().sum::<f64>() / v.len() as f64 * faktor, aus))
    }
    /// May club `c` pay `neu` instead of `alt`? Not when the wages that count then lie above the cap and have grown.
    pub fn deckel_haelt(&self, c: usize, neu: f64, alt: f64) -> bool {
        let Some((g, aus)) = self.gehaltsdeckel(c) else { return true };
        let nachher = self.deckel_summe(c, aus, neu, alt);
        nachher <= g || nachher <= self.deckel_summe(c, aus, 0.0, 0.0)
    }
    /// AI clubs: the league's wage share, but never below what the league's clubs pay on average (a world with other money must not freeze).
    pub fn gehaltsquote_ki(&self, c: usize) -> f64 {
        let std = if self.world.geld > 0 { self.world.lohn_grenze(c) } else { f("kaderschutz", "geld.gehalt_quote") as f64 };
        let l = self.world.clubs[c].league;
        let Some(g) = self.world.finanz(l).gehaltsquote.filter(|_| self.feature("gehaltsgrenzen")) else { return std }; // roh
        let (w, u) = self.world.leagues[l].teams.iter().fold((0.0, 0.0), |a, &x| (a.0 + self.world.wage_bill(x), a.1 + self.world.revenue(x)));
        g.max(w / u.max(1.0)).min(std)
    }
    /// Leagues that check the squad cost before they register a player (Italy).
    pub fn kaderkosten_gesperrt(&self, mehr: f64) -> Option<f64> {
        if !self.feature("gehaltsgrenzen") || mehr <= 0.0 { return None; } // roh
        let r = self.world.finanz(self.league());
        let g = r.kaderkosten.filter(|_| r.kaderkosten_sperre.unwrap_or(false))?;
        (self.ffp_quote() + mehr / self.ffp_umsatz() > g).then_some(g)
    }

    // ------------------------------------------------------------ TV money
    /// The club's yearly TV money at an average place: the league's average (vereinsgeld.rs) and parachute money.
    pub fn tv_grund(&self) -> f64 {
        let l = self.league();
        let jahr = self.world.fallschirm.get(&self.own).copied().unwrap_or(0) as usize;
        let schirm = if jahr == 0 { 0.0 } else { self.world.fallschirm_tabelle(l).and_then(|a| a.get(jahr - 1)).and_then(|v| v.as_f64()).unwrap_or(0.0) * 1e6 };
        self.world.liga_geld(l).tv_mittel(self.world.leagues[l].teams.len()) + schirm
    }
    /// How far the TV money of a place lies from `tv_grund` (0 = average).
    pub fn tv_abweichung(&self, platz: usize) -> f64 {
        let l = self.league();
        let n = self.world.leagues[l].teams.len();
        if self.world.geld == 0 { return tv_gewicht(platz, n, self.tv_spreizung()) - 1.0; }
        let lg = self.world.liga_geld(l);
        (lg.tv_platz(platz, n) - lg.tv_mittel(n)) / self.tv_grund().max(1.0)
    }
    /// Deviation of the TV money by the current place (0 = average); counts from the fifth match on.
    pub fn tv_platz_anteil(&self) -> f64 {
        let table = self.world.table(self.league());
        let n = table.len();
        match table.iter().position(|r| r.club == self.own) {
            Some(i) if table[i].p >= 5 => self.tv_abweichung(i + 1) * (1.0 - f("praemien", "liga_tv.zuschlag_faktor") as f64),
            // before that the place the club's strength stands for (the world's TV money of the season)
            Some(_) if self.world.geld > 0 => { let m = self.tv_grund(); if m > 0.0 { (self.club().tv - m) / m } else { 0.0 } }
            _ => 0.0,
        }
    }
    /// The TV money of the whole season for the forecast: the expected place's money moves towards the current place's as the
    /// league goes on. One month's money times twelve would book a bad start for a whole year.
    pub fn tv_jahr(&self) -> f64 {
        if !self.feature("tv_platz") { return self.tv_monat() * 12.0; } // roh
        let grund = self.tv_grund_monat() * 12.0;
        let erwartet = if self.world.geld > 0 { self.club().tv } else { grund };
        let l = self.league();
        let tab = self.world.table(l);
        let Some(i) = tab.iter().position(|r| r.club == self.own) else { return erwartet };
        let spiele = self.world.leagues[l].fixtures.iter().filter(|x| x.h == self.own || x.a == self.own).count().max(1);
        // below the average no season's end pays the held back share (praemien.rs tv_zuschlag_saison)
        let d = self.tv_abweichung(i + 1);
        let d = if d < 0.0 { d * (1.0 - f("praemien", "liga_tv.zuschlag_faktor") as f64) } else { d };
        erwartet + (grund * (1.0 + d) - erwartet) * (tab[i].p as f64 / spiele as f64).min(1.0)
    }
    /// Season end: the other clubs' TV money moves with their place, against the place their TV income stands for. Nothing is added or lost.
    pub fn tv_platz_ki(&mut self) {
        if !self.feature("tv_platz") { return; } // roh
        for l in 0..self.world.leagues.len() {
            let tab: Vec<usize> = self.world.table(l).iter().map(|r| r.club).filter(|&c| c != self.own && self.world.erste_von(c).is_none()).collect();
            let n = tab.len();
            if n < 2 || self.world.leagues[l].fixtures.iter().all(|f| f.hg < 0) { continue; }
            let lg = self.world.liga_geld(l);
            let mut nach_tv = tab.clone();
            nach_tv.sort_by(|a, b| self.world.clubs[*b].tv.total_cmp(&self.world.clubs[*a].tv));
            for (i, &c) in tab.iter().enumerate() {
                let j = nach_tv.iter().position(|&x| x == c).unwrap_or(i);
                self.world.clubs[c].balance += lg.tv_platz(i + 1, n) - lg.tv_platz(j + 1, n);
            }
        }
    }
}
/// A share as a percentage without decimals.
pub fn prozent(x: f64) -> String { format!("{:.0} %", x * 100.0) }

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); c.wirtschaft_an(); c }
    fn regel(c: &mut Career, x: impl Fn(&mut crate::ligaregeln::FinanzDatei)) {
        let mut d = (*c.world.ligaregeln).clone();
        d.land.clear();
        d.uefa.finanz = Default::default();
        x(&mut d.standard.finanz);
        c.world.ligaregeln = std::sync::Arc::new(d);
    }
    #[test]
    fn strafen_steigern_sich_und_klingen_ab() {
        let mut c = karriere();
        regel(&mut c, |r| { r.kaderkosten = Some(0.2); r.verlustgrenze = None; });
        c.wi.ffp.kaeufe.push((c.world.clubs[0].squad[0], c.ffp_umsatz() * 4.0, 0, 4));
        let k0 = c.club().balance;
        c.ffp_saison();
        assert!(c.wi.ffp.stufe == 1 && c.club().balance < k0 && c.ffp_sperre().is_none(), "first a fine");
        c.ffp_saison();
        assert!(c.wi.ffp.stufe == 2 && c.ffp_sperre().is_some(), "then the purchase ban");
        let fremd = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0).unwrap();
        assert_eq!(c.can_open(fremd).unwrap_err(), crate::tf!("ui.ffp.sperre", c.wi.ffp.sperre_bis - c.abs()));
        c.ffp_saison();
        c.ffp_abzug_setzen();
        assert!(c.world.leagues[c.league()].deduct.iter().any(|d| d.0 == 0 && d.1 == 6), "then points");
        regel(&mut c, |r| { r.kaderkosten = None; r.verlustgrenze = None; });
        c.ffp_saison();
        assert_eq!(c.wi.ffp.stufe, 2, "a clean season: one step back");
        c.aus.push("ffp".into());
        assert!(c.ffp_sperre().is_none(), "switched off: no ban");
    }
    #[test]
    fn prognose_und_verkaufsprofit() {
        let mut c = karriere();
        regel(&mut c, |r| { r.kaderkosten = Some(0.7); r.verlustgrenze = Some(0.3); });
        let umsatz = c.ffp_umsatz();
        let pr = c.ffp_prognose(umsatz * 0.4, umsatz * 0.05, 4, 0.0);
        assert!((pr.quote_nachher - pr.quote_vorher - 0.15).abs() < 1e-9, "{pr:?}");
        assert!((pr.ergebnis_vorher - pr.ergebnis_nachher - umsatz * 0.15).abs() < 1e-6, "{pr:?}");
        assert_eq!(pr.grenze, Some(0.7));
        // bought for 40, sold after two of four years for 50: book value 20, profit 30
        let p = c.world.clubs[0].squad[0];
        c.wi.ffp.kaeufe.push((p, 40e6, c.world.season.saturating_sub(2), 4));
        if c.world.season < 2 { c.world.season = 2; }
        assert!((c.ffp_buchwert(p) - 20e6).abs() < 1.0);
        let erg_vorher = c.ffp_ergebnis() + c.ffp_abschreibung();
        c.book(t("ui.game.abloesen_verkauf"), 50e6);
        assert!((c.ffp_verkauf(p, 50e6) - 30e6).abs() < 1.0);
        assert!((c.ffp_ergebnis() - erg_vorher - 30e6).abs() < 1.0, "only the profit counts");
        assert_eq!(c.ffp_buchwert(p), 0.0);
        // an academy player has no book value: the whole fee is profit
        let q = c.world.clubs[0].squad[1];
        assert_eq!(c.ffp_verkauf(q, 5e6), 5e6);
    }
    #[test]
    fn vergleich_beim_ersten_verstoss() {
        let mut c = karriere();
        regel(&mut c, |r| { r.kaderkosten = Some(0.2); r.verlustgrenze = None; });
        c.wi.ffp.kaeufe.push((c.world.clubs[0].squad[0], c.ffp_umsatz() * 4.0, 0, 4));
        c.ffp_saison();
        assert_eq!(c.wi.ffp.stufe, 1);
        assert!(c.wi.ffp.vergleich_rest > 0.0, "half the fine is still open");
        assert!(c.inbox.iter().any(|m| matches!(&m.action, Action::Wahl { art, .. } if art == "ffp:vergleich")), "the offer is in the inbox");
        c.ffp_vergleich_antwort(crate::id("annehmen"));
        assert!(c.wi.ffp.vergleich_ziel > 0.0 && c.wi.ffp.vergleich_rest == 0.0);
        // the settlement season: still over the target, so the sanction escalates to the ban
        c.world.season += 1;
        c.ffp_saison();
        assert!(c.wi.ffp.stufe >= 2 && c.ffp_sperre().is_some(), "breaking the settlement brings the ban");
        // refusing pays the rest
        let mut c = karriere();
        regel(&mut c, |r| { r.kaderkosten = Some(0.2); r.verlustgrenze = None; });
        c.wi.ffp.kaeufe.push((c.world.clubs[0].squad[0], c.ffp_umsatz() * 4.0, 0, 4));
        c.ffp_saison();
        let rest = c.wi.ffp.vergleich_rest;
        let kasse = c.club().balance;
        c.ffp_vergleich_antwort(crate::id("ablehnen"));
        assert!(rest > 0.0 && c.club().balance < kasse && c.wi.ffp.vergleich_ziel == 0.0);
    }
    #[test]
    fn ki_vereine_werden_bestraft() {
        let mut c = karriere();
        regel(&mut c, |r| { r.kaderkosten = Some(0.2); r.verlustgrenze = None; });
        let fremd = (1..c.world.clubs.len()).find(|&x| c.world.erste_von(x).is_none() && !c.world.amateur(x)).unwrap();
        let kasse = c.world.clubs[fremd].balance;
        c.ffp_saison_ki();
        assert_eq!(c.ffp_ki[fremd].stufe, 1, "first breach: a fine");
        assert!(c.world.clubs[fremd].balance < kasse);
        c.ffp_saison_ki();
        assert_eq!(c.ffp_ki[fremd].stufe, 2, "second breach: the embargo");
        assert!(c.ffp_ki_sperre(fremd).is_some());
        let p = c.world.clubs[0].squad[0];
        assert_eq!(c.zugang_verstoss(p, fremd, 1e6, false), Some("ffp_embargo"));
        c.ffp_saison_ki();
        assert_eq!(c.ffp_ki[fremd].stufe, 3, "third breach: points");
        c.ffp_abzug_setzen();
        let l = c.world.clubs[fremd].league;
        assert!(c.world.leagues[l].deduct.iter().any(|d| d.0 == fremd && d.1 == 6));
        regel(&mut c, |r| { r.kaderkosten = None; r.verlustgrenze = None; });
        c.ffp_saison_ki();
        assert_eq!(c.ffp_ki[fremd].stufe, 3, "no rule, no judgement");
    }
    #[test]
    fn ki_ffp_patuh_proaktif() {
        let mut c = karriere();
        regel(&mut c, |r| { r.kaderkosten = Some(0.2); r.verlustgrenze = None; });
        // every AI club is over a 20% line; the cautious/patient/balanced
        // ones sell a high earner before any sanction, gamblers only warn
        let vorher: Vec<usize> = c.world.clubs.iter().map(|x| x.squad.len()).collect();
        c.ffp_ki_monat();
        let verkauft = (0..c.world.clubs.len()).filter(|&x| x != c.own && c.world.clubs[x].squad.len() < vorher[x]).count();
        assert!(verkauft > 0, "compliance sales happen proactively");
        assert!(c.geschehen.ereignisse.iter().any(|e| e.art == "ffp"
            && (e.fakt.contains("compliance") || e.fakt.contains("Einhaltung") || e.fakt.contains("warning") || e.fakt.contains("Warnung"))),
            "the fact is recorded once for every channel");
        // personality decides the threshold: gamblers act latest
        let schwellen: Vec<f64> = (0..c.world.clubs.len()).filter(|&x| x != c.own)
            .map(|x| c.ffp_ki_haltung(x).1).collect();
        assert!(schwellen.iter().any(|s| *s < 1.0) && schwellen.iter().any(|s| *s > 1.0),
            "personalities differ: {schwellen:?}");
        // once a month per club, not a fire sale every call
        let nachher: Vec<usize> = c.world.clubs.iter().map(|x| x.squad.len()).collect();
        c.ffp_ki_monat();
        assert_eq!(nachher, c.world.clubs.iter().map(|x| x.squad.len()).collect::<Vec<_>>());
    }
    #[test]
    fn gehaltsgrenzen_greifen() {
        let mut c = karriere();
        let lohn = c.world.players[c.world.clubs[0].squad[0]].wage;
        regel(&mut c, |r| { r.gehaltsdeckel = Some(0.01); r.deckel_ausnahmen = Some(1); });
        assert!(!c.deckel_haelt(0, lohn, 0.0) && c.deckel_haelt(0, lohn * 0.9, lohn), "above the cap only cheaper");
        regel(&mut c, |r| { r.gehaltsquote = Some(0.1); });
        assert_eq!(c.gehaltsquote(), 0.1);
        c.aus.push("gehaltsgrenzen".into());
        assert!(c.gehaltsquote() > 0.5 && c.deckel_haelt(0, lohn, 0.0));
    }
    #[test]
    fn fernsehgeld_nach_platz() {
        for s in [1.6, 2.7, 4.0] {
            assert!(((1..=18).map(|p| tv_gewicht(p, 18, s)).sum::<f64>() - 18.0).abs() < 1e-9);
            assert!((tv_gewicht(1, 18, s) / tv_gewicht(18, 18, s) - s).abs() < 1e-9);
        }
        let mut c = karriere();
        let summe = |c: &Career| c.world.clubs.iter().map(|x| x.balance).sum::<f64>();
        for l in 0..c.world.leagues.len() { for x in c.world.leagues[l].fixtures.iter_mut() { x.hg = (x.h % 4) as i8; x.ag = (x.a % 3) as i8; } }
        let (vor, b1) = (summe(&c), c.world.clubs.iter().map(|x| x.balance).collect::<Vec<_>>());
        c.tv_platz_ki();
        assert!((summe(&c) - vor).abs() < 1.0, "nothing added or lost");
        assert!(c.world.clubs.iter().zip(&b1).any(|(x, b)| (x.balance - b).abs() > 1000.0));
    }
    /// The forecast fell from 167 to 67 million within a month: from the fifth match on it took one month's TV money by the
    /// place of that day times twelve.
    #[test]
    fn schlechter_start_senkt_die_tv_prognose_nur_anteilig() {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name.contains("Bayern")).unwrap();
        let mut c = Career::new(w, own, "Test");
        assert!(c.world.geld > 0 && c.feature("tv_platz"));
        let l = c.league();
        let tv = |c: &Career| c.einnahmen_mix()[0].1;
        let spiele: Vec<usize> = { let f = &c.world.leagues[l].fixtures; let mut v: Vec<usize> = (0..f.len()).filter(|&i| f[i].h == own || f[i].a == own).collect(); v.sort_by_key(|&i| f[i].day); v };
        let spielen = |c: &mut Career, n: usize, sieg: bool| for &i in &spiele[..n] { let f = &mut c.world.leagues[l].fixtures[i]; (f.hg, f.ag) = if (f.h == own) == sieg { (3, 0) } else { (0, 3) }; };
        let vor = tv(&c);
        spielen(&mut c, 5, false);
        let jetzt = tv(&c);
        assert!(jetzt < vor && jetzt > vor * 0.8, "five defeats: {} -> {}", money(vor), money(jetzt));
        // after the last match the forecast is what the place pays: month by month, and the extra for a good place
        spielen(&mut c, spiele.len(), false);
        assert!((tv(&c) - c.tv_monat() * 12.0).abs() < 1.0, "last: {} {}", money(tv(&c)), money(c.tv_monat() * 12.0));
        spielen(&mut c, spiele.len(), true);
        assert!((tv(&c) - c.tv_grund() * (1.0 + c.tv_abweichung(1))).abs() < 1.0, "champion: {}", money(tv(&c)));
    }
    /// The TV money fell from 40 to 23 million after a good European season: prizes, sales and loans counted as regular
    /// income and pulled the money scale down.
    #[test]
    fn preisgeld_senkt_das_fernsehgeld_nicht() {
        let lauf = |extra: &str| {
            let mut c = karriere();
            for _ in 0..6 { c.wirtschaft_monat(); if !extra.is_empty() { c.book(t(extra), 20e6); } }
            c.skala()
        };
        let ohne = lauf("");
        for k in ["ui.game.praemien_europapokal", "vw.art.praemie_wettbewerb", "ui.game.abloesen_verkauf", "kr.auszahlung"] { assert!((lauf(k) - ohne).abs() < 1e-9, "{k}"); }
    }
}
