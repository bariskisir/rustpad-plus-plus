pub const CONTROL: &[(char, &str)] = &[
    ('\u{0000}', "NUL"),
    ('\u{0001}', "SOH"),
    ('\u{0002}', "STX"),
    ('\u{0003}', "ETX"),
    ('\u{0004}', "EOT"),
    ('\u{0005}', "ENQ"),
    ('\u{0006}', "ACK"),
    ('\u{0007}', "BEL"),
    ('\u{0008}', "BS"),
    ('\u{000b}', "VT"),
    ('\u{000c}', "FF"),
    ('\u{000e}', "SO"),
    ('\u{000f}', "SI"),
    ('\u{0010}', "DLE"),
    ('\u{0011}', "DC1"),
    ('\u{0012}', "DC2"),
    ('\u{0013}', "DC3"),
    ('\u{0014}', "DC4"),
    ('\u{0015}', "NAK"),
    ('\u{0016}', "SYN"),
    ('\u{0017}', "ETB"),
    ('\u{0018}', "CAN"),
    ('\u{0019}', "EM"),
    ('\u{001a}', "SUB"),
    ('\u{001b}', "ESC"),
    ('\u{001c}', "FS"),
    ('\u{001d}', "GS"),
    ('\u{001e}', "RS"),
    ('\u{001f}', "US"),
    ('\u{007f}', "DEL"),
    ('\u{0080}', "PAD"),
    ('\u{0081}', "HOP"),
    ('\u{0082}', "BPH"),
    ('\u{0083}', "NBH"),
    ('\u{0084}', "IND"),
    ('\u{0085}', "NEL"),
    ('\u{0086}', "SSA"),
    ('\u{0087}', "ESA"),
    ('\u{0088}', "HTS"),
    ('\u{0089}', "HTJ"),
    ('\u{008a}', "VTS"),
    ('\u{008b}', "PLD"),
    ('\u{008c}', "PLU"),
    ('\u{008d}', "RI"),
    ('\u{008e}', "SS2"),
    ('\u{008f}', "SS3"),
    ('\u{0090}', "DCS"),
    ('\u{0091}', "PU1"),
    ('\u{0092}', "PU2"),
    ('\u{0093}', "STS"),
    ('\u{0094}', "CCH"),
    ('\u{0095}', "MW"),
    ('\u{0096}', "SPA"),
    ('\u{0097}', "EPA"),
    ('\u{0098}', "SOS"),
    ('\u{0099}', "SGCI"),
    ('\u{009a}', "SCI"),
    ('\u{009b}', "CSI"),
    ('\u{009c}', "ST"),
    ('\u{009d}', "OSC"),
    ('\u{009e}', "PM"),
    ('\u{009f}', "APC"),
    ('\u{2028}', "LS"),
    ('\u{2029}', "PS"),
];
pub const INVISIBLE: &[(char, &str)] = &[
    ('\u{00a0}', "NBSP"),
    ('\u{00ad}', "SHY"),
    ('\u{061c}', "ALM"),
    ('\u{070f}', "SAM"),
    ('\u{1680}', "OSPM"),
    ('\u{180e}', "MVS"),
    ('\u{2000}', "NQSP"),
    ('\u{2001}', "MQSP"),
    ('\u{2002}', "ENSP"),
    ('\u{2003}', "EMSP"),
    ('\u{2004}', "3/MSP"),
    ('\u{2005}', "4/MSP"),
    ('\u{2006}', "6/MSP"),
    ('\u{2007}', "FSP"),
    ('\u{2008}', "PSP"),
    ('\u{2009}', "THSP"),
    ('\u{200a}', "HSP"),
    ('\u{200b}', "ZWSP"),
    ('\u{200c}', "ZWNJ"),
    ('\u{200d}', "ZWJ"),
    ('\u{200e}', "LRM"),
    ('\u{200f}', "RLM"),
    ('\u{202a}', "LRE"),
    ('\u{202b}', "RLE"),
    ('\u{202c}', "PDF"),
    ('\u{202d}', "LRO"),
    ('\u{202e}', "RLO"),
    ('\u{202f}', "NNBSP"),
    ('\u{205f}', "MMSP"),
    ('\u{2060}', "WJ"),
    ('\u{2061}', "(FA)"),
    ('\u{2062}', "(IT)"),
    ('\u{2063}', "(IS)"),
    ('\u{2064}', "(IP)"),
    ('\u{2066}', "LRI"),
    ('\u{2067}', "RLI"),
    ('\u{2068}', "FSI"),
    ('\u{2069}', "PDI"),
    ('\u{206a}', "ISS"),
    ('\u{206b}', "ASS"),
    ('\u{206c}', "IAFS"),
    ('\u{206d}', "AAFS"),
    ('\u{206e}', "NADS"),
    ('\u{206f}', "NODS"),
    ('\u{3000}', "IDSP"),
    ('\u{feff}', "ZWNBSP"),
    ('\u{fff9}', "IAA"),
    ('\u{fffa}', "IAS"),
    ('\u{fffb}', "IAT"),
];

