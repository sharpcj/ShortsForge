//! 键盘与焦点：全局快捷键处理、自定义 Tab 焦点顺序、焦点还原。

use iced::widget::{operation, Id};
use iced::Task;

use crate::app::*;
use crate::message::Message;
use crate::model::{SCENES, SCENE_PRIMARY};
use crate::theme::ThemeMode;
use crate::update;

// ---------------------------------------------------------------------------
// 文本输入控件 id 与聚焦
// ---------------------------------------------------------------------------

pub fn text_id(app: &App, key: &FocusKey) -> Option<Id> {
    match key {
        FocusKey::HistorySearch => Some(app.id_search.clone()),
        FocusKey::TitleEdit => Some(app.id_title.clone()),
        FocusKey::BriefEditor => Some(app.id_brief.clone()),
        FocusKey::PromptEditor => Some(app.id_prompt.clone()),
        FocusKey::PickerSearch => Some(app.id_picker.clone()),
        FocusKey::NameInput => Some(app.id_name.clone()),
        _ => None,
    }
}

/// 取消所有输入框的真实焦点。
pub fn unfocus_task() -> Task<Message> {
    iced::advanced::widget::operate(
        iced::advanced::widget::operation::focusable::unfocus::<Message>(),
    )
}

/// 查询各文本输入框当前是否持有真实焦点，用于同步自定义焦点状态。
pub fn probe_task(app: &App) -> Task<Message> {
    let mut tasks = Vec::new();
    for key in [
        FocusKey::HistorySearch,
        FocusKey::TitleEdit,
        FocusKey::BriefEditor,
        FocusKey::PromptEditor,
    ] {
        if let Some(id) = text_id(app, &key) {
            let k = key.clone();
            tasks.push(operation::is_focused(id).map(move |f| Message::FocusProbed(k.clone(), f)));
        }
    }
    Task::batch(tasks)
}

/// 应用自定义焦点：文本控件同时移动真实的 iced 焦点；其他控件则移除输入焦点。
pub fn apply_focus(app: &mut App, key: Option<FocusKey>) -> Task<Message> {
    app.kbd_focus = key.clone();
    match key {
        Some(k) if k.is_text() => {
            app.text_active = Some(k.clone());
            match text_id(app, &k) {
                Some(id) => operation::focus(id),
                None => Task::none(),
            }
        }
        _ => {
            app.text_active = None;
            unfocus_task()
        }
    }
}

/// 聚焦到文本控件并把光标移到末尾（用于新建会话 / 示例描述等）。
pub fn focus_text_end(app: &mut App, key: FocusKey) -> Task<Message> {
    app.kbd_focus = Some(key.clone());
    app.text_active = Some(key.clone());
    match text_id(app, &key) {
        Some(id) => Task::batch([
            operation::focus(id.clone()),
            operation::move_cursor_to_end(id),
        ]),
        None => Task::none(),
    }
}

pub fn restore_focus(app: &mut App) -> Task<Message> {
    let prev = app.focus_return.take();
    apply_focus(app, prev)
}

pub fn is_text_active(app: &App) -> bool {
    app.kbd_focus.as_ref().map(|k| k.is_text()).unwrap_or(false)
        || app.text_active.is_some()
}

// ---------------------------------------------------------------------------
// 焦点顺序
// ---------------------------------------------------------------------------

