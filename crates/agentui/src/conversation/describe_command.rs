//! agentui's `src/lib/describe-command.ts` in Rust: what a shell command
//! did, for a line that says what was done rather than what was typed (a
//! read, a search, a listing or an edit it is recognised as; else a short
//! command as it is; else the agent's own description of it; else a
//! script). Ported line for line (lengths in UTF-16 units where JS's are).
// source-sha256: 0741fce751e5d55d436a293c2556e46ec27d5567f7614998c98039872154e360
// source-rev: 00d0a93

use std::collections::HashSet;
use std::mem::discriminant;
use std::sync::LazyLock;

use regex::Regex;

/// agentui's `DescribedCommand`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DescribedCommand {
    /// `cat`, `head`, `tail`, `sed -n`, `nl`…: the files it read.
    Read {
        /// The files, each once, in the order they were read.
        paths: Vec<String>,
    },
    /// `grep`, `rg`…: what it searched for, and where.
    Search {
        /// The first command's pattern.
        pattern: String,
        /// Where it searched, each once; none for its input or the folder.
        paths: Vec<String>,
    },
    /// `ls`, `find`, `tree`: the folder it listed ("." for the current one).
    List {
        /// The folder.
        path: String,
    },
    /// `sed -i`, `perl -i`: the files it edited.
    Edit {
        /// The files, each once, in the order they were edited.
        paths: Vec<String>,
    },
    /// One short command (one, no pipe, `;` or `&&`, 40 characters at most).
    Run {
        /// The command as it is, trimmed and without a leading `cd`.
        command: String,
    },
    /// Anything else the agent described: its words, as they are.
    Described {
        /// The description, trimmed.
        description: String,
    },
    /// Anything else, with no description.
    Script,
}

impl DescribedCommand {
    /// agentui's `kind`: `"read"`, `"search"`, `"list"`, `"edit"`, `"run"`,
    /// `"described"` or `"script"`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Read { .. } => "read",
            Self::Search { .. } => "search",
            Self::List { .. } => "list",
            Self::Edit { .. } => "edit",
            Self::Run { .. } => "run",
            Self::Described { .. } => "described",
            Self::Script => "script",
        }
    }
}

/// The longest command shown as it is.
const SHORT_COMMAND: usize = 40;

enum Token {
    Word(String),
    Op(&'static str),
}

/// A `cd somewhere &&` or `cd somewhere;` before the command.
static LEADING_CD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\s*cd\s+("[^"]*"|'[^']*'|[^\s;&|]+)\s*(?:&&|;)\s*"#).expect("leading cd")
});

/// JS's `indexOf` on chars, from `from`.
fn index_of(text: &[char], needle: char, from: usize) -> Option<usize> {
    text.get(from..)?
        .iter()
        .position(|&c| c == needle)
        .map(|at| at + from)
}

