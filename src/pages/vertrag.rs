use super::*;

/// Contract (Home › Contract): your deal with the club as a drawn sheet of paper — club band, the terms,
/// two signature lines and the club seal — beside the same facts and the three things you can ask for:
/// an extension, a termination, a clause (Career::vertrag_stand / vertrag_aktion).
pub(super) fn vertrag_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    let (klub, gehalt, bis, klauseln) = c.vertrag_stand();
    let klub = if klub.trim().is_empty() { c.club().name.clone() } else { klub };
    let ganz = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let farbe = club_color(c, c.own).0;

    // the sheet, as tall as the page allows and never wider than half of it
    let pw = (ganz.w * 0.46).min(520.0);
    let ph = (pw * 1.34).min(ganz.h);
    let papier = Rect::new(ganz.x + (ganz.w * 0.46 - pw) / 2.0, ganz.y + (ganz.h - ph) / 2.0, pw, ph);
    vertrag_papier(ui, c, papier, &klub, &gehalt, &bis, &klauseln, farbe);

    // the facts and the asks
    let r = Rect::new(ganz.x + ganz.w * 0.46 + 14.0, ganz.y, ganz.w * 0.54 - 14.0, ganz.h);
    ui.card_titled(r, t("reiter.vertrag"), farbe);
    let mut y = r.y + 66.0;
    for (label, wert) in [(t("ui.menu.verein"), klub.as_str()), (t("ui.privat.gehalt"), gehalt.as_str()), (t("ui.kader.kopf.bis"), bis.as_str())] {
        ui.text(label, r.x + 16.0, y, 14.0, Theme::gedaempft());
        ui.title(&ui.fit(wert, 24.0, r.w - 32.0), r.x + 16.0, y + 30.0, 24.0, Theme::text());
        y += 58.0;
    }
    ui.text_semi(t("ui.post.klauseln"), r.x + 16.0, y + 6.0, 15.0, Theme::text());
    y += 30.0;
    if klauseln.is_empty() {
        ui.text(t("ui.vertrag.keine_klauseln"), r.x + 16.0, y + 6.0, 15.0, Theme::text2());
        y += 30.0;
    }
    for k in &klauseln {
        draw_circle(r.x + 22.0, y + 1.0, 3.5, farbe);
        let n = ui.text_passend(k, r.x + 36.0, y + 6.0, 15.0, r.w - 52.0, 2, Theme::text());
        y += 22.0 * n.max(1) as f32 + 6.0;
    }
    // the three asks, anchored to the foot of the card so the clauses keep their room
    let asks = [("extend", t("ui.vertrag.verlaengerung"), true), ("clause", t("ui.vertrag.klausel"), false), ("terminate", t("ui.vertrag.kuendigen"), false)];
    let mut by = (r.y + r.h - 16.0 - asks.len() as f32 * 48.0).max(y + 10.0);
    for (key, label, primaer) in asks {
        if ui.button(Rect::new(r.x + 16.0, by, r.w - 32.0, 40.0), label, primaer) {
            v.vertrag_ergebnis = Some(match c.vertrag_aktion(key) { Ok(m) => (m, true), Err(e) => (e, false) });
        }
        by += 48.0;
    }
    if let Some((text, gut)) = &v.vertrag_ergebnis {
        let col = if *gut { Theme::gut() } else { Theme::problem() };
        draw_rectangle(r.x + 16.0, by + 2.0, 4.0, 40.0, col);
        ui.text_passend(text, r.x + 30.0, by + 18.0, 15.0, r.w - 46.0, 2, col);
    }
}

