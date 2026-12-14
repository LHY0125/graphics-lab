use std::time::Instant;

use serde::Serialize;
use tauri::ipc::{Channel, Response};

const SPIKE_WIDTH: u16 = 1005;
const SPIKE_HEIGHT: u16 = 726;
const HEADER_BYTES: usize = 16;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SpikeResult {
    frame_id: u32,
    width: u16,
    height: u16,
    bytes: usize,
    render_ms: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct StreamResult {
    frames: u32,
    bytes_per_frame: usize,
    total_bytes: usize,
    render_ms: f64,
}

/// 生成 Phase 0 测试帧：16 字节头 + RGBA8。
///
/// 头部布局与迁移计划 §7.2 一致。像素内容只用于验证原始字节传输和
/// `putImageData` 路径，不参与后续算法输出。
fn build_frame(width: u16, height: u16, frame_id: u32) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let mut out = vec![0u8; HEADER_BYTES + w * h * 4];

    out[0..4].copy_from_slice(b"GLF2");
    out[4..6].copy_from_slice(&width.to_le_bytes());
    out[6..8].copy_from_slice(&height.to_le_bytes());
    out[8] = 0; // format: RGBA8
    out[9] = 0; // page
    out[10..12].copy_from_slice(&0u16.to_le_bytes());
    out[12..16].copy_from_slice(&frame_id.to_le_bytes());

    let stripe = frame_id as usize * 7;
    for y in 0..h {
        let g = if h > 1 { (y * 255 / (h - 1)) as u8 } else { 0 };
        for x in 0..w {
            let r = if w > 1 { (x * 255 / (w - 1)) as u8 } else { 0 };
            let b = ((x + y + stripe) % 256) as u8;
            let i = HEADER_BYTES + (y * w + x) * 4;
            out[i] = r;
            out[i + 1] = g;
            out[i + 2] = b;
            out[i + 3] = 255;
        }
    }
    out
}

#[tauri::command]
async fn send_test_frame(
    frame_id: u32,
    on_frame: Channel<Response>,
) -> Result<SpikeResult, String> {
    let started = Instant::now();
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        build_frame(SPIKE_WIDTH, SPIKE_HEIGHT, frame_id)
    })
    .await
    .map_err(|error| format!("生成测试帧失败: {error}"))?;

    let byte_len = bytes.len();
    on_frame
        .send(Response::new(bytes))
        .map_err(|error| format!("发送测试帧失败: {error}"))?;

    Ok(SpikeResult {
        frame_id,
        width: SPIKE_WIDTH,
        height: SPIKE_HEIGHT,
        bytes: byte_len,
        render_ms: started.elapsed().as_secs_f64() * 1000.0,
    })
}

/// 通过单个 Channel 连续发送多帧，测 Channel 原始字节吞吐；
/// 与 `send_test_frame` 的“每帧一次 invoke”分开对比。
#[tauri::command]
async fn stream_test_frames(
    frames: u32,
    on_frame: Channel<Response>,
) -> Result<StreamResult, String> {
    let started = Instant::now();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let frames = frames.max(1);
        let mut total_bytes = 0usize;
        let mut bytes_per_frame = 0usize;
        for index in 0..frames {
            let bytes = build_frame(SPIKE_WIDTH, SPIKE_HEIGHT, index + 1);
            bytes_per_frame = bytes.len();
            total_bytes += bytes.len();
            on_frame
                .send(Response::new(bytes))
                .map_err(|error| format!("发送流式帧失败: {error}"))?;
        }
        Ok::<StreamResult, String>(StreamResult {
            frames,
            bytes_per_frame,
            total_bytes,
            render_ms: started.elapsed().as_secs_f64() * 1000.0,
        })
    })
    .await
    .map_err(|error| format!("流式帧任务失败: {error}"))??;
    Ok(result)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            send_test_frame,
            stream_test_frames
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spike_frame_has_expected_header_and_size() {
        let frame = build_frame(2, 1, 7);
        assert_eq!(&frame[0..4], b"GLF2");
        assert_eq!(u16::from_le_bytes([frame[4], frame[5]]), 2);
        assert_eq!(u16::from_le_bytes([frame[6], frame[7]]), 1);
        assert_eq!(frame[8], 0);
        assert_eq!(frame[9], 0);
        assert_eq!(
            u32::from_le_bytes([frame[12], frame[13], frame[14], frame[15]]),
            7
        );
        assert_eq!(frame.len(), HEADER_BYTES + 2 * 4);
        assert_eq!(&frame[HEADER_BYTES..], &[0, 0, 49, 255, 255, 0, 50, 255]);
    }
}