/// A command line's words and operators, quotes taken off; `None` for
/// what the line cannot be read as without a shell (a heredoc, a subshell,
/// an unclosed quote).
fn lex(text: &str) -> Option<Vec<Token>> {
    let text: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut word: Option<String> = None;
    fn end(tokens: &mut Vec<Token>, word: &mut Option<String>) {
        if let Some(value) = word.take() {
            tokens.push(Token::Word(value));
        }
    }
    let mut index = 0;
    while index < text.len() {
        let char = text[index];
        let next = text.get(index + 1).copied();
        if char == ' ' || char == '\t' {
            end(&mut tokens, &mut word);
        } else if char == '\n' {
            end(&mut tokens, &mut word);
            tokens.push(Token::Op(";"));
        } else if char == '#' && word.is_none() {
            while index + 1 < text.len() && text[index + 1] != '\n' {
                index += 1;
            }
        } else if char == '\'' {
            let close = index_of(&text, '\'', index + 1)?;
            word.get_or_insert_default().extend(&text[index + 1..close]);
            index = close;
        } else if char == '"' {
            let mut value = String::new();
            let mut at = index + 1;
            while at < text.len() && text[at] != '"' {
                if text[at] == '\\' && at + 1 < text.len() {
                    at += 1;
                }
                value.push(text[at]);
                at += 1;
            }
            if at >= text.len() {
                return None;
            }
            word.get_or_insert_default().push_str(&value);
            index = at;
        } else if char == '\\' {
            if next == Some('\n') {
                index += 1;
            } else if let Some(next) = next {
                word.get_or_insert_default().push(next);
                index += 1;
            }
        } else if char == '$' && next == Some('(') {
            // A command's output in a word: kept as written.
            let mut depth = 0;
            let mut at = index;
            while at < text.len() {
                if text[at] == '(' {
                    depth += 1;
                } else if text[at] == ')' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                at += 1;
            }
            if at >= text.len() {
                return None;
            }
            word.get_or_insert_default().extend(&text[index..=at]);
            index = at;
        } else if char == '`' {
            let close = index_of(&text, '`', index + 1)?;
            word.get_or_insert_default().extend(&text[index..=close]);
            index = close;
        } else if char == '(' || char == ')' {
            return None;
        } else if char == '&' || char == '|' || char == ';' {
            end(&mut tokens, &mut word);
            match (char, next) {
                ('&', Some('&')) => {
                    tokens.push(Token::Op("&&"));
                    index += 1;
                }
                ('|', Some('|')) => {
                    tokens.push(Token::Op("||"));
                    index += 1;
                }
                ('|', Some('&')) => {
                    tokens.push(Token::Op("|&"));
                    index += 1;
                }
                (';', Some(';')) => {
                    tokens.push(Token::Op(";;"));
                    index += 1;
                }
                ('&', Some('>')) => {
                    tokens.push(Token::Op(">"));
                    index += 1;
                    if text.get(index + 1) == Some(&'>') {
                        index += 1;
                    }
                }
                ('&', _) => tokens.push(Token::Op("&")),
                ('|', _) => tokens.push(Token::Op("|")),
                _ => tokens.push(Token::Op(";")),
            }
        } else if char == '>' || char == '<' {
            // A file descriptor's number before it belongs to it: `2>&1`.
            if word
                .as_deref()
                .is_some_and(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_digit()))
            {
                word = None;
            }
            end(&mut tokens, &mut word);
            if char == '<' && next == Some('<') {
                return None;
            }
            let mut op = if char == '>' { ">" } else { "<" };
            if char == '>' && (next == Some('>') || next == Some('|')) {
                op = ">";
                index += 1;
            }
            if text.get(index + 1) == Some(&'&') {
                // `>&2`: to another descriptor, not a file.
                index += 1;
                while text
                    .get(index + 1)
                    .is_some_and(|&c| c.is_ascii_digit() || c == '-')
                {
                    index += 1;
                }
                index += 1;
                continue;
            }
            tokens.push(Token::Op(op));
        } else {
            word.get_or_insert_default().push(char);
        }
        index += 1;
    }
    end(&mut tokens, &mut word);
    Some(tokens)
}

#[derive(Default)]
struct Command {
    words: Vec<String>,
    writes: bool,
}

/// The line's commands: a list of pipelines (split at `;`, `&&`, `||` and
/// `&`), each a list of commands (split at `|`). A command writes if it
/// sends its output to a file other than /dev/null.
fn parse(text: &str) -> Option<Vec<Vec<Command>>> {
    let tokens = lex(text)?;
    let mut pipelines: Vec<Vec<Command>> = Vec::new();
    let mut pipeline: Vec<Command> = Vec::new();
    let mut command = Command::default();
    fn end_command(pipeline: &mut Vec<Command>, command: &mut Command) {
        let done = std::mem::take(command);
        if !done.words.is_empty() {
            pipeline.push(done);
        }
    }
    fn end_pipeline(
        pipelines: &mut Vec<Vec<Command>>,
        pipeline: &mut Vec<Command>,
        command: &mut Command,
    ) {
        end_command(pipeline, command);
        let done = std::mem::take(pipeline);
        if !done.is_empty() {
            pipelines.push(done);
        }
    }
    let mut index = 0;
    while index < tokens.len() {
        match &tokens[index] {
            Token::Word(value) => command.words.push(value.clone()),
            Token::Op("|" | "|&") => end_command(&mut pipeline, &mut command),
            Token::Op(op @ (">" | "<")) => {
                let Some(Token::Word(target)) = tokens.get(index + 1) else {
                    return None;
                };
                index += 1;
                if *op == ">" && target != "/dev/null" {
                    command.writes = true;
                }
            }
            Token::Op(_) => end_pipeline(&mut pipelines, &mut pipeline, &mut command),
        }
        index += 1;
    }
    end_pipeline(&mut pipelines, &mut pipeline, &mut command);
    Some(pipelines)
}