/// The contract as a picture: paper with the club's band and crest, grey term lines, the real terms in ink,
/// two signatures over their lines and the club seal with its ribbons.
fn vertrag_papier(ui: &mut Ui, c: &Career, p: Rect, klub: &str, gehalt: &str, bis: &str, klauseln: &[String], farbe: Color) {
    let tinte = hex(0x22252a);
    let grau = hex(0xb9b2a2);
    rrect(p.x + 8.0, p.y + 10.0, p.w, p.h, 6.0, alpha(BLACK, 0.28));
    rrect(p.x, p.y, p.w, p.h, 6.0, hex(0xf7f3e8));
    // the folded corner
    draw_triangle(vec2(p.x + p.w - 34.0, p.y), vec2(p.x + p.w, p.y + 34.0), vec2(p.x + p.w - 34.0, p.y + 34.0), hex(0xe6dfcd));
    draw_triangle(vec2(p.x + p.w - 34.0, p.y), vec2(p.x + p.w, p.y + 34.0), vec2(p.x + p.w, p.y), Theme::grund());
    // club band and crest
    draw_rectangle(p.x, p.y, p.w, 54.0, farbe);
    draw_rectangle(p.x, p.y + 54.0, p.w, 4.0, hex(0xc9a227));
    ui.club_crest(p.x + 38.0, p.y + 27.0, 19.0, c.club().id, farbe, &c.club().short);
    ui.title(&ui.fit(klub, 24.0, p.w - 110.0), p.x + 68.0, p.y + 36.0, 24.0, crate::ui::on(farbe));
    let mx = p.x + 34.0;
    let mw = p.w - 68.0;
    ui.title_center(crate::inhalt::t("reiter.vertrag"), p.x + p.w / 2.0, p.y + 104.0, 30.0, tinte);
    draw_line(p.x + p.w / 2.0 - 60.0, p.y + 118.0, p.x + p.w / 2.0 + 60.0, p.y + 118.0, 2.0, hex(0xc9a227));
    // the terms in ink, the small print as grey lines under them
    let mut y = p.y + 152.0;
    for (label, wert) in [(crate::inhalt::t("ui.privat.gehalt"), gehalt), (crate::inhalt::t("ui.kader.kopf.bis"), bis)] {
        ui.text(label, mx, y, 13.0, hex(0x7a7466));
        ui.text_semi(&ui.fit(wert, 19.0, mw), mx, y + 24.0, 19.0, tinte);
        y += 52.0;
    }
    if !klauseln.is_empty() {
        ui.text(crate::inhalt::t("ui.post.klauseln"), mx, y, 13.0, hex(0x7a7466));
        y += 22.0;
        for k in klauseln.iter().take(4) {
            ui.text(&ui.fit(&format!("· {k}"), 15.0, mw), mx, y, 15.0, tinte);
            y += 22.0;
        }
        y += 6.0;
    }
    let fuss = p.y + p.h - 118.0;
    while y < fuss - 14.0 {
        draw_rectangle(mx, y, mw * (0.72 + 0.28 * ((y as i32 / 17) % 3) as f32 / 2.0), 5.0, alpha(grau, 0.55));
        y += 17.0;
    }
    // signatures: a flourish over each line, coach left, club right
    for (i, name) in [&c.coach, &klub.to_string()].iter().enumerate() {
        let sx = mx + i as f32 * (mw / 2.0 + 8.0);
        let sw = mw / 2.0 - 16.0;
        let sy = p.y + p.h - 64.0;
        let mut px = sx + 6.0;
        let mut py = sy - 14.0;
        for k in 1..=14 {
            let nx = sx + 6.0 + (sw - 20.0) * k as f32 / 14.0;
            let ny = sy - 14.0 - (k as f32 * 1.7).sin().abs() * 13.0 + (k as f32 * 0.9).cos() * 4.0;
            draw_line(px, py, nx, ny, 2.0, hex(0x2b3a67));
            (px, py) = (nx, ny);
        }
        draw_line(sx, sy, sx + sw, sy, 1.5, tinte);
        ui.text(&ui.fit(name, 13.0, sw), sx, sy + 20.0, 13.0, hex(0x7a7466));
    }
    // the seal over the club's signature, ribbons below it
    let (zx, zy, zr) = (p.x + p.w - 74.0, p.y + p.h - 104.0, 30.0);
    draw_triangle(vec2(zx - 12.0, zy + zr - 6.0), vec2(zx - 2.0, zy + zr - 6.0), vec2(zx - 16.0, zy + zr + 30.0), farbe);
    draw_triangle(vec2(zx + 2.0, zy + zr - 6.0), vec2(zx + 12.0, zy + zr - 6.0), vec2(zx + 16.0, zy + zr + 30.0), hex(0xc9a227));
    draw_circle(zx, zy, zr, farbe);
    draw_circle_lines(zx, zy, zr - 5.0, 2.0, alpha(WHITE, 0.75));
    ui.club_crest(zx, zy, zr - 11.0, c.club().id, farbe, &c.club().short);
}
