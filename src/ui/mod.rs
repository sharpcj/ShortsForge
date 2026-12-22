//! 视图层入口：外壳 + 当前页面 + 覆盖层（模态 / 抽屉 / Toast）。

pub mod dialogs;
pub mod inspector;
pub mod pages;
pub mod shell;
pub mod studio;
pub mod widgets;

use iced::widget::{stack, Space};
use iced::{Element, Fill};

use crate::app::{App, Modal, Page};
use crate::message::Message;

pub type El<'a> = Element<'a, Message>;

/// 根视图：外壳为底，模态与 Toast 依次叠加。
pub fn view(app: &App) -> Element<'_, Message> {
    let mut layers: Vec<El<'_>> = vec![shell::base(app)];

    match app.modal {
        Modal::Palette => layers.push(dialogs::palette(app)),
        Modal::Shortcuts => layers.push(dialogs::shortcuts(app)),
        Modal::ThemeMenu => layers.push(dialogs::theme_menu(app)),
        Modal::BellMenu => layers.push(dialogs::bell_menu(app)),
        Modal::Preview => {
            if app.preview.is_some() {
                layers.push(dialogs::preview(app));
            }
        }
        Modal::RefPicker => {
            if app
                .picker
                .as_ref()
                .map(|p| p.for_gen)
                .unwrap_or(false)
                && app.image_gen.is_some()
            {
                layers.push(dialogs::image_gen_dialog(app));
            }
            if app.picker.is_some() {
                layers.push(dialogs::ref_picker(app));
            }
        }
        Modal::Save => {
            if app.preview.is_some() {
                layers.push(dialogs::preview(app));
            }
            if app.save.is_some() {
                layers.push(dialogs::save_dialog(app));
            }
        }
        Modal::NameDialog => {
            if app.name_dialog.is_some() {
                layers.push(dialogs::name_dialog(app));
            }
        }
        Modal::ProjectDialog => {
            if app.project_dialog.is_some() {
                layers.push(dialogs::project_dialog(app));
            }
        }
        Modal::NewCharacter => {
            if app.new_character.is_some() {
                layers.push(dialogs::new_character_dialog(app));
            }
        }
        Modal::MoveImage => {
            if app.move_image.is_some() {
                layers.push(dialogs::move_image_dialog(app));
            }
        }
        Modal::ImagePreview => {
            if app.image_gen.is_some() {
                layers.push(dialogs::image_gen_dialog(app));
            }
            if app.image_preview.is_some() {
                layers.push(dialogs::image_preview_dialog(app));
            }
        }
        Modal::ImageGen => {
            if app.image_gen.is_some() {
                layers.push(dialogs::image_gen_dialog(app));
            }
        }
        Modal::ProjectPicker => {
            if app.project_picker_open {
                layers.push(dialogs::project_picker_dialog(app));
            }
        }
        Modal::None => {}
    }

    layers.push(dialogs::toasts(app));

    stack(layers).width(Fill).height(Fill).into()
}

/// 页面主体（标题栏之下、状态栏之上）。
pub fn page_body(app: &App) -> Element<'_, Message> {
    match app.page {
        Page::Studio => studio::studio(app),
        other => pages::page(app, other),
    }
}

/// 撑满剩余空间的空白层。
#[allow(dead_code)]
pub fn fill_space<'a>() -> El<'a> {
    Space::new().width(Fill).height(Fill).into()
}
