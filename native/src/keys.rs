use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Represents a WPF `System.Windows.Input.Key` integer code for 1:1 compatibility
/// with existing C# EscobarTools `Profile/*.json` files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct WpfKey(pub u32);

impl WpfKey {
    pub const NONE: WpfKey = WpfKey(0);

    pub fn is_none(self) -> bool {
        self.0 == 0
    }

    pub fn is_valid(self) -> bool {
        // Matches FormUtils.IsValidKey: k != None(0), Back(2), Escape(13)
        self.0 != 0 && self.0 != 2 && self.0 != 13
    }

    /// Converts WPF Key integer -> Win32 Virtual-Key code (`VK_*`).
    pub fn to_vk(self) -> u16 {
        match self.0 {
            0 => 0,
            1 => 0x03,   // Cancel
            2 => 0x08,   // Back
            3 => 0x09,   // Tab
            5 => 0x0C,   // Clear
            6 => 0x0D,   // Return / Enter
            7 => 0x13,   // Pause
            8 => 0x14,   // CapsLock
            13 => 0x1B,  // Escape
            18 => 0x20,  // Space
            19 => 0x21,  // PageUp / Prior
            20 => 0x22,  // PageDown / Next
            21 => 0x23,  // End
            22 => 0x24,  // Home
            23 => 0x25,  // Left
            24 => 0x26,  // Up
            25 => 0x27,  // Right
            26 => 0x28,  // Down
            30 => 0x2C,  // PrintScreen / Snapshot
            31 => 0x2D,  // Insert
            32 => 0x2E,  // Delete
            34..=43 => (0x30 + (self.0 - 34)) as u16, // D0..D9
            44..=69 => (0x41 + (self.0 - 44)) as u16, // A..Z
            70 => 0x5B,  // LWin
            71 => 0x5C,  // RWin
            72 => 0x5D,  // Apps
            74..=83 => (0x60 + (self.0 - 74)) as u16, // NumPad0..NumPad9
            84 => 0x6A,  // Multiply
            85 => 0x6B,  // Add
            86 => 0x6C,  // Separator
            87 => 0x6D,  // Subtract
            88 => 0x6E,  // Decimal
            89 => 0x6F,  // Divide
            90..=113 => (0x70 + (self.0 - 90)) as u16, // F1..F24
            114 => 0x90, // NumLock
            115 => 0x91, // Scroll
            116 => 0xA0, // LeftShift
            117 => 0xA1, // RightShift
            118 => 0xA2, // LeftCtrl
            119 => 0xA3, // RightCtrl
            120 => 0xA4, // LeftAlt
            121 => 0xA5, // RightAlt
            140 => 0xBA, // Oem1 / OemSemicolon
            141 => 0xBB, // OemPlus
            142 => 0xBC, // OemComma
            143 => 0xBD, // OemMinus
            144 => 0xBE, // OemPeriod
            145 => 0xBF, // Oem2 / OemQuestion
            146 => 0xC0, // Oem3 / OemTilde
            147 => 0xC1, // AbntC1
            148 => 0xC2, // AbntC2
            149 => 0xDB, // Oem4 / OemOpenBrackets
            150 => 0xDC, // Oem5 / OemPipe
            151 => 0xDD, // Oem6 / OemCloseBrackets
            152 => 0xDE, // Oem7 / OemQuotes
            153 => 0xDF, // Oem8
            154 => 0xE2, // Oem102 / OemBackslash
            _ => 0,
        }
    }

