use super::*;

/// Social Media (World › Media): the same feed and engine as the phone
/// (social.rs) — your and the club's profile, posting with a tone and a
/// gallery photo, liking, following, replying.
pub(super) fn sozial_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    c.social_an();
    let ganz = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let feed_w = (ganz.w * 0.62).max(420.0);
    let seite_w = ganz.w - feed_w - 14.0;

    // composer: text, tone, gallery photo, post
    let comp = Rect::new(ganz.x, ganz.y, feed_w, 148.0);
    ui.card(comp);
    let ich = c.social_konto("ich").cloned().unwrap_or_default();
    avatar(ui, comp.x + 16.0, comp.y + 16.0, 20.0, &ich);
    ui.text_semi(&ich.name, comp.x + 48.0, comp.y + 24.0, 17.0, Theme::text());
    ui.text(&format!("@{} · {} {} · {}", ich.handle, crate::social::follower_text(ich.follower), t("ui.soc.follower"),
        crate::tf!("ui.par.soc.zahlen", c.social.beitraege.iter().filter(|b| b.autor == "ich").count(), c.social.folgt.len())),
        comp.x + 48.0, comp.y + 44.0, 13.0, Theme::text2());
    if let Some(l) = c.social.letzte_lage {
        let derby = if l.3 { t("ui.par.soc.derby") } else { "" };
        ui.text_right(&crate::tf!("ui.par.soc.lage", l.1, l.2, derby, c.abs().saturating_sub(l.0)),
            comp.x + comp.w - 16.0, comp.y + 44.0, 13.0, Theme::gedaempft());
    }
    let feld = Rect::new(comp.x + 16.0, comp.y + 56.0, comp.w - 32.0, 36.0);
    if ui.hit(feld) { v.so_fokus = true; v.so_antwort.0 = None; }
    if ui.input_max(feld, &mut v.so_text, v.so_fokus, t("ui.soc.platzhalter"), 280) { v.so_fokus = false; }
    let toene: Vec<&str> = crate::social::TOENE.iter().map(|x| t(&format!("ui.soc.ton.{x}"))).collect();
    if let Some(i) = ui.segment(Rect::new(comp.x + 16.0, comp.y + 100.0, comp.w - 180.0, 32.0), &toene, v.so_ton) { v.so_ton = i; }
    // gallery photo picker: cycle through the newest pictures
    let foto_label = match v.so_foto.and_then(|i| c.ingame_bilder.get(i)) {
        Some(b) => format!("{}: {} – {}", t("ui.soc.galerie_foto"),
            c.world.clubs.get(b.h).map(|x| x.short.as_str()).unwrap_or("?"),
            c.world.clubs.get(b.a).map(|x| x.short.as_str()).unwrap_or("?")),
        None => t("ui.soc.kein_foto").to_string(),
    };
    if ui.button(Rect::new(comp.x + comp.w - 332.0, comp.y + 100.0, 196.0, 32.0), &ui.fit(&foto_label, 14.0, 184.0), false) {
        v.so_foto = match v.so_foto {
            None if !c.ingame_bilder.is_empty() => Some(c.ingame_bilder.len() - 1),
            Some(0) => None,
            Some(i) => Some(i - 1),
            None => None,
        };
    }
    if ui.button(Rect::new(comp.x + comp.w - 128.0, comp.y + 100.0, 112.0, 32.0), t("ui.soc.posten"), true) {
        let ton = crate::social::TOENE[v.so_ton.min(3)];
        match c.social_posten(&v.so_text.clone(), ton, v.so_foto) {
            Ok(m) => { v.so_text.clear(); v.so_foto = None; v.toast = Some((m, get_time() as f32, true)); }
            Err(e) => v.toast = Some((e, get_time() as f32, false)),
        }
    }

    // feed
    let ra = Rect::new(ganz.x, ganz.y + 160.0, feed_w, ganz.h - 160.0);
    let sr = bereich(ui, v, ra);
    let mut y = ra.y - sr;
    if c.social.beitraege.is_empty() { ui.empty(ra, t("ui.soc.feed_leer")); }
    let beitraege = c.social.beitraege.clone();
    for b in beitraege.iter().take(60) {
        let k = c.social_konto(&b.autor).cloned().unwrap_or_default();
        let zeilen = ui.wrap(&b.text, 15.0, ra.w - 92.0);
        let foto_h = if b.foto.is_some() { (ra.w - 92.0) * 9.0 / 16.0 + 8.0 } else { 0.0 };
        let ereignis = c.social.ereignisse.iter().find(|e| e.beitrag == b.id && !e.erledigt).cloned();
        let h = 64.0 + zeilen.len() as f32 * 20.0 + foto_h + b.kommentare.len() as f32 * 20.0 + 76.0
            + if ereignis.is_some() { 76.0 } else { 0.0 };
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
                match c.social_folgen(&k.id) { Ok(m) => v.toast = Some((m, get_time() as f32, true)), Err(e) => v.toast = Some((e, get_time() as f32, false)) }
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
            match c.social_like(b.id) { Ok(m) => v.toast = Some((m, get_time() as f32, true)), Err(e) => v.toast = Some((e, get_time() as f32, false)) }
        }
        ty += 42.0;
        // an open incident (stage 3): answer it right under the post
        if let Some(ev) = &ereignis {
            ui.text_semi(t("ui.soc.ev.offen"), r.x + 62.0, ty + 6.0, 14.0, Theme::text());
            ty += 24.0;
            let optionen = Career::ereignis_optionen(&ev.art);
            let bw = (r.w - 92.0 - (optionen.len() - 1) as f32 * 8.0) / optionen.len() as f32;
            for (i, (key, label)) in optionen.iter().enumerate() {
                if ui.button(Rect::new(r.x + 62.0 + i as f32 * (bw + 8.0), ty, bw, 32.0), &ui.fit(label, 13.0, bw - 12.0), i == 0) {
                    match c.social_ereignis_antworten(ev.id, key) {
                        Ok(m) => v.toast = Some((m, get_time() as f32, true)),
                        Err(e) => v.toast = Some((e, get_time() as f32, false)),
                    }
                }
            }
            ty += 44.0;
        }
        for kom in &b.kommentare {
            let ak = c.social_konto(&kom.autor).cloned().unwrap_or_default();
            ui.text(&ui.fit(&format!("{}  {}", ak.name, kom.text), 13.0, r.w - 92.0), r.x + 62.0, ty, 13.0, Theme::text2());
            ty += 20.0;
        }
        let antwort_feld = Rect::new(r.x + 62.0, ty + 2.0, r.w - 200.0, 30.0);
        if ui.hit(antwort_feld) { v.so_antwort.0 = Some(b.id); v.so_fokus = false; }
        let offen = v.so_antwort.0 == Some(b.id);
        let mut text = if offen { v.so_antwort.1.clone() } else { String::new() };
        if ui.input_max(antwort_feld, &mut text, offen, t("ui.soc.antwort_platzhalter"), 200) {
            match c.social_antworten(b.id, &text) {
                Ok(m) => { v.so_antwort = (None, String::new()); v.toast = Some((m, get_time() as f32, true)); }
                Err(e) => v.toast = Some((e, get_time() as f32, false)),
            }
        } else if offen { v.so_antwort.1 = text; }
        if ui.button(Rect::new(r.x + r.w - 124.0, ty + 2.0, 108.0, 30.0), t("ui.soc.antworten"), false) {
            let text = if offen { v.so_antwort.1.clone() } else { String::new() };
            match c.social_antworten(b.id, &text) {
                Ok(m) => { v.so_antwort = (None, String::new()); v.toast = Some((m, get_time() as f32, true)); }
                Err(e) => v.toast = Some((e, get_time() as f32, false)),
            }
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
            match c.social_folgen(&k.id) { Ok(m) => v.toast = Some((m, get_time() as f32, true)), Err(e) => v.toast = Some((e, get_time() as f32, false)) }
        }
        ky += 52.0;
    }
    bereich_ende(sa, sr2, ky + 12.0);
}

/// Round initial badge in the account colour (players/clubs keep their own
/// pictures on the phone; the desktop feed stays light).
fn avatar(ui: &mut Ui, x: f32, y: f32, r: f32, k: &crate::social::Konto) {
    draw_circle(x + r, y + r, r, hex(k.farbe & 0xffffff));
    let ini: String = k.name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase();
    ui.text_center(&ini, x + r, y + r + r * 0.36, r * 0.95, WHITE);
}
