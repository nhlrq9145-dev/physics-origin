//! 12-Theme Studio Architecture for Physics Origin RS v3.0.0:
//! - Defaults:          A (Pure Carbon Dark) & F (Swiss White Light)
//! - Curated Palettes:  G (Obsidian Gold), I (Leica Crimson), K (Aerospace Blueprint), M (Apple Paper)
//! - Total-Conversion:  T1 (Tektronix CRT), T2 (Retro OS 95), T3 (Comic Cel),
//!                      T4 (NERV Hex), T5 (Nixie Brass), T6 (Liquid Glass)

use eframe::egui::{
    self, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, Pos2,
    Rect, Rounding, Shadow, Stroke, TextStyle, Theme, ThemePreference, Vec2 as EguiVec2, Visuals,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeKind {
    // Default Dual Themes
    PureCarbon,  // A · 极简纯黑 (Default Dark)
    SwissWhite,  // F · 瑞士纯白 (Default Light)
    // Curated Studio Palettes
    ObsidianGold, // G · 极夜曜金
    LeicaCrimson, // I · 徕卡暗红
    BlueprintCad, // K · 工程蓝图
    ApplePaper,   // M · 苹果书纸
    // Total-Conversion Structural Themes
    TektronixCrt, // T1 · 泰克 CRT 示波器
    RetroOs95,    // T2 · 复古经典 OS 95
    ComicCel,     // T3 · 漫画赛璐璐风
    NervHex,      // T4 · NERV 战术蜂巢
    NixieBrass,   // T5 · 辉光管黄铜仪表
    LiquidGlass,  // T6 · 液态玻璃 Spatial
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeCategory {
    Default,
    Curated,
    TotalConversion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeChrome {
    Modern,      // Smooth floating islands, crisp tonal elevation
    CrtScope,    // 2px sharp hardware rack, phosphor green rim
    Retro95,     // 0px 3D chiseled raised/sunken gray bevels + navy titlebar + LCD metrics
    ComicCel,    // Bold 2.5px pure black ink outline + solid 4px offset shadow
    NervHex,     // Sharp tactical bay + diagonal orange/black caution stripe header
    NixieBrass,  // Brushed brass borders + recessed dark glowing Nixie tube readouts
    LiquidGlass, // 20px generous capsules + specular white top-edge glass rim
}

pub struct ThemeMeta {
    pub kind: ThemeKind,
    pub code: &'static str,
    pub zh_name: &'static str,
    pub en_name: &'static str,
    pub category: ThemeCategory,
}

pub const ALL_THEMES: &[ThemeMeta] = &[
    ThemeMeta { kind: ThemeKind::PureCarbon,   code: "A",  zh_name: "极简纯黑",     en_name: "Pure Carbon",     category: ThemeCategory::Default },
    ThemeMeta { kind: ThemeKind::SwissWhite,   code: "F",  zh_name: "瑞士纯白",     en_name: "Swiss White",     category: ThemeCategory::Default },
    ThemeMeta { kind: ThemeKind::ObsidianGold, code: "G",  zh_name: "极夜曜金",     en_name: "Obsidian Gold",   category: ThemeCategory::Curated },
    ThemeMeta { kind: ThemeKind::LeicaCrimson, code: "I",  zh_name: "徕卡暗红",     en_name: "Leica Crimson",   category: ThemeCategory::Curated },
    ThemeMeta { kind: ThemeKind::BlueprintCad, code: "K",  zh_name: "工程蓝图",     en_name: "CAD Blueprint",   category: ThemeCategory::Curated },
    ThemeMeta { kind: ThemeKind::ApplePaper,   code: "M",  zh_name: "苹果书纸",     en_name: "Apple Paper",     category: ThemeCategory::Curated },
    ThemeMeta { kind: ThemeKind::TektronixCrt, code: "T1", zh_name: "泰克 CRT 示波", en_name: "Tektronix CRT",   category: ThemeCategory::TotalConversion },
    ThemeMeta { kind: ThemeKind::RetroOs95,    code: "T2", zh_name: "复古 OS 95",   en_name: "Retro OS 95",     category: ThemeCategory::TotalConversion },
    ThemeMeta { kind: ThemeKind::ComicCel,     code: "T3", zh_name: "漫画赛璐璐",   en_name: "Comic Cel",       category: ThemeCategory::TotalConversion },
    ThemeMeta { kind: ThemeKind::NervHex,      code: "T4", zh_name: "NERV 蜂巢",    en_name: "NERV Hex HUD",    category: ThemeCategory::TotalConversion },
    ThemeMeta { kind: ThemeKind::NixieBrass,   code: "T5", zh_name: "辉光管黄铜",   en_name: "Nixie Brass",     category: ThemeCategory::TotalConversion },
    ThemeMeta { kind: ThemeKind::LiquidGlass,  code: "T6", zh_name: "液态玻璃",     en_name: "Liquid Glass",    category: ThemeCategory::TotalConversion },
];

/// GPU Shader backdrop & grid geometry mode passed in `style_params[0]`.
pub const SHADER_CARTESIAN: f32 = 0.0;
pub const SHADER_CRT_SCOPE: f32 = 1.0;
pub const SHADER_COMIC_HALFTONE: f32 = 2.0;
pub const SHADER_NERV_HEX: f32 = 3.0;
pub const SHADER_NIXIE_POLAR: f32 = 4.0;
pub const SHADER_LIQUID_AURORA: f32 = 5.0;
pub const SHADER_BLUEPRINT_FRAME: f32 = 6.0;
pub const SHADER_PAPER_GRAIN: f32 = 7.0;

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub kind: ThemeKind,
    pub chrome: ThemeChrome,
    pub shader_style: f32,
    pub bg_canvas: Color32,
    pub glass_bg: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub hairline: Color32,
    pub hairline_soft: Color32,
    pub grid: Color32,
    pub axis_tint: Color32,
    pub static_fill: Color32,
    pub static_stroke: Color32,
    pub text: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_secondary: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub play_fg: Color32,
    pub island_rounding: f32,
    pub card_rounding: f32,
    pub control_rounding: f32,
    pub mono_ui: bool,
    pub dark: bool,
}

impl ThemeKind {
    pub fn from_cli(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "a" | "obsidian" | "pure_carbon" | "carbon" | "dark" => Some(Self::PureCarbon),
            "f" | "swiss" | "swiss_white" | "white" | "light" => Some(Self::SwissWhite),
            "g" | "cosmos" | "obsidian_gold" | "gold" => Some(Self::ObsidianGold),
            "i" | "leica" | "crimson" | "leica_crimson" => Some(Self::LeicaCrimson),
            "k" | "blueprint" | "blueprint_cad" | "cad" => Some(Self::BlueprintCad),
            "m" | "apple" | "paper" | "apple_paper" => Some(Self::ApplePaper),
            "t1" | "crt" | "tektronix" | "scope" => Some(Self::TektronixCrt),
            "t2" | "win95" | "os95" | "retro" | "retro95" => Some(Self::RetroOs95),
            "t3" | "comic" | "cel" | "manga" => Some(Self::ComicCel),
            "t4" | "nerv" | "eva" | "hex" => Some(Self::NervHex),
            "t5" | "nixie" | "brass" => Some(Self::NixieBrass),
            "t6" | "liquid" | "glass" | "spatial" => Some(Self::LiquidGlass),
            _ => None,
        }
    }

    pub fn meta(self) -> &'static ThemeMeta {
        ALL_THEMES.iter().find(|m| m.kind == self).unwrap_or(&ALL_THEMES[0])
    }

    pub fn palette(self) -> ThemePalette {
        match self {
            // A · 极简纯黑 (Default Dark — Pure Vercel / Apple neutral carbon, zero purple haze!)
            Self::PureCarbon => ThemePalette {
                kind: self,
                chrome: ThemeChrome::Modern,
                shader_style: SHADER_CARTESIAN,
                bg_canvas: Color32::from_rgb(9, 9, 11),
                glass_bg: Color32::from_rgba_unmultiplied(20, 20, 23, 240),
                surface: Color32::from_rgb(28, 28, 33),
                surface_hover: Color32::from_rgb(39, 39, 46),
                hairline: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                hairline_soft: Color32::from_rgba_unmultiplied(255, 255, 255, 11),
                grid: Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                axis_tint: Color32::from_rgba_unmultiplied(255, 255, 255, 74),
                static_fill: Color32::from_rgba_unmultiplied(30, 32, 40, 235),
                static_stroke: Color32::from_rgb(82, 88, 102),
                text: Color32::from_rgb(244, 244, 245),
                text_secondary: Color32::from_rgb(161, 161, 170),
                text_muted: Color32::from_rgb(113, 113, 122),
                accent: Color32::from_rgb(59, 130, 246),
                accent_secondary: Color32::from_rgb(245, 158, 11),
                success: Color32::from_rgb(16, 185, 129),
                danger: Color32::from_rgb(244, 63, 94),
                play_fg: Color32::WHITE,
                island_rounding: 12.0,
                card_rounding: 9.0,
                control_rounding: 8.0,
                mono_ui: false,
                dark: true,
            },

            // F · 瑞士纯白 (Default Light — Crisp Desmos / Linear pure white!)
            Self::SwissWhite => ThemePalette {
                kind: self,
                chrome: ThemeChrome::Modern,
                shader_style: SHADER_CARTESIAN,
                bg_canvas: Color32::from_rgb(255, 255, 255),
                glass_bg: Color32::from_rgba_unmultiplied(250, 251, 252, 246),
                surface: Color32::from_rgb(241, 243, 246),
                surface_hover: Color32::from_rgb(229, 233, 239),
                hairline: Color32::from_rgba_unmultiplied(17, 24, 39, 20),
                hairline_soft: Color32::from_rgba_unmultiplied(17, 24, 39, 12),
                grid: Color32::from_rgba_unmultiplied(17, 24, 39, 32),
                axis_tint: Color32::from_rgba_unmultiplied(17, 24, 39, 78),
                static_fill: Color32::from_rgba_unmultiplied(229, 231, 235, 240),
                static_stroke: Color32::from_rgb(148, 163, 184),
                text: Color32::from_rgb(17, 24, 39),
                text_secondary: Color32::from_rgb(75, 85, 99),
                text_muted: Color32::from_rgb(107, 114, 128),
                accent: Color32::from_rgb(37, 99, 235),
                accent_secondary: Color32::from_rgb(234, 88, 12),
                success: Color32::from_rgb(5, 150, 105),
                danger: Color32::from_rgb(225, 29, 72),
                play_fg: Color32::WHITE,
                island_rounding: 12.0,
                card_rounding: 9.0,
                control_rounding: 8.0,
                mono_ui: false,
                dark: false,
            },

            // G · 极夜曜金 (Obsidian Pitch Black + Champagne Gold)
            Self::ObsidianGold => ThemePalette {
                kind: self,
                chrome: ThemeChrome::Modern,
                shader_style: SHADER_CARTESIAN,
                bg_canvas: Color32::from_rgb(8, 8, 10),
                glass_bg: Color32::from_rgba_unmultiplied(20, 20, 23, 242),
                surface: Color32::from_rgb(29, 29, 34),
                surface_hover: Color32::from_rgb(41, 41, 48),
                hairline: Color32::from_rgba_unmultiplied(245, 185, 66, 26),
                hairline_soft: Color32::from_rgba_unmultiplied(255, 255, 255, 12),
                grid: Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                axis_tint: Color32::from_rgba_unmultiplied(245, 185, 66, 98),
                static_fill: Color32::from_rgba_unmultiplied(27, 27, 32, 236),
                static_stroke: Color32::from_rgb(86, 86, 98),
                text: Color32::from_rgb(244, 244, 245),
                text_secondary: Color32::from_rgb(168, 168, 176),
                text_muted: Color32::from_rgb(118, 118, 128),
                accent: Color32::from_rgb(245, 185, 66),
                accent_secondary: Color32::from_rgb(96, 165, 250),
                success: Color32::from_rgb(52, 211, 153),
                danger: Color32::from_rgb(244, 63, 94),
                play_fg: Color32::from_rgb(8, 8, 10),
                island_rounding: 12.0,
                card_rounding: 9.0,
                control_rounding: 8.0,
                mono_ui: false,
                dark: true,
            },

            // I · 徕卡暗红 (Leica / Nothing Matte Carbon + Swiss Crimson)
            Self::LeicaCrimson => ThemePalette {
                kind: self,
                chrome: ThemeChrome::Modern,
                shader_style: SHADER_CARTESIAN,
                bg_canvas: Color32::from_rgb(11, 11, 13),
                glass_bg: Color32::from_rgba_unmultiplied(22, 22, 26, 242),
                surface: Color32::from_rgb(32, 32, 38),
                surface_hover: Color32::from_rgb(44, 44, 52),
                hairline: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                hairline_soft: Color32::from_rgba_unmultiplied(255, 255, 255, 12),
                grid: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                axis_tint: Color32::from_rgba_unmultiplied(239, 68, 68, 92),
                static_fill: Color32::from_rgba_unmultiplied(29, 29, 34, 236),
                static_stroke: Color32::from_rgb(88, 88, 98),
                text: Color32::from_rgb(250, 250, 250),
                text_secondary: Color32::from_rgb(161, 161, 170),
                text_muted: Color32::from_rgb(113, 113, 122),
                accent: Color32::from_rgb(239, 68, 68),
                accent_secondary: Color32::from_rgb(228, 228, 231),
                success: Color32::from_rgb(34, 197, 94),
                danger: Color32::from_rgb(239, 68, 68),
                play_fg: Color32::WHITE,
                island_rounding: 6.0,
                card_rounding: 4.0,
                control_rounding: 4.0,
                mono_ui: false,
                dark: true,
            },

            // K · 工程蓝图 (Aerospace CAD Cobalt Blueprint + Double Frame + 45° Hatch)
            Self::BlueprintCad => ThemePalette {
                kind: self,
                chrome: ThemeChrome::Modern,
                shader_style: SHADER_BLUEPRINT_FRAME,
                bg_canvas: Color32::from_rgb(11, 33, 66),
                glass_bg: Color32::from_rgba_unmultiplied(16, 44, 84, 240),
                surface: Color32::from_rgb(25, 59, 107),
                surface_hover: Color32::from_rgb(33, 74, 130),
                hairline: Color32::from_rgba_unmultiplied(186, 230, 253, 56),
                hairline_soft: Color32::from_rgba_unmultiplied(186, 230, 253, 28),
                grid: Color32::from_rgba_unmultiplied(186, 230, 253, 54),
                axis_tint: Color32::from_rgba_unmultiplied(248, 250, 252, 126),
                static_fill: Color32::from_rgba_unmultiplied(21, 52, 96, 230),
                static_stroke: Color32::from_rgb(125, 211, 252),
                text: Color32::from_rgb(248, 250, 252),
                text_secondary: Color32::from_rgb(186, 230, 253),
                text_muted: Color32::from_rgb(125, 180, 232),
                accent: Color32::from_rgb(56, 189, 248),
                accent_secondary: Color32::from_rgb(253, 224, 71),
                success: Color32::from_rgb(74, 222, 128),
                danger: Color32::from_rgb(253, 164, 175),
                play_fg: Color32::from_rgb(11, 33, 66),
                island_rounding: 4.0,
                card_rounding: 3.0,
                control_rounding: 3.0,
                mono_ui: true,
                dark: true,
            },

            // M · 苹果书纸 (Warm Archival Cream Paper echoing the Newton Apple icon!)
            Self::ApplePaper => ThemePalette {
                kind: self,
                chrome: ThemeChrome::Modern,
                shader_style: SHADER_PAPER_GRAIN,
                bg_canvas: Color32::from_rgb(250, 247, 240),
                glass_bg: Color32::from_rgba_unmultiplied(255, 254, 250, 244),
                surface: Color32::from_rgb(239, 236, 226),
                surface_hover: Color32::from_rgb(229, 224, 211),
                hairline: Color32::from_rgba_unmultiplied(36, 33, 28, 26),
                hairline_soft: Color32::from_rgba_unmultiplied(36, 33, 28, 15),
                grid: Color32::from_rgba_unmultiplied(58, 72, 92, 40),
                axis_tint: Color32::from_rgba_unmultiplied(37, 87, 138, 92),
                static_fill: Color32::from_rgba_unmultiplied(229, 224, 211, 238),
                static_stroke: Color32::from_rgb(142, 134, 120),
                text: Color32::from_rgb(35, 32, 28),
                text_secondary: Color32::from_rgb(100, 93, 82),
                text_muted: Color32::from_rgb(134, 126, 114),
                accent: Color32::from_rgb(37, 87, 138),
                accent_secondary: Color32::from_rgb(200, 75, 49),
                success: Color32::from_rgb(75, 131, 102),
                danger: Color32::from_rgb(200, 75, 49),
                play_fg: Color32::from_rgb(255, 254, 250),
                island_rounding: 11.0,
                card_rounding: 8.0,
                control_rounding: 7.0,
                mono_ui: false,
                dark: false,
            },

            // ==================== TOTAL-CONVERSION STRUCTURAL THEMES (T1 ~ T6) ====================

            // T1 · 泰克 CRT 示波器 (Tektronix Analog Lab Oscilloscope — CRT Scanlines + Center Reticle Ticks + Phosphor Glow!)
            Self::TektronixCrt => ThemePalette {
                kind: self,
                chrome: ThemeChrome::CrtScope,
                shader_style: SHADER_CRT_SCOPE,
                bg_canvas: Color32::from_rgb(5, 14, 9),
                glass_bg: Color32::from_rgba_unmultiplied(7, 20, 14, 238),
                surface: Color32::from_rgb(11, 30, 20),
                surface_hover: Color32::from_rgb(17, 45, 31),
                hairline: Color32::from_rgba_unmultiplied(52, 245, 164, 96),
                hairline_soft: Color32::from_rgba_unmultiplied(52, 245, 164, 42),
                grid: Color32::from_rgba_unmultiplied(52, 245, 164, 42),
                axis_tint: Color32::from_rgba_unmultiplied(52, 245, 164, 125),
                static_fill: Color32::from_rgba_unmultiplied(12, 42, 28, 175),
                static_stroke: Color32::from_rgb(52, 245, 164),
                text: Color32::from_rgb(184, 252, 224),
                text_secondary: Color32::from_rgb(112, 214, 168),
                text_muted: Color32::from_rgb(66, 152, 114),
                accent: Color32::from_rgb(52, 245, 164),
                accent_secondary: Color32::from_rgb(255, 184, 77),
                success: Color32::from_rgb(52, 245, 164),
                danger: Color32::from_rgb(255, 110, 110),
                play_fg: Color32::from_rgb(5, 14, 9),
                island_rounding: 2.0,
                card_rounding: 2.0,
                control_rounding: 2.0,
                mono_ui: true,
                dark: true,
            },

            // T2 · 复古经典 OS 95 (Classic 1995 Scientific Workstation — 3D Chiseled Gray Bevels + Navy Bars + Sunken LCD!)
            Self::RetroOs95 => ThemePalette {
                kind: self,
                chrome: ThemeChrome::Retro95,
                shader_style: SHADER_CARTESIAN,
                bg_canvas: Color32::from_rgb(255, 255, 255),
                glass_bg: Color32::from_rgb(192, 192, 192),
                surface: Color32::from_rgb(220, 220, 220),
                surface_hover: Color32::from_rgb(208, 208, 208),
                hairline: Color32::from_rgb(128, 128, 128),
                hairline_soft: Color32::from_rgb(160, 160, 160),
                grid: Color32::from_rgba_unmultiplied(100, 116, 139, 54),
                axis_tint: Color32::from_rgba_unmultiplied(30, 41, 59, 130),
                static_fill: Color32::from_rgb(192, 192, 192),
                static_stroke: Color32::from_rgb(0, 0, 0),
                text: Color32::from_rgb(0, 0, 0),
                text_secondary: Color32::from_rgb(36, 36, 36),
                text_muted: Color32::from_rgb(80, 80, 80),
                accent: Color32::from_rgb(0, 0, 128),
                accent_secondary: Color32::from_rgb(128, 0, 0),
                success: Color32::from_rgb(0, 128, 0),
                danger: Color32::from_rgb(180, 0, 0),
                play_fg: Color32::WHITE,
                island_rounding: 0.0,
                card_rounding: 0.0,
                control_rounding: 0.0,
                mono_ui: false,
                dark: false,
            },

            // T3 · 漫画赛璐璐风 (Cel-Shaded Neo-Brutalist Comic — Halftone Page + 2.5px Ink Outlines + Solid Black Offset Shadows!)
            Self::ComicCel => ThemePalette {
                kind: self,
                chrome: ThemeChrome::ComicCel,
                shader_style: SHADER_COMIC_HALFTONE,
                bg_canvas: Color32::from_rgb(255, 251, 235),
                glass_bg: Color32::from_rgb(255, 255, 255),
                surface: Color32::from_rgb(254, 243, 199),
                surface_hover: Color32::from_rgb(253, 230, 138),
                hairline: Color32::from_rgb(17, 17, 17),
                hairline_soft: Color32::from_rgba_unmultiplied(17, 17, 17, 90),
                grid: Color32::from_rgba_unmultiplied(17, 17, 17, 38),
                axis_tint: Color32::from_rgba_unmultiplied(17, 17, 17, 110),
                static_fill: Color32::from_rgb(226, 232, 240),
                static_stroke: Color32::from_rgb(17, 17, 17),
                text: Color32::from_rgb(17, 17, 17),
                text_secondary: Color32::from_rgb(45, 45, 45),
                text_muted: Color32::from_rgb(82, 82, 91),
                accent: Color32::from_rgb(239, 35, 60),
                accent_secondary: Color32::from_rgb(255, 214, 10),
                success: Color32::from_rgb(16, 185, 129),
                danger: Color32::from_rgb(239, 35, 60),
                play_fg: Color32::WHITE,
                island_rounding: 2.0,
                card_rounding: 2.0,
                control_rounding: 2.0,
                mono_ui: false,
                dark: false,
            },

            // T4 · NERV 战术蜂巢 (MAGI Tactical Amber-Red — Real GPU Hexagonal Honeycomb Grid + Hazard Stripes!)
            Self::NervHex => ThemePalette {
                kind: self,
                chrome: ThemeChrome::NervHex,
                shader_style: SHADER_NERV_HEX,
                bg_canvas: Color32::from_rgb(7, 4, 4),
                glass_bg: Color32::from_rgba_unmultiplied(17, 7, 5, 240),
                surface: Color32::from_rgb(31, 13, 8),
                surface_hover: Color32::from_rgb(48, 20, 11),
                hairline: Color32::from_rgba_unmultiplied(255, 107, 0, 155),
                hairline_soft: Color32::from_rgba_unmultiplied(255, 107, 0, 56),
                grid: Color32::from_rgba_unmultiplied(255, 107, 0, 48),
                axis_tint: Color32::from_rgba_unmultiplied(255, 30, 56, 118),
                static_fill: Color32::from_rgba_unmultiplied(36, 15, 8, 210),
                static_stroke: Color32::from_rgb(255, 107, 0),
                text: Color32::from_rgb(255, 186, 118),
                text_secondary: Color32::from_rgb(255, 138, 56),
                text_muted: Color32::from_rgb(176, 92, 46),
                accent: Color32::from_rgb(255, 107, 0),
                accent_secondary: Color32::from_rgb(57, 255, 20),
                success: Color32::from_rgb(57, 255, 20),
                danger: Color32::from_rgb(255, 30, 56),
                play_fg: Color32::from_rgb(7, 4, 4),
                island_rounding: 0.0,
                card_rounding: 0.0,
                control_rounding: 0.0,
                mono_ui: true,
                dark: true,
            },

            // T5 · 辉光管黄铜仪表 (Nixie-Tube & Brushed Brass Lab — Polar Compass Dial + Glowing Amber Nixie Tubes!)
            Self::NixieBrass => ThemePalette {
                kind: self,
                chrome: ThemeChrome::NixieBrass,
                shader_style: SHADER_NIXIE_POLAR,
                bg_canvas: Color32::from_rgb(20, 13, 9),
                glass_bg: Color32::from_rgba_unmultiplied(28, 19, 13, 242),
                surface: Color32::from_rgb(14, 8, 5), // Recessed dark Nixie glass housing!
                surface_hover: Color32::from_rgb(46, 32, 22),
                hairline: Color32::from_rgba_unmultiplied(196, 154, 82, 132),
                hairline_soft: Color32::from_rgba_unmultiplied(196, 154, 82, 52),
                grid: Color32::from_rgba_unmultiplied(196, 154, 82, 54),
                axis_tint: Color32::from_rgba_unmultiplied(255, 122, 26, 112),
                static_fill: Color32::from_rgba_unmultiplied(42, 30, 21, 232),
                static_stroke: Color32::from_rgb(196, 154, 82),
                text: Color32::from_rgb(243, 223, 188),
                text_secondary: Color32::from_rgb(196, 154, 82),
                text_muted: Color32::from_rgb(146, 114, 70),
                accent: Color32::from_rgb(255, 136, 36),
                accent_secondary: Color32::from_rgb(196, 154, 82),
                success: Color32::from_rgb(138, 177, 125),
                danger: Color32::from_rgb(232, 102, 74),
                play_fg: Color32::from_rgb(20, 13, 9),
                island_rounding: 8.0,
                card_rounding: 6.0,
                control_rounding: 5.0,
                mono_ui: false,
                dark: true,
            },

            // T6 · 液态玻璃 Spatial (Apple visionOS — Luminous Twilight Aurora + Specular White Rim Frosted Capsules!)
            Self::LiquidGlass => ThemePalette {
                kind: self,
                chrome: ThemeChrome::LiquidGlass,
                shader_style: SHADER_LIQUID_AURORA,
                bg_canvas: Color32::from_rgb(12, 21, 38),
                glass_bg: Color32::from_rgba_unmultiplied(26, 42, 68, 178),
                surface: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                surface_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 42),
                hairline: Color32::from_rgba_unmultiplied(255, 255, 255, 76),
                hairline_soft: Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                grid: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                axis_tint: Color32::from_rgba_unmultiplied(165, 243, 252, 72),
                static_fill: Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                static_stroke: Color32::from_rgba_unmultiplied(255, 255, 255, 96),
                text: Color32::from_rgb(255, 255, 255),
                text_secondary: Color32::from_rgb(226, 238, 252),
                text_muted: Color32::from_rgb(190, 214, 240),
                accent: Color32::from_rgb(125, 211, 252),
                accent_secondary: Color32::from_rgb(251, 191, 36),
                success: Color32::from_rgb(110, 231, 183),
                danger: Color32::from_rgb(251, 113, 133),
                play_fg: Color32::from_rgb(12, 21, 38),
                island_rounding: 20.0,
                card_rounding: 14.0,
                control_rounding: 12.0,
                mono_ui: false,
                dark: true,
            },
        }
    }

    pub fn apply_to_egui(self, ctx: &egui::Context) {
        let p = self.palette();
        let mut visuals = if p.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        visuals.panel_fill = p.bg_canvas;
        visuals.window_fill = p.glass_bg;
        visuals.window_rounding = Rounding::same(p.island_rounding);
        visuals.window_stroke = match p.chrome {
            ThemeChrome::ComicCel => Stroke::new(2.4_f32, p.hairline),
            ThemeChrome::CrtScope | ThemeChrome::NervHex | ThemeChrome::NixieBrass => {
                Stroke::new(1.1_f32, p.hairline)
            }
            _ => Stroke::NONE,
        };
        visuals.window_shadow = match p.chrome {
            ThemeChrome::ComicCel => Shadow {
                offset: EguiVec2::new(4.0, 4.0),
                blur: 0.0,
                spread: 0.0,
                color: Color32::from_rgb(17, 17, 17),
            },
            ThemeChrome::Retro95 => Shadow {
                offset: EguiVec2::new(2.0, 2.0),
                blur: 0.0,
                spread: 0.0,
                color: Color32::from_black_alpha(75),
            },
            _ => Shadow {
                offset: EguiVec2::new(0.0, 12.0),
                blur: 32.0,
                spread: 0.0,
                color: Color32::from_black_alpha(if p.dark { 135 } else { 22 }),
            },
        };
        visuals.popup_shadow = visuals.window_shadow;
        visuals.extreme_bg_color = if p.chrome == ThemeChrome::Retro95 {
            Color32::WHITE
        } else {
            p.bg_canvas
        };
        visuals.faint_bg_color = p.surface;
        visuals.override_text_color = Some(p.text);

        let r_widget = Rounding::same(p.control_rounding);
        let w_stroke = match p.chrome {
            ThemeChrome::ComicCel => Stroke::new(1.8_f32, Color32::from_rgb(17, 17, 17)),
            ThemeChrome::Retro95 => Stroke::new(1.0_f32, Color32::from_rgb(112, 112, 112)),
            ThemeChrome::CrtScope | ThemeChrome::NervHex | ThemeChrome::NixieBrass => {
                Stroke::new(0.8_f32, p.hairline_soft)
            }
            _ => Stroke::NONE,
        };

        visuals.widgets.noninteractive.rounding = r_widget;
        visuals.widgets.noninteractive.bg_fill = p.surface;
        visuals.widgets.noninteractive.weak_bg_fill = p.surface;
        visuals.widgets.noninteractive.bg_stroke = w_stroke;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);

        visuals.widgets.inactive.rounding = r_widget;
        visuals.widgets.inactive.bg_fill = p.surface;
        visuals.widgets.inactive.weak_bg_fill = p.surface;
        visuals.widgets.inactive.bg_stroke = w_stroke;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);

        visuals.widgets.hovered.rounding = r_widget;
        visuals.widgets.hovered.bg_fill = p.surface_hover;
        visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
        visuals.widgets.hovered.bg_stroke = w_stroke;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, p.text);
        visuals.widgets.hovered.expansion = 0.0;

        visuals.widgets.active.rounding = r_widget;
        visuals.widgets.active.bg_fill =
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 72);
        visuals.widgets.active.weak_bg_fill = visuals.widgets.active.bg_fill;
        visuals.widgets.active.bg_stroke = w_stroke;
        visuals.widgets.active.fg_stroke = Stroke::new(1.3_f32, p.text);

        visuals.widgets.open.rounding = r_widget;
        visuals.widgets.open.bg_fill = p.surface_hover;
        visuals.widgets.open.weak_bg_fill = p.surface_hover;
        visuals.widgets.open.bg_stroke = w_stroke;
        visuals.widgets.open.fg_stroke = Stroke::new(1.2_f32, p.text);

        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(
            p.accent.r(),
            p.accent.g(),
            p.accent.b(),
            if p.dark { 58 } else { 38 },
        );
        visuals.selection.stroke = Stroke::NONE;

        ctx.set_visuals_of(Theme::Dark, visuals.clone());
        ctx.set_visuals_of(Theme::Light, visuals.clone());
        ctx.set_theme(if p.dark {
            ThemePreference::Dark
        } else {
            ThemePreference::Light
        });
        ctx.set_visuals(visuals);

        ctx.style_mut(|s| {
            s.spacing.item_spacing = EguiVec2::new(6.0, 5.0);
            s.spacing.button_padding = EguiVec2::new(8.0, 4.0);
            s.spacing.interact_size = EguiVec2::new(32.0, 22.0);
            let fam = if p.mono_ui {
                FontFamily::Monospace
            } else {
                FontFamily::Proportional
            };
            s.text_styles.insert(TextStyle::Heading, FontId::new(14.0, fam.clone()));
            s.text_styles.insert(TextStyle::Body, FontId::new(12.0, fam.clone()));
            s.text_styles.insert(TextStyle::Button, FontId::new(11.8, fam.clone()));
            s.text_styles.insert(TextStyle::Small, FontId::new(10.5, fam));
            s.text_styles.insert(TextStyle::Monospace, FontId::monospace(11.0));
        });
    }
}

