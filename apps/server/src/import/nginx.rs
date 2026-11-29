//! Reads nginx redirect configs into domain records (`apexssl import nginx`).
//!
//! This is not a general nginx parser. It reads the `*.conf` files at the top of a directory,
//! the shape nginx includes from `conf.d/redirects/*.conf`, and supports:
//!
//! - `server` blocks with `server_name` (plain names, apex and `www`) and `listen` (`ssl` or
//!   port 443 is https, anything else http, no `listen` is http).
//! - `return <code> <url>` and `return <url>` (302) at server level, in certbot's
//!   `if ($host = <name>) { return ...; }` and in `location / { ... }`. A server-level `return`
//!   with a status but no URL (certbot's `return 404`) answers the names no `if` took.
//! - Targets: an absolute URL, optionally followed by `$request_uri` (keep path and query),
//!   `$uri` or `$document_uri` (keep path), `$is_args$args` or `?$args` (keep query), with
//!   `$host`, `$http_host` and `$server_name` filled in per name. A target of exactly
//!   `https://$host$request_uri` is the http to https hop on the same host: ApexSSL answers in
//!   one hop, so the name takes its https answer.
//! - A map variable as the target: `map $uri $target { default <url>; "<key>" "<url>"; }`,
//!   with `include`d map files. String keys become exact rules, `~` and `~*` keys regex rules
//!   in file order (captures as `$1` or `$name`), `default` the domain default. The map may
//!   read `$uri` directly or through a map that only trims trailing slashes (`~^(?<x>.+?)/+$
//!   $x; default $uri;`), which the engine's normalization already does.
//! - `include` anywhere, also with `*`, `?` and `[...]` in the file name. Only files inside
//!   the import directory are read: an absolute path resolves when it starts with the
//!   directory, or when one of its components has the directory's own name (a copy named
//!   `redirects` of `/etc/nginx/conf.d/redirects`).
//!
//! ApexSSL answers http and https the same, so a name whose two answers differ is refused.
//! Names whose `www.` twin has the same answer become one record with `include_www`.
//!
//! Ignored on purpose: TLS and `listen` options, `limit_req`, logging, `add_header` (a redirect
//! has no content to protect), the `/.well-known/acme-challenge/` location (Caddy answers it)
//! and the map hash sizes. Everything else is reported with its file and line: inside a
//! server block or a map it refuses the names that use it, elsewhere it is a note.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Component, Path, PathBuf};

use apexssl_engine::{DomainRecord, RuleKind, RuleRecord, clean_domain, validate_domain};
use uuid::Uuid;

use crate::domains::{api as domains, name};

/// Includes deeper than this are refused, so an include loop ends.
const MAX_INCLUDE_DEPTH: usize = 16;

/// What a directory of nginx configs describes.
#[derive(Debug, Default)]
pub struct Import {
    /// Sorted by name.
    pub domains: Vec<Domain>,
    /// Names that cannot be imported, sorted by name.
    pub refused: Vec<Refused>,
    /// Skipped constructs that refuse no name.
    pub notes: Vec<Problem>,
}

/// A domain record that passed the engine's cleanup and validation. Ids are nil.
#[derive(Debug)]
pub struct Domain {
    pub record: DomainRecord,
    /// The server block it came from.
    pub at: Origin,
}

#[derive(Debug)]
pub struct Refused {
    pub name: String,
    pub problems: Vec<Problem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub at: Origin,
    pub message: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.at, self.message)
    }
}

/// A file, relative to the import directory, and a line in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    pub file: PathBuf,
    pub line: usize,
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.file.display(), self.line)
    }
}

fn problem(at: &Origin, message: impl Into<String>) -> Problem {
    Problem {
        at: at.clone(),
        message: message.into(),
    }
}

impl Import {
    /// Refuses the host of `public_url`, the admin host, which cannot redirect.
    pub fn refuse_admin_host(&mut self, public_url: &str) {
        let (admin, rest) = std::mem::take(&mut self.domains)
            .into_iter()
            .partition(|d| domains::is_admin_host(public_url, &d.record.name));
        self.domains = rest;
        for domain in admin {
            self.refused.push(Refused {
                problems: vec![problem(&domain.at, domains::ADMIN_HOST_REFUSED)],
                name: domain.record.name,
            });
        }
        self.refused.sort_by(|a, b| a.name.cmp(&b.name));
    }
}

/// Reads every `*.conf` file at the top of `dir`, or `dir` itself when it is a file.
pub fn read(dir: &Path) -> std::io::Result<Import> {
    // Absolute first, so a bare file name still has its directory as parent.
    let dir = std::path::absolute(dir)?;
    let (root, files) = if dir.is_file() {
        let root = dir.parent().unwrap_or(Path::new("/")).to_owned();
        (root, vec![dir])
    } else {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_file() && path.extension().is_some_and(|e| e == "conf"))
            .collect();
        files.sort();
        (dir, files)
    };
    let reader = Reader { root };
    let mut config = Config::default();
    for file in files {
        match reader.parse_file(&file, 0) {
            Ok(directives) => config.read_top(directives),
            Err(problem) => config.notes.push(problem),
        }
    }
    Ok(config.finish())
}

// ---------------------------------------------------------------------------------------------
// Syntax: tokens, directives and includes.

#[derive(Debug, Clone)]
struct Directive {
    name: String,
    args: Vec<String>,
    block: Option<Vec<Directive>>,
    at: Origin,
    /// Set on an `include` that was not read, with the reason.
    unread: Option<String>,
}

enum Token {
    Word(String, usize),
    Semicolon(usize),
    Open(usize),
    Close(usize),
}

