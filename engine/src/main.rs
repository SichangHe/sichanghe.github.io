//! Builds the website: `site_engine REPOSITORY OUTPUT`.
mod edit_time;
mod include;
mod links;
mod summary;
mod text;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use md_render::{MathCache, Options, Rendered, md_to_html};

use crate::{
    edit_time::EditTimes,
    summary::{Chapter, page_url},
    text::{escape, plain},
};

const SITE: &str = "https://sichanghe.github.io/";
/// The CV is published by another repository; its page here only feeds search.
const EXTERNAL_DIR: &str = "curriculum_vitae";
const N_RECENT: usize = 30;
/// Pages mdBook generated that have no counterpart here.
const MOVED_TO_SITE_MAP: [&str; 2] = ["print.html", "toc.html"];

struct Page<'a> {
    chapter: &'a Chapter,
    url: String,
    edited: Option<String>,
    body: Rendered,
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [root, out] = args.as_slice() else {
        anyhow::bail!("usage: site_engine REPOSITORY OUTPUT")
    };
    let (src, theme) = (root.join("src"), root.join("theme"));
    ensure!(!out.exists(), "{out:?} already exists");
    let chapters = summary::parse(&read(&src.join("SUMMARY.md"))?)?;
    summary::check_unique(&chapters)?;
    let template = read(&theme.join("page.html"))?;
    let mut times = EditTimes::default();
    let mut math = MathCache::default();
    let mut footers = HashMap::new();
    for footer in fs::read_dir(theme.join("footers"))? {
        let path = footer?.path();
        footers.insert(
            path.with_extension("").file_name().map(PathBuf::from),
            read(&path)?,
        );
    }

    let mut problems = Vec::new();
    let mut pages = Vec::new();
    for chapter in &chapters {
        let Some(source) = &chapter.source else {
            continue;
        };
        let file = src.join(source);
        let (markdown, edited) = if file.is_file() {
            let markdown = include::expand(&read(&file)?, &file, &mut problems);
            (markdown, times.get(&file)?)
        } else {
            problems.push(format!(
                "SUMMARY.md lists {}, which does not exist",
                source.display()
            ));
            (format!("# {}\n", chapter.name), None)
        };
        pages.push(Page {
            chapter,
            url: page_url(source),
            edited,
            body: render(&markdown, &mut math),
        });
    }

    copy_assets(&src, out)?;
    for dir in ["css", "js", "vendor"] {
        copy_assets(&theme.join(dir), &out.join(dir))?;
    }
    fs::copy(theme.join("favicon.svg"), out.join("favicon.svg"))?;

    let mut written = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        let section = page
            .chapter
            .source
            .as_deref()
            .and_then(|source| source.iter().next());
        let footer = footers
            .get(&section.map(PathBuf::from))
            .map_or("", String::as_str);
        let edited = page.edited.as_deref().map_or(String::new(), |time| {
            format!(
                "<p class=\"page-edit-time\">Last edited: {}</p>\n",
                time_tag(time)
            )
        });
        let content = format!("{}{footer}{edited}", page.body.html());
        let before = i.checked_sub(1).map(|i| pages[i].url.as_str());
        let after = pages.get(i + 1).map(|page| page.url.as_str());
        let html = fill(
            &template,
            &page.url,
            &page.chapter.name,
            &content,
            before,
            after,
        );
        write(out, &page.url, &html)?;
        written.push((page.url.clone(), html));
    }

    let robots = read(&src.join("robots.txt"))?;
    let site_map = fill(
        &template,
        "site_map.html",
        "Site map",
        &site_map(&chapters, &pages, &robots),
        None,
        None,
    );
    write(out, "site_map.html", &site_map)?;
    for old in MOVED_TO_SITE_MAP {
        write(
            out,
            old,
            "<!doctype html><meta http-equiv=\"refresh\" content=\"0; url=site_map.html\"><a href=\"site_map.html\">Site map</a>\n",
        )?;
    }
    // GitHub Pages serves `404.html` at any depth, so its links must be absolute.
    let body = render(&read(&src.join("404.md"))?, &mut math).html();
    let missing = fill(&template, "404.html", "Page not found", &body, None, None).replacen(
        "<head>",
        "<head>\n        <base href=\"/\">",
        1,
    );
    write(out, "404.html", &missing)?;
    write(
        out,
        "toc.js",
        &read(&theme.join("toc.js"))?.replace("{{toc}}", &sidebar(&chapters)),
    )?;
    write(out, "sitemap.xml", &sitemap_xml(&pages, &robots))?;
    write(out, "search.json", &search_index(&pages)?)?;

    let exists = |url: &str| Path::new(url).starts_with(EXTERNAL_DIR) || out.join(url).is_file();
    let broken: Vec<String> = links::broken(&written, exists)
        .into_iter()
        .map(|(url, link)| format!("{url} links to {link}"))
        .collect();
    warn("dead links", &broken);
    warn("mistakes in the text", &problems);
    Ok(())
}

