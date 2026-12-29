//! The phone's views and commands (mobile-ansicht.md 2.4, Teil 3 Stufe 1): small JSON forms built on the PC from the
//! career (texts already translated), never the whole career; commands call the same functions as the PC buttons.
//! "Tag weiter" and "Bis zum nächsten Ereignis" need the app and are handled in main.rs.
use crate::game::{Action, Career, Wo};
use crate::world::{money, pos_de, FORMATIONS};
use serde_json::{json, Value};

mod seiten5;

/// Phone UI version, mirrored as UI_VERSION in web/handy.html. The phone reloads
/// itself once when the served page is older, so a rebuild never leaves a stale UI.
pub const UI_VERSION: &str = "6.1";

fn t(k: &str) -> &'static str { crate::inhalt::t(k) }
fn farbe(c: u32) -> String { format!("#{:06x}", c & 0xffffff) }

/// Gives every message without a number one (saves from before the number).
pub fn nummern(c: &mut Career) {
    for i in (0..c.inbox.len()).rev() { if c.inbox[i].id == 0 { c.msg_id += 1; c.inbox[i].id = c.msg_id; } }
}

pub fn seite(c: &mut Career, name: &str, stand: u64) -> Value {
    nummern(c);
    let kopf = kopf(c, stand);
    // a player profile rides in the page name ("spieler:123"), the route only carries one segment
    let mut inhalt = if let Some(q) = name.strip_prefix("ranglisten:") {
        seiten5::ranglisten(c, q.parse().unwrap_or_else(|_| c.league()))
    } else if let Some(q) = name.strip_prefix("vstat:") {
        let (l, vor) = q.split_once(',').map(|(a, b)| (a.parse().unwrap_or_else(|_| c.league()), b == "1"))
            .unwrap_or((c.league(), false));
        seiten5::vstat(c, l, vor)
    } else if let Some(q) = name.strip_prefix("nt:") {
        seiten5::nt_wettbewerbe(c, q)
    } else if let Some(q) = name.strip_prefix("u21w:") {
        seiten5::u21_wettbewerbe(c, q)
    } else if let Some(q) = name.strip_prefix("handbuch:") {
        seiten5::handbuch(q)
    } else if let Some(q) = name.strip_prefix("suche:") {
        suche(c, q)
    } else if let Some(id) = name.strip_prefix("spieler:") {
        id.parse::<usize>().ok().and_then(|p| spieler(c, p)).unwrap_or_else(|| json!({"nur_pc": true}))
    } else {
        match name {
            "stand" => Value::Null,
            "zentrale" => zentrale(c),
            "post" => post(c),
            "kader" => kader(c),
            "taktik" => taktik(c),
            // UI v4 (Club drawer): playing style, full instructions, set pieces; Social Media (stage 2)
            "gaya" => gaya(c),
            "instruksi" => instruksi(c),
            "setpiece" => setpiece(c),
            "sosial" => sozial(c),
            "vertrag" => vertrag(c),
            "dialog" => dialog_seite(c),
            "tabelle" => tabelle(c),
            "markt" => markt(c),
            "training" => training(c),
            "scouting" => scouting(c),
            "verhandlungen" => verhandlungen(c),
            "kalender" => kalender(c),
            "medizin" => medizin(c),
            "finanzen" => finanzen(c),
            "ffp" => ffp(c),
            "akademie" => akademie(c),
            "spieltag" => spieltag(c),
            "registrierung" => registrierung(c),
            "personal" => personal(c),
            "medien" => medien(c),
            "zeitung" => zeitung(c),
            "kabine" => kabine(c),
            "fans" => fans(c),
            "awards" => awards(c),
            "national" => national(c),
            "vorstand" => vorstand(c),
            "sponsoren" => sponsoren(c),
            "stadion" => stadion(c),
            "analyse" => analyse(c),
            "geschichte" => geschichte(c),
            "manager" => manager(c),
            // Batch 5: the last laptop pages, so no menu entry is "Soon" any more
            "zusagen" => seiten5::zusagen(c),
            "kit" => seiten5::kit(c),
            "planung" => seiten5::planung(c),
            "jugendnetz" => seiten5::jugendnetz(c),
            "partner" => seiten5::partner(c),
            "zweite" => seiten5::zweite(c),
            "galerie" => seiten5::galerie(c),
            "ranglisten" => seiten5::ranglisten(c, c.league()),
            "vstat" => seiten5::vstat(c, c.league(), false),
            "koeffizienten" => seiten5::koeffizienten(c),
            "vereinswelt" => seiten5::vereinswelt(c),
            "nt_wettbewerbe" => seiten5::nt_wettbewerbe(c, ""),
            "u21wettbewerbe" => seiten5::u21_wettbewerbe(c, ""),
            "skilltree" => seiten5::skilltree(c),
            "privat" => seiten5::privat(c),
            "tagebuch" => seiten5::tagebuch(c),
            "einstellungen" => seiten5::einstellungen(c),
            "handbuch" => seiten5::handbuch(""),
            "regeln" => seiten5::regeln(),
            "prodetails" => seiten5::prodetails(c),
            "portal" => seiten5::portal(c),
            _ => json!({"nur_pc": true}),
        }
    };
    if matches!(name, "spieltag" | "analyse" | "zentrale") {
        if let Some((sz, pos, neg)) = c.letzte_erklaerung() {
            inhalt["erklaerung"] = json!({"szenario": sz, "positiv": pos, "negativ": neg});
        }
    }
    json!({"kopf": kopf, "seite": inhalt})
}

fn kopf(c: &Career, stand: u64) -> Value {
    let cl = c.club();
    let heute = c.today_match().is_some();
    json!({
        "stand": stand, "verein": cl.name, "vid": cl.id, "farbe": farbe(cl.c1), "farbe2": farbe(cl.c2), "kurz": cl.short,
        "datum": crate::date::short(c.world.season, c.world.day), "ungelesen": c.unread(), "offen": c.open_decisions(),
        "spiel_heute": heute, "deadline": c.deadline(), "stunde": c.dl_stunde,
        "weiter": if heute { t("ui.main.zum_spiel") } else if c.deadline() && c.dl_stunde < 12 { t("ui.dl.naechste_stunde") } else { t("ui.main.naechster_tag") },
        "presse": presse_kopf(c),
        "rueckgaengig": c.undo.is_some(), "ui": UI_VERSION,
        "board": c.mensch.vorstand.round(), "fans": c.fans.round(), "budget": money(c.transfer_budget),
    })
}

/// The press-conference card for the phone, with everything the laptop card shows
/// (src/pages/presse.rs press_card): the journalist with outlet, style, stance and
/// beats, the four needles, a tone per answer, the reaction to the last answer,
/// and the interview show when one is running. Same engine (medien.rs), no copy.
fn presse_kopf(c: &Career) -> Value {
    let reaktion = if c.me.wirkung_tag == c.abs() && !c.me.letzte_wirkung.is_empty() {
        c.me.letzte_wirkung.clone() } else { String::new() };
    let Some(pq) = &c.press else {
        return if reaktion.is_empty() { Value::Null }
            else { json!({"frage": "", "antworten": [], "reaktion": reaktion}) };
    };
    let gast = c.me.sendung_aktiv.as_ref().map(|x| x.0.clone());
    let j = pq.journalist as usize;
    let (jn, stil, haltung) = c.me.journalisten.get(j).cloned()
        .unwrap_or_else(|| (t("ui.medien.pressestelle").to_string(), 0, 0.0));
    let st = &c.me.sendung_stand;
    json!({
        "frage": pq.q,
        "antworten": pq.answers.iter().map(|a| json!({"text": a.0,
            "ton": t(&format!("md.ui.ton.{}", crate::medien::TOENE[(a.1 % 10) as usize % crate::medien::TOENE.len()])) })).collect::<Vec<_>>(),
        "journalist": gast.clone().unwrap_or(jn),
        "blatt": if gast.is_some() { String::new() } else { c.blatt(j) },
        "stil": t(&format!("md.ui.journalist.stil.{}", crate::medien::STILE[(stil as usize).min(3)])),
        "haltung": haltung.round(),
        "haltung_wort": t(if haltung > 15.0 { "md.ui.journalist.haltung.gut" }
            else if haltung < -15.0 { "md.ui.journalist.haltung.schlecht" }
            else { "md.ui.journalist.haltung.neutral" }),
        "faecher": c.faecher(j).iter().map(|f| t(&format!("md.ui.journalist.fach.{f}"))).collect::<Vec<_>>(),
        "zeiger": [
            {"name": t("ui.presse.medien"), "wert": c.media.round()},
            {"name": t("ui.presse.vorstand"), "wert": c.mensch.vorstand.round()},
            {"name": t("ui.presse.fans"), "wert": c.fans.round()},
            {"name": t("ui.presse.kabine"), "wert": c.mensch.teamgeist.round()}],
        "reaktion": reaktion,
        "interview": gast.as_ref().map(|name| json!({"name": name,
            "art": t(&format!("ui.sendung.art.{}", crate::medien::MEDIEN[st.art as usize % crate::medien::MEDIEN.len()])),
            "gestellt": st.gestellt + 1, "gesamt": st.gestellt as usize + 1 + pq.rest.len()})),
        "rest": pq.rest.len(),
    })
}

/// One outlet's house colours, the same palettes and name hash as the laptop
/// cards (src/pages/presse.rs medium_stil), so a card looks like its outlet.
fn medium_farben(medium: &str) -> Value {
    let (layout, name) = match medium.split_once('|') {
        Some((l, n)) => (l, n.to_string()),
        None => {
            let m = crate::regeln::wert("medien", "webblog").as_array()
                .and_then(|a| a.iter().find(|m| m["id"] == medium)).cloned().unwrap_or_default();
            let f = |i: usize| format!("#{:06x}", m["farben"].get(i).and_then(|x| x.as_u64()).unwrap_or(0x888888) & 0xffffff);
            return json!({"grund": f(0), "schrift": f(1), "akzent": f(2),
                "layout": m["typ"].as_str().unwrap_or("fachmagazin")});
        }
    };
    let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let wahl = |v: &[u32]| format!("#{:06x}", v[h as usize % v.len()]);
    let (grund, schrift, akzent): (String, String, String) = match layout {
        "datenportal" => (wahl(&[0x1a3151, 0x0b3d2e, 0x2b2d42, 0x14213d]), "#ffffff".into(), wahl(&[0x5cc1e8, 0x3ddc97, 0xffb703])),
        "boulevard" => (wahl(&[0xe30613, 0xc1121f, 0xd00000]), "#ffffff".into(), "#ffe600".into()),
        "tabloid_en" => (wahl(&[0xe4021b, 0x1d3557, 0xb5179e]), "#ffffff".into(), "#111111".into()),
        "tv" => ("#111318".into(), "#ffffff".into(), wahl(&[0xe63946, 0x00b4d8, 0xffb703, 0x7bd389])),
        "podcast" => (wahl(&[0x5b2a86, 0x264653, 0x6a040f, 0x3a0ca3]), "#ffffff".into(), "#ffd166".into()),
        "lokal" => ("#f4efe3".into(), "#2b2118".into(), wahl(&[0x8a5a2b, 0x2f5d50, 0x7a2e2e])),
        "analyse" => ("#faf7f0".into(), "#121212".into(), wahl(&[0xe8622c, 0x2a9d8f, 0x6d597a])),
        "serioes" | "serioes_en" => (wahl(&[0x052962, 0x1b263b, 0x283618, 0x3d405b]), "#ffffff".into(), wahl(&[0xffe500, 0xe9c46a, 0xa8dadc])),
        _ => ("#ffffff".into(), "#111111".into(), wahl(&[0xd0021b, 0x0077b6, 0x2a9d8f])),
    };
    json!({"grund": grund, "schrift": schrift, "akzent": akzent,
        "layout": if layout == "serioes" { "serioes_en" } else { layout }})
}

fn zentrale(c: &Career) -> Value {
    let naechstes = c.next_match().map(|f| {
        let heim = f.h == c.own;
        let g = if heim { f.a } else { f.h };
        json!({"gegner": c.world.clubs[g].name, "gid": c.world.clubs[g].id, "heim": heim, "datum": crate::date::short(c.world.season, f.day), "tage": f.day.saturating_sub(c.world.day), "farbe": farbe(c.world.clubs[g].c1)})
    });
    let tab = c.world.table(c.league());
    let platz = tab.iter().position(|r| r.club == c.own).map(|i| i + 1).unwrap_or(0);
    let letzte: Vec<Value> = c.spiele.iter().rev().take(5).map(|s| json!({"gegner": c.world.clubs[s.gegner].short, "tore": s.tore, "gegentore": s.gegentore, "heim": s.heim})).collect();
    let wichtig: Vec<Value> = c.inbox.iter().filter(|m| !m.done && m.action != Action::None && !matches!(m.action, Action::Report { .. })).take(4).map(|m| json!({"id": m.id, "titel": m.title, "von": crate::inhalt::anzeige(&m.from)})).collect();
    let tabelle: Vec<Value> = tab.iter().enumerate().map(|(i, r)| json!({"platz": i + 1,
        "verein": c.world.clubs[r.club].short, "eigen": r.club == c.own, "sp": r.p,
        "tore": format!("{}:{}", r.gf, r.ga), "pkt": r.pts})).collect();
    json!({
        "naechstes": naechstes, "platz": platz, "teams": tab.len(), "liga": c.world.leagues[c.league()].anzeige(), "ziel": c.club().goal_pos, "ziel_wort": c.club().goal_kind,
        "tabelle": tabelle, "medien": c.media.round(),
        "vertrauen": c.mensch.vorstand.round(), "fans": c.fans.round(), "kasse": money(c.club().balance), "budget": money(c.transfer_budget),
        "letzte": letzte, "wichtig": wichtig,
        "derby": c.derby_naechstes().map(|(opp, name, hitze, tage)| json!({"gegner": c.world.clubs[opp].name, "name": name, "hitze": hitze.round(), "tage": tage})),
        "schlagzeile": c.feed.first().map(|n| json!({"kopf": n.head, "text": n.text, "medium": medium_name(&n.medium, &n.paper)})),
    })
}

fn post(c: &Career) -> Value {
    let cats = crate::game::cats_t();
    let stufen = crate::vorgang::stufen_t();
    let abs = c.abs();
    let liste: Vec<Value> = c.inbox.iter().take(60).map(|m| {
        let optionen: Vec<Value> = match &m.action {
            _ if m.done => vec![],
            Action::Wahl { optionen, .. } => optionen.iter().enumerate().map(|(k, o)| json!({"wahl": k, "text": o.1})).collect(),
            Action::TransferOffer { .. } | Action::Complaint { .. } | Action::Graduate { .. } | Action::Expiring { .. } => vec![json!({"wahl": 0, "ja": true, "text": t("ui.handy.ja")}), json!({"wahl": 0, "ja": false, "text": t("ui.handy.nein")})],
            Action::JobOffer { .. } => vec![json!({"wahl": 0, "ja": true, "text": t("ui.handy.annehmen")}), json!({"wahl": 1, "ja": true, "text": t("ui.handy.verhandeln")}), json!({"wahl": 0, "ja": false, "text": t("ui.handy.ablehnen")})]
                .into_iter().chain([json!({"wahl": 1, "ja": false, "text": t("ui.bleiben.saison")}), json!({"wahl": 2, "ja": false, "text": t("ui.bleiben.naechste")})].into_iter().filter(|_| !c.fired)).collect(),
            _ => vec![],
        };
        let von = crate::inhalt::anzeige(&m.from).to_string();
        let von = match m.herkunft_text() { Some(h) => crate::tf!("profil.kurz_text", von, h), None => von };
        json!({"id": m.id, "titel": m.title, "von": von, "text": m.body, "gelesen": m.read, "erledigt": m.done, "datum": crate::date::short(m.season, m.day), "bereich": cats.get(m.cat as usize).copied().unwrap_or(""), "optionen": optionen, "pflicht": m.pflicht,
            "stufe": m.stufe, "stufe_wort": stufen.get(m.stufe as usize).copied().unwrap_or(""),
            "frist_tage": if m.frist > 0 && !m.done { Some(m.frist.saturating_sub(abs)) } else { None },
            "delegierbar": !m.done && m.action != Action::None && !matches!(m.action, Action::Report { .. })})
    }).collect();
    json!({"liste": liste})
}

fn kader(c: &Career) -> Value {
    let liste: Vec<Value> = c.squad().into_iter().map(|p| {
        let pl = &c.world.players[p];
        json!({"p": p, "fid": pl.id, "nr": pl.no, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "staerke": crate::wertung::jetzt(pl).round(), "potenzial": crate::wertung::potenzial(pl).round(), "fitness": pl.fit.round(), "moral": pl.morale.round(),
            "form": pl.form, "verletzt": c.ausfall_schaetzung(p), "gesperrt": c.world.gesperrt(p), "sperre": c.sperr_hinweis(p), "elf": c.xi.contains(&p), "wert": money(pl.value), "vertrag": crate::date::START_YEAR as u32 + pl.contract_end + 1,
            "tore": pl.goals, "spiele": pl.apps, "note": if pl.rn > 0 { (pl.avg_rating() * 10.0).round() / 10.0 } else { 0.0 }})
    }).collect();
    json!({"liste": liste, "quota": quota(c)})
}

fn taktik(c: &Career) -> Value {
    let slots = crate::world::formation_slots(c.formation);
    let (xi, mut ab) = (c.current_xi(), std::collections::HashMap::new());
    for (x, a) in xi.iter().zip(c.duos(&xi).1) { ab.insert(x.1, a); }
    let spots = c.eigene_spots();
    let elf: Vec<Value> = c.xi.iter().enumerate().map(|(k, &p)| { let pl = &c.world.players[p]; let x = crate::wertung::karte(&c.world, p, slots.get(k).copied().unwrap_or(&pl.pos)); json!({"p": p, "fid": pl.id, "platz": pos_de(slots.get(k).copied().unwrap_or("")), "name": pl.name, "pos": pos_de(&pl.pos), "staerke": (x - ab.get(&p).copied().unwrap_or(0.0) * crate::wertung::je_abzug(x)).round(), "fitness": pl.fit.round(), "x": spots[k.min(10)].0, "y": spots[k.min(10)].1}) }).collect();
    let bank: Vec<Value> = c.squad().into_iter().filter(|p| !c.xi.contains(p)).map(|p| { let pl = &c.world.players[p]; json!({"p": p, "name": pl.name, "pos": pos_de(&pl.pos), "staerke": crate::wertung::karte(&c.world, p, &pl.pos).round(), "fitness": pl.fit.round(), "verletzt": !c.world.verfuegbar(p)}) }).collect();
    // the team instructions the phone can change (Taktik9 sliders + mentality, translated like the desktop page)
    let regler = |name: &str| { let wert = c.t9.r(name); json!({"feld": name, "name": t(&format!("ui.t9.r.{name}")), "wert": wert, "wort": t(&format!("ui.t9.r.{name}.{wert}"))}) };
    json!({"formation": c.formation, "formationen": FORMATIONS, "elf": elf, "bank": bank,
        "mentalitaet": c.t9.mentalitaet.clamp(1, 7), "mentalitaet_wort": t(&format!("ui.t9.ment.{}", c.t9.mentalitaet.clamp(1, 7))),
        "anweisungen": [regler("tempo"), regler("pressing"), regler("linie"), regler("kompakt")]})
}


/// The five playing-style presets of the phone (Club > Style), each one of the game's
/// playing ideas (taktik9::IDEEN): choosing one sets sliders, switches and mentality
/// through Career::stil_waehlen, exactly like the laptop page.
const GAYA: [(&str, usize); 5] = [("possession", 1), ("balanced", 6), ("counter", 2), ("direct", 5), ("pressing", 0)];

