//! Batch 5: the last phone pages, so every entry of the laptop menu opens a real
//! page on the phone (no "Soon" left). Compact views over the same engine data the
//! desktop pages use; actions go through the same validated Career functions.
use super::{farbe, t};
use crate::game::Career;
use crate::world::{money, pos_de};
use serde_json::{json, Value};

fn spieler(c: &Career, p: usize) -> Value {
    let pl = &c.world.players[p];
    json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age,
        "staerke": crate::wertung::anzeige(pl).round(), "potenzial": crate::wertung::potenzial(pl).round(),
        "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").to_string() },
        "wert": money(pl.value), "gehalt": money(pl.wage),
        "vertrag": crate::date::START_YEAR as u32 + pl.contract_end + 1,
        "spiele": pl.apps, "tore": pl.goals})
}

/// Office > My promises: every promise still open or decided, with its state.
pub fn zusagen(c: &Career) -> Value {
    use crate::zusagen::Lage;
    let liste: Vec<Value> = c.zusagen().iter().map(|z| json!({
        "wem": z.wem, "p": z.pid, "was": z.was, "frist": z.frist_text,
        "tage": z.frist.map(|f| f as i64 - c.abs() as i64),
        "lage": match z.lage { Lage::Offen => "open", Lage::Gut => "on track", Lage::Neutral => "open",
            Lage::Gehalten => "kept", Lage::Gebrochen => "broken" },
        "stand": z.stand, "folge": z.folge })).collect();
    let offen = liste.iter().filter(|z| z["lage"] == "open" || z["lage"] == "on track").count();
    json!({"liste": liste, "offen": offen})
}

/// Squad > Kit: the club's kits from the FL27 kitserver (read-only info + rescan;
/// the 3D editor stays on the laptop, it cannot be reached from the phone).
pub fn kit(c: &Career) -> Value {
    let cl = c.club();
    let scan = crate::kitstudio::scan_bereit(cl.id);
    let trikots: Vec<Value> = crate::trikots::von_team(cl.id).iter().map(|k| json!({
        "name": k.name, "farben": k.farben.iter().map(|f| farbe(*f)).collect::<Vec<_>>() })).collect();
    json!({
        "verein": cl.name, "vid": cl.id,
        "saison": crate::kitstudio::saison_kurz(crate::date::START_YEAR + c.world.season as i32),
        "marke": crate::kitstudio::marke_von(cl.id),
        "liest": scan.is_none(),
        "quelle": scan.as_ref().map(|s| s.quelle),
        "ordner": scan.as_ref().map(|s| s.rel.clone()),
        "hauptkits": scan.as_ref().map(|s| s.hauptkits().iter().map(|(h, n)| json!({
            "haupt": h, "name": crate::kitstudio::bezeichnung(h), "kombinationen": n })).collect::<Vec<_>>()).unwrap_or_default(),
        "meldungen": scan.as_ref().map(|s| s.meldungen.iter().map(|(a, m)| json!({"art": a, "text": m})).collect::<Vec<_>>()).unwrap_or_default(),
        "trikots": trikots,
        "sponsoren": crate::kitstudio::sponsoren_lage(c),
    })
}

/// Squad > Planning > Squad planning: depth per position group now, the contract
/// timeline, and next season's ins and outs from the engine's own plan.
pub fn planung(c: &Career) -> Value {
    let sq: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].youth == 0).collect();
    let gruppen: Vec<Value> = crate::kaderplan::GRUPPEN.iter().map(|gr| {
        let mut leute: Vec<usize> = sq.iter().copied()
            .filter(|&p| crate::scoutbericht::gruppe(&c.world.players[p].pos) == *gr).collect();
        leute.sort_by(|&a, &b| crate::wertung::beste_zuerst(&c.world.players[a], &c.world.players[b]));
        json!({"gruppe": gr, "name": t(&format!("ui.auftrag.gruppe.{gr}")), "ampel": c.kaderluecke(gr),
            "leute": leute.iter().map(|&p| spieler(c, p)).collect::<Vec<_>>()})
    }).collect();
    let saison = c.world.season;
    let alle = &c.world.clubs[c.own].squad;
    let filter = |f: &dyn Fn(&crate::world::Player) -> bool| -> Vec<Value> {
        alle.iter().copied().filter(|&p| f(&c.world.players[p])).map(|p| spieler(c, p)).collect()
    };
    let plan = c.kaderplan();
    let paar = |v: &[(usize, String)]| v.iter().map(|(p, warum)| {
        let mut z = spieler(c, *p); z["warum"] = json!(warum); z }).collect::<Vec<_>>();
    json!({
        "gruppen": gruppen,
        "laeuft_aus": filter(&|pl| pl.youth == 0 && pl.contract_end <= saison),
        "naechstes_jahr": filter(&|pl| pl.youth == 0 && pl.contract_end == saison + 1),
        "aeltere": filter(&|pl| pl.youth == 0 && pl.age >= 31),
        "talente": filter(&|pl| pl.age <= 21 && pl.pot >= pl.ovr + 8.0),
        "gehaelter": money(c.gehaelter()), "gehalt_frei": money(c.gehalt_frei()),
        "budget": money(c.transfer_budget),
        "plan": {"geht": paar(&plan.geht), "kommt": paar(&plan.kommt), "offen": paar(&plan.offen),
            "kader": [plan.kader.0, plan.kader.1],
            "alter": [(plan.alter.0 * 10.0).round() / 10.0, (plan.alter.1 * 10.0).round() / 10.0],
            "lohn": [money(plan.lohn.0), money(plan.lohn.1)],
            "lohn_grenze": money(c.gehalt_grenze()),
            "lohn_zu_hoch": plan.lohn.1 > c.gehalt_grenze()},
    })
}