/// Splits nginx config text into tokens. `#` starts a comment at the start of a word, quotes
/// group a word, and a backslash escapes the next character.
fn tokenize(text: &str) -> Result<Vec<Token>, (usize, String)> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    let mut line = 1;
    let mut word: Option<(String, usize)> = None;
    let unescape = |c: char| match c {
        'n' => Some('\n'),
        't' => Some('\t'),
        'r' => Some('\r'),
        '"' | '\'' | '\\' => Some(c),
        _ => None,
    };
    while let Some(c) = chars.next() {
        match c {
            '\n' | ' ' | '\t' | '\r' => {
                if let Some((text, at)) = word.take() {
                    tokens.push(Token::Word(text, at));
                }
                if c == '\n' {
                    line += 1;
                }
            }
            '#' if word.is_none() => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        line += 1;
                        break;
                    }
                }
            }
            ';' | '{' | '}' => {
                // `${name}` inside a word.
                if c == '{' && word.as_ref().is_some_and(|(text, _)| text.ends_with('$')) {
                    let (text, _) = word.as_mut().expect("checked");
                    text.push('{');
                    for c in chars.by_ref() {
                        text.push(c);
                        if c == '}' {
                            break;
                        }
                    }
                    continue;
                }
                if let Some((text, at)) = word.take() {
                    tokens.push(Token::Word(text, at));
                }
                tokens.push(match c {
                    ';' => Token::Semicolon(line),
                    '{' => Token::Open(line),
                    _ => Token::Close(line),
                });
            }
            '"' | '\'' if word.is_none() => {
                let start = line;
                let mut text = String::new();
                loop {
                    match chars.next() {
                        None => return Err((start, "unterminated quote".into())),
                        Some(q) if q == c => break,
                        Some('\\') => match chars.next() {
                            Some(next) => match unescape(next) {
                                Some(plain) => text.push(plain),
                                None => {
                                    text.push('\\');
                                    text.push(next);
                                }
                            },
                            None => return Err((start, "unterminated quote".into())),
                        },
                        Some(other) => {
                            if other == '\n' {
                                line += 1;
                            }
                            text.push(other);
                        }
                    }
                }
                tokens.push(Token::Word(text, start));
            }
            _ => {
                let (text, _) = word.get_or_insert_with(|| (String::new(), line));
                if c == '\\'
                    && let Some(&next) = chars.peek()
                {
                    chars.next();
                    match unescape(next) {
                        Some(plain) => text.push(plain),
                        None => {
                            text.push('\\');
                            text.push(next);
                        }
                    }
                } else {
                    text.push(c);
                }
            }
        }
    }
    if let Some((text, at)) = word {
        tokens.push(Token::Word(text, at));
    }
    Ok(tokens)
}

struct Reader {
    /// The import directory, absolute.
    root: PathBuf,
}

impl Reader {
    fn origin(&self, file: &Path, line: usize) -> Origin {
        let file = std::path::absolute(file).unwrap_or_else(|_| file.to_owned());
        let file = file.strip_prefix(&self.root).unwrap_or(&file).to_owned();
        Origin { file, line }
    }

    fn parse_file(&self, file: &Path, depth: usize) -> Result<Vec<Directive>, Problem> {
        let at = |line| self.origin(file, line);
        let text = std::fs::read(file).map_err(|error| problem(&at(0), error.to_string()))?;
        let text = String::from_utf8(text).map_err(|_| problem(&at(0), "the file is not UTF-8"))?;
        let tokens = tokenize(&text).map_err(|(line, message)| problem(&at(line), message))?;
        let mut tokens = tokens.into_iter().peekable();
        let directives = self.parse_block(file, &mut tokens, depth, false)?;
        Ok(directives)
    }

    fn parse_block(
        &self,
        file: &Path,
        tokens: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
        depth: usize,
        nested: bool,
    ) -> Result<Vec<Directive>, Problem> {
        let at = |line| self.origin(file, line);
        let mut directives = Vec::new();
        loop {
            let (name, line) = match tokens.next() {
                None if nested => return Err(problem(&at(0), "a block is not closed")),
                None => return Ok(directives),
                Some(Token::Close(_)) if nested => return Ok(directives),
                Some(Token::Close(line)) => return Err(problem(&at(line), "unexpected }")),
                Some(Token::Semicolon(line) | Token::Open(line)) => {
                    return Err(problem(&at(line), "a directive without a name"));
                }
                Some(Token::Word(name, line)) => (name, line),
            };
            let mut args = Vec::new();
            let block = loop {
                match tokens.next() {
                    Some(Token::Word(arg, _)) => args.push(arg),
                    Some(Token::Semicolon(_)) => break None,
                    Some(Token::Open(_)) => {
                        break Some(self.parse_block(file, tokens, depth, true)?);
                    }
                    Some(Token::Close(l)) => {
                        return Err(problem(&at(l), format!("`{name}` is missing its ;")));
                    }
                    None => return Err(problem(&at(line), format!("`{name}` is missing its ;"))),
                }
            };
            let directive = Directive {
                name,
                args,
                block,
                at: at(line),
                unread: None,
            };
            if directive.name == "include" && directive.block.is_none() {
                directives.extend(self.include(directive, depth));
            } else {
                directives.push(directive);
            }
        }
    }

