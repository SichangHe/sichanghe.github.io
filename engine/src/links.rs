//! Finds links inside the site that lead nowhere.
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use crate::summary::normalize;

/// Links of `pages`, given as (URL, HTML), without a target: (page URL, link).
/// `exists` tells whether the site has a file at a URL.
pub fn broken(pages: &[(String, String)], exists: impl Fn(&str) -> bool) -> Vec<(&str, &str)> {
    let ids: HashMap<&str, HashSet<&str>> = pages
        .iter()
        .map(|(url, html)| (url.as_str(), attributes(html, &["id", "name"]).collect()))
        .collect();
    let mut found = Vec::new();
    for (url, html) in pages {
        let mut seen = HashSet::new();
        for link in attributes(html, &["href", "src"]) {
            if is_external(link) || !seen.insert(link) {
                continue;
            }
            let (path, id) = link.split_once('#').unwrap_or((link, ""));
            let target = resolve(url, &decode(path.split('?').next().unwrap_or_default()));
            let id = decode(id);
            let ok = match ids.get(target.as_str()) {
                Some(ids) => id.is_empty() || ids.contains(id.as_str()),
                None => exists(&target),
            };
            if !ok {
                found.push((url.as_str(), link));
            }
        }
    }
    found
}

fn is_external(link: &str) -> bool {
    let scheme = link.split(['/', '#', '?']).next().unwrap_or_default();
    link.starts_with("//") || scheme.contains(':')
}

/// Values of the named attributes; text that merely looks like an attribute is skipped.
fn attributes<'a>(html: &'a str, names: &'a [&str]) -> impl Iterator<Item = &'a str> {
    let tags = html
        .split('<')
        .skip(1)
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag));
    tags.flat_map(move |tag| {
        names.iter().filter_map(move |name| {
            let (_, rest) = tag.split_once(&format!(" {name}=\""))?;
            rest.split_once('"').map(|(value, _)| value)
        })
    })
}

fn resolve(page: &str, path: &str) -> String {
    if path.is_empty() {
        return page.into();
    }
    let joined = match path.strip_prefix('/') {
        Some(absolute) => absolute.into(),
        None => Path::new(page).with_file_name(path),
    };
    let target = normalize(&joined);
    let target = if path.ends_with('/') || target.as_os_str().is_empty() {
        target.join("index.html")
    } else {
        target
    };
    target.to_string_lossy().into_owned()
}

/// Writes everything but plain letters, digits, `/`, `-`, `_`, `.` and `~` as `%E4`.
pub fn encode(url: &str) -> String {
    url.bytes()
        .map(|byte| match byte {
            b'/' | b'-' | b'_' | b'.' | b'~' => char::from(byte).to_string(),
            _ if byte.is_ascii_alphanumeric() => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// Undoes `%E4`-style escapes; malformed ones stay as they are.
fn decode(url: &str) -> String {
    let mut out = Vec::new();
    let mut rest = url.as_bytes();
    while let [first, tail @ ..] = rest {
        let escaped = (*first == b'%')
            .then(|| tail.get(..2))
            .flatten()
            .and_then(|hex| u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok());
        out.push(escaped.unwrap_or(*first));
        rest = if escaped.is_some() { &tail[2..] } else { tail };
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dead_internal_links_are_reported() {
        let page = |url: &str, html: &str| (url.to_string(), html.to_string());
        let pages = [
            page(
                "a/x.html",
                "<h1 id=\"隐私\">X</h1><a href=\"#%E9%9A%90%E7%A7%81\"></a><a href=\"../b/\"></a>\
                 <a href=\"y.html#no\"></a><a href=\"gone.html\"></a><a href=\"gone.html\"></a>\
                 <img src=\"/pic.png\"><a href=\"https://e.org/z\"></a><a href=\"mailto:a@b.c\"></a>\
                 <code>&lt;a href=\"example.html\"&gt;</code>",
            ),
            page("a/y.html", "<a class=\"k\" href=\"x.html?q=1#隐私\"></a>"),
            page("b/index.html", ""),
        ];
        let got = broken(&pages, |url| url == "pic.png");
        assert_eq!(got, [("a/x.html", "y.html#no"), ("a/x.html", "gone.html")]);
    }
}