/// Youth > Youth network: scouting countries with investment levels and the
/// talents they surface, recruitable from the phone.
pub fn jugendnetz(c: &mut Career) -> Value {
    c.netz_an();
    c.talente_gesehen();
    let kosten = Career::netz_stufenkosten();
    let mut laender: Vec<(String, f32, u8)> = c.mgr.netz.clone();
    laender.sort_by(|a, b| b.1.total_cmp(&a.1));
    let laender: Vec<Value> = laender.iter().map(|(land, staerke, stufe)| json!({
        "land": land, "name": crate::nationen::anzeige(land), "staerke": staerke.round(), "stufe": stufe,
        "kosten": kosten.iter().map(|k| money(*k)).collect::<Vec<_>>() })).collect();
    let talente: Vec<Value> = c.talente_seite().iter().map(|x| {
        let (fee, lohn, jahre) = Career::talent_kosten(x);
        json!({"key": x.key, "name": x.name, "land": crate::nationen::anzeige(&x.land), "alter": x.alter,
            "pos": pos_de(&x.pos), "stufe": crate::jugend::stufe_wort(x.ovr + 20.0),
            "potenzial": crate::jugend::stufe_wort(x.pot),
            "fee": money(fee), "gehalt": money(lohn), "jahre": jahre,
            "laeuft": c.mgr.anwerbung.iter().any(|a| a.0 == x.key) })
    }).collect();
    json!({
        "laender": laender, "talente": talente,
        "kosten_monat": money(c.netz_kosten()), "kasse": money(c.club().balance),
        "investiert": c.mgr.netz.iter().filter(|r| r.2 > 0).count(),
        "naechste_talente_tage": c.talente_tage(),
        "frist": c.abwerbe_frist(),
        "weggeholt": c.mgr.weggeholt.iter().rev().take(8).map(|(x, club, _)| json!({
            "name": x.name, "verein": c.world.clubs.get(*club).map(|v| v.name.clone()).unwrap_or_default() })).collect::<Vec<_>>(),
    })
}

/// Youth > B team & partners > Partnerships: farm-team deals, loans there and
/// back, open applications and the partner search.
pub fn partner(c: &Career) -> Value {
    let karte = |ki: usize| {
        let k = &c.world.koops[ki];
        let partner = if k.haupt == c.own { k.partner } else { k.haupt };
        let cl = &c.world.clubs[partner];
        let leihen = if k.haupt == c.own { c.leihen_bei(partner) } else { c.leihen_von(partner) };
        json!({"partner": partner, "verein": cl.name, "vid": cl.id,
            "liga": c.world.leagues[cl.league].anzeige(),
            "staerke": crate::wertung::verein(&c.world, partner).round(),
            "bis": crate::date::season_label(k.bis), "betrag": money(k.betrag),
            "plaetze": k.plaetze, "min_leihen": k.min_leihen, "bleiben": k.bleiben,
            "verstoesse": k.verstoesse, "eigen": k.haupt == c.own,
            "leihen": leihen.iter().map(|&p| { let mut z = spieler(c, p);
                z["grund"] = json!(c.world.players[p].leihe.as_ref().map(|l| l.grund.clone()).unwrap_or_default()); z }).collect::<Vec<_>>()})
    };
    let eigene: Vec<Value> = c.world.koops.iter().enumerate()
        .filter(|(_, k)| k.haupt == c.own).map(|(ki, _)| karte(ki)).collect();
    json!({
        "partner": eigene,
        "oben": c.koop_oben().map(karte),
        "rahmen": money(c.koop_rahmen()),
        "max": crate::regeln::f("farm", "koop.hoechstens"),
        "suche": c.koop_suche.as_ref().map(|s| json!({"nur_land": s.nur_land, "plaetze": s.plaetze,
            "max_betrag": money(s.max_betrag)})),
        "angebote": c.koop_angebote.iter().map(|a| { let cl = &c.world.clubs[a.club]; json!({
            "id": a.id, "verein": cl.name, "vid": cl.id, "liga": c.world.leagues[cl.league].anzeige(),
            "betrag": money(a.betrag), "min_leihen": a.min_leihen, "bleiben": a.bleiben,
            "grund": a.grund, "plaetze": a.plaetze,
            "frist_tage": a.frist as i64 - c.abs() as i64, "antwort": a.antwort }) }).collect::<Vec<_>>(),
    })
}

/// Youth > B team & partners > Second team: both squads, move players up/down.
pub fn zweite(c: &Career) -> Value {
    let liste = |club: usize| {
        let mut leute: Vec<usize> = c.world.clubs[club].squad.iter().copied()
            .filter(|&p| c.world.players[p].youth == 0).collect();
        leute.sort_by(|&a, &b| c.world.players[b].ovr.total_cmp(&c.world.players[a].ovr));
        leute.iter().map(|&p| { let mut z = spieler(c, p);
            z["elf"] = json!(c.xi.contains(&p));
            z["gesperrt_wochenende"] = json!(!c.world.spielberechtigt(p, club));
            z }).collect::<Vec<_>>()
    };
    match c.zweite_mannschaft() {
        Some(z) => {
            let (alter, max) = c.world.altersregel(z);
            json!({"hat": true,
                "erste": {"verein": c.club().name, "leute": liste(c.own)},
                "zweite": {"verein": c.world.clubs[z].name,
                    "liga": c.world.leagues[c.world.clubs[z].league].anzeige(), "leute": liste(z)},
                "altersregel": {"alter": alter, "max": max}})
        }
        None => json!({"hat": false, "erste": {"verein": c.club().name, "leute": liste(c.own)}}),
    }
}