use crate::foundation::Settings;
const SYMBOLS: [&str; 4] = ["VIEW_TAB_SPACE", "VIEW_EOL", "VIEW_NPC", "VIEW_NPC_CCUNIEOL"];

impl Settings {
    pub fn blocks_control_input(&self, input: &str) -> bool {
        self.enabled("CHECK_NPC_NOINPUTC0") && input.bytes().any(|b| b < 32 && !matches!(b, b'\t' | b'\r' | b'\n'))
    }
    pub fn all_symbols(&self) -> bool {
        SYMBOLS.iter().all(|id| self.enabled(id))
    }
    pub fn symbol_overlay(&self) -> bool {
        SYMBOLS[1..].iter().any(|id| self.enabled(id)) || self.enabled("VIEW_WRAP_SYMBOL")
    }
    pub fn toggle_symbol(&mut self, id: &str) {
        if id == "VIEW_ALL_CHARACTERS" {
            let on = !self.all_symbols();
            for key in SYMBOLS {
                self.options.insert(key.into(), on);
            }
        } else {
            self.options.insert(id.into(), !self.enabled(id));
        }
    }
}

#[derive(Clone, Copy)]
pub struct Symbols {
    pub eol: bool,
    pub plain: bool,
    pub wraps: bool,
    pub custom_eol: bool,
    pub custom_npc: bool,
    pub invisible: bool,
    pub controls: bool,
    pub include_controls: bool,
    codepoint: bool,
}

impl From<&Settings> for Symbols {
    fn from(s: &Settings) -> Self {
        Self {
            eol: s.enabled("VIEW_EOL"),
            plain: s.enabled("RADIO_PLAINTEXT_CRLF"),
            wraps: s.enabled("VIEW_WRAP_SYMBOL"),
            custom_eol: s.enabled("CHECK_WITHCUSTOMCOLOR_CRLF"),
            custom_npc: s.enabled("CHECK_NPC_COLOR"),
            invisible: s.enabled("VIEW_NPC"),
            controls: s.enabled("VIEW_NPC_CCUNIEOL"),
            include_controls: s.enabled("CHECK_NPC_INCLUDECCUNIEOL"),
            codepoint: s.enabled("RADIO_NPC_CODEPOINT"),
        }
    }
}

impl Symbols {
    pub fn label(self, ch: char) -> Option<(String, bool)> {
        let control = ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}');
        if (control && !self.controls) || (!control && !self.invisible) {
            return None;
        }
        let table = if control { CONTROL } else { INVISIBLE };
        let index = table.binary_search_by_key(&ch, |v| v.0).ok()?;
        let apply = !control || self.include_controls;
        let label = if self.codepoint && apply { format!("U+{:04X}", ch as u32) } else { table[index].1.into() };
        Some((label, apply && self.custom_npc))
    }
}
