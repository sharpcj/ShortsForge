//! 无界面状态机测试：通过 Message 驱动 H3-Maker 对齐后的核心流程。

use std::sync::Once;
use std::time::{Duration, Instant};

use iced::widget::text_editor;

use crate::app::{
    App, FocusKey, Modal, NameKind, Page, ProjectDialogMode, ToastKind,
};
use crate::message::Message;
use crate::model::{ImageSource, SCENES};
use crate::ticker;
use crate::update;

fn test_app() -> App {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let dir = std::env::temp_dir().join("shortsforge-test-config");
        let _ = std::fs::remove_dir_all(&dir);
        // 测试隔离：避免读取真实用户配置或被外部 SF_AUTO / 系统主题环境干扰。
        unsafe {
            std::env::set_var("SF_CONFIG_DIR", &dir);
            std::env::set_var("SF_AUTO", "");
            std::env::set_var("SF_FAST", "1");
            std::env::remove_var("SF_SYSTEM_THEME");
        }
    });
    let (app, _) = App::new();
    app
}

fn press(app: &mut App, msg: Message) {
    let _ = update::update(app, msg);
}

fn tick_future(app: &mut App, millis: u64) {
    let now = Instant::now() + Duration::from_millis(millis);
    let _ = ticker::tick(app, now);
}

fn char_image_total(app: &App, cid: u64) -> usize {
    app.character(cid)
        .map(|c| c.groups.iter().map(|g| g.images.len()).sum())
        .unwrap_or(0)
}

#[test]
fn navigation_and_home_project_entry() {
    let mut app = test_app();
    assert_eq!(app.page, Page::Home);

    // 首页「创建视频任务」：已有项目 → 弹出选择所属项目
    press(&mut app, Message::ProjectPickerOpen);
    assert_eq!(app.modal, Modal::ProjectPicker);
    assert!(app.project_picker_open);
    let pid = app.projects.first().unwrap().id;
    press(&mut app, Message::ProjectPickerChoose(pid));
    assert_eq!(app.modal, Modal::None);
    assert_eq!(app.page, Page::TaskCreate);
    assert_eq!(app.selected_project, Some(pid));

    // 项目列表 → 项目详情 → 任务详情
    press(&mut app, Message::Nav(Page::Projects));
    assert_eq!(app.page, Page::Projects);
    press(&mut app, Message::ProjectOpen(pid));
    assert_eq!(app.page, Page::ProjectDetail);
    let tid = app.projects[0].tasks[0].id;
    press(&mut app, Message::TaskOpen(pid, tid));
    assert_eq!(app.page, Page::TaskDetail);
    assert_eq!(app.selected_task, Some((pid, tid)));

    // 删除任务、删除项目
    press(&mut app, Message::TaskDelete(pid, tid));
    assert!(app
        .projects
        .iter()
        .find(|p| p.id == pid)
        .map(|p| p.tasks.iter().all(|t| t.id != tid))
        .unwrap_or(false));
    press(&mut app, Message::ProjectDelete(pid));
    assert_eq!(app.page, Page::Projects);
    assert!(app.projects.iter().all(|p| p.id != pid));

    // 空项目时点击「创建视频任务」直接进入项目页
    app.projects.clear();
    press(&mut app, Message::Nav(Page::Home));
    press(&mut app, Message::ProjectPickerOpen);
    assert_eq!(app.page, Page::Projects);
    assert_eq!(app.modal, Modal::None);
}

