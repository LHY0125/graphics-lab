use serde::Serialize;

use super::state::{Snapshot, Stats};

/// 一帧原始字节：16 字节头 + RGBA8。
#[derive(Debug)]
pub struct Frame {
    pub width: u16,
    pub height: u16,
    pub page: u8,
    pub frame_id: u32,
    pub rgba: Vec<u8>,
}

impl Frame {
    /// 编码为 Channel 传输的字节。
    pub fn into_bytes(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(16 + self.rgba.len());
        bytes.extend_from_slice(b"GLF2");
        bytes.extend_from_slice(&self.width.to_le_bytes());
        bytes.extend_from_slice(&self.height.to_le_bytes());
        bytes.push(0); // format: RGBA8
        bytes.push(self.page);
        bytes.extend_from_slice(&0u16.to_le_bytes()); // flags/reserved
        bytes.extend_from_slice(&self.frame_id.to_le_bytes());
        bytes.extend_from_slice(&self.rgba);
        bytes
    }
}

/// 命令返回给 Vue 的统计；实际像素通过 Channel 发送。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderResult {
    pub frame_id: u32,
    pub width: u16,
    pub height: u16,
    pub page: u8,
    pub stats: Stats,
    pub snapshot: Snapshot,
}
