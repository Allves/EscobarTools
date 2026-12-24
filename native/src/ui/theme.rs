use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Vec2};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeKind {
    // Dark themes
    Midnight,   // Coolors: 02010a-04052e-140152-22007c (default)
    Darcula,    // JetBrains Darcula
    OneDarkPro, // Atom / VS Code One Dark Pro
    Edda,       // Classic dark violet + mint
    // Light themes
    DesertSage, // Coolors: cb997e-ddbea9-ffe8d6-b7b7a4-a5a58d-6b705c
    RoseBlush,  // Coolors: e4b1ab-fbc3bc-fde1de-fef0ef-ffffff
    NordicSnow, // Clean light cool-slate + blue
    LatteMint,  // Soft warm paper + emerald/teal
    /// One of `PAIRED_THEMES` (by index), which come in a dark and a light version
    Paired { index: usize, light: bool },
}

/// A theme with both versions. Only these colors are written by hand; `Seed::palette` derives the rest.
struct PairedTheme {
    name: &'static str,
    dark_id: &'static str,
    light_id: &'static str,
    dark: Seed,
    light: Seed,
}

/// Official colors: canvas, card, border, text, muted text, accent, on, warning, error
struct Seed([u32; 9]);

#[rustfmt::skip]
const PAIRED_THEMES: &[PairedTheme] = &[
    PairedTheme {
        name: "Catppuccin", dark_id: "catppuccin-dark", light_id: "catppuccin-light",
        dark: Seed([0x1E1E2E, 0x313244, 0x45475A, 0xCDD6F4, 0xA6ADC8, 0xCBA6F7, 0xA6E3A1, 0xF9E2AF, 0xF38BA8]),
        light: Seed([0xEFF1F5, 0xE6E9EF, 0xCCD0DA, 0x4C4F69, 0x6C6F85, 0x8839EF, 0x40A02B, 0xDF8E1D, 0xD20F39]),
    },
    PairedTheme {
        name: "Rosé Pine", dark_id: "rosepine-dark", light_id: "rosepine-light",
        dark: Seed([0x191724, 0x1F1D2E, 0x403D52, 0xE0DEF4, 0x908CAA, 0xC4A7E7, 0x9CCFD8, 0xF6C177, 0xEB6F92]),
        light: Seed([0xFAF4ED, 0xFFFAF3, 0xDFDAD9, 0x464261, 0x797593, 0x907AA9, 0x56949F, 0xEA9D34, 0xB4637A]),
    },
    PairedTheme {
        name: "Tokyo Night", dark_id: "tokyonight-dark", light_id: "tokyonight-light",
        dark: Seed([0x1A1B26, 0x24283B, 0x3B4261, 0xC0CAF5, 0xA9B1D6, 0x7AA2F7, 0x9ECE6A, 0xE0AF68, 0xF7768E]),
        light: Seed([0xE1E2E7, 0xD0D5E3, 0xA8AECB, 0x3760BF, 0x6172B0, 0x2E7DE9, 0x587539, 0x8C6C3E, 0xF52A65]),
    },
    PairedTheme {
        name: "Everforest", dark_id: "everforest-dark", light_id: "everforest-light",
        dark: Seed([0x2D353B, 0x343F44, 0x475258, 0xD3C6AA, 0x9DA9A0, 0xA7C080, 0x83C092, 0xDBBC7F, 0xE67E80]),
        light: Seed([0xFDF6E3, 0xF4F0D9, 0xE0DCC7, 0x5C6A72, 0x829181, 0x8DA101, 0x35A77C, 0xDFA000, 0xF85552]),
    },
    PairedTheme {
        name: "Gruvbox", dark_id: "gruvbox-dark", light_id: "gruvbox-light",
        dark: Seed([0x282828, 0x3C3836, 0x504945, 0xEBDBB2, 0xA89984, 0xFE8019, 0xB8BB26, 0xFABD2F, 0xFB4934]),
        light: Seed([0xFBF1C7, 0xEBDBB2, 0xD5C4A1, 0x3C3836, 0x7C6F64, 0xAF3A03, 0x79740E, 0xB57614, 0x9D0006]),
    },
    PairedTheme {
        name: "Kanagawa", dark_id: "kanagawa-dark", light_id: "kanagawa-light",
        dark: Seed([0x1F1F28, 0x2A2A37, 0x54546D, 0xDCD7BA, 0xC8C093, 0x7E9CD8, 0x98BB6C, 0xE6C384, 0xE46876]),
        light: Seed([0xF2ECBC, 0xE5DDB0, 0xD5CEA3, 0x545464, 0x716E61, 0x4D699B, 0x6F894E, 0xDE9800, 0xC84053]),
    },
    PairedTheme {
        name: "Dracula", dark_id: "dracula-dark", light_id: "dracula-light",
        dark: Seed([0x282A36, 0x343746, 0x44475A, 0xF8F8F2, 0x6272A4, 0xBD93F9, 0x50FA7B, 0xF1FA8C, 0xFF5555]),
        light: Seed([0xFFFBEB, 0xEFEDDC, 0xCFCFDE, 0x1F1F1F, 0x6C664B, 0x644AC9, 0x14710A, 0x846E15, 0xCB3A2A]),
    },
    PairedTheme {
        name: "Solarized", dark_id: "solarized-dark", light_id: "solarized-light",
        dark: Seed([0x002B36, 0x073642, 0x586E75, 0x93A1A1, 0x839496, 0x268BD2, 0x859900, 0xB58900, 0xDC322F]),
        light: Seed([0xFDF6E3, 0xEEE8D5, 0x93A1A1, 0x586E75, 0x657B83, 0x268BD2, 0x859900, 0xB58900, 0xDC322F]),
    },
    PairedTheme {
        name: "Flexoki", dark_id: "flexoki-dark", light_id: "flexoki-light",
        dark: Seed([0x100F0F, 0x1C1B1A, 0x343331, 0xCECDC3, 0x878580, 0x3AA99F, 0x879A39, 0xD0A215, 0xD14D41]),
        light: Seed([0xFFFCF0, 0xF2F0E5, 0xDAD8CE, 0x100F0F, 0x6F6E69, 0x24837B, 0x66800B, 0xAD8301, 0xAF3029]),
    },
    PairedTheme {
        name: "Nord", dark_id: "nord-dark", light_id: "nord-light",
        dark: Seed([0x2E3440, 0x3B4252, 0x4C566A, 0xECEFF4, 0xD8DEE9, 0x88C0D0, 0xA3BE8C, 0xEBCB8B, 0xBF616A]),
        light: Seed([0xECEFF4, 0xE5E9F0, 0xD8DEE9, 0x2E3440, 0x4C566A, 0x5E81AC, 0xA3BE8C, 0xEBCB8B, 0xBF616A]),
    },
];