/// Club > History > Gallery: match pictures and moments; the pictures themselves
/// are served by the image route (art "galerie", id = index), keep/unkeep here.
pub fn galerie(c: &Career) -> Value {
    let bilder: Vec<Value> = c.ingame_bilder.iter().enumerate().rev().take(60).map(|(i, b)| json!({
        "i": i, "art": t(&format!("ui.galerie.art.{}", b.art)),
        "minute": b.minute, "behalten": b.behalten,
        "spiel": format!("{} – {}", c.world.clubs.get(b.h).map(|v| v.short.as_str()).unwrap_or("?"),
            c.world.clubs.get(b.a).map(|v| v.short.as_str()).unwrap_or("?")),
        "datum": crate::date::short(b.abs / crate::date::SEASON_DAYS, b.abs % crate::date::SEASON_DAYS),
        "spieler": b.spieler.and_then(|p| c.world.players.get(p)).map(|pl| pl.name.clone()),
        "p": b.spieler })).collect();
    let momente: Vec<Value> = c.momente.iter().rev().take(20).map(|m| json!({
        "titel": m.feier.titel, "text": m.feier.text,
        "datum": crate::date::short(m.abs / crate::date::SEASON_DAYS, m.abs % crate::date::SEASON_DAYS),
        "bild": m.bild.as_ref().and_then(|d| c.ingame_bilder.iter().position(|b| &b.datei == d)) })).collect();
    let mb: f64 = c.ingame_bilder.iter().filter(|b| !b.behalten).map(|b| b.groesse).sum::<u64>() as f64 / 1e6;
    json!({"bilder": bilder, "momente": momente, "anzahl": c.ingame_bilder.len(),
        "behalten": c.ingame_bilder.iter().filter(|b| b.behalten).count(),
        "mb": (mb * 10.0).round() / 10.0, "max_mb": crate::regeln::f("ingame_bilder", "max_mb")})
}

/// The competition picker the desktop uses (country groups; league index, or
/// 1000 + cup index), as JSON for the phone's select.
fn wettbewerbe(c: &Career) -> Value {
    json!(crate::pages::wettbewerb_gruppen(c).iter().map(|(land, ls)| json!({
        "land": land,
        "liste": ls.iter().map(|&l| json!({"l": l, "name": wettbewerb_name(c, l)})).collect::<Vec<_>>() })).collect::<Vec<_>>())
}
fn wettbewerb_name(c: &Career, l: usize) -> String {
    if l >= 1000 { c.world.cups.get(l - 1000).map(|k| k.name.clone()).unwrap_or_default() }
    else { c.world.leagues.get(l).map(|x| x.anzeige()).unwrap_or_default() }
}

/// Competitions > Rankings: scorers, assists, best grades, clean sheets and
/// fair play of one competition (own league by default).
pub fn ranglisten(c: &Career, l: usize) -> Value {
    let mut stats: Vec<(usize, crate::world::LigaStat)> = vec![];
    for (p, pl) in c.world.players.iter().enumerate() {
        if let Some(ls) = pl.profil.ligen.iter().find(|x| x.l as usize == l) { stats.push((p, ls.clone())); }
    }
    let zeile = |p: usize, wert: Value, extra: Value| {
        let pl = &c.world.players[p];
        json!({"p": p, "fid": pl.id, "name": pl.name,
            "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].short.clone() } else { String::new() },
            "eigen": pl.team == c.own as i32, "wert": wert, "extra": extra })
    };
    let top = |mut v: Vec<(usize, f32, Value, Value)>| -> Vec<Value> {
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.into_iter().take(15).enumerate().map(|(i, (p, _, wert, extra))| {
            let mut z = zeile(p, wert, extra); z["platz"] = json!(i + 1); z }).collect()
    };
    let tore = top(stats.iter().filter(|(_, ls)| ls.goals > 0).map(|(p, ls)| {
        let xg = crate::statistik::get(&ls.st, crate::statistik::XG) as f32 / 1000.0;
        (*p, ls.goals as f32, json!(ls.goals), json!(format!("{} apps · xG {:.1}", ls.apps, xg))) }).collect());
    let vorlagen = top(stats.iter().filter(|(_, ls)| ls.assists > 0).map(|(p, ls)|
        (*p, ls.assists as f32, json!(ls.assists), json!(format!("{} apps", ls.apps)))).collect());
    let mindest = if l >= 1000 { 3 } else { 5 };
    let noten = top(stats.iter().filter(|(_, ls)| ls.rn >= mindest).map(|(p, ls)|
        (*p, ls.note(), json!((ls.note() * 100.0).round() / 100.0), json!(format!("{} apps", ls.apps)))).collect());
    // clean sheets and fair play per club of the competition
    let teams: Vec<usize> = if l >= 1000 {
        let mut v: Vec<usize> = vec![];
        if let Some(k) = c.world.cups.get(l - 1000) {
            for fx in &k.fx { for t in [fx.f.h, fx.f.a] { if t < crate::pokalregeln::AMA && !v.contains(&t) { v.push(t); } } }
        }
        v
    } else { c.world.leagues.get(l).map(|x| x.teams.clone()).unwrap_or_default() };
    let spiele: Vec<(usize, usize, i8, i8)> = if l >= 1000 {
        c.world.cups.get(l - 1000).map(|k| k.fx.iter().map(|fx| (fx.f.h, fx.f.a, fx.f.hg, fx.f.ag)).collect()).unwrap_or_default()
    } else {
        c.world.leagues.get(l).map(|x| x.fixtures.iter().map(|f| (f.h, f.a, f.hg, f.ag)).collect()).unwrap_or_default()
    };
    let club_zeile = |club: usize, wert: Value| json!({"verein": c.world.clubs[club].name,
        "vid": c.world.clubs[club].id, "eigen": club == c.own, "wert": wert});
    let mut zu_null: Vec<(usize, usize)> = teams.iter().map(|&club| (club,
        spiele.iter().filter(|(h, a, hg, ag)| *hg >= 0 && ((*h == club && *ag == 0) || (*a == club && *hg == 0))).count())).collect();
    zu_null.sort_by(|a, b| b.1.cmp(&a.1));
    let mut fair: Vec<(usize, u32)> = teams.iter().map(|&club| (club,
        c.world.clubs[club].squad.iter().map(|&p| c.world.players[p].yellow as u32).sum())).collect();
    fair.sort_by(|a, b| a.1.cmp(&b.1));
    json!({"l": l, "name": wettbewerb_name(c, l), "wettbewerbe": wettbewerbe(c),
        "tore": tore, "vorlagen": vorlagen, "noten": noten,
        "zu_null": zu_null.into_iter().take(10).enumerate().map(|(i, (club, n))| {
            let mut z = club_zeile(club, json!(n)); z["platz"] = json!(i + 1); z }).collect::<Vec<_>>(),
        "fair": fair.into_iter().take(10).enumerate().map(|(i, (club, n))| {
            let mut z = club_zeile(club, json!(n)); z["platz"] = json!(i + 1); z }).collect::<Vec<_>>()})
}

