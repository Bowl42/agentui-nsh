//! agentui's `src/lib/unified-diff.ts` in Rust: a unified diff read into
//! its files, their hunks and lines, as `git diff`, `git show`, `git
//! format-patch` or `diff -u` write it. nsh-base's `diff` model compares
//! two texts; a unified diff carries only its hunks, so agentui's reader is
//! ported line for line (lengths in UTF-16 units where JS's are).

use std::sync::LazyLock;

use nsh_core::prelude::*;
use regex::Regex;

/// A [`DiffLine`]'s kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum DiffLineType {
    /// `"context"`: unchanged.
    #[default]
    Context,
    /// `"added"`.
    Added,
    /// `"removed"`.
    Removed,
}

/// A line of a hunk: unchanged, added or removed, and its numbers.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DiffLine {
    /// Its kind.
    #[prop(rename = "type")]
    pub kind: DiffLineType,
    /// Its text, without the sign.
    pub text: SharedString,
    /// Its number in the old file; none for an added line.
    pub old_line: Option<u32>,
    /// Its number in the new file; none for a removed line.
    pub new_line: Option<u32>,
    /// The last line of its file, with no newline after it.
    #[prop(default)]
    pub no_newline: bool,
}

/// A run of changes, under its `@@ -1,4 +1,5 @@` header.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DiffHunk {
    /// Its header line as written.
    pub header: SharedString,
    /// Where it starts in the old file.
    pub old_start: u32,
    /// How many old lines it spans.
    pub old_lines: u32,
    /// Where it starts in the new file.
    pub new_start: u32,
    /// How many new lines it spans.
    pub new_lines: u32,
    /// What the header says after the ranges, e.g. the function it is in.
    pub section: Option<SharedString>,
    /// Its lines.
    pub lines: Vec<DiffLine>,
}

/// A [`DiffFile`]'s status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum DiffStatus {
    /// `"added"`.
    Added,
    /// `"deleted"`.
    Deleted,
    /// `"modified"`.
    #[default]
    Modified,
    /// `"renamed"`.
    Renamed,
    /// `"copied"`.
    Copied,
}

impl DiffStatus {
    /// Its word, as agentui writes it.
    pub fn js_name(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Deleted => "deleted",
            Self::Modified => "modified",
            Self::Renamed => "renamed",
            Self::Copied => "copied",
        }
    }
}

/// A file's changes.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DiffFile {
    /// Its path before, without "a/"; none for a new file.
    pub old_path: Option<SharedString>,
    /// Its path after, without "b/"; none for a deleted file.
    pub new_path: Option<SharedString>,
    /// What it is called: its new path, or the old one if it was deleted.
    pub name: SharedString,
    /// Its status.
    pub status: DiffStatus,
    /// Binary: its changes are not lines ("Binary files … differ").
    pub binary: bool,
    /// Its old mode, where it changed or it was deleted: "100644".
    pub old_mode: Option<SharedString>,
    /// Its new mode, where it changed or it was added.
    pub new_mode: Option<SharedString>,
    /// How alike a renamed or copied file is to its old one, in percent.
    pub similarity: Option<f64>,
    /// Its hunks.
    pub hunks: Vec<DiffHunk>,
    /// How many lines it adds.
    pub added: u32,
    /// How many lines it removes.
    pub removed: u32,
}

static HUNK_HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@ ?(.*)$").unwrap());
static GIT_PATHS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^("(?:[^"\\]|\\.)*"|\S+) ("(?:[^"\\]|\\.)*"|\S+)$"#).unwrap());
static OCTAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-7]{3}").unwrap());

