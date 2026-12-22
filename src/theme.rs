//! 设计 token：颜色（Night Bench / Day Bench 双主题）、字体、间距、圆角与偏好持久化。
//!
//! 页面与组件不得硬编码颜色；所有颜色来自 [`Palette`] 或由 [`Palette`] 派生。

use std::path::PathBuf;

use iced::font::{Family, Weight};
use iced::{Color, Font};
use serde::{Deserialize, Serialize};

/// 0xRRGGBB → sRGB [`Color`]。
pub const fn rgb(hex: u32) -> Color {
    Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// 0xRRGGBB + alpha → [`Color`]。
pub const fn rgba(hex: u32, a: f32) -> Color {
    Color::from_rgba8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, a)
}

/// 两个颜色按 `t`（0..=1）线性混合。
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// 调整透明度。
pub const fn alpha(c: Color, a: f32) -> Color {
    Color { r: c.r, g: c.g, b: c.b, a }
}

/// 作品之上的覆盖层色（编号、遮罩、收藏/入库角标）。
///
/// 这些颜色叠在用户作品图像上，不随明暗主题反相，以保持图片上的可读性；
/// 集中定义于此，页面组件不得再散落硬编码色值。
pub mod on_media {
    use super::{Color, rgb, rgba};

    /// 图片之上的主文字（编号、标签文字）。
    pub const TEXT: Color = rgb(0xECEEEA);
    /// 图片之上的成功色文字（已入库角标）。
    pub const SUCCESS_TEXT: Color = rgb(0xCFE6D8);
    /// 图片之上的浅色图标 / 描边。
    pub const WHITE_42: Color = rgba(0xFFFFFF, 0.42);
    pub const WHITE_78: Color = rgba(0xFFFFFF, 0.78);
    /// 图片之上遮罩：按强度分级。
    pub const SCRIM_SOFT: Color = rgba(0x0B0D0F, 0.46);
    pub const SCRIM_MUTED: Color = rgba(0x0B0D0F, 0.62);
    pub const SCRIM: Color = rgba(0x0B0D0F, 0.68);
    pub const SCRIM_LABEL: Color = rgba(0x0B0D0F, 0.72);
    pub const SCRIM_BADGE: Color = rgba(0x0B0D0F, 0.74);
    pub const SCRIM_STRONG: Color = rgba(0x0B0D0F, 0.82);
    pub const SCRIM_HOVER: Color = rgba(0x0B0D0F, 0.92);
    /// 图片之上的危险操作（移除参考图）悬停底色。
    pub const DANGER_BG: Color = rgba(0xB83A32, 0.95);
    /// 对比视图左右两侧的轻度压暗遮罩。
    pub const DIFF_DIM_LEFT: Color = rgba(0x000000, 0.10);
    pub const DIFF_DIM_RIGHT: Color = rgba(0x000000, 0.18);
    /// 作品占位底色（加载失败 / 无图）。
    pub const PLACEHOLDER: Color = rgb(0x22272C);
}

// ---------------------------------------------------------------------------
// 字体族（随应用打包，全部 OFL 许可）
// ---------------------------------------------------------------------------

/// 拉丁 UI 字体：IBM Plex Sans。
pub const fn ui(weight: Weight) -> Font {
    Font { family: Family::Name("IBM Plex Sans"), weight, ..Font::DEFAULT }
}

/// 中文与混排 UI 字体：Noto Sans SC（同时含拉丁字形）。
pub const fn cjk(weight: Weight) -> Font {
    Font { family: Family::Name("Noto Sans SC"), weight, ..Font::DEFAULT }
}

/// 数据与等宽字体：IBM Plex Mono。
pub const fn mono(weight: Weight) -> Font {
    Font { family: Family::Name("IBM Plex Mono"), weight, ..Font::DEFAULT }
}

// ---------------------------------------------------------------------------
// 间距 / 尺寸 / 圆角常量（DESIGN §10）
// ---------------------------------------------------------------------------

#[allow(dead_code)]
pub mod space {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 20.0;
    pub const XXL: f32 = 24.0;
}

