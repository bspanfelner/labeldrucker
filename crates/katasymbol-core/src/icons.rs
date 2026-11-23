//! Pictograms: the bundled Font Awesome 4.7 font (SIL OFL 1.1, see
//! `assets/FONT-AWESOME-LICENSE.txt`) plus hand-drawn ones from
//! [`crate::pictos`] (screws, nuts, fixings), grouped for a picker.

use crate::draw::{Canvas, Rect};
use crate::{pictos, text};
use ab_glyph::{Font, FontRef};

/// Font Awesome 4.7 (`fontawesome-webfont.ttf`).
pub const FONT_DATA: &[u8] = include_bytes!("../assets/fontawesome-webfont.ttf");

/// The user's own pictures as icons live on code points from here (plane
/// 15 private use), one per picture id.
pub const CUSTOM_FIRST: u32 = 0xF0000;

/// The code point for the user's picture `id`.
pub fn custom(id: u32) -> char {
    char::from_u32(CUSTOM_FIRST + id.min(0xFFFD)).unwrap_or('\u{F0000}')
}

/// The picture id behind a custom icon code point.
pub fn custom_id(ch: char) -> Option<u32> {
    (ch as u32).checked_sub(CUSTOM_FIRST).filter(|&i| i <= 0xFFFD)
}

/// The bundled icon font.
pub fn font() -> FontRef<'static> {
    FontRef::try_from_slice(FONT_DATA).expect("bundled icon font is valid")
}

#[derive(Debug, Clone, Copy)]
pub struct Icon {
    pub ch: char,
    pub name: &'static str,
}

#[derive(Debug, Clone)]
pub struct Group {
    pub name: &'static str,
    pub icons: Vec<Icon>,
}

macro_rules! icons {
    ($($c:literal $n:literal),* $(,)?) => { &[$(Icon { ch: $c, name: $n }),*] };
}