fn gaya(c: &Career) -> Value {
    let aktuell = if c.t9.aktiv { c.t9.clone() } else { crate::taktik9::Taktik9::aus_tactic(&c.tactic) };
    let abstand = |i: usize| { let z = crate::taktik9::Taktik9::aus_idee(i);
        z.regler.iter().zip(aktuell.regler).map(|(a, b)| (*a as i32 - b as i32).abs()).sum::<i32>()
            + (z.mentalitaet as i32 - aktuell.mentalitaet as i32).abs() * 2 };
    let naechste = GAYA.iter().min_by_key(|(_, i)| abstand(*i)).map(|(k, _)| *k).unwrap_or("balanced");
    let presets: Vec<Value> = GAYA.iter().map(|(key, i)| {
        let z = crate::taktik9::Taktik9::aus_idee(*i);
        json!({"key": key, "name": t(&format!("ui.t9.idee.{}", crate::taktik9::IDEEN[*i])),
            "aktiv": *key == naechste, "exakt": abstand(*i) == 0,
            "mentalitaet": t(&format!("ui.t9.ment.{}", z.mentalitaet.clamp(1, 7))),
            "regler": crate::taktik9::REGLER.iter().map(|r| json!({"name": t(&format!("ui.t9.r.{r}")),
                "wort": t(&format!("ui.t9.r.{r}.{}", z.r(r)))})).collect::<Vec<_>>()})
    }).collect();
    json!({"presets": presets, "angepasst": aktuell.angepasst,
        "idee": t(&format!("ui.t9.idee.{}", crate::taktik9::IDEEN[aktuell.idee as usize % crate::taktik9::IDEEN.len()]))})
}

/// Club > Instruction & FL27: every team instruction (all nine sliders, the four
/// switches, mentality, after winning/losing the ball, crosses) plus the door to
/// Matchday, where FL27 is started as before.
fn instruksi(c: &Career) -> Value {
    let regler = |name: &str| { let wert = c.t9.r(name);
        json!({"feld": name, "name": t(&format!("ui.t9.r.{name}")), "wert": wert, "wort": t(&format!("ui.t9.r.{name}.{wert}"))}) };
    let st = spieltag(c);
    json!({"formation": FORMATIONS[c.formation],
        "mentalitaet": c.t9.mentalitaet.clamp(1, 7),
        "mentalitaet_wort": t(&format!("ui.t9.ment.{}", c.t9.mentalitaet.clamp(1, 7))),
        "regler": crate::taktik9::REGLER.iter().map(|r| regler(r)).collect::<Vec<_>>(),
        "schalter": crate::taktik9::SCHALTER.iter().enumerate().map(|(i, name)|
            json!({"feld": name, "name": t(&format!("ui.t9.s.{name}")), "an": c.t9.schalter[i]})).collect::<Vec<_>>(),
        "flanken": c.t9.flanken.clamp(1, 5), "flanken_wort": t(&format!("ui.t9.flanken.{}", c.t9.flanken.clamp(1, 5))),
        "nach_gewinn": c.t9.nach_gewinn.min(2), "ordnen": c.t9.ordnen,
        "spiel": st["spiel"], "erlaubt": st["erlaubt"], "bestaetigt": st["bestaetigt"]})
}

/// Club > Set Pieces & Templates: the takers the engine already knows (Career::schuetze,
/// standards.rs — they take penalties, free kicks and corners in the simulation and are
/// written into FL27), the routines, and the saved tactic templates (vorlage_*).
fn setpiece(c: &Career) -> Value {
    let arten = [(0u8, c.std.elfer), (1, c.std.freistoss), (2, c.std.ecken), (3, c.std.kapitaen)];
    let liste: Vec<Value> = arten.iter().map(|&(art, gewaehlt)| {
        let mut kandidaten: Vec<Value> = c.squad().into_iter()
            .filter(|&p| art == 3 || c.world.players[p].pos != "GK")
            .map(|p| { let pl = &c.world.players[p];
                json!({"p": p, "name": pl.name, "pos": pos_de(&pl.pos), "elf": c.xi.contains(&p),
                    "wert": crate::taktik::schuetzen_wert(pl, art.min(2)).round()}) }).collect();
        kandidaten.sort_by(|a, b| b["wert"].as_f64().partial_cmp(&a["wert"].as_f64()).unwrap_or(std::cmp::Ordering::Equal));
        let aktuell = c.schuetze(art).map(|p| { let pl = &c.world.players[p];
            json!({"p": p, "name": pl.name, "pos": pos_de(&pl.pos)}) });
        json!({"art": art, "gewaehlt": gewaehlt.and_then(|id| c.pid(id)), "aktuell": aktuell, "kandidaten": kandidaten})
    }).collect();
    json!({"schuetzen": liste, "routinen": c.std.routinen,
        "vorlagen": c.std.vorlagen.iter().enumerate().map(|(i, (name, f, _))|
            json!({"i": i, "name": name, "formation": FORMATIONS[*f]})).collect::<Vec<_>>()})
}

fn tabelle(c: &Career) -> Value {
    let l = c.league();
    let zeilen: Vec<Value> = c.world.table(l).iter().enumerate().map(|(i, r)| json!({"platz": i + 1, "verein": c.world.clubs[r.club].name, "eigen": r.club == c.own, "sp": r.p, "tore": format!("{}:{}", r.gf, r.ga), "pkt": r.pts})).collect();
    let f = crate::pages::wo_look(c, Wo::Liga(l)).seite.map(|s| { let h = |x: macroquad::prelude::Color| format!("#{:02x}{:02x}{:02x}", (x.r * 255.0).round() as u8, (x.g * 255.0).round() as u8, (x.b * 255.0).round() as u8); // roh
        json!({"kopf": h(s.verlauf[0]), "kopf_text": h(crate::ui::on(s.verlauf[0])), "rand": h(s.verlauf[1]), "a": h(s.zeilen[0]), "b": h(s.zeilen[1]), "text": h(crate::ui::on(s.zeilen[0])), "eigen": h(s.eigen), "eigen_text": h(crate::ui::on(s.eigen))}) });
    json!({"liga": c.world.leagues[l].anzeige(), "zeilen": zeilen, "farben": f})
}

/// The market from the sofa (Stufe 2, first part): the scouts' reports with the verdict, and the shortlist.
fn markt(c: &Career) -> Value {
    let zeile = |p: usize| {
        let pl = &c.world.players[p];
        let urteil = if c.know_of(p) >= crate::regeln::f("scouting", "wissen.bericht_ab") / 100.0 { t(&format!("ui.sb.urteil.{}", c.scout_urteil(p).urteil)) } else { "" };
        json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").to_string() },
            "staerke": c.staerke_text(p), "preis": if pl.team >= 0 { money(c.ask_price(p)) } else { t("iq.wechsel.frei").to_string() }, "urteil": urteil, "gemerkt": c.merkliste.contains(&p)})
    };
    let mut berichte: Vec<usize> = c.inbox.iter().filter_map(|m| if let Action::Report { pid } = m.action { Some(pid) } else { None }).filter(|&p| c.world.players[p].team != c.own as i32).collect();
    berichte.dedup();
    let fenster = c.in_window();
    let tage_bis_schluss = fenster.map(|(_, b)| b.saturating_sub(c.world.day));
    // deadline-day ticker: our open talks and the rumours the media already carries, with a source rating
    let mut ticker: Vec<Value> = c.negs.iter().filter(|n| n.stage < 2).map(|n| {
        let pl = &c.world.players[n.pid];
        json!({"text": n.text, "spieler": pl.name, "vertrauen": 5}) }).collect();
    for &(pid, _tag, _echt, _d) in c.me.geruechte.iter().rev().take(6) {
        if pid < c.world.players.len() {
            let pl = &c.world.players[pid];
            // public confidence only — never the hidden truth of the rumour
            ticker.push(json!({"text": format!("{} ({})", pl.name, if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").to_string() }),
                "spieler": pl.name, "vertrauen": c.geruecht_vertrauen(pid)}));
        }
    }
    json!({"berichte": berichte.into_iter().take(15).map(zeile).collect::<Vec<_>>(), "merkliste": c.merkliste.iter().map(|&p| zeile(p)).collect::<Vec<_>>(), "budget": money(c.transfer_budget), "fenster": fenster.is_some(),
        "tage_bis_schluss": tage_bis_schluss, "deadline": c.deadline(), "stunde": c.dl_stunde, "ticker": ticker, "quota": quota(c),
        "ffp": {"quote": (c.ffp_quote() * 1000.0).round() / 10.0, "grenze": c.ffp_kaderkosten_grenze().map(|g| (g * 1000.0).round() / 10.0),
            "sperre_tage": c.ffp_sperre().map(|bis| bis - c.abs())}})
}

/// Stufe 2 (Konzept 3): the running scouting assignments with their proposals, and a new search per position group.
fn scouting(c: &Career) -> Value {
    let auftraege: Vec<Value> = c.auftraege.iter().rev().take(8).map(|x| {
        let titel = format!("{} · {}", t(&format!("ui.auftrag.art.{}", crate::auftraege::ARTEN[x.art as usize])), if x.gruppe.is_empty() { x.spieler.map(|p| c.world.players[p].name.clone()).unwrap_or_default() } else { t(&format!("ui.auftrag.gruppe.{}", x.gruppe)).to_string() });
        let vorschlaege: Vec<Value> = x.vorschlaege.iter().map(|&(p, _)| { let pl = &c.world.players[p];
            json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { String::new() }, "staerke": c.staerke_text(p), "wissen": (c.know_of(p) * 100.0).round(), "preis": money(c.ask_price(p)), "urteil": t(&format!("ui.sb.urteil.{}", c.scout_urteil(p).urteil)), "gemerkt": c.merkliste.contains(&p)}) }).collect();
        json!({"id": x.id, "titel": titel, "scout": x.scout, "fertig": x.fertig, "tage": x.ende.saturating_sub(c.abs()), "vorschlaege": vorschlaege})
    }).collect();
    let gruppen: Vec<Value> = ["tw", "iv", "av", "dm", "zm", "om", "fl", "hs", "st"].iter().map(|g| json!({"id": g, "name": t(&format!("ui.auftrag.gruppe.{g}")), "luecke": c.kaderluecke(g)})).collect();
    let scouts: Vec<Value> = c.scouts.iter().map(|s| json!({"name": s.name, "q": s.q,
        "frei": !c.auftraege.iter().any(|a| !a.fertig && a.scout == s.name)})).collect();
    let vergleich: Vec<Value> = c.merkliste.iter().take(4).map(|&p| { let pl = &c.world.players[p];
        json!({"p": p, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "staerke": c.staerke_text(p),
            "potenzial": crate::wertung::potenzial(pl).round(), "wissen": (c.know_of(p) * 100.0).round(),
            "preis": if pl.team >= 0 { money(c.ask_price(p)) } else { t("iq.wechsel.frei").to_string() },
            "gehalt": money(pl.wage), "vertrag": crate::date::START_YEAR as u32 + pl.contract_end + 1}) }).collect();
    json!({"auftraege": auftraege, "gruppen": gruppen, "laufend": c.auftraege_laufend(), "max": c.auftraege_max(),
        "scouts": scouts, "vergleich": vergleich})
}
/// The running negotiations, fully usable from the phone: club talks, agent/player talks, loans, sales.
fn verhandlungen(c: &Career) -> Value {
    let liste: Vec<Value> = c.negs.iter().enumerate().map(|(i, n)| { let pl = &c.world.players[n.pid];
        let gegen = n.ph.as_ref().and_then(|ph| ph.gegen);
        let prognose = if n.verkauf { Value::Null } else {
            let fee = if n.leihe.is_some() { n.fee } else { n.fee };
            prognose_json(c.ffp_prognose(fee, n.wage, n.years.max(1), if n.renew { pl.wage } else { 0.0 }))
        };
        let kl = json!({"ausstieg": n.kl.ausstieg, "tor": n.kl.tor, "einsatz": n.kl.einsatz, "steigerung": n.kl.steigerung,
            "weiterverkauf": n.kl.weiterverkauf, "rueckkauf": n.kl.rueckkauf, "raten": n.kl.raten, "bonus": n.kl.bonus});
        let leihe = n.leihe.map(|(m, k, preis)| json!({"monate": m, "kauf": k, "preis": money(preis)}));
        let verlauf: Vec<Value> = n.verlauf.iter().rev().take(8).rev().map(|(w, x)| json!({"wer": w, "text": x})).collect();
        json!({"i": i, "p": n.pid, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age,
            "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").to_string() },
            "art": if n.verkauf { "sale" } else if n.leihe.is_some() { "loan" } else if n.renew { "renewal" } else { "transfer" },
            "stufe": n.stage, "runde": n.round, "text": n.text,
            "zustand": match n.state { crate::game::NegState::Waiting => "waiting", crate::game::NegState::Counter => "counter", crate::game::NegState::Accepted => "accepted", crate::game::NegState::Rejected => "rejected" }, "am_zug": n.am_zug(), "liegt_bis": n.liegt_bis,
            "ask": n.ask, "fee": n.fee, "fee_text": money(n.fee), "wage": n.wage, "wage_text": money(n.wage),
            "need_text": money(n.need), "jahre": n.years, "gegen": gegen, "gegen_text": gegen.map(money),
            "leihe": leihe, "kl": kl,
            "agent": c.berater_zeile(n.pid), "prognose": prognose, "verlauf": verlauf}) }).collect();
    json!({"liste": liste, "budget": money(c.transfer_budget), "fenster": c.in_window().is_some(),
        "deadline": c.deadline(), "stunde": c.dl_stunde, "quota": quota(c)})
}
/// The training week on the phone: editable days and sessions, intensity, individual programmes, load.
fn training(c: &mut Career) -> Value {
    c.wochenplan_an();
    let katalog: Vec<Value> = crate::trainingsplan::katalog().into_iter()
        .map(|id| json!({"id": id, "name": crate::trainingsplan::name(id)})).collect();
    let tage: Vec<Value> = c.wochenplan.tage.iter().enumerate().map(|(d, tag)| json!({
        "tag": t(&format!("training.tag.{d}")), "typ": tag.typ, "typ_name": t(&format!("tp.typ.{}", crate::trainingsplan::TYPEN[tag.typ as usize])),
        "slots": tag.slots.iter().map(|z| z.as_ref().map(|z| json!({"einheit": z.einheit,
            "name": crate::trainingsplan::name(&z.einheit), "stufe": z.stufe}))).collect::<Vec<_>>(),
        "einheiten": tag.slots.iter().map(|s| s.as_ref().map(|z| crate::trainingsplan::name(&z.einheit)).unwrap_or("–")).collect::<Vec<_>>()})).collect();
    let vorlagen: Vec<Value> = crate::trainingsplan::werk().into_iter().map(|(id, _)| json!({"id": id, "name": t(&format!("tp.vorlage.{id}.name"))})).collect();
    let last = crate::trainingsplan::tageslast(&c.wochenplan, false);
    let fokus = crate::entwicklung::fokusgruppen();
    let programme: Vec<Value> = c.squad().into_iter().map(|p| { let pl = &c.world.players[p];
        json!({"p": p, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "programm": pl.program,
            "fokus": pl.ent.fokus, "fitness": pl.fit.round(), "last": pl.ps.last.round(),
            "verletzung_risiko": if pl.ps.last > 60.0 { "high" } else if pl.ps.last > 35.0 { "medium" } else { "low" }}) }).collect();
    json!({"tage": tage, "vorlagen": vorlagen, "co": c.co_training, "katalog": katalog,
        "typen": crate::trainingsplan::TYPEN.iter().map(|x| t(&format!("tp.typ.{x}"))).collect::<Vec<_>>(),
        "last": last.iter().map(|x| x.round()).collect::<Vec<_>>(),
        "fokusgruppen": fokus.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>(),
        "programme": programme, "training_qualitaet": c.trainingsqualitaet().round()})
}

/// Fixtures and results of the own club this season (league, cups, Europe), oldest first.
fn kalender(c: &Career) -> Value {
    let liste: Vec<Value> = c.own_fixtures().into_iter().map(|(wo, f)| {
        let heim = f.h == c.own;
        let g = if heim { f.a } else { f.h };
        let wettbewerb = match wo { Wo::Liga(l) => c.world.leagues[l].anzeige(), Wo::Pokal(k) => c.world.cups[k].name.clone() };
        json!({"datum": crate::date::short(c.world.season, f.day), "tag": f.day, "gegner": c.world.clubs[g].name, "gid": c.world.clubs[g].id,
            "heim": heim, "wettbewerb": wettbewerb, "gespielt": f.hg >= 0, "heute": f.day == c.world.day,
            "tore": if heim { f.hg } else { f.ag }, "gegentore": if heim { f.ag } else { f.hg }})
    }).collect();
    json!({"liste": liste, "heute_tag": c.world.day})
}

/// The treatment room: injured and suspended players, rehab phase, relapse risk if rushed back, the
/// return plan, and the workload light of the fit squad (Batch 3 medical risk).
fn medizin(c: &Career) -> Value {
    let liste: Vec<Value> = c.squad().into_iter().filter(|&p| c.world.players[p].inj > 0 || c.world.gesperrt(p)).map(|p| {
        let pl = &c.world.players[p];
        let st = c.verletzung_stand(p);
        let (von, bis) = if pl.inj > 0 { c.prognose(p) } else { (0, 0) };
        json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "verletzt": c.ausfall_schaetzung(p),
            "verletzung": pl.inj_name, "gesperrt": c.world.gesperrt(p), "sperre": c.sperr_hinweis(p), "fitness": pl.fit.round(),
            "phase": st.as_ref().map(|s| s.phase), "gesamt": st.as_ref().map(|s| s.gesamt), "risiko": c.medizin_risiko(p).map(|r| r.round()),
            "prognose_von": von, "prognose_bis": bis, "spritze": c.fitspritze_moeglich(p),
            "reha": c.reha_wirkung(p).map(|(v, neu, _, kosten)| json!({"spart": v, "neu": neu, "kosten": money(kosten)}))})
    }).collect();
    let last: Vec<Value> = c.squad().into_iter().filter(|&p| c.world.players[p].inj == 0).map(|p| {
        let (punkte, stufe, treiber) = c.ampel_von(p);
        let pl = &c.world.players[p];
        json!({"p": p, "name": pl.name, "pos": pos_de(&pl.pos), "fitness": pl.fit.round(),
            "punkte": (punkte * 100.0).round(), "stufe": stufe,
            "treiber": treiber.first().map(|x| x.0).unwrap_or("")})
    }).collect();
    let derby = c.derby_naechstes().map(|(opp, name, hitze, tage)| json!({"gegner": c.world.clubs[opp].name, "name": name, "hitze": hitze.round(), "tage": tage}));
    json!({"liste": liste, "last": last, "derby": derby, "qualitaet": c.medizinqualitaet().round()})
}

/// The club's money at a glance: balance, budgets, the squad's wages and value, board/fans/media.
fn finanzen(c: &Career) -> Value {
    let squad = c.squad();
    let lohn: f64 = squad.iter().map(|&p| c.world.players[p].wage).sum();
    let wert: f64 = squad.iter().map(|&p| c.world.players[p].value).sum();
    let verlauf: Vec<f64> = c.balance_hist.iter().rev().take(12).rev().copied().collect();
    json!({"kasse": money(c.club().balance), "budget": money(c.transfer_budget),
        "lohn_jahr": money(lohn), "lohn_monat": money(lohn / 12.0), "kader_wert": money(wert), "spieler": squad.len(),
        "vorstand": c.mensch.vorstand.round(), "fans": c.fans.round(), "medien": c.media.round(),
        "ziel": c.club().goal_pos, "ziel_wort": c.club().goal_kind, "verlauf": verlauf})
}