    /// The directives of the included files, or the `include` itself marked as unread.
    fn include(&self, mut directive: Directive, depth: usize) -> Vec<Directive> {
        let unread = match (&directive.args[..], depth) {
            (_, MAX_INCLUDE_DEPTH..) => "includes are nested too deep".to_owned(),
            ([pattern], _) => match self.resolve(pattern) {
                Some(files) => {
                    let mut included = Vec::new();
                    for file in files {
                        match self.parse_file(&file, depth + 1) {
                            Ok(directives) => included.extend(directives),
                            Err(problem) => {
                                directive.unread = Some(problem.to_string());
                                return vec![directive];
                            }
                        }
                    }
                    return included;
                }
                None => format!("{pattern} is not in the import directory"),
            },
            _ => "include takes one path".to_owned(),
        };
        directive.unread = Some(unread);
        vec![directive]
    }

    /// The files an include names inside the import directory, sorted. A wildcard pattern that
    /// matches no file gives none, as in nginx. None when the file is not in the directory.
    fn resolve(&self, pattern: &str) -> Option<Vec<PathBuf>> {
        let path = Path::new(pattern);
        let parts: Vec<Component> = path.components().collect();
        let base = self.root.file_name();
        let inside: PathBuf = if let Ok(rest) = path.strip_prefix(&self.root) {
            rest.to_owned()
        } else if let Some(at) = parts
            .iter()
            .rposition(|part| Some(part.as_os_str()) == base)
        {
            parts[at + 1..].iter().collect()
        } else if path.is_relative() {
            path.to_owned()
        } else {
            return None;
        };
        if inside
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return None;
        }
        let file_name = inside.file_name()?.to_str()?;
        let parent = inside.parent().unwrap_or(Path::new(""));
        if parent.to_str().is_none_or(has_wildcard) {
            return None;
        }
        let dir = self.root.join(parent);
        if !has_wildcard(file_name) {
            let file = dir.join(file_name);
            return file.is_file().then(|| vec![file]);
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Some(Vec::new());
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|file| {
                file.is_file()
                    && file
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| wildcard_match(file_name, name))
            })
            .collect();
        files.sort();
        Some(files)
    }
}

fn has_wildcard(text: &str) -> bool {
    text.contains(['*', '?', '['])
}

/// Shell-style matching of one file name: `*`, `?` and `[...]` with ranges and `!` or `^`.
fn wildcard_match(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    fn go(p: &[char], n: &[char]) -> bool {
        match p.first() {
            None => n.is_empty(),
            Some('*') => (0..=n.len()).any(|skip| go(&p[1..], &n[skip..])),
            Some('?') => !n.is_empty() && go(&p[1..], &n[1..]),
            Some('[') => {
                let Some(close) = p.iter().skip(2).position(|&c| c == ']').map(|i| i + 2) else {
                    return n.first() == Some(&'[') && go(&p[1..], &n[1..]);
                };
                let Some(&c) = n.first() else {
                    return false;
                };
                let (negate, set) = match p[1] {
                    '!' | '^' => (true, &p[2..close]),
                    _ => (false, &p[1..close]),
                };
                let mut hit = false;
                let mut i = 0;
                while i < set.len() {
                    if i + 2 < set.len() && set[i + 1] == '-' {
                        hit |= (set[i]..=set[i + 2]).contains(&c);
                        i += 3;
                    } else {
                        hit |= set[i] == c;
                        i += 1;
                    }
                }
                hit != negate && go(&p[close + 1..], &n[1..])
            }
            Some(&c) => n.first() == Some(&c) && go(&p[1..], &n[1..]),
        }
    }
    go(&p, &n)
}

// ---------------------------------------------------------------------------------------------
// Meaning: maps, servers and the answer of each name.

/// Directives that do not change which redirect a server answers with.
fn ignored(name: &str) -> bool {
    name.starts_with("ssl_")
        || matches!(
            name,
            "http2"
                | "limit_req"
                | "limit_conn"
                | "add_header"
                | "access_log"
                | "error_log"
                | "root"
                | "index"
                | "charset"
                | "server_tokens"
                | "keepalive_timeout"
        )
}

#[derive(Debug, Default)]
struct Map {
    source: String,
    default: Option<(String, Origin)>,
    exact: Vec<(String, String, Origin)>,
    /// Pattern, case-insensitive, value.
    regex: Vec<(String, bool, String, Origin)>,
    problems: Vec<Problem>,
}

impl Map {
    fn read(source: String, entries: Vec<Directive>) -> Self {
        let mut map = Self {
            source,
            ..Self::default()
        };
        for entry in entries {
            if let Some(reason) = &entry.unread {
                map.problems.push(problem(&entry.at, reason.clone()));
                continue;
            }
            let value = match (&entry.args[..], &entry.block) {
                ([], None) if entry.name == "volatile" => continue,
                ([value], None) => value.clone(),
                _ => {
                    map.problems.push(problem(
                        &entry.at,
                        format!("map entry `{}` is not `key value;`", entry.name),
                    ));
                    continue;
                }
            };
            let key = entry.name;
            if key == "default" {
                map.default = Some((value, entry.at));
            } else if key == "hostnames" {
                map.problems
                    .push(problem(&entry.at, "map `hostnames` is not supported"));
            } else if let Some(pattern) = key.strip_prefix("~*") {
                map.regex.push((pattern.to_owned(), true, value, entry.at));
            } else if let Some(pattern) = key.strip_prefix('~') {
                map.regex.push((pattern.to_owned(), false, value, entry.at));
            } else {
                let key = key.strip_prefix('\\').map_or(key.clone(), str::to_owned);
                map.exact.push((key, value, entry.at));
            }
        }
        map
    }

