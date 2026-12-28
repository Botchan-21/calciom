use super::*;
use crate::wertung::Wahl;

// ---------------------------------------------------------------- Player comparison by CalcioM (Fabian 04.12.)
// Feature spielervergleich (on in new careers): squad, scouting, market and profile sort and filter by one ability, an
// ability group or a player type. A row of choices above the list; the strength column then shows the chosen value.

/// The feature is on.
pub(super) fn vg_an(c: &Career) -> bool { c.feature(crate::id("spielervergleich")) }
fn wahl(v: &View) -> Wahl { crate::wertung::wahlen().get(v.vg.0).copied().unwrap_or(Wahl::Gesamt) }
fn typ(v: &View) -> Option<u8> { v.vg.1.checked_sub(1).map(|t| t as u8) }
/// A choice other than the overall is active (the feature on).
pub(super) fn vg_aktiv(v: &View, c: &Career) -> bool { vg_an(c) && wahl(v) != Wahl::Gesamt }
/// The name of a playing style (the game's own list, spielerprofil texts).
pub(super) fn stil_name(s: u8) -> &'static str { tx_liste("spp.stil").get(s as usize).copied().unwrap_or("?") }
/// The name of player type `t` (wertung.toml), and in one sentence what he does on the pitch.
pub(super) fn typ_name(t: u8) -> &'static str { crate::inhalt::t(&format!("ui.typ.{}", crate::wertung::typen_liste()[t as usize].id)) }
pub(super) fn typ_text(t: u8) -> &'static str { crate::inhalt::t(&format!("ui.typ.{}.text", crate::wertung::typen_liste()[t as usize].id)) }
/// The icon of a type.
pub(super) fn typ_symbol(t: u8) -> u8 { crate::wertung::typen_liste()[t as usize].symbol }
/// Shows what type `t` is and how his value in it comes about (drawn last in the frame by rechnung_zeichnen): each ability
/// that counts with its weight.
pub(super) fn rechnung(ui: &Ui, pl: &Player, slot: &str, t: u8) { rechnung_mit(ui, pl, slot, t, false) }
/// `heute`: the abilities with today's form and what it changes (`pl` as the world keeps him, without it). The type value
/// and the note stay the base's.
pub(super) fn rechnung_mit(ui: &Ui, pl: &Player, slot: &str, t: u8, heute: bool) {
    let (wert, roh) = (crate::wertung::typwert(pl, slot, t), crate::wertung::mittel(pl, slot, t));
    let zeilen = zeilen(&pl.attrs, &if heute { crate::world::attrs_mit_zuschlag(pl) } else { pl.attrs.clone() }, crate::wertung::gewichte_cm(slot, t));
    // the mean of the abilities is not the number shown: say how the two belong together
    let hinweis = (crate::wertung::an() && wert.round() != roh.round()).then(|| crate::tf!(if heute { "ui.svg.auf_skala_basis" } else { "ui.svg.auf_skala" }, format!("{roh:.0}"), format!("{wert:.0}")));
    *ui.rechnung.borrow_mut() = Some(crate::ui::Rechnung { symbol: typ_symbol(t), kopf: typ_name(t).to_string(), text: typ_text(t), wert, hinweis, zeilen });
}
/// The lines of `rechnung`, the heaviest ability first: `jetzt` is shown, the change is against `basis`, both in the whole
/// numbers shown (and written into FL27).
fn zeilen(basis: &[f32], jetzt: &[f32], g: &[f32; 25]) -> Vec<(String, f32, f32, f32)> {
    let mut ix: Vec<usize> = (0..jetzt.len()).filter(|&i| g[i] > 0.0).collect();
    ix.sort_by(|a, b| g[*b].total_cmp(&g[*a]));
    ix.into_iter().map(|i| (crate::pesdb::attr_de_t()[i].to_string(), jetzt[i], g[i], jetzt[i].round() - basis[i].round())).collect()
}
/// "+6", "−2"
pub(super) fn vorzeichen(x: f32) -> String { format!("{x:+.0}").replace('-', "−") }
/// The block of `rechnung` at the mouse: the type's icon, name and value on top, what he does, then one line per ability with its name,
/// his value in the usual value colour, today's change, its weight, and a mark green where it lifts the value, red where it pulls
/// it down; the note that the fit is an estimate below.
pub fn rechnung_zeichnen(ui: &Ui) {
    let Some(r) = ui.rechnung.borrow_mut().take() else { return };
    let w = 320.0;
    let text = ui.wrap(r.text, 14.0, w - 24.0);
    let hinweis: Vec<String> = r.hinweis.as_deref().map(|h| ui.wrap(h, 13.0, w - 24.0)).unwrap_or_default();
    let fuss = ui.wrap(crate::inhalt::t("ui.svg.einschaetzung"), 12.0, w - 24.0);
    let h = 44.0 + text.len() as f32 * 18.0 + 4.0 + hinweis.len() as f32 * 17.0 + 22.0 + r.zeilen.len() as f32 * 20.0 + 8.0 + fuss.len() as f32 * 15.0 + 8.0;
    let x = (ui.mouse.x + 14.0).min(crate::ui::breite() - w - 4.0);
    let y = (ui.mouse.y + 22.0).min(crate::ui::hoehe() - h - 4.0).max(4.0);
    rrect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 10.0, Theme::schatten());
    rrect(x, y, w, h, 8.0, Theme::flaeche());
    rrect_line(x, y, w, h, 8.0, Theme::akzent());
    rollen_icon(r.symbol, x + 22.0, y + 22.0, Theme::akzent());
    let (kopf, g, _) = ui.zweizeilig(&r.kopf, 16.0, w - 98.0);
    for (i, l) in kopf.iter().enumerate() { ui.text_semi(l, x + 40.0, y + 22.0 + g * 0.35 + (i as f32 - (kopf.len() - 1) as f32 / 2.0) * g * 1.15, g, Theme::text()); }
    ui.pill(x + w - 34.0, y + 22.0, r.wert, 38.0);
    let mut yy = y + 44.0;
    for z in &text { ui.text(z, x + 12.0, yy + 12.0, 14.0, Theme::text2()); yy += 18.0; }
    yy += 4.0;
    for z in &hinweis { ui.text(z, x + 12.0, yy + 12.0, 13.0, Theme::achtung()); yy += 17.0; }
    ui.text(&ui.fit(crate::inhalt::t("ui.svg.rechnung"), 12.0, w - 24.0), x + 12.0, yy + 14.0, 12.0, Theme::gedaempft());
    yy += 22.0;
    let schnitt: f32 = r.zeilen.iter().map(|z| z.1 * z.2).sum();
    for (name, v, g, d) in &r.zeilen {
        let hoch = *v >= schnitt;
        draw_rectangle(x + 12.0, yy + 4.0, 3.0, 14.0, if hoch { Theme::gut() } else { Theme::problem() });
        ui.text(&ui.fit(name, 14.0, 150.0), x + 22.0, yy + 16.0, 14.0, Theme::text());
        ui.wert_rechts(*v, x + 200.0, yy + 16.0, 14.0);
        if *d != 0.0 { ui.text(&vorzeichen(*d), x + 204.0, yy + 15.0, 12.0, if *d > 0.0 { Theme::gut() } else { Theme::problem() }); }
        ui.text_right(&format!("{:.0} %", g * 100.0), x + 272.0, yy + 16.0, 13.0, Theme::text2()); // roh
        ui.text_right(if hoch { "+" } else { "−" }, x + w - 12.0, yy + 16.0, 15.0, if hoch { Theme::gut() } else { Theme::problem() }); // roh
        yy += 20.0;
    }
    yy += 8.0;
    for z in &fuss { ui.text(z, x + 12.0, yy + 11.0, 12.0, Theme::gedaempft()); yy += 15.0; }
}
/// The name of a choice.
fn wahl_name(w: Wahl) -> String {
    match w {
        Wahl::Gesamt => crate::inhalt::t("ui.svg.gesamt").into(),
        Wahl::Gruppe(g) => crate::inhalt::t(&format!("ui.svg.gruppe.{}", crate::wertung::wertegruppen()[g].0)).into(),
        Wahl::Typ => crate::inhalt::t("ui.svg.typ").into(),
        Wahl::Wert(i) => crate::pesdb::attr_de_t()[i].into(),
    }
}
/// The value of player `p` under the current choice and the type it belongs to; None: not known or not his type.
pub(super) fn vg_wert(v: &View, c: &Career, p: usize) -> Option<(f32, Option<u8>)> {
    crate::wertung::vergleichswert(&c.world.players[p], &bekannte_werte(c, p), wahl(v), typ(v))
}
/// The sort key of player `p` (higher first, grouped by type, unknown last).
pub(super) fn vg_sort(v: &View, c: &Career, p: usize) -> Sk { Sk::N(crate::wertung::sortwert(vg_wert(v, c, p))) }
/// Keeps who is a chosen type and reaches the minimum (unknown values do not reach it). Someone whose abilities are not all
/// known stays with a "?" when his positions allow the type, whatever he is: else the filter would tell.
pub(super) fn vg_filtern(v: &View, c: &Career, liste: &mut Vec<usize>) {
    if !vg_aktiv(v, c) { return; }
    if let (Wahl::Typ, Some(t)) = (wahl(v), typ(v)) { liste.retain(|&p| { let pl = &c.world.players[p]; if bekannte_werte(c, p).iter().all(|&b| b) { crate::wertung::hat_typ(pl, t) } else { crate::wertung::typ_platz(pl, t).is_some() } }); }
    if v.vg.2 > 0 { liste.retain(|&p| vg_wert(v, c, p).is_some_and(|x| x.0.round() >= v.vg.2 as f32)); }
}
/// The head of the strength column: the chosen value while one is active.
/// `breite`: room up to the next column (a long name is shortened, the arrow of the sorting still fits).
pub(super) fn vg_kopf(ui: &Ui, v: &View, c: &Career, sonst: &'static str, breite: f32) -> String { if vg_aktiv(v, c) { ui.fit(&wahl_name(wahl(v)), 14.0, breite - 22.0) } else { sonst.into() } }
/// The cell of the strength column for the chosen value: a pill (a "?" while unknown), the type's icon beside it for
/// the player type, with the name where it fits whole; the mouse shows the whole name. `breite`: room right of the pill for the name.
pub(super) fn vg_zelle(ui: &Ui, v: &View, c: &Career, p: usize, cx: f32, cy: f32, breite: f32) {
    match vg_wert(v, c, p) {
        None => ui.text_center("?", cx, cy + 6.0, 16.0, Theme::gedaempft()),
        Some((w, r)) => {
            ui.pill(cx, cy, w, 38.0);
            let (pl, Some(t)) = (&c.world.players[p], r) else { return };
            rollen_icon(typ_symbol(t), cx + 30.0, cy, Theme::teil(&pl.pos));
            if ui.fit(typ_name(t), 11.0, breite - 18.0) == typ_name(t) { ui.text(typ_name(t), cx + 41.0, cy + 4.0, 11.0, Theme::text2()); }
            if ui.info(Rect::new(cx - 19.0, cy - 11.0, 42.0 + breite, 22.0)) { rechnung(ui, pl, crate::wertung::typ_platz(pl, t).unwrap_or(&pl.pos), t); }
        }
    }
}
/// A small drawn icon for each playing style and player type (the fonts have none), centred at (x, y), about 14 px: the area's shape
/// (goal, shield, diamond, circle, wing, target) and a mark for the way he plays. 0 (balanced): a dashed circle.
pub(super) fn rollen_icon(stil: u8, x: f32, y: f32, c: Color) {
    let l = |a: f32, b: f32, d: f32, e: f32| draw_line(x + a, y + b, x + d, y + e, 1.6, c);
    let k = |a: f32, b: f32, r: f32| draw_circle_lines(x + a, y + b, r, 1.6, c);
    let punkt = |a: f32, b: f32| draw_circle(x + a, y + b, 2.2, c);
    let pfeil = |a: f32, unten: f32, oben: f32| { l(a, unten, a, oben); l(a - 2.5, oben + 2.5, a, oben); l(a + 2.5, oben + 2.5, a, oben); };
    let tor = || { l(-7.0, 6.0, -7.0, -5.0); l(-7.0, -5.0, 7.0, -5.0); l(7.0, -5.0, 7.0, 6.0); };
    let schild = || { l(-6.0, -6.0, 6.0, -6.0); l(-6.0, -6.0, -6.0, 1.0); l(6.0, -6.0, 6.0, 1.0); l(-6.0, 1.0, 0.0, 7.0); l(6.0, 1.0, 0.0, 7.0); };
    let halb = || { l(-7.0, -6.0, -2.0, -6.0); l(-7.0, -6.0, -7.0, 1.0); l(-7.0, 1.0, -4.5, 5.0); };
    let raute = || { l(0.0, -7.0, 7.0, 0.0); l(7.0, 0.0, 0.0, 7.0); l(0.0, 7.0, -7.0, 0.0); l(-7.0, 0.0, 0.0, -7.0); };
    let kreuz = |r: f32| { l(-r, -r, r, r); l(-r, r, r, -r); };
    match stil {
        17 => { tor(); punkt(0.0, 1.5); }
        16 => { tor(); pfeil(0.0, 6.0, -6.0); }
        15 => { schild(); pfeil(0.0, 3.0, -3.5); }
        9 => { schild(); kreuz(2.5); }
        10 => { schild(); pfeil(-2.0, 3.0, -3.5); pfeil(2.0, 3.0, -3.5); }
        12 => { halb(); l(1.0, 0.0, 7.0, 0.0); }
        11 => { halb(); pfeil(4.0, 6.0, -6.0); }
        21 => { halb(); k(4.0, 0.0, 3.5); draw_circle(x + 4.0, y, 1.2, c); }
        8 => { raute(); l(-3.5, 0.0, 3.5, 0.0); }
        20 => { raute(); pfeil(0.0, 3.0, -3.5); }
        7 => { l(0.0, -7.0, 0.0, 7.0); l(-3.0, -4.0, 0.0, -7.0); l(3.0, -4.0, 0.0, -7.0); l(-3.0, 4.0, 0.0, 7.0); l(3.0, 4.0, 0.0, 7.0); }
        14 => { k(0.0, 1.0, 6.0); l(0.0, 1.0, 5.0, -6.0); l(2.0, -6.0, 5.0, -6.0); l(5.0, -6.0, 5.0, -3.0); }
        5 => { k(0.0, 0.0, 7.0); l(-3.5, -3.0, -3.5, 3.5); k(2.5, 0.0, 2.6); }
        6 => { raute(); punkt(0.0, -2.0); }
        4 => { l(-6.0, -7.0, -6.0, 7.0); l(-3.0, 5.0, 5.0, -3.0); l(1.0, -3.0, 5.0, -3.0); l(5.0, -3.0, 5.0, 1.0); }
        18 => { l(-6.0, -7.0, -6.0, 7.0); l(-2.0, 4.0, 1.0, 0.0); l(1.0, 0.0, 4.0, 4.0); l(4.0, 4.0, 7.0, 0.0); l(-2.0, -2.0, 1.0, -6.0); l(1.0, -6.0, 4.0, -2.0); }
        19 => { l(-6.0, -7.0, -6.0, 7.0); l(-3.0, 5.0, 0.0, -3.0); l(0.0, -3.0, 4.0, -6.0); l(3.0, -1.0, 7.0, -1.0); l(3.0, -1.0, 3.0, 6.0); l(7.0, -1.0, 7.0, 6.0); }
        1 => { k(0.0, 0.0, 6.5); k(0.0, 0.0, 2.8); draw_circle(x, y, 1.2, c); }
        2 => { l(-5.0, -7.0, -5.0, -1.0); l(-5.0, 3.0, -5.0, 7.0); l(5.0, -7.0, 5.0, -1.0); l(5.0, 3.0, 5.0, 7.0); pfeil(0.0, 7.0, -7.0); }
        3 => { l(-7.0, -5.0, 7.0, -5.0); l(-7.0, -5.0, -7.0, 5.0); l(7.0, -5.0, 7.0, 5.0); l(-7.0, 5.0, 7.0, 5.0); punkt(0.0, 0.0); }
        13 => { k(0.0, -4.0, 3.0); l(0.0, -1.0, 0.0, 7.0); l(-6.0, 7.0, 6.0, 7.0); }
        // only for player types
        22 => { tor(); k(0.0, 1.5, 3.2); }
        23 => { schild(); l(0.0, -3.5, 0.0, 3.0); l(-2.5, 0.5, 0.0, 3.0); l(2.5, 0.5, 0.0, 3.0); }
        24 => schild(),
        25 => { halb(); l(7.0, 0.0, -1.0, 0.0); l(1.5, -2.5, -1.0, 0.0); l(1.5, 2.5, -1.0, 0.0); }
        26 => { raute(); kreuz(2.2); }
        27 => raute(),
        28 => { k(0.0, 0.0, 6.5); l(-3.5, 0.0, 3.5, 0.0); l(0.0, -3.5, 0.0, 3.5); }
        29 => { k(0.0, 0.0, 6.5); l(0.0, -3.5, 0.0, 3.0); l(-2.5, 0.5, 0.0, 3.0); l(2.5, 0.5, 0.0, 3.0); }
        30 => { for a in [-5.0, -0.5, 4.0] { l(a - 2.0, 3.0, a, -3.0 + 1.0); l(a + 2.0, 3.0, a, -3.0 + 1.0); } l(-7.0, 6.5, 7.0, 6.5); }
        _ => { for n in 0..8 { let a = n as f32 * std::f32::consts::FRAC_PI_4; let (s0, c0) = a.sin_cos(); let (s1, c1) = (a + 0.45).sin_cos(); l(c0 * 6.5, s0 * 6.5, c1 * 6.5, s1 * 6.5); } }
    }
}
/// The type shown beside a player: the chosen one when he is it, else his best; None while his values are not all known.
pub(super) fn vg_typ(v: &View, c: &Career, p: usize) -> Option<u8> {
    let pl = &c.world.players[p];
    if !bekannte_werte(c, p).iter().all(|&b| b) { return None; }
    typ(v).filter(|&t| crate::wertung::hat_typ(pl, t)).or_else(|| crate::wertung::typen(pl, &pl.pos).first().copied())
}
/// The icon of his type at (x, y), in his position's colour; the mouse shows what it is and how the value comes about.
pub(super) fn vg_typ_zeichen(ui: &Ui, v: &View, c: &Career, p: usize, x: f32, y: f32) {
    let Some(t) = vg_typ(v, c, p) else { return };
    let pl = &c.world.players[p];
    rollen_icon(typ_symbol(t), x, y, Theme::teil(&pl.pos));
    if ui.info(Rect::new(x - 9.0, y - 9.0, 18.0, 18.0)) { rechnung(ui, pl, crate::wertung::typ_platz(pl, t).unwrap_or(&pl.pos), t); }
}
/// Room a position tag takes (ui.pos_tag), to put the type's icon right after it.
pub(super) fn pos_breite(ui: &Ui, pos: &str) -> f32 { ui.measure_semi(pos, 13.0) + 10.0 }
/// The row of choices at (x, y): the value, the type (for the player type only); give them to auswahl_vorher/zeichnen.
pub(super) fn vg_felder(v: &View, x: f32, y: f32) -> Vec<Auswahl> {
    let mut f = vec![Auswahl { r: Rect::new(x, y, 230.0, 36.0), titel: crate::inhalt::t("ui.svg.vergleich").into(), items: crate::wertung::wahlen().into_iter().map(|w| wahl_name(w)).collect(), sel: v.vg.0 }];
    if wahl(v) == Wahl::Typ {
        let items = std::iter::once(crate::inhalt::t("ui.svg.bester_typ").to_string()).chain((0..crate::wertung::typen_liste().len()).map(|t| typ_name(t as u8).to_string())).collect();
        f.push(Auswahl { r: Rect::new(x + 238.0, y, 200.0, 36.0), titel: crate::inhalt::t("ui.svg.typ").into(), items, sel: v.vg.1 });
    }
    f
}
/// A choice in field `f` of vg_felder: the list `liste` then sorts by its strength column `spalte`, highest first.
pub(super) fn vg_setzen(v: &mut View, f: usize, i: usize, liste: u8, spalte: usize) {
    if f == 0 { v.vg.0 = i; if wahl(v) != Wahl::Typ { v.vg.1 = 0; } } else { v.vg.1 = i; }
    if wahl(v) == Wahl::Gesamt { v.vg.2 = 0; v.sortierung.remove(&liste); } else { v.sortierung.insert(liste, (spalte, false)); }
    v.scroll = 0.0;
    v.scrolls.clear();
}
/// Right of the fields (from x): the minimum as a slider while a value is chosen, and the note that a type is an estimate.
pub(super) fn vg_minimum(ui: &mut Ui, v: &mut View, c: &Career, x: f32, y: f32, bis: f32) {
    if !vg_aktiv(v, c) { return; }
    let x = x + if wahl(v) == Wahl::Typ { 446.0 } else { 238.0 };
    ui.text(crate::inhalt::t("ui.svg.minimum"), x, y + 14.0, 13.0, Theme::text2());
    let wert = if v.vg.2 == 0 { crate::inhalt::t("ui.svg.egal").to_string() } else { format!("≥ {}", v.vg.2) };
    ui.text_semi(&wert, x, y + 32.0, 15.0, Theme::text());
    let sw = (bis - x - 90.0).clamp(60.0, 220.0);
    if let Some(n) = ui.slider(Rect::new(x + 82.0, y + 12.0, sw, 14.0), v.vg.2 as i32, 0, 99) { v.vg.2 = n as u8; v.scroll = 0.0; v.scrolls.clear(); }
    if wahl(v) == Wahl::Typ && bis - (x + 100.0 + sw) > 80.0 { ui.text_passend(crate::inhalt::t("ui.svg.einschaetzung"), x + 100.0 + sw, y + 23.0, 12.0, bis - (x + 100.0 + sw), 2, Theme::gedaempft()); }
}

/// Profile: the types that describe him with what they mean, how well he would fit the other types of his positions (an
/// estimate), and the ability groups (0–99); known values only (`kennt`). `pl`: as the world keeps him, so today's form does not
/// change his type; `heute`: with the form in his abilities, for the groups. Returns the y below.
pub(super) fn vg_profil(ui: &Ui, v: &View, pl: &Player, heute: &Player, kennt: &[bool], x: f32, mut y: f32, w: f32) -> f32 {
    use crate::wertung::{typ_platz, typen, typen_liste, vergleichswert, wertegruppen};
    let zeile = |y: f32, dx: f32, name: &str, wert: Option<f32>, hell: bool| {
        ui.text(&ui.fit(name, 13.0, 170.0 - dx), x + dx, y, 13.0, if hell { Theme::akzent() } else { Theme::text2() });
        match wert {
            Some(w2) => { ui.bar(x + 180.0, y - 8.0, w - 220.0, 7.0, w2 / 99.0, if crate::ui::wert_stufe(w2) == 0 { Theme::text2() } else { Theme::wert(w2) }); ui.wert_rechts(w2, x + w, y, 14.0); }
            None => ui.text_right("?", x + w, y, 14.0, Theme::gedaempft()),
        }
    };
    let farbe = Theme::teil(&pl.pos);
    let wert = |t: u8| vergleichswert(pl, kennt, Wahl::Typ, Some(t)).map(|x| x.0);
    ui.text_semi(crate::inhalt::t("ui.svg.typ"), x, y, 14.0, Theme::text2());
    y += 24.0;
    let seine = if (0..25).all(|i| kennt.get(i) == Some(&true)) { typen(pl, &pl.pos) } else { vec![] };
    if seine.is_empty() { for l in ui.wrap(crate::inhalt::t("ui.svg.typ_unbekannt"), 13.0, w) { ui.text(&l, x, y, 13.0, Theme::gedaempft()); y += 18.0; } }
    for &t in &seine {
        let oben = y - 16.0;
        rollen_icon(typ_symbol(t), x + 8.0, y - 5.0, farbe);
        ui.text_semi(&ui.fit(typ_name(t), 16.0, w - 60.0), x + 24.0, y, 16.0, Theme::text());
        if let Some(w2) = wert(t) { ui.wert_rechts(w2, x + w, y, 16.0); }
        y += 18.0;
        for l in ui.wrap(typ_text(t), 13.0, w - 24.0) { ui.text(&l, x + 24.0, y, 13.0, Theme::text2()); y += 17.0; }
        if ui.info(Rect::new(x, oben, w, y - 12.0 - oben)) { rechnung(ui, pl, &pl.pos, t); }
        y += 10.0;
    }
    // what else he could be; the order says nothing about someone whose values are not known
    let mut r: Vec<(u8, Option<f32>)> = (0..typen_liste().len() as u8).filter(|t| !seine.contains(t) && typ_platz(pl, *t).is_some()).map(|t| (t, wert(t))).collect();
    r.sort_by(|a, b| b.1.unwrap_or(0.0).total_cmp(&a.1.unwrap_or(0.0)));
    ui.text_semi(crate::inhalt::t("ui.svg.eignung"), x, y, 14.0, Theme::text2());
    y += 22.0;
    for (t, w2) in r {
        rollen_icon(typ_symbol(t), x + 8.0, y - 4.0, farbe);
        zeile(y, 24.0, typ_name(t), w2, typ(v) == Some(t));
        if w2.is_some() && ui.info(Rect::new(x, y - 14.0, w, 20.0)) { rechnung(ui, pl, typ_platz(pl, t).unwrap_or(&pl.pos), t); }
        y += 20.0;
    }
    y += 8.0;
    ui.text_semi(crate::inhalt::t("ui.svg.gruppen_titel"), x, y, 14.0, Theme::text2());
    y += 22.0;
    for g in 0..wertegruppen().len() {
        zeile(y, 0.0, &wahl_name(Wahl::Gruppe(g)), vergleichswert(heute, kennt, Wahl::Gruppe(g), None).map(|x| x.0), wahl(v) == Wahl::Gruppe(g));
        y += 20.0;
    }
    y
}

#[cfg(test)]
mod tests {
    /// Base + change = value shown, for a good and a bad day; nothing on a neutral one or when the form is already in.
    #[test]
    fn rechnung_zeigt_die_werte_von_heute() {
        let mut p = crate::world::testwelt(5).players[0].clone();
        p.pos = "AMF".into(); // roh
        p.attrs = (0..25).map(|i| 60.4 + i as f32).collect();
        (p.morale, p.fit) = (60.0, 100.0);
        let g = crate::wertung::gewichte_cm("AMF", 5); // roh
        for (form, hoch) in [(5.0, 1.0), (-5.0, -1.0), (0.0, 0.0)] {
            p.form = form;
            let heute = crate::world::attrs_mit_zuschlag(&p);
            let z = super::zeilen(&p.attrs, &heute, g);
            assert_eq!(z.len(), g.iter().filter(|x| **x > 0.0).count());
            for (name, v, _, d) in &z {
                let i = (0..25).find(|&i| crate::pesdb::attr_de_t()[i] == name).unwrap();
                assert_eq!((p.attrs[i].round() + d, *v), (heute[i].round(), heute[i]), "{name}");
                assert!(*d == 0.0 || d.signum() == hoch, "{name} {d}");
            }
            assert_eq!(z.iter().any(|x| x.3 != 0.0), hoch != 0.0);
            // the profile hands over a player with the form in his abilities: shown as they are, not raised again
            assert!(super::zeilen(&heute, &heute, g).iter().zip(&z).all(|(a, b)| a.1 == b.1 && a.3 == 0.0));
        }
    }
}
