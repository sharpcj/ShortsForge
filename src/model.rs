//! 领域模型与业务常量：角色 / 分组 / 图片库、尺寸选项、快捷场景、Mock 生成池。
//!
//! 业务语义与 H3-Maker 保持一致：参考图最多 4 张、数量 1–4、尺寸选项与原产品一致、
//! 描述与最终提示词分离、扩写结果不自动提交。

use crate::app::RefImage;
use crate::assets;

pub const MAX_REFS: usize = 4;
pub const MAX_BRIEF_CHARS: usize = 2000;
pub const MIN_COUNT: u8 = 1;
pub const MAX_COUNT: u8 = 4;

// ---------------------------------------------------------------------------
// 尺寸选项（与 H3-Maker ImageGenerateDialog 的 IMAGE_SIZE_GROUPS 一致）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct SizeOption {
    pub value: &'static str,
    pub group: &'static str,
    pub w: u32,
    pub h: u32,
    pub ratio: &'static str,
    pub tier: &'static str,
}

impl SizeOption {
    /// 触发器主行：`1024 × 1024`
    pub fn dims_label(&self) -> String {
        format!("{} × {}", self.w, self.h)
    }

    /// 触发器次行：`1:1 · 标准 1K`
    pub fn sub_label(&self) -> String {
        format!("{} · {}", self.ratio, self.tier)
    }

    /// 瓦片底部元信息：`1024×1024`
    pub fn compact(&self) -> String {
        format!("{}×{}", self.w, self.h)
    }

    pub fn aspect(&self) -> f32 {
        self.w as f32 / self.h as f32
    }

    pub fn is_4k(&self) -> bool {
        self.group.starts_with("原生 4K")
    }
}

pub const SIZES: &[SizeOption] = &[
    SizeOption { value: "1024x1024", group: "1:1 方形", w: 1024, h: 1024, ratio: "1:1", tier: "标准 1K" },
    SizeOption { value: "1536x1536", group: "1:1 方形", w: 1536, h: 1536, ratio: "1:1", tier: "高清 1.5K" },
    SizeOption { value: "2048x2048", group: "1:1 方形", w: 2048, h: 2048, ratio: "1:1", tier: "超清 2K" },
    SizeOption { value: "736x1312", group: "9:16 竖屏", w: 736, h: 1312, ratio: "9:16", tier: "标准 1K" },
    SizeOption { value: "1088x1920", group: "9:16 竖屏", w: 1088, h: 1920, ratio: "9:16", tier: "高清 1080P" },
    SizeOption { value: "1440x2560", group: "9:16 竖屏", w: 1440, h: 2560, ratio: "9:16", tier: "超清 2K" },
    SizeOption { value: "1280x704", group: "16:9 横屏", w: 1280, h: 704, ratio: "16:9", tier: "标准 1K" },
    SizeOption { value: "1920x1088", group: "16:9 横屏", w: 1920, h: 1088, ratio: "16:9", tier: "高清 1080P" },
    SizeOption { value: "2560x1440", group: "16:9 横屏", w: 2560, h: 1440, ratio: "16:9", tier: "超清 2K" },
    SizeOption { value: "864x1152", group: "3:4 竖屏", w: 864, h: 1152, ratio: "3:4", tier: "标准 1K" },
    SizeOption { value: "1152x1536", group: "3:4 竖屏", w: 1152, h: 1536, ratio: "3:4", tier: "高清 1.5K" },
    SizeOption { value: "1152x864", group: "4:3 横屏", w: 1152, h: 864, ratio: "4:3", tier: "标准 1K" },
    SizeOption { value: "1536x1152", group: "4:3 横屏", w: 1536, h: 1152, ratio: "4:3", tier: "高清 1.5K" },
    SizeOption { value: "3840x2160", group: "原生 4K", w: 3840, h: 2160, ratio: "16:9", tier: "4K" },
    SizeOption { value: "2160x3840", group: "原生 4K", w: 2160, h: 3840, ratio: "9:16", tier: "4K" },
    SizeOption { value: "4096x4096", group: "原生 4K", w: 4096, h: 4096, ratio: "1:1", tier: "4K" },
];

/// 尺寸分组的展示顺序（含附加提醒）。
pub const SIZE_GROUP_ORDER: &[(&str, Option<&str>)] = &[
    ("1:1 方形", None),
    ("9:16 竖屏", None),
    ("16:9 横屏", None),
    ("3:4 竖屏", None),
    ("4:3 横屏", None),
    ("原生 4K", Some("建议 32GB+ 显存")),
];