pub fn focus_order(app: &App) -> Vec<FocusKey> {
    match app.modal {
        Modal::Save => {
            let mut v = Vec::new();
            for c in &app.characters {
                v.push(FocusKey::SaveChar(c.id));
            }
            if let Some(save) = app.save.as_ref() {
                let cur = save
                    .char_id
                    .and_then(|c| app.character(c))
                    .or_else(|| app.characters.first());
                if let Some(c) = cur {
                    for g in &c.groups {
                        v.push(FocusKey::SaveGroup(g.id));
                    }
                }
            }
            v.push(FocusKey::SaveCancel);
            v.push(FocusKey::SaveConfirm);
            return v;
        }
        Modal::Shortcuts => {
            return vec![FocusKey::ShortcutsClose];
        }
        Modal::ThemeMenu => {
            return vec![
                FocusKey::ThemeOption(ThemeMode::System),
                FocusKey::ThemeOption(ThemeMode::Light),
                FocusKey::ThemeOption(ThemeMode::Dark),
            ];
        }
        Modal::BellMenu => {
            let mut v = vec![FocusKey::BellAllRead];
            for n in &app.notifications {
                v.push(FocusKey::BellItem(n.id));
            }
            v.push(FocusKey::BellJobs);
            return v;
        }
        Modal::Preview => {
            return vec![FocusKey::PreviewFavorite, FocusKey::PreviewSave];
        }
        Modal::RefPicker => {
            let mut v = vec![FocusKey::PickerSearch];
            for c in &app.characters {
                v.push(FocusKey::PickerChar(c.id));
            }
            if let Some(p) = app.picker.as_ref() {
                if let Some(c) = app.character(p.char_id).or_else(|| app.characters.first()) {
                    v.push(FocusKey::PickerGroup(0));
                    for g in &c.groups {
                        v.push(FocusKey::PickerGroup(g.id));
                    }
                }
            }
            for i in 0..app.picker_visible().len() {
                v.push(FocusKey::PickerImage(i));
            }
            v.push(FocusKey::PickerUpload);
            v.push(FocusKey::PickerCancel);
            v.push(FocusKey::PickerConfirm);
            return v;
        }
        Modal::Palette => return Vec::new(),
        Modal::NameDialog => return vec![FocusKey::NameInput],
        Modal::ProjectDialog
        | Modal::NewCharacter
        | Modal::MoveImage
        | Modal::ImageGen
        | Modal::ImagePreview
        | Modal::ProjectPicker => {
            return Vec::new();
        }
        Modal::None => {}
    }

    let mut v = Vec::new();
    if app.page != Page::Studio {
        v.push(FocusKey::SidebarToggle);
        v.push(FocusKey::OpenPalette);
        v.push(FocusKey::EngineStatus);
        v.push(FocusKey::ThemeButton);
        v.push(FocusKey::BellButton);
        for p in page_order() {
            v.push(FocusKey::Nav(p));
        }
        if app.page == Page::Characters {
            v.push(FocusKey::TitleNew);
        }
        return v;
    }

    let w = app.window_size.width;
    let history_drawer = w < 1200.0 && app.studio.history_open;
    let inspector_drawer = w < 1024.0 && app.studio.inspector_open;

    if history_drawer && !inspector_drawer {
        v.push(FocusKey::OpenHistory);
        push_history_keys(app, &mut v);
        return v;
    }
    if inspector_drawer && !history_drawer {
        v.push(FocusKey::OpenInspector);
        push_inspector_keys(app, &mut v);
        return v;
    }

    // 常规三栏 / 两栏
    v.push(FocusKey::SidebarToggle);
    v.push(FocusKey::OpenPalette);
    v.push(FocusKey::EngineStatus);
    v.push(FocusKey::ThemeButton);
    v.push(FocusKey::BellButton);
    for p in page_order() {
        v.push(FocusKey::Nav(p));
    }
    v.push(FocusKey::TitleNew);
    if w < 1200.0 {
        v.push(FocusKey::OpenHistory);
    }
    if w < 1024.0 {
        v.push(FocusKey::OpenInspector);
    }

    // 历史面板（停靠时）
    if w >= 1200.0 {
        push_history_keys(app, &mut v);
    }

    // 画布工具
    v.push(FocusKey::ViewGrid);
    v.push(FocusKey::ViewLarge);
    if app.studio.view == ViewMode::Grid {
        v.push(FocusKey::ColCycle);
    }
    v.push(FocusKey::Filter(CanvasFilter::All));
    v.push(FocusKey::Filter(CanvasFilter::Favorite));
    v.push(FocusKey::Filter(CanvasFilter::Archived));
    v.push(FocusKey::SortToggle);
    v.push(FocusKey::CompareToggle);

    // 瓦片
    if let Some(s) = app.active_session() {
        for id in app.visible_tile_ids(s) {
            v.push(FocusKey::Tile(id));
        }
    }

    // 检查器（停靠时）
    if w >= 1024.0 {
        push_inspector_keys(app, &mut v);
    }
    v
}

