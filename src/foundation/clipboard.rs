use clipboard_rs::{Clipboard, ClipboardContext};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Html,
    Rtf,
}

impl Format {
    pub fn parse(id: &str) -> Option<Self> {
        match id {
            "PASTE_AS_HTML" => Some(Self::Html),
            "PASTE_AS_RTF" => Some(Self::Rtf),
            _ => None,
        }
    }

    pub fn read(self) -> Option<Vec<u8>> {
        #[cfg(target_os = "linux")]
        {
            use std::sync::Mutex;
            static CONNECTION: Mutex<Option<ClipboardContext>> = Mutex::new(None);
            let mut connection = CONNECTION.lock().ok()?;
            if connection.is_none() {
                *connection = ClipboardContext::new().ok();
            }
            let clipboard = connection.as_ref()?;
            match self {
                Self::Html => clipboard.get_buffer("text/html"),
                Self::Rtf => clipboard.get_buffer("text/rtf").or_else(|_| clipboard.get_buffer("text/richtext")),
            }
            .ok()
        }
        #[cfg(not(target_os = "linux"))]
        {
            let clipboard = ClipboardContext::new().ok()?;
            #[cfg(windows)]
            let name = match self {
                Self::Html => "HTML Format",
                Self::Rtf => "Rich Text Format",
            };
            #[cfg(not(windows))]
            let name = match self {
                Self::Html => "public.html",
                Self::Rtf => "public.rtf",
            };
            clipboard.get_buffer(name).ok()
        }
    }
}

pub fn content(data: &[u8]) -> Option<String> {
    let bytes = data.split(|&b| b == 0).next()?;
    if bytes.is_empty() {
        return None;
    }
    let text = String::from_utf8_lossy(bytes);
    Some(if text.contains('\r') { text.replace("\r\n", "\n").replace('\r', "\n") } else { text.into_owned() })
}