    /// Converts Win32 Virtual-Key code -> WPF Key integer.
    pub fn from_vk(vk: u16) -> WpfKey {
        match vk {
            0x08 => WpfKey(2),
            0x09 => WpfKey(3),
            0x0C => WpfKey(5),
            0x0D => WpfKey(6),
            0x13 => WpfKey(7),
            0x14 => WpfKey(8),
            0x1B => WpfKey(13),
            0x20 => WpfKey(18),
            0x21 => WpfKey(19),
            0x22 => WpfKey(20),
            0x23 => WpfKey(21),
            0x24 => WpfKey(22),
            0x25 => WpfKey(23),
            0x26 => WpfKey(24),
            0x27 => WpfKey(25),
            0x28 => WpfKey(26),
            0x2C => WpfKey(30),
            0x2D => WpfKey(31),
            0x2E => WpfKey(32),
            0x30..=0x39 => WpfKey(34 + (vk - 0x30) as u32),
            0x41..=0x5A => WpfKey(44 + (vk - 0x41) as u32),
            0x5B => WpfKey(70),
            0x5C => WpfKey(71),
            0x5D => WpfKey(72),
            0x60..=0x69 => WpfKey(74 + (vk - 0x60) as u32),
            0x6A => WpfKey(84),
            0x6B => WpfKey(85),
            0x6C => WpfKey(86),
            0x6D => WpfKey(87),
            0x6E => WpfKey(88),
            0x6F => WpfKey(89),
            0x70..=0x87 => WpfKey(90 + (vk - 0x70) as u32),
            0x90 => WpfKey(114),
            0x91 => WpfKey(115),
            0x10 | 0xA0 => WpfKey(116),
            0xA1 => WpfKey(117),
            0x11 | 0xA2 => WpfKey(118),
            0xA3 => WpfKey(119),
            0x12 | 0xA4 => WpfKey(120),
            0xA5 => WpfKey(121),
            0xBA => WpfKey(140),
            0xBB => WpfKey(141),
            0xBC => WpfKey(142),
            0xBD => WpfKey(143),
            0xBE => WpfKey(144),
            0xBF => WpfKey(145),
            0xC0 => WpfKey(146),
            0xC1 => WpfKey(147),
            0xC2 => WpfKey(148),
            0xDB => WpfKey(149),
            0xDC => WpfKey(150),
            0xDD => WpfKey(151),
            0xDE => WpfKey(152),
            0xDF => WpfKey(153),
            0xE2 => WpfKey(154),
            _ => WpfKey::NONE,
        }
    }

    /// Parses a WinForms / WPF key name string (e.g. `"End"`, `"F1"`, `"NumPad1"`, `"D1"`, `"Oemplus"`).
    pub fn from_name(name: &str) -> WpfKey {
        let s = name.trim();
        if s.is_empty() || s.eq_ignore_ascii_case("none") {
            return WpfKey::NONE;
        }
        if let Ok(num) = s.parse::<u32>() {
            return WpfKey(num);
        }
        // Single digit "0".."9"
        if s.len() == 1 {
            let b = s.as_bytes()[0];
            if b.is_ascii_digit() {
                return WpfKey(34 + (b - b'0') as u32);
            }
            if b.is_ascii_alphabetic() {
                let u = b.to_ascii_uppercase();
                return WpfKey(44 + (u - b'A') as u32);
            }
        }
        // "D0".."D9"
        if s.len() == 2 && (s.starts_with('D') || s.starts_with('d')) {
            let b = s.as_bytes()[1];
            if b.is_ascii_digit() {
                return WpfKey(34 + (b - b'0') as u32);
            }
        }
        // "F1".."F24"
        if (s.starts_with('F') || s.starts_with('f')) && s.len() >= 2 && s.len() <= 3 {
            if let Ok(n) = s[1..].parse::<u32>() {
                if (1..=24).contains(&n) {
                    return WpfKey(90 + (n - 1));
                }
            }
        }
        // "NumPad0".."NumPad9"
        if s.len() == 7 && s[..6].eq_ignore_ascii_case("numpad") {
            let b = s.as_bytes()[6];
            if b.is_ascii_digit() {
                return WpfKey(74 + (b - b'0') as u32);
            }
        }
        match s.to_ascii_lowercase().as_str() {
            "back" | "backspace" => WpfKey(2),
            "tab" => WpfKey(3),
            "clear" => WpfKey(5),
            "return" | "enter" => WpfKey(6),
            "pause" => WpfKey(7),
            "capital" | "capslock" => WpfKey(8),
            "escape" | "esc" => WpfKey(13),
            "space" => WpfKey(18),
            "pageup" | "prior" => WpfKey(19),
            "pagedown" | "next" => WpfKey(20),
            "end" => WpfKey(21),
            "home" => WpfKey(22),
            "left" => WpfKey(23),
            "up" => WpfKey(24),
            "right" => WpfKey(25),
            "down" => WpfKey(26),
            "snapshot" | "printscreen" => WpfKey(30),
            "insert" => WpfKey(31),
            "delete" => WpfKey(32),
            "lwin" => WpfKey(70),
            "rwin" => WpfKey(71),
            "apps" => WpfKey(72),
            "multiply" => WpfKey(84),
            "add" => WpfKey(85),
            "separator" => WpfKey(86),
            "subtract" => WpfKey(87),
            "decimal" => WpfKey(88),
            "divide" => WpfKey(89),
            "numlock" => WpfKey(114),
            "scroll" => WpfKey(115),
            "leftshift" | "lshiftkey" | "shiftkey" => WpfKey(116),
            "rightshift" | "rshiftkey" => WpfKey(117),
            "leftctrl" | "lcontrolkey" | "controlkey" => WpfKey(118),
            "rightctrl" | "rcontrolkey" => WpfKey(119),
            "leftalt" | "lmenu" | "menu" => WpfKey(120),
            "rightalt" | "rmenu" => WpfKey(121),
            "oem1" | "oemsemicolon" => WpfKey(140),
            "oemplus" => WpfKey(141),
            "oemcomma" => WpfKey(142),
            "oemminus" => WpfKey(143),
            "oemperiod" => WpfKey(144),
            "oem2" | "oemquestion" => WpfKey(145),
            "oem3" | "oemtilde" => WpfKey(146),
            "abntc1" => WpfKey(147),
            "abntc2" => WpfKey(148),
            "oem4" | "oemopenbrackets" => WpfKey(149),
            "oem5" | "oempipe" => WpfKey(150),
            "oem6" | "oemclosebrackets" => WpfKey(151),
            "oem7" | "oemquotes" => WpfKey(152),
            "oem8" => WpfKey(153),
            "oem102" | "oembackslash" => WpfKey(154),
            _ => WpfKey::NONE,
        }
    }

