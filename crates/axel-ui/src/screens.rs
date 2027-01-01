//! The three things Axel draws: the start card, the floating ball and the frame.

use axel_core::history::Entry;
use axel_core::settings::Settings;

use crate::canvas::{Area, Canvas, Font, Rgb};
use crate::state::Field;

pub const SURFACE: Rgb = (236, 240, 247);
pub const INK: Rgb = (30, 41, 66);
pub const SOFT_INK: Rgb = (92, 105, 133);
pub const ACCENT: Rgb = (56, 103, 245);
pub const LIVE: Rgb = (22, 163, 96);

pub const CARD: (f32, f32) = (440.0, 560.0);
pub const FLOATING: (f32, f32) = (480.0, 250.0);

/// Where the person can click on the card.
pub fn card_close() -> Area {
    Area::new(360.0, 42.0, 40.0, 40.0)
}

pub fn card_history() -> Area {
    Area::new(188.0, 42.0, 92.0, 40.0)
}

pub fn card_settings() -> Area {
    Area::new(292.0, 42.0, 56.0, 40.0)
}

pub fn back() -> Area {
    Area::new(40.0, 42.0, 92.0, 40.0)
}

pub fn provider_previous() -> Area {
    Area::new(48.0, 118.0, 40.0, 40.0)
}

pub fn provider_next() -> Area {
    Area::new(352.0, 118.0, 40.0, 40.0)
}

pub fn field(which: Field) -> Area {
    match which {
        Field::Key => Area::new(48.0, 186.0, 344.0, 40.0),
        Field::Model => Area::new(96.0, 254.0, 248.0, 40.0),
        Field::Url => Area::new(48.0, 322.0, 344.0, 40.0),
    }
}

pub fn model_previous() -> Area {
    Area::new(48.0, 254.0, 40.0, 40.0)
}

pub fn model_next() -> Area {
    Area::new(352.0, 254.0, 40.0, 40.0)
}

pub fn keep_history() -> Area {
    Area::new(48.0, 378.0, 166.0, 40.0)
}

pub fn listen_mode() -> Area {
    Area::new(224.0, 378.0, 168.0, 40.0)
}

/// The "Hablar" button on the card.
pub fn card_talk() -> Area {
    Area::new(120.0, 278.0, 200.0, 44.0)
}

/// The "Hablar" button under the ball.
pub fn floating_talk() -> Area {
    Area::new(372.0, 122.0, 92.0, 36.0)
}

pub fn save() -> Area {
    Area::new(48.0, 430.0, 344.0, 44.0)
}

pub fn older() -> Area {
    Area::new(48.0, 470.0, 106.0, 40.0)
}

pub fn clear() -> Area {
    Area::new(166.0, 470.0, 108.0, 40.0)
}

pub fn newer() -> Area {
    Area::new(286.0, 470.0, 106.0, 40.0)
}

pub fn card_input() -> Area {
    Area::new(56.0, 452.0, 328.0, 56.0)
}

/// Where the person can click on the floating shape.
pub fn floating_close() -> Area {
    Area::new(372.0, 170.0, 92.0, 40.0)
}

fn microphone(c: &mut Canvas, cx: f32, cy: f32, s: f32, color: Rgb, hole: Rgb) {
    c.fill(
        Area::new(cx - 0.62 * s, cy - 0.3 * s, 1.24 * s, 0.92 * s),
        s,
        color,
        255,
    );
    c.fill(
        Area::new(cx - 0.47 * s, cy - 0.45 * s, 0.94 * s, 0.92 * s),
        s,
        hole,
        255,
    );
    c.fill(
        Area::new(cx - 0.32 * s, cy - 0.85 * s, 0.64 * s, 1.15 * s),
        s,
        color,
        255,
    );
    c.fill(
        Area::new(cx - 0.07 * s, cy + 0.6 * s, 0.14 * s, 0.28 * s),
        0.05 * s,
        color,
        255,
    );
    c.fill(
        Area::new(cx - 0.34 * s, cy + 0.82 * s, 0.68 * s, 0.13 * s),
        s,
        color,
        255,
    );
}