    /// Whether this map only trims trailing slashes from the path, like
    /// `~^(?<p>.+?)/+$ $p; default $uri;`.
    fn trims_slashes(&self) -> bool {
        let [(pattern, false, value, _)] = &self.regex[..] else {
            return false;
        };
        let default_is_source = self
            .default
            .as_ref()
            .is_some_and(|(default, _)| *default == self.source || default == "$uri");
        if !self.exact.is_empty() || !default_is_source || !self.problems.is_empty() {
            return false;
        }
        let Some(rest) = pattern.strip_prefix("^(") else {
            return false;
        };
        let (group, rest) = match rest.strip_prefix("?<").or_else(|| rest.strip_prefix("?P<")) {
            Some(named) => match named.split_once('>') {
                Some((name, rest)) => (name.to_owned(), rest),
                None => return false,
            },
            None => ("1".to_owned(), rest),
        };
        let body = rest
            .strip_suffix("/+$")
            .or_else(|| rest.strip_suffix("/$"))
            .and_then(|rest| rest.strip_suffix(')'));
        matches!(body, Some(".+?" | ".+"))
            && (*value == format!("${group}") || *value == format!("${{{group}}}"))
    }
}

#[derive(Debug, Clone)]
enum Step {
    /// `if ($host = <name>) { return ...; }`
    If(String, Return),
    Return(Return),
}

#[derive(Debug, Clone)]
struct Return {
    status: u16,
    target: Option<String>,
    at: Origin,
}

#[derive(Debug)]
struct Server {
    names: Vec<String>,
    http: bool,
    https: bool,
    steps: Vec<Step>,
    root: Option<Return>,
    problems: Vec<Problem>,
    at: Origin,
}

impl Server {
    fn read(block: Vec<Directive>, at: Origin, notes: &mut Vec<Problem>) -> Self {
        let mut server = Server {
            names: Vec::new(),
            http: false,
            https: false,
            steps: Vec::new(),
            root: None,
            problems: Vec::new(),
            at,
        };
        let mut listens = false;
        for directive in block {
            if let Some(reason) = &directive.unread {
                notes.push(problem(&directive.at, format!("include skipped: {reason}")));
                continue;
            }
            if directive.name == "location" {
                server.read_location(directive);
                continue;
            }
            let d = &directive;
            match d.name.as_str() {
                "server_name" => {
                    for name in &d.args {
                        if name.is_empty()
                            || name == "_"
                            || name.starts_with(['~', '*', '.'])
                            || name.ends_with('*')
                        {
                            server.problems.push(problem(
                                &d.at,
                                format!("server_name `{name}` is not a plain name"),
                            ));
                        } else {
                            server.names.push(name.to_ascii_lowercase());
                        }
                    }
                }
                "listen" => {
                    listens = true;
                    let https = d.args.iter().any(|arg| {
                        arg == "ssl" || arg == "443" || arg.ends_with(":443") || arg == "quic"
                    });
                    if https {
                        server.https = true;
                    } else {
                        server.http = true;
                    }
                }
                "return" => match read_return(d) {
                    Ok(answer) => server.steps.push(Step::Return(answer)),
                    Err(p) => server.problems.push(p),
                },
                "if" => match read_if(d) {
                    Ok((host, answer)) => server.steps.push(Step::If(host, answer)),
                    Err(p) => server.problems.push(p),
                },
                name if ignored(name) => {}
                name => server.problems.push(problem(
                    &d.at,
                    format!("`{name}` is not supported in a server"),
                )),
            }
        }
        if !listens {
            server.http = true;
        }
        server
    }

    fn read_location(&mut self, location: Directive) {
        let at = &location.at;
        let args: Vec<&str> = location.args.iter().map(String::as_str).collect();
        let path = match &args[..] {
            [path] | ["^~", path] => *path,
            _ => {
                let args = args.join(" ");
                self.problems.push(problem(
                    at,
                    format!("location `{args}` is not supported, only `/`"),
                ));
                return;
            }
        };
        if path.starts_with("/.well-known/acme-challenge") {
            return;
        }
        if path != "/" {
            self.problems.push(problem(
                at,
                format!("location `{path}` is not supported, only `/`"),
            ));
            return;
        }
        for d in location.block.unwrap_or_default() {
            match d.name.as_str() {
                "return" if self.root.is_none() => match read_return(&d) {
                    Ok(answer) => self.root = Some(answer),
                    Err(p) => self.problems.push(p),
                },
                name if ignored(name) && d.unread.is_none() => {}
                name => self.problems.push(problem(
                    &d.at,
                    format!("`{name}` is not supported in location /"),
                )),
            }
        }
    }

    /// The `return` that answers `/` for `host` over this server.
    fn answer_for(&self, host: &str) -> Option<&Return> {
        for step in &self.steps {
            match step {
                Step::If(name, answer) if name == host => return Some(answer),
                Step::If(..) => {}
                Step::Return(answer) => return Some(answer),
            }
        }
        self.root.as_ref()
    }
}

fn read_return(d: &Directive) -> Result<Return, Problem> {
    let status = |text: &str| {
        text.parse::<u16>()
            .map_err(|_| problem(&d.at, format!("return `{text}` is no status")))
    };
    let (status, target) = match &d.args[..] {
        [one] if one.parse::<u16>().is_ok() => (status(one)?, None),
        [url] => (302, Some(url.clone())),
        [code, url] => (status(code)?, Some(url.clone())),
        _ => return Err(problem(&d.at, "return takes a status and a URL")),
    };
    let redirect = matches!(status, 301 | 302 | 303 | 307 | 308);
    Ok(Return {
        status,
        target: target.filter(|_| redirect),
        at: d.at.clone(),
    })
}