/// `NAME=value` before a command.
fn is_assignment(word: &str) -> bool {
    let mut chars = word.chars();
    if !chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
    {
        return false;
    }
    for c in chars {
        if c == '=' {
            return true;
        }
        if !(c.is_ascii_alphanumeric() || c == '_') {
            return false;
        }
    }
    false
}

/// A program's name without its path: `/usr/bin/grep` is `grep`.
fn program_name(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

/// A command's arguments that are not options: `-n 20` and the like are
/// skipped by `takes_value`, `--` ends the options.
fn operands(args: &[String], takes_value: impl Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    let mut options = true;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if options && arg == "--" {
            options = false;
        } else if options && arg.starts_with('-') && arg.len() > 1 {
            if !arg.contains('=') && takes_value(arg) {
                index += 1;
            }
        } else {
            found.push(arg.clone());
        }
        index += 1;
    }
    found
}

/// Commands that only pass their input on, shortened or sorted.
const FILTERS: &[&str] = &[
    "head", "tail", "grep", "egrep", "fgrep", "rg", "sort", "uniq", "wc", "cut", "nl", "less",
    "more", "cat", "tr", "column", "awk", "sed", "jq", "fold", "fmt", "tee",
];

fn value_flags(flags: &str) -> impl Fn(&str) -> bool + '_ {
    move |flag| flags.split(' ').any(|f| f == flag)
}

enum Action {
    Read(Vec<String>),
    Search { pattern: String, paths: Vec<String> },
    List(Option<String>),
    Edit(Vec<String>),
}

/// JS's `/^[-+]\d+$/`.
fn is_count(arg: &str) -> bool {
    let mut chars = arg.chars();
    matches!(chars.next(), Some('-' | '+'))
        && !chars.as_str().is_empty()
        && chars.all(|c| c.is_ascii_digit())
}

/// What one command does, if it is one this recognises.
fn action_of(words: &[String]) -> Option<Action> {
    let mut rest = words;
    while rest.len() > 1 && is_assignment(&rest[0]) {
        rest = &rest[1..];
    }
    let program = program_name(rest.first().map_or("", String::as_str));
    let args = rest.get(1..).unwrap_or(&[]);
    match program {
        "cat" | "nl" | "less" | "more" => {
            let paths = operands(args, value_flags("-b -s -w -v"));
            (!paths.is_empty() && !paths.iter().any(|path| path == "-"))
                .then_some(Action::Read(paths))
        }
        "bat" => {
            let paths = operands(
                args,
                value_flags("-r -l -H -m --line-range --language --highlight-line"),
            );
            (!paths.is_empty()).then_some(Action::Read(paths))
        }
        "head" | "tail" => {
            let kept: Vec<String> = args.iter().filter(|arg| !is_count(arg)).cloned().collect();
            let paths = operands(&kept, value_flags("-n -c --lines --bytes"));
            (!paths.is_empty()).then_some(Action::Read(paths))
        }
        "sed" => sed_action(args),
        "perl" => {
            // `perl -pi -e 's/a/b/' file`: an edit in place.
            let edits = args.iter().any(|arg| {
                arg.strip_prefix('-').is_some_and(|flags| {
                    flags
                        .chars()
                        .take_while(|c| c.is_ascii_alphabetic())
                        .any(|c| c == 'i')
                })
            });
            if !edits {
                return None;
            }
            let paths = operands(args, value_flags("-e -E -I -M -m"));
            (!paths.is_empty()).then_some(Action::Edit(paths))
        }
        "grep" | "egrep" | "fgrep" | "rg" | "ag" | "ack" => {
            let flags = if program == "rg" {
                "-e -f -g -t -T -A -B -C -m -M -j -r -E --glob --type --type-not --max-count --replace --context --after-context --before-context --encoding"
            } else {
                "-e -f -A -B -C -m -d -D --context --after-context --before-context --max-count --include --exclude --exclude-dir"
            };
            let explicit = args.iter().position(|arg| arg == "-e" || arg == "--regexp");
            let mut found = operands(args, value_flags(flags));
            let pattern = match explicit {
                Some(explicit) => args.get(explicit + 1).cloned(),
                None => (!found.is_empty()).then(|| found.remove(0)),
            };
            pattern.map(|pattern| Action::Search {
                pattern,
                paths: found,
            })
        }
        "ls" | "tree" => {
            let found = operands(
                args,
                value_flags(if program == "tree" {
                    "-L -I -P -o"
                } else {
                    "-I --ignore -w"
                }),
            );
            Some(Action::List(found.into_iter().next()))
        }
        "fd" => {
            let found = operands(
                args,
                value_flags("-e -t -E -d -x -X --extension --type --exclude"),
            );
            Some(Action::List(found.into_iter().nth(1)))
        }
        "find" => {
            let start = args.iter().position(|arg| arg.starts_with(['-', '(', '!']));
            let paths = &args[..start.unwrap_or(args.len())];
            Some(Action::List(paths.first().cloned()))
        }
        _ => None,
    }
}