#[test]
fn project_create_and_cover_dialog() {
    let mut app = test_app();
    press(&mut app, Message::Nav(Page::Projects));
    let before = app.projects.len();
    press(&mut app, Message::ProjectNewDialog);
    assert_eq!(app.modal, Modal::ProjectDialog);
    assert!(matches!(
        app.project_dialog.as_ref().map(|d| d.mode),
        Some(ProjectDialogMode::Create)
    ));

    // 空名称校验
    press(&mut app, Message::ProjectDialogName("   ".into()));
    press(&mut app, Message::ProjectDialogConfirm);
    assert_eq!(app.modal, Modal::ProjectDialog);
    assert!(app.project_dialog.as_ref().and_then(|d| d.error.clone()).is_some());

    // 填写名称但未选封面
    press(&mut app, Message::ProjectDialogName("测试项目".into()));
    press(&mut app, Message::ProjectDialogDesc("项目描述".into()));
    press(&mut app, Message::ProjectDialogConfirm);
    assert_eq!(app.modal, Modal::ProjectDialog);
    assert!(app
        .project_dialog
        .as_ref()
        .and_then(|d| d.error.clone())
        .unwrap_or_default()
        .contains("封面"));

    // 选择封面后创建成功
    press(&mut app, Message::ProjectDialogCover("snow-1"));
    press(&mut app, Message::ProjectDialogConfirm);
    assert_eq!(app.modal, Modal::None);
    assert_eq!(app.projects.len(), before + 1);
    assert_eq!(app.projects[0].name, "测试项目");
    assert_eq!(app.projects[0].cover_key, "snow-1");

    // 更换封面
    let pid = app.projects[0].id;
    press(&mut app, Message::ProjectEditCover(pid));
    assert_eq!(app.modal, Modal::ProjectDialog);
    press(&mut app, Message::ProjectDialogCover("neon-1"));
    press(&mut app, Message::ProjectDialogConfirm);
    assert_eq!(app.projects[0].cover_key, "neon-1");
    assert_eq!(app.modal, Modal::None);
}

#[test]
fn new_character_and_rename() {
    let mut app = test_app();
    press(&mut app, Message::Nav(Page::Characters));
    let before = app.characters.len();
    press(&mut app, Message::NewCharacterDialog);
    assert_eq!(app.modal, Modal::NewCharacter);
    // 空名称校验
    press(&mut app, Message::NewCharacterConfirm);
    assert_eq!(app.modal, Modal::NewCharacter);
    press(&mut app, Message::NewCharacterName("新角色A".into()));
    press(&mut app, Message::NewCharacterDesc("测试描述".into()));
    press(&mut app, Message::NewCharacterConfirm);
    assert_eq!(app.modal, Modal::None);
    assert_eq!(app.characters.len(), before + 1);
    let c = app.characters.first().unwrap();
    assert_eq!(c.name, "新角色A");
    assert_eq!(c.description, "测试描述");
    assert!(c.groups.iter().any(|g| g.id == 0 && g.name == "未分组"));

    // 重命名角色
    let cid = c.id;
    press(&mut app, Message::OpenCharacter(cid));
    assert_eq!(app.page, Page::CharacterDetail);
    press(&mut app, Message::CharacterRename);
    assert!(matches!(
        app.name_dialog.as_ref().map(|d| d.kind),
        Some(NameKind::RenameCharacter(_))
    ));
    press(&mut app, Message::NameInput("改名角色".into()));
    press(&mut app, Message::NameConfirm);
    assert_eq!(app.character(cid).unwrap().name, "改名角色");
}

#[test]
fn character_upload_primary_move_delete_and_preview() {
    let mut app = test_app();
    let cid = app.characters.first().unwrap().id;
    press(&mut app, Message::OpenCharacter(cid));
    assert_eq!(app.page, Page::CharacterDetail);
    let before = char_image_total(&app, cid);

    // 选择上传目标分组 = 第一个普通分组
    let target_gid = app
        .character(cid)
        .unwrap()
        .groups
        .iter()
        .find(|g| g.id != 0)
        .map(|g| g.id)
        .unwrap();
    press(&mut app, Message::CharUploadTarget(target_gid));
    press(&mut app, Message::CharUploadMock);
    assert_eq!(char_image_total(&app, cid), before + 1);
    let new_img = app
        .character(cid)
        .unwrap()
        .groups
        .iter()
        .find(|g| g.id == target_gid)
        .unwrap()
        .images
        .last()
        .unwrap()
        .clone();
    assert_eq!(new_img.source, ImageSource::Uploaded);

    // 设为主图
    press(&mut app, Message::ImagePrimary(cid, new_img.id));
    let primary_id = app
        .character(cid)
        .unwrap()
        .groups
        .iter()
        .flat_map(|g| g.images.iter())
        .find(|i| i.is_primary)
        .map(|i| i.id);
    assert_eq!(primary_id, Some(new_img.id));

    // 移动分组 → 未分组
    press(&mut app, Message::ImageMoveOpen(cid, new_img.id));
    assert_eq!(app.modal, Modal::MoveImage);
    press(&mut app, Message::ImageMoveTarget(0));
    press(&mut app, Message::ImageMoveConfirm);
    assert_eq!(app.modal, Modal::None);
    let in_ungrouped = app
        .character(cid)
        .unwrap()
        .groups
        .iter()
        .find(|g| g.id == 0)
        .unwrap()
        .images
        .iter()
        .any(|i| i.id == new_img.id);
    assert!(in_ungrouped, "移动后图片应位于未分组");

    // 大图预览
    press(&mut app, Message::ImagePreviewOpen(cid, new_img.id));
    assert_eq!(app.modal, Modal::ImagePreview);
    press(&mut app, Message::KeyEscape);
    assert_eq!(app.modal, Modal::None);

    // 删除参考图
    press(&mut app, Message::ImageDelete(cid, new_img.id));
    assert_eq!(char_image_total(&app, cid), before);
}

