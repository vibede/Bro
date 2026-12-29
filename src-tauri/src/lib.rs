use std::time::{SystemTime, UNIX_EPOCH};

const PLANES: [&str; 12] = [
    "Tómale una foto a algo azul.",
    "Pon una canción que no oigas hace años.",
    "Báñate con el agua como te dé la gana.",
    "Camina hasta el colmado, aunque sea por un guineo.",
    "Mándale un meme a alguien sin explicar nada.",
    "Cambia las sábanas. Hoy duermes como rey.",
    "Busca la foto más fea que tengas tuya y ríete.",
    "Ordena una sola gaveta. Una.",
    "Sal a la galería y cuenta cinco motores.",
    "Haz un café o un jugo y tómalo sin el celular.",
    "Dibuja a tu vecino de memoria. Que no lo vea.",
    "Mira cómo se hace algo raro: vidrio, chicle, anclas.",
];

#[tauri::command]
fn que_hago(anterior: Option<usize>) -> (usize, &'static str) {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_micros() as usize)
        .unwrap_or(0);
    let mut i = n % PLANES.len();
    if Some(i) == anterior {
        i = (i + 1) % PLANES.len();
    }
    (i, PLANES[i])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_opener::init());
    #[cfg(mobile)]
    let builder = builder.plugin(tauri_plugin_haptics::init());
    builder
        .invoke_handler(tauri::generate_handler![que_hago])
        .run(tauri::generate_context!())
        .expect("no se pudo abrir Bro");
}