/// `sed -n …` reads, `sed -i …` edits; anything else is neither.
fn sed_action(args: &[String]) -> Option<Action> {
    let mut in_place = false;
    let mut quiet = false;
    let mut script = false;
    let mut paths = Vec::new();
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "-i" || arg == "--in-place" {
            in_place = true;
            // BSD sed's suffix, a word of its own: `sed -i '' …`, `-i .bak`.
            if args
                .get(index + 1)
                .is_some_and(|next| next.is_empty() || next.starts_with('.'))
            {
                index += 1;
            }
        } else if arg.starts_with("--in-place=")
            || arg
                .strip_prefix("-i")
                .and_then(|rest| rest.chars().next())
                .is_some_and(|c| !matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
        {
            in_place = true;
        } else if arg == "-e" || arg == "-f" || arg == "--expression" {
            script = true;
            index += 1;
        } else if arg.strip_prefix('-').is_some_and(|flags| {
            !flags.is_empty() && flags.chars().all(|c| c.is_ascii_alphabetic())
        }) {
            if arg.contains('n') {
                quiet = true;
            }
            if arg.contains('i') {
                in_place = true;
            }
        } else if arg.starts_with('-') && arg.len() > 1 {
            if arg == "--quiet" || arg == "--silent" {
                quiet = true;
            }
        } else if !script {
            script = true;
        } else {
            paths.push(arg.clone());
        }
        index += 1;
    }
    if paths.is_empty() {
        return None;
    }
    if in_place {
        return Some(Action::Edit(paths));
    }
    quiet.then_some(Action::Read(paths))
}

fn unique(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .into_iter()
        .filter(|value| seen.insert(value.clone()))
        .collect()
}

/// JS's `String.prototype.trim`: Rust's whitespace and the BOM.
fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

