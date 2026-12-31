use super::rectangle;
use icu_collator::{
    Collator, CollatorBorrowed, CollatorPreferences,
    options::{CollatorOptions, Strength},
    preferences::CollationNumericOrdering,
};
use icu_locale_core::Locale;
use std::{cmp::Ordering, hash::BuildHasher, ops::Range};

fn number(s: &str) -> Option<(&str, bool, &str)> {
    let unsigned = s.strip_prefix('-').unwrap_or(s);
    let len = unsigned.bytes().take_while(u8::is_ascii_digit).count();
    (len != 0).then(|| (&unsigned[..len], unsigned.len() != s.len(), &unsigned[len..]))
}

fn digits(a: &str, b: &str, negative: bool) -> Ordering {
    let left = a.trim_start_matches('0');
    let right = b.trim_start_matches('0');
    let order = left.len().cmp(&right.len()).then_with(|| left.cmp(right));
    let signed = if negative { order.reverse() } else { order };
    signed.then_with(|| b.len().cmp(&a.len()))
}

fn chunk(s: &str) -> (&str, &str) {
    let skip = usize::from(s.starts_with('-'));
    let end = skip + s[skip..].find(|c: char| c == '-' || c.is_ascii_digit()).unwrap_or(s.len() - skip);
    s.split_at(end)
}

fn integer(mut a: &str, mut b: &str) -> Ordering {
    while !a.is_empty() && !b.is_empty() {
        let order = match (number(a), number(b)) {
            (Some((left, neg_a, rest_a)), Some((right, neg_b, rest_b))) => {
                a = rest_a;
                b = rest_b;
                neg_b.cmp(&neg_a).then_with(|| digits(left, right, neg_a))
            }
            (None, None) => {
                let (left, rest_a) = chunk(a);
                let (right, rest_b) = chunk(b);
                a = rest_a;
                b = rest_b;
                left.encode_utf16().cmp(right.encode_utf16())
            }
            _ => {
                let order = a.as_bytes()[0].cmp(&b.as_bytes()[0]);
                return order.then_with(|| a.as_bytes().get(1).cmp(&b.as_bytes().get(1)));
            }
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    a.len().cmp(&b.len())
}

fn decimal(input: &str, separator: u8) -> Result<Option<f64>, ()> {
    let input = input.trim_start_matches([' ', '\t', '\r', '\n']);
    if !input.as_bytes().first().is_some_and(|b| b.is_ascii_digit() || *b == separator || *b == b'-') {
        return Ok(None);
    }
    let mut point = false;
    let mut end = 0;
    for (i, byte) in input.bytes().enumerate() {
        if byte == separator && !point {
            point = true;
        } else if !(byte.is_ascii_digit() || byte == b'-' && i == 0) {
            break;
        }
        end += 1;
    }
    let prefix = &input[..end];
    let value = if separator == b',' { prefix.replace(',', ".").parse::<f64>() } else { prefix.parse::<f64>() }
        .map_err(|_| ())?;
    if !value.is_finite()
        || value.is_subnormal()
        || value == 0. && prefix.bytes().any(|b| matches!(b, b'1'..=b'9'))
    {
        return Err(());
    }
    Ok(Some(value))
}

fn key<'a>(line: &'a str, columns: &Range<usize>, tabs: usize) -> &'a str {
    if columns.end == 0 {
        return line;
    }
    let start = rectangle::offset(line, columns.start, tabs);
    if columns.is_empty() { &line[start..] } else { &line[start..rectangle::offset(line, columns.end, tabs)] }
}

fn keyed<'a, K>(
    lines: &mut [&'a str],
    descending: bool,
    key: impl Fn(&'a str) -> Result<K, ()>,
    compare: impl Fn(&K, &K) -> Ordering,
) -> Result<(), usize> {
    let mut entries = Vec::with_capacity(lines.len());
    for (i, &line) in lines.iter().enumerate() {
        entries.push((line, key(line).map_err(|()| i)?));
    }
    entries.sort_by(|a, b| {
        let order = compare(&a.1, &b.1);
        if descending { order.reverse() } else { order }
    });
    for (slot, (line, _)) in lines.iter_mut().zip(entries) {
        *slot = line;
    }
    Ok(())
}

pub(crate) fn collator(locale: &str) -> Option<CollatorBorrowed<'static>> {
    let mut preferences = locale.parse::<Locale>().map(CollatorPreferences::from).unwrap_or_default();
    preferences.numeric_ordering = Some(CollationNumericOrdering::True);
    let mut options = CollatorOptions::default();
    options.strength = Some(Strength::Secondary);
    Collator::try_new(preferences, options).ok()
}

pub fn sort(id: &str, lines: &mut [&str], columns: Range<usize>, tabs: usize) -> Result<(), usize> {
    let descending = id.ends_with("_DESCENDING");
    if id.ends_with("REVERSE_ORDER") {
        lines.reverse();
    } else if id.ends_with("RANDOMLY") {
        let random = std::hash::RandomState::new();
        for i in (1..lines.len()).rev() {
            lines.swap(i, random.hash_one(i) as usize % (i + 1));
        }
    } else if id.contains("DECIMAL") {
        let separator = if id.contains("COMMA") { b',' } else { b'.' };
        keyed(
            lines,
            descending,
            |line| decimal(key(line, &columns, tabs), separator),
            |a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal),
        )?;
    } else if id.contains("LOCALE")
        && let Some(collator) = collator(&sys_locale::get_locale().unwrap_or_default())
    {
        keyed(lines, descending, |line| Ok(key(line, &columns, tabs)), |a, b| collator.compare(a, b))?;
    } else if id.contains("CASE_INSENS") || id.contains("LOCALE") {
        keyed(
            lines,
            descending,
            |line| Ok(key(line, &columns, tabs).to_lowercase()),
            |a, b| a.encode_utf16().cmp(b.encode_utf16()),
        )?;
    } else if id.contains("LENGTH") {
        keyed(lines, descending, |line| Ok(key(line, &columns, tabs).encode_utf16().count()), usize::cmp)?;
    } else {
        let numeric = id.contains("INTEGER");
        let compare = |a: &str, b: &str| {
            if numeric { integer(a, b) } else { a.encode_utf16().cmp(b.encode_utf16()) }
        };
        if columns.end == 0 {
            lines.sort_by(|a, b| if descending { compare(b, a) } else { compare(a, b) });
        } else {
            keyed(lines, descending, |line| Ok(key(line, &columns, tabs)), |a, b| compare(a, b))?;
        }
    }
    Ok(())
}