#[allow(dead_code)]
pub mod size {
    pub const TOP_BAR: f32 = 48.0;
    pub const PAGE_TITLE: f32 = 52.0;
    pub const STATUS_BAR: f32 = 28.0;
    pub const SIDEBAR_EXPANDED: f32 = 216.0;
    pub const SIDEBAR_COLLAPSED: f32 = 60.0;
    pub const HISTORY_WIDE: f32 = 264.0;
    pub const HISTORY_STANDARD: f32 = 240.0;
    pub const INSPECTOR_WIDE: f32 = 340.0;
    pub const INSPECTOR_COMPACT: f32 = 320.0;
    pub const DRAWER_HISTORY: f32 = 264.0;
    pub const DRAWER_INSPECTOR: f32 = 320.0;
    pub const TOOLBAR: f32 = 44.0;
    pub const CONTROL_SM: f32 = 28.0;
    pub const CONTROL_MD: f32 = 32.0;
    pub const CONTROL_LG: f32 = 36.0;
    pub const CONTROL_XL: f32 = 40.0;
    pub const ICON_BUTTON: f32 = 36.0;
    pub const ICON_BUTTON_SM: f32 = 32.0;
}

#[allow(dead_code)]
pub mod radius {
    pub const NONE: f32 = 0.0;
    pub const XS: f32 = 2.0;
    pub const SM: f32 = 4.0;
    pub const MD: f32 = 6.0;
    pub const LG: f32 = 8.0;
    pub const FULL: f32 = 999.0;
}

// ---------------------------------------------------------------------------
// 主题色板
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub dark: bool,

    pub bg_canvas: Color,
    pub bg_sunken: Color,
    pub bg_surface: Color,
    pub bg_raised: Color,
    pub bg_overlay: Color,
    pub bg_hover: Color,
    pub bg_active: Color,

    pub border_subtle: Color,
    pub border_default: Color,
    pub border_strong: Color,
    pub border_control: Color,

    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub text_disabled: Color,
    pub text_inverse: Color,

    pub accent: Color,
    pub accent_hover: Color,
    pub accent_pressed: Color,
    pub accent_subtle: Color,
    pub accent_border: Color,
    pub on_accent: Color,
    pub focus_ring: Color,

    pub success: Color,
    pub success_subtle: Color,
    pub warning: Color,
    pub warning_subtle: Color,
    pub danger: Color,
    pub danger_hover: Color,
    pub danger_pressed: Color,
    pub danger_subtle: Color,
    pub on_danger: Color,
    pub info: Color,
    pub info_subtle: Color,

    pub scrim: Color,
    pub checker_a: Color,
    pub checker_b: Color,
    pub selection_fill: Color,

    pub shadow_popover: Color,
    pub shadow_dialog: Color,
}

impl Palette {
    /// 暗色主题：Night Bench（夜间工作室，表面靠明度分层）。
    pub const fn night() -> Self {
        Self {
            dark: true,
            bg_canvas: rgb(0x0F1113),
            bg_sunken: rgb(0x0B0D0F),
            bg_surface: rgb(0x15181B),
            bg_raised: rgb(0x1C2024),
            bg_overlay: rgb(0x22272C),
            bg_hover: rgb(0x20252A),
            bg_active: rgb(0x272D33),
            border_subtle: rgb(0x22272C),
            border_default: rgb(0x30363D),
            border_strong: rgb(0x454E57),
            border_control: rgb(0x66727D),
            text_primary: rgb(0xF0EEE8),
            text_secondary: rgb(0xB4B8B3),
            text_muted: rgb(0x8A918C),
            text_disabled: rgb(0x626B66),
            text_inverse: rgb(0x15181B),
            accent: rgb(0xF0A35C),
            accent_hover: rgb(0xFFB777),
            accent_pressed: rgb(0xD98F4B),
            accent_subtle: rgb(0x2E2117),
            accent_border: rgb(0x7A5330),
            on_accent: rgb(0x1B1208),
            focus_ring: rgb(0xFFC078),
            success: rgb(0x62B88B),
            success_subtle: rgb(0x17281F),
            warning: rgb(0xD8B45A),
            warning_subtle: rgb(0x2A2415),
            danger: rgb(0xE8726C),
            danger_hover: rgb(0xF08984),
            danger_pressed: rgb(0xD65F59),
            danger_subtle: rgb(0x2E1918),
            on_danger: rgb(0x1A0F0E),
            info: rgb(0x6FA8D8),
            info_subtle: rgb(0x16222E),
            scrim: rgba(0x000000, 0.62),
            checker_a: rgb(0x191C1F),
            checker_b: rgb(0x212528),
            selection_fill: rgba(0xF0A35C, 0.16),
            shadow_popover: rgba(0x000000, 0.45),
            shadow_dialog: rgba(0x000000, 0.60),
        }
    }

