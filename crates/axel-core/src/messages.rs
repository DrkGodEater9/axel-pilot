//! Everything the assistant says, in one place so it can be translated or softened.

pub const GREETING: &str = "Hola, soy Axel. Para hablarme, diga mi nombre o toque Hablar.";
pub const HELP: &str = "Puede decir: abre Word, quiero abrir Word, busca recetas, señala Archivo, enséñame a guardar un documento, repite, o salir.";
pub const UNKNOWN: &str = "Todavía no sé hacer eso. Escriba ayuda para ver ejemplos.";
pub const YES: &str = "Dígame.";
pub const NEEDS_AI: &str =
    "Para eso necesito la inteligencia artificial. Pida que le pongan la clave con el botón IA.";
pub const THINKING: &str = "Un momento, lo estoy pensando.";
pub const AI_GAVE_UP: &str = "Llevamos muchos pasos. Paremos aquí y me dice cómo va.";
pub const UNCLEAR: &str = "No entendí bien la respuesta. Pídamelo otra vez, por favor.";
pub const GOODBYE: &str = "Hasta luego.";
pub const NOTHING_TO_REPEAT: &str = "Todavía no he dicho nada.";
pub const WELL_DONE: &str = "Muy bien.";
pub const CANCELLED: &str = "Listo, paramos aquí.";
pub const TIMED_OUT: &str = "No pasa nada. Lo intentamos otra vez cuando quiera.";
pub const NOT_FOUND: &str = "No encontré ese botón en la pantalla.";

pub fn opening(name: &str) -> String {
    format!("Abriendo {name}.")
}

pub fn could_not_open(name: &str) -> String {
    format!("No pude abrir {name}. Puede que no esté instalado.")
}

pub fn not_installed(name: &str) -> String {
    format!("No encontré {name} entre sus programas.")
}

pub fn searching(query: &str) -> String {
    format!("Buscando {query}.")
}

pub fn point_at(name: &str) -> String {
    format!("Voy a señalar {name}. Haga clic en la ventana donde está.")
}

pub const PRESS_START: &str = "Haga clic en el botón Inicio, el que está brillando.";

pub fn open_from_start(name: &str) -> String {
    format!("Muy bien. Ahora haga clic en {name}. Si no lo ve, escriba {name} y pulse Enter.")
}

pub fn is_open(name: &str) -> String {
    format!("Muy bien, {name} ya está abierto.")
}

pub fn already_open(name: &str) -> String {
    format!("{name} ya está abierto. Lo encuentra en la barra de abajo.")
}

pub fn did_not_open(name: &str) -> String {
    format!("Todavía no veo {name} abierto. Pídamelo otra vez y lo intentamos.")
}

pub fn blank_page(button: &str) -> String {
    format!("Para empezar, haga clic en {button}.")
}

pub fn ai_failed(reason: &str) -> String {
    format!("No pude usar la inteligencia artificial. {reason}. Revise el botón IA.")
}
