//! ShortsForge 桌面应用入口：Rust + iced 0.14 原生渲染的短剧 / 短视频素材工作台。

mod app;
mod assets;
mod assets_gen;
mod auto;
mod icons;
mod icons_gen;
mod keyboard;
mod keys;
mod message;
mod model;
mod style;
mod theme;
mod ticker;
mod update;
mod ui;
#[cfg(test)]
mod tests;

use std::time::Duration;

use iced::font::{Family, Weight};
use iced::window;
use iced::{Element, Font, Size, Subscription, Task, Theme};

use app::App;
use message::Message;

const FONT_CJK_R: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Regular.otf");
const FONT_CJK_M: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Medium.otf");
const FONT_CJK_B: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Bold.otf");
const FONT_UI_R: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf");
const FONT_UI_M: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Medium.ttf");
const FONT_UI_SB: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf");
const FONT_MONO_R: &[u8] = include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf");
const FONT_MONO_M: &[u8] = include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf");

fn main() -> iced::Result {
    iced::application(App::new, update, view)
        .title("ShortsForge")
        .theme(|app: &App| {
            if app.is_dark() {
                Theme::Dark
            } else {
                Theme::Light
            }
        })
        .window(window::Settings {
            size: Size::new(1440.0, 900.0),
            min_size: Some(Size::new(900.0, 620.0)),
            ..window::Settings::default()
        })
        .font(FONT_CJK_R)
        .font(FONT_CJK_M)
        .font(FONT_CJK_B)
        .font(FONT_UI_R)
        .font(FONT_UI_M)
        .font(FONT_UI_SB)
        .font(FONT_MONO_R)
        .font(FONT_MONO_M)
        .default_font(Font {
            family: Family::Name("Noto Sans SC"),
            weight: Weight::Normal,
            ..Font::DEFAULT
        })
        .subscription(subscription)
        .run()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    update::update(app, message)
}

fn view(app: &App) -> Element<'_, Message> {
    ui::view(app)
}

fn subscription(app: &App) -> Subscription<Message> {
    let mut subs: Vec<Subscription<Message>> = vec![
        window::resize_events().map(|(_, size)| Message::WindowResized(size)),
        window::events().map(|(_, event)| Message::WindowEvent(event)),
        iced::system::theme_changes().map(Message::SystemTheme),
        keyboard::subscription(),
    ];

    if app.auto.is_some() || app.needs_tick() {
        subs.push(iced::time::every(Duration::from_millis(60)).map(Message::Tick));
    }

    if !app.probe_ids().is_empty() {
        subs.push(
            iced::time::every(Duration::from_millis(250)).map(|_| Message::FocusProbe),
        );
    }

    Subscription::batch(subs)
}
