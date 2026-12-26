//! Writes a PNG with the design, on any system:
//! `cargo run -p axel-ui --example preview -- font.ttf out.png`

use axel_core::history::Entry;
use axel_core::settings::Settings;
use axel_ui::canvas::{load_font, Area, Canvas};
use axel_ui::screens::{self, CardView, SettingsView};
use axel_ui::state::Field;
use tiny_skia::{PixmapPaint, Transform};

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let font = std::fs::read(args.next().ok_or("falta la fuente")?).map_err(|e| e.to_string())?;
    let font = load_font(font).ok_or("fuente no válida")?;
    let out = args.next().ok_or("falta la salida")?;
    let none = "no hay memoria";

    let mut page = Canvas::new(1000.0, 600.0, 1.5).ok_or(none)?;
    page.fill(
        Area::new(0.0, 0.0, 1000.0, 600.0),
        0.0,
        (182, 196, 220),
        255,
    );
    let mut card = Canvas::new(screens::CARD.0, screens::CARD.1, 1.5).ok_or(none)?;
    screens::card(
        &mut card,
        &font,
        &CardView {
            said: "Hola, soy Axel. ¿Qué necesita?",
            heard: "",
            listening: true,
            typed: "",
        },
    );
    let mut ball = Canvas::new(screens::FLOATING.0, screens::FLOATING.1, 1.5).ok_or(none)?;
    screens::floating(
        &mut ball,
        &font,
        Some("Haga clic en Insertar, el botón que está brillando."),
        true,
    );
    for (layer, x, y) in [(&card, 10, 20), (&ball, 745, 20)] {
        page.pixmap.draw_pixmap(
            x,
            y,
            layer.pixmap.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }

    // The frame, around a piece of a toolbar.
    let bar = Area::new(500.0, 390.0, 470.0, 90.0);
    page.fill(bar, 10.0, (255, 255, 255), 255);
    for (i, name) in ["Archivo", "Inicio", "Insertar", "Diseño"]
        .iter()
        .enumerate()
    {
        let item = Area::new(520.0 + 112.0 * i as f32, 418.0, 96.0, 36.0);
        page.text(&font, name, item, 17.0, (60, 60, 60));
    }
    page.halo(
        Area::new(744.0, 418.0, 96.0, 36.0),
        10.0,
        screens::ACCENT,
        1.0,
    );

    let mut page2 = Canvas::new(900.0, 560.0, 1.5).ok_or(none)?;
    page2.fill(Area::new(0.0, 0.0, 900.0, 560.0), 0.0, (182, 196, 220), 255);
    let mut settings = Canvas::new(screens::CARD.0, screens::CARD.1, 1.5).ok_or(none)?;
    let form = Settings {
        key: "sk-ejemplo-0000abcd".into(),
        model: "modelo-pequeno".into(),
        ..Settings::default()
    };
    screens::settings(
        &mut settings,
        &font,
        &SettingsView {
            form: &form,
            focus: Some(Field::Key),
            status: "¡Listo! Conectado con modelo-pequeno.",
        },
    );
    let mut history = Canvas::new(screens::CARD.0, screens::CARD.1, 1.5).ok_or(none)?;
    let entry = |axel, text: &str| Entry {
        axel,
        text: text.into(),
    };
    screens::history(
        &mut history,
        &font,
        &[
            entry(false, "abre spotify"),
            entry(true, "Abriendo Spotify."),
            entry(false, "enséñame a guardar un documento"),
            entry(
                true,
                "Vamos a guardar un documento. Primero abro el Bloc de notas.",
            ),
            entry(true, "Haga clic en Archivo, arriba a la izquierda."),
        ],
        0,
        false,
    );
    for (layer, x) in [(&settings, 0), (&history, 675)] {
        page2.pixmap.draw_pixmap(
            x,
            0,
            layer.pixmap.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    page2
        .pixmap
        .save_png(format!("{out}.screens.png"))
        .map_err(|e| e.to_string())?;

    page.pixmap.save_png(out).map_err(|e| e.to_string())
}