/// Competitions > Rankings > Club stats: the detailed team numbers of one
/// competition (this or last season); sorted on the phone by column.
pub fn vstat(c: &Career, l: usize, vor: bool) -> Value {
    use crate::statistik::{get, AUFS_TOR, PAESSE, PAESSE_OK, SCHUESSE, TACKL_OK, TORE, XG};
    let quelle = if vor { &c.world.vstat_vor } else { &c.world.vstat };
    let zeilen: Vec<Value> = quelle.iter().filter(|s| s.l as usize == l && s.spiele > 0).map(|s| {
        let xg = get(&s.eigen, XG) as f32 / 1000.0;
        let xga = get(&s.gegen, XG) as f32 / 1000.0;
        let paesse = get(&s.eigen, PAESSE);
        json!({"verein": c.world.clubs[s.club].name, "vid": c.world.clubs[s.club].id, "eigen": s.club == c.own,
            "spiele": s.spiele, "tore": get(&s.eigen, TORE), "xg": (xg * 10.0).round() / 10.0,
            "gegentore": get(&s.gegen, TORE), "xga": (xga * 10.0).round() / 10.0,
            "xgd": ((xg - xga) * 10.0).round() / 10.0,
            "schuesse": get(&s.eigen, SCHUESSE), "aufs_tor": get(&s.eigen, AUFS_TOR),
            "schuesse_gegen": get(&s.gegen, SCHUESSE),
            "gross": s.gross, "gross_gegen": s.gross_gegen,
            "besitz": (s.besitz as f32 / s.spiele.max(1) as f32).round(),
            "passquote": if paesse > 0 { (get(&s.eigen, PAESSE_OK) as f32 / paesse as f32 * 100.0).round() } else { 0.0 },
            "tackles": get(&s.eigen, TACKL_OK)})
    }).collect();
    json!({"l": l, "name": wettbewerb_name(c, l), "vor": vor, "wettbewerbe": wettbewerbe(c), "zeilen": zeilen})
}

/// Competitions > Europe > Coefficients: country ranking with movement and the
/// European places it brings, club coefficients and the world ranking.
pub fn koeffizienten(c: &Career) -> Value {
    let saison = c.world.season as i64;
    let laender = crate::preise::uefa_laender(&c.world);
    let vorher = crate::preise::uefa_laender_bis(&c.world, saison - 1);
    let plaetze = c.world.europa_plaetze(saison - 1);
    let eigen_land = c.world.leagues[c.league()].land.clone();
    let kurz = |land: &str| -> String {
        let Some((_, _, ps)) = plaetze.iter().find(|(_, code, _)| code == land) else { return String::new() };
        let mut n = [0usize; 3];
        for p in ps { n[p.stufe().min(2)] += p.plaetze.len(); }
        ["CL", "EL", "UECL"].iter().enumerate().filter(|(i, _)| n[*i] > 0)
            .map(|(i, name)| format!("{} {}", n[i], name)).collect::<Vec<_>>().join(" · ")
    };
    let laender_json: Vec<Value> = laender.iter().enumerate().map(|(i, (land, je, summe))| {
        let alt = vorher.iter().position(|(l, _, _)| l == land).map(|x| x as i64 - i as i64).unwrap_or(0);
        json!({"platz": i + 1, "land": crate::nationen::anzeige(land), "code": land,
            "je": je.iter().map(|x| (x * 10.0).round() / 10.0).collect::<Vec<_>>(),
            "summe": (summe * 10.0).round() / 10.0, "bewegung": alt,
            "plaetze": kurz(land), "eigen": *land == eigen_land })
    }).collect();
    let bringt: Vec<Value> = c.world.europa_plaetze(saison).iter()
        .find(|(_, code, _)| *code == eigen_land)
        .map(|(_, _, ps)| ps.iter().flat_map(|p| p.zeilen()).map(|(stufe, platz, runde)| json!({
            "wettbewerb": (["Champions League", "Europa League", "Conference League"][stufe.min(2)]),
            "platz": platz, "runde": runde })).collect()).unwrap_or_default();
    let vereine = |liste: Vec<(usize, f32)>| -> Vec<Value> {
        let mut v: Vec<Value> = liste.iter().take(50).enumerate().map(|(i, (club, punkte))| json!({
            "platz": i + 1, "verein": c.world.clubs[*club].name, "vid": c.world.clubs[*club].id,
            "liga": c.world.leagues[c.world.clubs[*club].league].anzeige(),
            "punkte": (punkte * 10.0).round() / 10.0, "eigen": *club == c.own })).collect();
        if !v.iter().any(|z| z["eigen"] == true) {
            if let Some((i, (club, punkte))) = liste.iter().enumerate().find(|(_, (club, _))| *club == c.own) {
                v.push(json!({"platz": i + 1, "verein": c.world.clubs[*club].name, "vid": c.world.clubs[*club].id,
                    "liga": c.world.leagues[c.world.clubs[*club].league].anzeige(),
                    "punkte": (punkte * 10.0).round() / 10.0, "eigen": true }));
            }
        }
        v
    };
    json!({"laender": laender_json,
        "eigen_land": crate::nationen::anzeige(&eigen_land), "bringt": bringt,
        "verlauf": crate::preise::uefa_rangverlauf(&c.world, &eigen_land).iter()
            .map(|(jahr, platz)| json!({"jahr": jahr, "platz": platz})).collect::<Vec<_>>(),
        "vereine": vereine(crate::preise::uefa_vereine(&c.world)),
        "welt": vereine(crate::preise::welt_rangliste(&c.world))})
}