/// certbot's `if ($host = <name>) { return ...; }`.
fn read_if(d: &Directive) -> Result<(String, Return), Problem> {
    let condition = d.args.join(" ");
    let host = condition
        .strip_prefix('(')
        .and_then(|c| c.strip_suffix(')'))
        .and_then(|c| c.trim().strip_prefix("$host"))
        .and_then(|c| c.trim_start().strip_prefix('='))
        .map(|host| host.trim().trim_matches(['"', '\'']).to_ascii_lowercase());
    let block = d.block.as_deref().unwrap_or_default();
    match (host, block) {
        (Some(host), [only]) if only.name == "return" => Ok((host, read_return(only)?)),
        _ => Err(problem(
            &d.at,
            format!(
                "`if {condition}` is not supported, only `if ($host = <name>) {{ return ...; }}`"
            ),
        )),
    }
}

/// What one name answers over one server.
#[derive(Debug, Clone, PartialEq)]
enum Answer {
    /// http to https on the same host, path and query kept.
    Upgrade,
    /// A status without a redirect, like certbot's `return 404`.
    Status(u16),
    Redirect(Plan),
}

/// A domain record's default and rules, before it has a name.
#[derive(Debug, Clone, PartialEq)]
struct Plan {
    status: u16,
    default_target: String,
    keep_path: bool,
    keep_query: bool,
    rules: Vec<PlanRule>,
}

#[derive(Debug, Clone, PartialEq)]
struct PlanRule {
    kind: RuleKind,
    source: String,
    target: String,
    at: Origin,
}

#[derive(Default)]
struct Config {
    maps: HashMap<String, Map>,
    servers: Vec<Server>,
    notes: Vec<Problem>,
}

/// A target split into text and `$variables`.
#[derive(Debug, Clone, PartialEq)]
enum Part {
    Text(String),
    Var(String),
}

fn split_vars(target: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut rest = target;
    while let Some(at) = rest.find('$') {
        text.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let (name, next) = if let Some(braced) = after.strip_prefix('{') {
            match braced.split_once('}') {
                Some((name, next)) => (name, next),
                None => ("", after),
            }
        } else {
            let end = after
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(after.len());
            (&after[..end], &after[end..])
        };
        if name.is_empty() {
            text.push('$');
        } else {
            if !text.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut text)));
            }
            parts.push(Part::Var(name.to_owned()));
        }
        rest = next;
    }
    text.push_str(rest);
    if !text.is_empty() {
        parts.push(Part::Text(text));
    }
    parts
}

impl Config {
    fn read_top(&mut self, directives: Vec<Directive>) {
        for d in directives {
            if let Some(reason) = &d.unread {
                self.notes
                    .push(problem(&d.at, format!("include skipped: {reason}")));
                continue;
            }
            match (d.name.as_str(), &d.args[..]) {
                ("server", []) => {
                    let server = Server::read(d.block.unwrap_or_default(), d.at, &mut self.notes);
                    self.servers.push(server);
                }
                ("map", [source, target]) => {
                    let target = target.trim_start_matches('$').to_owned();
                    let map = Map::read(source.clone(), d.block.unwrap_or_default());
                    if self.maps.insert(target.clone(), map).is_some() {
                        self.notes
                            .push(problem(&d.at, format!("map ${target} is defined twice")));
                    }
                }
                ("map_hash_bucket_size" | "map_hash_max_size", _) => {}
                (name, _) => self.notes.push(problem(
                    &d.at,
                    format!("`{name}` is not used for redirects, skipped"),
                )),
            }
        }
    }

    /// Whether `$var` holds the request path as the engine matches it.
    fn is_path(&self, var: &str) -> bool {
        match var.trim_start_matches('$') {
            "uri" | "document_uri" => true,
            name => self
                .maps
                .get(name)
                .is_some_and(|map| map.trims_slashes() && self.is_path(&map.source)),
        }
    }

    /// The answer of a server's `return` for one of its names.
    fn answer(&self, server: &Server, host: &str, answer: &Return) -> Result<Answer, Vec<Problem>> {
        let at = &answer.at;
        let Some(target) = &answer.target else {
            return Ok(Answer::Status(answer.status));
        };
        let fail = |message: String| Err(vec![problem(at, message)]);
        let mut parts: Vec<Part> = Vec::new();
        for part in split_vars(target) {
            let part = match part {
                Part::Var(name) if name == "host" || name == "http_host" => {
                    Part::Text(host.to_owned())
                }
                Part::Var(name) if name == "server_name" => {
                    Part::Text(server.names.first().cloned().unwrap_or_default())
                }
                part => part,
            };
            match (parts.last_mut(), part) {
                (Some(Part::Text(text)), Part::Text(more)) => text.push_str(&more),
                (_, part) => parts.push(part),
            }
        }

        // The path and query suffix.
        let var = |part: Option<&Part>, names: &[&str]| matches!(part, Some(Part::Var(name)) if names.contains(&name.as_str()));
        let args = ["args", "query_string"];
        let path = ["uri", "document_uri"];
        let (mut keep_path, mut keep_query) = (false, false);
        if var(parts.last(), &["request_uri"]) {
            parts.pop();
            (keep_path, keep_query) = (true, true);
        } else {
            if var(parts.last(), &args) {
                let before = parts.len().checked_sub(2).and_then(|i| parts.get(i));
                if var(before, &["is_args"]) {
                    parts.truncate(parts.len() - 2);
                    keep_query = true;
                } else if matches!(before, Some(Part::Text(text)) if text.ends_with('?')) {
                    parts.pop();
                    if let Some(Part::Text(text)) = parts.last_mut() {
                        text.pop();
                        if text.is_empty() {
                            parts.pop();
                        }
                    }
                    keep_query = true;
                }
            }
            if var(parts.last(), &path) {
                parts.pop();
                keep_path = true;
            }
        }

        match &parts[..] {
            [Part::Text(url)] => {
                if !url.contains("://") {
                    return fail(format!("the target `{target}` is not an absolute URL"));
                }
                let own = format!("https://{host}");
                if keep_path && keep_query && url.eq_ignore_ascii_case(&own) {
                    return Ok(Answer::Upgrade);
                }
                Ok(Answer::Redirect(Plan {
                    status: answer.status,
                    default_target: url.clone(),
                    keep_path,
                    keep_query,
                    rules: Vec::new(),
                }))
            }
            [Part::Var(name)] if self.maps.contains_key(name) => {
                if keep_path {
                    return fail(format!("the path after map ${name} is not supported"));
                }
                self.map_plan(name, answer.status, keep_query)
                    .map(Answer::Redirect)
            }
            _ => {
                let vars: Vec<String> = parts
                    .iter()
                    .filter_map(|part| match part {
                        Part::Var(name) => Some(format!("${name}")),
                        Part::Text(_) => None,
                    })
                    .collect();
                if vars.is_empty() {
                    fail(format!("the target `{target}` is not supported"))
                } else {
                    fail(format!(
                        "{} in the target `{target}` is not supported",
                        vars.join(", ")
                    ))
                }
            }
        }
    }

