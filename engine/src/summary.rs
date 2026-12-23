//! The page tree, read from the nested list in `SUMMARY.md`.
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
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

/// Chapters of `src/SUMMARY.md` in reading order.
/// A link to a section's own `SUMMARY.md` stands for the one top-level entry in that file.
pub fn load(src: &Path) -> Result<Vec<Chapter>> {
    load_dir(src, Path::new(""))
}

fn load_dir(src: &Path, dir: &Path) -> Result<Vec<Chapter>> {
    let file = src.join(dir).join("SUMMARY.md");
    let summary = fs::read_to_string(&file).with_context(|| format!("reading {file:?}"))?;
    let mut chapters = Vec::new();
    for mut chapter in parse(&summary) {
        let Some(link) = chapter.source.take() else {
            chapters.push(chapter);
            continue;
        };
        let source = dir.join(link);
        if !source.ends_with("SUMMARY.md") {
            chapter.source = Some(source);
            chapters.push(chapter);
            continue;
        }
        let section_dir = source.parent().unwrap_or(Path::new(""));
        ensure!(section_dir != dir, "{file:?} lists itself");
        let section = load_dir(src, section_dir)?;
        ensure!(
            section.iter().filter(|part| part.number.len() == 1).count() == 1,
            "{source:?} needs exactly one top-level entry"
        );
        chapters.extend(section.into_iter().map(|part| Chapter {
            number: [&chapter.number, &part.number[1..]].concat(),
            ..part
        }));
    }
    Ok(chapters)
}

/// Entries of one contents file, with links relative to its directory.
fn parse(summary: &str) -> Vec<Chapter> {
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

    #[test]
    fn sections_are_spliced_in_place() -> Result<()> {
        let src = std::env::temp_dir().join(format!("site_engine_summary_{}", std::process::id()));
        fs::create_dir_all(src.join("m"))?;
        fs::write(
            src.join("SUMMARY.md"),
            "- [N](n.md)\n    - [A](a.md)\n    - [M](m/SUMMARY.md)\n    - [Z](z.md)\n",
        )?;
        fs::write(
            src.join("m/SUMMARY.md"),
            "- [M](index.md)\n    - [X](x.md)\n    - [G]()\n        - [Y](y/README.md)\n",
        )?;
        let chapters = load(&src);
        fs::remove_dir_all(&src)?;
        let got: Vec<_> = chapters?
            .into_iter()
            .map(|c| (c.url().unwrap_or_default(), c.number))
            .collect();
        let want = [
            ("n.html", vec![1]),
            ("a.html", vec![1, 1]),
            ("m/index.html", vec![1, 2]),
            ("m/x.html", vec![1, 2, 1]),
            ("", vec![1, 2, 2]),
            ("m/y/index.html", vec![1, 2, 2, 1]),
            ("z.html", vec![1, 3]),
        ];
        assert_eq!(got, want.map(|(url, number)| (url.to_string(), number)));
        Ok(())
    }
}
