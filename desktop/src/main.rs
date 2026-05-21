// Prevenir ventana de consola en Windows en producción
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("Error al iniciar la aplicación Tauri");
}
