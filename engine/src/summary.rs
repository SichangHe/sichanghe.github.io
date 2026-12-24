//! The page tree, read from the nested list in `SUMMARY.md`.
use std::{
    collections::HashSet,
    fs,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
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
    let page = match source
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("README.md"))
    {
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
    for mut chapter in parse(&summary).with_context(|| format!("in {file:?}"))? {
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

/// Two entries for one page would overwrite each other and make the arrows between pages loop.
pub fn check_unique(chapters: &[Chapter]) -> Result<()> {
    let mut seen = HashSet::new();
    for url in chapters.iter().filter_map(Chapter::url) {
        ensure!(!seen.contains(&url), "SUMMARY.md lists {url} twice");
        seen.insert(url);
    }
    Ok(())
}

/// Entries of one contents file, with links relative to its directory. Stops at anything it would otherwise drop without a word.
fn parse(summary: &str) -> Result<Vec<Chapter>> {
    let mut chapters: Vec<Chapter> = Vec::new();
    let mut number: Vec<usize> = Vec::new();
    let mut in_link = false;
    let mut items_have_link: Vec<bool> = Vec::new();
    for (event, range) in Parser::new(summary).into_offset_iter() {
        let n_line = summary[..range.start].matches('\n').count() + 1;
        match event {
            Event::Start(Tag::List(_)) => number.push(0),
            Event::End(TagEnd::List(_)) => _ = number.pop(),
            Event::Start(Tag::Item) => {
                if let Some(last) = number.last_mut() {
                    *last += 1;
                }
                items_have_link.push(false);
            }
            Event::End(TagEnd::Item) => ensure!(
                items_have_link.pop() == Some(true),
                "SUMMARY.md line {n_line}: this entry is not a link `[Title](path.md)`; \
                 a path with spaces needs `<` and `>` around it"
            ),
            Event::Start(Tag::Link { dest_url, .. }) => {
                let Some(has_link) = items_have_link.last_mut() else {
                    bail!("SUMMARY.md line {n_line}: pages outside the list are not supported");
                };
                *has_link = true;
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
            Event::Rule => bail!("SUMMARY.md line {n_line}: separators are not supported"),
            Event::Start(Tag::Heading { .. }) if !chapters.is_empty() => {
                bail!("SUMMARY.md line {n_line}: part titles are not supported")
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
    Ok(chapters)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_continue_after_a_comment() -> Result<()> {
        let chapters = parse(
            "# Summary\n\n- [A `b`\n    c](a.md)\n    - [D](x/README.md)\n<!-- note -->\n- [E]()\n    - [F](f.md)\n",
        )?;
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
        Ok(())
    }

    #[test]
    fn mistakes_name_their_line() -> Result<()> {
        let error = |summary: &str| match parse(summary) {
            Ok(_) => String::new(),
            Err(error) => error.to_string(),
        };
        for bad in [
            "- [A](a.md)\n- [P](p.md\n    - [C](c.md)\n",
            "- [A](a.md)\n- [P](my file.md)\n",
            "- [A](a.md)\n# Part\n",
            "- [A](a.md)\n\n---\n",
        ] {
            assert!(error(bad).starts_with("SUMMARY.md line "), "{bad}");
        }
        assert!(error("- [A](a.md)\n- [P](p.md\n").contains("line 2"));
        assert!(check_unique(&parse("- [A](x/README.md)\n- [B](x/index.md)\n")?).is_err());
        Ok(())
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
