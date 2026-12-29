use super::*;

/// X (News › X): the same feed and engine as the phone (social.rs), but no free writing — every post carries
/// the answers the game offers for it (Career::x_optionen, the last one is always ignore), your own post is
/// picked from the ideas of the day (x_eigen_optionen), and credibility plus the assistant delegation stand
/// over the feed. Liking, following and photos stay as they were.
pub(super) fn sozial_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    c.social_an();
    let ganz = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let feed_w = (ganz.w * 0.62).max(420.0);
    let seite_w = ganz.w - feed_w - 14.0;

    // your account, your credibility, and whether the assistant posts for you
    let kopf = Rect::new(ganz.x, ganz.y, feed_w, 118.0);
    ui.card(kopf);
    let ich = c.social_konto("ich").cloned().unwrap_or_default();
    // the X itself, drawn: two strokes in a dark roundel
    draw_circle(kopf.x + 34.0, kopf.y + 34.0, 20.0, hex(0x0b0e14));
    for (a, b) in [((-8.0, -9.0), (8.0, 9.0)), ((8.0, -9.0), (-8.0, 9.0))] {
        draw_line(kopf.x + 34.0 + a.0, kopf.y + 34.0 + a.1, kopf.x + 34.0 + b.0, kopf.y + 34.0 + b.1, 3.5, WHITE);
    }
    ui.title(t("ui.x.seite"), kopf.x + 66.0, kopf.y + 42.0, 28.0, Theme::text());
    avatar(ui, kopf.x + 16.0, kopf.y + 64.0, 18.0, &ich);
    ui.text_semi(&ich.name, kopf.x + 62.0, kopf.y + 76.0, 16.0, Theme::text());
    ui.text(&format!("@{} · {} {} · {}", ich.handle, crate::social::follower_text(ich.follower), t("ui.soc.follower"),
        crate::tf!("ui.par.soc.zahlen", c.social.beitraege.iter().filter(|b| b.autor == "ich").count(), c.social.folgt.len())),
        kopf.x + 62.0, kopf.y + 96.0, 13.0, Theme::text2());
    if let Some(l) = c.social.letzte_lage {
        let derby = if l.3 { t("ui.par.soc.derby") } else { "" };
        ui.text_right(&crate::tf!("ui.par.soc.lage", l.1, l.2, derby, c.abs().saturating_sub(l.0)),
            kopf.x + kopf.w - 16.0, kopf.y + 96.0, 13.0, Theme::gedaempft());
    }
    // credibility as a meter (0…100), delegation as its switch
    let kred = c.x_kredibilitaet().clamp(0.0, 100.0);
    let kx = kopf.x + kopf.w - 356.0;
    ui.text(t("ui.x.kredibilitaet"), kx, kopf.y + 30.0, 13.0, Theme::text2());
    ui.bar(kx, kopf.y + 38.0, 190.0, 10.0, kred / 100.0, if kred >= 55.0 { Theme::gut() } else if kred >= 30.0 { Theme::achtung() } else { Theme::problem() });
    ui.text_semi(&format!("{kred:.0}"), kx + 198.0, kopf.y + 48.0, 15.0, Theme::text());
    let deleg = format!("{}: {}", t("ui.x.delegieren"), t(if c.x_delegiert() { "ui.features.an" } else { "ui.features.aus" }));
    if ui.button(Rect::new(kopf.x + kopf.w - 356.0, kopf.y + 56.0, 340.0, 30.0), &ui.fit(&deleg, 14.0, 324.0), c.x_delegiert()) {
        c.x_delegieren(!c.x_delegiert());
    }

    // your own post: pick the topic, then who it is about (topics without a
    // player show no picker), then post — never free text
    let eigen = c.x_eigen_optionen();
    let eigen_reihen = eigen.len().div_ceil(2);
    let thema = v.x_thema.clone().filter(|k| eigen.iter().any(|o| &o.0 == k));
    let kandidaten = thema.as_deref().map(|k| c.x_eigen_spieler(k)).unwrap_or_default();
    let wahl_h = if thema.is_some() { 86.0 } else { 0.0 };
    let eigen_h = 44.0 + if eigen.is_empty() { 30.0 } else { eigen_reihen as f32 * 56.0 + 4.0 } + wahl_h;
    let ep = Rect::new(ganz.x, ganz.y + 130.0, feed_w, eigen_h);
    ui.card_titled(ep, t("ui.x.eigen"), Theme::text());
    if eigen.is_empty() { ui.text(t("ui.x.eigen_leer"), ep.x + 16.0, ep.y + 64.0, 14.0, Theme::text2()); }
    for (i, (key, label, hinweis)) in eigen.iter().enumerate() {
        let bw = (ep.w - 32.0) / 2.0;
        let r = Rect::new(ep.x + 12.0 + (i % 2) as f32 * (bw + 8.0), ep.y + 44.0 + (i / 2) as f32 * 56.0, bw, 48.0);
        let an = thema.as_deref() == Some(key.as_str());
        rrect(r.x, r.y, r.w, r.h, 8.0, if an { Theme::akzent() } else if ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
        ui.text_semi(&ui.fit(label, 15.0, r.w - 28.0), r.x + 14.0, r.y + 21.0, 15.0,
            if an { crate::ui::on(Theme::akzent()) } else { Theme::text() });
        if !hinweis.is_empty() && hinweis != label {
            ui.text(&ui.fit(hinweis, 12.5, r.w - 28.0), r.x + 14.0, r.y + 39.0, 12.5,
                if an { crate::ui::on(Theme::akzent()) } else { Theme::text2() });
        }
        if ui.hit(r) {
            v.x_thema = if an { None } else { Some(key.clone()) };
            v.x_spieler = None;
        }
    }
    if let Some(key) = &thema {
        let wy = ep.y + ep.h - wahl_h + 6.0;
        if kandidaten.is_empty() {
            ui.text(crate::ereignisse::tt("No player for this topic — the post stands on its own.",
                "Kein Spieler für dieses Thema — der Post steht für sich."),
                ep.x + 16.0, wy + 16.0, 13.5, Theme::text2());
        } else {
            ui.text(crate::ereignisse::tt("Who is this post about?", "Um wen geht es in diesem Post?"),
                ep.x + 16.0, wy + 16.0, 13.5, Theme::text2());
            let bw = ((ep.w - 32.0) / kandidaten.len().min(4) as f32).min(220.0);
            for (i, (p, name, warum)) in kandidaten.iter().take(4).enumerate() {
                let r = Rect::new(ep.x + 12.0 + i as f32 * (bw + 6.0), wy + 24.0, bw - 6.0, 34.0);
                let an = v.x_spieler == Some(*p);
                rrect(r.x, r.y, r.w, r.h, 17.0, if an { Theme::text() } else { Theme::erhoehung() });
                ui.text_center(&ui.fit(&format!("{name} · {warum}"), 12.5, r.w - 14.0),
                    r.x + r.w / 2.0, r.y + 21.0, 12.5,
                    if an { Theme::grund() } else { Theme::text() });
                if ui.hit(r) { v.x_spieler = Some(*p); }
            }
        }
        let posten = Rect::new(ep.x + ep.w - 176.0, wy + 24.0, 160.0, 34.0);
        if ui.button(posten, crate::ereignisse::tt("Post", "Posten"), true) {
            let spieler = v.x_spieler;
            v.x_thema = None; v.x_spieler = None;
            match c.x_eigen_mit(key, spieler) {
                Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
        }
    }

    // feed: every post with the answers offered for it
    let ra = Rect::new(ganz.x, ep.y + ep.h + 12.0, feed_w, (ganz.y + ganz.h - ep.y - ep.h - 12.0).max(80.0));
    let sr = bereich(ui, v, ra);
    let mut y = ra.y - sr;
    if c.social.beitraege.is_empty() { ui.empty(ra, t("ui.soc.feed_leer")); }
    let beitraege = c.social.beitraege.clone();
    for b in beitraege.iter().take(60) {
        let k = c.social_konto(&b.autor).cloned().unwrap_or_default();
        let zeilen = ui.wrap(&b.text, 15.0, ra.w - 92.0);
        let foto_h = if b.foto.is_some() { (ra.w - 92.0) * 9.0 / 16.0 + 8.0 } else { 0.0 };
        let vorfall = c.social.ereignisse.iter().find(|e| e.beitrag == b.id && !e.erledigt)
            .map(|e| (e.id, Career::ereignis_optionen(&e.art)));
        let optionen = match &vorfall { Some((_, o)) => o.clone(), None => c.x_optionen(b.id) };
        let reihen = optionen_reihen(ui, &optionen, ra.w - 92.0);
        let h = 64.0 + zeilen.len() as f32 * 20.0 + foto_h + 42.0
            + reihen.len() as f32 * 38.0 + b.kommentare.len() as f32 * 20.0 + 14.0;
        let r = Rect::new(ra.x, y, ra.w, h);
        y += h + 12.0;
        if r.y + r.h < ra.y || r.y > ra.y + ra.h { continue; }
        ui.card(r);
        avatar(ui, r.x + 16.0, r.y + 14.0, 18.0, &k);
        ui.text_semi(&ui.fit(&k.name, 16.0, r.w - 260.0), r.x + 62.0, r.y + 24.0, 16.0, Theme::text());
        ui.text(&format!("@{} · {}", k.handle, date::short(b.tag / date::SEASON_DAYS, b.tag % date::SEASON_DAYS)),
            r.x + 62.0, r.y + 44.0, 13.0, Theme::text2());
        if k.id != "ich" && !k.id.is_empty() {
            let folgt = c.social_folgt(&k.id);
            if ui.button(Rect::new(r.x + r.w - 124.0, r.y + 12.0, 108.0, 30.0), t(if folgt { "ui.soc.entfolgen" } else { "ui.soc.folgen" }), !folgt) {
                match c.social_folgen(&k.id) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
            }
        }
        let mut ty = r.y + 66.0;
        for z in &zeilen { ui.text(z, r.x + 62.0, ty, 15.0, Theme::text()); ty += 20.0; }
        if let Some(d) = &b.foto {
            let bild = Rect::new(r.x + 62.0, ty + 2.0, r.w - 92.0, foto_h - 8.0);
            match crate::ingamebilder::textur(c, d, true) {
                Some(tx) => crate::ingamebilder::zeichnen(&tx, bild, WHITE),
                None => rrect(bild.x, bild.y, bild.w, bild.h, 8.0, Theme::erhoehung()),
            }
            if ui.hit(bild) { crate::ingamebilder::gross_oeffnen(d); }
            ty += foto_h;
        }
        let like = format!("{} {}", if b.gemocht { "♥" } else { "♡" }, crate::social::follower_text(b.likes));
        if ui.button(Rect::new(r.x + 62.0, ty + 4.0, 110.0, 30.0), &like, b.gemocht) {
            match c.social_like(b.id) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
        }
        ty += 42.0;
        // the offered answers (the last one is ignore): a row of buttons, wrapping when they do not fit
        for reihe in &reihen {
            let mut ox = r.x + 62.0;
            for &i in reihe {
                let (key, label) = &optionen[i];
                let bw = (ui.measure_semi(label, 13.0) + 28.0).min(r.w - 92.0);
                if ui.button(Rect::new(ox, ty, bw, 32.0), &ui.fit(label, 13.0, bw - 14.0), vorfall.is_some()) {
                    let antwort = match &vorfall {
                        Some((eid, _)) => c.social_ereignis_antworten(*eid, key),
                        None => c.x_wahl(b.id, key),
                    };
                    match antwort { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
                }
                ox += bw + 8.0;
            }
            ty += 38.0;
        }
        for kom in &b.kommentare {
            let ak = c.social_konto(&kom.autor).cloned().unwrap_or_default();
            ui.text(&ui.fit(&format!("{}  {}", ak.name, kom.text), 13.0, r.w - 92.0), r.x + 62.0, ty + 6.0, 13.0, Theme::text2());
            ty += 20.0;
        }
    }
    bereich_ende(ra, sr, y);

    // sidebar: club profile with photo grid, then every account
    let sa = Rect::new(ganz.x + feed_w + 14.0, ganz.y, seite_w, ganz.h);
    let sr2 = bereich(ui, v, sa);
    let mut y = sa.y - sr2;
    let verein = c.social_konto("verein").cloned().unwrap_or_default();
    let fotos: Vec<String> = c.social.beitraege.iter().filter(|b| b.autor == "verein" || b.autor == "ich")
        .filter_map(|b| b.foto.clone()).take(6).collect();
    let grid_h = if fotos.is_empty() { 0.0 } else { ((fotos.len() + 2) / 3) as f32 * ((sa.w - 48.0) / 3.0) + 12.0 };
    let r = Rect::new(sa.x, y, sa.w, 96.0 + grid_h);
    ui.card(r);
    ui.title(t("ui.soc.verein_profil"), r.x + 16.0, r.y + 28.0, 19.0, Theme::text());
    avatar(ui, r.x + 16.0, r.y + 40.0, 18.0, &verein);
    ui.text_semi(&ui.fit(&verein.name, 16.0, r.w - 90.0), r.x + 62.0, r.y + 52.0, 16.0, Theme::text());
    ui.text(&format!("@{} · {} {}", verein.handle, crate::social::follower_text(verein.follower), t("ui.soc.follower")),
        r.x + 62.0, r.y + 72.0, 13.0, Theme::text2());
    let bw = (sa.w - 48.0) / 3.0;
    for (i, d) in fotos.iter().enumerate() {
        let bild = Rect::new(r.x + 16.0 + (i % 3) as f32 * (bw + 8.0), r.y + 92.0 + (i / 3) as f32 * (bw + 8.0), bw, bw);
        match crate::ingamebilder::textur(c, d, true) {
            Some(tx) => crate::ingamebilder::zeichnen(&tx, bild, WHITE),
            None => rrect(bild.x, bild.y, bild.w, bild.h, 6.0, Theme::erhoehung()),
        }
        if ui.hit(bild) { crate::ingamebilder::gross_oeffnen(d); }
    }
    y += r.h + 12.0;
    let mut konten: Vec<crate::social::Konto> = c.social.konten.iter().filter(|k| k.id != "ich").cloned().collect();
    konten.sort_by_key(|k| std::cmp::Reverse(k.follower));
    let r = Rect::new(sa.x, y, sa.w, 44.0 + konten.len() as f32 * 52.0);
    ui.card(r);
    ui.title(t("ui.soc.konten"), r.x + 16.0, r.y + 28.0, 19.0, Theme::text());
    let mut ky = r.y + 44.0;
    for k in &konten {
        avatar(ui, r.x + 16.0, ky, 16.0, k);
        ui.text_semi(&ui.fit(&k.name, 15.0, r.w - 210.0), r.x + 58.0, ky + 14.0, 15.0, Theme::text());
        ui.text(&format!("@{} · {}", k.handle, crate::social::follower_text(k.follower)), r.x + 58.0, ky + 33.0, 12.0, Theme::text2());
        let folgt = c.social_folgt(&k.id);
        if ui.button(Rect::new(r.x + r.w - 124.0, ky + 4.0, 108.0, 30.0), t(if folgt { "ui.soc.entfolgen" } else { "ui.soc.folgen" }), !folgt) {
            match c.social_folgen(&k.id) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
        }
        ky += 52.0;
    }
    bereich_ende(sa, sr2, ky + 12.0);
}

/// The answer buttons of a post in rows of at most `maxw`: indices per row, measured as drawn.
fn optionen_reihen(ui: &Ui, optionen: &[(String, String)], maxw: f32) -> Vec<Vec<usize>> {
    let mut reihen: Vec<Vec<usize>> = vec![];
    let mut breite = 0.0;
    for (i, (_, label)) in optionen.iter().enumerate() {
        let bw = (ui.measure_semi(label, 13.0) + 28.0).min(maxw);
        if reihen.is_empty() || breite + bw > maxw { reihen.push(vec![]); breite = 0.0; }
        reihen.last_mut().unwrap().push(i);
        breite += bw + 8.0;
    }
    reihen
}

/// Round initial badge in the account colour (players/clubs keep their own
/// pictures on the phone; the desktop feed stays light).
fn avatar(ui: &mut Ui, x: f32, y: f32, r: f32, k: &crate::social::Konto) {
    draw_circle(x + r, y + r, r, hex(k.farbe & 0xffffff));
    let ini: String = k.name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase();
    ui.text_center(&ini, x + r, y + r + r * 0.36, r * 0.95, WHITE);
}