/// World > Clubs > Club world: the world in numbers plus the news that is not
/// about your own club.
pub fn vereinswelt(c: &Career) -> Value {
    let own = c.club().name.clone();
    json!({
        "saison": crate::date::season_label(c.world.season),
        "ligen": c.world.leagues.len(), "vereine": c.world.clubs.len(), "pokale": c.world.cups.len(),
        "spieler": c.world.players.iter().filter(|p| p.team >= 0).count(),
        "vereinslos": c.world.players.iter().filter(|p| p.team == -1).count(),
        "interim": c.world.clubs.iter().filter(|x| x.manager == "Interimstrainer").count(),
        "news": c.feed.iter().filter(|n| !n.betrifft(c.own, &own)).take(16).map(|n| json!({
            "kopf": n.head, "text": n.text, "blatt": n.paper,
            "datum": crate::date::short(n.season, n.day) })).collect::<Vec<_>>(),
    })
}

/// The national-competition catalogue (assets/regeln/nationalwettbewerbe), split
/// the same way the desktop page splits it.
fn nt_katalog(u21: bool) -> Vec<Value> {
    let alle = crate::regeln::wert("nationalwettbewerbe", crate::id("wettbewerb"));
    let Some(liste) = alle.as_array() else { return vec![] };
    liste.iter().filter(|w| {
        let kz = w["kuerzel"].as_str().unwrap_or("");
        let format = w["format"].as_str().unwrap_or("");
        let ist_u21 = kz.starts_with("u2") || kz == "olympia";
        if u21 { ist_u21 } else { !ist_u21 && (format == "gruppen_ko" || kz.ends_with("nations_league")) }
    }).cloned().collect()
}
fn nt_naechstes_jahr(w: &Value) -> i32 {
    let erstes = w["erstes_jahr"].as_i64().unwrap_or(2026) as i32;
    let rhythmus = (w["rhythmus"].as_i64().unwrap_or(4) as i32).max(1);
    let jetzt = crate::date::START_YEAR + 1;
    if jetzt <= erstes { erstes } else { erstes + ((jetzt - erstes + rhythmus - 1) / rhythmus) * rhythmus }
}
fn nat_name(c: &Career, n: u16) -> String {
    if n == 0 { String::new() } else { crate::nationen::name_anzeige(&c.world, n) }
}