    fn map_plan(&self, name: &str, status: u16, keep_query: bool) -> Result<Plan, Vec<Problem>> {
        let map = &self.maps[name];
        let mut problems = map.problems.clone();
        let Some((default, default_at)) = &map.default else {
            let at = map
                .exact
                .first()
                .map(|e| e.2.clone())
                .unwrap_or_else(|| Origin {
                    file: PathBuf::new(),
                    line: 0,
                });
            problems.push(problem(&at, format!("map ${name} has no default")));
            return Err(problems);
        };
        if !self.is_path(&map.source) {
            problems.push(problem(
                default_at,
                format!(
                    "map ${name} reads {}, only $uri or a map that trims its slashes",
                    map.source
                ),
            ));
        }
        if default.contains('$') {
            problems.push(problem(
                default_at,
                format!("variables in the default of map ${name} are not supported"),
            ));
        }
        let mut rules = Vec::new();
        for (key, value, at) in &map.exact {
            if value.contains('$') {
                problems.push(problem(at, "variables in a map value are not supported"));
            }
            rules.push(PlanRule {
                kind: RuleKind::Exact,
                source: key.clone(),
                target: value.clone(),
                at: at.clone(),
            });
        }
        for (pattern, case_insensitive, value, at) in &map.regex {
            match regex_rule(pattern, *case_insensitive, value) {
                Ok((source, target)) => rules.push(PlanRule {
                    kind: RuleKind::Regex,
                    source,
                    target,
                    at: at.clone(),
                }),
                Err(message) => problems.push(problem(at, message)),
            }
        }
        if !problems.is_empty() {
            return Err(problems);
        }
        Ok(Plan {
            status,
            default_target: default.clone(),
            keep_path: false,
            keep_query,
            rules,
        })
    }

    fn finish(mut self) -> Import {
        // Every name's answer per scheme, and the server block that gave it.
        type Slot = Option<(Result<Answer, Vec<Problem>>, Origin)>;
        let mut hosts: BTreeMap<String, [Slot; 2]> = BTreeMap::new();
        let mut problems: BTreeMap<String, Vec<Problem>> = BTreeMap::new();
        for server in &self.servers {
            if server.names.is_empty() {
                self.notes.extend(server.problems.iter().cloned());
                self.notes.push(problem(
                    &server.at,
                    "a server block without a name, skipped",
                ));
            }
            for host in &server.names {
                let answer = if !server.problems.is_empty() {
                    Err(server.problems.clone())
                } else {
                    match server.answer_for(host) {
                        Some(answer) => self.answer(server, host, answer),
                        None => Err(vec![problem(&server.at, "no return answers /")]),
                    }
                };
                let slots = hosts.entry(host.clone()).or_default();
                let schemes = [(server.http, 0), (server.https, 1)];
                for (_, i) in schemes.into_iter().filter(|(on, _)| *on) {
                    if slots[i].is_some() {
                        let scheme = if i == 0 { "http" } else { "https" };
                        problems.entry(host.clone()).or_default().push(problem(
                            &server.at,
                            format!("a second server block answers {host} on {scheme}"),
                        ));
                    } else {
                        slots[i] = Some((answer.clone(), server.at.clone()));
                    }
                }
            }
        }

        let mut plans: BTreeMap<String, (Plan, Origin)> = BTreeMap::new();
        for (host, [http, https]) in hosts {
            let mut fail = |p: Vec<Problem>| problems.entry(host.clone()).or_default().extend(p);
            let (http, https) = match (http, https) {
                (Some((Err(p), _)), _) | (_, Some((Err(p), _))) => {
                    fail(p);
                    continue;
                }
                (http, https) => (
                    http.map(|(a, at)| (a.expect("checked"), at)),
                    https.map(|(a, at)| (a.expect("checked"), at)),
                ),
            };
            let chosen = match (http, https) {
                (_, Some((Answer::Upgrade, at))) => Err(problem(&at, "https redirects to itself")),
                (Some((Answer::Upgrade, at)), None) => Err(problem(
                    &at,
                    "http goes to https on the same host, and no server block answers https",
                )),
                (Some((Answer::Upgrade, _)), Some((Answer::Redirect(plan), at)))
                | (None, Some((Answer::Redirect(plan), at)))
                | (Some((Answer::Redirect(plan), at)), None) => Ok((plan, at)),
                (Some((Answer::Redirect(a), at)), Some((Answer::Redirect(b), b_at))) => {
                    if a == b {
                        Ok((a, at))
                    } else {
                        Err(problem(
                            &b_at,
                            format!("{host} answers differently on http ({at}) and https"),
                        ))
                    }
                }
                (Some((Answer::Status(code), code_at)), Some((Answer::Redirect(plan), at)))
                | (Some((Answer::Redirect(plan), at)), Some((Answer::Status(code), code_at))) => {
                    self.notes.push(problem(
                        &code_at,
                        format!("{host} answers {code} here and redirects elsewhere: ApexSSL redirects both"),
                    ));
                    Ok((plan, at))
                }
                (Some((Answer::Status(code), at)), _) | (_, Some((Answer::Status(code), at))) => {
                    Err(problem(
                        &at,
                        format!("{host} answers {code}, not a redirect"),
                    ))
                }
                (None, None) => continue,
            };
            match chosen {
                Ok((plan, at)) => {
                    plans.insert(host.clone(), (plan, at));
                }
                Err(p) => fail(vec![p]),
            }
        }
        for host in problems.keys() {
            plans.remove(host);
        }

        let mut import = Import {
            notes: std::mem::take(&mut self.notes),
            ..Import::default()
        };
        let names: Vec<String> = plans.keys().cloned().collect();
        for host in names {
            let Some((plan, at)) = plans.remove(&host) else {
                continue;
            };
            let www = format!("www.{host}");
            let include_www = plans.get(&www).is_some_and(|(other, _)| *other == plan);
            if include_www {
                plans.remove(&www);
            }
            match record(&host, include_www, &plan, &at) {
                Ok(record) => import.domains.push(Domain { record, at }),
                Err(p) => problems.entry(host).or_default().extend(p),
            }
        }
        import
            .domains
            .sort_by(|a, b| a.record.name.cmp(&b.record.name));
        import.refused = problems
            .into_iter()
            .map(|(name, problems)| Refused { name, problems })
            .collect();
        import
    }
}

