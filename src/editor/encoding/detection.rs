use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};

pub(super) fn identify(bytes: &[u8], detect: bool) -> &'static str {
    if bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
        return "UTF_8";
    }
    if bytes.starts_with(&[0xff, 0xfe]) {
        return "UTF_16LE";
    }
    if bytes.starts_with(&[0xfe, 0xff]) {
        return "UTF_16BE";
    }
    if little_endian(bytes) {
        return "UTF_16LE_NOBOM";
    }
    if std::str::from_utf8(bytes).is_ok() {
        return "AS_UTF_8";
    }
    let sample = &bytes[..bytes.len().min(128 * 1024)];
    if !detect || sample.contains(&0) {
        return "ANSI";
    }
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
    detector.feed(sample, sample.len() == bytes.len());
    let page = detector.guess(None, Utf8Detection::Deny);
    match page.name() {
        "windows-1250" => "WIN_1250",
        "windows-1251" => "WIN_1251",
        "windows-1252" => "WIN_1252",
        "windows-1253" => "WIN_1253",
        "windows-1254" => "WIN_1254",
        "windows-1255" => "WIN_1255",
        "windows-1256" => "WIN_1256",
        "windows-1257" => "WIN_1257",
        "windows-1258" => "WIN_1258",
        "ISO-8859-2" => "ISO_8859_2",
        "ISO-8859-3" => "ISO_8859_3",
        "ISO-8859-4" => "ISO_8859_4",
        "ISO-8859-5" => "ISO_8859_5",
        "ISO-8859-6" => "ISO_8859_6",
        "ISO-8859-7" => "ISO_8859_7",
        "ISO-8859-8" | "ISO-8859-8-I" => "ISO_8859_8",
        "ISO-8859-13" => "ISO_8859_13",
        "ISO-8859-14" => "ISO_8859_14",
        "ISO-8859-15" => "ISO_8859_15",
        "KOI8-R" => "KOI8R_CYRILLIC",
        "KOI8-U" => "KOI8U_CYRILLIC",
        "x-mac-cyrillic" => "MAC_CYRILLIC",
        "IBM866" => "DOS_866",
        "Big5" => "BIG5",
        "GBK" | "gb18030" => "GB2312",
        "Shift_JIS" => "SHIFT_JIS",
        "EUC-KR" => "EUC_KR",
        _ => "ANSI",
    }
}

fn little_endian(bytes: &[u8]) -> bool {
    if bytes.len() < 4 || !bytes.len().is_multiple_of(2) || bytes[0] == 0 || bytes[1] != 0 {
        return false;
    }
    let sample = &bytes[..bytes.len().min(4096)];
    let mut ascii = 0;
    for &[low, high] in sample.as_chunks::<2>().0 {
        if high == 0 {
            if low < 32 && !matches!(low, b'\r' | b'\n' | b'\t' | 12) {
                return false;
            }
            ascii += 1;
        }
    }
    ascii * 4 >= sample.len()
}
