//! The page tree, read from the nested list in `SUMMARY.md`.
use std::path::{Component, Path, PathBuf};

use pulldown_cmark::{Event, Parser, Tag, TagEnd};

#[derive(Debug)]
pub struct Chapter {
    /// Plain-text title.
    pub name: String,
    /// Source path relative to `src`; `None` for a group without its own page.
    pub source: Option<PathBuf>,
    /// 1-based position among siblings at each level, e.g. `[3, 2, 1]`.
    pub number: Vec<usize>,
}

impl Chapter {
    /// Site-relative URL.
    pub fn url(&self) -> Option<String> {
        self.source.as_deref().map(page_url)
    }
}

/// `README.md` becomes the directory's `index.html`, as in mdBook.
pub fn page_url(source: &Path) -> String {
    let page = match source.file_name().is_some_and(|name| name == "README.md") {
        true => source.with_file_name("index.html"),
        false => source.with_extension("html"),
    };
    page.to_string_lossy().into_owned()
}

/// Resolves `.` and `..` without touching the file system.
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => _ = out.pop(),
            Component::Normal(name) => out.push(name),
            _ => {}
        }
    }
    out
}

/// Chapters in reading order.
pub fn parse(summary: &str) -> Vec<Chapter> {
    let mut chapters: Vec<Chapter> = Vec::new();
    let mut number: Vec<usize> = Vec::new();
    let mut in_link = false;
    for event in Parser::new(summary) {
        match event {
            Event::Start(Tag::List(_)) => number.push(0),
            Event::End(TagEnd::List(_)) => _ = number.pop(),
            Event::Start(Tag::Item) => {
                if let Some(last) = number.last_mut() {
                    *last += 1;
                }
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                in_link = true;
                chapters.push(Chapter {
                    name: String::new(),
                    source: (!dest_url.is_empty()).then(|| normalize(Path::new(&*dest_url))),
                    number: number.clone(),
                });
            }
            Event::End(TagEnd::Link) => in_link = false,
            Event::Text(text) | Event::Code(text) if in_link => {
                if let Some(chapter) = chapters.last_mut() {
                    chapter.name.push_str(&text);
                }
            }
            Event::SoftBreak if in_link => {
                if let Some(chapter) = chapters.last_mut() {
                    chapter.name.push(' ');
                }
            }
            _ => {}
        }
    }
    // The top-level list restarts after a comment; keep counting instead.
    let mut n_top = 0;
    for chapter in &mut chapters {
        n_top += usize::from(chapter.number.len() == 1);
        if let Some(top) = chapter.number.first_mut() {
            *top = n_top;
        }
    }
    chapters
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_continue_after_a_comment() {
        let chapters = parse(
            "# Summary\n\n- [A `b`\n    c](a.md)\n    - [D](x/README.md)\n<!-- note -->\n- [E]()\n    - [F](f.md)\n",
        );
        let got: Vec<_> = chapters
            .iter()
            .map(|c| (c.name.as_str(), c.url(), c.number.clone()))
            .collect();
        assert_eq!(
            got,
            [
                ("A b c", Some("a.html".into()), vec![1]),
                ("D", Some("x/index.html".into()), vec![1, 1]),
                ("E", None, vec![2]),
                ("F", Some("f.html".into()), vec![2, 1]),
            ]
        );
    }
}
