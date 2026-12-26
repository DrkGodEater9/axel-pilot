//! Everything the assistant says, in one place so it can be translated or softened.

pub const GREETING: &str = "Hola, soy Axel. Diga qué necesita, o escriba ayuda.";
pub const HELP: &str = "Puede decir: abre Word, quiero abrir Word, busca recetas, señala Archivo, enséñame a guardar un documento, repite, o salir.";
pub const UNKNOWN: &str = "Todavía no sé hacer eso. Escriba ayuda para ver ejemplos.";
pub const NEEDS_AI: &str =
    "Para eso necesito la inteligencia artificial, que todavía no está conectada.";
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

pub fn searching(query: &str) -> String {
    format!("Buscando {query}.")
}

pub fn point_at(name: &str) -> String {
    format!("Voy a señalar {name}. Haga clic en la ventana donde está.")
}

pub const PRESS_START: &str = "Haga clic en el botón Inicio, el que está brillando.";

pub fn now_click(name: &str) -> String {
    format!("Muy bien. Ahora busco {name}.")
}

pub fn type_name(name: &str) -> String {
    format!("No veo {name} ahí. Escriba {name} con el teclado y yo se lo señalo.")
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
