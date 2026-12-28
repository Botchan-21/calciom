//! Batch 3 (match & people): promises to players that can be called in, derby/fan memory helpers,
//! team-talk reactions, medical risk figures and the international-break request. The engines themselves
//! already exist (medien.rs press/rumours, prematch.rs/rest3.rs talks, medizin.rs rehab, rivalitaet.rs,
//! ehrungen.rs awards); this module only adds what the phone pages need on top of them.
use crate::game::*;
use crate::inhalt::t;

impl Career {
    /// Is the match against this club a derby, and how hot is it (0…100)? Real rivalries first (is_derby),
    /// then the rivalries grown from the own history (rivalitaet.rs).
    pub fn derby_info(&self, opp: usize) -> Option<(String, f32)> {
        if let Some(name) = self.world.derby(self.own, opp) {
            let hitze = self.rivale_verein(opp).map(|r| r.hitze).unwrap_or(70.0);
            return Some((name.to_string(), hitze.max(70.0)));
        }
        self.rivale_verein(opp).map(|r| (t("ui.b3.derby_rivalitaet").to_string(), r.hitze))
    }
    /// The next match if it is a derby: (opponent, name, heat, days to go). Drives the red derby mode.
    pub fn derby_naechstes(&self) -> Option<(usize, String, f32, u32)> {
        let f = self.next_match()?;
        let opp = if f.h == self.own { f.a } else { f.h };
        let (name, hitze) = self.derby_info(opp)?;
        Some((opp, name, hitze, f.day.saturating_sub(self.world.day)))
    }

    /// The pre-match talk from the phone, with every starter's reaction (morale before/after) for the list.
    pub fn pep_talk_vor(&mut self, ziel: usize, ton: usize, fokus: usize) -> Result<(String, Vec<(usize, f32)>), String> {
        let vorher: Vec<(usize, f32)> = self.xi.iter().map(|&p| (p, self.world.players[p].morale)).collect();
        let satz = self.teamgespraech_vor(ziel.min(2), ton.min(4), fokus.min(1))?;
        let reaktionen = vorher.into_iter().map(|(p, m)| (p, self.world.players[p].morale - m)).collect();
        Ok((satz, reaktionen))
    }
    /// The half-time talk from the phone: the score at the break decides which tone fits (rest3.rs).
    pub fn pep_talk_halbzeit(&mut self, gf: u8, ga: u8, ton: &str) -> (String, Vec<(usize, f32)>) {
        let vorher: Vec<(usize, f32)> = self.xi.iter().map(|&p| (p, self.world.players[p].morale)).collect();
        let satz = self.halbzeit_antwort(Self::halbzeit_stand(gf, ga), ton);
        let reaktionen = vorher.into_iter().map(|(p, m)| (p, self.world.players[p].morale - m)).collect();
        (satz, reaktionen)
    }

    /// The physio's relapse estimate in percent if the player is rushed back now (frueh_einsetzen/fitspritze):
    /// the daily relapse basis of medizin.toml over the risk window, scaled by the phase factor. An estimate,
    /// shown as such; the real roll stays in medizin_tag.
    pub fn medizin_risiko(&self, p: usize) -> Option<f32> {
        let st = self.verletzung_stand(p)?;
        let basis = crate::regeln::f("medizin", "reha.rueckfall_basis");
        let tage = crate::regeln::f("medizin", "reha.rueckfall_tage");
        let rest_anteil = (st.rest as f32 / st.gesamt.max(1) as f32).clamp(0.0, 1.0);
        Some((basis * tage * st.rueckfall * (0.5 + rest_anteil) * 100.0).clamp(1.0, 85.0))
    }
    /// Force a player back for the big match: the doctor's warning is on record, the player is glad or wary
    /// by character, and if he breaks down again the board and fans remember who decided it (medizin_tag
    /// rolls the relapse; the blame lands here through the news when it happens is too late to know, so the
    /// decision itself is what moves the needles a little).
    pub fn medizin_zwingen(&mut self, p: usize, spritze: bool) -> Result<String, String> {
        let risiko = self.medizin_risiko(p).unwrap_or(0.0);
        let n = self.world.players[p].name.clone();
        let derby = self.derby_naechstes().is_some();
        let text = if spritze { self.fitspritze(p)? } else { self.frueh_einsetzen(p)? };
        self.moral_wirkung(p, if derby { 2.0 } else { -1.0 }, 0, t("ui.b3.medizin_zwingen_grund"));
        self.klima(0.0, 0.0, -0.5, &crate::tf!("ui.b3.medizin_zwingen_klima", n.clone()));
        if derby {
            self.news_eigen(&crate::tf!("ui.b3.medizin_derby_titel", n), &crate::tf!("ui.b3.medizin_derby_text", format!("{risiko:.0}")));
        }
        Ok(format!("{text} {}", crate::tf!("ui.b3.medizin_risiko_text", format!("{risiko:.0}"))))
    }

