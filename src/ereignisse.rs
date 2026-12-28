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
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Wahl {
    pub tag: u32,
    pub art: String,
    pub key: String,
    pub spieler: Option<usize>,
    pub ereignis: u64,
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
}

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
        if let Some(e) = self.geschehen.ereignisse.iter().rev().find(|e| e.art == art && e.spieler == spieler && abs.saturating_sub(e.tag) <= 3) {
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
            spieler, verein, fakt, kanaele: vec![], status: "offen".into() });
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
        self.geschehen.wahlen.push(Wahl { tag, art: art.into(), key: key.into(), spieler, ereignis });
        if self.geschehen.wahlen.len() > 200 { self.geschehen.wahlen.drain(..40); }
    }

    /// A sale lands: if you publicly denied this player's rumour recently,
    /// everyone remembers. Credibility, fans, media and board all pay, the
    /// insider who was right gains, and X + inbox tell the same fact.
    pub fn verkauf_gedaechtnis(&mut self, p: usize) {
        let abs = self.abs();
        let name = self.world.players.get(p).map(|x| x.name.clone()).unwrap_or_default();
        let dementi = self.geschehen.wahlen.iter().rev().find(|w| w.spieler == Some(p)
            && (w.key == "deny" || w.key == "dementieren" || w.key == "bantah")
            && abs.saturating_sub(w.tag) <= 45).map(|w| w.tag);
        let fakt = format!("{} {}", name, tt("has been sold.", "wurde verkauft."));
        let id = self.welt_ereignis("verkauf", 1, if dementi.is_some() { 2 } else { 1 }, Some(p), None, fakt.clone());
        if let Some(tag) = dementi {
            self.kred(-12.0);
            self.geschehen.insider_treffer += 1;
            let grund = tt("Denied it, then sold him", "Dementiert, dann verkauft");
            self.klima(-3.0, -4.0, -2.0, grund);
            if self.world.players.get(p).is_some() { self.beziehung(p, -3.0, grund); }
            let text = format!("{} {} {} {} {}",
                tt("You denied the", "Sie dementierten das"), name,
                tt("rumour", "Gerücht"), abs.saturating_sub(tag),
                tt("days ago. He has just been sold. The insider was right all along. 📌", "Tage zuvor. Jetzt ist er verkauft. Der Insider hatte recht. 📌"));
            self.x_post_system("insider", text, "saga", true);
            self.welt_kanal(id, "x");
            self.msg(4, "X", tt("Your denial is being quoted back at you", "Ihr Dementi wird zitiert"),
                &format!("{fakt} {}", tt("Fans and media remember the denial; your credibility took a hit.", "Fans und Medien erinnern sich; Ihre Glaubwürdigkeit leidet.")), Action::None);
            self.welt_kanal(id, "inbox");
            if let Some(e) = self.geschehen.ereignisse.iter_mut().find(|e| e.id == id) { e.status = "dementi_gebrochen".into(); }
        }
    }

    /// A signing lands: confirmations you made earlier now look honest.
    pub fn zugang_gedaechtnis(&mut self, p: usize) {
        let name = self.world.players.get(p).map(|x| x.name.clone()).unwrap_or_default();
        let fakt = format!("{} {}", name, tt("has signed.", "hat unterschrieben."));
        let id = self.welt_ereignis("zugang", 1, 1, Some(p), Some(self.own), fakt);
        self.welt_kanal(id, "x");
        self.welt_kanal(id, "media");
    }

    /// System post into the X feed from the event engine (same archive).
    pub fn x_post_system(&mut self, autor: &str, text: String, art: &str, wichtig: bool) {
        self.social_an();
        self.social.naechste_id += 1;
        let id = self.social.naechste_id;
        let tag = self.abs();
        let likes = 500 + (id % 97) * 130;
        self.social.beitraege.insert(0, crate::social::Beitrag { id, autor: autor.into(), text, foto: None,
            likes, gemocht: false, kommentare: vec![], tag, art: art.into(), ton: String::new(), wichtig });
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
        // Which player does this post concern? The latest rumour event, else the author.
        let spieler = self.geschehen.ereignisse.iter().rev()
            .find(|e| (e.art == "geruecht" || e.art == "saga") && e.spieler.is_some())
            .and_then(|e| e.spieler)
            .or_else(|| self.social_konto(&b.autor).and_then(|k| k.spieler));
        let ev = self.geschehen.ereignisse.iter().rev().find(|e| e.spieler == spieler && spieler.is_some()).map(|e| e.id).unwrap_or(0);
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
            let quote = match key {
                "deny" => tt("Strong words from the manager. If he leaves now, this post comes back. 📌", "Klare Worte des Trainers. Geht er jetzt, kommt dieser Post zurück. 📌"),
                "confirm" => tt("He said the quiet part out loud. This saga just moved. 👀", "Er hat es offen gesagt. Diese Saga bewegt sich. 👀"),
                _ => tt("The manager has spoken. The timeline has opinions.", "Der Trainer hat gesprochen. Die Timeline hat Meinungen."),
            };
            self.x_post_system("pundit", quote.into(), "saga", b.wichtig);
            self.x_post_system("fans", tt("Our manager. That's the post. ❤️", "Unser Trainer. Mehr muss man nicht sagen. ❤️").into(), "alltag", false);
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

    pub fn x_eigen(&mut self, key: &str) -> Result<String, String> {
        self.social_an();
        let abs = self.abs();
        if self.geschehen.x_eigen_zuletzt == abs + 1 {
            return Err(tt("One statement a day is enough.", "Eine Stellungnahme am Tag reicht.").into());
        }
        let verein = self.club().name.clone();
        let star = self.squad().into_iter().max_by(|&a, &b| self.world.players[a].ovr.partial_cmp(&self.world.players[b].ovr).unwrap_or(std::cmp::Ordering::Equal));
        let star_name = star.map(|p| self.world.players[p].name.clone()).unwrap_or_default();
        let (text, fans, medien, board) = match key {
            "deny_rumour" => {
                let p = self.geschehen.ereignisse.iter().rev().find(|e| e.art == "geruecht").and_then(|e| e.spieler);
                let n = p.and_then(|p| self.world.players.get(p)).map(|x| x.name.clone()).unwrap_or(star_name.clone());
                self.wahl_merken("x_eigen", "deny", p, 0);
                (format!("{} {} {}", tt("For the last time: ", "Zum letzten Mal:"), n, tt("is not for sale. 🔒", "ist unverkäuflich. 🔒")), 1.5, 1.0, 0.5)
            }
            "welcome" => (format!("{} {}", tt("Welcome to", "Willkommen bei"), verein), 1.4, 0.8, 0.4),
            "match_view" => (tt("We take the positives, we own the negatives, and we go again. That is football.", "Wir nehmen das Positive mit, stehen zum Negativen und machen weiter. So ist Fußball.").into(), 0.8, 1.0, 0.3),
            "praise_player" => (format!("{} {}", star_name, tt("— what a professional. A privilege to coach him. ⭐", "— was für ein Profi. Ein Privileg, ihn zu trainieren. ⭐")), 1.0, 0.5, 0.2),
            "rally_fans" => (tt("Big week ahead. We need every single one of you. 🔊", "Große Woche vor uns. Wir brauchen jeden Einzelnen von euch. 🔊").into(), 1.8, 0.3, 0.2),
            "clarify_injury" => (tt("Injury update: the medical team is on it, and we will not rush anyone back.", "Verletzungs-Update: Die Mediziner sind dran, wir überstürzen nichts.").into(), 0.4, 0.9, 0.3),
            "dig_rival" => (tt("Some clubs talk. We work. See you on the pitch. 😏", "Manche Klubs reden. Wir arbeiten. Wir sehen uns auf dem Platz. 😏").into(), 1.2, -0.8, -0.6),
            _ => return Err(tt("Unknown statement.", "Unbekannte Stellungnahme.").into()),
        };
        self.geschehen.x_eigen_zuletzt = abs + 1;
        self.wahl_merken("x_eigen", key, star, 0);
        self.klima(fans, medien, board, tt("Your statement on X", "Ihre Stellungnahme auf X"));
        if key == "praise_player" { if let Some(p) = star { self.beziehung(p, 2.0, tt("Praised on X", "Auf X gelobt")); } }
        if key == "dig_rival" { self.social_sembrono_pub(); }
        self.x_post_system("ich", text, "eigen", true);
        self.x_post_system("pundit", tt("The manager sets the agenda again. The replies are... lively.", "Der Trainer setzt wieder die Agenda. Die Antworten sind... lebhaft.").into(), "alltag", false);
        Ok(tt("Posted on X.", "Auf X gepostet.").into())
    }

    /// Staff handle routine posts when delegated; big ones still wait for you.
    pub fn x_delegation_tick(&mut self) {
        if !self.geschehen.delegiert { return; }
        let routine: Vec<u64> = self.social.beitraege.iter().filter(|b| !b.wichtig && b.autor != "ich"
            && !self.geschehen.x_beantwortet.iter().any(|x| x.0 == b.id)).map(|b| b.id).collect();
        for id in routine { self.geschehen.x_beantwortet.push((id, "delegiert".into())); }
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
        let (sh, sa) = if heim { (res.sh, res.sa) } else { (res.sa, res.sh) };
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
        if positiv.is_empty() { positiv.push(tt("The team stayed in the game until the end.", "Das Team blieb bis zum Ende im Spiel.").into()); }
        if negativ.is_empty() { negativ.push(tt("Little to criticise — keep the standards.", "Wenig zu kritisieren — Maßstab halten.").into()); }
        let erk = Erklaerung { szenario: szenario.into(), positiv, negativ, tag: self.abs() };
        self.geschehen.erklaerung = Some(erk.clone());
        let fakt = format!("{} {}:{} {} — {}", self.club().name, gf, ga, opp_name, szenario);
        let wichtig = if derby || szenario.contains("Comeback") || spaet_a || spaet_f { 2 } else { 1 };
        let id = self.welt_ereignis("spiel", 1, wichtig, None, Some(opp), fakt);
        self.welt_kanal(id, "x"); self.welt_kanal(id, "media"); self.welt_kanal(id, "fans"); self.welt_kanal(id, "board");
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
    pub fn dialog_start(&mut self, art: &str) -> Result<String, String> {
        self.social_an();
        let farbe = self.club().c1;
        let (partner, rolle, text, meter_label, meter, ziel) = match art {
            "agent" => {
                let star = self.squad().into_iter().max_by(|&a, &b| self.world.players[a].ovr.partial_cmp(&self.world.players[b].ovr).unwrap_or(std::cmp::Ordering::Equal));
                let n = star.map(|p| self.world.players[p].name.clone()).unwrap_or_default();
                (tt("The agent", "Der Berater").into(), format!("{} {n}", tt("Agent of", "Berater von")),
                 format!("{} {} {}", tt("Coach, my client", "Trainer, mein Klient"), n, tt("is happy here — but happiness has a price. Other clubs are calling.", "ist hier glücklich — aber Glück hat einen Preis. Andere Klubs rufen an.")),
                 tt("Patience", "Geduld").into(), 62.0, "vertrag".into())
            }
            "board" => {
                let sent = ((self.fans_eff() + self.media) / 2.0).round();
                (tt("The president", "Der Präsident").into(), tt("Board", "Vorstand").into(),
                 format!("{} {}%. {}", tt("We read the mood out there — fans and media sit around", "Wir lesen die Stimmung — Fans und Medien liegen bei"), sent,
                    tt("Convince us the project is on track.", "Überzeugen Sie uns, dass das Projekt auf Kurs ist.")),
                 tt("Trust", "Vertrauen").into(), self.mensch.vorstand, "vertrauen".into())
            }
            "interview_vor" => (tt("The reporter", "Der Reporter").into(), tt("Pre-match interview", "Interview vor dem Spiel").into(),
                tt("Big match coming up. Are you feeling the pressure, or is this where you thrive?", "Großes Spiel steht an. Spüren Sie den Druck — oder blühen Sie hier auf?").into(),
                tt("Composure", "Gelassenheit").into(), 55.0, "presse".into()),
            "interview_nach" => {
                let sz = self.geschehen.erklaerung.as_ref().map(|e| e.szenario.clone()).unwrap_or_else(|| tt("That match", "Dieses Spiel").into());
                (tt("The reporter", "Der Reporter").into(), tt("Post-match interview", "Interview nach dem Spiel").into(),
                 format!("{sz}. {}", tt("Your verdict, coach — and no clichés, please.", "Ihr Fazit, Trainer — und bitte keine Floskeln.")),
                 tt("Composure", "Gelassenheit").into(), 55.0, "presse".into())
            }
            "job" => (tt("The sporting director", "Der Sportdirektor").into(), tt("Job interview", "Bewerbungsgespräch").into(),
                tt("Why you? Sell us your project in one breath.", "Warum Sie? Verkaufen Sie uns Ihr Projekt in einem Atemzug.").into(),
                tt("Impression", "Eindruck").into(), 50.0, "job".into()),
            "presse" => (tt("The press pack", "Die Pressemeute").into(), tt("Press conference", "Pressekonferenz").into(),
                tt("Coach, the rumours won't stop. Is your best player staying — yes or no?", "Trainer, die Gerüchte hören nicht auf. Bleibt Ihr bester Spieler — ja oder nein?").into(),
                tt("Control of the room", "Kontrolle im Raum").into(), 58.0, "presse".into()),
            _ => return Err(tt("Unknown conversation.", "Unbekanntes Gespräch.").into()),
        };
        self.geschehen.dialog = Some(Dialog { art: art.into(), partner, rolle, text, meter_label, meter,
            runde: 1, runden: 3, optionen: dialog_optionen(art, 1), farbe, stimmung: 0.0, ziel });
        Ok(tt("The conversation begins.", "Das Gespräch beginnt.").into())
    }
    pub fn dialog_stand(&self) -> Option<Dialog> { self.geschehen.dialog.clone() }
    pub fn dialog_wahl(&mut self, key: &str) -> Result<String, String> {
        let Some(mut d) = self.geschehen.dialog.clone() else { return Err(tt("No conversation open.", "Kein Gespräch offen.").into()) };
        if !d.optionen.iter().any(|o| o.0 == key) { return Err(tt("That answer is not available.", "Diese Antwort gibt es nicht.").into()); }
        self.wahl_merken("dialog", &format!("{}:{key}", d.art), None, 0);
        let delta = match key {
            "calm" | "honest" | "project" | "respect" => 12.0,
            "firm" | "ambition" | "deny" => 6.0,
            "joke" => 3.0,
            "attack" | "blame" => -14.0,
            "evade" | "ignore" => -8.0,
            _ => 0.0,
        };
        d.meter = (d.meter + delta).clamp(0.0, 100.0);
        d.stimmung += delta;
        if d.runde >= d.runden {
            self.geschehen.dialog = None;
            let gut = d.meter >= 60.0;
            let (fans, medien, board) = match d.art.as_str() {
                "board" => (0.0, 0.0, if gut { 4.0 } else { -4.0 }),
                "agent" => (0.0, if gut { 1.0 } else { -1.0 }, if gut { 1.0 } else { -1.0 }),
                "job" => (0.0, if gut { 2.0 } else { -1.0 }, 0.0),
                _ => (if gut { 1.5 } else { -1.5 }, if gut { 2.0 } else { -2.0 }, if gut { 1.0 } else { -1.0 }),
            };
            self.klima(fans, medien, board, tt("The conversation", "Das Gespräch"));
            if gut { self.kred(3.0); } else { self.kred(-3.0); }
            let fakt = format!("{}: {}", d.rolle, if gut { tt("ended well.", "endete gut.") } else { tt("ended badly.", "endete schlecht.") });
            let id = self.welt_ereignis("dialog", 1, 1, None, None, fakt);
            self.welt_kanal(id, "media");
            if gut && d.art == "agent" {
                if let Some(p) = self.squad().into_iter().max_by(|&a, &b| self.world.players[a].ovr.partial_cmp(&self.world.players[b].ovr).unwrap_or(std::cmp::Ordering::Equal)) {
                    self.beziehung(p, 2.0, tt("Agent talks went well", "Beratergespräch lief gut"));
                }
            }
            return Ok(if gut { tt("That landed well.", "Das kam gut an.").into() } else { tt("That did not land.", "Das kam nicht gut an.").into() });
        }
        d.runde += 1;
        d.text = dialog_folge(&d.art, d.runde, delta);
        d.optionen = dialog_optionen(&d.art, d.runde);
        self.geschehen.dialog = Some(d);
        Ok(tt("They react…", "Sie reagieren…").into())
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
                self.wahl_merken("vertrag", "terminate", None, 0);
                self.dialog_start("board")?;
                Ok(tt("The board wants to talk first.", "Der Vorstand will erst reden.").into())
            }
            _ => Err(tt("Unknown action.", "Unbekannte Aktion.").into()),
        }
    }
}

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
        (_, 1) => vec![("calm", "Stay calm and clear", "Ruhig und klar"), ("honest", "Be honest", "Ehrlich sein"), ("attack", "Attack the question", "Frage angreifen")],
        (_, 2) => vec![("deny", "Deny it flatly", "Klar dementieren"), ("joke", "Deflect with humour", "Mit Humor ablenken"), ("evade", "No comment", "Kein Kommentar")],
        (_, _) => vec![("respect", "Thank them and go", "Danken und gehen"), ("firm", "Last word is mine", "Letztes Wort gehört mir"), ("ignore", "Walk out", "Rausgehen")],
    };
    o.into_iter().map(|(k, en, d)| (k.into(), tt(en, d).into())).collect()
}
fn dialog_folge(art: &str, runde: u8, delta: f32) -> String {
    let gut = delta > 0.0;
    match (art, runde, gut) {
        ("agent", 2, true) => tt("He softens. \"Show me this project of yours, then.\"", "Er wird weicher. „Dann zeigen Sie mir Ihr Projekt.“").into(),
        ("agent", 2, false) => tt("His smile thins. \"Careful, coach. Phones ring both ways.\"", "Sein Lächeln wird dünn. „Vorsicht, Trainer. Telefone klingeln in beide Richtungen.“").into(),
        ("agent", _, true) => tt("A handshake is close. One more push.", "Ein Handschlag ist nah. Noch ein Schritt.").into(),
        ("agent", _, false) => tt("He stands up. \"We will see what the summer brings.\"", "Er steht auf. „Wir sehen, was der Sommer bringt.“").into(),
        ("board", 2, true) => tt("Nods around the table. \"And what do you need from us?\"", "Nicken am Tisch. „Und was brauchen Sie von uns?“").into(),
        ("board", 2, false) => tt("Silence. The president folds his arms.", "Stille. Der Präsident verschränkt die Arme.").into(),
        ("board", _, true) => tt("The room is with you. Close it.", "Der Raum ist bei Ihnen. Schließen Sie es ab.").into(),
        ("board", _, false) => tt("\"Results, coach. Soon.\" The meeting is nearly over.", "„Ergebnisse, Trainer. Bald.“ Das Treffen ist fast vorbei.").into(),
        ("job", 2, true) => tt("They lean in. \"And your weaknesses?\"", "Sie lehnen sich vor. „Und Ihre Schwächen?“").into(),
        ("job", 2, false) => tt("A glance is exchanged. \"Hm. Continue.\"", "Ein Blick wird gewechselt. „Hm. Weiter.“").into(),
        ("job", _, true) => tt("You can feel it turning. Finish strong.", "Es dreht sich. Stark schließen.").into(),
        ("job", _, false) => tt("The pen stops moving. One last chance.", "Der Stift hält an. Eine letzte Chance.").into(),
        (_, 2, true) => tt("The room settles. The next question comes softer.", "Der Raum beruhigt sich. Die nächste Frage kommt weicher.").into(),
        (_, 2, false) => tt("Cameras click faster. They smell blood.", "Kameras klicken schneller. Sie riechen Blut.").into(),
        (_, _, true) => tt("You own the room now. Land it.", "Der Raum gehört Ihnen. Landen Sie es.").into(),
        (_, _, false) => tt("One last question, shouted over the noise.", "Eine letzte Frage, über den Lärm gerufen.").into(),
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
}
