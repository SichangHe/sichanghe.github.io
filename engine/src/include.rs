//! `{{#include PATH}}` in a page's Markdown.
use std::path::Path;

use crate::read;

const MAX_DEPTH: usize = 10;

/// Replaces each `{{#include PATH}}` in `text`, the content of `file`, with that file's text,
/// also inside included files. Any other `{{#command ...}}` stays as it is and is added to
/// `problems`, because a mistake in one page must not stop the others from being published.
pub fn expand(text: &str, file: &Path, problems: &mut Vec<String>) -> String {
    expand_nested(text, file, 0, problems)
}

fn expand_nested(text: &str, file: &Path, depth: usize, problems: &mut Vec<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("{{") {
        out.push_str(before);
        let command = after
            .split_once("}}")
            .and_then(|(inside, tail)| Some((command(inside)?, inside, tail)));
        let Some(((name, path), inside, tail)) = command else {
            out.push_str("{{");
            rest = after;
            continue;
        };
        rest = tail;
        // A backslash in front shows the command itself, as in mdBook.
        if out.ends_with('\\') {
            out.pop();
        } else {
            let target = file.with_file_name(path);
            let included = (name == "include" && depth < MAX_DEPTH).then(|| read(&target).ok());
            if let Some(included) = included.flatten() {
                out.push_str(&expand_nested(
                    included.trim_end(),
                    &target,
                    depth + 1,
                    problems,
                ));
                continue;
            }
            problems.push(format!("{} cannot use {{{{{inside}}}}}", file.display()));
        }
        out.push_str(&format!("{{{{{inside}}}}}"));
    }
    out + rest
}

/// Splits `#name argument`.
fn command(inside: &str) -> Option<(&str, &str)> {
    let (name, argument) = inside
        .trim()
        .strip_prefix('#')?
        .split_once(char::is_whitespace)?;
    let is_name = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    (is_name && !inside.contains('\n')).then_some((name, argument.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use std::fs;

    #[test]
    fn includes_expand_anywhere_and_mistakes_stay_visible() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("site_engine_include_{}", std::process::id()));
        fs::create_dir_all(dir.join("sub"))?;
        fs::write(dir.join("sub/a.md"), "A {{#include b.md}}\n")?;
        fs::write(dir.join("sub/b.md"), "B\n")?;
        fs::write(dir.join("loop.md"), "{{#include loop.md}}")?;
        let mut problems = Vec::new();
        let page = dir.join("page.md");
        let text =
            "- x {{ #include sub/a.md }} y\n\\{{#include no.md}} {{#include no.md}} {{ x }} {{";
        let got = expand(text, &page, &mut problems);
        let n_problems = problems.len();
        let looped = expand("{{#include loop.md}}", &page, &mut problems);
        fs::remove_dir_all(&dir)?;
        assert_eq!(
            got,
            "- x A B y\n{{#include no.md}} {{#include no.md}} {{ x }} {{"
        );
        assert_eq!(n_problems, 1);
        assert!(problems[0].ends_with("page.md cannot use {{#include no.md}}"));
        assert_eq!(
            (looped.as_str(), problems.len()),
            ("{{#include loop.md}}", 2)
        );
        Ok(())
    }
}