impl ThemeKind {
    pub const DARK_THEMES: &'static [ThemeKind] = &[
        ThemeKind::Edda,
        ThemeKind::Midnight,
        ThemeKind::Darcula,
        ThemeKind::OneDarkPro,
    ];

    pub const LIGHT_THEMES: &'static [ThemeKind] = &[
        ThemeKind::DesertSage,
        ThemeKind::RoseBlush,
        ThemeKind::NordicSnow,
        ThemeKind::LatteMint,
    ];

    /// Every theme available in one mode, in the order of the selector
    pub fn list(light: bool) -> impl Iterator<Item = ThemeKind> {
        let single = if light { Self::LIGHT_THEMES } else { Self::DARK_THEMES };
        let paired = (0..PAIRED_THEMES.len()).map(move |index| Self::Paired { index, light });
        single.iter().copied().chain(paired)
    }

    pub fn is_light(self) -> bool {
        match self {
            Self::Paired { light, .. } => light,
            _ => Self::LIGHT_THEMES.contains(&self),
        }
    }

    /// The same theme in the other mode, or that mode's first theme when this one has a single version
    pub fn with_mode(self, light: bool) -> Self {
        match self {
            Self::Paired { index, .. } => Self::Paired { index, light },
            _ if self.is_light() == light => self,
            _ if light => Self::LIGHT_THEMES[0],
            _ => Self::DARK_THEMES[0],
        }
    }

    pub fn from_id(id: &str) -> Self {
        let id = id.trim().to_ascii_lowercase();
        if let Some(kind) = [false, true]
            .into_iter()
            .flat_map(Self::list)
            .find(|k| k.id() == id)
        {
            return kind;
        }
        match id.as_str() {
            "midnight" => Self::Midnight,
            "darcula" => Self::Darcula,
            "onedark" | "onedarkpro" => Self::OneDarkPro,
            "desert" | "desertsage" => Self::DesertSage,
            "rose" | "roseblush" => Self::RoseBlush,
            "nordic" | "nordicsnow" => Self::NordicSnow,
            "mint" | "lattemint" => Self::LatteMint,
            _ => Self::Edda,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Midnight => "midnight",
            Self::Darcula => "darcula",
            Self::OneDarkPro => "onedark",
            Self::Edda => "edda",
            Self::DesertSage => "desert",
            Self::RoseBlush => "rose",
            Self::NordicSnow => "nordic",
            Self::LatteMint => "mint",
            Self::Paired { index, light: false } => PAIRED_THEMES[index].dark_id,
            Self::Paired { index, light: true } => PAIRED_THEMES[index].light_id,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Midnight => "Midnight",
            Self::Darcula => "Darcula",
            Self::OneDarkPro => "One Dark Pro",
            Self::Edda => "Edda",
            Self::DesertSage => "Desert Sage",
            Self::RoseBlush => "Rose Blush",
            Self::NordicSnow => "Nordic Snow",
            Self::LatteMint => "Latte Mint",
            Self::Paired { index, .. } => PAIRED_THEMES[index].name,
        }
    }

    pub fn swatches(self) -> [Color32; 4] {
        match self {
            Self::Midnight => [
                Color32::from_rgb(0x02, 0x01, 0x0A),
                Color32::from_rgb(0x04, 0x05, 0x2E),
                Color32::from_rgb(0x14, 0x01, 0x52),
                Color32::from_rgb(0x22, 0x00, 0x7C),
            ],
            Self::Darcula => [
                Color32::from_rgb(0x2B, 0x2B, 0x2B),
                Color32::from_rgb(0x3C, 0x3F, 0x41),
                Color32::from_rgb(0x4A, 0x88, 0xC7),
                Color32::from_rgb(0xCC, 0x78, 0x32),
            ],
            Self::OneDarkPro => [
                Color32::from_rgb(0x21, 0x25, 0x2B),
                Color32::from_rgb(0x28, 0x2C, 0x34),
                Color32::from_rgb(0x61, 0xAF, 0xEF),
                Color32::from_rgb(0xC6, 0x78, 0xDD),
            ],
            Self::Edda => [
                Color32::from_rgb(15, 10, 25),
                Color32::from_rgb(44, 30, 74),
                Color32::from_rgb(112, 66, 200),
                Color32::from_rgb(111, 220, 181),
            ],
            Self::DesertSage => [
                Color32::from_rgb(0xCB, 0x99, 0x7E),
                Color32::from_rgb(0xDD, 0xBE, 0xA9),
                Color32::from_rgb(0xFF, 0xE8, 0xD6),
                Color32::from_rgb(0x6B, 0x70, 0x5C),
            ],
            Self::RoseBlush => [
                Color32::from_rgb(0xE4, 0xB1, 0xAB),
                Color32::from_rgb(0xFB, 0xC3, 0xBC),
                Color32::from_rgb(0xFD, 0xE1, 0xDE),
                Color32::from_rgb(0xFF, 0xFF, 0xFF),
            ],
            Self::NordicSnow => [
                Color32::from_rgb(0xF4, 0xF6, 0xFA),
                Color32::from_rgb(0xDB, 0xEA, 0xFE),
                Color32::from_rgb(0x25, 0x63, 0xEB),
                Color32::from_rgb(0x0F, 0x17, 0x2A),
            ],
            Self::LatteMint => [
                Color32::from_rgb(0xF5, 0xF7, 0xF4),
                Color32::from_rgb(0xCC, 0xFB, 0xF1),
                Color32::from_rgb(0x0D, 0x94, 0x88),
                Color32::from_rgb(0x18, 0x29, 0x20),
            ],
            Self::Paired { .. } => {
                let c = self.seed().colors();
                [c[0], c[1], c[5], c[3]]
            }
        }
    }

    fn seed(self) -> &'static Seed {
        match self {
            Self::Paired { index, light: true } => &PAIRED_THEMES[index].light,
            Self::Paired { index, light: false } => &PAIRED_THEMES[index].dark,
            _ => unreachable!("only paired themes have a seed"),
        }
    }

    pub fn palette(self) -> ThemePalette {
        match self {
            Self::Paired { light, .. } => self.seed().palette(light),

            // 1. Midnight Indigo (Coolors: 02010a-04052e-140152-22007c)
            Self::Midnight => ThemePalette {
                is_light: false,
                bg_canvas: Color32::from_rgb(4, 5, 46),        // #04052E
                bg_sidebar: Color32::from_rgb(2, 1, 10),       // #02010A
                bg_card: Color32::from_rgb(12, 8, 58),         // between #04052E and #140152
                bg_input: Color32::from_rgb(5, 4, 28),
                bg_hover: Color32::from_rgb(20, 1, 82),        // #140152
                bg_selected: Color32::from_rgb(26, 10, 96),
                border_subtle: Color32::from_rgb(44, 28, 128),
                text_primary: Color32::from_rgb(238, 240, 255),
                text_muted: Color32::from_rgb(154, 158, 204),
                selected_text: Color32::WHITE,
                accent: Color32::from_rgb(66, 42, 204),        // vivid indigo from #22007C
                accent_soft: Color32::from_rgb(34, 0, 124),    // #22007C
                accent_bright: Color32::from_rgb(129, 140, 248),
                accent_title: Color32::from_rgb(138, 180, 255),
                no_click_fill: Color32::from_rgb(18, 92, 108),
                no_click_border: Color32::from_rgb(86, 204, 242),
                key_bound_fill: Color32::from_rgb(24, 10, 92),
                live_buff_bg: Color32::from_rgb(12, 46, 36),
                live_debuff_bg: Color32::from_rgb(76, 16, 26),
                warn_bg: Color32::from_rgb(62, 44, 10),
                warn_fg: Color32::from_rgb(250, 196, 62),
                banner_err_bg: Color32::from_rgb(72, 20, 32),
                banner_err_fg: Color32::from_rgb(255, 166, 178),
                atk_label: Color32::from_rgb(248, 132, 124),
                def_label: Color32::from_rgb(125, 188, 255),
            },

            // 2. JetBrains Darcula
            Self::Darcula => ThemePalette {
                is_light: false,
                bg_canvas: Color32::from_rgb(43, 43, 43),      // #2B2B2B
                bg_sidebar: Color32::from_rgb(35, 37, 39),     // #232527
                bg_card: Color32::from_rgb(51, 53, 56),        // #333538
                bg_input: Color32::from_rgb(38, 40, 42),
                bg_hover: Color32::from_rgb(66, 70, 74),
                bg_selected: Color32::from_rgb(54, 72, 96),
                border_subtle: Color32::from_rgb(76, 80, 84),
                text_primary: Color32::from_rgb(218, 224, 232),
                text_muted: Color32::from_rgb(142, 148, 156),
                selected_text: Color32::WHITE,
                accent: Color32::from_rgb(74, 136, 199),       // #4A88C7
                accent_soft: Color32::from_rgb(54, 88, 128),   // #365880
                accent_bright: Color32::from_rgb(104, 151, 187),
                accent_title: Color32::from_rgb(222, 140, 68), // Darcula warm orange
                no_click_fill: Color32::from_rgb(76, 108, 66),
                no_click_border: Color32::from_rgb(138, 188, 118),
                key_bound_fill: Color32::from_rgb(52, 68, 88),
                live_buff_bg: Color32::from_rgb(34, 58, 40),
                live_debuff_bg: Color32::from_rgb(78, 32, 34),
                warn_bg: Color32::from_rgb(72, 54, 22),
                warn_fg: Color32::from_rgb(245, 192, 74),
                banner_err_bg: Color32::from_rgb(78, 30, 34),
                banner_err_fg: Color32::from_rgb(255, 168, 174),
                atk_label: Color32::from_rgb(238, 130, 118),
                def_label: Color32::from_rgb(122, 182, 240),
            },

            // 3. One Dark Pro
            Self::OneDarkPro => ThemePalette {
                is_light: false,
                bg_canvas: Color32::from_rgb(40, 44, 52),      // #282C34
                bg_sidebar: Color32::from_rgb(33, 37, 43),     // #21252B
                bg_card: Color32::from_rgb(47, 52, 63),        // #2F343F
                bg_input: Color32::from_rgb(30, 34, 40),
                bg_hover: Color32::from_rgb(58, 64, 77),
                bg_selected: Color32::from_rgb(50, 62, 84),
                border_subtle: Color32::from_rgb(66, 73, 88),
                text_primary: Color32::from_rgb(220, 224, 232),
                text_muted: Color32::from_rgb(142, 149, 164),
                selected_text: Color32::WHITE,
                accent: Color32::from_rgb(76, 134, 232),       // One Dark blue
                accent_soft: Color32::from_rgb(50, 68, 102),
                accent_bright: Color32::from_rgb(97, 175, 239),// #61AFEF
                accent_title: Color32::from_rgb(198, 120, 221),// #C678DD purple
                no_click_fill: Color32::from_rgb(48, 96, 78),
                no_click_border: Color32::from_rgb(152, 195, 121), // #98C379 green
                key_bound_fill: Color32::from_rgb(44, 56, 78),
                live_buff_bg: Color32::from_rgb(30, 60, 44),
                live_debuff_bg: Color32::from_rgb(78, 30, 38),
                warn_bg: Color32::from_rgb(68, 54, 22),
                warn_fg: Color32::from_rgb(229, 192, 123),     // #E5C07B
                banner_err_bg: Color32::from_rgb(78, 28, 36),
                banner_err_fg: Color32::from_rgb(255, 162, 170),
                atk_label: Color32::from_rgb(224, 108, 117),   // #E06C75
                def_label: Color32::from_rgb(97, 175, 239),    // #61AFEF
            },

            // 4. Edda (Original dark violet + mint)
            Self::Edda => ThemePalette {
                is_light: false,
                bg_canvas: Color32::from_rgb(15, 10, 25),
                bg_sidebar: Color32::from_rgb(20, 14, 34),
                bg_card: Color32::from_rgb(26, 18, 40),
                bg_input: Color32::from_rgb(17, 11, 29),
                bg_hover: Color32::from_rgb(42, 30, 66),
                bg_selected: Color32::from_rgb(38, 27, 62),
                border_subtle: Color32::from_rgb(52, 38, 78),
                text_primary: Color32::from_rgb(243, 239, 251),
                text_muted: Color32::from_rgb(165, 157, 189),
                selected_text: Color32::WHITE,
                accent: Color32::from_rgb(112, 66, 200),
                accent_soft: Color32::from_rgb(44, 30, 74),
                accent_bright: Color32::from_rgb(152, 108, 240),
                accent_title: Color32::from_rgb(111, 220, 181),
                no_click_fill: Color32::from_rgb(30, 94, 82),
                no_click_border: Color32::from_rgb(111, 220, 181),
                key_bound_fill: Color32::from_rgb(38, 27, 62),
                live_buff_bg: Color32::from_rgb(16, 44, 28),
                live_debuff_bg: Color32::from_rgb(76, 16, 22),
                warn_bg: Color32::from_rgb(64, 46, 12),
                warn_fg: Color32::from_rgb(245, 178, 48),
                banner_err_bg: Color32::from_rgb(72, 22, 32),
                banner_err_fg: Color32::from_rgb(255, 160, 170),
                atk_label: Color32::from_rgb(245, 130, 120),
                def_label: Color32::from_rgb(120, 180, 250),
            },

            // 5. Desert Sage (Light — Coolors: cb997e-ddbea9-ffe8d6-b7b7a4-a5a58d-6b705c)
            Self::DesertSage => ThemePalette {
                is_light: true,
                bg_canvas: Color32::from_rgb(0xFF, 0xE8, 0xD6), // #FFE8D6
                bg_sidebar: Color32::from_rgb(0xF0, 0xD5, 0xC0),
                bg_card: Color32::from_rgb(0xFF, 0xF7, 0xF0),
                bg_input: Color32::from_rgb(0xF6, 0xE4, 0xD4),
                bg_hover: Color32::from_rgb(0xE8, 0xCC, 0xB8),
                bg_selected: Color32::from_rgb(0xDD, 0xBE, 0xA9), // #DDBEA9
                border_subtle: Color32::from_rgb(0xB7, 0xB7, 0xA4), // #B7B7A4
                text_primary: Color32::from_rgb(44, 46, 36),
                text_muted: Color32::from_rgb(0x6B, 0x70, 0x5C), // #6B705C
                selected_text: Color32::from_rgb(36, 38, 28),
                accent: Color32::from_rgb(0x6B, 0x70, 0x5C),     // #6B705C sage
                accent_soft: Color32::from_rgb(0xE5, 0xD0, 0xBE),
                accent_bright: Color32::from_rgb(0xB8, 0x7A, 0x5A),
                accent_title: Color32::from_rgb(142, 82, 54),    // rich terracotta
                no_click_fill: Color32::from_rgb(172, 108, 76),  // warm #CB997E darkened for white text
                no_click_border: Color32::from_rgb(138, 82, 54),
                key_bound_fill: Color32::from_rgb(232, 218, 204),
                live_buff_bg: Color32::from_rgb(218, 245, 224),
                live_debuff_bg: Color32::from_rgb(252, 218, 218),
                warn_bg: Color32::from_rgb(254, 240, 198),
                warn_fg: Color32::from_rgb(160, 88, 8),
                banner_err_bg: Color32::from_rgb(252, 224, 224),
                banner_err_fg: Color32::from_rgb(168, 28, 38),
                atk_label: Color32::from_rgb(185, 58, 46),
                def_label: Color32::from_rgb(38, 104, 176),
            },

            // 6. Rose Blush (Light — Coolors: e4b1ab-fbc3bc-fde1de-fef0ef-ffffff)
            Self::RoseBlush => ThemePalette {
                is_light: true,
                bg_canvas: Color32::from_rgb(0xFE, 0xF0, 0xEF), // #FEF0EF
                bg_sidebar: Color32::from_rgb(0xFD, 0xE1, 0xDE), // #FDE1DE
                bg_card: Color32::from_rgb(0xFF, 0xFF, 0xFF),   // #FFFFFF
                bg_input: Color32::from_rgb(0xFD, 0xF4, 0xF3),
                bg_hover: Color32::from_rgb(0xFB, 0xC3, 0xBC),  // #FBC3BC
                bg_selected: Color32::from_rgb(0xF7, 0xCE, 0xC8),
                border_subtle: Color32::from_rgb(0xE4, 0xB1, 0xAB), // #E4B1AB
                text_primary: Color32::from_rgb(58, 34, 34),
                text_muted: Color32::from_rgb(130, 88, 86),
                selected_text: Color32::from_rgb(52, 26, 26),
                accent: Color32::from_rgb(184, 92, 84),         // deep dusty rose for white text
                accent_soft: Color32::from_rgb(0xFB, 0xC3, 0xBC),
                accent_bright: Color32::from_rgb(208, 108, 100),
                accent_title: Color32::from_rgb(158, 68, 62),
                no_click_fill: Color32::from_rgb(108, 92, 134), // soft plum contrast
                no_click_border: Color32::from_rgb(84, 68, 110),
                key_bound_fill: Color32::from_rgb(252, 224, 220),
                live_buff_bg: Color32::from_rgb(218, 246, 226),
                live_debuff_bg: Color32::from_rgb(254, 214, 218),
                warn_bg: Color32::from_rgb(254, 242, 198),
                warn_fg: Color32::from_rgb(164, 92, 10),
                banner_err_bg: Color32::from_rgb(254, 220, 224),
                banner_err_fg: Color32::from_rgb(168, 26, 40),
                atk_label: Color32::from_rgb(190, 52, 60),
                def_label: Color32::from_rgb(42, 106, 184),
            },

            // 7. Nordic Snow (Light — crisp slate & royal blue)
            Self::NordicSnow => ThemePalette {
                is_light: true,
                bg_canvas: Color32::from_rgb(244, 246, 250),
                bg_sidebar: Color32::from_rgb(233, 239, 247),
                bg_card: Color32::from_rgb(255, 255, 255),
                bg_input: Color32::from_rgb(241, 245, 249),
                bg_hover: Color32::from_rgb(224, 234, 248),
                bg_selected: Color32::from_rgb(215, 230, 252),
                border_subtle: Color32::from_rgb(203, 213, 225),
                text_primary: Color32::from_rgb(15, 23, 42),
                text_muted: Color32::from_rgb(96, 112, 134),
                selected_text: Color32::from_rgb(15, 23, 42),
                accent: Color32::from_rgb(37, 99, 235),
                accent_soft: Color32::from_rgb(219, 234, 254),
                accent_bright: Color32::from_rgb(59, 130, 246),
                accent_title: Color32::from_rgb(29, 78, 216),
                no_click_fill: Color32::from_rgb(15, 118, 110),
                no_click_border: Color32::from_rgb(13, 148, 136),
                key_bound_fill: Color32::from_rgb(224, 236, 255),
                live_buff_bg: Color32::from_rgb(220, 252, 231),
                live_debuff_bg: Color32::from_rgb(254, 226, 226),
                warn_bg: Color32::from_rgb(254, 243, 199),
                warn_fg: Color32::from_rgb(180, 83, 9),
                banner_err_bg: Color32::from_rgb(254, 226, 226),
                banner_err_fg: Color32::from_rgb(185, 28, 28),
                atk_label: Color32::from_rgb(204, 48, 48),
                def_label: Color32::from_rgb(29, 78, 216),
            },

            // 8. Latte Mint (Light — soft paper & emerald/teal)
            Self::LatteMint => ThemePalette {
                is_light: true,
                bg_canvas: Color32::from_rgb(244, 247, 244),
                bg_sidebar: Color32::from_rgb(230, 239, 233),
                bg_card: Color32::from_rgb(255, 255, 255),
                bg_input: Color32::from_rgb(240, 246, 242),
                bg_hover: Color32::from_rgb(214, 236, 225),
                bg_selected: Color32::from_rgb(204, 238, 226),
                border_subtle: Color32::from_rgb(192, 212, 200),
                text_primary: Color32::from_rgb(22, 40, 32),
                text_muted: Color32::from_rgb(82, 112, 98),
                selected_text: Color32::from_rgb(18, 36, 28),
                accent: Color32::from_rgb(13, 148, 136),
                accent_soft: Color32::from_rgb(204, 251, 241),
                accent_bright: Color32::from_rgb(20, 184, 166),
                accent_title: Color32::from_rgb(15, 118, 110),
                no_click_fill: Color32::from_rgb(79, 70, 229),
                no_click_border: Color32::from_rgb(99, 102, 241),
                key_bound_fill: Color32::from_rgb(212, 242, 234),
                live_buff_bg: Color32::from_rgb(216, 248, 224),
                live_debuff_bg: Color32::from_rgb(254, 226, 226),
                warn_bg: Color32::from_rgb(254, 243, 199),
                warn_fg: Color32::from_rgb(180, 83, 9),
                banner_err_bg: Color32::from_rgb(254, 226, 226),
                banner_err_fg: Color32::from_rgb(185, 28, 28),
                atk_label: Color32::from_rgb(198, 52, 48),
                def_label: Color32::from_rgb(28, 100, 180),
            },
        }
    }
}