/// An nginx map regex as an engine regex rule: the engine matches the whole path, nginx
/// searches it.
fn regex_rule(
    pattern: &str,
    case_insensitive: bool,
    value: &str,
) -> Result<(String, String), String> {
    let anchored = pattern.len() >= 2
        && pattern.starts_with('^')
        && pattern.ends_with('$')
        && !pattern.ends_with("\\$")
        && !pattern.contains('|');
    let core = if anchored {
        pattern[1..pattern.len() - 1].to_owned()
    } else {
        format!(".*?(?:{pattern}).*")
    };
    let source = if case_insensitive {
        format!("(?i){core}")
    } else {
        core
    };
    let names = named_groups(pattern);
    let mut target = String::new();
    for part in split_vars(value) {
        match part {
            Part::Text(text) => target.push_str(&text),
            Part::Var(name) if name.bytes().all(|b| b.is_ascii_digit()) => {
                target.push_str(&format!("${{{name}}}"));
            }
            Part::Var(name) if names.contains(&name) => target.push_str(&format!("${{{name}}}")),
            Part::Var(name) => {
                return Err(format!("${name} in a map value is not supported"));
            }
        }
    }
    Ok((source, target))
}

fn named_groups(pattern: &str) -> Vec<String> {
    let mut names = Vec::new();
    for marker in ["(?<", "(?P<"] {
        let mut rest = pattern;
        while let Some(at) = rest.find(marker) {
            rest = &rest[at + marker.len()..];
            if let Some((name, _)) = rest.split_once('>')
                && !name.starts_with(['=', '!'])
            {
                names.push(name.to_owned());
            }
        }
    }
    names
}