/// Font Awesome groups.
pub const FA_GROUPS: &[(&str, &[Icon])] = &[
    ("Hinweise", icons![
        '\u{f071}' "Warnung", '\u{f05a}' "Info", '\u{f06a}' "Achtung", '\u{f059}' "Frage",
        '\u{f00c}' "Haken", '\u{f00d}' "Kreuz", '\u{f058}' "OK", '\u{f057}' "Nein",
        '\u{f05e}' "Verboten", '\u{f0e7}' "Strom", '\u{f06d}' "Feuer", '\u{f2dc}' "Kälte",
        '\u{f043}' "Flüssig", '\u{f023}' "Schloss", '\u{f09c}' "Offen", '\u{f084}' "Schlüssel",
        '\u{f0f3}' "Glocke", '\u{f06e}' "Auge", '\u{f070}' "Privat", '\u{f132}' "Schutz",
        '\u{f134}' "Feuerlöscher", '\u{f0a1}' "Megafon", '\u{f055}' "Plus", '\u{f056}' "Minus",
        '\u{f128}' "Fragezeichen", '\u{f129}' "i", '\u{f12a}' "Ausrufezeichen", '\u{f0a3}' "Siegel",
        '\u{f1e2}' "Bombe", '\u{f1f6}' "Klingel aus", '\u{f1cd}' "Rettungsring", '\u{f140}' "Zielscheibe",
        '\u{f05b}' "Fadenkreuz", '\u{f13e}' "Entriegelt",
    ]),
    ("Haushalt", icons![
        '\u{f015}' "Haus", '\u{f236}' "Bett", '\u{f2cd}' "Bad", '\u{f2cc}' "Dusche",
        '\u{f0eb}' "Licht", '\u{f1e6}' "Stecker", '\u{f1f8}' "Müll", '\u{f1b8}' "Recycling",
        '\u{f2c9}' "Temperatur", '\u{f0c4}' "Schere", '\u{f1fc}' "Pinsel", '\u{f0e9}' "Schirm",
        '\u{f26c}' "Fernseher", '\u{f1e5}' "Fernglas", '\u{f2c2}' "Ausweis", '\u{f0f3}' "Klingel",
        '\u{f249}' "Notizzettel", '\u{f0f2}' "Reisekoffer", '\u{f2b9}' "Adressbuch", '\u{f24e}' "Waage",
        '\u{f250}' "Sanduhr leer", '\u{f1ac}' "Fax", '\u{f2d0}' "Fenster", '\u{f1ea}' "Zeitung",
    ]),
    ("Küche & Vorrat", icons![
        '\u{f0f4}' "Kaffee", '\u{f0f5}' "Besteck", '\u{f1b1}' "Löffel", '\u{f000}' "Glas",
        '\u{f0fc}' "Bier", '\u{f1fd}' "Kuchen", '\u{f094}' "Zitrone", '\u{f06c}' "Kräuter",
        '\u{f07a}' "Einkauf", '\u{f291}' "Korb", '\u{f290}' "Tüte", '\u{f2cb}' "Kühl",
        '\u{f2dc}' "Gefroren", '\u{f06d}' "Scharf", '\u{f254}' "Sanduhr", '\u{f073}' "Datum",
        '\u{f24e}' "Küchenwaage", '\u{f217}' "In den Wagen", '\u{f218}' "Wagen voll", '\u{f250}' "Haltbarkeit",
    ]),
    ("Büro & Ordnung", icons![
        '\u{f02b}' "Etikett", '\u{f02c}' "Etiketten", '\u{f07b}' "Ordner", '\u{f07c}' "Ordner offen",
        '\u{f0f6}' "Dokument", '\u{f15b}' "Datei", '\u{f187}' "Archiv", '\u{f1b2}' "Kiste",
        '\u{f1b3}' "Kisten", '\u{f02d}' "Buch", '\u{f02e}' "Lesezeichen", '\u{f040}' "Stift",
        '\u{f0c6}' "Büroklammer", '\u{f08d}' "Pinnnadel", '\u{f02f}' "Drucker", '\u{f0ea}' "Klemmbrett",
        '\u{f073}' "Kalender", '\u{f017}' "Uhr", '\u{f0b1}' "Koffer", '\u{f0e0}' "Post",
        '\u{f01c}' "Eingang", '\u{f1ec}' "Rechner", '\u{f0d6}' "Geld", '\u{f153}' "Euro",
        '\u{f09d}' "Karte", '\u{f02a}' "Barcode", '\u{f029}' "QR-Code", '\u{f0e8}' "Struktur",
        '\u{f249}' "Notiz", '\u{f24a}' "Notiz leer", '\u{f0ae}' "Aufgaben", '\u{f0ca}' "Liste",
        '\u{f0cb}' "Nummernliste", '\u{f0ce}' "Tabelle", '\u{f2bb}' "Visitenkarte", '\u{f2c1}' "Namensschild",
        '\u{f271}' "Termin neu", '\u{f274}' "Termin erledigt", '\u{f273}' "Termin abgesagt", '\u{f114}' "Ordner leer",
        '\u{f016}' "Blatt", '\u{f003}' "Brief", '\u{f2b6}' "Brief offen", '\u{f1d8}' "Senden",
        '\u{f12d}' "Radierer", '\u{f0c5}' "Kopie",
    ]),
    ("Werkstatt", icons![
        '\u{f0ad}' "Werkzeug", '\u{f013}' "Zahnrad", '\u{f085}' "Zahnräder", '\u{f0e3}' "Hammer",
        '\u{f076}' "Magnet", '\u{f0c3}' "Chemie", '\u{f1fb}' "Pipette", '\u{f0e4}' "Messgerät",
        '\u{f275}' "Industrie", '\u{f0d1}' "Lieferung", '\u{f1ad}' "Gebäude", '\u{f12e}' "Bauteil",
        '\u{f1de}' "Regler", '\u{f240}' "Akku voll", '\u{f242}' "Akku halb", '\u{f244}' "Akku leer",
        '\u{f0c1}' "Kette", '\u{f127}' "Kette offen", '\u{f0b0}' "Trichter", '\u{f125}' "Zuschnitt",
        '\u{f241}' "Akku ¾", '\u{f243}' "Akku ¼", '\u{f2c8}' "Thermometer warm", '\u{f2ca}' "Thermometer kühl",
        '\u{f1e2}' "Sprengstoff", '\u{f0e7}' "Hochspannung",
    ]),
    ("Technik", icons![
        '\u{f011}' "Ein/Aus", '\u{f1eb}' "WLAN", '\u{f293}' "Bluetooth", '\u{f287}' "USB",
        '\u{f108}' "Monitor", '\u{f109}' "Laptop", '\u{f10a}' "Tablet", '\u{f10b}' "Handy",
        '\u{f095}' "Telefon", '\u{f030}' "Kamera", '\u{f03d}' "Video", '\u{f025}' "Kopfhörer",
        '\u{f130}' "Mikrofon", '\u{f001}' "Musik", '\u{f11b}' "Spiele", '\u{f11c}' "Tastatur",
        '\u{f0a0}' "Festplatte", '\u{f0c7}' "Speichern", '\u{f233}' "Server", '\u{f1c0}' "Datenbank",
        '\u{f2db}' "Chip", '\u{f012}' "Signal", '\u{f09e}' "Feed", '\u{f008}' "Film",
        '\u{f120}' "Terminal", '\u{f121}' "Code", '\u{f126}' "Verzweigung", '\u{f245}' "Mauszeiger",
        '\u{f019}' "Download", '\u{f093}' "Upload", '\u{f0ed}' "Cloud laden", '\u{f0ee}' "Cloud hochladen",
        '\u{f028}' "Lautsprecher", '\u{f026}' "Stumm", '\u{f04b}' "Abspielen", '\u{f04c}' "Pause",
        '\u{f04d}' "Stopp", '\u{f052}' "Auswerfen", '\u{f2ce}' "Podcast", '\u{f083}' "Fotoapparat",
        '\u{f294}' "Bluetooth-Zeichen",
    ]),
    ("Natur & Wetter", icons![
        '\u{f185}' "Sonne", '\u{f186}' "Mond", '\u{f0c2}' "Wolke", '\u{f0e9}' "Regen",
        '\u{f06c}' "Blatt", '\u{f1bb}' "Baum", '\u{f1b0}' "Pfote", '\u{f188}' "Käfer",
        '\u{f0ac}' "Welt", '\u{f005}' "Stern", '\u{f006}' "Stern leer", '\u{f004}' "Herz",
        '\u{f2c7}' "Heiß", '\u{f2cb}' "Kalt", '\u{f2dc}' "Schnee", '\u{f0e7}' "Gewitter",
        '\u{f2c8}' "Warm", '\u{f2ca}' "Kühl", '\u{f0ac}' "Erde", '\u{f1b0}' "Tier",
    ]),
    ("Feste & Freizeit", icons![
        '\u{f06b}' "Geschenk", '\u{f1fd}' "Torte", '\u{f000}' "Cocktail", '\u{f001}' "Musik",
        '\u{f005}' "Stern", '\u{f004}' "Herz", '\u{f118}' "Smiley", '\u{f0d0}' "Zauberstab",
        '\u{f091}' "Pokal", '\u{f1e3}' "Fußball", '\u{f206}' "Fahrrad", '\u{f219}' "Diamant",
        '\u{f19d}' "Abschluss", '\u{f1bb}' "Tanne", '\u{f2dc}' "Schneeflocke", '\u{f0f3}' "Glocke",
        '\u{f11e}' "Ziel", '\u{f12e}' "Puzzle", '\u{f135}' "Rakete", '\u{f13d}' "Anker",
        '\u{f145}' "Eintrittskarte", '\u{f083}' "Fotokamera", '\u{f08a}' "Herz leer", '\u{f089}' "Halber Stern",
        '\u{f0a3}' "Auszeichnung", '\u{f25b}' "Peace", '\u{f2b5}' "Handschlag", '\u{f197}' "Raumfähre",
        '\u{f1ab}' "Sprachen", '\u{f11a}' "Neutral",
    ]),
    ("Fahrzeuge & Orte", icons![
        '\u{f1b9}' "Auto", '\u{f0d1}' "LKW", '\u{f207}' "Bus", '\u{f1ba}' "Taxi",
        '\u{f21c}' "Motorrad", '\u{f238}' "Zug", '\u{f239}' "U-Bahn", '\u{f072}' "Flugzeug",
        '\u{f21a}' "Schiff", '\u{f0f9}' "Krankenwagen", '\u{f041}' "Ort", '\u{f279}' "Karte",
        '\u{f14e}' "Kompass", '\u{f024}' "Flagge", '\u{f19c}' "Behörde", '\u{f0f8}' "Krankenhaus",
        '\u{f018}' "Straße", '\u{f124}' "Navigation",
        '\u{f276}' "Stecknadel", '\u{f277}' "Wegweiser", '\u{f278}' "Karte leer", '\u{f21d}' "Standort Person",
        '\u{f0f7}' "Bürogebäude", '\u{f197}' "Raumschiff", '\u{f0fb}' "Düsenjet",
    ]),
    ("Personen & Gesundheit", icons![
        '\u{f007}' "Person", '\u{f0c0}' "Gruppe", '\u{f1ae}' "Kind", '\u{f182}' "Frau",
        '\u{f183}' "Mann", '\u{f0f0}' "Arzt", '\u{f193}' "Rollstuhl", '\u{f29d}' "Blind",
        '\u{f0fa}' "Erste Hilfe", '\u{f21e}' "Puls", '\u{f0f1}' "Stethoskop", '\u{f0fd}' "Klinik",
        '\u{f164}' "Daumen hoch", '\u{f165}' "Daumen runter", '\u{f119}' "Traurig", '\u{f256}' "Hand",
        '\u{f234}' "Person dazu", '\u{f235}' "Person weg", '\u{f2bd}' "Profil", '\u{f2c0}' "Person leer",
        '\u{f21b}' "Agent", '\u{f2b5}' "Händedruck", '\u{f25a}' "Zeigefinger", '\u{f255}' "Faust",
        '\u{f25b}' "Victory", '\u{f0a4}' "Zeigt rechts", '\u{f0a5}' "Zeigt links", '\u{f0a6}' "Zeigt hoch",
        '\u{f0a7}' "Zeigt runter", '\u{f087}' "Daumen hoch leer", '\u{f088}' "Daumen runter leer", '\u{f221}' "Weiblich",
        '\u{f222}' "Männlich", '\u{f29a}' "Barrierefrei", '\u{f2a3}' "Gebärdensprache", '\u{f2a1}' "Braille",
        '\u{f2a8}' "Sehbehindert", '\u{f2a4}' "Gehörlos", '\u{f2a2}' "Hörhilfe",
    ]),
    ("Pfeile", icons![
        '\u{f060}' "Links", '\u{f061}' "Rechts", '\u{f062}' "Hoch", '\u{f063}' "Runter",
        '\u{f177}' "Lang links", '\u{f178}' "Lang rechts", '\u{f176}' "Lang hoch", '\u{f175}' "Lang runter",
        '\u{f047}' "Alle Richtungen", '\u{f07e}' "Waagrecht", '\u{f07d}' "Senkrecht", '\u{f021}' "Kreislauf",
        '\u{f0e2}' "Zurück", '\u{f01e}' "Wiederholen", '\u{f0ec}' "Tauschen", '\u{f148}' "Abbiegen",
        '\u{f0a8}' "Kreis links", '\u{f0a9}' "Kreis rechts", '\u{f0aa}' "Kreis hoch", '\u{f0ab}' "Kreis runter",
        '\u{f190}' "Ring links", '\u{f18e}' "Ring rechts", '\u{f01b}' "Ring hoch", '\u{f01a}' "Ring runter",
        '\u{f053}' "Winkel links", '\u{f054}' "Winkel rechts", '\u{f077}' "Winkel hoch", '\u{f078}' "Winkel runter",
        '\u{f100}' "Doppelt links", '\u{f101}' "Doppelt rechts", '\u{f102}' "Doppelt hoch", '\u{f103}' "Doppelt runter",
        '\u{f0d9}' "Dreieck links", '\u{f0da}' "Dreieck rechts", '\u{f0d8}' "Dreieck hoch", '\u{f0d7}' "Dreieck runter",
        '\u{f149}' "Ebene runter", '\u{f064}' "Weiter", '\u{f112}' "Antwort", '\u{f074}' "Kreuzen",
        '\u{f079}' "Umlauf", '\u{f065}' "Vergrößern", '\u{f066}' "Verkleinern", '\u{f08b}' "Hinaus",
        '\u{f090}' "Hinein", '\u{f08e}' "Nach außen",
    ]),
    ("Formen & Zeichen", icons![
        '\u{f111}' "Kreis", '\u{f10c}' "Kreis leer", '\u{f1db}' "Kreis dünn", '\u{f192}' "Punkt im Kreis",
        '\u{f0c8}' "Quadrat", '\u{f096}' "Quadrat leer", '\u{f14a}' "Kästchen Haken", '\u{f046}' "Kästchen Haken leer",
        '\u{f05d}' "Kreis Haken", '\u{f05c}' "Kreis Kreuz", '\u{f2d3}' "Kästchen Kreuz", '\u{f0fe}' "Kästchen Plus",
        '\u{f196}' "Kästchen Plus leer", '\u{f146}' "Kästchen Minus", '\u{f067}' "Plus-Zeichen", '\u{f068}' "Minus-Zeichen",
        '\u{f069}' "Sternchen", '\u{f128}' "Frage", '\u{f12a}' "Ausruf", '\u{f292}' "Raute",
        '\u{f295}' "Prozent", '\u{f1fa}' "At-Zeichen", '\u{f1f9}' "Copyright", '\u{f25d}' "Eingetragen",
        '\u{f25c}' "Markenzeichen", '\u{f10d}' "Anführung", '\u{f10e}' "Abführung", '\u{f141}' "Punkte",
        '\u{f142}' "Punkte senkrecht", '\u{f0c9}' "Menü", '\u{f00a}' "Raster", '\u{f009}' "Kacheln",
        '\u{f204}' "Schalter aus", '\u{f205}' "Schalter an", '\u{f140}' "Ziel", '\u{f219}' "Raute (Diamant)",
        '\u{f005}' "Stern voll", '\u{f004}' "Herz voll",
    ]),
    ("Geld & Handel", icons![
        '\u{f153}' "Euro", '\u{f155}' "Dollar", '\u{f154}' "Pfund", '\u{f157}' "Yen",
        '\u{f0d6}' "Geldschein", '\u{f09d}' "Kreditkarte", '\u{f283}' "Bankkarte", '\u{f07a}' "Einkaufswagen",
        '\u{f217}' "Wagen plus", '\u{f218}' "Wagen voll", '\u{f291}' "Einkaufskorb", '\u{f290}' "Einkaufstüte",
        '\u{f02b}' "Preisschild", '\u{f02c}' "Preisschilder", '\u{f295}' "Rabatt", '\u{f24e}' "Waage",
        '\u{f080}' "Balkendiagramm", '\u{f200}' "Tortendiagramm", '\u{f201}' "Liniendiagramm", '\u{f1fe}' "Flächendiagramm",
        '\u{f145}' "Gutschein", '\u{f2b5}' "Abmachung", '\u{f0b1}' "Aktenkoffer", '\u{f1ad}' "Firma",
        '\u{f19c}' "Bank",
    ]),
    ("Dokumente & Medien", icons![
        '\u{f15c}' "Textdatei", '\u{f1c1}' "PDF", '\u{f1c2}' "Textdokument", '\u{f1c3}' "Tabellendatei",
        '\u{f1c4}' "Präsentation", '\u{f1c5}' "Bilddatei", '\u{f1c6}' "ZIP", '\u{f1c7}' "Audiodatei",
        '\u{f1c8}' "Videodatei", '\u{f1c9}' "Quelltext", '\u{f0f6}' "Dokument", '\u{f016}' "Leeres Blatt",
        '\u{f187}' "Archivbox", '\u{f1ea}' "Zeitung", '\u{f02d}' "Buch", '\u{f03e}' "Foto",
        '\u{f030}' "Kamera", '\u{f008}' "Filmstreifen", '\u{f001}' "Note", '\u{f025}' "Kopfhörer",
        '\u{f2ce}' "Podcast", '\u{f0a0}' "Laufwerk", '\u{f0c7}' "Diskette", '\u{f019}' "Herunterladen",
        '\u{f093}' "Hochladen",
    ]),
];