/// Paint authentic 3D Win95 raised or sunken chisel bevel around `rect`.
pub fn paint_win95_bevel(painter: &egui::Painter, rect: Rect, raised: bool) {
    let hi = if raised { Color32::WHITE } else { Color32::from_rgb(96, 96, 96) };
    let lo = if raised { Color32::from_rgb(96, 96, 96) } else { Color32::WHITE };
    let lo2 = if raised { Color32::from_rgb(48, 48, 48) } else { Color32::from_rgb(220, 220, 220) };
    let r = rect.shrink(0.5);
    painter.line_segment([r.left_bottom(), r.left_top()], Stroke::new(1.5_f32, hi));
    painter.line_segment([r.left_top(), r.right_top()], Stroke::new(1.5_f32, hi));
    painter.line_segment([r.right_top(), r.right_bottom()], Stroke::new(1.5_f32, lo));
    painter.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.5_f32, lo));
    let r2 = rect.shrink(1.8);
    painter.line_segment([r2.right_top(), r2.right_bottom()], Stroke::new(1.0_f32, lo2));
    painter.line_segment([r2.left_bottom(), r2.right_bottom()], Stroke::new(1.0_f32, lo2));
}

/// Paint theme-specific decorative chrome overlays on a floating island after its `Frame` finishes.
pub fn paint_island_chrome(painter: &egui::Painter, rect: Rect, palette: ThemePalette) {
    match palette.chrome {
        ThemeChrome::Retro95 => {
            paint_win95_bevel(painter, rect, true);
        }
        ThemeChrome::NervHex => {
            // Crisp top caution bar + corner accent ticks
            let stripe_h = 3.0_f32;
            let bar = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.min.y + stripe_h));
            let mut x = bar.min.x;
            let mut on = true;
            while x < bar.max.x {
                let x2 = (x + 7.0).min(bar.max.x);
                if on {
                    painter.rect_filled(
                        Rect::from_min_max(Pos2::new(x, bar.min.y), Pos2::new(x2, bar.max.y)),
                        Rounding::ZERO,
                        palette.accent,
                    );
                }
                x += 7.0;
                on = !on;
            }
            // Tactical L-corner brackets
            let l = 8.0_f32;
            let st = Stroke::new(1.8_f32, palette.accent);
            painter.line_segment([rect.left_top(), Pos2::new(rect.min.x + l, rect.min.y)], st);
            painter.line_segment([rect.left_top(), Pos2::new(rect.min.x, rect.min.y + l)], st);
            painter.line_segment([rect.right_bottom(), Pos2::new(rect.max.x - l, rect.max.y)], st);
            painter.line_segment([rect.right_bottom(), Pos2::new(rect.max.x, rect.max.y - l)], st);
        }
        ThemeChrome::LiquidGlass => {
            // Specular bright white glass highlight along the upper inner rim
            let inset = palette.island_rounding.min(rect.width() * 0.35);
            painter.line_segment(
                [
                    Pos2::new(rect.min.x + inset, rect.min.y + 1.0),
                    Pos2::new(rect.max.x - inset, rect.min.y + 1.0),
                ],
                Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 130)),
            );
        }
        ThemeChrome::CrtScope => {
            // Subtle outer phosphor glow halo
            painter.rect_stroke(
                rect.expand(1.2),
                Rounding::same(palette.island_rounding),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(52, 245, 164, 30)),
            );
        }
        ThemeChrome::NixieBrass => {
            // Corner brass rivets
            let r = 1.6_f32;
            let c = Color32::from_rgba_unmultiplied(226, 186, 114, 150);
            for pt in [
                Pos2::new(rect.min.x + 5.0, rect.min.y + 5.0),
                Pos2::new(rect.max.x - 5.0, rect.min.y + 5.0),
                Pos2::new(rect.min.x + 5.0, rect.max.y - 5.0),
                Pos2::new(rect.max.x - 5.0, rect.max.y - 5.0),
            ] {
                painter.circle_filled(pt, r, c);
            }
        }
        ThemeChrome::Modern | ThemeChrome::ComicCel => {}
    }
}

