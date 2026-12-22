//! 内嵌 Mock 视觉资源访问（带句柄缓存）。

use std::collections::HashMap;
use std::sync::OnceLock;

use iced::widget::svg;

use crate::assets_gen::{ASSETS, MockAsset};

/// 全部内嵌作品资源。
#[allow(dead_code)]
pub fn all() -> &'static [MockAsset] {
    ASSETS
}

fn asset_map() -> &'static HashMap<&'static str, &'static MockAsset> {
    static MAP: OnceLock<HashMap<&'static str, &'static MockAsset>> = OnceLock::new();
    MAP.get_or_init(|| ASSETS.iter().map(|a| (a.key, a)).collect())
}

fn handle_map() -> &'static HashMap<&'static str, svg::Handle> {
    static MAP: OnceLock<HashMap<&'static str, svg::Handle>> = OnceLock::new();
    MAP.get_or_init(|| {
        ASSETS
            .iter()
            .map(|a| (a.key, svg::Handle::from_memory(a.bytes)))
            .collect()
    })
}

pub fn lookup(key: &str) -> Option<&'static MockAsset> {
    asset_map().get(key).copied()
}

/// 作品原始宽高（找不到时回退 1:1）。
pub fn dims(key: &str) -> (u32, u32) {
    lookup(key).map(|a| (a.width, a.height)).unwrap_or((1024, 1024))
}

/// 缓存的 SVG 句柄。
pub fn handle(key: &str) -> Option<svg::Handle> {
    handle_map().get(key).cloned()
}