fn push_history_keys(app: &App, v: &mut Vec<FocusKey>) {
    v.push(FocusKey::HistorySearch);
    v.push(FocusKey::HistoryNew);
    for s in &app.sessions {
        if s.matches(&app.studio.search) {
            v.push(FocusKey::Session(s.id));
        }
    }
}

fn push_inspector_keys(app: &App, v: &mut Vec<FocusKey>) {
    v.push(FocusKey::TitleEdit);
    v.push(FocusKey::CharTrigger);
    if app
        .active_session()
        .and_then(|s| s.character_id)
        .is_some()
    {
        v.push(FocusKey::GroupTrigger);
    }
    v.push(FocusKey::NewCharacter);
    if let Some(s) = app.active_session() {
        let shown = s.refs.len().min(4);
        let slot_count = if s.refs.len() >= 4 { 4 } else { shown + 1 };
        for i in 0..slot_count {
            v.push(FocusKey::Slot(i));
        }
    }
    v.push(FocusKey::UploadMock);
    let scene_count = if app.studio.open_menu == InspectorMenu::SceneMore {
        SCENES.len()
    } else {
        SCENE_PRIMARY.min(SCENES.len())
    };
    for i in 0..scene_count {
        v.push(FocusKey::Scene(i));
    }
    v.push(FocusKey::BriefEditor);
    v.push(FocusKey::PromptEditor);
    let can_expand = app
        .active_session()
        .map(|s| !s.brief_text().trim().is_empty())
        .unwrap_or(false)
        && app.expand == ExpandState::Idle
        && !app.offline;
    if can_expand {
        v.push(FocusKey::ExpandBtn);
    }
    v.push(FocusKey::SizeTrigger);
    for n in 1..=4u8 {
        v.push(FocusKey::Count(n));
    }
    if app.generating_for_active() {
        v.push(FocusKey::CancelBtn);
    } else {
        let ready = app
            .active_session()
            .map(|s| s.can_generate_input())
            .unwrap_or(false)
            && !app.offline
            && app.generating.is_none();
        if ready {
            v.push(FocusKey::GenerateBtn);
        }
    }
    if app.modal == Modal::Save {
        v.push(FocusKey::SaveCancel);
        v.push(FocusKey::SaveConfirm);
    }
}

// ---------------------------------------------------------------------------
// Tab / 激活
// ---------------------------------------------------------------------------

pub fn tab(app: &mut App, shift: bool) -> Task<Message> {
    let order = focus_order(app);
    if order.is_empty() {
        return Task::none();
    }
    let cur = app
        .kbd_focus
        .as_ref()
        .and_then(|k| order.iter().position(|o| o == k));
    let next = match (cur, shift) {
        (Some(i), false) => (i + 1) % order.len(),
        (Some(i), true) => (i + order.len() - 1) % order.len(),
        (None, false) => 0,
        (None, true) => order.len() - 1,
    };
    let key = order[next].clone();
    apply_focus(app, Some(key))
}