/// A path as git writes it: quoted with C escapes if it has odd characters.
fn unquote(path: &str) -> String {
    if !path.starts_with('"') || !path.ends_with('"') || path.encode_utf16().count() < 2 {
        return path.to_string();
    }
    let body = &path[1..path.len() - 1];
    let mut bytes: Vec<u8> = Vec::with_capacity(body.len());
    let mut chars = body.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c != '\\' {
            let mut buf = [0u8; 4];
            bytes.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            continue;
        }
        let after = &body[at + 1..];
        if let Some(m) = OCTAL.find(after) {
            bytes.push(u8::from_str_radix(m.as_str(), 8).unwrap_or(0));
            for _ in 0..3 {
                chars.next();
            }
            continue;
        }
        let next = chars.next().map(|(_, c)| c);
        bytes.push(match next {
            Some('n') => 10,
            Some('t') => 9,
            Some('r') => 13,
            Some('b') => 8,
            Some('f') => 12,
            Some('v') => 11,
            Some('a') => 7,
            Some('"') => 34,
            Some('\\') => 92,
            // JS keeps a UTF-16 unit's low byte (a Uint8Array), none: 0.
            Some(c) => c.encode_utf16(&mut [0u16; 2])[0] as u8,
            None => 0,
        });
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// A path from a `---` or `+++` line: none for /dev/null; without git's
/// "a/" or "b/", and without the timestamp `diff -u` puts after a tab.
fn path_of(text: &str, prefix: &str) -> Option<SharedString> {
    let path = match text.find('\t') {
        Some(i) => &text[..i],
        None => text,
    };
    let path = unquote(path.trim_end());
    if path == "/dev/null" {
        return None;
    }
    Some(
        path.strip_prefix(prefix)
            .unwrap_or(&path)
            .to_string()
            .into(),
    )
}

/// UTF-16 slices of a string, as JS's `slice`.
fn slice16(units: &[u16], from: usize, to: usize) -> String {
    String::from_utf16_lossy(&units[from.min(units.len())..to.min(units.len())])
}

/// The two paths of a `diff --git a/x b/y` line, where they can be told.
fn git_paths(rest: &str) -> Option<(String, String)> {
    if let Some(m) = GIT_PATHS.captures(rest) {
        let (a, b) = (&m[1], &m[2]);
        if a.starts_with('"') || b.starts_with('"') {
            let a = unquote(a);
            let b = unquote(b);
            return Some((
                a.strip_prefix("a/").unwrap_or(&a).to_string(),
                b.strip_prefix("b/").unwrap_or(&b).to_string(),
            ));
        }
    }
    // Unquoted, a path may have spaces: "a/x y b/x y". Split where both
    // halves are the same path, else at " b/".
    if rest.starts_with("a/") {
        let units: Vec<u16> = rest.encode_utf16().collect();
        let n = units.len();
        if n % 2 == 1 {
            let half = (n - 1) / 2;
            let a = slice16(&units, 0, half);
            let b = slice16(&units, half + 1, n);
            if b.starts_with("b/") && a.get(2..) == b.get(2..) {
                return Some((a[2..].to_string(), b[2..].to_string()));
            }
        }
        if let Some(split) = rest.find(" b/")
            && split > 0
        {
            return Some((rest[2..split].to_string(), rest[split + 3..].to_string()));
        }
    }
    None
}

fn number(s: Option<regex::Match<'_>>) -> Option<u32> {
    s.map(|m| m.as_str().parse().unwrap_or(0))
}

/// agentui's `parseUnifiedDiff`: reads a unified diff into its files:
/// renames and copies, new and deleted files, mode changes, binary files,
/// and the "\ No newline at end of file" marker. Text around the diff (a
/// commit's message, a mail's headers) is left out.
pub fn parse_unified_diff(text: &str) -> Vec<DiffFile> {
    let mut lines: Vec<&str> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    let mut files: Vec<DiffFile> = Vec::new();
    // The file began with a "diff --git" line: its "---" is its own.
    let mut git = false;
    // The hunk being read: an index into the last file's hunks.
    let mut hunk: Option<usize> = None;
    let (mut old_left, mut new_left, mut old_line, mut new_line) = (0i64, 0i64, 0u32, 0u32);

    macro_rules! start {
        ($from_git:expr) => {{
            git = $from_git;
            files.push(DiffFile::default());
            hunk = None;
            old_left = 0;
            new_left = 0;
        }};
    }

    for index in 0..lines.len() {
        let line = lines[index];

        // Within a hunk, its lines, as many as its header says.
        if let (Some(h), Some(file)) = (hunk, files.last_mut())
            && (old_left > 0 || new_left > 0)
        {
            let sign = line.as_bytes().first().copied();
            let body = || SharedString::from(line.get(1..).unwrap_or("").to_string());
            match sign {
                Some(b' ') | None => {
                    file.hunks[h].lines.push(DiffLine {
                        kind: DiffLineType::Context,
                        text: body(),
                        old_line: Some(old_line),
                        new_line: Some(new_line),
                        no_newline: false,
                    });
                    old_line += 1;
                    new_line += 1;
                    old_left -= 1;
                    new_left -= 1;
                    continue;
                }
                Some(b'-') => {
                    file.hunks[h].lines.push(DiffLine {
                        kind: DiffLineType::Removed,
                        text: body(),
                        old_line: Some(old_line),
                        ..Default::default()
                    });
                    old_line += 1;
                    old_left -= 1;
                    file.removed += 1;
                    continue;
                }
                Some(b'+') => {
                    file.hunks[h].lines.push(DiffLine {
                        kind: DiffLineType::Added,
                        text: body(),
                        new_line: Some(new_line),
                        ..Default::default()
                    });
                    new_line += 1;
                    new_left -= 1;
                    file.added += 1;
                    continue;
                }
                Some(b'\\') => {
                    if let Some(last) = file.hunks[h].lines.last_mut() {
                        last.no_newline = true;
                    }
                    continue;
                }
                // Cut short: what follows is not the hunk's.
                _ => {
                    old_left = 0;
                    new_left = 0;
                }
            }
        }

        if line.starts_with('\\')
            && let (Some(h), Some(file)) = (hunk, files.last_mut())
        {
            if let Some(last) = file.hunks[h].lines.last_mut() {
                last.no_newline = true;
            }
            continue;
        }

        if let Some(rest) = line.strip_prefix("diff --git ") {
            start!(true);
            if let Some((a, b)) = git_paths(rest) {
                let file = files.last_mut().expect("just started");
                file.old_path = Some(a.into());
                file.new_path = Some(b.into());
            }
            continue;
        }

        // A file of `diff -u` (or the first of one without "diff --git").
        if line.starts_with("--- ")
            && lines.get(index + 1).is_some_and(|l| l.starts_with("+++ "))
            && (files.is_empty()
                || !git
                || files.last().is_some_and(|f| !f.hunks.is_empty())
                || hunk.is_some())
        {
            start!(false);
        }

        let Some(file) = files.last_mut() else {
            continue;
        };

        if let Some(rest) = line.strip_prefix("--- ") {
            file.old_path = path_of(rest, "a/");
            continue;
        }
        if let Some(rest) = line.strip_prefix("+++ ") {
            file.new_path = path_of(rest, "b/");
            continue;
        }

        if let Some(m) = HUNK_HEADER.captures(line) {
            let h = DiffHunk {
                header: line.to_string().into(),
                old_start: number(m.get(1)).unwrap_or(0),
                old_lines: number(m.get(2)).unwrap_or(1),
                new_start: number(m.get(3)).unwrap_or(0),
                new_lines: number(m.get(4)).unwrap_or(1),
                section: m
                    .get(5)
                    .filter(|s| !s.as_str().is_empty())
                    .map(|s| s.as_str().to_string().into()),
                lines: Vec::new(),
            };
            old_left = h.old_lines as i64;
            new_left = h.new_lines as i64;
            old_line = h.old_start;
            new_line = h.new_start;
            file.hunks.push(h);
            hunk = Some(file.hunks.len() - 1);
            continue;
        }

        // git's extended headers, before the hunks.
        if hunk.is_some() {
            continue;
        }
        let digits = |rest: &str| -> Option<SharedString> {
            let d: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            (!d.is_empty()).then(|| d.into())
        };
        if let Some(m) = line.strip_prefix("new file mode ").and_then(digits) {
            file.status = DiffStatus::Added;
            file.new_mode = Some(m);
        } else if let Some(m) = line.strip_prefix("deleted file mode ").and_then(digits) {
            file.status = DiffStatus::Deleted;
            file.old_mode = Some(m);
        } else if let Some(m) = line.strip_prefix("old mode ").and_then(digits) {
            file.old_mode = Some(m);
        } else if let Some(m) = line.strip_prefix("new mode ").and_then(digits) {
            file.new_mode = Some(m);
        } else if let Some((dis, m)) = line
            .strip_prefix("similarity index ")
            .map(|r| (false, r))
            .or_else(|| line.strip_prefix("dissimilarity index ").map(|r| (true, r)))
            .and_then(|(dis, r)| {
                let d = digits(r)?;
                r[d.len()..].starts_with('%').then_some((dis, d))
            })
        {
            let n: f64 = m.parse().unwrap_or(0.0);
            file.similarity = Some(if dis { 100.0 - n } else { n });
        } else if let Some(p) = line.strip_prefix("rename from ").filter(|p| !p.is_empty()) {
            file.status = DiffStatus::Renamed;
            file.old_path = Some(unquote(p).into());
        } else if let Some(p) = line.strip_prefix("rename to ").filter(|p| !p.is_empty()) {
            file.status = DiffStatus::Renamed;
            file.new_path = Some(unquote(p).into());
        } else if let Some(p) = line.strip_prefix("copy from ").filter(|p| !p.is_empty()) {
            file.status = DiffStatus::Copied;
            file.old_path = Some(unquote(p).into());
        } else if let Some(p) = line.strip_prefix("copy to ").filter(|p| !p.is_empty()) {
            file.status = DiffStatus::Copied;
            file.new_path = Some(unquote(p).into());
        } else if line.starts_with("Binary files ") || line == "GIT binary patch" {
            file.binary = true;
        }
    }

    for each in &mut files {
        match each.status {
            DiffStatus::Added => each.old_path = None,
            DiffStatus::Deleted => each.new_path = None,
            DiffStatus::Modified => match (&each.old_path, &each.new_path) {
                (None, Some(_)) => each.status = DiffStatus::Added,
                (Some(_), None) => each.status = DiffStatus::Deleted,
                (Some(a), Some(b)) if a != b => each.status = DiffStatus::Renamed,
                _ => {}
            },
            _ => {}
        }
        each.name = each
            .new_path
            .clone()
            .or_else(|| each.old_path.clone())
            .unwrap_or_default();
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_git_files_hunks_and_lines() {
        let files = parse_unified_diff(
            "diff --git a/src/app.ts b/src/app.ts\n--- a/src/app.ts\n+++ b/src/app.ts\n@@ -1,2 +1,3 @@ fn\n-a\n+b\n+c\n d\n\\ No newline at end of file\ndiff --git a/old.txt b/new.txt\nsimilarity index 90%\nrename from old.txt\nrename to new.txt\ndiff --git a/image.png b/image.png\nBinary files a/image.png and b/image.png differ\n",
        );
        assert_eq!(files.len(), 3);
        let f = &files[0];
        assert_eq!(f.name, "src/app.ts");
        assert_eq!(f.status, DiffStatus::Modified);
        assert_eq!((f.added, f.removed), (2, 1));
        let h = &f.hunks[0];
        assert_eq!(
            (h.old_start, h.old_lines, h.new_start, h.new_lines),
            (1, 2, 1, 3)
        );
        assert_eq!(h.section.as_deref(), Some("fn"));
        assert_eq!(h.lines.len(), 4);
        assert_eq!(h.lines[3].old_line, Some(2));
        assert_eq!(h.lines[3].new_line, Some(3));
        assert!(h.lines[3].no_newline);
        assert_eq!(files[1].status, DiffStatus::Renamed);
        assert_eq!(files[1].name, "new.txt");
        assert_eq!(files[1].similarity, Some(90.0));
        assert!(files[2].binary);
    }

    #[test]
    fn reads_plain_diff_u_and_quoted_paths() {
        let files =
            parse_unified_diff("--- a/x.txt\t2026-01-01\n+++ /dev/null\n@@ -1 +0,0 @@\n-gone\n");
        assert_eq!(files[0].status, DiffStatus::Deleted);
        assert_eq!(files[0].name, "x.txt");
        assert_eq!(files[0].hunks[0].old_lines, 1);
        assert_eq!(unquote(r#""a\303\251 b\t""#), "aé b\t");
        assert_eq!(
            git_paths("a/x y b/x y"),
            Some(("x y".to_string(), "x y".to_string()))
        );
    }
}
