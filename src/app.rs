//! 应用状态模型（单一状态树）与业务辅助方法。

use std::time::Instant;

use iced::widget::{Id, svg, text_editor};
use iced::{Color, Size, Size as WindowSize, window};

use crate::auto::Auto;
use crate::message::Message;
use crate::model::{self, Character, Group, LibImage, SceneTemplate, SizeOption};
use crate::theme::{Config, Palette, ThemeMode};

pub type TileId = u64;

// ---------------------------------------------------------------------------
// 页面与导航
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Projects,
    ProjectDetail,
    TaskCreate,
    TaskDetail,
    Characters,
    CharacterDetail,
    Assets,
    Jobs,
    Settings,
    /// 旧的独立图片生成工作台（保留代码，不再出现在主导航与页面入口）。
    Studio,
}

pub struct NavItem {
    pub page: Page,
    pub label: &'static str,
    pub icon: &'static str,
    pub shortcut: &'static str,
}

pub struct NavGroup {
    pub title: &'static str,
    pub items: &'static [NavItem],
}

pub const NAV_GROUPS: &[NavGroup] = &[
    NavGroup {
        title: "工作区",
        items: &[
            NavItem { page: Page::Home, label: "首页", icon: "flame", shortcut: "1" },
            NavItem { page: Page::Projects, label: "项目", icon: "clapperboard", shortcut: "2" },
            NavItem { page: Page::Characters, label: "图片素材", icon: "images", shortcut: "3" },
            NavItem { page: Page::Assets, label: "媒体素材", icon: "film", shortcut: "4" },
        ],
    },
    NavGroup {
        title: "系统",
        items: &[
            NavItem { page: Page::Jobs, label: "任务中心", icon: "list-tasks", shortcut: "5" },
            NavItem { page: Page::Settings, label: "设置", icon: "settings", shortcut: "6" },
        ],
    },
];

pub fn page_order() -> [Page; 6] {
    [
        Page::Home,
        Page::Projects,
        Page::Characters,
        Page::Assets,
        Page::Jobs,
        Page::Settings,
    ]
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Home => "首页",
            Page::Studio => "图片生成",
            Page::Characters | Page::CharacterDetail => "图片素材",
            Page::Assets => "媒体素材",
            Page::Projects | Page::ProjectDetail | Page::TaskCreate | Page::TaskDetail => "项目",
            Page::Jobs => "任务中心",
            Page::Settings => "设置",
        }
    }

    /// 导航高亮归属：详情页高亮其列表入口。
    pub fn nav_parent(self) -> Page {
        match self {
            Page::ProjectDetail | Page::TaskCreate | Page::TaskDetail => Page::Projects,
            Page::CharacterDetail => Page::Characters,
            Page::Studio => Page::Characters,
            other => other,
        }
    }

    pub fn from_shortcut(digit: char) -> Option<Page> {
        let idx = digit.to_digit(10)? as usize;
        if (1..=6).contains(&idx) {
            Some(page_order()[idx - 1])
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// 会话与结果
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    Today,
    Yesterday,
    Earlier,
}

impl Day {
    pub fn label(self) -> &'static str {
        match self {
            Day::Today => "今天",
            Day::Yesterday => "昨天",
            Day::Earlier => "更早",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RefImage {
    pub key: &'static str,
    pub title: String,
    #[allow(dead_code)]
    pub uploaded: bool,
    /// 拖入的真实 SVG 文件（None 表示使用内嵌 Mock 素材）。
    pub file: Option<svg::Handle>,
}

#[derive(Debug, Clone)]
pub struct ArchiveRef {
    pub character_id: u64,
    pub character_name: String,
    pub group_id: u64,
    pub group_name: String,
    pub saved_at: &'static str,
}

#[derive(Debug, Clone)]
pub struct DoneTile {
    pub asset: &'static str,
    pub favorite: bool,
    pub archived: Option<ArchiveRef>,
    pub seed: u64,
    pub elapsed_ms: u32,
    pub created: &'static str,
    pub target_size: &'static str,
}

#[derive(Debug, Clone)]
pub struct PendingTile {
    pub progress: f32,
    pub stage: &'static str,
}

#[derive(Debug, Clone)]
pub enum TileState {
    Done(DoneTile),
    Failed(String),
    Pending(PendingTile),
}

impl TileState {
    pub fn is_done(&self) -> bool {
        matches!(self, TileState::Done(_))
    }
    pub fn is_failed(&self) -> bool {
        matches!(self, TileState::Failed(_))
    }
    pub fn is_pending(&self) -> bool {
        matches!(self, TileState::Pending(_))
    }
}

#[derive(Debug, Clone)]
pub struct Tile {
    pub id: TileId,
    pub batch: u32,
    pub state: TileState,
    /// 新生成的结果记录出现时间，用于 180ms 淡入 + 4px 上移（降低动效时省略）。
    pub appeared: Option<Instant>,
}

impl Tile {
    pub fn done(&self) -> Option<&DoneTile> {
        match &self.state {
            TileState::Done(d) => Some(d),
            _ => None,
        }
    }
    pub fn done_mut(&mut self) -> Option<&mut DoneTile> {
        match &mut self.state {
            TileState::Done(d) => Some(d),
            _ => None,
        }
    }
    /// 瓦片在网格中的展示宽高比：完成图使用原图比例，占位/失败使用目标画幅比例。
    pub fn aspect(&self, session_size: &'static SizeOption) -> f32 {
        match &self.state {
            TileState::Done(d) => {
                let (w, h) = crate::assets::dims(d.asset);
                w as f32 / h as f32
            }
            _ => session_size.aspect(),
        }
    }
}

pub struct Session {
    pub id: u64,
    pub title: String,
    pub day: Day,
    pub time: &'static str,
    pub brief: text_editor::Content,
    pub prompt: text_editor::Content,
    pub size: &'static str,
    pub count: u8,
    pub refs: Vec<RefImage>,
    pub character_id: Option<u64>,
    pub group_id: Option<u64>,
    pub tiles: Vec<Tile>,
    pub batch_seq: u32,
    pub cancelled: bool,
    #[allow(dead_code)]
    pub info_dismissed: bool,
    #[allow(dead_code)]
    pub seed_counter: u64,
}

impl Session {
    pub fn size_option(&self) -> &'static SizeOption {
        model::size_option(self.size)
    }

    pub fn brief_text(&self) -> String {
        self.brief.text()
    }

    pub fn prompt_text(&self) -> String {
        self.prompt.text()
    }

    pub fn brief_chars(&self) -> usize {
        self.brief_text().chars().count()
    }

    /// 生成时的有效提示词：最终提示词为空则回退到生成描述（与源业务一致）。
    #[allow(dead_code)]
    pub fn effective_prompt(&self) -> String {
        let prompt = self.prompt_text();
        if prompt.trim().is_empty() {
            self.brief_text()
        } else {
            prompt
        }
    }

    pub fn can_generate_input(&self) -> bool {
        !self.brief_text().trim().is_empty() || !self.prompt_text().trim().is_empty()
    }

    pub fn done_count(&self) -> usize {
        self.tiles.iter().filter(|t| t.state.is_done()).count()
    }

    pub fn failed_count(&self) -> usize {
        self.tiles.iter().filter(|t| t.state.is_failed()).count()
    }

    pub fn archived_count(&self) -> usize {
        self.tiles
            .iter()
            .filter(|t| t.done().map(|d| d.archived.is_some()).unwrap_or(false))
            .count()
    }

    pub fn pending_count(&self) -> usize {
        self.tiles.iter().filter(|t| t.state.is_pending()).count()
    }

    #[allow(dead_code)]
    pub fn has_favorite(&self) -> bool {
        self.tiles
            .iter()
            .any(|t| t.done().map(|d| d.favorite).unwrap_or(false))
    }

    #[allow(dead_code)]
    pub fn has_archived(&self) -> bool {
        self.archived_count() > 0
    }

    /// 侧栏 / 列表缩略图：第一张已完成（或正在生成）的瓦片资源。
    pub fn thumbnail(&self) -> Option<&'static str> {
        self.tiles.iter().find_map(|t| match &t.state {
            TileState::Done(d) => Some(d.asset),
            _ => None,
        })
    }

    /// 历史搜索：按标题、生成描述或提示词片段过滤（不区分大小写）。
    pub fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        self.title.to_lowercase().contains(&q)
            || self.brief_text().to_lowercase().contains(&q)
            || self.prompt_text().to_lowercase().contains(&q)
    }

    pub fn tile(&self, id: TileId) -> Option<&Tile> {
        self.tiles.iter().find(|t| t.id == id)
    }

    pub fn tile_mut(&mut self, id: TileId) -> Option<&mut Tile> {
        self.tiles.iter_mut().find(|t| t.id == id)
    }
}