/// The academy on the phone: U17/U19 with contracts, places, intake and promotion.
fn akademie(c: &Career) -> Value {
    let zeile = |p: usize| {
        let pl = &c.world.players[p];
        json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age,
            "staerke": crate::wertung::jetzt(pl).round(), "potenzial": crate::wertung::potenzial(pl).round(),
            "fitness": pl.fit.round(), "moral": pl.morale.round(),
            "spiele": pl.ps.jugend_spiele, "tore": pl.ps.jugend_tore,
            "gehalt": money(pl.wage), "vertrag": crate::date::START_YEAR as u32 + pl.contract_end + 1,
            "gast": pl.ps.gast,
            "mentor": pl.ps.mentor.and_then(|id| c.world.players.iter().find(|x| x.id == id).map(|x| x.name.clone())),
            "ohne_spiel": pl.ps.ohne_spiel, "u23_stamm": pl.ps.u23_stamm,
            "kurve": c.kurve_text(p).or_else(|| c.trainee_text(p))})
    };
    let (p17, p19) = c.akademie_plaetze();
    let tabelle = |k: usize| c.youth.get(k).map(|yl| json!({"name": yl.name, "last": yl.last,
        "rows": yl.rows.iter().take(12).map(|r| json!({"name": r.name, "own": r.own, "p": r.p, "gd": r.gf - r.ga, "pts": r.pts})).collect::<Vec<_>>()})).unwrap_or(Value::Null);
    let mentoren: Vec<Value> = c.squad().into_iter().filter(|&p| c.world.players[p].ps.mentor.is_some()).map(|p| {
        let pl = &c.world.players[p];
        json!({"p": p, "name": pl.name,
            "mentor": pl.ps.mentor.and_then(|id| c.world.players.iter().find(|x| x.id == id).map(|x| x.name.clone()))})
    }).collect();
    let vorschlaege_offen = c.inbox.iter().filter(|m| !m.done && matches!(&m.action,
        Action::Wahl { art, .. } if art == "mentor")).count();
    json!({"mentoren": mentoren, "vorschlaege_offen": vorschlaege_offen,
        "liga_u17": tabelle(0), "liga_u19": tabelle(1),
        "u17": c.youth_squad(17).into_iter().map(zeile).collect::<Vec<_>>(),
        "u19": c.youth_squad(19).into_iter().map(zeile).collect::<Vec<_>>(),
        "staerke_u17": c.youth_strength(0).round(), "staerke_u19": c.youth_strength(1).round(),
        "plaetze_u17": p17, "plaetze_u19": p19,
        "intake": "The new academy class arrives every July. The head of academy reports on the intake in your inbox; a golden generation is rare."})
}

/// One player's profile for the phone: the facts, the season numbers and his best abilities.
fn spieler(c: &Career, p: usize) -> Option<Value> {
    let pl = c.world.players.get(p)?;
    let verein = if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").to_string() };
    let namen = crate::pesdb::attr_de_t();
    let mut attrs: Vec<Value> = pl.attrs.iter().enumerate().map(|(i, &v)| json!({"name": namen.get(i).copied().unwrap_or(""), "wert": v.round()})).collect();
    attrs.sort_by(|a, b| b["wert"].as_f64().partial_cmp(&a["wert"].as_f64()).unwrap_or(std::cmp::Ordering::Equal));
    attrs.truncate(8);
    let wissen = c.know_of(p);
    if wissen < 0.4 && pl.team != c.own as i32 { attrs.clear(); }
    Some(json!({"p": p, "fid": pl.id, "nr": pl.no, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "verein": verein,
        "eigen": pl.team == c.own as i32, "jugend": pl.youth, "staerke": crate::wertung::jetzt(pl).round(), "potenzial": crate::wertung::potenzial(pl).round(),
        "fitness": pl.fit.round(), "moral": pl.morale.round(), "form": (pl.form * 10.0).round() / 10.0,
        "wert": money(pl.value), "gehalt": money(pl.wage), "vertrag": crate::date::START_YEAR as u32 + pl.contract_end + 1,
        "spiele": pl.apps, "tore": pl.goals, "vorlagen": pl.assists, "gelb": pl.yellow,
        "note": if pl.rn > 0 { (pl.avg_rating() * 10.0).round() / 10.0 } else { 0.0 },
        "verletzt": c.ausfall_schaetzung(p), "verletzung": pl.inj_name, "gesperrt": c.world.gesperrt(p), "sperre": c.sperr_hinweis(p),
        "gemerkt": c.merkliste.contains(&p), "attribute": attrs, "wissen": (wissen * 100.0).round(),
        "staerke_text": c.staerke_text(p), "agent": c.berater_zeile(p),
        "verstoss": if pl.team == c.own as i32 { None } else { c.kaderregel_verstoss(c.own, p) },
        "verhandlung_offen": c.negs.iter().any(|n| n.pid == p && n.stage < 2),
        "ffp": if pl.team == c.own as i32 {
            let buchwert = c.ffp_buchwert(p);
            json!({"eigen": true, "buchwert": money(buchwert), "buchwert_roh": buchwert, "wert_roh": pl.value,
                "profit_bei_wert": money(pl.value - buchwert)})
        } else {
            let fee = if pl.team >= 0 { c.ask_price(p) } else { 0.0 };
            let jahre = crate::world::contract_years(pl.age);
            let pr = c.ffp_prognose(fee, pl.wage, jahre, 0.0);
            json!({"eigen": false, "fee": money(fee), "gehalt": money(pl.wage), "jahre": jahre,
                "quote_vorher": (pr.quote_vorher * 1000.0).round() / 10.0, "quote_nachher": (pr.quote_nachher * 1000.0).round() / 10.0,
                "grenze": pr.grenze.map(|g| (g * 1000.0).round() / 10.0), "ok": pr.ok})
        }}))
}


fn prognose_json(pr: crate::ffp::FfpPrognose) -> Value {
    let pz = |x: f64| (x * 1000.0).round() / 10.0;
    json!({"quote_vorher": pz(pr.quote_vorher), "quote_nachher": pz(pr.quote_nachher), "grenze": pr.grenze.map(pz),
        "ergebnis_vorher": money(pr.ergebnis_vorher), "ergebnis_nachher": money(pr.ergebnis_nachher),
        "verlust3_nachher": money(pr.verlust3_nachher.max(0.0)), "verlust_grenze": pr.verlust_grenze.map(money), "ok": pr.ok})
}

/// Financial fair play on the phone: compliance, both limits, the three-year account, sanctions, settlement.
fn ffp(c: &Career) -> Value {
    let pz = |x: f64| (x * 1000.0).round() / 10.0;
    let j = &c.wi.ffp.jahre;
    let verlust = -j.iter().map(|x| x.0).sum::<f64>();
    let mittel = if j.is_empty() { c.ffp_umsatz() } else { j.iter().map(|x| x.1).sum::<f64>() / j.len() as f64 };
    let quote = c.ffp_quote();
    let grenze = c.ffp_kaderkosten_grenze();
    let erg = c.ffp_ergebnis();
    // the three-year window including this season, as at the season's end
    let prognose = c.ffp_prognose(0.0, 0.0, 1, 0.0);
    let jahre: Vec<Value> = j.iter().enumerate().map(|(i, x)| json!({
        "saison": crate::date::season_label(c.world.season.saturating_sub((j.len() - i) as u32)),
        "ergebnis": money(x.0), "umsatz": money(x.1), "positiv": x.0 >= 0.0 })).collect();
    let ki: Vec<Value> = (0..c.world.clubs.len())
        .filter(|&x| x != c.own && c.ffp_ki.get(x).is_some_and(|k| k.stufe > 0))
        .map(|x| json!({"verein": c.world.clubs[x].name, "stufe": c.ffp_ki[x].stufe,
            "sperre_tage": c.ffp_ki_sperre(x).map(|bis| bis - c.abs())}))
        .take(10).collect();
    json!({"aktiv": c.feature("ffp"), "stufe": c.wi.ffp.stufe, "stand": t(&format!("ui.ffp.stand.{}", c.wi.ffp.stufe.min(3))),
        "quote": pz(quote), "grenze": grenze.map(pz), "quote_ok": grenze.is_none_or(|g| quote <= g),
        "umsatz": money(c.ffp_umsatz()), "gehaelter": money(c.gehaelter_netto()), "abschreibung": money(c.ffp_abschreibung()),
        "gehaelter_quote": pz(c.gehaelter_netto() / c.ffp_umsatz().max(1.0)),
        "abschreibung_quote": pz(c.ffp_abschreibung() / c.ffp_umsatz().max(1.0)),
        "ergebnis": money(erg), "ergebnis_positiv": erg >= 0.0,
        "verlust": money(verlust.max(0.0)), "verlust_grenze": c.ffp_verlustgrenze().map(|g| money(g * mittel)),
        "verlust_ok": c.ffp_verlustgrenze().is_none_or(|g| verlust <= g * mittel),
        "prognose_verlust3": money(prognose.verlust3_nachher.max(0.0)),
        "prognose_verlust_grenze": prognose.verlust_grenze.map(money),
        "prognose_ok": prognose.ok,
        "sperre_tage": c.ffp_sperre().map(|bis| bis - c.abs()),
        "nicht_registriert": c.wi.ffp.nicht_registriert.iter().filter(|&&p| c.ffp_registrierung_gesperrt(p))
            .map(|&p| c.world.players[p].name.clone()).collect::<Vec<_>>(),
        "vergleich": if c.wi.ffp.vergleich_ziel > 0.0 { json!({"ziel": pz(c.wi.ffp.vergleich_ziel),
            "bis": crate::date::season_label(c.wi.ffp.vergleich_bis)}) } else { Value::Null },
        "jahre": jahre, "ki": ki})
}


/// Squad-rule quota of the own club for the phone: list places, foreigners, non-EU, home-trained, young free.
fn quota(c: &Career) -> Value {
    let Some(r) = c.kader_regel(c.own) else { return json!({"aktiv": false}); };
    let senioren: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].youth == 0).collect();
    let heim = c.land_nr(c.own);
    let fremd = senioren.iter().filter(|&&p| { let n = c.world.players[p].nat; n > 0 && n != heim }).count();
    let heimisch = senioren.iter().filter(|&&p| c.heimisch(c.own, p)).count();
    let jung_frei = senioren.iter().filter(|&&p| !c.braucht_platz(c.own, p)).count();
    let drin = senioren.iter().filter(|&&p| !c.liga_nicht.contains(&p) && c.braucht_platz(c.own, p)).count();
    json!({"aktiv": true, "liste": r.liste, "drin": drin, "frei_bis": r.frei_bis, "jung_frei": jung_frei,
        "auslaender": fremd, "auslaender_max": r.auslaender_max, "auslaender_aeltere": r.auslaender_aeltere, "aeltere_ab": r.aeltere_ab,
        "nicht_eu_max": r.nicht_eu_max, "nicht_eu_neu": r.nicht_eu_neu,
        "heimisch": heimisch, "eigen_min": r.eigen_min, "fremde_max": r.fremde_max,
        "offen_bis": c.liga_meldung_offen(c.own).map(|d| crate::date::short(c.world.season, d % crate::date::SEASON_DAYS))})
}

/// Squad registration on the phone: the quota, who is on the league list, who is off it, who needs no place.
fn registrierung(c: &Career) -> Value {
    let g = c.liga_gruppen();
    let zeile = |p: usize| { let pl = &c.world.players[p];
        json!({"p": p, "fid": pl.id, "nr": pl.no, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age,
            "staerke": crate::wertung::jetzt(pl).round(), "heimisch": c.heimisch(c.own, p),
            "auslaender": pl.nat > 0 && pl.nat != c.land_nr(c.own)}) };
    json!({"quota": quota(c), "liga": c.world.leagues[c.league()].anzeige(),
        "drin": g[0].iter().map(|&p| zeile(p)).collect::<Vec<_>>(),
        "frei": g[1].iter().map(|&p| zeile(p)).collect::<Vec<_>>(),
        "draussen": g[2].iter().map(|&p| zeile(p)).collect::<Vec<_>>()})
}

/// Player search on the phone: "suche:pos,alter_max,staerke_min,preis_max_mio,vertrag_max" (0 = no limit).
fn suche(c: &Career, q: &str) -> Value {
    let v: Vec<&str> = q.split(',').collect();
    let pos = v.first().copied().unwrap_or("");
    let num = |i: usize| v.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    let (alter_max, staerke_min, preis_max, vertrag_max) = (num(1), num(2), num(3) * 1e6, num(4));
    let mut liste: Vec<usize> = (0..c.world.players.len()).filter(|&p| {
        let pl = &c.world.players[p];
        pl.youth == 0 && pl.team != c.own as i32
            && (pos.is_empty() || pos == "alle" || pl.pos == pos)
            && (alter_max == 0.0 || pl.age as f64 <= alter_max)
            && (staerke_min == 0.0 || crate::wertung::jetzt(pl) as f64 >= staerke_min)
            && (preis_max == 0.0 || pl.team < 0 || c.ask_price(p) <= preis_max)
            && (vertrag_max == 0.0 || (crate::date::START_YEAR as u32 + pl.contract_end + 1) as f64 <= vertrag_max)
    }).collect();
    liste.sort_by(|a, b| crate::wertung::jetzt(&c.world.players[*b]).total_cmp(&crate::wertung::jetzt(&c.world.players[*a])));
    let gesamt = liste.len();
    let zeilen: Vec<Value> = liste.into_iter().take(40).map(|p| { let pl = &c.world.players[p];
        json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age,
            "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").to_string() },
            "staerke": c.staerke_text(p), "wissen": (c.know_of(p) * 100.0).round(),
            "preis": if pl.team >= 0 { money(c.ask_price(p)) } else { t("iq.wechsel.frei").to_string() },
            "vertrag": crate::date::START_YEAR as u32 + pl.contract_end + 1,
            "verstoss": c.kaderregel_verstoss(c.own, p), "gemerkt": c.merkliste.contains(&p)}) }).collect();
    json!({"liste": zeilen, "gesamt": gesamt, "quota": quota(c)})
}

/// Staff on the phone: the team, the scouts, applicants, and who is responsible for what.
fn personal(c: &mut Career) -> Value {
    c.stab_an();
    let rollen = crate::personal::rollen_de_t();
    let bereiche = crate::personal::bereiche_t();
    let stab: Vec<Value> = c.stab.iter().enumerate().map(|(i, s)| json!({"i": i, "name": s.name,
        "rolle": rollen[s.rolle as usize], "bereich": bereiche[s.bereich.min(4) as usize],
        "faehigkeit": s.f.round(), "gehalt": money(s.gehalt),
        "bis": crate::date::short(s.bis / crate::date::SEASON_DAYS, s.bis % crate::date::SEASON_DAYS)})).collect();
    let bewerber: Vec<Value> = c.stab_bewerber().iter().enumerate().map(|(i, s)| json!({"i": i, "name": s.name,
        "rolle": rollen[s.rolle as usize], "bereich": bereiche[s.bereich.min(4) as usize],
        "faehigkeit": s.f.round(), "gehalt": money(s.gehalt)})).collect();
    let scouts: Vec<Value> = c.scouts.iter().enumerate().map(|(i, s)| {
        let p = s.p.as_ref();
        json!({"i": i, "name": s.name, "q": s.q,
            "faehigkeiten": p.map(|p| p.f.iter().map(|x| x.round()).collect::<Vec<_>>()).unwrap_or_default(),
            "gehalt": p.map(|p| money(p.gehalt)).unwrap_or_default(),
            "beschaeftigt": c.auftraege.iter().any(|a| !a.fertig && a.scout == s.name)}) }).collect();
    let scout_bewerber: Vec<Value> = c.bewerber().iter().enumerate().map(|(i, (name, p))| json!({"i": i, "name": name,
        "faehigkeiten": p.f.iter().map(|x| x.round()).collect::<Vec<_>>(), "gehalt": money(p.gehalt)})).collect();
    let arten = [(crate::zustaendig::JUGEND, "Academy"), (crate::zustaendig::LEIHEN, "Loans out"),
        (crate::zustaendig::VERTRAEGE, "Contract renewals"), (crate::zustaendig::TESTSPIELE, "Friendlies"),
        (crate::zustaendig::PRESSE, "Press conferences"), (crate::zustaendig::TRAINING, "Training plan"),
        (crate::zustaendig::AUFSTELLUNG, "Line-up")];
    let delegiert: Vec<Value> = arten.iter().map(|&(art, name)| json!({"art": art, "name": name,
        "an": c.zst_an(art), "wer": c.zst_wer(art)})).collect();
    json!({"stab": stab, "bewerber": bewerber, "scouts": scouts, "scout_bewerber": scout_bewerber,
        "training_qualitaet": c.trainingsqualitaet().round(), "medizin_qualitaet": c.medizinqualitaet().round(),
        "delegiert": delegiert,
        "log": c.zst.log.iter().rev().take(8).map(|x| x.2.clone()).collect::<Vec<_>>()})
}

/// Matchday on the phone: today's match (or the next one) with the opponent report; the FL27 state itself
/// (reader, live score, open decisions) is injected by main.rs, which owns the View.
fn spieltag(c: &Career) -> Value {
    let heute = c.today_match();
    let (wo, f) = match heute {
        Some(t) => (Some(t.0), Some(c.fixture(t))),
        None => c.own_fixtures().into_iter().find(|x| x.1.hg < 0).map(|x| (Some(x.0), Some(x.1))).unwrap_or((None, None)),
    };
    let Some(f) = f else { return json!({"spiel": Value::Null, "erlaubt": c.fl27_erlaubt, "bestaetigt": c.fl27_bestaetigt}); };
    let heim = f.h == c.own;
    let opp = if heim { f.a } else { f.h };
    let wettbewerb = match (heute, wo) {
        (Some(t), _) => c.comp_name(t),
        (_, Some(Wo::Liga(l))) => c.world.leagues[l].anzeige(),
        (_, Some(Wo::Pokal(k))) => c.world.cups[k].name.clone(),
        _ => String::new(),
    };
    let (oxi, _) = c.world.lineup(opp, 0, &[]);
    let gegner_staerke = (crate::wertung::elf(&c.world, &oxi) - c.world.duo_elf(opp, &oxi)).round();
    let mut top: Vec<(String, usize, (f32, f32))> = oxi.iter().map(|x| (x.0.clone(), x.1, c.platz_range(x.1, crate::wertung::karte(&c.world, x.1, &x.0)))).collect();
    top.sort_by(|x, y| (y.2.0 + y.2.1).total_cmp(&(x.2.0 + x.2.1)));
    let gefaehrlich: Vec<Value> = top.iter().take(5).map(|(slot, p, e)| { let pl = &c.world.players[*p];
        json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(slot), "staerke": ((e.0 + e.1) / 2.0).round(), "tore": pl.goals, "vorlagen": pl.assists}) }).collect();
    let halbzeit = {
        let rat = |diff: i32| c.halbzeit_rat(&c.pause_lage(c.own, diff, 0.5, 0.0));
        json!({"rat_rueckstand": rat(-1), "rat_remis": rat(0), "rat_fuehrung": rat(1),
            "optionen": Career::halbzeit_optionen().into_iter().map(|o| json!({"key": o.0, "label": o.1})).collect::<Vec<_>>(),
            "gegeben": c.geschehen.wahlen.iter().any(|w| w.art == "halbzeit" && w.tag == c.abs())})
    };
    json!({"spiel": {"heute": heute.is_some(), "datum": crate::date::short(c.world.season, f.day), "tage": f.day.saturating_sub(c.world.day),
            "heim": heim, "gegner": c.world.clubs[opp].name, "gid": c.world.clubs[opp].id, "gegner_kurz": c.world.clubs[opp].short,
            "eigen": c.club().name, "eigen_kurz": c.club().short, "wettbewerb": wettbewerb,
            "staerke_eigen": c.elf_anzeige().round(), "staerke_gegner": gegner_staerke,
            "platz_eigen": c.world.platz_gespielt(c.own), "platz_gegner": c.world.platz_gespielt(opp),
            "formation": FORMATIONS[c.formation], "trainer_gegner": crate::inhalt::anzeige(&c.world.clubs[opp].manager),
            "gefaehrlich": gefaehrlich},
        "erlaubt": c.fl27_erlaubt, "bestaetigt": c.fl27_bestaetigt, "direktstart": c.direktstart,
        "ansage": if c.fl27_erlaubt && c.fl27_bestaetigt && !c.direktstart { c.fl27_ansage() } else { vec![] },
        "presse_offen": c.press.is_some(),
        "derby": c.derby_info(opp).map(|(name, hitze)| json!({"name": name, "hitze": hitze.round()})),
        "erwartung": c.spiel_erwartung().map(|e| json!({"einordnung": e.einordnung, "ziel": e.ziel, "ton": e.ton, "fokus": e.fokus})),
        "ansprache_offen": heute.is_some() && !c.ansprache_vor.is_some_and(|v| v.tag == c.abs()),
        "halbzeit": halbzeit,
        "fans": c.fans_eff().round(), "vorstand": c.mensch.vorstand.round()})
}

/// The outlet name of an article: "layout|name" from the media pool, else the paper.
fn medium_name(medium: &str, paper: &str) -> String {
    match medium.split_once('|') { Some((_, name)) => name.to_string(), None if !medium.is_empty() => medium.to_string(), _ => paper.to_string() }
}
fn medium_layout(medium: &str) -> &str { medium.split_once('|').map(|x| x.0).unwrap_or("") }