/// 对当前自定义焦点执行与 Enter / Space 等价的激活。
pub fn activate(app: &mut App, key: FocusKey) -> Task<Message> {
    match key {
        FocusKey::SidebarToggle => update::update(app, Message::SidebarToggle),
        FocusKey::OpenPalette => update::update(app, Message::OpenPalette),
        FocusKey::EngineStatus => update::update(app, Message::Nav(Page::Settings)),
        FocusKey::ThemeButton => update::update(app, Message::OpenThemeMenu),
        FocusKey::BellButton => update::update(app, Message::OpenBellMenu),
        FocusKey::Nav(p) => update::update(app, Message::Nav(p)),
        FocusKey::OpenHistory => update::update(app, Message::OpenHistoryDrawer),
        FocusKey::OpenInspector => update::update(app, Message::OpenInspectorDrawer),
        FocusKey::TitleNew | FocusKey::HistoryNew => update::update(app, Message::NewSession),
        FocusKey::Session(id) => update::update(app, Message::SelectSession(id)),
        FocusKey::ViewGrid => update::update(app, Message::SetView(ViewMode::Grid)),
        FocusKey::ViewLarge => update::update(app, Message::SetView(ViewMode::Large)),
        FocusKey::ColCycle => update::update(app, Message::CycleCols),
        FocusKey::Filter(f) => update::update(app, Message::SetFilter(f)),
        FocusKey::SortToggle => update::update(app, Message::ToggleSort),
        FocusKey::CompareToggle => update::update(app, Message::ToggleCompare),
        FocusKey::Tile(id) => match app.active_session().and_then(|s| s.tile(id)).map(|t| &t.state) {
            Some(TileState::Done(_)) => update::update(app, Message::TilePreview(id)),
            Some(TileState::Failed(_)) => update::update(app, Message::TileRetry(id)),
            _ => Task::none(),
        },
        FocusKey::HistorySearch | FocusKey::TitleEdit | FocusKey::BriefEditor | FocusKey::PromptEditor => {
            Task::none()
        }
        FocusKey::CharTrigger => update::update(app, Message::ToggleMenu(InspectorMenu::Character)),
        FocusKey::GroupTrigger => update::update(app, Message::ToggleMenu(InspectorMenu::Group)),
        FocusKey::NewCharacter => update::update(app, Message::NewCharacter),
        FocusKey::Slot(i) => update::update(app, Message::RefSlot(i)),
        FocusKey::UploadMock => update::update(app, Message::UploadMock),
        FocusKey::RefPrev => update::update(app, Message::RefMove(0, -1)),
        FocusKey::RefNext => update::update(app, Message::RefMove(0, 1)),
        FocusKey::Scene(i) => update::update(app, Message::ApplyScene(i)),
        FocusKey::ExpandBtn => update::update(app, Message::ExpandPrompt),
        FocusKey::SizeTrigger => update::update(app, Message::ToggleMenu(InspectorMenu::Size)),
        FocusKey::Count(n) => update::update(app, Message::SetCount(n)),
        FocusKey::GenerateBtn => update::update(app, Message::Generate),
        FocusKey::CancelBtn => update::update(app, Message::CancelGenerate),
        FocusKey::SaveCancel => update::update(app, Message::SaveCancel),
        FocusKey::SaveConfirm => update::update(app, Message::SaveConfirm),
        FocusKey::SaveChar(id) => update::update(app, Message::SaveChar(id)),
        FocusKey::SaveGroup(id) => update::update(app, Message::SaveGroup(id)),
        FocusKey::NameInput => Task::none(),
        FocusKey::PickerSearch => Task::none(),
        FocusKey::PickerChar(id) => {
            let t = update::update(app, Message::PickerChar(id));
            let next = if app.picker_visible().is_empty() {
                FocusKey::PickerChar(id)
            } else {
                FocusKey::PickerImage(0)
            };
            Task::batch([t, apply_focus(app, Some(next))])
        }
        FocusKey::PickerGroup(gid) => {
            let t = update::update(app, Message::PickerGroup(gid));
            let next = if app.picker_visible().is_empty() {
                FocusKey::PickerGroup(gid)
            } else {
                FocusKey::PickerImage(0)
            };
            Task::batch([t, apply_focus(app, Some(next))])
        }
        FocusKey::PickerImage(i) => {
            if let Some((key, _)) = app.picker_visible().get(i) {
                let key = *key;
                update::update(app, Message::PickerToggle(key))
            } else {
                Task::none()
            }
        }
        FocusKey::PickerUpload => update::update(app, Message::PickerUpload),
        FocusKey::PickerConfirm => update::update(app, Message::PickerConfirm),
        FocusKey::PickerCancel => update::update(app, Message::PickerCancel),
        FocusKey::PreviewFavorite => update::update(app, Message::PreviewFavorite),
        FocusKey::PreviewSave => update::update(app, Message::PreviewSave),
        FocusKey::ThemeOption(mode) => update::update(app, Message::SetThemeMode(mode)),
        FocusKey::BellAllRead => update::update(app, Message::ReadAllNotifications),
        FocusKey::BellItem(id) => update::update(app, Message::ReadNotification(id)),
        FocusKey::BellJobs => update::update(app, Message::Nav(Page::Jobs)),
        FocusKey::ShortcutsClose => update::update(app, Message::CloseShortcuts),
    }
}