#[test]
fn group_delete_moves_images_to_ungrouped() {
    let mut app = test_app();
    let cid = app.characters.first().unwrap().id;
    press(&mut app, Message::OpenCharacter(cid));
    // 新建分组
    press(&mut app, Message::GroupNew);
    assert_eq!(app.modal, Modal::NameDialog);
    press(&mut app, Message::NameInput("旅行写真".into()));
    press(&mut app, Message::NameConfirm);
    let gid = app.characters_page.selected_group;
    assert_ne!(gid, 0);
    let before_total = char_image_total(&app, cid);

    // 往新分组上传一张图
    press(&mut app, Message::CharUploadTarget(gid));
    press(&mut app, Message::CharUploadMock);
    assert_eq!(char_image_total(&app, cid), before_total + 1);
    let ungrouped_before = app
        .character(cid)
        .unwrap()
        .groups
        .iter()
        .find(|g| g.id == 0)
        .map(|g| g.images.len())
        .unwrap_or(0);

    // 删除分组：图片移入未分组，不删除图片
    press(&mut app, Message::GroupDelete(gid));
    let c = app.character(cid).unwrap();
    assert!(c.groups.iter().all(|g| g.id != gid));
    assert_eq!(char_image_total(&app, cid), before_total + 1);
    let ungrouped_after = c.groups.iter().find(|g| g.id == 0).map(|g| g.images.len()).unwrap_or(0);
    assert_eq!(ungrouped_after, ungrouped_before + 1);
}

#[test]
fn image_gen_dialog_generate_and_save() {
    let mut app = test_app();
    let cid = app.characters.first().unwrap().id;
    press(&mut app, Message::OpenCharacter(cid));
    press(&mut app, Message::ImageGenOpen(cid));
    assert_eq!(app.modal, Modal::ImageGen);
    assert!(app.image_gen.is_some());

    // 快捷场景点击 → 替换生图要求
    press(&mut app, Message::GenApplyScene(0));
    assert_eq!(
        app.image_gen.as_ref().unwrap().brief.text().trim(),
        SCENES[0].text.trim()
    );

    // 提示词为空时不可生成
    press(&mut app, Message::GenGenerate);
    assert!(!app.image_gen.as_ref().unwrap().generating);

    // 填入提示词，数量选择 2，开始生成
    app.image_gen.as_mut().unwrap().prompt =
        text_editor::Content::with_text("测试提示词：雪夜人像");
    press(&mut app, Message::GenCount(2));
    assert_eq!(app.image_gen.as_ref().unwrap().count, 2);
    press(&mut app, Message::GenGenerate);
    assert!(app.image_gen.as_ref().unwrap().generating);
    tick_future(&mut app, 2500);
    let st = app.image_gen.as_ref().unwrap();
    assert!(!st.generating);
    assert_eq!(st.candidates.len(), 2);
    assert!(st.candidates.iter().all(|c| !c.selected));

    // 全选并保存到角色（默认未分组）
    let before = char_image_total(&app, cid);
    press(&mut app, Message::GenSelectAllCandidates);
    assert!(app.image_gen.as_ref().unwrap().candidates.iter().all(|c| c.selected));
    press(&mut app, Message::GenSaveSelected);
    assert!(app.image_gen.as_ref().unwrap().saving);
    tick_future(&mut app, 900);
    let st = app.image_gen.as_ref().unwrap();
    assert!(!st.saving);
    assert!(st.candidates.is_empty());
    assert!(st
        .save_notice
        .as_deref()
        .unwrap_or_default()
        .contains("已保存 2 张图片"));
    assert_eq!(char_image_total(&app, cid), before + 2);
    let generated = app
        .character(cid)
        .unwrap()
        .groups
        .iter()
        .flat_map(|g| g.images.iter())
        .filter(|i| i.source == ImageSource::Generated)
        .count();
    assert_eq!(generated, 2);

    // 关闭弹窗并重置
    press(&mut app, Message::ImageGenClose);
    assert_eq!(app.modal, Modal::None);
    assert!(app.image_gen.is_none());
}