/// Media on the phone, like the laptop (World > Media > Press): headline cards per outlet with the
/// All/Transfers/My club/My league flags, most read, the rumour mill, the next press conference, the
/// journalists with their stance, and the running sagas grouped from the feed.
fn medien(c: &mut Career) -> Value {
    for i in 0..c.feed.len() { if c.feed[i].medium.is_empty() { let (h, t) = (c.feed[i].head.clone(), c.feed[i].text.clone()); c.feed[i].medium = c.medium_fuer(&h, &t); } }
    let own = c.club().name.clone();
    let liga: Vec<String> = c.world.leagues[c.league()].teams.iter().map(|&t| c.world.clubs[t].name.clone()).collect();
    let feed = c.feed.clone();
    let relevant: Vec<&crate::game::News> = feed.iter().filter(|n| c.artikel_relevant(n)).collect();
    let artikel: Vec<Value> = relevant.iter().take(40).map(|n| {
        let farben = medium_farben(&n.medium);
        json!({
        "kopf": n.head, "text": n.text, "medium": medium_name(&n.medium, &n.paper),
        "layout": farben["layout"], "farben": farben,
        "datum": crate::date::short(n.season, n.day), "tag": crate::game::abs_day(n.season, n.day),
        // the laptop's transfer filter: transfer stories plus the outlets that live off them
        "transfer": n.transfer || matches!(n.medium.as_str(), "transfermarkt" | "bild" | "sun")
            || n.medium.starts_with("datenportal|") || n.medium.starts_with("boulevard|")
            || n.medium.starts_with("tabloid_en|") || n.head.contains("Gerücht"),
        "eigen": n.betrifft(c.own, &own) || n.text.contains(&own),
        "liga": liga.iter().any(|l| n.head.contains(l.as_str())),
    })}).collect();
    let mut top: Vec<&&crate::game::News> = relevant.iter().collect();
    top.sort_by_key(|n| std::cmp::Reverse((n.betrifft(c.own, &own) as u8, n.day)));
    let meist: Vec<Value> = top.iter().take(5).map(|n| json!({"kopf": n.head, "medium": medium_name(&n.medium, &n.paper)})).collect();
    // the rumour mill: the tracked rumours about our players first, then rumour headlines from the feed
    // rumour mill shows the public confidence level (insider stance), the
    // same number X quotes — the hidden truth stays hidden
    let geruechte: Vec<Value> = c.geruechte_muehle().into_iter().map(|(p, tage, dementi, vertrauen)| json!({
        "kopf": c.world.players[p].name, "p": p, "dementi": dementi,
        "tage": tage, "vertrauen": vertrauen})).collect();
    // sagas: stories grouped by the club they are about, biggest first (transfer saga, club crisis, …)
    let mut gruppen: std::collections::BTreeMap<String, Vec<&crate::game::News>> = Default::default();
    for n in relevant.iter().take(60) {
        let key = match n.verein { Some(v) if v < c.world.clubs.len() => c.world.clubs[v].name.clone(),
            _ if n.transfer => "Transfers".to_string(), _ => continue };
        gruppen.entry(key).or_default().push(n);
    }
    let mut sagen: Vec<Value> = gruppen.into_iter().filter(|(_, v)| v.len() >= 2).map(|(name, v)| json!({
        "name": name, "anzahl": v.len(), "letzte": v.first().map(|n| n.head.clone()).unwrap_or_default(),
        "transfer": v.iter().any(|n| n.transfer)})).collect();
    sagen.sort_by_key(|s| std::cmp::Reverse(s["anzahl"].as_u64().unwrap_or(0)));
    sagen.truncate(6);
    let journalisten: Vec<Value> = c.me.journalisten.iter().enumerate().map(|(i, j)| json!({
        "name": j.0, "stil": j.1, "haltung": j.2.round(),
        "blatt": c.me.blaetter.get(i).cloned().unwrap_or_default()})).collect();
    json!({"artikel": artikel, "meistgelesen": meist, "geruechte": geruechte, "sagen": sagen,
        "journalisten": journalisten,
        "presse_offen": c.press.is_some(),
        "interview": c.me.sendung_aktiv.as_ref().map(|x| x.0.clone()),
        "angebot": c.me.sendung_angebot.as_ref().map(|x| json!({"name": x.0, "art": x.1})),
        "naechste_pk": c.next_match().map(|f| crate::date::short(c.world.season, f.day.saturating_sub(1))),
        "wirkung": if c.me.wirkung_tag == c.abs() { c.me.letzte_wirkung.clone() } else { String::new() },
        "medienbild": c.media.round(), "fans": c.fans_eff().round(), "vorstand": c.mensch.vorstand.round()})
}

/// The newspaper on the phone (World > Media > Newspaper): the weekly paper's stories, lead first.
fn zeitung(c: &Career) -> Value {
    let artikel: Vec<Value> = c.feed.iter().take(21).map(|n| json!({
        "kopf": n.head, "text": n.text, "blatt": n.paper,
        "datum": crate::date::short(n.season, n.day), "eigen": n.betrifft(c.own, &c.club().name)})).collect();
    json!({"artikel": artikel, "datum": crate::date::long(c.world.season, c.world.day),
        "kopf": t("ui.zeitung.kopf"), "motto": t("ui.zeitung.motto"),
        "ausgabe": crate::tf!("ui.zeitung.ausgabe", c.abs() / 7 + 1),
        "seiten": (c.feed.len() + 6) / 7, "aussagen": c.me.aussagen.iter().rev().take(5).map(|a| json!({"zitat": a.2, "ton": a.1})).collect::<Vec<_>>()})
}

/// The dressing room on the phone (Squad > Dressing room): captain and vice, hierarchy, groups
/// (countrymen, age, status), tensions, playing-time protests and the promises that can be called in.
fn kabine(c: &Career) -> Value {
    let sq: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].youth == 0).collect();
    let zeile = |p: usize| { let pl = &c.world.players[p];
        json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age,
            "moral": pl.morale.round(), "rolle": pl.ps.rolle, "bank": pl.benched, "unzufrieden": pl.unhappy_days,
            "elf": c.xi.contains(&p), "staerke": crate::wertung::jetzt(pl).round()}) };
    let kap = c.kapitaen();
    let vize = c.std.vize.and_then(|id| sq.iter().copied().find(|&p| c.world.players[p].id == id));
    let happy = sq.iter().filter(|&&p| c.world.players[p].morale >= 50.0).count();
    // groups: countrymen from two, the young ones, the leaders
    let mut laender: std::collections::BTreeMap<u16, Vec<usize>> = Default::default();
    for &p in &sq { let n = c.world.players[p].nat; if n > 0 { laender.entry(n).or_default().push(p); } }
    let mut gruppen: Vec<Value> = laender.into_iter().filter(|x| x.1.len() >= 2).map(|(n, leute)| json!({
        "name": crate::nationen::name_anzeige(&c.world, n), "art": "land",
        "leute": leute.iter().map(|&p| zeile(p)).collect::<Vec<_>>()})).collect();
    gruppen.sort_by_key(|g| std::cmp::Reverse(g["leute"].as_array().map(|a| a.len()).unwrap_or(0)));
    let jung: Vec<usize> = sq.iter().copied().filter(|&p| c.world.players[p].age <= 21).collect();
    if jung.len() >= 2 { gruppen.push(json!({"name": "Youngsters (U21)", "art": "alter", "leute": jung.iter().map(|&p| zeile(p)).collect::<Vec<_>>() })); }
    let fuehrung: Vec<usize> = sq.iter().copied().filter(|&p| c.world.players[p].ps.an && c.world.players[p].ps.rolle <= 2).collect();
    if !fuehrung.is_empty() { gruppen.push(json!({"name": "Leadership group", "art": "status", "leute": fuehrung.iter().map(|&p| zeile(p)).collect::<Vec<_>>() })); }
    // closest pairs and tensions from the relations
    let mut paare: Vec<(f32, usize, usize)> = vec![];
    for (i, &a) in sq.iter().enumerate() { for &b in &sq[i + 1..] {
        let w = c.bez_wert(c.world.players[a].id, c.world.players[b].id);
        if w.abs() >= 1.0 { paare.push((w, a, b)); }
    } }
    paare.sort_by(|a, b| b.0.total_cmp(&a.0));
    let paar = |x: &(f32, usize, usize)| json!({"a": c.world.players[x.1].name, "b": c.world.players[x.2].name, "wert": (x.0 * 10.0).round() / 10.0});
    let proteste: Vec<Value> = sq.iter().copied().filter(|&p| c.world.players[p].benched >= 3 || c.world.players[p].unhappy_days > 0)
        .map(|p| zeile(p)).collect();
    let versprechen: Vec<Value> = c.mensch.versprechen.iter().rev().take(12).map(|v| {
        json!({"art": v.art, "p": v.pid, "name": c.world.players.get(v.pid).map(|pl| pl.name.clone()).unwrap_or_default(),
            "stand": v.stand, "bis_tage": v.frist as i64 - c.abs() as i64,
            "gehalten_bisher": v.pid < c.world.players.len() && c.versprechen_erfuellt(v)}) }).collect();
    json!({"kapitaen": kap.map(zeile), "vize": vize.map(zeile),
        "stimmung": if sq.is_empty() { 0 } else { happy * 100 / sq.len() },
        "spieler": sq.iter().map(|&p| zeile(p)).collect::<Vec<_>>(),
        "gruppen": gruppen,
        "freunde": paare.iter().filter(|x| x.0 > 0.0).take(3).map(paar).collect::<Vec<_>>(),
        "spannungen": paare.iter().rev().filter(|x| x.0 < 0.0).take(3).map(paar).collect::<Vec<_>>(),
        "proteste": proteste, "versprechen": versprechen})
}

/// Fans & mood on the phone (Club > Board > Fans & mood): fan culture, protest level, fan actions,
/// the rivals and the next derby with its heat.
fn fans(c: &Career) -> Value {
    let stufe = c.protest_stufe();
    let aktionen: Vec<Value> = c.fanaktionen().into_iter().enumerate().map(|(i, (id, name, kosten, f, m, sperre))| {
        let frei_ab = c.me.aktion_sperre.iter().find(|x| x.0 == id).map(|x| x.1 as i64 - c.abs() as i64);
        json!({"i": i, "name": name, "kosten": money(kosten), "fans": f, "medien": m, "sperre": sperre, "frei_in": frei_ab}) }).collect();
    let mut rivalen: Vec<Value> = c.rivalen.iter().map(|r| json!({
        "verein": c.world.clubs[r.verein].name, "vid": c.world.clubs[r.verein].id,
        "hitze": r.hitze.round(), "grund": r.grund,
        "derby": c.world.derby(c.own, r.verein)})).collect();
    rivalen.sort_by_key(|r| std::cmp::Reverse(r["hitze"].as_i64().unwrap_or(0)));
    // real derbies of the league even without grown heat
    for &t in &c.world.leagues[c.league()].teams {
        if t == c.own { continue; }
        if let Some(name) = c.world.derby(c.own, t) {
            if !rivalen.iter().any(|r| r["verein"] == c.world.clubs[t].name) {
                rivalen.push(json!({"verein": c.world.clubs[t].name, "vid": c.world.clubs[t].id, "hitze": 70, "grund": "", "derby": name}));
            }
        }
    }
    json!({"fans": c.fans_eff().round(), "basis": c.fans.round(), "transfer": c.me.fan_transfer.round(),
        "wirtschaft": c.me.fan_wirtschaft.round(), "aktion": c.me.fan_aktion.round(),
        "protest": stufe, "protest_wort": c.protest_wort(stufe),
        "segmente": c.fan_seg_stand().into_iter().map(|(k, label, mood, mem)| json!({"key": k, "label": label, "stimmung": mood.round(), "erinnerung": mem})).collect::<Vec<_>>(),
        "aktionen": aktionen, "rivalen": rivalen,
        "derby": c.derby_naechstes().map(|(opp, name, hitze, tage)| json!({"gegner": c.world.clubs[opp].name, "name": name, "hitze": hitze.round(), "tage": tage})),
        "letzte": c.spiele.iter().rev().take(5).map(|s| json!({"gegner": c.world.clubs[s.gegner].short, "tore": s.tore, "gegentore": s.gegentore, "heim": s.heim})).collect::<Vec<_>>()})
}

/// Awards on the phone (Competitions > Awards): the races for Ballon d'Or, Kopa, Yashin and Müller
/// with the shortlist, the gala day, and the honours already given.
fn awards(c: &Career) -> Value {
    let anteil = (c.world.day as f32 / 300.0).clamp(0.15, 1.0);
    let rennen: Vec<Value> = crate::ehrungen::KATEGORIEN.iter().map(|kat| {
        let liste: Vec<Value> = c.award_rennen(kat, anteil).into_iter().take(10).enumerate().map(|(i, (p, pkt))| {
            let pl = &c.world.players[p];
            json!({"platz": i + 1, "p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age,
                "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { String::new() },
                "eigen": pl.team == c.own as i32, "punkte": (pkt * 100.0).round() / 100.0,
                "spiele": pl.apps, "tore": pl.goals,
                "note": if pl.rn > 0 { (pl.avg_rating() * 10.0).round() / 10.0 } else { 0.0 }}) }).collect();
        json!({"kat": kat, "liste": liste}) }).collect();
    let ehrungen: Vec<Value> = c.ehrungen.iter().rev().filter(|e| e.art != "woche").take(20).map(|e| json!({
        "saison": crate::date::season_label(e.season), "art": e.art, "titel": e.titel})).collect();
    json!({"rennen": rennen, "ehrungen": ehrungen,
        "gala_tag": crate::regeln::f("pokalnamen", "gala_tag") as u32,
        "heute_tag": c.world.day,
        "elf_der_woche": c.letzte_elf.len()})
}

/// National teams on the phone (World > National teams): our called-up players, the break windows,
/// who is away, and the federation request to limit minutes.
fn national(c: &Career) -> Value {
    let pausen = c.world.pausen();
    let naechste = pausen.iter().find(|x| x.1 >= c.world.day).map(|x| json!({
        "von": crate::date::short(c.world.season, x.0), "bis": crate::date::short(c.world.season, x.1),
        "laeuft": c.world.day >= x.0 && c.world.day <= x.1, "in_tagen": x.0.saturating_sub(c.world.day)}));
    let mut berufen: Vec<Value> = vec![];
    for t in &c.world.nationalteams {
        for (liste, u21) in [(&t.kader, false), (&t.u21, true)] {
            for &p in liste {
                let pl = &c.world.players[p];
                if pl.team != c.own as i32 { continue; }
                let phil = crate::nationalteams::trainer(&c.world, t.nat);
                berufen.push(json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age,
                    "land": crate::nationen::name_anzeige(&c.world, t.nat), "u21": u21,
                    "trainer": phil.name, "form": (pl.form * 10.0).round() / 10.0,
                    "philosophie": if phil.jugend >= 0.65 { "trusts youth" } else if phil.treue >= 0.65 { "loyal to his core" }
                        else if phil.form >= 0.65 { "picks on form" } else if phil.disziplin >= 0.65 { "discipline first" } else { "balanced" },
                    "spiele": pl.profil.laenderspiele, "tore": pl.profil.nat_tore,
                    "fitness": pl.fit.round(), "verletzt": c.ausfall_schaetzung(p),
                    "weg_bis": c.world.abgestellt_bis(p).map(|d| crate::date::short(c.world.season, d))}));
            }
        }
    }
    berufen.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    json!({"berufen": berufen, "naechste_pause": naechste,
        "pausen": pausen.iter().map(|x| json!({"von": crate::date::short(c.world.season, x.0), "bis": crate::date::short(c.world.season, x.1)})).collect::<Vec<_>>()})
}

/// A command from the phone (except the day steps, main.rs). Answer {ok, meldung}.

// ---- Batch 4 (club & career) pages ----
fn vorstand(c: &mut Career) -> Value {
    c.praesidium_an();
    let personen: Vec<Value> = c.board_stand().into_iter().map(|(name, rolle, haltung, sikap, mem)| {
        let p = c.praesidium.iter().find(|x| x.name == name).cloned();
        json!({ "name": name, "rolle": t(&format!("ui.pr.rolle.{rolle}")),
            "haltung": t(&format!("ui.pr.haltung.{haltung}")),
            "stimmung": p.as_ref().map(|p| c.person_stimmung(p).round()).unwrap_or(50.0),
            "sikap": sikap.round(), "erinnerung": mem }) }).collect();
    let season = c.world.season;
    let neben: Vec<Value> = c.nebenziele.iter().filter(|z| z.season == season).map(|z| {
        let (ok, stand) = c.nebenziel_stand(&z.key);
        json!({"name": c.nebenziel_name(&z.key), "ok": ok, "stand": stand })
    }).collect();
    let ultimatum = c.ultimatum.map(|dl| {
        let (n, ziel) = (crate::regeln::f("vereinswelt", "praesidium.ultimatum_spiele") as usize,
                         crate::regeln::f("vereinswelt", "praesidium.ultimatum_punkte") as i32);
        let seit = c.ultimatum_ab.map(|ab| c.spiele_seit(ab, false)).unwrap_or_default();
        let punkte: i32 = seit.iter().take(n).map(|x| match x.1 { 'S' => 3, 'U' => 1, _ => 0 }).sum();
        json!({"tage": dl.saturating_sub(c.abs()), "spiele": n, "gespielt": seit.len().min(n), "punkte": punkte, "ziel": ziel })
    });
    json!({
        "vertrauen": c.confidence().round(), "wort": c.confidence_label(),
        "risiko": (c.entlassungsrisiko() * 100.0).round(),
        "ziel": c.club().goal_pos, "ziel_wort": c.club().goal_kind,
        "platz": c.world.rank_of(c.own), "fans": c.fans.round(), "medien": c.media.round(),
        "personen": personen, "nebenziele": neben, "ultimatum": ultimatum,
        "sitzung": c.v4.sitzung_offen,
        "uebernahme": c.v4.uebernahme, "uebernahme_name": c.v4.uebernahme_name,
        "uebernahme_haltung": c.geschehen.uebernahme_haltung,
        "uebernahme_chance": if c.v4.uebernahme > 0 { (c.takeover_chance() * 100.0).round() } else { 0.0 },
        "owner": c.wi.investor.as_ref().map(|i| json!({"name": i.name, "summe": money(i.summe), "anteil": i.anteil, "ambition": t(&format!("ui.b4.owner.{}", c.v4.owner_ambition)) })),
        "gruende": c.mensch.gruende.iter().rev().filter(|g| g.bezug == "Präsidium").take(8)
            .map(|g| json!({"text": g.grund, "wert": g.wert.round() })).collect::<Vec<_>>(),
    })
}

fn sponsoren(c: &Career) -> Value {
    let arten = crate::wirtschaft::sponsor_de_t();
    let zeile = |sp: &crate::wirtschaft::Sponsor| {
        let (fair, drueber) = c.b4_sponsor_fair(sp.art, sp.jahr);
        json!({"art": arten[(sp.art as usize).min(4)], "name": sp.name, "jahr": money(sp.jahr),
            "bis": crate::date::season_label(sp.bis), "bonus": money(sp.bonus),
            "bedingung": crate::wirtschaft::bedingung_text(sp.bedingung),
            "fair": money(fair), "drueber": drueber,
            "owner_nah": c.wi.investor.as_ref().is_some_and(|i| sp.name.contains(&i.name)) })
    };
    json!({
        "vertraege": c.wi.vertraege.iter().map(zeile).collect::<Vec<_>>(),
        "angebote": c.wi.angebote.iter().enumerate().map(|(i, sp)| {
            let mut v = zeile(sp);
            v["i"] = json!(i);
            v["chance"] = json!((c.sponsor_wunsch_chance(i) * 100.0).round());
            v["wunsch"] = json!({"summe": sp.wunsch.0, "jahre": sp.wunsch.1, "bonus": sp.wunsch.2 });
            v
        }).collect::<Vec<_>>(),
        "jahr_gesamt": money(c.sponsoren_jahr()),
        "owner": c.wi.investor.as_ref().map(|i| json!({"name": i.name, "summe": money(i.summe) })),
    })
}