// ---------------------------------------------------------------------------
// 快捷键消息
// ---------------------------------------------------------------------------

/// 返回 `Some(task)` 表示该消息由键盘模块处理；`None` 交由主更新函数。
pub fn try_handle(app: &mut App, msg: &Message) -> Option<Task<Message>> {
    match msg {
        Message::Focus(key) => Some(apply_focus(app, Some(key.clone()))),
        Message::Blur => Some(apply_focus(app, None)),
        Message::FocusTab(shift) => Some(tab(app, *shift)),
        Message::FocusProbe => Some(probe_task(app)),
        Message::FocusProbed(key, focused) => {
            if *focused {
                app.text_active = Some(key.clone());
                if app.kbd_focus.as_ref() != Some(key) {
                    app.kbd_focus = Some(key.clone());
                }
            } else if app.text_active.as_ref() == Some(key) {
                app.text_active = None;
            }
            Some(Task::none())
        }
        Message::KeyEscape => Some(escape(app)),
        Message::KeyTab(shift) => Some(tab(app, *shift)),
        Message::KeyActivate => Some(handle_activate(app)),
        Message::KeySpace => Some(handle_space(app)),
        Message::KeyFavorite => Some(handle_favorite(app)),
        Message::KeyDelete => Some(handle_delete(app)),
        Message::KeyRefMove(d) => Some(handle_ref_move(app, *d)),
        Message::KeyHelp => Some(handle_help(app)),
        Message::KeyArrow(d) => Some(handle_arrow(app, *d)),
        Message::KeyMod(ch) => Some(handle_mod(app, *ch)),
        Message::KeyModEnter => {
            if app.modal == Modal::None && app.page == Page::Studio {
                app.kbd_focus = None;
                Some(update::update(app, Message::Generate))
            } else {
                Some(Task::none())
            }
        }
        Message::KeyDigit(d) => {
            if app.modal == Modal::None {
                if let Some(p) = Page::from_shortcut(char::from_digit(*d as u32, 10).unwrap_or('1')) {
                    return Some(update::update(app, Message::Nav(p)));
                }
            }
            Some(Task::none())
        }
        _ => None,
    }
}

fn handle_activate(app: &mut App) -> Task<Message> {
    match app.modal {
        Modal::Palette => {
            // 命令面板的 Enter 由输入框 on_submit 处理，避免重复触发
            Task::none()
        }
        Modal::Save => {
            if is_saving(app) {
                return Task::none();
            }
            match app.kbd_focus.clone() {
                Some(key) if key != FocusKey::SaveConfirm => activate(app, key),
                _ => {
                    app.kbd_focus = Some(FocusKey::SaveConfirm);
                    update::update(app, Message::SaveConfirm)
                }
            }
        }
        Modal::RefPicker
        | Modal::Shortcuts
        | Modal::ThemeMenu
        | Modal::BellMenu
        | Modal::Preview
        | Modal::NameDialog
        | Modal::ProjectDialog
        | Modal::NewCharacter
        | Modal::MoveImage
        | Modal::ImagePreview
        | Modal::ImageGen
        | Modal::ProjectPicker => {
            match app.kbd_focus.clone() {
                Some(key) if !key.is_text() => activate(app, key),
                _ => Task::none(),
            }
        }
        Modal::None => {
            if is_text_active(app) {
                return Task::none();
            }
            match app.kbd_focus.clone() {
                Some(key) if !key.is_text() => activate(app, key),
                _ => Task::none(),
            }
        }
    }
}