/// Raised disc with a blue button inside and the microphone on it.
fn orb(c: &mut Canvas, cx: f32, cy: f32, r: f32) {
    let disc = |r: f32| Area::new(cx - r, cy - r, 2.0 * r, 2.0 * r);
    c.raised(disc(r), r, r * 0.13, SURFACE);
    c.shadow(disc(r * 0.7), r, (0.0, r * 0.08), r * 0.22, ACCENT, 120);
    c.fill(disc(r * 0.7), r, ACCENT, 255);
    microphone(c, cx, cy, r * 0.42, (255, 255, 255), ACCENT);
}

pub struct CardView<'a> {
    pub said: &'a str,
    pub heard: &'a str,
    pub listening: bool,
    pub typed: &'a str,
}

fn panel(c: &mut Canvas) {
    let panel = Area::new(24.0, 24.0, 392.0, 512.0);
    c.shadow(panel, 36.0, (0.0, 10.0), 26.0, (40, 55, 90), 90);
    c.fill(panel, 36.0, SURFACE, 255);
}

fn button(c: &mut Canvas, font: &Font, area: Area, label: &str, size: f32, color: Rgb) {
    c.raised(area, area.h / 2.0, 4.0, SURFACE);
    c.text(font, label, area, size, color);
}

/// The end of a long value: that is what is being typed.
fn tail(text: &str, most: usize) -> String {
    let skip = text.chars().count().saturating_sub(most);
    text.chars().skip(skip).collect()
}

pub struct SettingsView<'a> {
    pub form: &'a Settings,
    pub focus: Option<Field>,
    pub status: &'a str,
}

pub fn settings(c: &mut Canvas, font: &Font, view: &SettingsView) {
    panel(c);
    button(c, font, back(), "‹ Volver", 16.0, INK);
    c.text(
        font,
        "Inteligencia artificial",
        Area::new(140.0, 42.0, 260.0, 40.0),
        18.0,
        INK,
    );
    let label = |c: &mut Canvas, text: &str, y: f32| {
        c.text_left(font, text, Area::new(56.0, y, 330.0, 20.0), 14.0, SOFT_INK);
    };
    label(c, "Servicio", 96.0);
    button(c, font, provider_previous(), "‹", 22.0, INK);
    c.text(
        font,
        view.form.provider().name,
        Area::new(94.0, 118.0, 252.0, 40.0),
        17.0,
        INK,
    );
    button(c, font, provider_next(), "›", 22.0, INK);

    let input = |c: &mut Canvas, which: Field, value: String, empty: &str| {
        let area = field(which);
        c.sunken(area, 20.0, SURFACE);
        if view.focus == Some(which) {
            c.outline(area, 20.0, 2.0, ACCENT, 255);
        }
        if value.is_empty() {
            c.text(font, empty, area, 14.0, SOFT_INK);
        } else {
            c.text(font, &value, area, 15.0, INK);
        }
    };
    label(c, "Clave (pegue con Ctrl+V)", 164.0);
    let key = &view.form.key;
    let hidden = if key.is_empty() {
        String::new()
    } else {
        // Enough to recognise it, never enough to copy it from the screen.
        let end = if key.chars().count() > 8 {
            tail(key, 4)
        } else {
            String::new()
        };
        format!("••••••••••••{end}")
    };
    input(c, Field::Key, hidden, "Toque aquí y pegue la clave");
    label(c, "Modelo", 232.0);
    button(c, font, model_previous(), "‹", 22.0, INK);
    input(c, Field::Model, tail(&view.form.model, 28), "Se elige solo");
    button(c, font, model_next(), "›", 22.0, INK);
    label(c, "Dirección", 300.0);
    input(c, Field::Url, tail(&view.form.url, 40), "https://...");

    let history = if view.form.keep_history {
        "Historial: Sí"
    } else {
        "Historial: No"
    };
    button(c, font, keep_history(), history, 15.0, INK);
    let mode = if view.form.button_only {
        "Oír: solo botón"
    } else {
        "Oír: nombre o botón"
    };
    button(c, font, listen_mode(), mode, 14.0, INK);
    c.fill(save(), 22.0, ACCENT, 255);
    c.text(font, "Probar y guardar", save(), 17.0, (255, 255, 255));
    let status = if view.status.is_empty() {
        "Lo que le pida a la IA se envía a ese servicio."
    } else {
        view.status
    };
    c.text(
        font,
        status,
        Area::new(48.0, 478.0, 344.0, 52.0),
        13.0,
        SOFT_INK,
    );
}

/// Sentences per page of the history.
pub const PER_PAGE: usize = 5;