fn stadion(c: &Career) -> Value {
    let e = c.einst();
    let (empf, grund) = c.b4_ticket_empfehlung();
    let posten: Vec<Value> = crate::stadionbetrieb::POSTEN.iter().enumerate().map(|(p, name)| json!({
        "p": p, "name": t(&format!("vw.wi.posten.{name}")), "stufe": e[p],
        "stufen": crate::stadionbetrieb::stufenzahl(p) })).collect();
    let neutral = c.spiel_rechnen(&e, crate::stadionbetrieb::NEUTRAL, c.wi.stufen[0]);
    json!({
        "posten": posten, "grundpreis": money(c.grundpreis()),
        "zuschauer": neutral.zuschauer.round(), "kapazitaet": neutral.kapazitaet.round(),
        "auslastung": (neutral.auslastung * 100.0).round(),
        "empfehlung": empf, "empfehlung_grund": t(grund),
        "ticket_top": c.v4.ticket_top, "fans": c.fans.round(),
        "letzte": c.wi.heimspiele.iter().rev().take(6).map(|x| json!({
            "datum": crate::date::short(x.0 / crate::date::SEASON_DAYS, x.0 % crate::date::SEASON_DAYS),
            "zuschauer": x.1, "auslastung": (x.2 * 100.0).round(), "netto": money(x.3) })).collect::<Vec<_>>(),
        "stufen": c.wi.stufen,
    })
}

fn analyse(c: &Career) -> Value {
    // form and goals trend from the own matches, xG from the last match report
    let sp: Vec<_> = c.spiele.iter().filter(|s| s.season == c.world.season && !s.freundschaft).collect();
    let trend: Vec<Value> = sp.iter().rev().take(10).rev().map(|s| json!({
        "gegner": c.world.clubs[s.gegner].short, "tore": s.tore, "gegentore": s.gegentore })).collect();
    let (w, d, l) = sp.iter().fold((0, 0, 0), |(w, d, l), s| if s.tore > s.gegentore { (w + 1, d, l) } else if s.tore == s.gegentore { (w, d + 1, l) } else { (w, d, l + 1) });
    let letztes = c.last_result.as_ref().map(|res| {
        let eigen = if res.h == c.own { 0u8 } else { 1u8 };
        let xg = |s: u8| res.schuesse.iter().filter(|x| x.side == s).map(|x| x.xg as f32 / 1000.0).sum::<f32>();
        json!({"gegner": c.world.clubs[if eigen == 0 { res.a } else { res.h }].name,
            "tore": if eigen == 0 { res.hg } else { res.ag }, "gegentore": if eigen == 0 { res.ag } else { res.hg },
            "schuesse": if eigen == 0 { res.shots.0 } else { res.shots.1 },
            "schuesse_gegen": if eigen == 0 { res.shots.1 } else { res.shots.0 },
            "besitz": if eigen == 0 { res.possession } else { 100 - res.possession },
            "xg": (xg(eigen) * 100.0).round() / 100.0, "xg_gegen": (xg(1 - eigen) * 100.0).round() / 100.0,
            // shot map of the last match: xG and outcome per shot (no pitch coordinates in the data)
            "schusskarte": res.schuesse.iter().filter(|x| x.side == eigen).map(|x| json!({
                "min": x.min, "xg": x.xg as f32 / 1000.0, "aus": x.aus,
                "name": c.world.players.get(x.pid).map(|p| p.name.clone()).unwrap_or_default() })).collect::<Vec<_>>() })
    });
    let gegner = c.next_match().map(|f| {
        let g = if f.h == c.own { f.a } else { f.h };
        let mut elf: Vec<usize> = c.world.clubs[g].squad.clone();
        elf.sort_by(|&a, &b| c.world.players[b].ovr.partial_cmp(&c.world.players[a].ovr).unwrap());
        json!({"name": c.world.clubs[g].name, "gid": c.world.clubs[g].id,
            "staerke": (crate::mensch::kaderstaerke(&c.world, g) * 10.0).round() / 10.0,
            "eigene_staerke": (crate::mensch::kaderstaerke(&c.world, c.own) * 10.0).round() / 10.0,
            "platz": c.world.rank_of(g),
            "schluessel": elf.iter().take(3).map(|&p| json!({"p": p, "name": c.world.players[p].name,
                "pos": pos_de(&c.world.players[p].pos), "staerke": c.world.players[p].ovr.round() })).collect::<Vec<_>>() })
    });
    let mut eigene: Vec<usize> = c.squad();
    eigene.sort_by_key(|&p| std::cmp::Reverse(c.world.players[p].goals));
    json!({"trend": trend, "bilanz": {"s": w, "u": d, "n": l}, "letztes": letztes, "gegner": gegner,
        "torschuetzen": eigene.iter().take(5).map(|&p| json!({"p": p, "name": c.world.players[p].name,
            "tore": c.world.players[p].goals, "vorlagen": c.world.players[p].assists,
            "spiele": c.world.players[p].apps })).collect::<Vec<_>>() })
}

fn geschichte(c: &Career) -> Value {
    let club = c.club().name.clone();
    let mut ruhm: Vec<(usize, u32, u32, u32)> = c.world.players.iter().enumerate().filter_map(|(i, pl)| {
        let (mut a, mut g) = pl.profil.laufbahn.iter().filter(|x| x.1 == club)
            .fold((0u32, 0u32), |s, x| (s.0 + x.2 as u32, s.1 + x.3 as u32));
        if pl.team == c.own as i32 { let s = c.saison_bei_uns(i); a += s.0; g += s.1; }
        (a > 0).then_some((i, a, g, pl.assists as u32))
    }).collect();
    ruhm.sort_by_key(|x| (std::cmp::Reverse(x.1), std::cmp::Reverse(x.2)));
    let mut gruppen: Vec<(String, Vec<u32>)> = vec![];
    for x in c.world.titles.iter().filter(|x| x.club == c.own) {
        match gruppen.iter_mut().find(|g| g.0 == x.comp) { Some(g) => g.1.push(x.season), None => gruppen.push((x.comp.clone(), vec![x.season])) }
    }
    let snap = |s: &crate::verein4::Snapshot| json!({"saison": crate::date::season_label(s.season), "club": s.club,
        "umsatz": s.umsatz, "gehaelter": s.gehaelter, "kaderwert": s.kaderwert, "saldo": s.saldo,
        "platz": s.platz, "punkte": s.punkte, "tore": s.tore, "gegentore": s.gegentore,
        "zuschauer": s.zuschauer.round(), "titel": s.titel });
    let doku_jetzt = { let d = c.b4_doku(); json!({"saison": crate::date::season_label(d.season),
        "kapitel": d.kapitel.iter().map(|(h, x)| json!({"titel": h, "text": x })).collect::<Vec<_>>() }) };
    let mut fuenf: Vec<Value> = c.v4.snapshots.iter().rev().take(5).rev().map(snap).collect();
    fuenf.push(snap(&c.b4_snapshot()));
    json!({
        "hall": ruhm.iter().take(15).map(|&(p, a, g, v)| json!({"p": p, "name": c.world.players[p].name,
            "spiele": a, "tore": g, "vorlagen": v, "nr": c.world.players[p].no,
            "eigen": c.world.players[p].team == c.own as i32 })).collect::<Vec<_>>(),
        "titel": gruppen.iter().map(|(comp, saisons)| json!({"name": crate::world::liga_anzeige(comp),
            "anzahl": saisons.len(), "saisons": saisons.iter().map(|s| crate::date::season_label(*s)).collect::<Vec<_>>() })).collect::<Vec<_>>(),
        "nummern": c.v4.nummern.iter().map(|(nr, n)| json!({"nr": nr, "name": n })).collect::<Vec<_>>(),
        "fuenf": fuenf,
        "dokus": c.v4.dokus.iter().rev().map(|d| json!({"saison": crate::date::season_label(d.season), "club": d.club,
            "kapitel": d.kapitel.iter().map(|(h, x)| json!({"titel": h, "text": x })).collect::<Vec<_>>() })).collect::<Vec<_>>(),
        "doku_jetzt": doku_jetzt,
        "historie": c.history.iter().rev().take(12).cloned().collect::<Vec<_>>(),
    })
}

fn manager(c: &Career) -> Value {
    let angebote: Vec<Value> = c.inbox.iter().filter(|m| !m.done)
        .filter_map(|m| if let Action::JobOffer { club, wage } = m.action { Some((m.id, club, wage)) } else { None })
        .map(|(id, club, wage)| json!({"id": id, "club": c.world.clubs[club].name, "vid": c.world.clubs[club].id,
            "gehalt": money(wage), "ruf": c.world.clubs[club].rep.round(),
            "liga": c.world.leagues[c.world.clubs[club].league].anzeige() })).collect();
    let frei: Vec<Value> = (0..c.world.clubs.len())
        .filter(|&x| x != c.own && c.world.clubs[x].manager == "Interimstrainer")
        .take(20).map(|x| json!({"club": x, "name": c.world.clubs[x].name, "vid": c.world.clubs[x].id,
            "ruf": c.world.clubs[x].rep.round(), "liga": c.world.leagues[c.world.clubs[x].league].anzeige(),
            "ziele": crate::bewerbung::ziele(&c.world, x).iter().map(|(z, platz)| json!({
                "z": z, "name": crate::bewerbung::ziel_t(*z), "platz": platz })).collect::<Vec<_>>() })).collect();
    json!({
        "name": c.coach, "verein": c.club().name, "entlassen": c.fired,
        "ruf": c.trainerruf().round(), "gehalt": money(c.mgr_wage), "vermoegen": money(c.mgr_money),
        "vertrag_bis": crate::date::short(c.mensch.vertrag_bis / crate::date::SEASON_DAYS, c.mensch.vertrag_bis % crate::date::SEASON_DAYS),
        "bonus": money(c.v4.vertrag_bonus), "abfindung": money(c.v4.vertrag_abfindung),
        "angebote": angebote, "frei": frei,
        "bewerbungen": c.mgr.bewerbungen.iter().map(|x| json!({"club": c.world.clubs[x.club].name,
            "schritt": x.schritt, "angebot": x.angebot })).collect::<Vec<_>>(),
        "verhandlung": c.mgr.verh.as_ref().map(|j| json!({"club": c.world.clubs[j.club].name,
            "angebot": [money(j.angebot[0]), format!("{:.0}", j.angebot[1]), money(j.angebot[2]), format!("{:.0}", j.angebot[3])],
            "forderung": [money(j.punkte[0]), format!("{:.0}", j.punkte[1]), money(j.punkte[2]), format!("{:.0}", j.punkte[3])],
            "stimmung": j.stimmung(), "runde": j.runde })),
        "vorhaben": (0..4).map(|i| json!({"i": i, "name": crate::bewerbung::vorhaben_t(i) })).collect::<Vec<_>>(),
        "historie": c.history.iter().rev().take(8).cloned().collect::<Vec<_>>(),
    })
}

/// The phone URL of a post picture: gallery pictures by index, uploaded
/// phone photos through the authenticated upload route (stage 3).
fn sozial_foto_url(c: &Career, datei: &str) -> Option<String> {
    if let Some(name) = datei.strip_prefix("social_uploads/") {
        if !name.is_empty() && name.chars().all(|x| x.is_ascii_alphanumeric() || matches!(x, '.' | '-' | '_')) && !name.contains("..") {
            return Some(format!("/api/social/foto/{name}"));
        }
        return None;
    }
    c.ingame_bilder.iter().position(|x| x.datei == datei).map(|i| format!("/img/galerie/{i}"))
}