#[test]
fn image_gen_expand_success_and_failure() {
    let mut app = test_app();
    let cid = app.characters.first().unwrap().id;
    press(&mut app, Message::ImageGenOpen(cid));
    press(&mut app, Message::GenApplyScene(2));
    // 正常扩写
    press(&mut app, Message::GenExpandPrompt);
    assert_eq!(app.image_gen.as_ref().unwrap().expand, crate::app::GenExpand::Loading);
    tick_future(&mut app, 2000);
    let prompt = app.image_gen.as_ref().unwrap().prompt.text();
    assert!(!prompt.trim().is_empty(), "扩写结果应填入提示词文本域");

    // 扩写失败一次：保留原有提示词，不覆盖
    let old_prompt = prompt.clone();
    press(&mut app, Message::ToggleFailExpandOnce);
    press(&mut app, Message::GenExpandPrompt);
    tick_future(&mut app, 2000);
    let st = app.image_gen.as_ref().unwrap();
    assert!(matches!(st.expand, crate::app::GenExpand::Failed(_)));
    assert_eq!(st.prompt.text(), old_prompt);
}

#[test]
fn gen_ref_picker_and_escape_layers() {
    let mut app = test_app();
    let cid = app.characters.first().unwrap().id;
    press(&mut app, Message::ImageGenOpen(cid));

    // 从图片库选择参考图（嵌套在选择器之上）
    press(&mut app, Message::GenRefPickOpen);
    assert_eq!(app.modal, Modal::RefPicker);
    assert!(app.picker.as_ref().map(|p| p.for_gen).unwrap_or(false));

    // 选择第一张图并确认
    press(&mut app, Message::Focus(FocusKey::PickerImage(0)));
    press(&mut app, Message::KeyActivate);
    assert_eq!(app.picker.as_ref().map(|p| p.picked.len()), Some(1));
    press(&mut app, Message::Focus(FocusKey::PickerConfirm));
    press(&mut app, Message::KeyActivate);
    assert_eq!(app.modal, Modal::ImageGen);
    assert_eq!(app.image_gen.as_ref().map(|g| g.refs.len()), Some(1));

    // 本地上传本地参考图 + 移除
    press(&mut app, Message::GenUploadRef);
    assert_eq!(app.image_gen.as_ref().map(|g| g.refs.len()), Some(2));
    press(&mut app, Message::GenRefRemove(1));
    assert_eq!(app.image_gen.as_ref().map(|g| g.refs.len()), Some(1));

    // Esc 逐层：选择器 → 生成弹窗 → 关闭
    press(&mut app, Message::GenRefPickOpen);
    assert_eq!(app.modal, Modal::RefPicker);
    press(&mut app, Message::KeyEscape);
    assert_eq!(app.modal, Modal::ImageGen);
    assert!(app.image_gen.is_some());
    press(&mut app, Message::KeyEscape);
    assert_eq!(app.modal, Modal::None);
    assert!(app.image_gen.is_none());

    // 没有项目时仍可新建、选择角色 toast 类型可访问
    assert!(app.toasts.iter().all(|t| t.kind != ToastKind::Warning));
}