fn is_saving(app: &App) -> bool {
    app.save
        .as_ref()
        .map(|s| s.status == SaveStatus::Saving)
        .unwrap_or(false)
}

fn handle_space(app: &mut App) -> Task<Message> {
    match app.modal {
        Modal::Preview => update::update(app, Message::PreviewToggleZoom),
        Modal::None => {
            if is_text_active(app) {
                return Task::none();
            }
            match app.kbd_focus.clone() {
                Some(FocusKey::Tile(id)) => update::update(app, Message::TilePreview(id)),
                Some(key) if !key.is_text() => activate(app, key),
                _ => Task::none(),
            }
        }
        _ => Task::none(),
    }
}

fn handle_favorite(app: &mut App) -> Task<Message> {
    match app.modal {
        Modal::Preview => update::update(app, Message::PreviewFavorite),
        Modal::None => {
            if is_text_active(app) {
                return Task::none();
            }
            match app.kbd_focus.clone() {
                Some(FocusKey::Tile(id)) => update::update(app, Message::TileFavorite(id)),
                _ => Task::none(),
            }
        }
        _ => Task::none(),
    }
}

fn handle_delete(app: &mut App) -> Task<Message> {
    if app.modal != Modal::None || is_text_active(app) {
        return Task::none();
    }
    match app.kbd_focus.clone() {
        Some(FocusKey::Slot(i)) => {
            let has = app
                .active_session()
                .map(|s| i < s.refs.len())
                .unwrap_or(false);
            if has {
                update::update(app, Message::RefRemove(i))
            } else {
                Task::none()
            }
        }
        _ => Task::none(),
    }
}

fn handle_ref_move(app: &mut App, delta: isize) -> Task<Message> {
    if app.modal != Modal::None || is_text_active(app) {
        return Task::none();
    }
    let Some(FocusKey::Slot(i)) = app.kbd_focus.clone() else {
        return Task::none();
    };
    let len = app.active_session().map(|s| s.refs.len()).unwrap_or(0);
    if i >= len {
        return Task::none();
    }
    let j = i as isize + delta;
    if j < 0 || j as usize >= len {
        return Task::none();
    }
    let t = update::update(app, Message::RefMove(i, delta));
    Task::batch([t, apply_focus(app, Some(FocusKey::Slot(j as usize)))])
}

fn handle_help(app: &mut App) -> Task<Message> {
    if is_text_active(app) && app.modal == Modal::None {
        return Task::none();
    }
    match app.modal {
        Modal::None => update::update(app, Message::OpenShortcuts),
        Modal::Shortcuts => update::update(app, Message::CloseShortcuts),
        _ => Task::none(),
    }
}

fn handle_arrow(app: &mut App, d: isize) -> Task<Message> {
    match app.modal {
        Modal::Preview => {
            if d < 0 {
                update::update(app, Message::PreviewPrev)
            } else {
                update::update(app, Message::PreviewNext)
            }
        }
        Modal::Palette => update::update(app, Message::PaletteMove(d)),
        Modal::RefPicker => {
            let len = app.picker_visible().len();
            if let Some(FocusKey::PickerImage(i)) = app.kbd_focus.clone() {
                if len == 0 {
                    return Task::none();
                }
                let next = (i as isize + d).clamp(0, len as isize - 1) as usize;
                return apply_focus(app, Some(FocusKey::PickerImage(next)));
            }
            Task::none()
        }
        Modal::ThemeMenu | Modal::BellMenu => {
            let order = focus_order(app);
            if order.is_empty() {
                return Task::none();
            }
            let cur = app
                .kbd_focus
                .as_ref()
                .and_then(|k| order.iter().position(|o| o == k))
                .unwrap_or(0);
            let next = (cur as isize + d).rem_euclid(order.len() as isize) as usize;
            apply_focus(app, Some(order[next].clone()))
        }
        _ => Task::none(),
    }
}