/// What a shell command did, as a step's line says it, by the first of
/// these that holds:
///
/// - it reads files (`cat`, `head`, `tail`, `sed -n`, `nl`, `less`): a read
///   of them, "Read composer.tsx", "Read 3 files";
/// - it searches (`grep`, `rg`): a search for its pattern;
/// - it lists files (`ls`, `find`, `tree`): a listing of its folder;
/// - it edits files in place (`sed -i`, `perl -i`): an edit of them;
/// - it is one short command (no pipe, `;` or `&&`, 40 characters at most):
///   the command as it is, "Ran pnpm build";
/// - the agent described it: its description, as it is;
/// - else a script, "Ran a script".
///
/// A `cd somewhere &&` before it is left out (a listing with no folder of
/// its own lists that one). Reads, searches and listings may be piped into
/// filters (`| head -80`) and several of a kind joined (`cat a; head b`);
/// one that writes to a file is not a read. It reads the line as words and
/// operators, not as a shell would: anything it cannot read so (a heredoc,
/// a subshell) is not recognised.
pub fn describe_command(command: &str, description: Option<&str>) -> DescribedCommand {
    let mut text = js_trim(command);
    let mut folder: Option<String> = None;
    while let Some(found) = LEADING_CD.captures(text) {
        let target = &found[1];
        let target = target.strip_prefix(['"', '\'']).unwrap_or(target);
        let target = target.strip_suffix(['"', '\'']).unwrap_or(target);
        folder = Some(target.to_owned());
        text = &text[found[0].len()..];
    }
    let pipelines = parse(text);
    let actions: Option<Vec<Option<Action>>> = pipelines.as_ref().map(|pipelines| {
        pipelines
            .iter()
            .map(|pipeline| {
                let (first, piped) = pipeline.split_first()?;
                if pipeline.iter().any(|command| command.writes) {
                    return None;
                }
                let filtered = piped.iter().all(|command| {
                    FILTERS.contains(&program_name(
                        command.words.first().map_or("", String::as_str),
                    ))
                });
                if filtered {
                    action_of(&first.words)
                } else {
                    None
                }
            })
            .collect()
    });
    if let Some(actions) = &actions
        && let Some(Some(first)) = actions.first()
        && actions.iter().all(|action| {
            action
                .as_ref()
                .is_some_and(|action| discriminant(action) == discriminant(first))
        })
    {
        let all = actions.iter().flatten();
        let paths = |all: std::iter::Flatten<std::slice::Iter<'_, Option<Action>>>| {
            unique(all.flat_map(|action| match action {
                Action::Read(paths) | Action::Edit(paths) | Action::Search { paths, .. } => {
                    paths.clone()
                }
                Action::List(_) => Vec::new(),
            }))
        };
        return match first {
            Action::Read(_) => DescribedCommand::Read { paths: paths(all) },
            Action::Edit(_) => DescribedCommand::Edit { paths: paths(all) },
            Action::Search { pattern, .. } => DescribedCommand::Search {
                pattern: pattern.clone(),
                paths: paths(all),
            },
            Action::List(path) => DescribedCommand::List {
                path: path.clone().or(folder).unwrap_or_else(|| ".".to_owned()),
            },
        };
    }
    let single = pipelines
        .as_ref()
        .is_some_and(|pipelines| pipelines.len() == 1 && pipelines[0].len() == 1);
    let length = text.encode_utf16().count();
    if single && length > 0 && length <= SHORT_COMMAND {
        return DescribedCommand::Run {
            command: text.to_owned(),
        };
    }
    if let Some(described) = description.map(js_trim)
        && !described.is_empty()
    {
        return DescribedCommand::Described {
            description: described.to_owned(),
        };
    }
    DescribedCommand::Script
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(paths: &[&str]) -> DescribedCommand {
        DescribedCommand::Read {
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        }
    }

    fn edit(paths: &[&str]) -> DescribedCommand {
        DescribedCommand::Edit {
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        }
    }

    fn search(pattern: &str, paths: &[&str]) -> DescribedCommand {
        DescribedCommand::Search {
            pattern: pattern.to_owned(),
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        }
    }

    fn list(path: &str) -> DescribedCommand {
        DescribedCommand::List {
            path: path.to_owned(),
        }
    }

    fn run(command: &str) -> DescribedCommand {
        DescribedCommand::Run {
            command: command.to_owned(),
        }
    }

    fn described(description: &str) -> DescribedCommand {
        DescribedCommand::Described {
            description: description.to_owned(),
        }
    }

    fn d(command: &str) -> DescribedCommand {
        describe_command(command, None)
    }

    #[test]
    fn gallery_turn_source_helper() {
        assert_eq!(d("cat src/app.ts"), read(&["src/app.ts"]));
        assert_eq!(d("rg 'sample' src"), search("sample", &["src"]));
        assert_eq!(d("node check.js"), run("node check.js"));
    }

    #[test]
    fn reads() {
        assert_eq!(d("sed -n 100,180p src/app.tsx"), read(&["src/app.tsx"]));
        assert_eq!(
            d("cat a.ts b.ts; head -40 c.ts"),
            read(&["a.ts", "b.ts", "c.ts"])
        );
        assert_eq!(d("head -n 20 a.ts && tail -5 a.ts"), read(&["a.ts"]));
        assert_eq!(
            d("nl -ba src/app.tsx | sed -n 1,80p"),
            read(&["src/app.tsx"])
        );
        assert_eq!(d("tail -f log.txt"), read(&["log.txt"]));
        assert_eq!(d("bat -r 10:20 notes.md"), read(&["notes.md"]));
        assert_eq!(d(r#"cat "my file.md" 2>/dev/null"#), read(&["my file.md"]));
    }

    #[test]
    fn leading_cd_is_left_out() {
        assert_eq!(
            d("cd ~/code/app && cat package.json"),
            read(&["package.json"])
        );
        assert_eq!(d(r#"cd "/a b"; cd sub && pnpm build"#), run("pnpm build"));
    }

    #[test]
    fn searches() {
        assert_eq!(
            d(r#"grep -n "useSyncExternalStore" composer.tsx"#),
            search("useSyncExternalStore", &["composer.tsx"])
        );
        assert_eq!(
            d("rg -n -g '*.tsx' -C 2 ComposerSubmit src"),
            search("ComposerSubmit", &["src"])
        );
        assert_eq!(
            d("grep -rn -e foo -A 3 src lib | head"),
            search("foo", &["src", "lib"])
        );
        assert_eq!(d("rg TODO"), search("TODO", &[]));
    }

    #[test]
    fn listings() {
        assert_eq!(d("ls /tmp/build/out | head -80"), list("/tmp/build/out"));
        assert_eq!(d("find src -name '*.ts' -type f"), list("src"));
        assert_eq!(d("tree -L 2 docs"), list("docs"));
        assert_eq!(d("cd ~/code/app && ls -la"), list("~/code/app"));
        assert_eq!(d("ls"), list("."));
    }

    #[test]
    fn edits_in_place() {
        assert_eq!(
            d("sed -i '' 's/^import …/…/' src/stories/agent-turn.stories.tsx"),
            edit(&["src/stories/agent-turn.stories.tsx"])
        );
        assert_eq!(d("sed -i 's/a/b/g' a.ts b.ts"), edit(&["a.ts", "b.ts"]));
        assert_eq!(d("sed -i.bak -e 's/a/b/' a.ts"), edit(&["a.ts"]));
        assert_eq!(d("perl -pi -e 's/foo/bar/' x.py"), edit(&["x.py"]));
        assert_eq!(d("sed -i 's/a/b/' src/x.ts"), edit(&["src/x.ts"]));
    }

    #[test]
    fn short_command_as_it_is() {
        assert_eq!(d("pnpm build"), run("pnpm build"));
        assert_eq!(
            describe_command("  CI=1 pnpm test  ", Some("Run the tests")),
            run("CI=1 pnpm test")
        );
        // A redirect is not a second command.
        assert_eq!(d("pnpm lint 2>&1"), run("pnpm lint 2>&1"));
        // 40 UTF-16 units at most.
        let forty = format!("echo {}", "x".repeat(35));
        assert_eq!(d(&forty), run(&forty));
        let longer = format!("{forty}x");
        assert_eq!(d(&longer), DescribedCommand::Script);
    }

    #[test]
    fn else_the_description() {
        let line = "python3 scripts/codemod.py src/stories/agent-turn.stories.tsx codemods/one.py; grep -c x a";
        assert_eq!(
            describe_command(line, Some("Apply the edit script to the stories")),
            described("Apply the edit script to the stories")
        );
        // Piped, or chained: not short, however long.
        assert_eq!(
            describe_command("pnpm test | tail", Some("Run the tests")),
            described("Run the tests")
        );
        assert_eq!(
            describe_command("pnpm i && pnpm build", Some("Build")),
            described("Build")
        );
        // Too long to be shown as it is.
        assert_eq!(
            describe_command(
                "pnpm exec tsc -p tsconfig.app.json --noEmit --pretty false",
                Some("Type-check the app")
            ),
            described("Type-check the app")
        );
    }

    #[test]
    fn else_a_script() {
        assert_eq!(
            d("for f in composer-select composer-queue; do pnpm lint $f; done"),
            DescribedCommand::Script
        );
        assert_eq!(
            describe_command("python3 - <<'E'\nprint(1)\nE", Some("  ")),
            DescribedCommand::Script
        );
        // A heredoc is not a read.
        assert_eq!(
            d("cat <<'EOF'\nhello from sam\nEOF"),
            DescribedCommand::Script
        );
    }

    #[test]
    fn not_a_read() {
        assert_eq!(
            describe_command("cat a.ts > b.ts", Some("Copy a.ts")),
            run("cat a.ts > b.ts")
        );
        assert_eq!(
            describe_command(
                "cat src/one.ts src/two.ts >> build/all.ts",
                Some("Join them")
            ),
            described("Join them")
        );
        assert_eq!(
            describe_command("cat a.ts | python3 x.py", Some("Check")),
            described("Check")
        );
        // A read and a search together are neither.
        assert_eq!(
            describe_command("cat a.ts; grep b c.ts", Some("Look")),
            described("Look")
        );
        // sed that prints everything is not a read: a short command.
        assert_eq!(
            describe_command("sed 's/a/b/' a.ts", Some("Preview")),
            run("sed 's/a/b/' a.ts")
        );
    }

    #[test]
    fn kinds() {
        assert_eq!(read(&[]).kind(), "read");
        assert_eq!(search("x", &[]).kind(), "search");
        assert_eq!(list(".").kind(), "list");
        assert_eq!(edit(&[]).kind(), "edit");
        assert_eq!(run("ls").kind(), "run");
        assert_eq!(described("x").kind(), "described");
        assert_eq!(DescribedCommand::Script.kind(), "script");
    }
}