fn contrast(a: Color32, b: Color32) -> f32 {
    let lum = |c: Color32| {
        let c = egui::Rgba::from(c);
        0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b() + 0.05
    };
    let (a, b) = (lum(a), lum(b));
    a.max(b) / a.min(b)
}

/// Moves `color` toward `toward` only as far as needed to be readable against every one of `others`
fn readable(color: Color32, toward: Color32, others: &[Color32]) -> Color32 {
    (0..=20)
        .map(|step| color.lerp_to_gamma(toward, step as f32 / 20.0))
        .find(|c| others.iter().all(|o| contrast(*c, *o) >= 4.5))
        .unwrap_or(toward)
}

impl Seed {
    fn colors(&self) -> [Color32; 9] {
        self.0.map(|c| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8))
    }

    fn palette(&self, is_light: bool) -> ThemePalette {
        let [canvas, card, border, text, muted, accent, on, warn, err] = self.colors();
        let ink = if is_light { Color32::BLACK } else { Color32::WHITE };
        let mix = |a: Color32, b: Color32, t: f32| a.lerp_to_gamma(b, t);

        let bg_sidebar = if is_light { mix(canvas, text, 0.06) } else { mix(canvas, Color32::BLACK, 0.2) };
        let bg_input = if is_light { canvas } else { mix(canvas, Color32::BLACK, 0.15) };
        let bg_hover = mix(card, text, 0.10);
        let bg_selected = mix(card, accent, 0.22);
        let accent_soft = mix(card, accent, 0.28);
        let key_bound_fill = mix(card, accent, 0.16);
        let live_buff_bg = mix(canvas, on, 0.22);
        let live_debuff_bg = mix(canvas, err, 0.25);
        let warn_bg = mix(canvas, warn, 0.20);
        let banner_err_bg = mix(canvas, err, 0.22);

        let surfaces = [canvas, bg_sidebar, card, bg_input];
        let text_primary = readable(
            text,
            ink,
            &[
                canvas, bg_sidebar, card, bg_input, bg_hover, bg_selected, accent_soft,
                key_bound_fill, live_buff_bg, live_debuff_bg,
            ],
        );
        // These two are filled behind white text
        let accent_fill = readable(accent, Color32::BLACK, &[Color32::WHITE]);
        let distance = |c: Color32| -> i32 {
            (0..3).map(|i| (c[i] as i32 - accent_fill[i] as i32).pow(2)).sum()
        };
        // The "no click" key must not be mistaken for the accent one, so take the most different color
        let (no_click_fill, no_click_border) = [on, warn]
            .map(|c| (readable(c, Color32::BLACK, &[Color32::WHITE]), c))
            .into_iter()
            .max_by_key(|(fill, _)| distance(*fill))
            .unwrap();
        let def = if is_light { Color32::from_rgb(38, 104, 176) } else { Color32::from_rgb(120, 180, 250) };

        ThemePalette {
            is_light,
            bg_canvas: canvas,
            bg_sidebar,
            bg_card: card,
            bg_input,
            bg_hover,
            bg_selected,
            border_subtle: border,
            text_primary,
            text_muted: readable(muted, ink, &surfaces),
            selected_text: if is_light { text_primary } else { Color32::WHITE },
            accent: accent_fill,
            accent_soft,
            accent_bright: accent,
            accent_title: readable(accent, ink, &[canvas, bg_sidebar, card, bg_input, bg_selected]),
            no_click_fill,
            no_click_border,
            key_bound_fill,
            live_buff_bg,
            live_debuff_bg,
            warn_bg,
            warn_fg: readable(warn, ink, &[canvas, card, warn_bg]),
            banner_err_bg,
            banner_err_fg: readable(err, ink, &[banner_err_bg]),
            atk_label: readable(err, ink, &surfaces),
            def_label: readable(def, ink, &surfaces),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_light: bool,
    pub bg_canvas: Color32,
    pub bg_sidebar: Color32,
    pub bg_card: Color32,
    pub bg_input: Color32,
    pub bg_hover: Color32,
    pub bg_selected: Color32,
    pub border_subtle: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub selected_text: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_bright: Color32,
    pub accent_title: Color32,
    pub no_click_fill: Color32,
    pub no_click_border: Color32,
    pub key_bound_fill: Color32,
    pub live_buff_bg: Color32,
    pub live_debuff_bg: Color32,
    pub warn_bg: Color32,
    pub warn_fg: Color32,
    pub banner_err_bg: Color32,
    pub banner_err_fg: Color32,
    pub atk_label: Color32,
    pub def_label: Color32,
}

// Semantic status colors (consistent across all themes)
pub const COLOR_ON: Color32 = Color32::from_rgb(30, 168, 88);
pub const COLOR_OFF: Color32 = Color32::from_rgb(198, 52, 66);
pub const COLOR_HP: Color32 = Color32::from_rgb(214, 48, 78);
pub const COLOR_SP: Color32 = Color32::from_rgb(52, 128, 236);
pub const COLOR_LIVE_BUFF: Color32 = Color32::from_rgb(34, 197, 94);

pub fn apply_theme(ctx: &egui::Context, kind: ThemeKind) -> ThemePalette {
    let p = kind.palette();
    let mut visuals = if p.is_light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.window_fill = p.bg_canvas;
    visuals.panel_fill = p.bg_canvas;
    visuals.faint_bg_color = p.bg_card;
    visuals.extreme_bg_color = p.bg_input;
    visuals.override_text_color = Some(p.text_primary);
    visuals.widgets.noninteractive.bg_fill = p.bg_card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.bg_fill = p.bg_input;
    visuals.widgets.inactive.weak_bg_fill = p.bg_input;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.bg_fill = p.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = p.bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_bright);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.open.bg_fill = p.bg_hover;
    visuals.widgets.open.weak_bg_fill = p.bg_hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.bg_fill = p.accent;
    visuals.widgets.active.weak_bg_fill = p.accent;
    // egui paints every `.strong()` text without an explicit color with `active.fg_stroke`,
    // so it has to be readable on the theme's normal backgrounds, not only on a pressed button.
    if p.is_light {
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        visuals.selection.bg_fill = p.bg_selected;
        visuals.selection.stroke = Stroke::new(1.0_f32, p.accent_title);
    } else {
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.selection.bg_fill = p.accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    }
    visuals.window_corner_radius = CornerRadius::same(8);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(7.0, 6.0);
    style.spacing.button_padding = Vec2::new(8.0, 4.0);
    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::new(15.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::new(12.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::new(11.0, FontFamily::Proportional),
    );
    ctx.set_style(style);
    p
}

/// Switches between Windows' native `Segoe UI` font (zero binary size bloat!) and egui's built-in font.
/// Also appends `Segoe UI Symbol` as a fallback so arrows/punctuation never render as missing-glyph squares.
pub fn apply_font(ctx: &egui::Context, use_system_font: bool) {
    let mut defs = FontDefinitions::default();
    if use_system_font {
        let candidates = [
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\SegUIVar.ttf",
        ];
        for path in candidates {
            if let Ok(bytes) = std::fs::read(path) {
                defs.font_data
                    .insert("segoe_ui".to_owned(), Arc::new(FontData::from_owned(bytes)));
                if let Some(family) = defs.families.get_mut(&FontFamily::Proportional) {
                    family.insert(0, "segoe_ui".to_owned());
                }
                break;
            }
        }
    }
    if let Ok(sym_bytes) = std::fs::read(r"C:\Windows\Fonts\seguisym.ttf") {
        defs.font_data.insert(
            "segoe_sym".to_owned(),
            Arc::new(FontData::from_owned(sym_bytes)),
        );
        if let Some(family) = defs.families.get_mut(&FontFamily::Proportional) {
            family.push("segoe_sym".to_owned());
        }
    }
    ctx.set_fonts(defs);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_themes_keep_text_readable() {
        for kind in [
            ThemeKind::DesertSage,
            ThemeKind::RoseBlush,
            ThemeKind::NordicSnow,
            ThemeKind::LatteMint,
        ] {
            let ctx = egui::Context::default();
            let p = apply_theme(&ctx, kind);
            assert!(p.is_light);
            let visuals = ctx.style().visuals.clone();
            for bg in [p.bg_canvas, p.bg_card, p.bg_input, p.bg_selected, visuals.selection.bg_fill] {
                assert!(contrast(visuals.strong_text_color(), bg) >= 4.5);
                assert!(contrast(visuals.text_color(), bg) >= 4.5);
            }
        }
    }

    #[test]
    fn paired_themes_keep_every_text_readable() {
        for kind in [false, true].into_iter().flat_map(ThemeKind::list) {
            if !matches!(kind, ThemeKind::Paired { .. }) {
                continue;
            }
            let ctx = egui::Context::default();
            let p = apply_theme(&ctx, kind);
            let strong = ctx.style().visuals.strong_text_color();
            let selection = ctx.style().visuals.selection.bg_fill;
            let surfaces = [p.bg_canvas, p.bg_sidebar, p.bg_card, p.bg_input];
            let mut pairs = vec![
                (p.text_primary, p.bg_hover),
                (p.text_primary, p.bg_selected),
                (p.text_primary, p.accent_soft),
                (p.text_primary, p.key_bound_fill),
                (p.text_primary, p.live_buff_bg),
                (p.text_primary, p.live_debuff_bg),
                (p.selected_text, p.bg_selected),
                (p.accent_title, p.bg_selected),
                (p.warn_fg, p.warn_bg),
                (p.banner_err_fg, p.banner_err_bg),
                (Color32::WHITE, p.accent),
                (Color32::WHITE, p.no_click_fill),
                (strong, selection),
                (ctx.style().visuals.selection.stroke.color, selection),
            ];
            for bg in surfaces {
                for fg in [p.text_primary, p.text_muted, p.accent_title, p.atk_label, p.def_label, strong] {
                    pairs.push((fg, bg));
                }
            }
            for (fg, bg) in pairs {
                let c = contrast(fg, bg);
                assert!(c >= 4.5, "{}: {fg:?} em {bg:?} = {c:.2}", kind.id());
            }
        }
    }

    #[test]
    fn mode_switch_keeps_the_theme_and_ids_are_unique() {
        let all: Vec<_> = [false, true].into_iter().flat_map(ThemeKind::list).collect();
        let ids: std::collections::HashSet<_> = all.iter().map(|k| k.id()).collect();
        assert_eq!((all.len(), ids.len()), (28, 28));
        for kind in all {
            assert_eq!(ThemeKind::from_id(kind.id()), kind);
            assert_eq!(kind.palette().is_light, kind.is_light());
            assert_eq!(kind.with_mode(kind.is_light()), kind);
            let other = kind.with_mode(!kind.is_light());
            assert_ne!(other.is_light(), kind.is_light());
            if matches!(kind, ThemeKind::Paired { .. }) {
                assert_eq!(other.with_mode(kind.is_light()), kind);
                assert_eq!(other.display_name(), kind.display_name());
            }
        }
    }
}