/// Build a theme-faithful island `Frame` for use in `show_island(...)`.
pub fn island_frame(palette: ThemePalette, rounding_override: Option<f32>, margin: Margin) -> Frame {
    let rounding = rounding_override.unwrap_or(palette.island_rounding);
    let (stroke, shadow) = match palette.chrome {
        ThemeChrome::Modern => (
            Stroke::new(0.8_f32, palette.hairline),
            Shadow {
                offset: EguiVec2::new(0.0, 10.0),
                blur: 28.0,
                spread: 0.0,
                color: Color32::from_black_alpha(if palette.dark { 130 } else { 20 }),
            },
        ),
        ThemeChrome::CrtScope => (
            Stroke::new(1.1_f32, palette.hairline),
            Shadow {
                offset: EguiVec2::ZERO,
                blur: 18.0,
                spread: 0.0,
                color: Color32::from_rgba_unmultiplied(52, 245, 164, 24),
            },
        ),
        ThemeChrome::Retro95 => (
            Stroke::NONE,
            Shadow {
                offset: EguiVec2::new(2.0, 2.0),
                blur: 0.0,
                spread: 0.0,
                color: Color32::from_black_alpha(80),
            },
        ),
        ThemeChrome::ComicCel => (
            Stroke::new(2.4_f32, Color32::from_rgb(17, 17, 17)),
            Shadow {
                offset: EguiVec2::new(4.0, 4.0),
                blur: 0.0,
                spread: 0.0,
                color: Color32::from_rgb(17, 17, 17),
            },
        ),
        ThemeChrome::NervHex => (
            Stroke::new(1.1_f32, palette.hairline),
            Shadow {
                offset: EguiVec2::new(0.0, 6.0),
                blur: 16.0,
                spread: 0.0,
                color: Color32::from_black_alpha(150),
            },
        ),
        ThemeChrome::NixieBrass => (
            Stroke::new(1.2_f32, palette.hairline),
            Shadow {
                offset: EguiVec2::new(0.0, 10.0),
                blur: 26.0,
                spread: 0.0,
                color: Color32::from_black_alpha(155),
            },
        ),
        ThemeChrome::LiquidGlass => (
            Stroke::new(1.0_f32, palette.hairline),
            Shadow {
                offset: EguiVec2::new(0.0, 14.0),
                blur: 36.0,
                spread: 0.0,
                color: Color32::from_black_alpha(110),
            },
        ),
    };
    Frame::none()
        .fill(palette.glass_bg)
        .stroke(stroke)
        .rounding(Rounding::same(rounding))
        .inner_margin(margin)
        .shadow(shadow)
}