    /// 浅色主题：Day Bench（白天制图台，冷灰纸面 + 白色浮层）。
    pub const fn day() -> Self {
        Self {
            dark: false,
            bg_canvas: rgb(0xF1F2F0),
            bg_sunken: rgb(0xE7E9E6),
            bg_surface: rgb(0xF9FAF8),
            bg_raised: rgb(0xFFFFFF),
            bg_overlay: rgb(0xFFFFFF),
            bg_hover: rgb(0xECEFEC),
            bg_active: rgb(0xE2E6E2),
            border_subtle: rgb(0xE1E4E0),
            border_default: rgb(0xCDD2CD),
            border_strong: rgb(0xA9B1AB),
            border_control: rgb(0x76817B),
            text_primary: rgb(0x171A18),
            text_secondary: rgb(0x48514C),
            text_muted: rgb(0x5E6862),
            text_disabled: rgb(0x98A29C),
            text_inverse: rgb(0xF9FAF8),
            accent: rgb(0xB3501E),
            accent_hover: rgb(0x9C4315),
            accent_pressed: rgb(0x85380F),
            accent_subtle: rgb(0xFCEEE6),
            accent_border: rgb(0xD9A382),
            on_accent: rgb(0xFFFFFF),
            focus_ring: rgb(0xA34516),
            success: rgb(0x2C7751),
            success_subtle: rgb(0xE4F2EA),
            warning: rgb(0x8A6416),
            warning_subtle: rgb(0xF7EED8),
            danger: rgb(0xB83A32),
            danger_hover: rgb(0xA5322B),
            danger_pressed: rgb(0x932A24),
            danger_subtle: rgb(0xFBE7E5),
            on_danger: rgb(0xFFFFFF),
            info: rgb(0x2E6696),
            info_subtle: rgb(0xE5F0F8),
            scrim: rgba(0x0A0C0A, 0.38),
            checker_a: rgb(0xF2F4F1),
            checker_b: rgb(0xE6E9E5),
            selection_fill: rgba(0xB3501E, 0.10),
            shadow_popover: rgba(0x171A18, 0.10),
            shadow_dialog: rgba(0x171A18, 0.16),
        }
    }

    /// 弹层投影：暗色靠更深投影，亮色更轻。
    pub fn popover_shadow(&self) -> iced::Shadow {
        iced::Shadow {
            color: self.shadow_popover,
            offset: iced::Vector::new(0.0, if self.dark { 8.0 } else { 4.0 }),
            blur_radius: if self.dark { 24.0 } else { 12.0 },
        }
    }

    pub fn dialog_shadow(&self) -> iced::Shadow {
        iced::Shadow {
            color: self.shadow_dialog,
            offset: iced::Vector::new(0.0, if self.dark { 16.0 } else { 12.0 }),
            blur_radius: if self.dark { 48.0 } else { 32.0 },
        }
    }
}

// ---------------------------------------------------------------------------
// 主题偏好与本地配置
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::System => "跟随系统",
            ThemeMode::Light => "浅色",
            ThemeMode::Dark => "深色",
        }
    }

    #[allow(dead_code)]
    pub fn cycle_hint(self) -> &'static str {
        match self {
            ThemeMode::System => "跟随系统",
            ThemeMode::Light => "浅色",
            ThemeMode::Dark => "深色",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: ThemeMode,
    pub reduced_motion: bool,
    pub sidebar_collapsed: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            reduced_motion: false,
            sidebar_collapsed: false,
        }
    }
}

/// 配置目录：优先 `SF_CONFIG_DIR`（测试隔离），否则系统配置目录下的 `ShortsForge`。
pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("SF_CONFIG_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ShortsForge")
}

impl Config {
    pub fn load() -> Self {
        let path = config_dir().join("config.json");
        match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str::<Config>(&text).unwrap_or_default(),
            Err(_) => Config::default(),
        }
    }

    pub fn save(&self) {
        let dir = config_dir();
        if std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(dir.join("config.json"), text);
        }
    }
}

/// 平台主修饰键符号：macOS 用 ⌘，其余用 Ctrl。
pub fn mod_symbol() -> &'static str {
    if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" }
}

/// 中文数字与数量组合（用于按钮文案「生成 2 张图片」）。
#[allow(dead_code)]
pub fn count_unit(n: u8) -> String {
    format!("{n} 张")
}

/// 把毫秒格式化为 `mm:ss`。
pub fn fmt_elapsed(ms: u128) -> String {
    let total = (ms / 1000) as u64;
    format!("{:02}:{:02}", total / 60, total % 60)
}

/// 带千分位的整数（用于种子等数据）。
pub fn fmt_thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
