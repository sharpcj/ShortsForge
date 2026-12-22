//! 线性图标组件：统一的 24×24、1.75px 线宽 SVG 资源，经 `svg::Style.color` 着色。

use std::collections::HashMap;
use std::sync::OnceLock;

use iced::widget::svg;
use iced::{Color, Element, Length};

use crate::icons_gen::ICONS;

fn handles() -> &'static HashMap<&'static str, svg::Handle> {
    static HANDLES: OnceLock<HashMap<&'static str, svg::Handle>> = OnceLock::new();
    HANDLES.get_or_init(|| {
        ICONS
            .iter()
            .map(|(name, bytes)| (*name, svg::Handle::from_memory(*bytes)))
            .collect()
    })
}

/// 返回指定名称图标句柄（缓存复用，避免每帧重复解码）。
pub fn handle(name: &str) -> Option<svg::Handle> {
    handles().get(name).cloned()
}

/// 生成一个线性图标元素。`name` 不存在时退化为同尺寸空白，避免布局跳动。
pub fn icon<'a, Message: 'a>(name: &str, size: f32, color: Color) -> Element<'a, Message> {
    match handle(name) {
        Some(handle) => svg::Svg::new(handle)
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .style(move |_, _| svg::Style { color: Some(color) })
            .into(),
        None => iced::widget::Space::new().width(size).height(size).into(),
    }
}