/// Spacious adaptive major grid step (~96px visual spacing).
pub fn adaptive_grid_step(scale_px_per_unit: f64) -> f64 {
    let target_world = 96.0 / scale_px_per_unit.max(1e-5);
    let p10 = 10.0_f64.powf(target_world.max(1e-6).log10().floor());
    if target_world / p10 > 5.0 {
        5.0 * p10
    } else if target_world / p10 > 2.0 {
        2.0 * p10
    } else {
        p10
    }
}

/// Subtle, unobtrusive coordinate axis tick numbers in harmonious muted ink.
pub fn draw_grid_axis_labels(
    painter: &egui::Painter,
    rect: Rect,
    cam_x: f64,
    cam_y: f64,
    scale: f64,
    unit_suffix: &str,
    palette: ThemePalette,
    inspector_open: bool,
) {
    // Skip Cartesian axis tick numbers on hexagonal or polar-compass grids so they never conflict!
    if matches!(palette.chrome, ThemeChrome::NervHex | ThemeChrome::NixieBrass) {
        return;
    }
    let step = adaptive_grid_step(scale);
    if !step.is_finite() || step <= 0.0 {
        return;
    }
    let cx = rect.center().x as f64;
    let cy = rect.center().y as f64;
    let min_wx = cam_x + (rect.min.x as f64 - cx) / scale;
    let max_wx = cam_x + (rect.max.x as f64 - cx) / scale;
    let min_wy = cam_y - (rect.max.y as f64 - cy) / scale;
    let max_wy = cam_y - (rect.min.y as f64 - cy) / scale;

    let safe_left = rect.min.x + 68.0;
    let safe_right = rect.max.x - if inspector_open { 312.0 } else { 20.0 };
    let safe_top = rect.min.y + 64.0;
    let safe_bottom = rect.max.y - 68.0;
    if safe_right <= safe_left + 40.0 || safe_bottom <= safe_top + 40.0 {
        return;
    }

    let font = FontId::monospace(10.0);
    let lbl_col = Color32::from_rgba_unmultiplied(
        palette.text_muted.r(),
        palette.text_muted.g(),
        palette.text_muted.b(),
        if palette.dark { 175 } else { 195 },
    );

    let fmt_val = |v: f64| -> String {
        let v_clean = if v.abs() < step * 1e-4 { 0.0 } else { v };
        if step >= 1.0 {
            format!("{v_clean:.0}{unit_suffix}")
        } else if step >= 0.1 {
            format!("{v_clean:.1}{unit_suffix}")
        } else {
            format!("{v_clean:.2}{unit_suffix}")
        }
    };

    let raw_axis_y = (cy - (0.0 - cam_y) * scale) as f32;
    let label_y = (raw_axis_y + 5.0).clamp(safe_top + 2.0, safe_bottom - 14.0);
    let ix0 = (min_wx / step).floor() as i64;
    let ix1 = (max_wx / step).ceil() as i64;
    if (ix1 - ix0) <= 45 {
        for ix in ix0..=ix1 {
            if ix == 0 {
                continue;
            }
            let wx = ix as f64 * step;
            let sx = (cx + (wx - cam_x) * scale) as f32;
            if sx < safe_left + 16.0 || sx > safe_right - 16.0 {
                continue;
            }
            painter.text(Pos2::new(sx, label_y), Align2::CENTER_TOP, fmt_val(wx), font.clone(), lbl_col);
        }
    }

    let raw_axis_x = (cx + (0.0 - cam_x) * scale) as f32;
    let label_x = (raw_axis_x + 6.0).clamp(safe_left + 2.0, safe_right - 36.0);
    let iy0 = (min_wy / step).floor() as i64;
    let iy1 = (max_wy / step).ceil() as i64;
    if (iy1 - iy0) <= 45 {
        for iy in iy0..=iy1 {
            if iy == 0 {
                continue;
            }
            let wy = iy as f64 * step;
            let sy = (cy - (wy - cam_y) * scale) as f32;
            if sy < safe_top + 14.0 || sy > safe_bottom - 14.0 {
                continue;
            }
            painter.text(Pos2::new(label_x, sy), Align2::LEFT_CENTER, fmt_val(wy), font.clone(), lbl_col);
        }
    }

    if raw_axis_x >= safe_left && raw_axis_x <= safe_right && raw_axis_y >= safe_top && raw_axis_y <= safe_bottom {
        painter.text(
            Pos2::new(raw_axis_x + 6.0, raw_axis_y + 5.0),
            Align2::LEFT_TOP,
            "0",
            font,
            lbl_col,
        );
    }
}

