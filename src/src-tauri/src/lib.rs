use std::path::Path;
use std::sync::{Arc, Mutex};

use graphics_lab_core::core::{Command, CoreSession, RenderResult, Snapshot};
use tauri::ipc::{Channel, Response};
use tauri::State;

type SharedSession = Arc<Mutex<CoreSession>>;

#[tauri::command]
fn snapshot(session: State<'_, SharedSession>) -> Result<Snapshot, String> {
    let guard = session
        .lock()
        .map_err(|_| "CoreSession 锁已损坏".to_string())?;
    Ok(guard.snapshot())
}

#[tauri::command]
fn save_png(session: State<'_, SharedSession>, path: String) -> Result<String, String> {
    let mut guard = session
        .lock()
        .map_err(|_| "CoreSession 锁已损坏".to_string())?;
    guard.save_png(Path::new(&path))?;
    Ok(path)
}

#[tauri::command]
fn dispatch(session: State<'_, SharedSession>, command: Command) -> Result<Snapshot, String> {
    let mut guard = session
        .lock()
        .map_err(|_| "CoreSession 锁已损坏".to_string())?;
    guard.dispatch(command)
}

#[tauri::command]
async fn dispatch_and_render(
    session: State<'_, SharedSession>,
    command: Command,
    frame_id: u32,
    on_frame: Channel<Response>,
) -> Result<RenderResult, String> {
    let shared = Arc::clone(session.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = shared
            .lock()
            .map_err(|_| "CoreSession 锁已损坏".to_string())?;
        guard.dispatch(command)?;
        let (frame, result) = guard.render_frame(frame_id);
        on_frame
            .send(Response::new(frame.into_bytes()))
            .map_err(|error| format!("发送渲染帧失败: {error}"))?;
        Ok::<RenderResult, String>(result)
    })
    .await
    .map_err(|error| format!("渲染任务失败: {error}"))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Arc::new(Mutex::new(CoreSession::new())))
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            snapshot,
            dispatch,
            save_png,
            dispatch_and_render
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}