/// All groups for a picker: Font Awesome first, then the hand-drawn ones.
pub fn groups() -> Vec<Group> {
    let fa = FA_GROUPS.iter().map(|(name, icons)| Group { name, icons: icons.to_vec() });
    let own = pictos::GROUPS.iter().map(|(name, ps)| Group {
        name,
        icons: ps.iter().map(|p| Icon { ch: p.ch, name: p.name }).collect(),
    });
    own.chain(fa).collect()
}

/// Look up an icon's name.
pub fn name(ch: char) -> Option<&'static str> {
    pictos::find(ch).map(|p| p.name).or_else(|| FA_GROUPS.iter().flat_map(|(_, g)| g.iter()).find(|i| i.ch == ch).map(|i| i.name))
}

/// Draw icon `ch` as large as fits into `r`.
/// Width / height of icon `ch`: some pictograms are wide, font icons square.
pub fn aspect(ch: char) -> f32 {
    pictos::aspect(ch)
}

pub fn draw(c: &mut Canvas, font: &impl Font, ch: char, r: Rect) {
    if !pictos::draw(c, ch, r) {
        text::draw_glyph(c, font, ch, r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_exists() {
        let f = font();
        for i in FA_GROUPS.iter().flat_map(|(_, g)| g.iter()) {
            assert_ne!(f.glyph_id(i.ch).0, 0, "{} {:x}", i.name, i.ch as u32);
        }
    }

    #[test]
    fn pictograms_draw_ink_inside_their_box() {
        for g in groups() {
            for i in &g.icons {
                let mut c = Canvas::new(80, 80);
                draw(&mut c, &font(), i.ch, Rect::new(8.0, 8.0, 72.0, 72.0));
                let ink: Vec<(usize, usize)> =
                    (0..80).flat_map(|y| (0..80).map(move |x| (x, y))).filter(|&(x, y)| c.get(x, y) >= 0.5).collect();
                assert!(ink.len() > 60, "{} draws only {} dots", i.name, ink.len());
                assert!(ink.iter().all(|&(x, y)| (6..74).contains(&x) && (6..74).contains(&y)), "{} leaves its box", i.name);
            }
        }
    }
}