pub fn size_option(value: &str) -> &'static SizeOption {
    SIZES
        .iter()
        .find(|s| s.value == value)
        .unwrap_or(&SIZES[0])
}

// ---------------------------------------------------------------------------
// 快捷场景（文案与 H3-Maker QUICK_SCENES 一致）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct SceneTemplate {
    #[allow(dead_code)]
    pub id: &'static str,
    pub label: &'static str,
    pub text: &'static str,
}

pub const SCENES: &[SceneTemplate] = &[
    SceneTemplate {
        id: "consistency",
        label: "人物一致性",
        text: "严格保持 <Picture 1> 中人物的五官、发型与神态一致，自然光人像摄影，高清细节。",
    },
    SceneTemplate {
        id: "outfit",
        label: "服装替换",
        text: "保持 <Picture 1> 人物面部特征与姿势不变，将服装更换为白色针织长裙，质感真实自然。",
    },
    SceneTemplate {
        id: "pose",
        label: "姿势修改",
        text: "保持 <Picture 1> 人物外观与服装一致，将姿势调整为坐在窗边托腮微笑的半身构图。",
    },
    SceneTemplate {
        id: "background",
        label: "背景替换",
        text: "保留 <Picture 1> 中的人物主体，将背景替换为温暖的日落海滩，柔和逆光，浅景深虚化。",
    },
    SceneTemplate {
        id: "style",
        label: "风格迁移",
        text: "保留 <Picture 1> 的构图与人物特征，转换为细腻的日系电影插画风格，色彩通透。",
    },
    SceneTemplate {
        id: "angle",
        label: "视角转换",
        text: "保持 <Picture 1> 人物与场景一致，将机位切换为微仰拍四分之三侧面特写视角。",
    },
    SceneTemplate {
        id: "object",
        label: "物体增删",
        text: "保留 <Picture 1> 原有画面，在人物手中增加一束向日葵，自然融入原有光线。",
    },
];

/// 生成描述快捷场景行中直接展示的 4 个（其余收在「更多」里）。
pub const SCENE_PRIMARY: usize = 4;

// ---------------------------------------------------------------------------
// 运行时角色库（由 Mock 种子构建）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSource {
    Uploaded,
    Generated,
}

#[derive(Debug, Clone)]
pub struct LibImage {
    pub id: u64,
    pub key: &'static str,
    pub title: String,
    #[allow(dead_code)]
    pub archived: bool,
    pub source: ImageSource,
    pub is_primary: bool,
}

#[derive(Debug, Clone)]
pub struct Group {
    pub id: u64,
    pub name: String,
    pub images: Vec<LibImage>,
}

#[derive(Debug, Clone)]
pub struct Character {
    pub id: u64,
    pub name: String,
    pub role: String,
    pub description: String,
    pub tags: Vec<&'static str>,
    pub archived: bool,
    pub groups: Vec<Group>,
}

pub struct LibSeed {
    pub character: &'static str,
    pub role: &'static str,
    pub group: &'static str,
    pub image_key: &'static str,
    pub title: &'static str,
}