/// World > National teams > Competitions: the tournaments, the running or last
/// edition with group tables and knock-out ties, qualifiers and past winners.
pub fn nt_wettbewerbe(c: &Career, kz: &str) -> Value {
    let katalog = nt_katalog(false);
    let liste: Vec<Value> = katalog.iter().map(|w| {
        let k = w["kuerzel"].as_str().unwrap_or("");
        json!({"kz": k, "titel": crate::natturnier::wb_name(k, w["name"].as_str().unwrap_or(k)),
            "laeuft": c.world.nat_turniere.iter().any(|x| x.kz == k && !x.fertig) })
    }).collect();
    let Some(w) = katalog.iter().find(|w| w["kuerzel"].as_str() == Some(kz))
        .or_else(|| katalog.first()) else { return json!({"liste": liste}) };
    let kz = w["kuerzel"].as_str().unwrap_or("");
    let titel = crate::natturnier::wb_name(kz, w["name"].as_str().unwrap_or(kz));
    let eigene_nationen: Vec<u16> = c.squad().iter().map(|&p| c.world.players[p].nat).collect();
    let mut out = json!({"liste": liste, "kz": kz, "titel": titel,
        "verband": w["verband"], "teams": w["teams"], "naechstes_jahr": nt_naechstes_jahr(w)});
    if kz == "nations_league" {
        out["nl"] = json!(c.world.nl.iter().map(|g| json!({
            "liga": (["A", "B", "C", "D"][g.liga.min(3) as usize]),
            "tabelle": c.world.nl_tabelle(g).iter().map(|(nat, sp, s, u, n, gf, ga, pkt)| json!({
                "land": nat_name(c, *nat), "sp": sp, "s": s, "u": u, "n": n,
                "tore": format!("{}:{}", gf, ga), "pkt": pkt,
                "eigen": eigene_nationen.contains(nat) })).collect::<Vec<_>>(),
            "spiele": g.spiele.iter().filter(|s| s.hg >= 0).map(|s| json!({
                "heim": nat_name(c, s.h), "gast": nat_name(c, s.a), "hg": s.hg, "ag": s.ag })).collect::<Vec<_>>() })).collect::<Vec<_>>());
        return out;
    }
    if let Some(turnier) = c.world.nat_turniere.iter().filter(|x| x.kz == kz).last() {
        out["jahr"] = json!(turnier.jahr);
        out["fertig"] = json!(turnier.fertig);
        out["sieger"] = json!(nat_name(c, turnier.sieger));
        out["zweiter"] = json!(nat_name(c, turnier.zweiter));
        out["gruppen"] = json!(turnier.gruppen.iter().enumerate().map(|(gi, _)| json!({
            "name": format!("{}", (b'A' + gi as u8) as char),
            "tabelle": c.world.nat_gruppe(turnier, gi).iter().map(|z| json!({
                "land": nat_name(c, z.nat), "sp": z.sp, "s": z.s, "u": z.u, "n": z.n,
                "tore": format!("{}:{}", z.t, z.g), "pkt": z.pkt,
                "eigen": eigene_nationen.contains(&z.nat) })).collect::<Vec<_>>() })).collect::<Vec<_>>());
        let spiel = |s: &crate::natturnier::NatSpiel| json!({
            "heim": if s.h > 0 { nat_name(c, s.h) } else { s.von.0.clone() },
            "gast": if s.a > 0 { nat_name(c, s.a) } else { s.von.1.clone() },
            "hg": s.hg, "ag": s.ag, "runde": s.runde,
            "elf": s.elf.map(|(h, a)| format!("{h}:{a}")), "vl": s.vl,
            "tore": s.tore.iter().map(|(p, min)| json!({
                "name": c.world.players.get(*p).map(|pl| pl.name.clone()).unwrap_or_default(), "min": min })).collect::<Vec<_>>() });
        out["ko"] = json!(turnier.spiele.iter().filter(|s| s.runde > 0).map(spiel).collect::<Vec<_>>());
        out["letzte"] = json!(turnier.spiele.iter().filter(|s| s.hg >= 0).rev().take(10).map(spiel).collect::<Vec<_>>());
        out["naechste"] = json!(turnier.spiele.iter().filter(|s| s.hg < 0).take(10).map(spiel).collect::<Vec<_>>());
    } else if let Some(feld) = c.world.turnier_teilnehmer(w, nt_naechstes_jahr(w)) {
        out["feld"] = json!(feld.iter().map(|&n| json!({"land": nat_name(c, n),
            "punkte": c.world.fifa_punkte(n).round(), "eigen": eigene_nationen.contains(&n) })).collect::<Vec<_>>());
    }
    out["quali"] = json!(c.world.nat_quali.iter().filter(|q| q.kz == kz).map(|q| json!({
        "stufe": crate::natquali::stufe_name(&q.stufe), "jahr": q.jahr, "fertig": q.fertig,
        "gruppen": q.gruppen.iter().enumerate().map(|(gi, _)| json!({
            "name": format!("{}", (b'A' + gi as u8) as char),
            "tabelle": c.world.nat_gruppe(q, gi).iter().map(|z| json!({
                "land": nat_name(c, z.nat), "sp": z.sp, "pkt": z.pkt,
                "eigen": eigene_nationen.contains(&z.nat) })).collect::<Vec<_>>() })).collect::<Vec<_>>() })).collect::<Vec<_>>());
    out["sieger_liste"] = json!(c.world.turniere.iter().filter(|x| x.name == titel).rev().take(12).map(|x| json!({
        "jahr": x.jahr, "sieger": nat_name(c, x.sieger), "zweiter": nat_name(c, x.zweiter) })).collect::<Vec<_>>());
    out
}

/// World > National teams > U21 competitions: not played by the engine yet (the
/// desktop says so too) — facts, next edition and the projected field by U21
/// strength, plus the strongest U21 squads.
pub fn u21_wettbewerbe(c: &Career, kz: &str) -> Value {
    let katalog = nt_katalog(true);
    let liste: Vec<Value> = katalog.iter().map(|w| {
        let k = w["kuerzel"].as_str().unwrap_or("");
        json!({"kz": k, "titel": crate::natturnier::wb_name(k, w["name"].as_str().unwrap_or(k)) })
    }).collect();
    let Some(w) = katalog.iter().find(|w| w["kuerzel"].as_str() == Some(kz))
        .or_else(|| katalog.first()) else { return json!({"liste": liste}) };
    let kz = w["kuerzel"].as_str().unwrap_or("");
    let verband = w["verband"].as_str().unwrap_or("");
    let teams = w["teams"].as_u64().unwrap_or(16) as usize;
    let u21_staerke = |team: &crate::nationalteams::Nationalteam| -> f32 {
        let mut ovrs: Vec<f32> = team.u21.iter().map(|&p| c.world.players[p].ovr).collect();
        ovrs.sort_by(|a, b| b.total_cmp(a));
        let top: Vec<f32> = ovrs.into_iter().take(11).collect();
        if top.is_empty() { 0.0 } else { top.iter().sum::<f32>() / top.len() as f32 }
    };
    let eigene_nationen: Vec<u16> = c.squad().iter().map(|&p| c.world.players[p].nat).collect();
    let mut feld: Vec<&crate::nationalteams::Nationalteam> = c.world.nationalteams.iter()
        .filter(|team| verband.is_empty() || crate::nationalteams::verband(team.nat) == verband).collect();
    feld.sort_by(|a, b| u21_staerke(b).total_cmp(&u21_staerke(a)));
    let feld_json: Vec<Value> = feld.iter().take(teams).map(|team| json!({
        "land": nat_name(c, team.nat), "staerke": u21_staerke(team).round(),
        "eigen": eigene_nationen.contains(&team.nat),
        "spieler": team.u21.iter().take(23).map(|&p| spieler(c, p)).collect::<Vec<_>>() })).collect();
    json!({"liste": liste, "kz": kz,
        "titel": crate::natturnier::wb_name(kz, w["name"].as_str().unwrap_or(kz)),
        "verband": verband, "teams": teams, "rhythmus": w["rhythmus"],
        "naechstes_jahr": nt_naechstes_jahr(w), "feld": feld_json})
}