/// `page` 0 is the most recent one. `entries` are oldest first.
pub fn history(c: &mut Canvas, font: &Font, entries: &[Entry], page: usize, confirming: bool) {
    panel(c);
    button(c, font, back(), "‹ Volver", 16.0, INK);
    c.text(
        font,
        "Historial",
        Area::new(140.0, 42.0, 200.0, 40.0),
        19.0,
        INK,
    );
    let end = entries.len().saturating_sub(page * PER_PAGE);
    let shown = &entries[end.saturating_sub(PER_PAGE)..end];
    if shown.is_empty() {
        c.text(
            font,
            "Todavía no hay nada guardado.",
            Area::new(48.0, 200.0, 344.0, 60.0),
            17.0,
            SOFT_INK,
        );
    }
    for (row, entry) in shown.iter().enumerate() {
        let area = Area::new(48.0, 96.0 + 73.0 * row as f32, 344.0, 68.0);
        let (who, color) = if entry.axel {
            ("Axel", ACCENT)
        } else {
            ("Usted", LIVE)
        };
        c.text_left(
            font,
            who,
            Area::new(area.x, area.y, area.w, 18.0),
            13.0,
            color,
        );
        c.text_left(
            font,
            &entry.text,
            Area::new(area.x, area.y + 20.0, area.w, 46.0),
            15.0,
            INK,
        );
    }
    button(c, font, older(), "Antes", 15.0, INK);
    let clear_label = if confirming { "¿Seguro?" } else { "Borrar" };
    button(c, font, clear(), clear_label, 15.0, INK);
    button(c, font, newer(), "Después", 15.0, INK);
}

pub fn card(c: &mut Canvas, font: &Font, view: &CardView) {
    panel(c);

    c.text(
        font,
        "AxelPilot",
        Area::new(56.0, 42.0, 120.0, 40.0),
        19.0,
        INK,
    );
    button(c, font, card_history(), "Historial", 15.0, INK);
    button(c, font, card_settings(), "IA", 17.0, ACCENT);
    c.raised(card_close(), 20.0, 4.0, SURFACE);
    c.text(font, "×", card_close(), 26.0, SOFT_INK);

    orb(c, 220.0, 190.0, 82.0);
    if view.listening {
        c.fill(card_talk(), 22.0, ACCENT, 255);
        c.text(font, "Hablar", card_talk(), 21.0, (255, 255, 255));
    } else {
        c.text(font, "Sin voz: escriba abajo", card_talk(), 19.0, SOFT_INK);
    }
    c.text(
        font,
        view.said,
        Area::new(48.0, 326.0, 344.0, 76.0),
        21.0,
        INK,
    );
    c.text(
        font,
        view.heard,
        Area::new(56.0, 406.0, 328.0, 30.0),
        16.0,
        SOFT_INK,
    );

    c.sunken(card_input(), 28.0, SURFACE);
    let (text, color) = if view.typed.is_empty() {
        ("Escriba aquí y pulse Enter", SOFT_INK)
    } else {
        (view.typed, INK)
    };
    c.text(font, text, card_input(), 17.0, color);
}

/// The ball, its labels and, when there is something to say, the bubble.
pub fn floating(c: &mut Canvas, font: &Font, bubble: Option<&str>, listening: bool) {
    orb(c, 418.0, 62.0, 46.0);

    let talk = floating_talk();
    if listening {
        c.fill(talk, 18.0, ACCENT, 255);
        c.text(font, "Hablar", talk, 16.0, (255, 255, 255));
    } else {
        c.raised(talk, 18.0, 4.0, SURFACE);
        c.text(font, "Sin voz", talk, 16.0, SOFT_INK);
    }
    c.raised(floating_close(), 20.0, 4.0, SURFACE);
    c.text(font, "Cerrar", floating_close(), 17.0, INK);

    if let Some(said) = bubble {
        let balloon = Area::new(16.0, 18.0, 330.0, 150.0);
        c.shadow(balloon, 26.0, (0.0, 8.0), 20.0, (40, 55, 90), 85);
        c.fill(balloon, 26.0, SURFACE, 255);
        // Tail towards the ball.
        c.fill(Area::new(338.0, 54.0, 18.0, 18.0), 9.0, SURFACE, 255);
        c.fill(Area::new(353.0, 58.0, 9.0, 9.0), 5.0, SURFACE, 255);
        c.text(font, said, Area::new(36.0, 32.0, 290.0, 122.0), 21.0, INK);
    }
}