/// Theme-faithful floating micro-pill drawn directly on the canvas.
pub fn draw_canvas_pill(
    painter: &egui::Painter,
    pos: Pos2,
    text: &str,
    font: FontId,
    text_col: Color32,
    dot_col: Option<Color32>,
    palette: ThemePalette,
) -> Rect {
    let galley = painter.layout_no_wrap(text.to_string(), font, text_col);
    let dot_space = if dot_col.is_some() { 12.0 } else { 0.0 };
    let pad = EguiVec2::new(11.0, 5.5);
    let r = Rect::from_min_size(pos, EguiVec2::new(galley.size().x + dot_space, galley.size().y) + pad * 2.0);
    let rnd = Rounding::same(palette.card_rounding);

    match palette.chrome {
        ThemeChrome::ComicCel => {
            painter.rect_filled(r.translate(EguiVec2::new(3.0, 3.0)), rnd, Color32::from_rgb(17, 17, 17));
            painter.rect(r, rnd, palette.glass_bg, Stroke::new(2.0_f32, Color32::from_rgb(17, 17, 17)));
        }
        ThemeChrome::Retro95 => {
            painter.rect_filled(r, Rounding::ZERO, palette.glass_bg);
            paint_win95_bevel(painter, r, true);
        }
        ThemeChrome::CrtScope | ThemeChrome::NervHex | ThemeChrome::NixieBrass | ThemeChrome::LiquidGlass => {
            painter.rect(r, rnd, palette.glass_bg, Stroke::new(1.0_f32, palette.hairline));
        }
        ThemeChrome::Modern => {
            let sh = r.translate(EguiVec2::new(0.0, 2.0)).expand(1.0);
            painter.rect_filled(sh, rnd, Color32::from_black_alpha(if palette.dark { 65 } else { 14 }));
            painter.rect(r, rnd, palette.glass_bg, Stroke::new(0.75_f32, palette.hairline));
        }
    }
    if let Some(dc) = dot_col {
        painter.circle_filled(Pos2::new(r.min.x + pad.x + 3.0, r.center().y), 3.0, dc);
    }
    painter.galley(Pos2::new(r.min.x + pad.x + dot_space, r.min.y + pad.y), galley, text_col);
    r
}

