#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::{Child, Command};
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, State,
};

struct DaemonState {
    child: Mutex<Option<Child>>,
}

#[tauri::command]
fn daemon_status(state: State<'_, DaemonState>) -> bool {
    let mut guard = state.child.lock().unwrap();
    if let Some(child) = guard.as_mut() {
        matches!(child.try_wait(), Ok(None))
    } else {
        false
    }
}

#[tauri::command]
fn start_local_daemon(state: State<'_, DaemonState>) -> Result<String, String> {
    let mut guard = state.child.lock().unwrap();
    if let Some(child) = guard.as_mut() {
        if matches!(child.try_wait(), Ok(None)) {
            return Ok("Daemon ya en ejecución".to_string());
        }
    }

    let child = Command::new("flowrust")
        .args(["run", "rusticontainer-core/src/main.fr"])
        .env("ENABLE_UI", "false")
        .spawn()
        .map_err(|e| format!("No se pudo iniciar el daemon: {e}"))?;

    *guard = Some(child);
    Ok("Daemon local iniciado".to_string())
}

#[tauri::command]
fn stop_local_daemon(state: State<'_, DaemonState>) -> Result<String, String> {
    let mut guard = state.child.lock().unwrap();
    if let Some(mut child) = guard.take() {
        let _ = child.kill();
        let _ = child.wait();
        Ok("Daemon detenido".to_string())
    } else {
        Ok("Daemon no estaba activo".to_string())
    }
}

fn main() {
    tauri::Builder::default()
        .manage(DaemonState {
            child: Mutex::new(None),
        })
        .setup(|app| {
            let show_i = MenuItem::with_id(app, "show", "Mostrar RustiContainer", true, None::<&str>)?;
            let start_i = MenuItem::with_id(app, "start_daemon", "Iniciar Daemon Local", true, None::<&str>)?;
            let stop_i = MenuItem::with_id(app, "stop_daemon", "Detener Daemon Local", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &start_i, &stop_i, &quit_i])?;

            TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "start_daemon" => {
                        let st: State<'_, DaemonState> = app.state();
                        let _ = start_local_daemon(st);
                    }
                    "stop_daemon" => {
                        let st: State<'_, DaemonState> = app.state();
                        let _ = stop_local_daemon(st);
                    }
                    "quit" => {
                        let st: State<'_, DaemonState> = app.state();
                        let _ = stop_local_daemon(st);
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            daemon_status,
            start_local_daemon,
            stop_local_daemon
        ])
        .run(tauri::generate_context!())
        .expect("error running RustiContainer Desktop");
}
