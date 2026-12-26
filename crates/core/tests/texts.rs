//! The guard of the Fluent files of the core (musicindex ADR 0162 R-LANG-8).
//!
//! The guard reads the Rust code of `studio-core`, `studio-api` and
//! `studio-desktop-app` as tokens. It does not read a test module or a test
//! file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use fluent_bundle::FluentResource;
use proc_macro2::{Delimiter, TokenStream, TokenTree};

const OWNER: &str = "musicindex ADR 0162 R-LANG-8";

/// What the code says about the texts.
#[derive(Default)]
struct Found {
    /// Each key of a `text::text` or `text::message` call.
    used: BTreeSet<String>,
    /// Each call or import that hides a key from the guard.
    hidden: Vec<String>,
}

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The name and the content of each Fluent file of the core.
fn files() -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = fs::read_dir(manifest().join("texts"))
        .expect("the folder of the text files")
        .map(|entry| entry.expect("a folder entry").path())
        .map(|path| {
            let name = path.file_name().expect("a file name").to_string_lossy();
            let content = fs::read_to_string(&path).expect("a text file");
            (name.into_owned(), content)
        })
        .collect();
    files.sort();
    files
}

/// The message keys of a Fluent file. A message starts at the start of a line.
fn keys(content: &str) -> Vec<&str> {
    content
        .lines()
        .filter(|line| line.starts_with(|c: char| c.is_ascii_alphabetic()))
        .filter_map(|line| line.split_once('=').map(|(key, _)| key.trim_end()))
        .collect()
}

/// The names of the values of each message of a Fluent file.
fn values(content: &str) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut found: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut key = None;
    for line in content.lines() {
        if let [own] = keys(line)[..] {
            key = Some(own);
        } else if !line.is_empty() && !line.starts_with([' ', '}']) {
            key = None;
        }
        let Some(key) = key else { continue };
        let names = line.split('$').skip(1).filter_map(|rest| {
            rest.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
                .next()
        });
        found.entry(key).or_default().extend(names);
    }
    found
}

fn english() -> BTreeSet<String> {
    let content = fs::read_to_string(manifest().join("texts/en.ftl")).expect("en.ftl");
    keys(&content).into_iter().map(str::to_owned).collect()
}

fn is_ident(token: Option<&TokenTree>, name: &str) -> bool {
    matches!(token, Some(TokenTree::Ident(ident)) if ident == name)
}

fn is_punct(token: Option<&TokenTree>, mark: char) -> bool {
    matches!(token, Some(TokenTree::Punct(punct)) if punct.as_char() == mark)
}

fn group(token: Option<&TokenTree>, delimiter: Delimiter) -> Option<Vec<TokenTree>> {
    match token {
        Some(TokenTree::Group(group)) if group.delimiter() == delimiter => {
            Some(group.stream().into_iter().collect())
        }
        _ => None,
    }
}

/// True for the content of `#[cfg(test)]` and of `#[cfg(all(test, …))]`.
fn is_test_condition(attribute: &[TokenTree]) -> bool {
    if !is_ident(attribute.first(), "cfg") {
        return false;
    }
    let Some(condition) = group(attribute.get(1), Delimiter::Parenthesis) else {
        return false;
    };
    is_ident(condition.first(), "test")
        || (is_ident(condition.first(), "all")
            && group(condition.get(1), Delimiter::Parenthesis)
                .is_some_and(|all| all.iter().any(|token| is_ident(Some(token), "test"))))
}

/// The number of tokens of the test module that starts at `tokens[0]`, or
/// `None` when no test module starts there.
fn test_module(tokens: &[TokenTree]) -> Option<usize> {
    let attribute = |at: usize| {
        is_punct(tokens.get(at), '#')
            .then(|| group(tokens.get(at + 1), Delimiter::Bracket))
            .flatten()
    };
    if !attribute(0).is_some_and(|content| is_test_condition(&content)) {
        return None;
    }
    let mut at = 2;
    while attribute(at).is_some() {
        at += 2;
    }
    if is_ident(tokens.get(at), "pub") {
        at += 1;
        if group(tokens.get(at), Delimiter::Parenthesis).is_some() {
            at += 1;
        }
    }
    // The tokens `mod`, the name, and the body or `;`.
    is_ident(tokens.get(at), "mod").then_some(at + 3)
}