pub const LIBRARY_SEED: &[LibSeed] = &[
    // 林夏 · 都市短片主角
    LibSeed { character: "林夏", role: "都市短片主角", group: "冬季造型", image_key: "snow-1", title: "雪夜 · 暖灯" },
    LibSeed { character: "林夏", role: "都市短片主角", group: "冬季造型", image_key: "snow-2", title: "雪夜 · 紫调霓虹" },
    LibSeed { character: "林夏", role: "都市短片主角", group: "冬季造型", image_key: "studio-1", title: "棚拍 · 米色针织" },
    LibSeed { character: "林夏", role: "都市短片主角", group: "日常写真", image_key: "cafe-1", title: "咖啡馆窗边" },
    LibSeed { character: "林夏", role: "都市短片主角", group: "日常写真", image_key: "studio-2", title: "棚拍 · 蓝色西装" },
    LibSeed { character: "林夏", role: "都市短片主角", group: "日常写真", image_key: "snow-3", title: "雪夜 · 墨绿围巾" },
    LibSeed { character: "林夏", role: "都市短片主角", group: "未分组", image_key: "cafe-3", title: "咖啡馆 · 长发" },
    // 周屿 · 悬疑短片主角
    LibSeed { character: "周屿", role: "悬疑短片主角", group: "街头夜景", image_key: "neon-1", title: "霓虹街头 · 青橙" },
    LibSeed { character: "周屿", role: "悬疑短片主角", group: "街头夜景", image_key: "neon-2", title: "霓虹街头 · 暖橙" },
    LibSeed { character: "周屿", role: "悬疑短片主角", group: "街头夜景", image_key: "neon-4", title: "霓虹街头 · 紫调" },
    LibSeed { character: "周屿", role: "悬疑短片主角", group: "棚拍与日常", image_key: "studio-3", title: "棚拍 · 橄榄绿" },
    LibSeed { character: "周屿", role: "悬疑短片主角", group: "棚拍与日常", image_key: "studio-4", title: "棚拍 · 眼镜" },
    LibSeed { character: "周屿", role: "悬疑短片主角", group: "棚拍与日常", image_key: "cafe-2", title: "咖啡馆 · 眼镜" },
    // 场景参考 · 氛围与场景参考
    LibSeed { character: "场景参考", role: "氛围与场景参考", group: "自然与空间", image_key: "mountain-1", title: "纸艺山峦 · 晨雾" },
    LibSeed { character: "场景参考", role: "氛围与场景参考", group: "自然与空间", image_key: "mountain-2", title: "纸艺山峦 · 暮色" },
    LibSeed { character: "场景参考", role: "氛围与场景参考", group: "自然与空间", image_key: "still-1", title: "陶土静物 · 拱廊" },
    LibSeed { character: "场景参考", role: "氛围与场景参考", group: "自然与空间", image_key: "lumen-2", title: "纸潮 · 抽象" },
    LibSeed { character: "场景参考", role: "氛围与场景参考", group: "自然与空间", image_key: "train-2", title: "雨夜列车 · 蓝调" },
];

/// 由种子构建运行时角色库（保持出现顺序）。
pub fn build_characters() -> Vec<Character> {
    let mut chars: Vec<Character> = Vec::new();
    let mut next_id: u64 = 1;
    for seed in LIBRARY_SEED {
        let ci = match chars.iter().position(|c| c.name == seed.character) {
            Some(i) => i,
            None => {
                let id = next_id;
                next_id += 1;
                chars.push(Character {
                    id,
                    name: seed.character.to_string(),
                    role: seed.role.to_string(),
                    description: seed.role.to_string(),
                    tags: vec!["角色"],
                    archived: false,
                    groups: vec![Group {
                        id: 0,
                        name: "未分组".to_string(),
                        images: Vec::new(),
                    }],
                });
                chars.len() - 1
            }
        };
        let c = &mut chars[ci];
        let group_id = if seed.group == "未分组" {
            0
        } else {
            match c.groups.iter().position(|g| g.name == seed.group && g.id != 0) {
                Some(i) => c.groups[i].id,
                None => {
                    let id = next_id;
                    next_id += 1;
                    c.groups.push(Group {
                        id,
                        name: seed.group.to_string(),
                        images: Vec::new(),
                    });
                    id
                }
            }
        };
        if let Some(g) = c.groups.iter_mut().find(|g| g.id == group_id) {
            let image_id = next_id;
            next_id += 1;
            g.images.push(LibImage {
                id: image_id,
                key: seed.image_key,
                title: seed.title.to_string(),
                archived: true,
                source: ImageSource::Uploaded,
                is_primary: false,
            });
        }
    }
    // 每个角色默认把第一张参考图设为主图（优先展示普通分组，而非未分组）
    for c in &mut chars {
        let mut done = false;
        let order: Vec<u64> = c
            .groups
            .iter()
            .filter(|g| g.id != 0)
            .chain(c.groups.iter().filter(|g| g.id == 0))
            .map(|g| g.id)
            .collect();
        for gid in order {
            if let Some(g) = c.groups.iter_mut().find(|g| g.id == gid) {
                for img in &mut g.images {
                    if !done {
                        img.is_primary = true;
                        done = true;
                    }
                }
            }
        }
    }
    chars
}

// ---------------------------------------------------------------------------
// Mock 生成结果池：关键词 + 画幅匹配
// ---------------------------------------------------------------------------