/// GitHub shows a line of this form, with `%0A` for line breaks, on the page of the build.
fn warn(what: &str, lines: &[String]) {
    if !lines.is_empty() {
        println!(
            "::warning title={} {what}::{}",
            lines.len(),
            lines.join("%0A")
        );
    }
}

/// Text of `path` without the invisible byte order mark some editors put first.
fn read(path: &Path) -> Result<String> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {path:?}"))?;
    Ok(text.trim_start_matches('\u{feff}').to_string())
}

fn write(out: &Path, url: &str, content: &str) -> Result<()> {
    let path = out.join(url);
    fs::create_dir_all(path.parent().context("an output file has a parent")?)?;
    fs::write(&path, content).with_context(|| format!("writing {path:?}"))
}

/// Copies everything but Markdown, following symbolic links.
fn copy_assets(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from).with_context(|| format!("listing {from:?}"))? {
        let path = entry?.path();
        let target = to.join(path.file_name().context("a directory entry has a name")?);
        if path.is_dir() {
            copy_assets(&path, &target)?;
        } else if path.extension().is_none_or(|extension| extension != "md")
            && path.exists()
            && !path.ends_with(".git")
        {
            fs::copy(&path, &target).with_context(|| format!("copying {path:?}"))?;
        }
    }
    Ok(())
}

fn render(markdown: &str, math: &mut MathCache) -> Rendered {
    let link = |link: &str| {
        let html = md_to_html(link);
        match html.rsplit_once('/').unwrap_or(("", &html)) {
            (dir, name)
                if name
                    .get(.."README.html".len())
                    .is_some_and(|start| start.eq_ignore_ascii_case("README.html")) =>
            {
                let slash = if dir.is_empty() { "" } else { "/" };
                format!("{dir}{slash}index{}", &name["README".len()..])
            }
            _ => html,
        }
    };
    let options = Options {
        link: &link,
        ..Options::default()
    };
    md_render::render(markdown, &options, math)
}

fn fill(
    template: &str,
    url: &str,
    title: &str,
    content: &str,
    before: Option<&str>,
    after: Option<&str>,
) -> String {
    let root = "../".repeat(url.matches('/').count());
    let nav = |class: &str| {
        let arrow = |url: Option<&str>, rel, side, label, key, sign| {
            url.map_or(String::new(), |url| {
                format!("<a rel=\"{rel}\" href=\"{{{{root}}}}{url}\" class=\"{class} {side}\" title=\"{label} chapter\" aria-label=\"{label} chapter\" aria-keyshortcuts=\"{key}\">{sign}</a>\n")
            })
        };
        arrow(before, "prev", "previous", "Previous", "Left", "❮")
            + &arrow(after, "next prefetch", "next", "Next", "Right", "❯")
    };
    // Content goes last so that its own braces are never treated as holes.
    template
        .replace("{{title}}", &escape(title))
        .replace("{{nav_mobile}}", &nav("mobile-nav-chapters"))
        .replace("{{nav_wide}}", &nav("nav-chapters"))
        .replace("{{root}}", &root)
        .replacen("{{content}}", content, 1)
}

fn time_tag(time: &str) -> String {
    format!("<time datetime=\"{time}\">{}</time>", &time[..10])
}

/// Nested lists; `item` renders one chapter.
fn tree(chapters: &[Chapter], open: &str, item: impl Fn(&Chapter, bool) -> String) -> String {
    let mut html = String::new();
    let mut depth = 0;
    for (i, chapter) in chapters.iter().enumerate() {
        let level = chapter.number.len();
        if level > depth {
            html.push_str(&open.repeat(level - depth));
        } else {
            html.push_str(&"</li></ol>".repeat(depth - level));
            html.push_str("</li>");
        }
        depth = level;
        let has_children = chapters
            .get(i + 1)
            .is_some_and(|next| next.number.len() > level);
        html.push_str(&item(chapter, has_children));
    }
    html + &"</li></ol>".repeat(depth)
}

fn sidebar(chapters: &[Chapter]) -> String {
    let list = tree(
        chapters,
        "<ol class=\"section\">",
        |chapter, has_children| {
            let number: String = chapter.number.iter().map(|n| format!("{n}.")).collect();
            let expanded = if chapter.number.len() == 1 {
                " expanded"
            } else {
                ""
            };
            let label = format!(
                "<strong aria-hidden=\"true\">{number}</strong> {}",
                escape(&chapter.name)
            );
            let label = match chapter.url() {
                Some(url) => format!("<a href=\"{url}\">{label}</a>"),
                None => format!("<span>{label}</span>"),
            };
            let fold = if has_children {
                "<a class=\"chapter-fold-toggle\"><div>❱</div></a>"
            } else {
                ""
            };
            format!(
                "<li class=\"chapter-item{expanded}\"><span class=\"chapter-link-wrapper\">{label}{fold}</span>"
            )
        },
    );
    list.replacen("\"section\"", "\"chapter\"", 1)
        .replace('\\', "\\\\")
        .replace('`', "\\`")
        .replace("${", "\\${")
}

