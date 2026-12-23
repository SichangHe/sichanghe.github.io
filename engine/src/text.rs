//! Plain text from rendered HTML, for search.

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#92;", "\\")
        .replace("&amp;", "&")
}

/// Text of `html` with whitespace collapsed. Formulas become their LaTeX source.
pub fn plain(html: &str) -> String {
    const MATH: &str = "<data class=\"katex-src\" value=\"";
    let mut out = String::new();
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let skip_to = if let Some(math) = rest.strip_prefix(MATH) {
            out.push_str(math.split('"').next().unwrap_or_default());
            "</data>"
        } else if rest.starts_with("<script") {
            "</script>"
        } else if rest.starts_with("<style") {
            "</style>"
        } else {
            if ["<p", "<li", "<td", "<th", "<br", "<h", "<pre", "<div"]
                .iter()
                .any(|tag| rest.starts_with(tag))
            {
                out.push(' ');
            }
            ">"
        };
        rest = rest
            .find(skip_to)
            .map_or("", |end| &rest[end + skip_to.len()..]);
    }
    out.push_str(rest);
    unescape(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