pub const POOL_FALLBACK: &[&str] = &["snow-1", "snow-2", "snow-3", "snow-4"];
const POOL_SNOW: &[&str] = &["snow-1", "snow-2", "snow-3", "snow-4"];
const POOL_NEON: &[&str] = &["neon-1", "neon-2", "neon-3", "neon-4"];
const POOL_MOUNTAIN: &[&str] = &["mountain-1", "mountain-2", "mountain-3", "lumen-2"];
const POOL_STILL: &[&str] = &["still-1", "still-2", "lumen-1", "lumen-3"];
const POOL_TRAIN: &[&str] = &["train-1", "train-2", "train-3", "mountain-3"];
const POOL_CAFE: &[&str] = &["cafe-1", "cafe-2", "cafe-3", "lumen-2"];
const POOL_SQUARE: &[&str] = &["snow-1", "snow-2", "snow-3", "snow-4", "lumen-1", "lumen-2", "lumen-3", "lumen-4"];
const POOL_TALL: &[&str] = &["neon-1", "neon-2", "neon-3", "neon-4"];
const POOL_WIDE: &[&str] = &["mountain-1", "mountain-2", "mountain-3", "train-1", "train-2", "train-3"];
const POOL_THREE_FOUR: &[&str] = &["still-1", "still-2", "cafe-1", "cafe-2", "cafe-3", "studio-1", "studio-2", "studio-3", "studio-4"];

fn pool_aspect(pool: &'static [&'static str]) -> f32 {
    let (w, h) = assets::dims(pool[0]);
    w as f32 / h as f32
}

fn matches_aspect(pool: &'static [&'static str], target: f32) -> bool {
    let ar = pool_aspect(pool);
    ((ar - target) / target).abs() < 0.07
}

/// 根据描述 / 提示词关键词与目标画幅选择 Mock 结果池。
pub fn pool_for(brief: &str, prompt: &str, size: &SizeOption) -> &'static [&'static str] {
    let text = format!("{brief} {prompt}");
    let target = size.aspect();
    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));

    let keyword_pool = if has(&["雪", "冬", "围巾", "暖灯", "雪夜"]) {
        Some(POOL_SNOW)
    } else if has(&["霓虹", "街头", "雨夜", "都市", "街"]) {
        Some(POOL_NEON)
    } else if has(&["山", "纸艺", "晨雾", "层叠"]) {
        Some(POOL_MOUNTAIN)
    } else if has(&["静物", "陶", "瓶", "拱廊", "器皿"]) {
        Some(POOL_STILL)
    } else if has(&["列车", "车窗", "倒影", "站台"]) {
        Some(POOL_TRAIN)
    } else if has(&["咖啡", "窗边", "午后", "拿铁"]) {
        Some(POOL_CAFE)
    } else {
        None
    };

    if let Some(pool) = keyword_pool {
        if matches_aspect(pool, target) {
            return pool;
        }
    }
    if target < 0.75 {
        POOL_TALL
    } else if target > 1.24 {
        POOL_WIDE
    } else if target < 0.9 {
        POOL_THREE_FOUR
    } else {
        POOL_SQUARE
    }
}

/// 根据描述与参考图构建 Mock 的 AI 扩写结果（只填入提示词框，绝不自动提交）。
pub fn build_expanded_prompt(brief: &str, refs: &[RefImage], size: &SizeOption) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !refs.is_empty() {
        let pics: Vec<String> = (1..=refs.len()).map(|i| format!("<Picture {i}>")).collect();
        parts.push(format!(
            "参考 {} 的主体特征与构图关系，保持人物、服装与场景元素的一致性；",
            pics.join("、")
        ));
    }
    let core = brief.trim().trim_end_matches(['。', '.', '，', ',']).to_string();
    parts.push(format!("{core}。"));
    let light = if brief.contains("霓虹") || brief.contains("雨夜") || brief.contains("夜") {
        "冷暖对比的霓虹侧光与湿润地面反射，高光克制、暗部保留层次"
    } else if brief.contains("雪") || brief.contains("冬") {
        "柔和暖灯与冷色环境光对比，雪花轻雾层次分明，肤色自然通透"
    } else if brief.contains("咖啡") || brief.contains("午后") {
        "窗边自然侧光，温暖木色与低饱和织物，浅景深虚化背景"
    } else {
        "柔和电影感侧逆光，克制的色彩层次，主体边缘清晰"
    };
    parts.push(format!("光线与色彩：{light}。"));
    parts.push(format!(
        "构图与画质：{} 画幅（{}×{}），主体位于三分线附近，细节丰富，无文字、无水印与多余肢体。",
        size.ratio, size.w, size.h
    ));
    parts.join("")
}

/// 从参考图生成 Mock 上传占位图（模拟本地文件导入）。
pub fn mock_upload_key(index: usize) -> &'static str {
    const UPLOAD_KEYS: &[&str] = &["studio-4", "cafe-1", "neon-2", "snow-2", "still-1"];
    UPLOAD_KEYS[index % UPLOAD_KEYS.len()]
}