// ---------------------------------------------------------------------------
// 工作台局部状态
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Grid,
    Large,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cols {
    Auto,
    C2,
    C3,
    C4,
}

impl Cols {
    pub fn label(self) -> &'static str {
        match self {
            Cols::Auto => "自动",
            Cols::C2 => "2 列",
            Cols::C3 => "3 列",
            Cols::C4 => "4 列",
        }
    }
    pub fn next(self) -> Cols {
        match self {
            Cols::Auto => Cols::C2,
            Cols::C2 => Cols::C3,
            Cols::C3 => Cols::C4,
            Cols::C4 => Cols::Auto,
        }
    }
    pub fn fixed(self) -> Option<usize> {
        match self {
            Cols::Auto => None,
            Cols::C2 => Some(2),
            Cols::C3 => Some(3),
            Cols::C4 => Some(4),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasFilter {
    All,
    Favorite,
    Archived,
}

impl CanvasFilter {
    pub fn label(self) -> &'static str {
        match self {
            CanvasFilter::All => "全部",
            CanvasFilter::Favorite => "已收藏",
            CanvasFilter::Archived => "已入库",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Newest,
    Slowest,
}

impl SortMode {
    pub fn label(self) -> &'static str {
        match self {
            SortMode::Newest => "最新在前",
            SortMode::Slowest => "按耗时",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorMenu {
    None,
    Character,
    Group,
    Size,
    SceneMore,
}

#[derive(Debug, Clone)]
pub struct Banner {
    pub kind: BannerKind,
    pub text: String,
    pub retry_tile: Option<TileId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BannerKind {
    Error,
    Info,
    Warning,
}

#[derive(Debug, Clone)]
pub struct CompareState {
    pub ratio: f32,
    pub left: TileId,
    pub right: TileId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameKind {
    NewGroup(u64),
    RenameGroup(u64, u64),
    RenameCharacter(u64),
}

#[derive(Debug, Clone)]
pub struct NameDialogState {
    pub kind: NameKind,
    pub title: String,
    pub icon: &'static str,
    pub placeholder: &'static str,
    pub value: String,
}

// ---------------------------------------------------------------------------
// H3-Maker 对齐：项目、任务、角色图片与生图弹窗状态
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub cover_key: &'static str,
    pub updated: &'static str,
    pub tasks: Vec<ProjectTask>,
}

#[derive(Debug, Clone)]
pub struct ProjectTask {
    pub id: u64,
    #[allow(dead_code)]
    pub project_id: u64,
    pub name: String,
    pub category: &'static str,
    pub stage: &'static str,
    pub updated: &'static str,
    /// 生成视频阶段进度（真实百分比）。
    pub progress: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectDialogMode {
    Create,
    EditCover(u64),
}

#[derive(Debug, Clone)]
pub struct ProjectDialogState {
    pub mode: ProjectDialogMode,
    pub name: String,
    pub description: String,
    pub cover_key: Option<&'static str>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NewCharacterState {
    pub name: String,
    pub description: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MoveImageState {
    pub character_id: u64,
    pub image_id: u64,
    pub target_group_id: u64,
}

#[derive(Debug, Clone)]
pub struct ImagePreviewState {
    pub key: &'static str,
    pub file: Option<svg::Handle>,
    pub title: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GenExpand {
    Idle,
    Loading,
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct GenCandidate {
    pub id: u64,
    pub key: &'static str,
    pub selected: bool,
}

#[derive(Debug, Clone)]
pub struct ImageGenState {
    pub character_id: u64,
    pub save_group_id: u64,
    pub brief: text_editor::Content,
    pub prompt: text_editor::Content,
    pub size: &'static str,
    pub count: u8,
    pub refs: Vec<RefImage>,
    pub generating: bool,
    pub gen_started: Option<Instant>,
    pub expand: GenExpand,
    pub expand_started: Option<Instant>,
    pub candidates: Vec<GenCandidate>,
    pub saving: bool,
    pub save_started: Option<Instant>,
    pub save_notice: Option<String>,
    pub size_menu_open: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CharUiState {
    /// 上传目标分组（0 = 未分组），对应角色详情页的分组下拉。
    pub upload_target_group: u64,
    pub upload_counter: usize,
}

#[derive(Debug, Clone)]
pub struct PickerState {
    /// 替换已有槽位（Some(i)）或追加到末尾（None）。
    pub replace: Option<usize>,
    pub char_id: u64,
    pub group_id: u64, // 0 表示「全部」
    pub query: String,
    pub picked: Vec<&'static str>,
    /// true 时确认结果写回角色详情「AI 生成图片」弹窗的参考图，而非旧会话槽位。
    pub for_gen: bool,
}

pub struct StudioState {
    pub active_session: u64,
    pub search: String,
    pub view: ViewMode,
    pub cols: Cols,
    pub filter: CanvasFilter,
    pub sort: SortMode,
    /// 已选瓦片 id，按点击顺序（对比取前两张）。
    pub selected: Vec<TileId>,
    pub large_tile: Option<TileId>,
    pub compare: Option<CompareState>,
    /// Compact / Narrow 下的抽屉状态（仅本次会话记忆）。
    pub history_open: bool,
    pub inspector_open: bool,
    pub open_menu: InspectorMenu,
    pub ref_cursor: usize,
    pub banner: Option<Banner>,
    pub upload_counter: usize,
    #[allow(dead_code)]
    pub history_scroll_to_active: bool,
    pub hover_tile: Option<TileId>,
    pub hover_slot: Option<usize>,
    /// 参考图槽位拖拽排序：当前的起始槽位与是否已发生移动。
    pub drag_slot: Option<usize>,
    pub drag_moved: bool,
}

// ---------------------------------------------------------------------------
// 模态、Toast、通知
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modal {
    None,
    Palette,
    Shortcuts,
    ThemeMenu,
    BellMenu,
    Preview,
    Save,
    RefPicker,
    NameDialog,
    ProjectDialog,
    NewCharacter,
    MoveImage,
    ImageGen,
    ImagePreview,
    ProjectPicker,
}

#[derive(Debug, Clone)]
pub struct PreviewState {
    pub tile_id: TileId,
    pub zoomed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveStatus {
    Idle,
    Saving,
}

#[derive(Debug, Clone)]
pub struct SaveState {
    pub picked: Vec<TileId>,
    pub char_id: Option<u64>,
    pub group_id: Option<u64>,
    pub status: SaveStatus,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SavePending {
    pub picked: Vec<TileId>,
    pub char_id: u64,
    pub group_id: Option<u64>,
    pub fail: bool,
    pub offline: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Warning,
    Info,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastAction {
    ViewGroup { char_id: u64, group_id: u64 },
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub text: String,
    pub action: Option<ToastAction>,
    pub created: Instant,
    pub auto_dismiss_ms: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct Notification {
    pub id: u64,
    pub icon: &'static str,
    pub title: String,
    pub body: String,
    pub time: &'static str,
    pub read: bool,
    pub tone: ToastKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExpandState {
    Idle,
    Loading,
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct CharactersPageState {
    pub selected_char: Option<u64>,
    pub selected_group: u64, // 0 = 全部
}

// ---------------------------------------------------------------------------
// 生成任务
// ---------------------------------------------------------------------------

pub struct GenJob {
    pub session_id: u64,
    pub tile_ids: Vec<TileId>,
    pub next_index: usize,
    pub started: Instant,
    pub image_started_offset_ms: u64,
    pub per_image_ms: u64,
    pub fail_index: Option<usize>,
    pub retry: bool,
    #[allow(dead_code)]
    pub batch: u32,
}

impl GenJob {
    pub fn total(&self) -> usize {
        self.tile_ids.len()
    }

    pub fn elapsed_ms(&self, now: Instant) -> u64 {
        now.saturating_duration_since(self.started).as_millis() as u64
    }

    /// 当前正在生成的图片的局部进度（0..=1），完全由真实经过时间计算。
    pub fn current_progress(&self, now: Instant) -> f32 {
        if self.next_index >= self.tile_ids.len() {
            return 1.0;
        }
        let elapsed = self.elapsed_ms(now);
        let within = elapsed.saturating_sub(self.image_started_offset_ms);
        (within as f32 / self.per_image_ms as f32).clamp(0.0, 1.0)
    }

    /// 整个批次的确定进度（0..=1）。
    pub fn overall_progress(&self, now: Instant) -> f32 {
        let total = self.total().max(1) as f32;
        let done = self.next_index as f32 + if self.next_index < self.tile_ids.len() { self.current_progress(now) } else { 0.0 };
        (done / total).clamp(0.0, 1.0)
    }

    /// 当前阶段文案（无真实 tokens/s 等指标，只展示可解释阶段）。
    pub fn current_stage(&self, now: Instant) -> &'static str {
        let p = self.current_progress(now);
        if p < 0.22 {
            "解析参考图与描述"
        } else if p < 0.8 {
            "采样生成中"
        } else {
            "解码与整理结果"
        }
    }
}

// ---------------------------------------------------------------------------
// 焦点环（自定义 Tab 焦点系统）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum FocusKey {
    SidebarToggle,
    OpenPalette,
    EngineStatus,
    ThemeButton,
    BellButton,
    Nav(Page),
    OpenHistory,
    OpenInspector,
    TitleNew,
    HistoryNew,
    Session(u64),
    ViewGrid,
    ViewLarge,
    ColCycle,
    Filter(CanvasFilter),
    SortToggle,
    CompareToggle,
    Tile(TileId),
    HistorySearch,
    TitleEdit,
    CharTrigger,
    GroupTrigger,
    NewCharacter,
    Slot(usize),
    UploadMock,
    RefPrev,
    RefNext,
    Scene(usize),
    BriefEditor,
    PromptEditor,
    ExpandBtn,
    SizeTrigger,
    Count(u8),
    GenerateBtn,
    CancelBtn,
    SaveCancel,
    SaveConfirm,
    SaveChar(u64),
    SaveGroup(u64),
    NameInput,
    PickerSearch,
    PickerChar(u64),
    PickerGroup(u64),
    PickerImage(usize),
    PickerUpload,
    PickerConfirm,
    PickerCancel,
    PreviewFavorite,
    PreviewSave,
    ThemeOption(ThemeMode),
    BellAllRead,
    BellItem(u64),
    BellJobs,
    ShortcutsClose,
}

impl FocusKey {
    pub fn is_text(&self) -> bool {
        matches!(
            self,
            FocusKey::HistorySearch
                | FocusKey::TitleEdit
                | FocusKey::BriefEditor
                | FocusKey::PromptEditor
                | FocusKey::NameInput
                | FocusKey::PickerSearch
        )
    }
}

// ---------------------------------------------------------------------------
// 命令面板
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteCmd {
    Page(Page),
    NewProject,
    NewCharacter,
    ToggleTheme,
    OpenShortcuts,
    OpenSettingsMock,
    SetOffline(bool),
}

pub struct PaletteItem {
    pub cmd: PaletteCmd,
    pub icon: &'static str,
    pub title: String,
    pub group: &'static str,
    pub shortcut: String,
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

pub struct App {
    // 外壳
    pub pal: Palette,
    pub config: Config,
    pub system_dark: bool,
    pub window: Option<window::Id>,
    pub window_size: Size,
    pub page: Page,
    pub modal: Modal,
    /// 有文件正在窗口上方拖拽悬停（用于拖放提示层）。
    pub file_hovering: bool,

    // 工作台
    pub studio: StudioState,
    pub sessions: Vec<Session>,
    pub characters: Vec<Character>,

    // 模拟异步状态
    pub generating: Option<GenJob>,
    pub expand: ExpandState,
    pub expand_started: Option<Instant>,
    pub expand_session: Option<u64>,
    pub save: Option<SaveState>,
    pub save_started: Option<Instant>,
    pub save_pending: Option<SavePending>,
    pub preview: Option<PreviewState>,
    pub picker: Option<PickerState>,
    pub name_dialog: Option<NameDialogState>,
    pub projects: Vec<Project>,
    pub project_dialog: Option<ProjectDialogState>,
    pub new_character: Option<NewCharacterState>,
    pub move_image: Option<MoveImageState>,
    pub image_preview: Option<ImagePreviewState>,
    pub image_gen: Option<ImageGenState>,
    pub char_ui: CharUiState,
    pub selected_project: Option<u64>,
    pub selected_task: Option<(u64, u64)>,
    pub project_picker_open: bool,

    // 反馈
    pub toasts: Vec<Toast>,
    pub next_toast: u64,
    pub notifications: Vec<Notification>,

    // 搜索 / 面板
    pub palette_query: String,
    pub palette_index: usize,
    pub characters_page: CharactersPageState,

    // 自动化（媒体库 / 设置）
    pub offline: bool,
    pub fail_save_once: bool,
    pub fail_expand_once: bool,
    pub fail_tile_once: bool,

    // 焦点
    pub kbd_focus: Option<FocusKey>,
    /// 打开浮层 / 抽屉 / 对比前保存的焦点，关闭时还原。
    pub focus_return: Option<FocusKey>,
    /// 最近一次探测到的真实输入框焦点（由 `operation::is_focused` 同步）。
    pub text_active: Option<FocusKey>,
    pub brief_limit_hit: bool,

    // 控件 id（用于输入框聚焦与输入状态探测）
    pub id_search: Id,
    pub id_title: Id,
    pub id_brief: Id,
    pub id_prompt: Id,
    pub id_palette: Id,
    pub id_picker: Id,
    pub id_name: Id,
    pub id_new_char: Id,
    pub id_project_name: Id,
    pub id_gen: Id,

    // 内部
    pub next_id: u64,
    pub rng: u64,
    pub per_image_ms: u64,
    pub auto: Option<Auto>,
}

impl App {
    pub fn new() -> (Self, iced::Task<Message>) {
        let config = Config::load();
        let system_dark = detect_system_dark();
        let mut next_id = 1u64;
        let sessions = build_mock_sessions(&mut next_id);
        let active_session = sessions.first().map(|s| s.id).unwrap_or(1);
        let projects = build_mock_projects(&mut next_id);
        let characters = model::build_characters();
        let fast = std::env::var("SF_FAST").ok().as_deref() == Some("1");
        let per_image_ms = if fast { 650 } else { 2800 };

        let auto = Auto::from_env();

        let mut app = App {
            pal: Palette::night(),
            config,
            system_dark,
            window: None,
            window_size: Size::new(1440.0, 900.0),
            page: Page::Home,
            modal: Modal::None,
            studio: StudioState {
                active_session,
                search: String::new(),
                view: ViewMode::Grid,
                cols: Cols::Auto,
                filter: CanvasFilter::All,
                sort: SortMode::Newest,
                selected: Vec::new(),
                large_tile: None,
                compare: None,
                history_open: false,
                inspector_open: false,
                open_menu: InspectorMenu::None,
                ref_cursor: 0,
                banner: None,
                upload_counter: 0,
                history_scroll_to_active: false,
                hover_tile: None,
                hover_slot: None,
                drag_slot: None,
                drag_moved: false,
            },
            sessions,
            characters,
            generating: None,
            expand: ExpandState::Idle,
            expand_started: None,
            expand_session: None,
            save: None,
            save_started: None,
            save_pending: None,
            preview: None,
            picker: None,
            name_dialog: None,
            projects,
            project_dialog: None,
            new_character: None,
            move_image: None,
            image_preview: None,
            image_gen: None,
            char_ui: CharUiState::default(),
            selected_project: None,
            selected_task: None,
            project_picker_open: false,
            toasts: Vec::new(),
            next_toast: 1,
            notifications: vec![
                Notification {
                    id: 1,
                    icon: "sparkles",
                    title: "「雪夜人像 · 暖灯与围巾」已生成 4 张".into(),
                    body: "2 张已入库到 林夏 / 冬季造型。".into(),
                    time: "14:32",
                    read: false,
                    tone: ToastKind::Success,
                },
                Notification {
                    id: 2,
                    icon: "alert-triangle",
                    title: "「霓虹街头 · 雨夜行人」有 1 张失败".into(),
                    body: "引擎返回超时，未返回图片。可在画布中重试该张。".into(),
                    time: "12:08",
                    read: false,
                    tone: ToastKind::Error,
                },
                Notification {
                    id: 3,
                    icon: "archive",
                    title: "素材库已更新".into(),
                    body: "场景参考 / 自然与空间 新增 1 张参考图。".into(),
                    time: "昨天",
                    read: true,
                    tone: ToastKind::Info,
                },
            ],
            palette_query: String::new(),
            palette_index: 0,
            characters_page: CharactersPageState { selected_char: None, selected_group: 0 },
            offline: false,
            file_hovering: false,
            fail_save_once: false,
            fail_expand_once: false,
            fail_tile_once: false,
            kbd_focus: None,
            focus_return: None,
            text_active: None,
            brief_limit_hit: false,
            id_search: Id::unique(),
            id_title: Id::unique(),
            id_brief: Id::unique(),
            id_prompt: Id::unique(),
            id_palette: Id::unique(),
            id_picker: Id::unique(),
            id_name: Id::unique(),
            id_new_char: Id::unique(),
            id_project_name: Id::unique(),
            id_gen: Id::unique(),
            next_id,
            rng: 0x5EED_2026_C0FF_EE11,
            per_image_ms,
            auto,
        };
        app.refresh_palette();
        if let Some(first) = app.characters.first() {
            app.characters_page.selected_char = Some(first.id);
        }
        // 启动时获取窗口 id 与系统明暗主题
        let task = iced::Task::batch([
            window::oldest().map(Message::WindowId),
            iced::system::theme().map(Message::SystemTheme),
        ]);
        (app, task)
    }

    pub fn refresh_palette(&mut self) {
        let dark = match self.config.theme {
            ThemeMode::System => self.system_dark,
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        };
        self.pal = if dark { Palette::night() } else { Palette::day() };
    }

    pub fn is_dark(&self) -> bool {
        self.pal.dark
    }

    /// 小于 1024 逻辑宽度时侧栏强制折叠为 60px 图标态。
    pub fn sidebar_collapsed(&self) -> bool {
        self.config.sidebar_collapsed || self.window_size.width < 1024.0
    }

    pub fn sidebar_width(&self) -> f32 {
        if self.sidebar_collapsed() {
            crate::theme::size::SIDEBAR_COLLAPSED
        } else {
            crate::theme::size::SIDEBAR_EXPANDED
        }
    }

    #[allow(dead_code)]
    pub fn reduced_motion(&self) -> bool {
        self.config.reduced_motion
    }

    pub fn next_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn next_seed(&mut self) -> u64 {
        // 线性同余，仅用于 Mock 数据展示
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let v = (self.rng >> 33) % 9_000_000 + 100_000;
        v
    }

    pub fn active_session(&self) -> Option<&Session> {
        let id = self.studio.active_session;
        self.sessions.iter().find(|s| s.id == id)
    }

    pub fn active_session_mut(&mut self) -> Option<&mut Session> {
        let id = self.studio.active_session;
        self.sessions.iter_mut().find(|s| s.id == id)
    }

    pub fn session(&self, id: u64) -> Option<&Session> {
        self.sessions.iter().find(|s| s.id == id)
    }

    pub fn session_mut(&mut self, id: u64) -> Option<&mut Session> {
        self.sessions.iter_mut().find(|s| s.id == id)
    }

    #[allow(dead_code)]
    pub fn session_position(&self, id: u64) -> Option<usize> {
        self.sessions.iter().position(|s| s.id == id)
    }

    /// 参考图选择器当前可见的素材列表（与界面网格顺序一致，供键盘焦点与激活使用）。
    pub fn picker_visible(&self) -> Vec<(&'static str, String)> {
        let Some(p) = self.picker.as_ref() else {
            return Vec::new();
        };
        let Some(c) = self.character(p.char_id).or_else(|| self.characters.first()) else {
            return Vec::new();
        };
        let q = p.query.trim().to_lowercase();
        let mut out = Vec::new();
        for g in &c.groups {
            if p.group_id != 0 && g.id != p.group_id {
                continue;
            }
            for img in &g.images {
                if q.is_empty() || img.title.to_lowercase().contains(&q) {
                    out.push((img.key, img.title.clone()));
                }
            }
        }
        out
    }

    pub fn character(&self, id: u64) -> Option<&Character> {
        self.characters.iter().find(|c| c.id == id)
    }

    /// 按当前搜索词过滤后的会话列表（保持原有日期分组顺序）。
    pub fn visible_sessions(&self) -> Vec<&Session> {
        self.sessions.iter().filter(|s| s.matches(&self.studio.search)).collect()
    }

    pub fn generating_for_active(&self) -> bool {
        self.generating
            .as_ref()
            .map(|j| j.session_id == self.studio.active_session)
            .unwrap_or(false)
    }

    pub fn active_selected_tiles(&self) -> Vec<(TileId, &Tile)> {
        let Some(session) = self.active_session() else { return Vec::new() };
        self.studio
            .selected
            .iter()
            .filter_map(|id| session.tile(*id).map(|t| (*id, t)))
            .collect()
    }

    /// 可在保存对话框中提交的已选瓦片：已完成且尚未入库。
    pub fn savable_selected(&self) -> Vec<TileId> {
        self.active_selected_tiles()
            .into_iter()
            .filter(|(_, t)| t.done().map(|d| d.archived.is_none()).unwrap_or(false))
            .map(|(id, _)| id)
            .collect()
    }

    /// 当前会话按筛选与排序后的瓦片顺序。
    pub fn visible_tile_ids(&self, session: &Session) -> Vec<TileId> {
        let mut tiles: Vec<&Tile> = session
            .tiles
            .iter()
            .filter(|t| match self.studio.filter {
                CanvasFilter::All => true,
                CanvasFilter::Favorite => t.done().map(|d| d.favorite).unwrap_or(false),
                CanvasFilter::Archived => t.done().map(|d| d.archived.is_some()).unwrap_or(false),
            })
            .collect();
        match self.studio.sort {
            SortMode::Newest => tiles.sort_by(|a, b| b.id.cmp(&a.id)),
            SortMode::Slowest => tiles.sort_by(|a, b| {
                let ea = a.done().map(|d| d.elapsed_ms).unwrap_or(0);
                let eb = b.done().map(|d| d.elapsed_ms).unwrap_or(0);
                eb.cmp(&ea).then(b.id.cmp(&a.id))
            }),
        }
        tiles.into_iter().map(|t| t.id).collect()
    }

    pub fn unread_notifications(&self) -> usize {
        self.notifications.iter().filter(|n| !n.read).count()
    }

    pub fn push_toast(&mut self, kind: ToastKind, text: impl Into<String>, action: Option<ToastAction>) {
        let id = self.next_toast;
        self.next_toast += 1;
        let auto_dismiss_ms = match kind {
            ToastKind::Error => None,
            _ => Some(4200),
        };
        self.toasts.push(Toast {
            id,
            kind,
            text: text.into(),
            action,
            created: Instant::now(),
            auto_dismiss_ms,
        });
        // 同一时间最多 3 条，超出折叠最旧的非错误提示
        while self.toasts.len() > 3 {
            let idx = self.toasts.iter().position(|t| t.kind != ToastKind::Error).unwrap_or(0);
            self.toasts.remove(idx);
        }
    }

    pub fn dismiss_toast(&mut self, id: u64) {
        self.toasts.retain(|t| t.id != id);
    }

    /// 是否需要周期性 Tick（生成、扩写、保存、Toast 自动消失、新瓦片动效）。
    pub fn needs_tick(&self) -> bool {
        if self.generating.is_some() || self.expand != ExpandState::Idle {
            return true;
        }
        if self.save.as_ref().map(|s| s.status == SaveStatus::Saving).unwrap_or(false) {
            return true;
        }
        if let Some(g) = self.image_gen.as_ref() {
            if g.generating || g.saving || g.expand == GenExpand::Loading {
                return true;
            }
        }
        if self.toasts.iter().any(|t| t.auto_dismiss_ms.is_some()) {
            return true;
        }
        if let Some(job) = &self.generating {
            let _ = job;
        }
        // 新瓦片出现动效（仅降低动效关闭时）
        if !self.config.reduced_motion {
            let now = Instant::now();
            if let Some(s) = self.active_session() {
                if s.tiles.iter().any(|t| {
                    t.appeared
                        .map(|a| now.saturating_duration_since(a).as_millis() < 700)
                        .unwrap_or(false)
                }) {
                    return true;
                }
            }
        }
        false
    }

    /// 需要探测输入焦点的控件 id（仅包含当前视图中存在的控件）。
    pub fn probe_ids(&self) -> Vec<Id> {
        let mut ids = Vec::new();
        match self.modal {
            Modal::Palette => ids.push(self.id_palette.clone()),
            Modal::RefPicker => ids.push(self.id_picker.clone()),
            Modal::NameDialog => ids.push(self.id_name.clone()),
            Modal::None
            | Modal::Preview
            | Modal::ThemeMenu
            | Modal::BellMenu
            | Modal::Shortcuts
            | Modal::Save
            | Modal::ProjectDialog
            | Modal::NewCharacter
            | Modal::MoveImage
            | Modal::ImageGen
            | Modal::ImagePreview
            | Modal::ProjectPicker => {
                // 历史搜索框
                let studio_active = self.page == Page::Studio;
                let show_side_panels = self.window_size.width >= 1024.0;
                if studio_active && (show_side_panels || self.studio.history_open) {
                    ids.push(self.id_search.clone());
                }
                if studio_active && (show_side_panels || self.studio.inspector_open) {
                    ids.push(self.id_title.clone());
                    ids.push(self.id_brief.clone());
                    ids.push(self.id_prompt.clone());
                }
            }
        }
        ids
    }

    /// 当前上下文可用的命令面板命令。
    pub fn palette_items(&self) -> Vec<PaletteItem> {
        let m = crate::theme::mod_symbol();
        let mut items = vec![
            PaletteItem { cmd: PaletteCmd::NewProject, icon: "folder-plus", title: "新建项目".into(), group: "项目".into(), shortcut: format!("{m}N") },
            PaletteItem { cmd: PaletteCmd::NewCharacter, icon: "users", title: "新建角色".into(), group: "图片素材".into(), shortcut: String::new() },
            PaletteItem { cmd: PaletteCmd::ToggleTheme, icon: if self.is_dark() { "sun" } else { "moon" }, title: format!("切换主题（当前：{}）", if self.is_dark() { "暗色" } else { "浅色" }), group: "外观".into(), shortcut: String::new() },
            PaletteItem { cmd: PaletteCmd::OpenShortcuts, icon: "keyboard", title: "查看快捷键".into(), group: "帮助".into(), shortcut: "?".into() },
            PaletteItem { cmd: PaletteCmd::OpenSettingsMock, icon: "sliders", title: "打开设置 · 模拟与外观".into(), group: "设置".into(), shortcut: String::new() },
            PaletteItem { cmd: PaletteCmd::SetOffline(!self.offline), icon: "wifi-off", title: if self.offline { "模拟引擎恢复在线".into() } else { "模拟引擎离线".into() }, group: "设置".into(), shortcut: String::new() },
        ];
        for page in page_order() {
            let icon = NAV_GROUPS
                .iter()
                .flat_map(|g| g.items.iter())
                .find(|i| i.page == page)
                .map(|i| i.icon)
                .unwrap_or("arrow-right");
            let shortcut = NAV_GROUPS
                .iter()
                .flat_map(|g| g.items.iter())
                .find(|i| i.page == page)
                .map(|i| format!("{m}{}", i.shortcut))
                .unwrap_or_default();
            items.push(PaletteItem {
                cmd: PaletteCmd::Page(page),
                icon,
                title: format!("前往 {}", page.title()),
                group: "页面".into(),
                shortcut,
            });
        }
        let q = self.palette_query.trim().to_lowercase();
        if q.is_empty() {
            return items;
        }
        items
            .into_iter()
            .filter(|it| it.title.to_lowercase().contains(&q) || it.group.to_lowercase().contains(&q))
            .collect()
    }

    /// 目标角色对应的分组名（用于提示文案）。
    pub fn group_name(&self, char_id: Option<u64>, group_id: Option<u64>) -> String {
        match (char_id.and_then(|c| self.character(c)), group_id) {
            (Some(c), Some(g)) => c
                .groups
                .iter()
                .find(|x| x.id == g)
                .map(|x| x.name.clone())
                .unwrap_or_else(|| "未分组".into()),
            (Some(_), None) => "未分组".into(),
            _ => "未分组临时结果".into(),
        }
    }
}

fn detect_system_dark() -> bool {
    if let Ok(v) = std::env::var("SF_SYSTEM_THEME") {
        return v != "light";
    }
    if cfg!(target_os = "macos") {
        if let Ok(out) = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
        {
            return String::from_utf8_lossy(&out.stdout).trim().eq_ignore_ascii_case("Dark");
        }
        return false;
    }
    true
}

// ---------------------------------------------------------------------------
// Mock 历史会话
// ---------------------------------------------------------------------------

fn done_tile(
    next_id: &mut u64,
    batch: u32,
    asset: &'static str,
    elapsed_ms: u32,
    seed: u64,
    created: &'static str,
    target_size: &'static str,
    favorite: bool,
    archived: Option<ArchiveRef>,
) -> Tile {
    let id = *next_id;
    *next_id += 1;
    Tile {
        id,
        batch,
        state: TileState::Done(DoneTile {
            asset,
            favorite,
            archived,
            seed,
            elapsed_ms,
            created,
            target_size,
        }),
        appeared: None,
    }
}

fn failed_tile(next_id: &mut u64, batch: u32, reason: &str) -> Tile {
    let id = *next_id;
    *next_id += 1;
    Tile { id, batch, state: TileState::Failed(reason.to_string()), appeared: None }
}

fn archive(c: &str, g: &str) -> ArchiveRef {
    ArchiveRef {
        character_id: 0, // 由 build_mock_sessions 修正为真实 id
        character_name: c.to_string(),
        group_id: 0,
        group_name: g.to_string(),
        saved_at: "刚刚",
    }
}

fn ref_img(key: &'static str, title: &str) -> RefImage {
    RefImage { key, title: title.to_string(), uploaded: false, file: None }
}

fn build_mock_sessions(next_id: &mut u64) -> Vec<Session> {
    // 先按名称解析角色 / 分组 id，保持与运行时角色库一致
    let chars = model::build_characters();
    let find_group = |c: &str, g: &str| -> (u64, u64) {
        for ch in &chars {
            if ch.name == c {
                for gr in &ch.groups {
                    if gr.name == g {
                        return (ch.id, gr.id);
                    }
                }
            }
        }
        (0, 0)
    };

    let mut sessions: Vec<Session> = Vec::new();

    // ---- S1：雪夜人像（今天，4 张 1:1，2 张已入库）----
    let sid = *next_id;
    *next_id += 1;
    let (c1, g1) = find_group("林夏", "冬季造型");
    let mut s1_tiles = Vec::new();
    let s1_assets: [&'static str; 4] = ["snow-1", "snow-2", "snow-3", "snow-4"];
    let s1_fav = [false, true, false, false];
    let s1_arch = [true, true, false, false];
    let s1_seeds = [884213u64, 884214, 884215, 884216];
    let s1_elapsed = [3120u32, 3480, 3290, 3610];
    for i in 0..4 {
        let mut ar = archive("林夏", "冬季造型");
        ar.character_id = c1;
        ar.group_id = g1;
        ar.saved_at = "14:35";
        s1_tiles.push(done_tile(
            next_id,
            1,
            s1_assets[i],
            s1_elapsed[i],
            s1_seeds[i],
            "今天 14:32",
            "1024x1024",
            s1_fav[i],
            if s1_arch[i] { Some(ar) } else { None },
        ));
    }
    sessions.push(Session {
        id: sid,
        title: "雪夜人像 · 暖灯与围巾".into(),
        day: Day::Today,
        time: "14:32",
        brief: text_editor::Content::with_text(
            "雪夜街角的人像，戴暖色毛线帽与橙色围巾，身后是模糊的城市灯火与飘落的雪，柔和暖灯，35mm 胶片质感。",
        ),
        prompt: text_editor::Content::with_text(
            "参考 <Picture 1> 的人物五官与发型，保持神态一致；雪夜街角半身人像，暖橙色针织帽与围巾，背景为冷蓝城市灯火与缓慢飘落的雪花，暖灯侧逆光，肤色自然通透，35mm 胶片颗粒，浅景深。",
        ),
        size: "1024x1024",
        count: 4,
        refs: vec![
            ref_img("studio-1", "棚拍 · 米色针织"),
            ref_img("studio-2", "棚拍 · 蓝色西装"),
        ],
        character_id: Some(c1),
        group_id: Some(g1),
        tiles: s1_tiles,
        batch_seq: 1,
        cancelled: false,
        info_dismissed: true,
        seed_counter: 884217,
    });

    // ---- S2：霓虹街头（今天，9:16，部分失败）----
    let sid = *next_id;
    *next_id += 1;
    let (c2, g2) = find_group("周屿", "街头夜景");
    let mut s2_tiles = Vec::new();
    s2_tiles.push(done_tile(next_id, 1, "neon-1", 2940, 712034, "今天 12:06", "736x1312", true, None));
    s2_tiles.push(failed_tile(next_id, 1, "引擎返回超时，未返回图片"));
    s2_tiles.push(done_tile(next_id, 1, "neon-2", 3110, 712036, "今天 12:06", "736x1312", false, None));
    s2_tiles.push(done_tile(next_id, 1, "neon-4", 2760, 712037, "今天 12:06", "736x1312", false, None));
    sessions.push(Session {
        id: sid,
        title: "霓虹街头 · 雨夜行人".into(),
        day: Day::Today,
        time: "12:08",
        brief: text_editor::Content::with_text(
            "雨夜霓虹街头，撑伞的行人走过湿润路面，青橙与品红招牌倒映在积水里，电影感宽银幕色调。",
        ),
        prompt: text_editor::Content::with_text(
            "雨夜都市街头，<Picture 1> 中的人物撑黑伞侧身走过画面，湿润路面反射青色与橙色霓虹招牌，细雨斜落，浅景深，电影感冷暖对比，竖屏 9:16 构图，无文字。",
        ),
        size: "736x1312",
        count: 4,
        refs: vec![ref_img("neon-1", "霓虹街头 · 青橙"), ref_img("studio-4", "棚拍 · 眼镜")],
        character_id: Some(c2),
        group_id: Some(g2),
        tiles: s2_tiles,
        batch_seq: 1,
        cancelled: false,
        info_dismissed: true,
        seed_counter: 712038,
    });

    // ---- S3：纸艺山峦（今天，16:9，文生图）----
    let sid = *next_id;
    *next_id += 1;
    let mut s3_tiles = Vec::new();
    s3_tiles.push(done_tile(next_id, 1, "mountain-1", 3380, 561902, "今天 10:14", "1280x704", true, None));
    s3_tiles.push(done_tile(next_id, 1, "mountain-2", 3510, 561903, "今天 10:14", "1280x704", false, None));
    s3_tiles.push(done_tile(next_id, 1, "mountain-3", 3290, 561904, "今天 10:14", "1280x704", false, None));
    sessions.push(Session {
        id: sid,
        title: "纸艺山峦 · 晨雾层叠".into(),
        day: Day::Today,
        time: "10:14",
        brief: text_editor::Content::with_text(
            "纸艺风格的山峦层叠，晨雾在谷间流动，暖色柔光从山脊后透出，极简留白构图。",
        ),
        prompt: text_editor::Content::new(),
        size: "1280x704",
        count: 3,
        refs: vec![],
        character_id: None,
        group_id: None,
        tiles: s3_tiles,
        batch_seq: 1,
        cancelled: false,
        info_dismissed: true,
        seed_counter: 561905,
    });

    // ---- S4：陶土静物（昨天，3:4）----
    let sid = *next_id;
    *next_id += 1;
    let (c3, g3) = find_group("场景参考", "自然与空间");
    let mut s4_tiles = Vec::new();
    s4_tiles.push(done_tile(next_id, 1, "still-1", 3020, 440281, "昨天 18:40", "864x1152", false, Some(ArchiveRef {
        character_id: c3,
        character_name: "场景参考".into(),
        group_id: g3,
        group_name: "自然与空间".into(),
        saved_at: "昨天 18:46",
    })));
    s4_tiles.push(done_tile(next_id, 1, "still-2", 3180, 440282, "昨天 18:40", "864x1152", true, None));
    sessions.push(Session {
        id: sid,
        title: "陶土静物 · 拱廊晨光".into(),
        day: Day::Yesterday,
        time: "18:40",
        brief: text_editor::Content::with_text(
            "陶土器皿静物，拱形壁龛与斑驳晨光，陶瓶插一枝橄榄叶，亚麻桌布，暖灰米色调。",
        ),
        prompt: text_editor::Content::new(),
        size: "864x1152",
        count: 2,
        refs: vec![ref_img("still-1", "陶土静物 · 拱廊")],
        character_id: Some(c3),
        group_id: Some(g3),
        tiles: s4_tiles,
        batch_seq: 1,
        cancelled: false,
        info_dismissed: true,
        seed_counter: 440283,
    });

    // ---- S5：雨夜列车（昨天，16:9）----
    let sid = *next_id;
    *next_id += 1;
    let mut s5_tiles = Vec::new();
    s5_tiles.push(done_tile(next_id, 1, "train-1", 3240, 330517, "昨天 16:22", "1280x704", false, None));
    s5_tiles.push(done_tile(next_id, 1, "train-2", 3090, 330518, "昨天 16:22", "1280x704", true, None));
    s5_tiles.push(done_tile(next_id, 1, "train-3", 3420, 330519, "昨天 16:22", "1280x704", false, None));
    sessions.push(Session {
        id: sid,
        title: "雨夜列车 · 车窗倒影".into(),
        day: Day::Yesterday,
        time: "16:22",
        brief: text_editor::Content::with_text(
            "雨夜行驶的列车车窗，雨滴划过玻璃，窗外是模糊的城市灯火与河面倒影，桌上一杯热咖啡。",
        ),
        prompt: text_editor::Content::with_text(
            "从车厢内看向雨夜车窗，玻璃上雨滴与流痕清晰，窗外城市灯火与河面倒影虚化，前景桌面有一杯冒着热气的咖啡，蓝调时刻与暖色车内灯对比，16:9 电影构图。",
        ),
        size: "1280x704",
        count: 3,
        refs: vec![],
        character_id: None,
        group_id: None,
        tiles: s5_tiles,
        batch_seq: 1,
        cancelled: false,
        info_dismissed: true,
        seed_counter: 330520,
    });

    // ---- S6：咖啡馆窗边（昨天，3:4）----
    let sid = *next_id;
    *next_id += 1;
    let mut s6_tiles = Vec::new();
    s6_tiles.push(done_tile(next_id, 1, "cafe-1", 2870, 221408, "昨天 09:12", "864x1152", false, None));
    s6_tiles.push(done_tile(next_id, 1, "cafe-2", 3010, 221409, "昨天 09:12", "864x1152", false, None));
    s6_tiles.push(done_tile(next_id, 1, "cafe-3", 2950, 221410, "昨天 09:12", "864x1152", true, None));
    let (c1b, g1b) = find_group("林夏", "日常写真");
    sessions.push(Session {
        id: sid,
        title: "咖啡馆窗边 · 午后".into(),
        day: Day::Yesterday,
        time: "09:12",
        brief: text_editor::Content::with_text(
            "午后咖啡馆窗边，人物托腮望向窗外，暖色吊灯与街景光斑，木质桌面与一杯拿铁，安静氛围。",
        ),
        prompt: text_editor::Content::new(),
        size: "864x1152",
        count: 3,
        refs: vec![ref_img("cafe-1", "咖啡馆窗边")],
        character_id: Some(c1b),
        group_id: Some(g1b),
        tiles: s6_tiles,
        batch_seq: 1,
        cancelled: false,
        info_dismissed: true,
        seed_counter: 221411,
    });

    // ---- S7：抽象光研习（更早，1:1）----
    let sid = *next_id;
    *next_id += 1;
    let mut s7_tiles = Vec::new();
    for (i, key) in ["lumen-1", "lumen-2", "lumen-3", "lumen-4"].iter().enumerate() {
        s7_tiles.push(done_tile(
            next_id,
            1,
            key,
            3100 + i as u32 * 90,
            118200 + i as u64,
            "12月19日",
            "1024x1024",
            i == 1,
            None,
        ));
    }
    sessions.push(Session {
        id: sid,
        title: "抽象光研习 · 钨丝与纸".into(),
        day: Day::Earlier,
        time: "12月19日",
        brief: text_editor::Content::with_text(
            "极简抽象光影研习：钨丝橙弧线、纸面层次与几何圆形，留白充足，适合作为片头背景。",
        ),
        prompt: text_editor::Content::new(),
        size: "1024x1024",
        count: 4,
        refs: vec![],
        character_id: None,
        group_id: None,
        tiles: s7_tiles,
        batch_seq: 1,
        cancelled: false,
        info_dismissed: true,
        seed_counter: 118204,
    });

    sessions
}

/// 种子项目与视频制作任务（H3-Maker：项目是任务容器，任务有七阶段状态）。
fn build_mock_projects(next_id: &mut u64) -> Vec<Project> {
    let mut new_id = || {
        let id = *next_id;
        *next_id += 1;
        id
    };
    let p1 = new_id();
    let t1 = new_id();
    let t2 = new_id();
    let p2 = new_id();
    let t3 = new_id();
    let p3 = new_id();
    vec![
        Project {
            id: p1,
            name: "夏日单曲".into(),
            description: "夏日海边单曲 MV：林夏主演，暖色日落与海浪逆光。".into(),
            cover_key: "snow-1",
            updated: "今天 14:32",
            tasks: vec![
                ProjectTask {
                    id: t1,
                    project_id: p1,
                    name: "夏日单曲 · 主歌与副歌".into(),
                    category: "音频驱动人物唱歌",
                    stage: "生成视频",
                    updated: "今天 14:32",
                    progress: Some(42),
                },
                ProjectTask {
                    id: t2,
                    project_id: p1,
                    name: "夏日单曲 · 副歌特写".into(),
                    category: "视频人物替换",
                    stage: "已完成",
                    updated: "昨天 21:10",
                    progress: None,
                },
            ],
        },
        Project {
            id: p2,
            name: "霓虹夜行".into(),
            description: "都市雨夜短片：周屿出演，霓虹街头与积水倒影。".into(),
            cover_key: "neon-1",
            updated: "昨天 18:40",
            tasks: vec![ProjectTask {
                id: t3,
                project_id: p2,
                name: "霓虹夜行 · 开场镜头".into(),
                category: "音频驱动人物唱歌",
                stage: "镜头拆解",
                updated: "昨天 18:40",
                progress: None,
            }],
        },
        Project {
            id: p3,
            name: "纸艺山峦".into(),
            description: "纸艺风格的层叠山峦与晨雾，空镜与氛围素材。".into(),
            cover_key: "mountain-1",
            updated: "12月19日",
            tasks: Vec::new(),
        },
    ]
}

/// 便捷：新建空白结果图片（供生成完成时使用）。
#[allow(dead_code)]
pub fn new_lib_image(key: &'static str, title: &str) -> LibImage {
    LibImage { id: 0, key, title: title.to_string(), archived: true, source: model::ImageSource::Generated, is_primary: false }
}

/// 角色库中的分组名列表（用于提示与对话框）。
#[allow(dead_code)]
pub fn group_label(group: Option<&Group>) -> String {
    group.map(|g| g.name.clone()).unwrap_or_else(|| "未分组".into())
}

/// 场景模板辅助（index 越界时安全回退）。
#[allow(dead_code)]
pub fn scene_at(idx: usize) -> Option<&'static SceneTemplate> {
    model::SCENES.get(idx)
}

// 让编译器检查未使用导入（保留给类型推断）
#[allow(dead_code)]
fn _type_checks(_: WindowSize, _: Color) {}