/// Manager > Skill Tree: points, licence tier and every node with its state;
/// buying goes through the engine's own check.
pub fn skilltree(c: &mut Career) -> Value {
    c.manager_an();
    let aeste = crate::skilltree::m_aeste();
    let werte = crate::rest3::werte_de_t();
    let knoten: Vec<Value> = crate::skilltree::m_knoten().iter().map(|k| {
        let gekauft = c.mst.knoten.contains(&k.id);
        let frei = if gekauft { Err(String::new()) } else { c.m_frei(k) };
        json!({"id": k.id, "ast": aeste.get(k.ast).cloned().unwrap_or_default(),
            "ast_name": t(&format!("ui.mst.ast.{}", aeste.get(k.ast).map(|s| s.as_str()).unwrap_or(""))),
            "stufe": k.stufe, "kosten": k.kosten, "gekauft": gekauft,
            "name": match k.wert { Some(i) => werte.get(i).copied().unwrap_or(&k.name).to_string(), None => k.name.clone() },
            "wert": k.wert.and_then(|i| c.mgr.werte.get(i)).map(|w| w.round()),
            "kaufbar": frei.is_ok(), "grund": frei.err().unwrap_or_default() })
    }).collect();
    json!({"aktiv": c.feature("skilltree"), "konto": c.mst.konto,
        "saison_sp": c.mst.saison_sp,
        "saison_max": crate::regeln::f("skilltree", "manager.saison_max"),
        "lizenz": c.lizenz(), "stufe_max": c.m_stufe_max(),
        "werte": werte.iter().enumerate().map(|(i, name)| json!({
            "name": name, "wert": c.mgr.werte.get(i).map(|w| w.round()).unwrap_or(0.0) })).collect::<Vec<_>>(),
        "knoten": knoten,
        "log": c.mst.log.iter().rev().take(15).map(|(abs, text, punkte)| json!({
            "datum": crate::date::short(abs / crate::date::SEASON_DAYS, abs % crate::date::SEASON_DAYS),
            "text": text, "punkte": punkte })).collect::<Vec<_>>()})
}

/// Manager > Private life: stress, home, family, lifestyle and the monthly
/// statement; the same safe switches the desktop offers.
pub fn privat(c: &Career) -> Value {
    let p = &c.privat;
    if !p.an { return json!({"aktiv": false}); }
    let mut gruende: std::collections::BTreeMap<String, f32> = Default::default();
    for (_, key, wert) in &p.gruende {
        *gruende.entry(key.split('_').next().unwrap_or(key).to_string()).or_default() += wert;
    }
    let kosten = |pfad: &str| crate::regeln::wert("privat", pfad).as_array()
        .map(|a| a.iter().map(|x| money(x.as_f64().unwrap_or(0.0))).collect::<Vec<_>>()).unwrap_or_default();
    json!({"aktiv": true, "feature": c.feature("privat"),
        "stress": p.stress.round(),
        "gruende": gruende.iter().map(|(k, v)| json!({
            "name": t(&format!("ui.privat.grund.{k}")), "wert": v.round() })).collect::<Vec<_>>(),
        "vermoegen": money(c.mgr_money), "gehalt": money(c.mgr_wage),
        "wohnung": p.wohnung.clamp(1, 3), "gekauft": p.gekauft,
        "wohnort": c.world.clubs.get(p.wohnort).map(|v| v.name.clone()).unwrap_or_default(),
        "pendeln": p.pendeln,
        "mieten": (1..=3).map(|stufe| money(c.miete(stufe, c.own))).collect::<Vec<_>>(),
        "kaufpreis": money(c.wohnung_kaufpreis(c.own)),
        "lebensstil": p.lebensstil, "auto": p.auto, "motorrad": p.motorrad, "flug": p.flug,
        "personal": p.personal,
        "auto_kosten": kosten("block2.auto_kosten"), "flug_kosten": kosten("block2.flug_kosten"),
        "personal_kosten": kosten("block2.personal_kosten"),
        "partner": p.partner, "beziehung": p.beziehung.round(),
        "jahrestag_in": (p.jahrestag + crate::date::SEASON_DAYS - c.world.day) % crate::date::SEASON_DAYS,
        "kinder": p.kinder.iter().map(|(name, seit)| json!({
            "name": name, "alter": c.abs().saturating_sub(*seit) / 365 })).collect::<Vec<_>>(),
        "termine": p.termine.iter().enumerate().map(|(i, x)| json!({
            "i": i, "art": t(&format!("ui.privat.termin.{}", x.art)), "wochentag": x.wochentag })).collect::<Vec<_>>(),
        "sprachen": p.sprachen, "kurs": p.kurs.as_ref().map(|(s, _)| s.clone()),
        "club_sprache": c.club_sprache(),
        "sponsoren": p.sponsoren.iter().map(|(name, summe, _)| json!({
            "name": name, "summe": money(*summe) })).collect::<Vec<_>>(),
        "auszuege": p.auszuege.iter().rev().take(6).map(|a| json!({
            "datum": crate::date::short(a.abs / crate::date::SEASON_DAYS, a.abs % crate::date::SEASON_DAYS),
            "gehalt": money(a.gehalt), "wohnen": money(a.wohnen), "stil": money(a.stil),
            "netto": money(a.netto) })).collect::<Vec<_>>()})
}

/// Manager > Career record > Diary: why the board, fans and players feel the way
/// they do, newest first (capped payload).
pub fn tagebuch(c: &Career) -> Value {
    json!({"gesamt": c.mensch.gruende.len(),
        "liste": c.mensch.gruende.iter().rev().take(150).map(|g| json!({
            "datum": crate::date::short(g.abs / crate::date::SEASON_DAYS, g.abs % crate::date::SEASON_DAYS),
            "bezug": crate::inhalt::anzeige(&g.bezug), "was": crate::inhalt::anzeige(&g.was),
            "grund": g.grund, "wert": (g.wert * 10.0).round() / 10.0 })).collect::<Vec<_>>()})
}