/// Social Media on the phone (social.rs): your and the club's profile, the
/// feed with likes/follows/comments, the accounts, tones and gallery photos.
/// Open incidents (stage 3) ride on their post with their answer buttons.
fn sozial(c: &mut Career) -> Value {
    c.social_an();
    let konto = |c: &Career, k: &crate::social::Konto| json!({
        "id": k.id, "art": k.art, "name": k.name, "handle": k.handle,
        "follower": crate::social::follower_text(k.follower), "follower_zahl": k.follower,
        "farbe": farbe(k.farbe), "folgt": c.social_folgt(&k.id), "verifiziert": matches!(k.art.as_str(), "verein"|"liga"|"journalist"|"pundit"|"insider"|"agent"|"media"|"trainer"),
        "p": k.spieler, "fid": k.spieler.and_then(|p| c.world.players.get(p)).map(|pl| pl.id),
        "vid": k.verein.map(|v| c.world.clubs[v].id),
        "verein": k.verein.map(|v| c.world.clubs[v].short.clone()),
    });
    let profil = |c: &Career, id: &str| {
        let k = c.social_konto(id).cloned().unwrap_or_default();
        let mut v = konto(c, &k);
        v["beitraege"] = json!(c.social.beitraege.iter().filter(|b| b.autor == id).count());
        v["folgt_zahl"] = json!(if id == "ich" { c.social.folgt.len() } else { 0 });
        v["fotos"] = json!(c.social.beitraege.iter().filter(|b| b.autor == id)
            .filter_map(|b| b.foto.as_ref().and_then(|d| sozial_foto_url(c, d)))
            .take(9).collect::<Vec<_>>());
        v
    };
    let feed: Vec<Value> = c.social.beitraege.iter().take(60).map(|b| {
        let k = c.social_konto(&b.autor).cloned().unwrap_or_default();
        let ereignis = c.social.ereignisse.iter().find(|e| e.beitrag == b.id && !e.erledigt).map(|e| json!({
            "id": e.id, "art": e.art,
            "optionen": Career::ereignis_optionen(&e.art).into_iter().map(|o| json!({"key": o.0, "name": o.1})).collect::<Vec<_>>() }));
        json!({"id": b.id, "autor": konto(c, &k), "text": b.text, "art": b.art, "ton": b.ton,
            "wichtig": b.wichtig, "optionen": c.x_optionen(b.id).into_iter().map(|o| json!({"key": o.0, "label": o.1})).collect::<Vec<_>>(),
            "reposts": crate::social::follower_text(b.likes / 7 + 3), "views": crate::social::follower_text(b.likes * 23 + 900),
            "foto": b.foto.as_ref().and_then(|d| c.ingame_bilder.iter().position(|x| &x.datei == d)),
            "foto_url": b.foto.as_ref().and_then(|d| sozial_foto_url(c, d)),
            "ereignis": ereignis,
            "likes": crate::social::follower_text(b.likes), "gemocht": b.gemocht,
            "datum": crate::date::short(b.tag / crate::date::SEASON_DAYS, b.tag % crate::date::SEASON_DAYS),
            "kommentare": b.kommentare.iter().map(|x| {
                let ak = c.social_konto(&x.autor).cloned().unwrap_or_default();
                json!({"autor": konto(c, &ak), "text": x.text})
            }).collect::<Vec<_>>()})
    }).collect();
    let mut konten: Vec<Value> = c.social.konten.iter().filter(|k| k.id != "ich").map(|k| konto(c, k)).collect();
    konten.sort_by_key(|k| std::cmp::Reverse(k["follower_zahl"].as_u64().unwrap_or(0)));
    json!({
        "ich": profil(c, "ich"), "verein": profil(c, "verein"),
        "feed": feed, "konten": konten,
        "toene": crate::social::TOENE.iter().map(|x| json!({"key": x, "name": t(&format!("ui.soc.ton.{x}"))})).collect::<Vec<_>>(),
        "galerie": c.ingame_bilder.iter().enumerate().rev().take(12).map(|(i, b)| json!({"i": i,
            "spiel": format!("{} – {}", c.world.clubs.get(b.h).map(|v| v.short.as_str()).unwrap_or("?"),
                c.world.clubs.get(b.a).map(|v| v.short.as_str()).unwrap_or("?")),
            "datum": crate::date::short(b.abs / crate::date::SEASON_DAYS, b.abs % crate::date::SEASON_DAYS)})).collect::<Vec<_>>(),
        "x": {"kredibilitaet": c.x_kredibilitaet().round(), "delegiert": c.geschehen.delegiert,
            "trending": c.geschehen.ereignisse.iter().rev().take(5).map(|e| json!({"fakt": e.fakt, "wichtig": e.wichtig, "art": e.art})).collect::<Vec<_>>()},
        "eigen_optionen": c.x_eigen_optionen().into_iter().map(|o| json!({"key": o.0, "label": o.1, "hinweis": o.2,
            "spieler": c.x_eigen_spieler(&o.0).into_iter().map(|x| json!({"p": x.0, "name": x.1, "warum": x.2})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "lage": c.social.letzte_lage.map(|l| json!({"tore": l.1, "gegentore": l.2, "derby": l.3,
            "tage": c.abs().saturating_sub(l.0)})),
    })
}

fn vertrag(c: &mut Career) -> Value {
    let (klub, gehalt, bis, klauseln) = c.vertrag_stand();
    json!({"klub": klub, "manager": c.coach, "gehalt": gehalt, "bis": bis, "klauseln": klauseln,
        "signiert": c.vertrag_signiert(),
        "unterschrift": c.geschehen.unterschrift,
        "farbe": farbe(c.club().c1),
        "aktionen": [
            {"key": "extend", "label": crate::ereignisse::tt("Request extension", "Verlängerung anfragen")},
            {"key": "clause", "label": crate::ereignisse::tt("Request a clause", "Klausel anfragen")},
            {"key": "terminate", "label": crate::ereignisse::tt("Terminate / resign", "Auflösen / zurücktreten")}]})
}
fn dialog_seite(c: &mut Career) -> Value {
    match c.dialog_stand() {
        Some(d) => json!({"art": d.art, "ausdruck": d.ausdruck, "partner": {"name": d.partner, "rolle": d.rolle}, "text": d.text,
            "meter": {"label": d.meter_label, "wert": d.meter.round()}, "runde": d.runde, "runden": d.runden,
            "farbe": farbe(d.farbe),
            "angebot": d.angebot.as_ref().map(|a| json!({
                "karten": a.karten.iter().map(|k| json!({"key": k.key, "label": k.label, "detail": k.detail})).collect::<Vec<_>>(),
                "gewaehlt": a.gewaehlt, "gefordert": a.gefordert,
                "forderung_wort": crate::game::Career::angebot_forderung_wort(a),
                "ziel_jahre": a.ziel_jahre,
                "gehalt_pct": a.gehalt_pct, "jahre": a.jahre,
                "gehalt_label": a.gehalt_label, "bewertung": a.bewertung.round()})),
            "optionen": d.optionen.into_iter().map(|o| json!({"key": o.0, "label": o.1})).collect::<Vec<_>>() }),
        None => json!({"leer": true, "optionen": [], "text": crate::ereignisse::tt("No conversation open. Start one:", "Kein Gespräch offen. Starten Sie eins:"),
            "starts": ["agent", "board", "spieler", "rivale", "interview_vor", "interview_nach", "job", "presse"]}),
    }
}
pub fn befehl(c: &mut Career, b: &Value) -> Value {
    nummern(c);
    let was = b["befehl"].as_str().unwrap_or("");
    let ok = |m: &str| json!({"ok": true, "meldung": m});
    let fehler = |m: &str| json!({"ok": false, "meldung": m});
    match was {
        // Social Media (social.rs): post with a tone and gallery photo, like, follow, reply
        "sozial_post" => {
            // an uploaded phone photo (stage 3) wins over the gallery pick;
            // the name is checked here and the file must stand in the career
            let upload = b["foto_upload"].as_str().filter(|d| {
                d.strip_prefix("social_uploads/").is_some_and(|n| !n.is_empty() && !n.contains("..")
                    && n.chars().all(|x| x.is_ascii_alphanumeric() || matches!(x, '.' | '-' | '_'))
                    && (n.ends_with(".jpg") || n.ends_with(".png") || n.ends_with(".webp")))
                    && c.karriere_dir().join(d).is_file()
            }).map(|d| d.to_string());
            match upload {
                Some(d) => match c.social_posten_datei(b["text"].as_str().unwrap_or(""), b["ton"].as_str().unwrap_or("motivation"), Some(d)) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
                None if b["foto_upload"].as_str().is_some_and(|d| !d.is_empty()) => fehler(t("ui.soc.fehler.foto")),
                None => match c.social_posten(b["text"].as_str().unwrap_or(""), b["ton"].as_str().unwrap_or("motivation"),
                    b["foto"].as_u64().map(|x| x as usize)) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
            }
        }
        "sozial_ereignis" => match c.social_ereignis_antworten(b["id"].as_u64().unwrap_or(0), b["wahl"].as_str().unwrap_or("")) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "sozial_like" => match c.social_like(b["id"].as_u64().unwrap_or(0)) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "sozial_folgen" => match c.social_folgen(b["konto"].as_str().unwrap_or("")) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "sozial_antwort" => fehler(crate::ereignisse::tt("Replies on X are choices now.", "Antworten auf X sind jetzt Entscheidungen.")),
        "x_wahl" => match c.x_wahl(b["id"].as_u64().unwrap_or(0), b["key"].as_str().unwrap_or("ignore")) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "x_eigen" => match c.x_eigen_mit(b["key"].as_str().unwrap_or(""),
            b["spieler"].as_u64().map(|x| x as usize)) { Ok(m) => {
            // an uploaded/gallery photo rides on the statement post
            let foto = b["foto_upload"].as_str().filter(|d| d.starts_with("social_uploads/") && !d.contains("..")).map(|d| d.to_string())
                .or_else(|| b["foto"].as_u64().and_then(|i| c.ingame_bilder.get(i as usize)).map(|x| x.datei.clone()));
            if let Some(f) = foto { if let Some(post) = c.social.beitraege.iter_mut().find(|x| x.autor == "ich") { post.foto = Some(f); } }
            ok(&m) }, Err(e) => fehler(&e) },
        "x_delegieren" => { c.x_delegieren(b["an"].as_bool().unwrap_or(false)); ok(crate::ereignisse::tt("Saved.", "Gespeichert.")) }
        "dialog_start" => match c.dialog_start(b["art"].as_str().unwrap_or("presse")) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "dialog_wahl" => match c.dialog_wahl(b["key"].as_str().unwrap_or("")) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "vertrag_aktion" => match c.vertrag_aktion(b["key"].as_str().unwrap_or("")) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "dialog_angebot" => match c.dialog_angebot(
            b["karten"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(|x| x.to_string())).collect()).unwrap_or_default(),
            b["gehalt_pct"].as_i64().unwrap_or(0) as i32,
            b["jahre"].as_i64().unwrap_or(1) as i32) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "vertrag_unterschrift" => {
            let striche: Vec<Vec<(f32, f32)>> = b["striche"].as_array().map(|a| a.iter().map(|s| {
                s.as_array().map(|pts| pts.iter().filter_map(|pt| {
                    let xy = pt.as_array()?;
                    Some((xy.first()?.as_f64()? as f32, xy.get(1)?.as_f64()? as f32))
                }).collect()).unwrap_or_default()
            }).collect()).unwrap_or_default();
            match c.vertrag_unterschreiben(striche) { Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        "rueckgaengig" => if c.rueckgaengig() { ok(t("ui.handy.rueckgaengig_ok")) } else { fehler(t("ui.handy.nichts_rueckgaengig")) },
        "speichern" => match c.save_mit_sicherung() { Ok(()) => ok(t("ui.pages.gesichert")), Err(e) => fehler(&e) },
        "post_gelesen" => {
            let id = b["id"].as_u64().unwrap_or(0);
            match c.inbox.iter_mut().find(|m| m.id == id) { Some(m) => { m.read = true; ok("") } None => fehler(t("ui.handy.nachricht_weg")) }
        }
        "mentor_vorschlaege" => {
            let _n = c.mentor_vorschlaege();
            ok(crate::ereignisse::tt("Mentor proposals are in your inbox.", "Mentor-Vorschläge sind im Posteingang."))
        }
        "halbzeit_antwort" => {
            let (gf, ga) = (b["gf"].as_u64().unwrap_or(0) as u8, b["ga"].as_u64().unwrap_or(0) as u8);
            ok(&c.halbzeit_antwort(Career::halbzeit_stand(gf, ga), b["key"].as_str().unwrap_or("sachlich")))
        }
        "post_delegieren" => {
            // delegate this one case to the assistant, exactly like the
            // desktop inbox button (vorgang::delegieren)
            let id = b["id"].as_u64().unwrap_or(0);
            let Some(i) = c.inbox.iter().position(|m| m.id == id) else { return fehler(t("ui.handy.nachricht_weg")) };
            if c.inbox[i].done { return fehler(t("ui.handy.schon_erledigt")); }
            c.undo_merken();
            c.delegieren(i);
            ok(crate::ereignisse::tt("Delegated to your assistant.", "An den Co-Trainer delegiert."))
        }
        "post_entscheiden" => {
            let id = b["id"].as_u64().unwrap_or(0);
            let Some(i) = c.inbox.iter().position(|m| m.id == id) else { return fehler(t("ui.handy.nachricht_weg")) };
            if c.inbox[i].done { return fehler(t("ui.handy.schon_erledigt")); }
            c.undo_merken();
            c.answer(i, b["ja"].as_bool().unwrap_or(true), b["wahl"].as_u64().unwrap_or(0) as u8);
            ok(t("ui.handy.entschieden"))
        }
        "presse" => {
            if c.press.is_none() { return fehler(t("ui.handy.keine_presse")); }
            // wahl missing = do not go / break off, like the laptop button
            c.answer_press(b["wahl"].as_u64().map(|x| x as usize));
            ok(t("ui.handy.geantwortet"))
        }
        "ffp_prognose" => {
            let fee = b["fee"].as_f64().unwrap_or(0.0);
            let gehalt = b["gehalt"].as_f64().unwrap_or(0.0);
            let jahre = b["jahre"].as_u64().unwrap_or(4).clamp(1, 8) as u32;
            let alt = b["alt_gehalt"].as_f64().unwrap_or(0.0);
            let pr = c.ffp_prognose(fee, gehalt, jahre, alt);
            json!({"ok": true, "meldung": "", "prognose": prognose_json(pr)})
        }
        "fl27_erlauben" => { c.fl27_erlaubt = true; c.fl27_bestaetigt = true; ok(t("ui.pages.spielstart_erlaubt")) }
        "taktik_wert" => {
            if !c.t9.aktiv { c.t9 = crate::taktik9::Taktik9::aus_tactic(&c.tactic); }
            let wert = b["wert"].as_u64().unwrap_or(0);
            let feld = b["feld"].as_str().unwrap_or("");
            match feld {
                "mentalitaet" if (1..=7).contains(&wert) => c.t9.mentalitaet = wert as u8,
                "flanken" if (1..=5).contains(&wert) => c.t9.flanken = wert as u8,
                "nach_gewinn" if wert <= 2 => c.t9.nach_gewinn = wert as u8,
                "ordnen" if wert <= 1 => { c.t9.ordnen = wert == 1; if c.t9.ordnen { c.t9.schalter[0] = false; } }
                _ if crate::taktik9::REGLER.contains(&feld) && (1..=5).contains(&wert) => {
                    let i = crate::taktik9::REGLER.iter().position(|x| *x == feld).unwrap();
                    c.t9.regler[i] = wert as u8;
                }
                _ if crate::taktik9::SCHALTER.contains(&feld) && wert <= 1 => {
                    let i = crate::taktik9::SCHALTER.iter().position(|x| *x == feld).unwrap();
                    c.t9.schalter[i] = wert == 1;
                    if i == 0 && c.t9.schalter[0] { c.t9.ordnen = false; }
                }
                _ => return fehler(""),
            }
            c.t9.angepasst = true;
            c.taktik9_anwenden();
            ok("")
        }
        // UI v4: Style preset, set-piece takers/routines, tactic templates
        "gaya" => {
            let Some((_, i)) = GAYA.iter().find(|(k, _)| *k == b["key"].as_str().unwrap_or("")) else { return fehler("") };
            c.stil_waehlen(*i);
            ok(&crate::tf!("ui.handy.gaya_gesetzt", t(&format!("ui.t9.idee.{}", crate::taktik9::IDEEN[*i]))))
        }
        "schuetze" => {
            let art = b["art"].as_u64().unwrap_or(9);
            if art > 3 { return fehler(""); }
            // p missing/null = back to the best man on the pitch
            let id = match b["p"].as_u64() {
                None => None,
                Some(p) => {
                    let p = p as usize;
                    if !c.squad().contains(&p) { return fehler(t("ui.handy.nicht_im_kader")); }
                    Some(c.world.players[p].id)
                }
            };
            match art { 0 => c.std.elfer = id, 1 => c.std.freistoss = id, 2 => c.std.ecken = id,
                _ => { c.std.kapitaen = id; if c.std.vize == id { c.std.vize = None; }
                    if let Some(p) = b["p"].as_u64() { c.kapitaen_setzen(p as usize); } } }
            match id { Some(_) => ok(&crate::tf!("ui.handy.schuetze_gesetzt",
                    c.schuetze(art as u8).map(|p| c.world.players[p].name.as_str()).unwrap_or(""))),
                None => ok(t("ui.handy.schuetze_auto")) }
        }
        "routine" => {
            let wert = b["wert"].as_u64().unwrap_or(9);
            if wert > 3 { return fehler(""); }
            match b["was"].as_str().unwrap_or("") {
                "ecke" => c.std.routinen[0] = wert as u8,
                "freistoss" => c.std.routinen[1] = wert as u8,
                _ => return fehler(""),
            }
            ok(t("ui.handy.routine_gesetzt"))
        }
        "vorlage_speichern" => match c.vorlage_speichern() {
            Ok(()) => ok(t("ui.handy.vorlage_gespeichert")), Err(e) => fehler(&e) },
        "vorlage_laden" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.std.vorlagen.len() { return fehler(""); }
            ok(&c.vorlage_laden(i))
        }
        "vorlage_loeschen" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.std.vorlagen.len() { return fehler(""); }
            c.vorlage_loeschen(i);
            ok(t("ui.handy.vorlage_geloescht"))
        }
        "formation" => { let f = b["nr"].as_u64().unwrap_or(0) as usize; if f < FORMATIONS.len() { c.formation_wechseln(f, 0.0); ok(FORMATIONS[f]) } else { fehler("") } }
        "co_aufstellen" => { c.auto_lineup(); ok(t("ui.handy.co_aufgestellt")) }
        // Stufe 2: a player search with a free scout in the own league, or a scout sent to one player
        "auftrag" | "scouten" => {
            let belegt: Vec<String> = c.auftraege.iter().filter(|x| !x.fertig).map(|x| x.scout.clone()).collect();
            let wunsch = b["scout"].as_str().unwrap_or("");
            let Some(scout) = c.scouts.iter().find(|s| !belegt.contains(&s.name) && (wunsch.is_empty() || s.name == wunsch)).map(|s| s.name.clone()) else { return fehler(t("ui.pages.alle_scouts_haben_schon_einen")) };
            let tage = b["tage"].as_u64().unwrap_or(if was == "auftrag" { 14 } else { 21 }).clamp(7, 42) as u32;
            let x = if was == "auftrag" {
                crate::auftraege::Auftrag { art: crate::auftraege::SUCHE, scout, gruppe: b["gruppe"].as_str().unwrap_or("st").to_string(),
                    alter_min: b["alter_min"].as_u64().unwrap_or(17).clamp(15, 40) as u8,
                    alter_max: b["alter_max"].as_u64().unwrap_or(30).clamp(16, 45) as u8,
                    liga: Some(c.league()), weite: b["weite"].as_u64().unwrap_or(0).min(3) as u8,
                    knapp: b["knapp"].as_bool().unwrap_or(false),
                    staerke_min: b["staerke_min"].as_f64().unwrap_or(0.0) as f32, ..Default::default() }
            } else {
                let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
                if p >= c.world.players.len() { return fehler(""); }
                crate::auftraege::Auftrag { art: crate::auftraege::BEOBACHTEN, scout, spieler: Some(p), ..Default::default() }
            };
            match c.auftrag_anlegen(x, tage) { Ok(m) => json!({"ok": true, "meldung": m}), Err(e) => fehler(&e) }
        }
        "merken" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() { return fehler(""); }
            if c.merkliste.contains(&p) { c.merkliste.retain(|&x| x != p); ok(t("ui.handy.von_merkliste")) } else { c.merkliste.push(p); ok(t("ui.post.auf_merkliste")) }
        }
        "trainingswoche" => {
            let id = b["id"].as_str().unwrap_or("");
            match crate::trainingsplan::werk().into_iter().find(|w| w.0 == id) { Some(w) => { c.wochenplan = w.1; c.plan_uebernehmen(); ok(t("tp.ok.uebernommen")) } None => fehler("") }
        }
        "tauschen" => {
            let (a, z) = (b["a"].as_u64().unwrap_or(u64::MAX) as usize, b["b"].as_u64().unwrap_or(u64::MAX) as usize);
            let sq = c.squad();
            if !sq.contains(&a) || !sq.contains(&z) { return fehler(t("ui.handy.nicht_im_kader")); }
            match (c.xi.iter().position(|&x| x == a), c.xi.iter().position(|&x| x == z)) {
                (Some(i), Some(j)) => c.xi.swap(i, j),
                (Some(i), None) => c.xi[i] = z,
                (None, Some(j)) => c.xi[j] = a,
                _ => return fehler(t("ui.handy.einer_in_der_elf")),
            }
            ok(t("ui.handy.getauscht"))
        }
        "simulieren" => {
            if c.today_match().is_none() { return fehler(t("ui.handy.kein_spiel")); }
            c.undo_merken();
            c.press = None;
            let res = c.prepare_match(None);
            c.apply_own_match(res);
            let r = c.last_result.clone().unwrap_or_default();
            let (eig, geg) = if r.h == c.own { (r.hg, r.ag) } else { (r.ag, r.hg) };
            let _ = c.save_mit_sicherung();
            // the events for the phone's minute-by-minute replay (goals, cards, substitutions, chances)
            let name = |p: usize| c.world.players[p].name.clone();
            let ereignisse: Vec<Value> = r.events.iter().map(|e| json!({"min": e.min, "seite": e.side, "art": e.kind, "name": name(e.pid), "zweiter": e.pid2.map(name)})).collect();
            json!({"ok": true, "meldung": format!("{} {}:{} {}", c.world.clubs[r.h].name, r.hg, r.ag, c.world.clubs[r.a].name),
                "ergebnis": {"eigen": eig, "gegner": geg, "bericht": r.reason, "heim": c.world.clubs[r.h].name, "gast": c.world.clubs[r.a].name, "hid": c.world.clubs[r.h].id, "aid": c.world.clubs[r.a].id,
                    "hfarbe": farbe(c.world.clubs[r.h].c1), "afarbe": farbe(c.world.clubs[r.a].c1), "hg": r.hg, "ag": r.ag, "ereignisse": ereignisse}})
        }

        "auftrag_abbrechen" => {
            let id = b["id"].as_u64().unwrap_or(0) as u32;
            match c.auftraege.iter_mut().find(|x| x.id == id && !x.fertig) {
                Some(x) => { x.fertig = true; ok("Assignment cancelled.") }
                None => fehler("Assignment not found."),
            }
        }
        "registrierung" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() { return fehler(""); }
            match c.liga_melden(p) { Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        "neg_start" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() { return fehler(""); }
            if let Some(g) = c.kaderregel_verstoss(c.own, p) { return fehler(&g); }
            match c.open_neg(p) { Ok(_) => ok("Negotiations opened. See Negotiations."), Err(e) => fehler(&e) }
        }
        "neg_leihe" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() { return fehler(""); }
            if let Some(g) = c.kaderregel_verstoss(c.own, p) { return fehler(&g); }
            let monate = b["monate"].as_u64().unwrap_or(12).clamp(6, 24) as u32;
            let kauf = b["kauf"].as_u64().unwrap_or(0).min(2) as u8;
            match c.leihanfrage(p, monate, kauf) { Ok(_) => ok("Loan talks opened. See Negotiations."), Err(e) => fehler(&e) }
        }
        "neg_angebot" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.negs.len() || c.negs[i].stage >= 2 { return fehler("Talks are over."); }
            let betrag = b["betrag"].as_f64().unwrap_or(0.0);
            if betrag < 0.0 { return fehler(""); }
            {
                let n = &mut c.negs[i];
                if n.verkauf { n.fee = betrag; }
                else if n.stage == 0 { n.fee = betrag; }
                else { n.wage = betrag; n.years = b["jahre"].as_u64().unwrap_or(n.years as u64).clamp(1, 8) as u32; }
                let kl = &mut n.kl;
                let setz = |feld: &mut u8, key: &str| if let Some(v) = b[key].as_u64() { *feld = v.min(4) as u8; };
                setz(&mut kl.ausstieg, "kl_ausstieg"); setz(&mut kl.tor, "kl_tor"); setz(&mut kl.einsatz, "kl_einsatz");
                setz(&mut kl.steigerung, "kl_steigerung"); setz(&mut kl.weiterverkauf, "kl_weiterverkauf");
                setz(&mut kl.rueckkauf, "kl_rueckkauf"); setz(&mut kl.raten, "kl_raten"); setz(&mut kl.bonus, "kl_bonus");
                if let Some(l) = b["spielzeit"].as_bool() { n.live.spielzeit = l; }
            }
            c.submit_neg(i);
            ok(&c.negs.get(i).map(|n| n.text.clone()).unwrap_or_default())
        }
        "neg_annehmen" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.negs.len() { return fehler(""); }
            c.neg_annehmen(i);
            ok(&c.negs.get(i).map(|n| n.text.clone()).unwrap_or_default())
        }
        "neg_beenden" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.negs.len() { return fehler(""); }
            c.neg_beenden(i);
            ok(&c.negs[i].text.clone())
        }
        "neg_zeit" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.negs.len() { return fehler(""); }
            match c.neg_zeit(i) { Ok(()) => ok(&c.negs[i].text.clone()), Err(e) => fehler(&e) }
        }
        "neg_frage" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.negs.len() { return fehler(""); }
            match c.neg_frage(i) { Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        "leihe_spieler" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.negs.len() { return fehler(""); }
            c.leihe_spieler(i, b["versprochen"].as_bool().unwrap_or(false));
            ok(&c.negs.get(i).map(|n| n.text.clone()).unwrap_or_default())
        }
        "training_typ" => {
            c.wochenplan_an();
            let (d, typ) = (b["tag"].as_u64().unwrap_or(99) as usize, b["typ"].as_u64().unwrap_or(99) as u8);
            if d >= c.wochenplan.tage.len() || typ > 3 { return fehler(""); }
            crate::trainingsplan::typ_setzen(&mut c.wochenplan.tage[d], typ);
            c.co_training = false;
            c.plan_uebernehmen();
            ok("")
        }
        "training_zelle" => {
            c.wochenplan_an();
            let (d, slot) = (b["tag"].as_u64().unwrap_or(99) as usize, b["slot"].as_u64().unwrap_or(99) as usize);
            if d >= c.wochenplan.tage.len() || slot >= 3 { return fehler(""); }
            let einheit = b["einheit"].as_str().unwrap_or("");
            if einheit.is_empty() {
                c.wochenplan.tage[d].slots[slot] = None;
            } else {
                if !crate::trainingsplan::katalog().contains(&einheit) { return fehler("Unknown session."); }
                if !crate::trainingsplan::passt(c.wochenplan.tage[d].typ, slot, einheit) {
                    return fehler("That session does not fit this day.");
                }
                c.wochenplan.tage[d].slots[slot] = Some(crate::trainingsplan::Zelle {
                    einheit: einheit.to_string(), stufe: b["stufe"].as_u64().unwrap_or(1).min(2) as u8 });
            }
            c.co_training = false;
            c.plan_uebernehmen();
            ok("")
        }
        "co_training" => { c.co_training = b["an"].as_bool().unwrap_or(!c.co_training); ok("") }
        "programm" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() || c.world.players[p].team != c.own as i32 { return fehler(""); }
            let prog = b["programm"].as_u64().unwrap_or(0).min(2) as u8;
            if prog > 0 && c.squad().iter().filter(|&&x| x != p && c.world.players[x].program > 0).count() >= 6 {
                return fehler("At most six individual programmes at once.");
            }
            if prog == 2 && c.world.players[p].age > 23 { return fehler("Extra sessions are for players up to 23."); }
            c.world.players[p].program = prog;
            if let Some(f) = b["fokus"].as_u64() { c.world.players[p].ent.fokus = f.min(12) as u8; }
            ok("")
        }
        "akademie_befoerdern" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() || c.world.players[p].youth == 0 { return fehler(""); }
            c.promote(p);
            ok("Promoted to the first team.")
        }
        "akademie_gast" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() { return fehler(""); }
            match c.gast_setzen(p, b["an"].as_bool().unwrap_or(true)) { Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        "personal_einstellen" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.stab_bewerber().len() { return fehler(""); }
            match c.stab_einstellen(i) { Ok(()) => ok("Staff member signed."), Err(e) => fehler(&e) }
        }
        "personal_entlassen" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.stab.len() { return fehler(""); }
            c.stab_entlassen(i);
            ok("Staff member dismissed.")
        }
        "scout_einstellen" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.bewerber().len() { return fehler(""); }
            match c.scout_einstellen(i) { Ok(()) => ok("Scout signed."), Err(e) => fehler(&e) }
        }
        "scout_entlassen" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.scouts.len() { return fehler(""); }
            c.scout_entlassen(i);
            ok("Scout dismissed.")
        }
        "delegieren" => {
            let art = b["art"].as_u64().unwrap_or(99) as u8;
            if art > 6 { return fehler(""); }
            c.zst_setzen(art, b["an"].as_bool().unwrap_or(false));
            ok("")
        }
        // Batch 3: press conference on demand, interview offer, team talks, dressing room, fans, medical, federation
        "presse_start" => {
            if c.press.is_some() { return fehler("The press is already waiting."); }
            c.presse_neu(false);
            ok("The press conference begins.")
        }
        "interview_antwort" => {
            let key = if b["ja"].as_bool().unwrap_or(false) { "zusage" } else { "absage" };
            ok(&c.sendung_antwort(key))
        }
        "pep_vor" => {
            let (ziel, ton, fokus) = (b["ziel"].as_u64().unwrap_or(0) as usize, b["ton"].as_u64().unwrap_or(1) as usize, b["fokus"].as_u64().unwrap_or(1) as usize);
            match c.pep_talk_vor(ziel, ton, fokus) {
                Ok((satz, reaktionen)) => json!({"ok": true, "meldung": satz,
                    "reaktionen": reaktionen.into_iter().map(|(p, d)| json!({"name": c.world.players[p].name, "moral": (d * 10.0).round() / 10.0})).collect::<Vec<_>>()}),
                Err(e) => fehler(&e),
            }
        }
        "pep_halbzeit" => {
            let ton = b["ton"].as_str().unwrap_or("sachlich");
            if !["warm", "sachlich", "bestimmt", "hart", "lob"].contains(&ton) { return fehler(""); }
            let (gf, ga) = (b["gf"].as_u64().unwrap_or(0).min(20) as u8, b["ga"].as_u64().unwrap_or(0).min(20) as u8);
            let (satz, reaktionen) = c.pep_talk_halbzeit(gf, ga, ton);
            json!({"ok": true, "meldung": satz,
                "reaktionen": reaktionen.into_iter().map(|(p, d)| json!({"name": c.world.players[p].name, "moral": (d * 10.0).round() / 10.0})).collect::<Vec<_>>()})
        }
        "kapitaen" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() || c.world.players[p].team != c.own as i32 { return fehler(""); }
            c.kapitaen_setzen(p);
            c.std.kapitaen = Some(c.world.players[p].id);
            ok(&format!("{} wears the armband now.", c.world.players[p].name))
        }
        "vize" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() || c.world.players[p].team != c.own as i32 { return fehler(""); }
            c.std.vize = Some(c.world.players[p].id);
            ok(&format!("{} is vice-captain now.", c.world.players[p].name))
        }
        "versprechen" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            let art = b["art"].as_str().unwrap_or("");
            if p >= c.world.players.len() || c.world.players[p].team != c.own as i32
                || !["spielzeit", "rolle", "vertrag", "gehalt", "freigabe"].contains(&art) { return fehler(""); }
            if c.mensch.versprechen.iter().any(|v| v.pid == p && v.art == art && v.stand == 0) {
                return fehler("He already holds an open promise of that kind.");
            }
            c.versprechen_geben(p, art);
            ok(&format!("Promise given to {}. He will hold you to it.", c.world.players[p].name))
        }
        "kabinen_gespraech" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            let ton = b["ton"].as_str().unwrap_or("ermutigen");
            if p >= c.world.players.len() || c.world.players[p].team != c.own as i32 { return fehler(""); }
            let d = c.kabinen_gespraech(p, ton);
            ok(&format!("{}: morale {:+.0}.", c.world.players[p].name, d))
        }
        "fanaktion" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.fanaktionen().len() { return fehler(""); }
            match c.fanaktion(i) { Ok(()) => ok("The fans appreciate it."), Err(e) => fehler(&e) }
        }
        "medizin_zwingen" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() || c.world.players[p].team != c.own as i32 { return fehler(""); }
            match c.medizin_zwingen(p, b["spritze"].as_bool().unwrap_or(false)) { Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        "reha" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() || c.world.players[p].team != c.own as i32 { return fehler(""); }
            match c.reha_programm(p) { Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        "bitte" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            match c.laenderspiel_bitte(p) { Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        // Batch 4 club & career
        "sitzung" => match c.b4_sitzung_antwort(b["wahl"].as_u64().unwrap_or(0) as usize) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "vorstand_bitte" => {
            let art = b["art"].as_u64().unwrap_or(0) as u8;
            let r = if art == 3 { c.b4_bitte_satelit() } else { c.vorstand_bitte(art) };
            match r { Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        "ruecktritt" => match c.b4_ruecktritt() { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "bewerben" => {
            let club = b["club"].as_u64().unwrap_or(u64::MAX) as usize;
            if club >= c.world.clubs.len() { return fehler(""); }
            let mut plan = c.plan_vorlage();
            plan.vorhaben = vec![b["vorhaben"].as_u64().unwrap_or(0).min(3) as usize];
            plan.ziel = b["ziel"].as_u64().map(|z| z as usize)
                .filter(|z| crate::bewerbung::ziele(&c.world, club).iter().any(|y| y.0 == *z))
                .or_else(|| crate::bewerbung::ziele(&c.world, club).first().map(|y| y.0));
            match c.bewerben(club, plan) { Ok(()) => ok(t("ui.b4.bewerbung_ok")), Err(e) => fehler(&e) }
        }
        "job_antwort" => ok(&c.job_antwort(b["key"].as_str().unwrap_or(""))),
        "sponsor_annehmen" => match c.sponsor_annehmen(b["i"].as_u64().unwrap_or(u64::MAX) as usize) {
            Ok(()) => ok(t("ui.pages.vertrag_unterschrieben")), Err(e) => fehler(&e) },
        "sponsor_wunsch" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            if i >= c.wi.angebote.len() { return fehler(""); }
            c.wi.angebote[i].wunsch = (b["summe"].as_i64().unwrap_or(0).clamp(-20, 60) as i32,
                b["jahre"].as_u64().unwrap_or(1).clamp(1, 5) as u32,
                b["bonus"].as_i64().unwrap_or(0).clamp(0, 120) as i32);
            ok("")
        }
        "sponsor_vorschlagen" => match c.sponsor_vorschlagen(b["i"].as_u64().unwrap_or(u64::MAX) as usize) {
            Ok((_, m)) => ok(&m), Err(e) => fehler(&e) },
        "stadion_einst" => match c.einst_setzen(b["p"].as_u64().unwrap_or(99) as usize, b["stufe"].as_u64().unwrap_or(0) as u8) {
            Ok(_) => ok(t("ui.b4.ticket.ok")), Err(e) => fehler(&e) },
        "ticket_top" => ok(&c.b4_ticket_top(b["prozent"].as_i64().unwrap_or(0) as i32)),
        "nummer_pensionieren" => match c.b4_nummer_pensionieren(b["p"].as_u64().unwrap_or(u64::MAX) as usize) {
            Ok(m) => ok(&m), Err(e) => fehler(&e) },
        // Batch 5 commands: kit rescan, youth network, partnerships, second team,
        // gallery keep, skill tree, private life, settings, rules copy
        "kit_neu" => { crate::kitstudio::neu_lesen(c.club().id); ok("Reading the kits again …") }
        "netz_stufe" => {
            let land = b["land"].as_str().unwrap_or("");
            if !c.mgr.netz.iter().any(|r| r.0 == land) { return fehler(""); }
            c.netz_stufe(land, b["stufe"].as_u64().unwrap_or(0).min(3) as u8);
            ok("")
        }
        "talent_anwerben" => {
            let key = b["key"].as_str().unwrap_or("");
            match c.talente_seite().into_iter().find(|x| x.key == key) {
                Some(x) => match c.anwerben(&x) { Ok(()) => ok("Recruitment started."), Err(e) => fehler(&e) },
                None => fehler("Talent no longer available."),
            }
        }
        "koop_verlaengern" | "koop_kuendigen" => {
            let partner = b["partner"].as_u64().unwrap_or(u64::MAX) as usize;
            let ki = c.world.koop_index(c.own, partner)
                .or_else(|| c.world.koops.iter().position(|k| k.partner == c.own && k.haupt == partner));
            match ki {
                Some(ki) if was == "koop_verlaengern" => { c.koop_verlaengern(ki); ok("Partnership extended by a season.") }
                Some(ki) => ok(&c.koop_kuendigen(ki)),
                None => fehler("Partnership not found."),
            }
        }
        "koop_antwort" => ok(&c.koop_antwort(
            b["id"].as_u64().unwrap_or(0) as u32,
            b["key"].as_str().unwrap_or(""),
            b["wert"].as_f64())),
        "koop_suche" => {
            let s = crate::farm::KoopSuche { bis: 0,
                nur_land: b["nur_land"].as_bool().unwrap_or(false),
                stufe_von: b["stufe_von"].as_u64().unwrap_or(0).min(5) as u8,
                stufe_bis: b["stufe_bis"].as_u64().unwrap_or(5).min(5) as u8,
                plaetze: b["plaetze"].as_u64().unwrap_or(3).clamp(1, 8) as u8,
                max_betrag: b["max_betrag"].as_f64().unwrap_or_else(|| (c.koop_rahmen() / 50000.0).round() * 50000.0) };
            match c.koop_suche_starten(s) { Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        "leihe_rueckruf" => match c.leihe_zurueckrufen(b["p"].as_u64().unwrap_or(u64::MAX) as usize) {
            Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "mannschaft_wechseln" => {
            c.undo_merken();
            match c.mannschaft_wechseln(b["p"].as_u64().unwrap_or(u64::MAX) as usize) {
                Ok(m) => ok(&m), Err(e) => fehler(&e) }
        }
        "galerie_behalten" => {
            let i = b["i"].as_u64().unwrap_or(u64::MAX) as usize;
            match c.ingame_bilder.get_mut(i) {
                Some(bild) => { bild.behalten = !bild.behalten;
                    ok(if bild.behalten { "Kept. It no longer counts towards the picture limit." } else { "No longer kept." }) }
                None => fehler("Picture not found."),
            }
        }
        "mst_kaufen" => {
            c.manager_an();
            let id = b["id"].as_str().unwrap_or("");
            match crate::skilltree::m_knoten().into_iter().find(|k| k.id == id) {
                Some(k) => match c.m_kaufen(&k) { Ok(m) => ok(&m), Err(e) => fehler(&e) },
                None => fehler(""),
            }
        }
        "privat_setzen" => {
            let wert = b["wert"].as_u64().unwrap_or(0);
            match b["feld"].as_str().unwrap_or("") {
                "lebensstil" if (1..=5).contains(&wert) => c.privat.lebensstil = wert as u8,
                "auto" if wert <= 3 => c.privat.auto = wert as u8,
                "flug" if wert <= 2 => c.privat.flug = wert as u8,
                "motorrad" => c.privat.motorrad = wert > 0,
                "personal0" | "personal1" | "personal2" => {
                    let k = b["feld"].as_str().unwrap().as_bytes()[8] - b'0';
                    c.privat.personal[k as usize] = wert > 0;
                }
                _ => return fehler(""),
            }
            ok("")
        }
        "privat_wohnung" => match c.wohnung_waehlen(
            b["stufe"].as_u64().unwrap_or(1).clamp(1, 3) as u8,
            b["kaufen"].as_bool().unwrap_or(false)) {
            Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "privat_termin" => {
            let art = b["art"].as_str().unwrap_or("");
            if !crate::privat::ARTEN.contains(&art) { return fehler(""); }
            c.termin_anlegen(art, b["wochentag"].as_u64().unwrap_or(0).min(6) as u8, 13);
            ok("Weekly appointment set.")
        }
        "privat_termin_absagen" => { c.termin_absagen(b["i"].as_u64().unwrap_or(u64::MAX) as usize); ok("Next appointment cancelled.") }
        "sprachkurs" => match c.sprachkurs() { Ok(m) => ok(&m), Err(e) => fehler(&e) },
        "einstellung" => {
            let wert = b["wert"].as_i64().unwrap_or(0);
            let an = wert > 0;
            match b["feld"].as_str().unwrap_or("") {
                "autosave" if (0..=2).contains(&wert) => c.autosave = wert as u8,
                "thema_wettbewerb" => c.thema_wettbewerb = an,
                "akzent_wappen" => c.akzent_wappen = an,
                "ki_transfers" if (0..=2).contains(&wert) => c.ki_transfers = wert as u8,
                "verhandlungstempo" if (0..=2).contains(&wert) => c.verhandlungstempo = wert as u8,
                "kaderregeln" => c.kaderregeln_setzen(an),
                "co_lineup" => c.co_lineup = an,
                "co_training" => c.co_training = an,
                "co_press" => c.co_press = an,
                "fl27_erlaubt" => { c.fl27_erlaubt = an; if an { c.fl27_bestaetigt = true; } }
                "db_live" => c.db_live = an,
                "direktstart" => c.direktstart = an,
                "fl27_auto_ende" => c.fl27_auto_ende = an,
                "drama" if (0..=2).contains(&wert) => c.drama = wert as u8,
                "tempo" if (0..=3).contains(&wert) => c.tempo = wert as u8,
                "sprache" => {
                    let code = b["code"].as_str().unwrap_or("en");
                    let s = crate::inhalt::sprache_aus(code);
                    crate::inhalt::sprache_setzen(s);
                    let _ = std::fs::write(crate::pages::sprache_file(), s.code());
                    c.world.pokale_benennen();
                }
                "preset" if (0..crate::schalter::PRESETS.len() as i64).contains(&wert) => { c.preset_anwenden(wert as usize); }
                "schalter" => {
                    let id = b["id"].as_str().unwrap_or("");
                    match crate::schalter::alle().find(|s| s.id == id) {
                        Some(s) => c.schalter_setzen(s, an),
                        None => return fehler(""),
                    }
                }
                "paket" => {
                    let id = b["id"].as_str().unwrap_or("");
                    if !crate::pakete::installiert().iter().any(|p| p.id == id) { return fehler(""); }
                    crate::pakete::setzen(id, an);
                }
                _ => return fehler(""),
            }
            ok("Saved. Some changes apply from the next start.")
        }
        "regeln_kopie" => {
            let name = b["name"].as_str().unwrap_or("");
            if !crate::regeln::dateien().iter().any(|(n, eigen)| n == name && !eigen) { return fehler(""); }
            match crate::regeln::kopie_anlegen(name) {
                Ok(_) => ok("Editable copy created. It applies from the next start."),
                Err(e) => fehler(&e) }
        }
        _ => fehler(t("ui.handy.nur_pc")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
#[test]
    fn ui_v4_stil_standards_vorlagen() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        // Style: five presets, choosing one really sets the Taktik9 sliders
        let g = seite(&mut c, "gaya", 0);
        assert_eq!(g["seite"]["presets"].as_array().unwrap().len(), 5, "{g}");
        assert_eq!(befehl(&mut c, &json!({"befehl": "gaya", "key": "pressing"}))["ok"], true);
        let soll = crate::taktik9::Taktik9::aus_idee(0);
        assert_eq!(c.t9.regler, soll.regler);
        assert_eq!(c.t9.mentalitaet, soll.mentalitaet);
        let g = seite(&mut c, "gaya", 0);
        let aktiv: Vec<&Value> = g["seite"]["presets"].as_array().unwrap().iter().filter(|x| x["aktiv"] == true).collect();
        assert_eq!(aktiv.len(), 1);
        assert_eq!(aktiv[0]["key"], "pressing");
        assert_eq!(aktiv[0]["exakt"], true);
        assert_eq!(befehl(&mut c, &json!({"befehl": "gaya", "key": "gibtsnicht"}))["ok"], false);
        // Instruction: all nine sliders, four switches, and every field is settable
        let ins = seite(&mut c, "instruksi", 0);
        assert_eq!(ins["seite"]["regler"].as_array().unwrap().len(), 9, "{ins}");
        assert_eq!(ins["seite"]["schalter"].as_array().unwrap().len(), 4);
        for (feld, wert) in [("passweg", 5), ("risiko", 1), ("gegenpressing", 1), ("flanken", 5), ("nach_gewinn", 1), ("ordnen", 0)] {
            assert_eq!(befehl(&mut c, &json!({"befehl": "taktik_wert", "feld": feld, "wert": wert}))["ok"], true, "{feld}");
        }
        assert_eq!(c.t9.r("passweg"), 5);
        assert!(c.t9.schalter[0] && c.t9.nach_gewinn == 1);
        // Set pieces: taker choice lands in the engine state, routines too
        let sp = seite(&mut c, "setpiece", 0);
        assert_eq!(sp["seite"]["schuetzen"].as_array().unwrap().len(), 4, "{sp}");
        let p = c.xi[9];
        assert_eq!(befehl(&mut c, &json!({"befehl": "schuetze", "art": 0, "p": p}))["ok"], true);
        assert_eq!(c.std.elfer, Some(c.world.players[p].id));
        assert_eq!(c.schuetze(0), Some(p));
        assert_eq!(befehl(&mut c, &json!({"befehl": "schuetze", "art": 0}))["ok"], true);
        assert_eq!(c.std.elfer, None);
        assert_eq!(befehl(&mut c, &json!({"befehl": "routine", "was": "ecke", "wert": 2}))["ok"], true);
        assert_eq!(c.std.routinen, [2, 0]);
        assert_eq!(befehl(&mut c, &json!({"befehl": "routine", "was": "ecke", "wert": 9}))["ok"], false);
        // Templates: save, change formation, load brings it back; delete removes it
        assert_eq!(befehl(&mut c, &json!({"befehl": "vorlage_speichern"}))["ok"], true);
        let f = c.formation;
        c.formation_wechseln((f + 1) % FORMATIONS.len(), 0.0);
        assert_eq!(befehl(&mut c, &json!({"befehl": "vorlage_laden", "i": 0}))["ok"], true);
        assert_eq!(c.formation, f);
        assert_eq!(befehl(&mut c, &json!({"befehl": "vorlage_loeschen", "i": 0}))["ok"], true);
        assert!(c.std.vorlagen.is_empty());
        assert_eq!(befehl(&mut c, &json!({"befehl": "vorlage_laden", "i": 0}))["ok"], false);
        // Social Media: real feed, profiles, post/like/follow/reply through commands
        let so = seite(&mut c, "sosial", 0);
        assert!(so["seite"]["feed"].as_array().is_some_and(|f| !f.is_empty()), "{so}");
        assert!(so["seite"]["ich"]["follower"].is_string() && so["seite"]["verein"]["follower"].is_string());
        assert_eq!(so["seite"]["toene"].as_array().unwrap().len(), 4);
        assert_eq!(befehl(&mut c, &json!({"befehl": "x_eigen", "key": "rally_fans"}))["ok"], true);
        let eigen_id = c.social.beitraege.iter().find(|b| b.autor == "ich").unwrap().id;
        assert_eq!(befehl(&mut c, &json!({"befehl": "sozial_like", "id": eigen_id}))["ok"], true);
        assert!(c.social.beitraege.iter().find(|b| b.id == eigen_id).unwrap().gemocht);
        assert_eq!(befehl(&mut c, &json!({"befehl": "sozial_folgen", "konto": "fans"}))["ok"], true);
        assert!(c.social_folgt("fans"));
        // free replies are gone: X answers are choices, Ignore last
        assert_eq!(befehl(&mut c, &json!({"befehl": "sozial_antwort", "id": eigen_id, "text": "Together!"}))["ok"], false);
        let fremd = c.social.beitraege.iter().find(|b| b.autor != "ich").unwrap().id;
        assert_eq!(c.x_optionen(fremd).last().map(|o| o.0.as_str()), Some("ignore"));
        assert_eq!(befehl(&mut c, &json!({"befehl": "x_wahl", "id": fremd, "key": "ignore"}))["ok"], true);
        // stage 3: an incident rides on its post and is answered by command;
        // a made-up upload name is refused
        let p0 = c.squad()[0];
        let ev = c.social_klage_ausloesen(p0).expect("complaint");
        let so = seite(&mut c, "sosial", 0);
        assert!(so["seite"]["feed"].as_array().unwrap().iter().any(|b| b["ereignis"]["id"] == ev
            && b["ereignis"]["optionen"].as_array().is_some_and(|o| o.len() == 3)), "{so}");
        assert_eq!(befehl(&mut c, &json!({"befehl": "sozial_ereignis", "id": ev, "wahl": "privat"}))["ok"], true);
        assert_eq!(befehl(&mut c, &json!({"befehl": "sozial_ereignis", "id": ev, "wahl": "privat"}))["ok"], false);
        assert_eq!(befehl(&mut c, &json!({"befehl": "sozial_post", "text": "x", "ton": "dank", "foto_upload": "social_uploads/../geheim.jpg"}))["ok"], false);
        assert_eq!(befehl(&mut c, &json!({"befehl": "sozial_post", "text": "x", "ton": "dank", "foto_upload": "social_uploads/gibtsnicht.jpg"}))["ok"], false);
    }
    #[test]
    fn stufe_zwei_scouting() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let s = seite(&mut c, "scouting", 0);
        assert_eq!(s["seite"]["gruppen"].as_array().unwrap().len(), 9);
        let r = befehl(&mut c, &json!({"befehl": "auftrag", "gruppe": "av"}));
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(seite(&mut c, "scouting", 0)["seite"]["auftraege"].as_array().unwrap().len(), 1);
        assert!(seite(&mut c, "verhandlungen", 0)["seite"]["liste"].is_array());
    }
    #[test]
    fn phase_eins_seiten() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let kal = seite(&mut c, "kalender", 0);
        assert!(kal["seite"]["liste"].as_array().is_some_and(|l| !l.is_empty()), "{kal}");
        assert!(seite(&mut c, "medizin", 0)["seite"]["liste"].is_array());
        let fin = seite(&mut c, "finanzen", 0);
        assert!(fin["seite"]["kasse"].is_string() && fin["seite"]["spieler"].as_u64().unwrap_or(0) > 0, "{fin}");
        let aka = seite(&mut c, "akademie", 0);
        assert!(aka["seite"]["u17"].is_array() && aka["seite"]["u19"].is_array(), "{aka}");
        let p = c.squad()[0];
        let prof = seite(&mut c, &format!("spieler:{p}"), 0);
        assert_eq!(prof["seite"]["name"], c.world.players[p].name, "{prof}");
        assert_eq!(seite(&mut c, "spieler:999999", 0)["seite"]["nur_pc"], true);
        assert_eq!(seite(&mut c, "spieler:abc", 0)["seite"]["nur_pc"], true);
        let st = seite(&mut c, "spieltag", 0);
        assert!(st["seite"]["spiel"]["gegner"].is_string(), "{st}");
        assert_eq!(st["seite"]["erlaubt"], false);
        assert_eq!(befehl(&mut c, &json!({"befehl": "fl27_erlauben"}))["ok"], true);
        assert!(c.fl27_erlaubt && c.fl27_bestaetigt);
        let tak = seite(&mut c, "taktik", 0);
        assert!(tak["seite"]["elf"][0]["x"].is_number() && tak["seite"]["anweisungen"].as_array().is_some_and(|a| a.len() == 4), "{tak}");
        assert_eq!(befehl(&mut c, &json!({"befehl": "taktik_wert", "feld": "mentalitaet", "wert": 7}))["ok"], true);
        assert_eq!(c.tactic.haltung, 2);
        assert_eq!(befehl(&mut c, &json!({"befehl": "taktik_wert", "feld": "linie", "wert": 5}))["ok"], true);
        assert!(c.tactic.linie >= 9, "{}", c.tactic.linie);
        assert_eq!(befehl(&mut c, &json!({"befehl": "taktik_wert", "feld": "linie", "wert": 9}))["ok"], false);
        let ff = seite(&mut c, "ffp", 0);
        assert!(ff["seite"]["quote"].is_number() && ff["seite"]["jahre"].is_array() && ff["seite"]["ki"].is_array(), "{ff}");
        let pr = befehl(&mut c, &json!({"befehl": "ffp_prognose", "fee": 10e6, "gehalt": 2e6, "jahre": 4}));
        assert_eq!(pr["ok"], true, "{pr}");
        assert!(pr["prognose"]["quote_nachher"].as_f64().unwrap() > pr["prognose"]["quote_vorher"].as_f64().unwrap());
        let prof = seite(&mut c, &format!("spieler:{p}"), 0);
        assert!(prof["seite"]["ffp"]["buchwert"].is_string(), "{prof}");
    }
    #[test]
    fn batch_zwei_seiten_und_befehle() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        // squad registration page + quota on squad/market
        let reg = seite(&mut c, "registrierung", 0);
        assert!(reg["seite"]["drin"].is_array() && reg["seite"]["quota"].is_object(), "{reg}");
        assert!(seite(&mut c, "kader", 0)["seite"]["quota"].is_object());
        let markt = seite(&mut c, "markt", 0);
        assert!(markt["seite"]["ticker"].is_array() && markt["seite"]["quota"].is_object(), "{markt}");
        // player search with filters
        let su = seite(&mut c, "suche:alle,24,0,0,0", 0);
        assert!(su["seite"]["liste"].as_array().is_some_and(|l| l.iter().all(|x| x["alter"].as_u64().unwrap() <= 24)), "{su}");
        // staff page + delegation toggle really flips the flag
        let per = seite(&mut c, "personal", 0);
        assert!(per["seite"]["stab"].as_array().is_some_and(|l| !l.is_empty()), "{per}");
        assert_eq!(per["seite"]["delegiert"].as_array().unwrap().len(), 7);
        assert_eq!(befehl(&mut c, &json!({"befehl": "delegieren", "art": 5, "an": true}))["ok"], true);
        assert!(c.co_training);
        // training edit: day type + a fitting session, individual programme limits
        assert_eq!(befehl(&mut c, &json!({"befehl": "training_typ", "tag": 0, "typ": 0}))["ok"], true);
        let einheit = crate::trainingsplan::katalog()[0];
        assert_eq!(befehl(&mut c, &json!({"befehl": "training_zelle", "tag": 0, "slot": 0, "einheit": einheit, "stufe": 2}))["ok"], true);
        assert!(!c.co_training, "editing takes training back from the assistant");
        let p = c.squad()[0];
        assert_eq!(befehl(&mut c, &json!({"befehl": "programm", "p": p, "programm": 1}))["ok"], true);
        assert_eq!(c.world.players[p].program, 1);
        // scouting assignment with criteria + cancel
        let r = befehl(&mut c, &json!({"befehl": "auftrag", "gruppe": "st", "alter_min": 18, "alter_max": 23, "weite": 2, "tage": 21}));
        assert_eq!(r["ok"], true, "{r}");
        let a = &c.auftraege[0];
        assert_eq!((a.alter_min, a.alter_max, a.weite), (18, 23, 2));
        let id = a.id;
        assert_eq!(befehl(&mut c, &json!({"befehl": "auftrag_abbrechen", "id": id}))["ok"], true);
        assert!(c.auftraege[0].fertig);
        // academy promotion
        if let Some(y) = c.youth_squad(19).first().copied().or_else(|| c.youth_squad(17).first().copied()) {
            assert_eq!(befehl(&mut c, &json!({"befehl": "akademie_befoerdern", "p": y}))["ok"], true);
            assert_eq!(c.world.players[y].youth, 0);
        }
        // negotiation from the phone: open renewal talks for an own player, send a wage offer
        let eigen = *c.squad().iter().find(|&&x| c.world.players[x].youth == 0).unwrap();
        let r = befehl(&mut c, &json!({"befehl": "neg_start", "p": eigen}));
        assert_eq!(r["ok"], true, "{r}");
        let vh = seite(&mut c, "verhandlungen", 0);
        let n = &vh["seite"]["liste"][0];
        assert_eq!(n["art"], "renewal", "{vh}");
        assert!(n["prognose"]["quote_nachher"].is_number(), "{n}");
        let lohn = c.world.players[eigen].wage;
        let r = befehl(&mut c, &json!({"befehl": "neg_angebot", "i": 0, "betrag": lohn * 1.5, "jahre": 3, "kl_ausstieg": 1}));
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(c.negs[0].kl.ausstieg, 1);
    }
    #[test]
    fn batch_drei_seiten_und_befehle() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.news_eigen("Test headline", "Something happened at the club.");
        let med = seite(&mut c, "medien", 0);
        assert!(med["seite"]["artikel"].is_array() && med["seite"]["geruechte"].is_array() && med["seite"]["sagen"].is_array(), "{med}");
        assert!(seite(&mut c, "zeitung", 0)["seite"]["artikel"].is_array());
        let kab = seite(&mut c, "kabine", 0);
        assert!(kab["seite"]["spieler"].as_array().is_some_and(|l| !l.is_empty()) && kab["seite"]["gruppen"].is_array(), "{kab}");
        let p = c.squad()[0];
        assert_eq!(befehl(&mut c, &json!({"befehl": "kapitaen", "p": p}))["ok"], true);
        assert_eq!(c.kapitaen(), Some(p));
        assert_eq!(befehl(&mut c, &json!({"befehl": "versprechen", "p": p, "art": "spielzeit"}))["ok"], true);
        assert_eq!(befehl(&mut c, &json!({"befehl": "versprechen", "p": p, "art": "spielzeit"}))["ok"], false, "one open promise of a kind");
        assert!(seite(&mut c, "kabine", 0)["seite"]["versprechen"].as_array().is_some_and(|l| l.len() == 1));
        let fans = seite(&mut c, "fans", 0);
        assert!(fans["seite"]["aktionen"].as_array().is_some_and(|l| !l.is_empty()) && fans["seite"]["rivalen"].is_array(), "{fans}");
        let aw = seite(&mut c, "awards", 0);
        assert_eq!(aw["seite"]["rennen"].as_array().unwrap().len(), 4, "{aw}");
        assert!(seite(&mut c, "national", 0)["seite"]["berufen"].is_array());
        // medical risk: injured player carries a figure and can be forced back
        let q = c.squad()[1];
        c.world.players[q].inj = 18;
        c.world.players[q].ent.inj_gesamt = 25;
        let medz = seite(&mut c, "medizin", 0);
        assert!(medz["seite"]["liste"].as_array().is_some_and(|l| l.iter().any(|x| x["p"] == q && x["risiko"].is_number())), "{medz}");
        assert!(medz["seite"]["last"].is_array());
        assert_eq!(befehl(&mut c, &json!({"befehl": "medizin_zwingen", "p": q, "spritze": false}))["ok"], true);
        assert_eq!(c.world.players[q].inj, 0);
        // press conference from the phone, answered through the existing card
        assert_eq!(befehl(&mut c, &json!({"befehl": "presse_start"}))["ok"], true);
        assert!(c.press.is_some());
        assert_eq!(befehl(&mut c, &json!({"befehl": "presse", "wahl": 0}))["ok"], true);
        // team talk on a match day with reactions
        while c.today_match().is_none() { c.end_day().unwrap(); }
        c.auto_lineup();
        let st = seite(&mut c, "spieltag", 0);
        assert_eq!(st["seite"]["ansprache_offen"], true, "{st}");
        let r = befehl(&mut c, &json!({"befehl": "pep_vor", "ziel": 0, "ton": 2, "fokus": 1}));
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(r["reaktionen"].as_array().unwrap().len(), c.xi.len());
        let r = befehl(&mut c, &json!({"befehl": "pep_halbzeit", "gf": 0, "ga": 1, "ton": "hart"}));
        assert_eq!(r["ok"], true, "{r}");
    }
    #[test]
    fn batch_vier_seiten_und_befehle() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.wirtschaft_an();
        for seite_name in ["vorstand", "sponsoren", "stadion", "analyse", "geschichte", "manager"] {
            let s = seite(&mut c, seite_name, 0);
            assert!(s["seite"].is_object() && s["seite"]["nur_pc"].is_null(), "{seite_name}: {s}");
        }
        let g = seite(&mut c, "geschichte", 0);
        assert!(g["seite"]["fuenf"].as_array().is_some_and(|f| !f.is_empty()));
        assert!(g["seite"]["doku_jetzt"]["kapitel"].as_array().unwrap().len() >= 5, "chapters + remembered moments");
        c.v4.sitzung_offen = true;
        assert_eq!(befehl(&mut c, &json!({"befehl": "sitzung", "wahl": 1}))["ok"], true);
        assert_eq!(befehl(&mut c, &json!({"befehl": "ticket_top", "prozent": 25}))["ok"], true);
        assert_eq!(c.v4.ticket_top, 25);
        assert_eq!(befehl(&mut c, &json!({"befehl": "stadion_einst", "p": 0, "stufe": 1}))["ok"], true);
        assert_eq!(befehl(&mut c, &json!({"befehl": "vorstand_bitte", "art": 3}))["ok"], true);
        if let Some(sp) = c.wi.angebote.first().cloned() {
            let _ = sp;
            assert_eq!(befehl(&mut c, &json!({"befehl": "sponsor_wunsch", "i": 0, "summe": 10, "jahre": 3, "bonus": 20}))["ok"], true);
        }
        assert_eq!(befehl(&mut c, &json!({"befehl": "ruecktritt"}))["ok"], true);
        assert!(c.fired);
    }

    #[test]
    fn batch_fuenf_alle_seiten() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        // every former "Soon" page answers with real data, none with nur_pc
        for name in ["zusagen", "kit", "planung", "jugendnetz", "partner", "zweite", "galerie",
            "ranglisten", "vstat", "koeffizienten", "vereinswelt", "nt_wettbewerbe",
            "u21wettbewerbe", "skilltree", "privat", "tagebuch", "einstellungen", "handbuch",
            "regeln", "prodetails", "portal"] {
            let s = seite(&mut c, name, 0);
            assert!(s["seite"].is_object() && s["seite"]["nur_pc"].is_null(), "{name}: {s}");
            assert_eq!(s["kopf"]["ui"], UI_VERSION, "{name}");
        }
        // parameterised pages
        assert!(seite(&mut c, "ranglisten:0", 0)["seite"]["tore"].is_array());
        assert!(seite(&mut c, "vstat:0,1", 0)["seite"]["zeilen"].is_array());
        assert!(seite(&mut c, "nt:wm", 0)["seite"]["liste"].is_array());
        assert!(seite(&mut c, "u21w:u21_em", 0)["seite"]["feld"].is_array());
        assert!(seite(&mut c, "handbuch:transfers", 0)["seite"]["abschnitte"].is_array());
        // commands really change state
        assert_eq!(befehl(&mut c, &json!({"befehl": "einstellung", "feld": "autosave", "wert": 1}))["ok"], true);
        assert_eq!(c.autosave, 1);
        assert_eq!(befehl(&mut c, &json!({"befehl": "einstellung", "feld": "autosave", "wert": 9}))["ok"], false);
        assert_eq!(befehl(&mut c, &json!({"befehl": "einstellung", "feld": "kaderregeln", "wert": 0}))["ok"], true);
        assert!(!c.kaderregeln);
        c.privat.an = true;
        assert_eq!(befehl(&mut c, &json!({"befehl": "privat_setzen", "feld": "lebensstil", "wert": 4}))["ok"], true);
        assert_eq!(c.privat.lebensstil, 4);
        assert_eq!(befehl(&mut c, &json!({"befehl": "privat_setzen", "feld": "lebensstil", "wert": 9}))["ok"], false);
        if let Some(land) = c.mgr.netz.first().map(|r| r.0.clone()) {
            assert_eq!(befehl(&mut c, &json!({"befehl": "netz_stufe", "land": land, "stufe": 2}))["ok"], true);
            assert_eq!(c.mgr.netz.iter().find(|r| r.0 == land).unwrap().2, 2);
        }
        assert_eq!(befehl(&mut c, &json!({"befehl": "galerie_behalten", "i": 99999}))["ok"], false);
        assert_eq!(befehl(&mut c, &json!({"befehl": "mst_kaufen", "id": "gibt.es.nicht"}))["ok"], false);
        assert_eq!(befehl(&mut c, &json!({"befehl": "regeln_kopie", "name": "gibt_es_nicht"}))["ok"], false);
        // media parity with the laptop (presse.rs): press card carries journalist,
        // needles and a tone per answer; article cards carry outlet house colours
        assert_eq!(befehl(&mut c, &json!({"befehl": "presse_start"}))["ok"], true);
        let kopf = seite(&mut c, "medien", 0);
        assert!(kopf["kopf"]["presse"]["journalist"].is_string(), "{kopf}");
        assert_eq!(kopf["kopf"]["presse"]["zeiger"].as_array().unwrap().len(), 4);
        assert!(kopf["kopf"]["presse"]["antworten"][0]["ton"].is_string());
        if let Some(a) = kopf["seite"]["artikel"].as_array().and_then(|v| v.first()) {
            assert!(a["farben"]["grund"].is_string() && a["layout"].is_string(), "{a}");
        }
        assert!(seite(&mut c, "zeitung", 0)["seite"]["kopf"].is_string());
    }
    #[test]
    fn paritas_batch_c() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        // inbox phone: stufe/frist/delegation per message, like the desktop
        let p = c.squad()[0];
        c.msg(2, "Club", "Decide this", "body", Action::Wahl {
            art: "test".into(), bezug: vec![p],
            optionen: vec![("ja".into(), "Yes".into()), ("nein".into(), "No".into())] });
        let post = seite(&mut c, "post", 0);
        let m = post["seite"]["liste"].as_array().unwrap().iter()
            .find(|m| m["titel"] == "Decide this").expect("message").clone();
        assert!(m["stufe"].is_number() && m["stufe_wort"].is_string(), "{m}");
        assert_eq!(m["delegierbar"], true, "{m}");
        assert_eq!(befehl(&mut c, &json!({"befehl": "post_delegieren", "id": m["id"]}))["ok"], true);
        assert!(c.inbox.iter().find(|x| x.title == "Decide this").unwrap().done, "assistant answered it");
        // half-time advice + talk on the phone, once per matchday
        let st = seite(&mut c, "spieltag", 0);
        if st["seite"]["spiel"].is_object() {
            assert!(st["seite"]["halbzeit"]["optionen"].as_array().is_some_and(|o| o.len() == 5), "{st}");
        }
        assert_eq!(befehl(&mut c, &json!({"befehl": "halbzeit_antwort", "gf": 0, "ga": 1, "key": "bestimmt"}))["ok"], true);
        let zweit = befehl(&mut c, &json!({"befehl": "halbzeit_antwort", "gf": 0, "ga": 1, "key": "hart"}));
        assert!(zweit["meldung"].as_str().unwrap_or("").contains("already") || zweit["meldung"].as_str().unwrap_or("").contains("schon"), "{zweit}");
        // academy + internationals carry the deeper decision data
        let aka = seite(&mut c, "akademie", 0);
        assert!(aka["seite"]["mentoren"].is_array() && aka["seite"]["vorschlaege_offen"].is_number(), "{aka}");
        assert_eq!(befehl(&mut c, &json!({"befehl": "mentor_vorschlaege"}))["ok"], true);
        let nat = seite(&mut c, "national", 0);
        assert!(nat["seite"]["berufen"].is_array());
        if let Some(b) = nat["seite"]["berufen"].as_array().and_then(|v| v.first()) {
            assert!(b["philosophie"].is_string() && b["form"].is_number(), "{b}");
        }
        // rumour mill: one source, public confidence only
        let med = seite(&mut c, "medien", 0);
        for g in med["seite"]["geruechte"].as_array().unwrap() {
            assert!(g["p"].is_number() && g["vertrauen"].as_u64().is_some_and(|v| (1..=5).contains(&v)), "{g}");
        }
        // documentary chapters on the phone, current + archive
        let g = seite(&mut c, "geschichte", 0);
        assert!(g["seite"]["doku_jetzt"]["kapitel"].as_array().is_some_and(|k| k.len() >= 5));
        assert!(g["seite"]["dokus"].is_array());
    }
}