fn handle_mod(app: &mut App, ch: char) -> Task<Message> {
    match ch {
        'k' => {
            if app.modal == Modal::Palette {
                update::update(app, Message::KeyEscape)
            } else if app.modal == Modal::None {
                update::update(app, Message::OpenPalette)
            } else {
                Task::none()
            }
        }
        'b' => {
            if app.modal == Modal::None {
                update::update(app, Message::SidebarToggle)
            } else {
                Task::none()
            }
        }
        'n' => {
            if app.modal == Modal::None && !is_text_active(app) {
                update::update(app, Message::ProjectNewDialog)
            } else {
                Task::none()
            }
        }
        _ => Task::none(),
    }
}

// ---------------------------------------------------------------------------
// Esc 逐层关闭
// ---------------------------------------------------------------------------

pub fn escape(app: &mut App) -> Task<Message> {
    match app.modal {
        Modal::Palette | Modal::Shortcuts | Modal::ThemeMenu | Modal::BellMenu => {
            app.modal = Modal::None;
            restore_focus(app)
        }
        Modal::Preview => {
            app.preview = None;
            app.modal = Modal::None;
            restore_focus(app)
        }
        Modal::Save => {
            if is_saving(app) {
                return Task::none();
            }
            app.save = None;
            app.save_pending = None;
            if app.preview.is_some() {
                app.modal = Modal::Preview;
                apply_focus(app, Some(FocusKey::PreviewFavorite))
            } else {
                app.modal = Modal::None;
                restore_focus(app)
            }
        }
        Modal::RefPicker => {
            let for_gen = app.picker.as_ref().map(|p| p.for_gen).unwrap_or(false);
            app.picker = None;
            if for_gen && app.image_gen.is_some() {
                app.modal = Modal::ImageGen;
                Task::none()
            } else {
                app.modal = Modal::None;
                restore_focus(app)
            }
        }
        Modal::NameDialog => {
            app.name_dialog = None;
            app.modal = Modal::None;
            restore_focus(app)
        }
        Modal::ProjectDialog => {
            app.project_dialog = None;
            app.modal = Modal::None;
            restore_focus(app)
        }
        Modal::NewCharacter => {
            app.new_character = None;
            app.modal = Modal::None;
            restore_focus(app)
        }
        Modal::MoveImage => {
            app.move_image = None;
            app.modal = Modal::None;
            restore_focus(app)
        }
        Modal::ImagePreview => {
            app.image_preview = None;
            app.modal = Modal::None;
            restore_focus(app)
        }
        Modal::ProjectPicker => {
            app.project_picker_open = false;
            app.modal = Modal::None;
            restore_focus(app)
        }
        Modal::ImageGen => {
            if let Some(state) = app.image_gen.as_ref() {
                if state.generating || state.saving {
                    return Task::none();
                }
            }
            app.image_gen = None;
            app.modal = Modal::None;
            restore_focus(app)
        }
        Modal::None => {
            if app.page == Page::Studio {
                if app.studio.compare.is_some() {
                    app.studio.compare = None;
                    return restore_focus(app);
                }
                if app.window_size.width < 1024.0 && app.studio.inspector_open {
                    app.studio.inspector_open = false;
                    return restore_focus(app);
                }
                if app.window_size.width < 1200.0 && app.studio.history_open {
                    app.studio.history_open = false;
                    return restore_focus(app);
                }
                if app.studio.open_menu != InspectorMenu::None {
                    app.studio.open_menu = InspectorMenu::None;
                    return Task::none();
                }
            }
            if app.kbd_focus.as_ref() == Some(&FocusKey::HistorySearch) && !app.studio.search.is_empty() {
                app.studio.search.clear();
                return Task::none();
            }
            if is_text_active(app) {
                return apply_focus(app, None);
            }
            if app.kbd_focus.is_some() {
                return apply_focus(app, None);
            }
            if !app.studio.search.is_empty() {
                app.studio.search.clear();
            }
            Task::none()
        }
    }
}