    /// Ask the federation to limit a player's minutes in the international break. They may agree (he comes
    /// back fresher) or refuse; the player hears of it either way. Once per break and player.
    pub fn laenderspiel_bitte(&mut self, p: usize) -> Result<String, String> {
        if p >= self.world.players.len() || self.world.players[p].team != self.own as i32 {
            return Err(t("ui.b3.versprechen_unmoeglich").into());
        }
        let key = format!("bitte:{p}");
        let abs = self.abs();
        if self.me.themen.iter().any(|x| x.0 == key && abs < x.1 + 40) {
            return Err(t("ui.b3.bitte_schon").into());
        }
        self.me.themen.push((key, abs));
        let n = self.world.players[p].name.clone();
        let land = crate::nationen::name_anzeige(&self.world, self.world.players[p].nat);
        let ja = crate::mensch::zufall(&["bitte", &self.world.players[p].id.to_string(), &abs.to_string()]) < 0.55;
        if ja {
            self.world.players[p].fit = (self.world.players[p].fit + 6.0).min(100.0);
            self.moral_wirkung(p, -1.0, 0, t("ui.b3.bitte_grund"));
            self.msg(1, &land, &crate::tf!("ui.b3.bitte_ja_titel", n.clone()), &crate::tf!("ui.b3.bitte_ja_text", n.clone()), Action::None);
            Ok(crate::tf!("ui.b3.bitte_ja_text", n))
        } else {
            self.moral_wirkung(p, 1.0, 0, t("ui.b3.bitte_grund"));
            self.msg(1, &land, &crate::tf!("ui.b3.bitte_nein_titel", n.clone()), &crate::tf!("ui.b3.bitte_nein_text", n.clone()), Action::None);
            Ok(crate::tf!("ui.b3.bitte_nein_text", n))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versprechen_ueber_mensch_system() {
        // promises ride on the existing mensch.rs system (spielzeit/rolle/vertrag/gehalt/freigabe)
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let p = c.squad()[0];
        c.versprechen_geben(p, "rolle");
        assert_eq!(c.mensch.versprechen.len(), 1);
        assert!(c.mensch.versprechen[0].frist > c.abs());
    }
    #[test]
    fn derby_und_pep_talk() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        // a grown rivalry makes the next opponent a derby
        if let Some(f) = c.next_match() {
            let opp = if f.h == c.own { f.a } else { f.h };
            assert!(c.derby_info(opp).is_none() || c.derby_naechstes().is_some());
            c.rivalen.push(crate::rivalitaet::Rivale { verein: opp, hitze: 80.0, grund: String::new(), saison: 0 });
            let d = c.derby_naechstes().expect("derby mode");
            assert_eq!(d.0, opp);
            assert!(d.2 >= 80.0);
        }
        while c.today_match().is_none() { c.end_day().unwrap(); }
        c.auto_lineup();
        let e = c.spiel_erwartung().unwrap();
        let (satz, reaktionen) = c.pep_talk_vor(e.ziel, e.ton, e.fokus).unwrap();
        assert!(!satz.is_empty() && reaktionen.len() == c.xi.len(), "every starter reacts");
        assert!(c.pep_talk_vor(e.ziel, e.ton, e.fokus).is_err(), "one talk per match");
        let (satz, _) = c.pep_talk_halbzeit(0, 2, "hart");
        assert!(!satz.is_empty());
    }
    #[test]
    fn medizin_risiko_und_bitte() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let p = c.squad()[1];
        c.world.players[p].inj = 20;
        c.world.players[p].ent.inj_gesamt = 28;
        let r = c.medizin_risiko(p).expect("risk figure");
        assert!((1.0..=85.0).contains(&r), "{r}");
        assert!(c.medizin_zwingen(p, false).is_ok());
        assert_eq!(c.world.players[p].inj, 0, "he is back, at his risk");
        assert!(c.laenderspiel_bitte(p).is_ok());
        assert!(c.laenderspiel_bitte(p).is_err(), "once per break");
    }
}
