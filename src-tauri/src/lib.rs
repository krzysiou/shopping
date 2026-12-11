mod app;
mod commands;
pub mod lists;
pub mod promo;
pub mod share;
pub mod storage;

use tauri::{
    http::{header, Response, StatusCode},
    Manager, RunEvent,
};

/// The saved picture a `picture://` address names, or "not found".
fn picture(path: &str) -> Response<Vec<u8>> {
    let name = path.trim_start_matches('/');
    let found =
        promo::pictures::is_name(name).then(|| std::fs::read(storage::paths::pictures_dir().join(name)).ok()).flatten();
    let (status, body) = match found {
        Some(bytes) => (StatusCode::OK, bytes),
        None => (StatusCode::NOT_FOUND, Vec::new()),
    };
    let mut response = Response::new(body);
    *response.status_mut() = status;
    response.headers_mut().insert(header::CONTENT_TYPE, header::HeaderValue::from_static("image/jpeg"));
    response
}

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // Product pictures are files in the data folder, served by name.
        .register_uri_scheme_protocol("picture", |_, request| picture(request.uri().path()))
        .setup(|app| {
            app.manage(app::state::AppState::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::app_info,
            commands::system::get_settings,
            commands::system::save_settings,
            commands::system::reveal_data_dir,
            commands::leaflets::start_refresh,
            commands::leaflets::refresh_status,
            commands::leaflets::list_leaflets,
            commands::leaflets::list_offers,
            commands::leaflets::leaflet_pages,
            commands::leaflets::open_leaflet,
            commands::lists::list_lists,
            commands::lists::get_list,
            commands::lists::create_list,
            commands::lists::rename_list,
            commands::lists::duplicate_list,
            commands::lists::delete_list,
            commands::lists::add_offer,
            commands::lists::add_custom_item,
            commands::lists::restore_item,
            commands::lists::update_item,
            commands::lists::delete_item,
            commands::lists::clear_checked,
            commands::lists::list_text,
            commands::lists::save_list,
            commands::lists::airdrop_list,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Shopping");

    app.run(|handle, event| {
        // The private MySQL server lives exactly as long as the app.
        if matches!(event, RunEvent::Exit) {
            handle.state::<app::state::AppState>().shutdown();
        }
    });
}