/// Minimal architectural scale bar & coordinate readout at bottom-left of canvas.
pub fn draw_minimal_scale_hud(
    painter: &egui::Painter,
    viewport_rect: Rect,
    world_x: f64,
    world_y: f64,
    scale_px_per_unit: f64,
    unit_label: &str,
    palette: ThemePalette,
) {
    let nice_w = adaptive_grid_step(scale_px_per_unit);
    let bar_px = (nice_w * scale_px_per_unit).clamp(42.0, 140.0) as f32;
    let nice_str = if nice_w >= 1.0 {
        format!("{nice_w:.0} {unit_label}")
    } else {
        format!("{nice_w:.2} {unit_label}")
    };
    let coord_str = format!("{world_x:+.2}, {world_y:+.2} {unit_label}");

    let g_scale = painter.layout_no_wrap(nice_str, FontId::monospace(10.0), palette.text_secondary);
    let g_coord = painter.layout_no_wrap(coord_str, FontId::monospace(10.5), palette.text_muted);

    let x0 = viewport_rect.min.x + 70.0;
    let y_base = viewport_rect.max.y - 20.0;
    let x1 = x0 + bar_px;

    let s_bar = Stroke::new(1.3_f32, palette.text_muted);
    painter.line_segment([Pos2::new(x0, y_base), Pos2::new(x1, y_base)], s_bar);
    painter.line_segment([Pos2::new(x0, y_base - 4.0), Pos2::new(x0, y_base + 1.0)], s_bar);
    painter.line_segment([Pos2::new(x1, y_base - 4.0), Pos2::new(x1, y_base + 1.0)], s_bar);
    painter.galley(
        Pos2::new(x0 + (bar_px - g_scale.size().x) * 0.5, y_base - g_scale.size().y - 3.0),
        g_scale,
        palette.text_secondary,
    );
    painter.galley(
        Pos2::new(x1 + 12.0, y_base - g_coord.size().y * 0.72),
        g_coord,
        palette.text_muted,
    );
}

pub fn color32_to_rgba_f32(c: Color32) -> [f32; 4] {
    [
        c.r() as f32 / 255.0,
        c.g() as f32 / 255.0,
        c.b() as f32 / 255.0,
        c.a() as f32 / 255.0,
    ]
}

pub fn parse_hex_color(hex: &str, fallback: Color32) -> Color32 {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        ) {
            return Color32::from_rgb(r, g, b);
        }
    }
    fallback
}

/// Load native Windows CJK fonts (Microsoft YaHei / SimHei) into egui so Chinese characters render crisply.
pub fn install_windows_cjk_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let candidates = [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyh.ttf",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\Deng.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("windows_cjk".to_string(), FontData::from_owned(bytes));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "windows_cjk".to_string());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push("windows_cjk".to_string());
            break;
        }
    }
    ctx.set_fonts(fonts);
}