    /// Returns WinForms/C#-compatible key name string (for `toggleStateKey`, tooltips, UI).
    pub fn display_name(self) -> String {
        match self.0 {
            0 => "None".to_string(),
            2 => "Back".to_string(),
            3 => "Tab".to_string(),
            5 => "Clear".to_string(),
            6 => "Return".to_string(),
            7 => "Pause".to_string(),
            8 => "CapsLock".to_string(),
            13 => "Escape".to_string(),
            18 => "Space".to_string(),
            19 => "PageUp".to_string(),
            20 => "PageDown".to_string(),
            21 => "End".to_string(),
            22 => "Home".to_string(),
            23 => "Left".to_string(),
            24 => "Up".to_string(),
            25 => "Right".to_string(),
            26 => "Down".to_string(),
            30 => "PrintScreen".to_string(),
            31 => "Insert".to_string(),
            32 => "Delete".to_string(),
            34..=43 => format!("D{}", self.0 - 34),
            44..=69 => ((b'A' + (self.0 - 44) as u8) as char).to_string(),
            70 => "LWin".to_string(),
            71 => "RWin".to_string(),
            72 => "Apps".to_string(),
            74..=83 => format!("NumPad{}", self.0 - 74),
            84 => "Multiply".to_string(),
            85 => "Add".to_string(),
            86 => "Separator".to_string(),
            87 => "Subtract".to_string(),
            88 => "Decimal".to_string(),
            89 => "Divide".to_string(),
            90..=113 => format!("F{}", self.0 - 89),
            114 => "NumLock".to_string(),
            115 => "Scroll".to_string(),
            116 => "LShift".to_string(),
            117 => "RShift".to_string(),
            118 => "LCtrl".to_string(),
            119 => "RCtrl".to_string(),
            120 => "LAlt".to_string(),
            121 => "RAlt".to_string(),
            140 => "Oem1".to_string(),
            141 => "Oemplus".to_string(),
            142 => "Oemcomma".to_string(),
            143 => "OemMinus".to_string(),
            144 => "OemPeriod".to_string(),
            145 => "Oem2".to_string(),
            146 => "Oemtilde".to_string(),
            147 => "AbntC1".to_string(),
            148 => "AbntC2".to_string(),
            149 => "Oem4".to_string(),
            150 => "Oem5".to_string(),
            151 => "Oem6".to_string(),
            152 => "Oem7".to_string(),
            153 => "Oem8".to_string(),
            154 => "Oem102".to_string(),
            other => format!("K{}", other),
        }
    }

    /// Compact label shown inside narrow keybind boxes.
    pub fn short_label(self) -> String {
        match self.0 {
            0 => "-".to_string(),
            34..=43 => format!("{}", self.0 - 34),
            74..=83 => format!("N{}", self.0 - 74),
            19 => "PgUp".to_string(),
            20 => "PgDn".to_string(),
            31 => "Ins".to_string(),
            32 => "Del".to_string(),
            18 => "Spc".to_string(),
            140 => ";".to_string(),
            141 => "=".to_string(),
            142 => ",".to_string(),
            143 => "-".to_string(),
            144 => ".".to_string(),
            145 => "/".to_string(),
            146 => "'".to_string(),
            149 => "[".to_string(),
            150 => "\\".to_string(),
            151 => "]".to_string(),
            152 => "~".to_string(),
            _ => self.display_name(),
        }
    }
}

impl Serialize for WpfKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(self.0)
    }
}

impl<'de> Deserialize<'de> for WpfKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(deserializer)?;
        match v {
            serde_json::Value::Number(n) => Ok(WpfKey(n.as_u64().unwrap_or(0) as u32)),
            serde_json::Value::String(s) => Ok(WpfKey::from_name(&s)),
            _ => Ok(WpfKey::NONE),
        }
    }
}
