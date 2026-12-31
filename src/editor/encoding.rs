mod detection;
use anyhow::{Context, Result, ensure};
use std::{collections::HashMap, sync::OnceLock};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Format {
    pub encoding: String,
    pub eol: &'static str,
}

impl Default for Format {
    fn default() -> Self {
        Self { encoding: "AS_UTF_8".into(), eol: "\r\n" }
    }
}

fn table(id: &str) -> Option<&'static str> {
    static TABLES: OnceLock<HashMap<String, String>> = OnceLock::new();
    TABLES
        .get_or_init(|| serde_json::from_str(include_str!("../../assets/pages.json")).unwrap_or_default())
        .get(id)
        .map(String::as_str)
}

fn codec(id: &str) -> Result<&'static encoding_rs::Encoding> {
    let label = match id {
        "ANSI" => "windows-1252",
        "KOI8R_CYRILLIC" => "koi8-r",
        "KOI8U_CYRILLIC" => "koi8-u",
        "MAC_CYRILLIC" => "x-mac-cyrillic",
        "KOREAN_WIN" => "euc-kr",
        other => other,
    }
    .replace("WIN_", "windows-")
    .replace('_', "-");
    encoding_rs::Encoding::for_label(label.as_bytes()).with_context(|| format!("Unsupported encoding {id}"))
}

pub fn read(bytes: &[u8], detect: bool) -> Result<(String, Format)> {
    let id = detection::identify(bytes, detect);
    match decode_as(bytes, id) {
        Err(_) if id == "UTF_16LE_NOBOM" => decode_as(bytes, "AS_UTF_8").or_else(|_| decode_as(bytes, "ANSI")),
        Err(_) if !matches!(id, "UTF_8" | "UTF_16LE" | "UTF_16BE" | "AS_UTF_8" | "ANSI") => {
            decode_as(bytes, "ANSI")
        }
        result => result,
    }
}

pub fn decode(bytes: &[u8], forced: Option<&str>) -> Result<(String, Format)> {
    match forced {
        Some(id) => decode_as(bytes, id),
        None => read(bytes, true),
    }
}

fn decode_as(bytes: &[u8], id: &str) -> Result<(String, Format)> {
    let text = match id {
        "UTF_8" | "AS_UTF_8" => {
            std::str::from_utf8(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes))?.to_owned()
        }
        "UTF_16LE" | "UTF_16BE" | "UTF_16LE_NOBOM" => {
            let le = id != "UTF_16BE";
            let bom = if le { [0xff, 0xfe] } else { [0xfe, 0xff] };
            let bytes = if id == "UTF_16LE_NOBOM" { bytes } else { bytes.strip_prefix(&bom).unwrap_or(bytes) };
            ensure!(bytes.len().is_multiple_of(2), "Truncated UTF-16");
            let units = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&unit| if le { u16::from_le_bytes(unit) } else { u16::from_be_bytes(unit) });
            char::decode_utf16(units).collect::<Result<String, _>>()?
        }
        _ if let Some(page) = table(id) => {
            let page: Vec<_> = page.chars().collect();
            let mut text = String::with_capacity(bytes.len());
            for &b in bytes {
                let c = if b < 128 {
                    b as char
                } else {
                    *page.get((b - 128) as usize).context("Missing code point")?
                };
                ensure!(c != '�', "Invalid byte for {id}");
                text.push(c);
            }
            text
        }
        _ => codec(id)?
            .decode_without_bom_handling_and_without_replacement(bytes)
            .context("Invalid byte sequence")?
            .into_owned(),
    };
    let eol = match text.find(['\r', '\n']) {
        Some(pos) if text[pos..].starts_with("\r\n") => "\r\n",
        Some(pos) if text[pos..].starts_with('\r') => "\r",
        Some(_) => "\n",
        None => "\r\n",
    };
    let text = if text.contains('\r') {
        let mut bytes = text.into_bytes();
        let mut carriage = false;
        bytes.retain_mut(|byte| {
            let keep = !carriage || *byte != b'\n';
            carriage = *byte == b'\r';
            if carriage {
                *byte = b'\n';
            }
            keep
        });
        String::from_utf8(bytes)?
    } else {
        text
    };
    Ok((text, Format { encoding: id.into(), eol }))
}

impl Format {
    pub fn encode(&self, text: &str) -> Result<Vec<u8>> {
        let text = text.replace('\n', self.eol);
        let id = self.encoding.as_str();
        Ok(match id {
            "AS_UTF_8" => text.into_bytes(),
            "UTF_8" => [b"\xef\xbb\xbf", text.as_bytes()].concat(),
            "UTF_16BE" | "UTF_16LE" | "UTF_16LE_NOBOM" => (id != "UTF_16LE_NOBOM")
                .then_some(0xfeff)
                .into_iter()
                .chain(text.encode_utf16())
                .flat_map(|v| if id != "UTF_16BE" { v.to_le_bytes() } else { v.to_be_bytes() })
                .collect(),
            _ if let Some(page) = table(id) => {
                let mut bytes = Vec::new();
                for c in text.chars() {
                    bytes.push(if c.is_ascii() {
                        c as u8
                    } else {
                        ensure!(c != '�', "Unrepresentable character");
                        128 + page
                            .chars()
                            .position(|x| x == c)
                            .with_context(|| format!("{c} cannot be saved in {id}"))?
                            as u8
                    });
                }
                bytes
            }
            _ => {
                let (data, _, loss) = codec(id)?.encode(&text);
                ensure!(!loss, "Text cannot be saved in {id}");
                data.into_owned()
            }
        })
    }
    pub fn label(&self) -> String {
        match self.encoding.as_str() {
            "AS_UTF_8" => "UTF-8".into(),
            "UTF_8" => "UTF-8-BOM".into(),
            "UTF_16BE" => "UTF-16 BE BOM".into(),
            "UTF_16LE" => "UTF-16 LE BOM".into(),
            "UTF_16LE_NOBOM" => "UTF-16 LE".into(),
            other => other.replace('_', "-"),
        }
    }
    pub fn ending(&self) -> &'static str {
        match self.eol {
            "\n" => "Unix (LF)",
            "\r" => "Macintosh (CR)",
            _ => "Windows (CR LF)",
        }
    }
}
