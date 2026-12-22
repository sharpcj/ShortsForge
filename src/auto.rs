//! 自动化脚本：通过 `SF_AUTO` 环境变量驱动的截图 / 状态演示脚本。
//!
//! 示例：`SF_AUTO="size:1440x900,theme:dark,wait:6,shot:wide-dark,quit"`
//! 步骤按顺序执行；`shot` 会等待应用内 `window::screenshot` 返回后再继续。

use crate::app::Page;
use crate::theme::ThemeMode;

#[derive(Debug, Clone)]
pub enum AutoStep {
    /// 调整逻辑窗口尺寸（同时更新布局宽度）。
    Size(f32, f32),
    /// 切换主题。
    Theme(ThemeMode),
    /// 切换页面。
    Page(Page),
    /// 选择历史会话（索引从 0 开始）。
    Session(usize),
    NewSession,
    ExampleBrief,
    Count(u8),
    SizeOpt(String),
    Generate,
    Cancel,
    /// 打开模态或抽屉：palette / shortcuts / theme / bell / preview / save / picker / history / inspector。
    Open(String),
    /// 触发一次模拟失败：tile / expand / save。
    Fail(String),
    /// 确认当前保存对话框。
    Confirm,
    /// 设置键盘焦点用于截图核对：title / slot / upload / scene / generate / size / theme / tile。
    Focus(String),
    /// 模拟全局键盘消息：n / modk / modb / moda / mods / modenter / esc / enter / space / b / delete / tab / backtab / left / right / 1-7。
    Key(String),
    /// 模拟文件拖入悬停（不释放）。
    HoverFile(String),
    /// 模拟文件拖放完成。
    Drop(String),
    /// 模拟参考图槽位拖拽：refpress:i / refhover:i / refhover:none / refdrop:i / refcancel。
    RefDrag(String),
    /// 模拟角色/分组管理操作：newgroup / renamegroup / deletegroup / renamechar / nameinput:TEXT / nameconfirm / namecancel。
    Act(String),
    /// 关闭最上层覆盖层。
    Close,
    /// 播放（或不播放）含全部已完成瓦片的对比视图（需大于 2 张时自动选前两张）。
    Compare,
    /// 在可见瓦片中多选（索引列表，从 0 开始，最近生成的在前）。
    Select(String),
    /// 画布筛选：all / fav / archived。
    Filter(String),
    /// 触发 AI 扩写。
    Expand,
    /// 切换离线模拟。
    Offline(bool),
    /// 暂停若干个 tick。
    Wait(u32),
    /// 截图并保存为 `<SF_SCREENSHOT_DIR>/<name>.png`。
    Shot(String),
    /// 退出应用。
    Quit,
}

#[derive(Debug, Clone)]
pub struct Auto {
    pub steps: Vec<AutoStep>,
    pub index: usize,
    pub wait: u32,
    pub awaiting_shot: bool,
    pub shot_name: Option<String>,
    /// 当前正在等待某步骤完成（例如 `shot` 或等待窗口尺寸生效）。
    #[allow(dead_code)]
    pub startup_ticks: u32,
}

impl Auto {
    /// 解析 `SF_AUTO`；未设置或为空时返回 `None`。
    pub fn from_env() -> Option<Auto> {
        let raw = std::env::var("SF_AUTO").ok()?;
        let raw = raw.trim();
        if raw.is_empty() {
            return None;
        }
        let mut steps = Vec::new();
        for part in raw.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if let Some(step) = parse_step(part) {
                steps.push(step);
            } else {
                eprintln!("SF_AUTO: 无法解析步骤 `{part}`");
            }
        }
        if steps.is_empty() {
            return None;
        }
        Some(Auto { steps, index: 0, wait: 0, awaiting_shot: false, shot_name: None, startup_ticks: 0 })
    }

    pub fn current(&self) -> Option<&AutoStep> {
        self.steps.get(self.index)
    }

    pub fn advance(&mut self) {
        self.index += 1;
    }

    pub fn done(&self) -> bool {
        self.index >= self.steps.len()
    }
}

fn parse_step(s: &str) -> Option<AutoStep> {
    let (name, arg) = match s.split_once(':') {
        Some((a, b)) => (a.trim(), b.trim()),
        None => (s.trim(), ""),
    };
    let step = match name {
        "size" => {
            let (w, h) = arg.split_once('x').or_else(|| arg.split_once('X'))?;
            AutoStep::Size(w.trim().parse().ok()?, h.trim().parse().ok()?)
        }
        "theme" => AutoStep::Theme(match arg {
            "dark" => ThemeMode::Dark,
            "light" => ThemeMode::Light,
            _ => ThemeMode::System,
        }),
        "page" => AutoStep::Page(match arg {
            "home" => Page::Home,
            "studio" => Page::Studio,
            "characters" => Page::Characters,
            "assets" => Page::Assets,
            "projects" => Page::Projects,
            "jobs" => Page::Jobs,
            "settings" => Page::Settings,
            other => {
                eprintln!("SF_AUTO: 未知页面 `{other}`");
                Page::Studio
            }
        }),
        "session" => AutoStep::Session(arg.parse().ok()?),
        "new" => AutoStep::NewSession,
        "example" => AutoStep::ExampleBrief,
        "count" => AutoStep::Count(arg.parse().ok()?),
        "sizeopt" => AutoStep::SizeOpt(arg.to_string()),
        "generate" => AutoStep::Generate,
        "cancel" => AutoStep::Cancel,
        "open" => AutoStep::Open(arg.to_string()),
        "fail" => AutoStep::Fail(arg.to_string()),
        "confirm" => AutoStep::Confirm,
        "focus" => AutoStep::Focus(arg.to_string()),
        "key" => AutoStep::Key(arg.to_string()),
        "hoverfile" => AutoStep::HoverFile(arg.to_string()),
        "drop" => AutoStep::Drop(arg.to_string()),
        "refpress" | "refhover" | "refdrop" | "refcancel" => {
            AutoStep::RefDrag(format!("{name}:{arg}"))
        }
        "act" => AutoStep::Act(arg.to_string()),
        "close" => AutoStep::Close,
        "compare" => AutoStep::Compare,
        "select" => AutoStep::Select(arg.to_string()),
        "filter" => AutoStep::Filter(arg.to_string()),
        "expand" => AutoStep::Expand,
        "offline" => AutoStep::Offline(arg == "1" || arg == "true"),
        "wait" => AutoStep::Wait(arg.parse().unwrap_or(1)),
        "shot" => AutoStep::Shot(arg.to_string()),
        "quit" => AutoStep::Quit,
        other => {
            eprintln!("SF_AUTO: 未知步骤 `{other}`");
            return None;
        }
    };
    Some(step)
}
