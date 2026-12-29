use super::*;

/// Contract (Home › Contract): the whole page is the contract paper — club
/// band, the terms, the seal, and your signature drawn with the mouse
/// (stored in the save; a new deal asks again). The actions sit in one row
/// under the paper, left to right.
pub(super) fn vertrag_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let (klub, gehalt, bis, klauseln) = c.vertrag_stand();
    let klub = if klub.trim().is_empty() { c.club().name.clone() } else { klub };
    let ganz = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let farbe = club_color(c, c.own).0;
    if v.signatur.is_empty() && !c.geschehen.unterschrift.is_empty() {
        v.signatur = c.geschehen.unterschrift.clone();
    }
    // the paper fills the page; one action row under it
    let papier = Rect::new(ganz.x, ganz.y, ganz.w, (ganz.h - 64.0).max(200.0));
    vertrag_papier(ui, v, c, papier, &klub, &gehalt, &bis, &klauseln, farbe);
    let aktionen: Vec<(&str, String, bool)> = vec![
        ("sign", crate::ereignisse::tt("✍ Sign contract", "✍ Vertrag unterschreiben").into(), true),
        ("clear", crate::ereignisse::tt("Clear signature", "Unterschrift löschen").into(), false),
        ("extend", crate::inhalt::t("ui.vertrag.verlaengerung").into(), false),
        ("clause", crate::inhalt::t("ui.vertrag.klausel").into(), false),
        ("terminate", crate::inhalt::t("ui.vertrag.kuendigen").into(), false),
    ];
    let bw = (ganz.w - (aktionen.len() - 1) as f32 * 10.0) / aktionen.len() as f32;
    for (i, (key, label, primaer)) in aktionen.iter().enumerate() {
        let r = Rect::new(ganz.x + i as f32 * (bw + 10.0), ganz.y + ganz.h - 52.0, bw, 44.0);
        if ui.button(r, &ui.fit(label, 15.0, bw - 18.0), *primaer) {
            v.vertrag_ergebnis = Some(match *key {
                "sign" => match c.vertrag_unterschreiben(v.signatur.clone()) {
                    Ok(m) => (m, true), Err(e) => (e, false) },
                "clear" => { v.signatur.clear(); (crate::ereignisse::tt(
                    "Draw your signature on the paper.", "Zeichnen Sie Ihre Unterschrift aufs Papier.").into(), true) }
                _ => match c.vertrag_aktion(key) { Ok(m) => (m, true), Err(e) => (e, false) },
            });
        }
    }
    if let Some((text, gut)) = &v.vertrag_ergebnis {
        let col = if *gut { Theme::gut() } else { Theme::problem() };
        ui.text(&ui.fit(text, 14.0, ganz.w - 20.0), ganz.x + 4.0, ganz.y + ganz.h - 58.0, 14.0, col);
    }
}

/// The contract as a picture: paper with the club's band and crest, grey term lines, the real terms in ink,
/// two signatures over their lines and the club seal with its ribbons.
fn vertrag_papier(ui: &mut Ui, v: &mut View, c: &Career, p: Rect, klub: &str, gehalt: &str, bis: &str, klauseln: &[String], farbe: Color) {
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
    // signatures: yours is drawn with the mouse on the left line (stored in
    // the save), the club's flourish and seal stand on the right
    {
        let (sx, sw, sy) = (mx, mw / 2.0 - 16.0, p.y + p.h - 64.0);
        let feld = Rect::new(sx, sy - 58.0, sw, 58.0);
        rrect(feld.x, feld.y, feld.w, feld.h, 4.0, alpha(WHITE, 0.45));
        if is_mouse_button_pressed(MouseButton::Left) && feld.contains(ui.mouse) {
            v.signatur.push(vec![((ui.mouse.x - feld.x) / feld.w, (ui.mouse.y - feld.y) / feld.h)]);
            v.signatur_aktiv = true;
        }
        if v.signatur_aktiv && is_mouse_button_down(MouseButton::Left) {
            let punkt = (((ui.mouse.x - feld.x) / feld.w).clamp(0.0, 1.0),
                         ((ui.mouse.y - feld.y) / feld.h).clamp(0.0, 1.0));
            if let Some(strich) = v.signatur.last_mut() {
                if strich.last().map(|q| (q.0 - punkt.0).abs() + (q.1 - punkt.1).abs() > 0.004).unwrap_or(true) {
                    strich.push(punkt);
                }
            }
        }
        if !is_mouse_button_down(MouseButton::Left) { v.signatur_aktiv = false; }
        if v.signatur.is_empty() {
            ui.text(crate::ereignisse::tt("✍ sign here with the mouse", "✍ hier mit der Maus unterschreiben"),
                feld.x + 10.0, feld.y + feld.h / 2.0 + 5.0, 14.0, hex(0x9a927e));
        }
        for strich in &v.signatur {
            for paar in strich.windows(2) {
                draw_line(feld.x + paar[0].0 * feld.w, feld.y + paar[0].1 * feld.h,
                          feld.x + paar[1].0 * feld.w, feld.y + paar[1].1 * feld.h, 2.2, hex(0x1d2f6e));
            }
        }
        draw_line(sx, sy, sx + sw, sy, 1.5, tinte);
        ui.text(&ui.fit(&format!("{} · {}", c.coach,
            if c.vertrag_signiert() { crate::ereignisse::tt("signed ✓", "unterschrieben ✓") }
            else { crate::ereignisse::tt("manager", "Trainer") }), 13.0, sw),
            sx, sy + 20.0, 13.0, hex(0x7a7466));
    }
    {
        let (sx, sw, sy) = (mx + mw / 2.0 + 8.0, mw / 2.0 - 16.0, p.y + p.h - 64.0);
        let mut px = sx + 6.0;
        let mut py = sy - 14.0;
        for k in 1..=14 {
            let nx = sx + 6.0 + (sw - 20.0) * k as f32 / 14.0;
            let ny = sy - 14.0 - (k as f32 * 1.7).sin().abs() * 13.0 + (k as f32 * 0.9).cos() * 4.0;
            draw_line(px, py, nx, ny, 2.0, hex(0x2b3a67));
            (px, py) = (nx, ny);
        }
        draw_line(sx, sy, sx + sw, sy, 1.5, tinte);
        ui.text(&ui.fit(klub, 13.0, sw), sx, sy + 20.0, 13.0, hex(0x7a7466));
    }
    // the seal over the club's signature, ribbons below it
    let (zx, zy, zr) = (p.x + p.w - 74.0, p.y + p.h - 104.0, 30.0);
    draw_triangle(vec2(zx - 12.0, zy + zr - 6.0), vec2(zx - 2.0, zy + zr - 6.0), vec2(zx - 16.0, zy + zr + 30.0), farbe);
    draw_triangle(vec2(zx + 2.0, zy + zr - 6.0), vec2(zx + 12.0, zy + zr - 6.0), vec2(zx + 16.0, zy + zr + 30.0), hex(0xc9a227));
    draw_circle(zx, zy, zr, farbe);
    draw_circle_lines(zx, zy, zr - 5.0, 2.0, alpha(WHITE, 0.75));
    ui.club_crest(zx, zy, zr - 11.0, c.club().id, farbe, &c.club().short);
}
