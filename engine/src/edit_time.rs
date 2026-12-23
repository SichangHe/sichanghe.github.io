//! Last commit time of each source file.
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, ensure};

/// Commit times of one repository, by absolute file path.
type History = HashMap<PathBuf, String>;

/// Reads each repository's history once, however many files are asked for.
#[derive(Default)]
pub struct EditTimes {
    histories: HashMap<PathBuf, History>,
}

impl EditTimes {
    /// ISO 8601 time of the last commit that touched `file`, or `None` if it was never committed.
    /// A symbolic link gets the time of the file it points to, in that file's own repository.
    pub fn get(&mut self, file: &Path) -> Result<Option<String>> {
        let file = file.canonicalize().with_context(|| format!("{file:?}"))?;
        let dir = file.parent().context("a file has a parent")?;
        let top = PathBuf::from(git(dir, &["rev-parse", "--show-toplevel"])?.trim_end());
        if !self.histories.contains_key(&top) {
            let history = read_history(&top)?;
            self.histories.insert(top.clone(), history);
        }
        Ok(self.histories[&top].get(&file).cloned())
    }
}

fn read_history(top: &Path) -> Result<History> {
    let log = git(
        top,
        &[
            "log",
            "--name-only",
            "--no-renames",
            "-z",
            "--format=%x01%cI",
        ],
    )?;
    let mut history = History::new();
    let mut time = "";
    for field in log.split('\0') {
        let field = field.trim_start_matches('\n');
        match field.strip_prefix('\u{1}') {
            Some(new_time) => time = new_time,
            None if field.is_empty() => {}
            None => {
                _ = history
                    .entry(top.join(field))
                    .or_insert_with(|| time.into())
            }
        }
    }
    Ok(history)
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").arg("-C").arg(dir).args(args).output()?;
    ensure!(
        output.status.success(),
        "git {args:?} in {dir:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?)
}