/// Settings: the safe subset for the phone (career switches, language, feature
/// presets and groups, packs read-only). Theme/sound live in the desktop view
/// and stay there; the connection card is added by the phone itself.
pub fn einstellungen(c: &Career) -> Value {
    json!({
        "speicherstand": c.save_name, "autosave": c.autosave,
        "sprache": crate::inhalt::sprache().code(),
        "sprachen": crate::inhalt::SPRACHEN.iter().map(|s| s.code()).collect::<Vec<_>>(),
        "thema_wettbewerb": c.thema_wettbewerb, "akzent_wappen": c.akzent_wappen,
        "ki_transfers": c.ki_transfers, "verhandlungstempo": c.verhandlungstempo,
        "kaderregeln": c.kaderregeln,
        "co_lineup": c.co_lineup, "co_training": c.co_training, "co_press": c.co_press,
        "fl27_erlaubt": c.fl27_erlaubt, "db_live": c.db_live, "direktstart": c.direktstart,
        "fl27_auto_ende": c.fl27_auto_ende, "drama": c.drama, "tempo": c.tempo,
        "handy_an": crate::handy::an(),
        "geraete": crate::handy::geraete().iter().map(|g| g.name.clone()).collect::<Vec<_>>(),
        "preset": c.preset_aktiv(),
        "presets": (0..crate::schalter::PRESETS.len()).map(|i| json!({
            "i": i, "name": t(&format!("ui.schalter.preset.{}", crate::schalter::preset_name(i))) })).collect::<Vec<_>>(),
        "gruppen": crate::schalter::FEATURE_GRUPPEN.iter().map(|(name, schalter)| json!({
            "name": t(&format!("ui.schalter.gruppe.{name}")),
            "schalter": schalter.iter().map(|s| json!({
                "id": s.id, "name": t(&s.key()), "stand": c.schalter_stand(s), "opt_in": s.opt_in() })).collect::<Vec<_>>() })).collect::<Vec<_>>(),
        "pakete": crate::pakete::installiert().iter().map(|p| json!({
            "id": p.id, "name": p.name, "version": p.version, "an": crate::pakete::an(&p.id) })).collect::<Vec<_>>(),
        "supporter": crate::supporter::liste().iter().map(|s| s.name.clone()).collect::<Vec<_>>(),
    })
}

/// Settings > Manual: the built-in handbook chapters in the game language.
pub fn handbuch(kapitel: &str) -> Value {
    let ids: Vec<String> = crate::inhalt::eigen("handbuch")["kapitel"].as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let texte = crate::inhalt::eigen("handbuch_texte");
    let text = |key: String| texte.get(&key).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let liste: Vec<Value> = ids.iter().map(|id| json!({"id": id,
        "titel": text(format!("handbuch.{id}.titel")), "kurz": text(format!("handbuch.{id}.kurz")) })).collect();
    let id = if ids.iter().any(|x| x == kapitel) { kapitel } else { ids.first().map(|s| s.as_str()).unwrap_or("") };
    let abschnitte: Vec<Value> = ["kurz", "was", "ablauf", "wirkung", "mehr", "tipps"].iter()
        .map(|teil| json!({"titel": t(&format!("handbuch.abschnitt.{teil}")),
            "text": text(format!("handbuch.{id}.{teil}")) }))
        .filter(|a| !a["text"].as_str().unwrap_or("").is_empty()).collect();
    json!({"liste": liste, "id": id, "titel": text(format!("handbuch.{id}.titel")), "abschnitte": abschnitte})
}

/// Settings > Advanced > Rules & tuning: rule files, which ones you customised,
/// parse errors; creating an editable copy works, editing values stays PC-side
/// (rules are read once at start).
pub fn regeln() -> Value {
    json!({"dateien": crate::regeln::dateien().iter().map(|(name, eigen)| json!({
            "name": name, "eigen": eigen })).collect::<Vec<_>>(),
        "fehler": crate::regeln::fehler()})
}

/// Settings > Advanced > Pro details: the desktop diagnostics, read-only.
pub fn prodetails(c: &Career) -> Value {
    let zeiten = crate::pages::TAGESZEIT.lock().map(|v| v.clone()).unwrap_or_default();
    let mittel = if zeiten.is_empty() { 0.0 } else { zeiten.iter().sum::<f32>() / zeiten.len() as f32 };
    let max = zeiten.iter().copied().fold(0.0f32, f32::max);
    json!({
        "tag_mittel_ms": (mittel * 10.0).round() / 10.0, "tag_max_ms": (max * 10.0).round() / 10.0,
        "tage_gemessen": zeiten.len(),
        "speicher_mb": std::fs::metadata(c.save_path()).map(|m| (m.len() as f64 / 1e5).round() / 10.0).unwrap_or(0.0),
        "spieler": c.world.players.len(), "vereine": c.world.clubs.len(),
        "post": c.inbox.len(), "gruende": c.mensch.gruende.len(),
        "beziehungen": c.mensch.beziehungen.len(),
        "regeln_eigen": crate::regeln::dateien().iter().filter(|x| x.1).count(),
        "welt": std::path::Path::new(&c.fl27_welt).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
        "fl27_erlaubt": c.fl27_erlaubt, "fl27_spiele": c.fl27_spiele.len(),
    })
}

/// Settings > Advanced > Portal: world facts and the matches played in FL27.
pub fn portal(c: &Career) -> Value {
    json!({
        "welt": if c.fl27_welt.is_empty() { t("ui.main.eingebaute_probewelt_2").to_string() }
            else { std::path::Path::new(&c.fl27_welt).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default() },
        "ligen": c.world.leagues.len(), "vereine": c.world.clubs.len(), "pokale": c.world.cups.len(),
        "liga": c.world.leagues[c.league()].anzeige(),
        "verein": c.club().name, "saison": crate::date::season_label(c.world.season),
        "fl27_spiele": c.fl27_spiele.iter().rev().take(16).cloned().collect::<Vec<_>>(),
    })
}