/// True when a `use` statement gives the module `text` a different name.
fn renames_the_module(tokens: &[TokenTree]) -> bool {
    tokens.iter().enumerate().any(|(at, token)| {
        let rest = &tokens[at + 1..];
        match token {
            TokenTree::Group(inner) => {
                renames_the_module(&inner.stream().into_iter().collect::<Vec<_>>())
            }
            _ if !is_ident(Some(token), "text") => false,
            _ => {
                is_ident(rest.first(), "as")
                    || group(rest.get(2), Delimiter::Brace).is_some_and(|list| {
                        list.windows(2).any(|pair| {
                            is_ident(pair.first(), "self") && is_ident(pair.get(1), "as")
                        })
                    })
            }
        }
    })
}

/// The functions of the module `text` that take a key, and the position of the
/// key in their arguments.
const FUNCTIONS: [(&str, usize); 2] = [("text", 1), ("message", 0)];

/// True for `*` and for the name of a function of [`FUNCTIONS`].
fn hides_the_function(token: Option<&TokenTree>) -> bool {
    is_punct(token, '*') || FUNCTIONS.iter().any(|(name, _)| is_ident(token, name))
}

/// True when a `use` statement gets a function of [`FUNCTIONS`] out of the
/// module `text`, with its name or with `*`.
fn imports_the_function(tokens: &[TokenTree]) -> bool {
    tokens.iter().enumerate().any(|(at, token)| {
        if let TokenTree::Group(inner) = token {
            let inner: Vec<TokenTree> = inner.stream().into_iter().collect();
            return imports_the_function(&inner);
        }
        if !(is_ident(Some(token), "text")
            && is_punct(tokens.get(at + 1), ':')
            && is_punct(tokens.get(at + 2), ':'))
        {
            return false;
        }
        let next = tokens.get(at + 3);
        hides_the_function(next)
            || group(next, Delimiter::Brace)
                .is_some_and(|list| list.iter().any(|item| hides_the_function(Some(item))))
    })
}

/// The key of a call, when the argument at `position` is one text in quotes.
fn key_of(arguments: &[TokenTree], position: usize) -> Option<String> {
    let argument = arguments
        .split(|token| is_punct(Some(token), ','))
        .nth(position)?;
    let [TokenTree::Literal(literal)] = argument else {
        return None;
    };
    let literal = literal.to_string();
    let key = literal.strip_prefix('"')?.strip_suffix('"')?;
    Some(key.to_owned())
}

fn walk(stream: TokenStream, file: &Path, found: &mut Found) {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let mut at = 0;
    while at < tokens.len() {
        if let Some(length) = test_module(&tokens[at..]) {
            at += length;
            continue;
        }
        let token = &tokens[at];
        // `use<…>` is a bound of a return type and not an import.
        if is_ident(Some(token), "use") && !is_punct(tokens.get(at + 1), '<') {
            let end = tokens[at..]
                .iter()
                .position(|token| is_punct(Some(token), ';'))
                .map_or(tokens.len(), |length| at + length);
            if imports_the_function(&tokens[at..end]) {
                found.hidden.push(format!(
                    "{}: an import of a function of `text`. Remove it and write `text::text(…)` or `text::message(…)` in each call.",
                    file.display()
                ));
            }
            if renames_the_module(&tokens[at..end]) {
                found.hidden.push(format!(
                    "{}: a different name for the module `text`. Import it as `text`.",
                    file.display()
                ));
            }
            at = end;
            continue;
        }
        if is_ident(Some(token), "text")
            && is_punct(tokens.get(at + 1), ':')
            && is_punct(tokens.get(at + 2), ':')
            && let Some((name, position)) = FUNCTIONS
                .iter()
                .find(|(name, _)| is_ident(tokens.get(at + 3), name))
        {
            match group(tokens.get(at + 4), Delimiter::Parenthesis)
                .and_then(|arguments| key_of(&arguments, *position))
            {
                Some(key) => {
                    found.used.insert(key);
                }
                None => found.hidden.push(format!(
                    "{}: `text::{name}` with no key in quotes. Call it, and give the key as a text in quotes.",
                    file.display()
                )),
            }
        }
        if let TokenTree::Group(inner) = token {
            walk(inner.stream(), file, found);
        }
        at += 1;
    }
}