/// The engine's record for a plan, cleaned and validated. Problems point at the map entry or
/// server block they come from.
fn record(
    host: &str,
    include_www: bool,
    plan: &Plan,
    at: &Origin,
) -> Result<DomainRecord, Vec<Problem>> {
    let Some(name) = name::clean(host) else {
        return Err(vec![problem(at, format!("{host} is not a hostname"))]);
    };
    let mut position = 0;
    let rules = plan
        .rules
        .iter()
        .map(|rule| RuleRecord {
            id: Uuid::nil(),
            kind: rule.kind,
            source: rule.source.clone(),
            target: rule.target.clone(),
            status: plan.status,
            keep_query: plan.keep_query,
            position: if rule.kind == RuleKind::Regex {
                position += 1;
                position
            } else {
                0
            },
            enabled: true,
        })
        .collect();
    let mut record = DomainRecord {
        id: Uuid::nil(),
        name,
        include_www,
        default_target: plan.default_target.clone(),
        default_status: plan.status,
        default_keep_path: plan.keep_path,
        default_keep_query: plan.keep_query,
        rules,
    };
    clean_domain(&mut record);
    validate_domain(&record).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| {
                let rule_at = error
                    .field
                    .strip_prefix("rules[")
                    .and_then(|rest| rest.split_once(']'))
                    .and_then(|(i, _)| i.parse::<usize>().ok())
                    .and_then(|i| plan.rules.get(i))
                    .map_or(at, |rule| &rule.at);
                let value = match error.field.split_once("].") {
                    Some((_, column)) => column.to_owned(),
                    None => error.field.clone(),
                };
                problem(rule_at, format!("{value}: {}", error.code))
            })
            .collect::<Vec<_>>()
    })?;
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes `files` into a temporary directory named `redirects` and reads it.
    fn import(files: &[(&str, &str)]) -> Import {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("redirects");
        for (name, text) in files {
            let path = dir.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        read(&dir).unwrap()
    }

    fn messages(import: &Import) -> Vec<String> {
        let refused = import
            .refused
            .iter()
            .flat_map(|r| r.problems.iter().map(move |p| format!("{}: {p}", r.name)));
        refused
            .chain(import.notes.iter().map(|p| format!("note: {p}")))
            .collect()
    }

    #[test]
    fn reads_a_certbot_pair_as_one_domain_in_one_hop() {
        let conf = "server {
    server_name a.example;
    add_header X-Frame-Options DENY always;
    return 301 https://www.a.example$request_uri;
    listen 443 ssl; # managed by Certbot
}
server {
    if ($host = a.example) {
        return 301 https://$host$request_uri;
    } # managed by Certbot
    listen 80;
    server_name a.example;
    return 404; # managed by Certbot
}
";
        let import = import(&[("a.example.conf", conf)]);
        assert_eq!(messages(&import), Vec::<String>::new());
        let [domain] = &import.domains[..] else {
            panic!("{:?}", import.domains);
        };
        let r = &domain.record;
        assert_eq!(
            (r.name.as_str(), r.include_www, r.default_target.as_str()),
            ("a.example", false, "https://www.a.example")
        );
        assert!(r.default_keep_path && r.default_keep_query && r.rules.is_empty());
        assert_eq!(domain.at.to_string(), "a.example.conf:1");
    }

    #[test]
    fn refuses_the_admin_host() {
        let conf = |name| format!("server {{ server_name {name}; return 301 https://t.example; }}");
        let mut import = import(&[
            ("a.conf", &conf("redirects.example")),
            ("b.conf", &conf("b.example")),
        ]);
        import.refuse_admin_host("https://redirects.example");
        assert_eq!(
            messages(&import),
            ["redirects.example: a.conf:1: the admin host cannot redirect"]
        );
        assert_eq!(import.domains.len(), 1);
    }

    #[test]
    fn reads_map_entries_as_rules_through_a_slash_trimming_map() {
        let conf = r#"
map $uri $path { ~^(?<trimmed>.+?)/+$ $trimmed; default $uri; }
map $path $target {
    default https://t.example/home;
    include /etc/nginx/conf.d/redirects/maps/b.map;
}
server {
    listen 80;
    include /etc/nginx/conf.d/redirects/tls/b.example[.]conf;
    server_name b.example www.b.example;
    location ^~ /.well-known/acme-challenge/ { root /var/www/letsencrypt; }
    location / { return 301 $target$is_args$args; }
}
"#;
        let map = "\"/Old\" \"https://t.example/new\";\n~*^/blog/(?<slug>[^/]+)$ https://t.example/news/$slug;\n";
        let import = import(&[("b.conf", conf), ("maps/b.map", map)]);
        assert_eq!(messages(&import), Vec::<String>::new());
        let r = &import.domains[0].record;
        assert_eq!((r.name.as_str(), r.include_www), ("b.example", true));
        assert_eq!(r.default_target, "https://t.example/home");
        assert!(!r.default_keep_path && r.default_keep_query);
        let rules: Vec<_> = r
            .rules
            .iter()
            .map(|rule| {
                (
                    rule.kind,
                    rule.source.as_str(),
                    rule.target.as_str(),
                    rule.keep_query,
                )
            })
            .collect();
        assert_eq!(
            rules,
            [
                (RuleKind::Exact, "/Old", "https://t.example/new", true),
                (
                    RuleKind::Regex,
                    "(?i)/blog/(?<slug>[^/]+)",
                    "https://t.example/news/${slug}",
                    true
                ),
            ]
        );
    }

    #[test]
    fn keeps_the_query_after_a_question_mark_and_drops_the_bare_one() {
        let conf = "server { server_name c.example; return 301 https://t.example/list/?$args; }";
        let import = import(&[("c.conf", conf)]);
        let r = &import.domains[0].record;
        assert_eq!(r.default_target, "https://t.example/list/");
        assert!(!r.default_keep_path && r.default_keep_query);
    }

    #[test]
    fn refuses_what_it_does_not_support_with_file_and_line() {
        let conf = "server {
    server_name d.example;
    rewrite ^ https://t.example/ permanent;
}
server {
    listen 80;
    server_name e.example;
    return 301 https://t.example/http;
}
server {
    listen 443 ssl;
    server_name e.example;
    return 301 https://t.example/https;
}
map $uri $f_target { default https://t.example/; include /etc/elsewhere/f.map; }
server { server_name f.example; return 301 $f_target; }
upstream backend { server 127.0.0.1:9000; }
";
        let import = import(&[("x.conf", conf)]);
        assert!(import.domains.is_empty());
        assert_eq!(
            messages(&import),
            [
                "d.example: x.conf:3: `rewrite` is not supported in a server",
                "e.example: x.conf:10: e.example answers differently on http (x.conf:5) and https",
                "f.example: x.conf:15: /etc/elsewhere/f.map is not in the import directory",
                "note: x.conf:17: `upstream` is not used for redirects, skipped",
            ]
        );
    }

    #[test]
    fn matches_include_wildcards() {
        assert!(wildcard_match("a[.]conf", "a.conf"));
        assert!(!wildcard_match("a[.]conf", "aXconf"));
        assert!(wildcard_match("*.conf", "x.conf"));
        assert!(wildcard_match("[!b]?.map", "ax.map"));
        assert!(!wildcard_match("[!b]?.map", "bx.map"));
    }
}
