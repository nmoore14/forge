#[tauri::command]
fn backend_status() -> &'static str {
    forge_core::backend_status()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![backend_status])
        .run(tauri::generate_context!())
        .expect("failed to run Forge desktop shell");
}