/// Read each Rust file below `folder`, but not a test file.
fn read_folder(folder: &Path, found: &mut Found) {
    for entry in fs::read_dir(folder).expect("a source folder") {
        let path = entry.expect("a folder entry").path();
        let name = path.file_name().expect("a file name").to_string_lossy();
        if path.is_dir() {
            if name != "tests" {
                read_folder(&path, found);
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") && name != "tests.rs"
        {
            let code = fs::read_to_string(&path).expect("a source file");
            let stream = TokenStream::from_str(&code).expect("Rust tokens");
            walk(stream, &path, found);
        }
    }
}

fn code() -> Found {
    let mut found = Found::default();
    read_folder(&manifest().join("src"), &mut found);
    read_folder(&manifest().join("../api/src"), &mut found);
    read_folder(&manifest().join("../desktop-app/src"), &mut found);
    found
}

#[test]
fn fluent_reads_each_text_file_and_each_key_occurs_one_time() {
    for (file, content) in files() {
        let errors = FluentResource::try_new(content.clone())
            .err()
            .map(|(_, errors)| errors);
        assert!(
            errors.is_none(),
            "{OWNER}: Fluent cannot read a message of texts/{file}. Correct its syntax. {errors:?}"
        );
        let mut seen = BTreeSet::new();
        let twice: Vec<_> = keys(&content)
            .into_iter()
            .filter(|key| !seen.insert(*key))
            .collect();
        assert!(
            twice.is_empty(),
            "{OWNER}: texts/{file} has these keys two times. Remove one of each. {twice:?}"
        );
    }
}

#[test]
fn each_language_file_has_each_english_key() {
    let source = english();
    let english_file = fs::read_to_string(manifest().join("texts/en.ftl")).expect("en.ftl");
    let module = fs::read_to_string(manifest().join("src/text.rs")).expect("text.rs");
    for (file, content) in files() {
        assert!(
            module.contains(&format!("include_str!(\"../texts/{file}\")")),
            "{OWNER}: src/text.rs does not read texts/{file}. Add it to the files of its language."
        );
        let language = file.trim_end_matches(".ftl");
        if language == "en" {
            continue;
        }
        let own: BTreeSet<String> = keys(&content).into_iter().map(str::to_owned).collect();
        // A region file holds only the differences from its language
        // (musicindex ADR 0162 R-LANG-2 item 4).
        let base = if let Some((base, _)) = language.split_once('-') {
            let content = fs::read_to_string(manifest().join(format!("texts/{base}.ftl")))
                .expect("the file of the language of a region file");
            keys(&content).into_iter().map(str::to_owned).collect()
        } else {
            let absent: Vec<_> = source.difference(&own).collect();
            assert!(
                absent.is_empty(),
                "{OWNER}: texts/{file} has no text for these keys. Add them. {absent:?}"
            );
            source.clone()
        };
        let extra: Vec<_> = own.difference(&base).collect();
        assert!(
            extra.is_empty(),
            "{OWNER}: texts/{file} has keys that its source file does not have. Remove them or add \
             them to the source. {extra:?}"
        );
        let english_values = values(&english_file);
        let different: Vec<_> = values(&content)
            .into_iter()
            .filter(|(key, names)| {
                english_values
                    .get(key)
                    .is_some_and(|english| english != names)
            })
            .map(|(key, _)| key.to_owned())
            .collect();
        assert!(
            different.is_empty(),
            "{OWNER}: these messages of texts/{file} do not name the values of the English \
             message. Give the same names after `$`. {different:?}"
        );
    }
}

#[test]
fn the_code_uses_each_english_key_and_each_key_has_an_english_text() {
    let found = code();
    assert!(
        found.hidden.is_empty(),
        "{OWNER}: the guard cannot find these keys.\n{}",
        found.hidden.join("\n")
    );
    let english = english();
    let absent: Vec<_> = found.used.difference(&english).collect();
    assert!(
        absent.is_empty(),
        "{OWNER}: English has no text for these keys. Add them to crates/core/texts/en.ftl. {absent:?}"
    );
    let unused: Vec<_> = english.difference(&found.used).collect();
    assert!(
        unused.is_empty(),
        "{OWNER}: no code of studio-core, studio-api or studio-desktop-app uses these keys. \
         Remove them from crates/core/texts/en.ftl. {unused:?}"
    );
}