// 🧑 "having the site map include edit. Timing"
fn site_map(chapters: &[Chapter], pages: &[Page], robots: &str) -> String {
    let times: HashMap<&str, &str> = pages
        .iter()
        .filter_map(|page| Some((page.url.as_str(), page.edited.as_deref()?)))
        .collect();
    let entry = |chapter: &Chapter| match chapter.url() {
        Some(url) => format!(
            "<a href=\"{url}\">{}</a> {}",
            escape(&chapter.name),
            times
                .get(url.as_str())
                .map_or(String::new(), |time| time_tag(time))
        ),
        None => escape(&chapter.name),
    };
    let mut recent: Vec<&Page> = pages
        .iter()
        .filter(|page| page.edited.is_some() && !is_hidden(robots, &page.url))
        .collect();
    recent.sort_by_key(|page| std::cmp::Reverse(page.edited.as_deref().map(unix_order)));
    let recent: String = recent
        .iter()
        .take(N_RECENT)
        .map(|page| format!("<li>{}</li>\n", entry(page.chapter)))
        .collect();
    let all = tree(chapters, "<ol>", |chapter, _| {
        format!("<li>{}", entry(chapter))
    });
    format!(
        "<h1 id=\"site-map\"><a class=\"header\" href=\"#site-map\">Site map</a></h1>\n<h2 id=\"recently-edited\"><a class=\"header\" href=\"#recently-edited\">Recently edited</a></h2>\n<ul>\n{recent}</ul>\n<h2 id=\"all-pages\"><a class=\"header\" href=\"#all-pages\">All pages</a></h2>\n<div class=\"site-map\">{all}</div>\n"
    )
}

/// Sort key for ISO 8601 times with different UTC offsets.
fn unix_order(time: &str) -> i64 {
    let n = |from: usize, to: usize| {
        time.get(from..to)
            .and_then(|digits| digits.parse::<i64>().ok())
            .unwrap_or(0)
    };
    let offset_min = n(20, 22) * 60 + n(23, 25);
    let offset_min = if time.as_bytes().get(19) == Some(&b'-') {
        -offset_min
    } else {
        offset_min
    };
    // Months count as 31 days: this only orders times, it does not measure them.
    let days = (n(0, 4) * 12 + n(5, 7)) * 31 + n(8, 10);
    ((days * 24 + n(11, 13)) * 60 + n(14, 16) - offset_min) * 60 + n(17, 19)
}

/// Whether `robots.txt` keeps search engines away from a page, e.g. the diary.
fn is_hidden(robots: &str, url: &str) -> bool {
    robots
        .lines()
        .filter_map(|line| line.strip_prefix("Disallow: /"))
        .any(|prefix| url.starts_with(prefix.trim()))
}

fn sitemap_xml(pages: &[Page], robots: &str) -> String {
    let mut urls: Vec<String> = pages
        .iter()
        .filter(|page| !Path::new(&page.url).starts_with(EXTERNAL_DIR))
        .filter(|page| !is_hidden(robots, &page.url))
        .map(|page| {
            let edited = page
                .edited
                .as_ref()
                .map_or(String::new(), |time| format!("<lastmod>{time}</lastmod>"));
            format!(
                "<url><loc>{SITE}{}</loc>{edited}</url>\n",
                links::encode(&page.url)
            )
        })
        .collect();
    urls.sort();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{}</urlset>\n",
        urls.concat()
    )
}

/// `[url, title, text]` for every heading's section, also when it has no text of its own.
fn search_index(pages: &[Page]) -> Result<String> {
    let sections: Vec<[String; 3]> = pages
        .iter()
        .flat_map(|page| search_sections(&page.url, &page.chapter.name, &page.body))
        .collect();
    Ok(serde_json::to_string(&sections)?)
}

fn search_sections(page_url: &str, page_name: &str, body: &Rendered) -> Vec<[String; 3]> {
    let html = body.html();
    let mut rest = html.as_str();
    let mut sections = Vec::new();
    let mut url = page_url.to_string();
    let mut title = page_name.to_string();
    for heading in &body.headings {
        let tag = format!("<h{} id=\"{}\"", heading.level, heading.id);
        let Some(at) = rest.find(&tag) else { continue };
        let text = plain(&rest[..at]);
        // Only the part above the first heading is worthless without text.
        if !text.is_empty() || url != page_url {
            sections.push([url, title, text]);
        }
        url = format!("{page_url}#{}", heading.id);
        let name = plain(&heading.html);
        title = if name == page_name {
            name
        } else {
            format!("{page_name} » {name}")
        };
        let end = format!("</h{}>", heading.level);
        rest = rest[at..].split_once(&end).map_or("", |(_, after)| after);
    }
    sections.push([url, title, plain(rest)]);
    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_without_text_can_be_searched() {
        let body = render("# A\n\n## B\n\ntext\n\n## C\n", &mut MathCache::default());
        let got: Vec<String> = search_sections("a.html", "A", &body)
            .iter()
            .map(|section| section.join("|"))
            .collect();
        assert_eq!(
            got,
            ["a.html#a|A|", "a.html#b|A » B|text", "a.html#c|A » C|"]
        );
    }
}
