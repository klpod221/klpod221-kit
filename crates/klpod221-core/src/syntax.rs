// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

//! Pure-Rust syntax highlighting tokenizer and theme color mapping shared across
//! `klpod221` apps (GPUI and Tauri backends).

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    TypeScript,
    Python,
    Json,
    Yaml,
    Toml,
    Shell,
    HtmlXml,
    Css,
    Sql,
    Markdown,
    Go,
    CStyle,
    Java,
    Kotlin,
    CSharp,
    Php,
    Ruby,
    Swift,
    Dart,
    Dockerfile,
    Graphql,
    Ini,
    Diff,
    PlainText,
}

impl Language {
    pub fn from_filename(name: &str) -> Self {
        let lower = name.to_lowercase();
        let file = Path::new(&lower)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&lower);
        if file == "dockerfile" || file.ends_with(".dockerfile") {
            return Self::Dockerfile;
        }
        if file == "makefile" || file.ends_with(".env") || file == ".env" {
            return Self::Shell;
        }
        if file == "gemfile" || file == "rakefile" {
            return Self::Ruby;
        }
        let ext = Path::new(file)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        match ext {
            "rs" => Self::Rust,
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "vue" | "svelte" | "astro" => {
                Self::TypeScript
            }
            "py" | "pyi" => Self::Python,
            "json" | "jsonc" => Self::Json,
            "yml" | "yaml" => Self::Yaml,
            "toml" => Self::Toml,
            "sh" | "bash" | "zsh" | "fish" => Self::Shell,
            "html" | "htm" | "xml" | "svg" => Self::HtmlXml,
            "css" | "scss" | "sass" | "less" => Self::Css,
            "sql" => Self::Sql,
            "md" | "markdown" => Self::Markdown,
            "go" => Self::Go,
            "c" | "h" | "cpp" | "cc" | "hpp" | "cxx" => Self::CStyle,
            "java" => Self::Java,
            "kt" | "kts" => Self::Kotlin,
            "cs" => Self::CSharp,
            "php" => Self::Php,
            "rb" => Self::Ruby,
            "swift" => Self::Swift,
            "dart" => Self::Dart,
            "graphql" | "gql" => Self::Graphql,
            "ini" | "conf" | "cfg" | "properties" | "service" => Self::Ini,
            "diff" | "patch" => Self::Diff,
            _ => Self::PlainText,
        }
    }

    /// Resolves a language from a short name or alias (e.g. `"rs"`, `"python"`, `"gql"`).
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "rs" | "rust" => Self::Rust,
            "ts" | "tsx" | "typescript" | "js" | "jsx" | "javascript" | "mjs" | "cjs" | "vue"
            | "svelte" | "astro" => Self::TypeScript,
            "py" | "python" => Self::Python,
            "json" | "jsonc" => Self::Json,
            "yml" | "yaml" => Self::Yaml,
            "toml" => Self::Toml,
            "sh" | "bash" | "zsh" | "fish" | "shell" => Self::Shell,
            "html" | "htm" | "xml" | "svg" => Self::HtmlXml,
            "css" | "scss" | "sass" | "less" => Self::Css,
            "sql" | "postgres" | "postgresql" | "mysql" | "sqlite" | "mssql" => Self::Sql,
            "md" | "markdown" => Self::Markdown,
            "go" | "golang" => Self::Go,
            "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" => Self::CStyle,
            "java" => Self::Java,
            "kt" | "kts" | "kotlin" => Self::Kotlin,
            "cs" | "csharp" | "c#" => Self::CSharp,
            "php" => Self::Php,
            "rb" | "ruby" => Self::Ruby,
            "swift" => Self::Swift,
            "dart" => Self::Dart,
            "docker" | "dockerfile" => Self::Dockerfile,
            "graphql" | "gql" => Self::Graphql,
            "ini" | "conf" | "cfg" | "properties" => Self::Ini,
            "diff" | "patch" => Self::Diff,
            _ => Self::PlainText,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::TypeScript => "TS/JS",
            Self::Python => "Python",
            Self::Json => "JSON",
            Self::Yaml => "YAML",
            Self::Toml => "TOML",
            Self::Shell => "Shell",
            Self::HtmlXml => "HTML/XML",
            Self::Css => "CSS",
            Self::Sql => "SQL",
            Self::Markdown => "Markdown",
            Self::Go => "Go",
            Self::CStyle => "C/C++",
            Self::Java => "Java",
            Self::Kotlin => "Kotlin",
            Self::CSharp => "C#",
            Self::Php => "PHP",
            Self::Ruby => "Ruby",
            Self::Swift => "Swift",
            Self::Dart => "Dart",
            Self::Dockerfile => "Dockerfile",
            Self::Graphql => "GraphQL",
            Self::Ini => "INI/Conf",
            Self::Diff => "Diff",
            Self::PlainText => "Plain Text",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Plain,
    Keyword,
    String,
    Comment,
    Number,
    Type,
    Key,
    Punctuation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub kind: TokenKind,
}

pub fn token_color_for_theme(kind: TokenKind, is_light: bool) -> u32 {
    if is_light {
        match kind {
            TokenKind::Plain => 0x0f172a,
            TokenKind::Keyword => 0x7c3aed,
            TokenKind::String => 0x059669,
            TokenKind::Comment => 0x64748b,
            TokenKind::Number => 0xd97706,
            TokenKind::Type => 0x2563eb,
            TokenKind::Key => 0x0284c7,
            TokenKind::Punctuation => 0x475569,
        }
    } else {
        match kind {
            TokenKind::Plain => 0xffffff,
            TokenKind::Keyword => 0xc084fc,
            TokenKind::String => 0x34d399,
            TokenKind::Comment => 0x71717a,
            TokenKind::Number => 0xfbbf24,
            TokenKind::Type => 0x60a5fa,
            TokenKind::Key => 0x38bdf8,
            TokenKind::Punctuation => 0xa1a1aa,
        }
    }
}

pub fn token_color(kind: TokenKind) -> u32 {
    token_color_for_theme(kind, false)
}

fn is_keyword(word: &str, lang: Language) -> bool {
    match lang {
        Language::Rust => matches!(
            word,
            "fn" | "let"
                | "mut"
                | "pub"
                | "struct"
                | "enum"
                | "impl"
                | "trait"
                | "use"
                | "mod"
                | "match"
                | "if"
                | "else"
                | "for"
                | "while"
                | "loop"
                | "return"
                | "async"
                | "await"
                | "move"
                | "self"
                | "Self"
                | "super"
                | "crate"
                | "where"
                | "type"
                | "const"
                | "static"
                | "true"
                | "false"
        ),
        Language::TypeScript => matches!(
            word,
            "function"
                | "const"
                | "let"
                | "var"
                | "if"
                | "else"
                | "for"
                | "while"
                | "return"
                | "import"
                | "export"
                | "from"
                | "async"
                | "await"
                | "type"
                | "interface"
                | "class"
                | "extends"
                | "implements"
                | "new"
                | "try"
                | "catch"
                | "finally"
                | "throw"
                | "switch"
                | "case"
                | "default"
                | "true"
                | "false"
                | "null"
                | "undefined"
        ),
        Language::Python => matches!(
            word,
            "def"
                | "class"
                | "if"
                | "elif"
                | "else"
                | "for"
                | "while"
                | "return"
                | "import"
                | "from"
                | "as"
                | "with"
                | "try"
                | "except"
                | "finally"
                | "raise"
                | "async"
                | "await"
                | "pass"
                | "lambda"
                | "yield"
                | "in"
                | "is"
                | "not"
                | "and"
                | "or"
                | "True"
                | "False"
                | "None"
        ),
        Language::Shell => matches!(
            word,
            "if" | "then"
                | "else"
                | "elif"
                | "fi"
                | "for"
                | "in"
                | "do"
                | "done"
                | "while"
                | "case"
                | "esac"
                | "function"
                | "export"
                | "local"
                | "return"
                | "exit"
                | "echo"
                | "true"
                | "false"
        ),
        Language::Dockerfile => matches!(
            word.to_ascii_uppercase().as_str(),
            "FROM"
                | "AS"
                | "RUN"
                | "CMD"
                | "LABEL"
                | "EXPOSE"
                | "ENV"
                | "ADD"
                | "COPY"
                | "ENTRYPOINT"
                | "VOLUME"
                | "USER"
                | "WORKDIR"
                | "ARG"
                | "ONBUILD"
                | "STOPSIGNAL"
                | "HEALTHCHECK"
                | "SHELL"
        ),
        Language::Go => matches!(
            word,
            "func"
                | "package"
                | "import"
                | "var"
                | "const"
                | "type"
                | "struct"
                | "interface"
                | "if"
                | "else"
                | "for"
                | "range"
                | "return"
                | "go"
                | "defer"
                | "select"
                | "switch"
                | "case"
                | "map"
                | "chan"
                | "true"
                | "false"
                | "nil"
        ),
        Language::CStyle => matches!(
            word,
            "if" | "else"
                | "for"
                | "while"
                | "do"
                | "switch"
                | "case"
                | "break"
                | "continue"
                | "return"
                | "struct"
                | "class"
                | "enum"
                | "namespace"
                | "template"
                | "public"
                | "private"
                | "protected"
                | "void"
                | "int"
                | "long"
                | "float"
                | "double"
                | "bool"
                | "char"
                | "auto"
                | "const"
                | "static"
                | "include"
                | "true"
                | "false"
                | "null"
                | "nullptr"
        ),
        Language::Java => matches!(
            word,
            "package"
                | "import"
                | "public"
                | "private"
                | "protected"
                | "class"
                | "interface"
                | "enum"
                | "record"
                | "extends"
                | "implements"
                | "static"
                | "final"
                | "void"
                | "int"
                | "long"
                | "double"
                | "boolean"
                | "var"
                | "new"
                | "if"
                | "else"
                | "for"
                | "while"
                | "switch"
                | "case"
                | "return"
                | "try"
                | "catch"
                | "finally"
                | "throw"
                | "throws"
                | "true"
                | "false"
                | "null"
        ),
        Language::Kotlin => matches!(
            word,
            "package"
                | "import"
                | "fun"
                | "val"
                | "var"
                | "class"
                | "object"
                | "interface"
                | "data"
                | "sealed"
                | "override"
                | "private"
                | "public"
                | "internal"
                | "suspend"
                | "if"
                | "else"
                | "when"
                | "for"
                | "in"
                | "while"
                | "return"
                | "try"
                | "catch"
                | "finally"
                | "throw"
                | "true"
                | "false"
                | "null"
        ),
        Language::CSharp => matches!(
            word,
            "using"
                | "namespace"
                | "public"
                | "private"
                | "protected"
                | "internal"
                | "class"
                | "struct"
                | "record"
                | "interface"
                | "enum"
                | "static"
                | "readonly"
                | "async"
                | "await"
                | "void"
                | "int"
                | "string"
                | "bool"
                | "var"
                | "new"
                | "if"
                | "else"
                | "for"
                | "foreach"
                | "in"
                | "while"
                | "switch"
                | "case"
                | "return"
                | "try"
                | "catch"
                | "finally"
                | "throw"
                | "true"
                | "false"
                | "null"
        ),
        Language::Php => matches!(
            word,
            "php"
                | "echo"
                | "print"
                | "function"
                | "class"
                | "interface"
                | "trait"
                | "extends"
                | "implements"
                | "namespace"
                | "use"
                | "public"
                | "private"
                | "protected"
                | "static"
                | "final"
                | "new"
                | "if"
                | "else"
                | "elseif"
                | "foreach"
                | "as"
                | "for"
                | "while"
                | "switch"
                | "case"
                | "return"
                | "try"
                | "catch"
                | "finally"
                | "throw"
                | "true"
                | "false"
                | "null"
        ),
        Language::Ruby => matches!(
            word,
            "def"
                | "end"
                | "class"
                | "module"
                | "require"
                | "include"
                | "if"
                | "elsif"
                | "else"
                | "unless"
                | "case"
                | "when"
                | "while"
                | "for"
                | "in"
                | "do"
                | "return"
                | "yield"
                | "begin"
                | "rescue"
                | "ensure"
                | "raise"
                | "self"
                | "true"
                | "false"
                | "nil"
        ),
        Language::Swift => matches!(
            word,
            "import"
                | "func"
                | "let"
                | "var"
                | "struct"
                | "class"
                | "enum"
                | "protocol"
                | "extension"
                | "guard"
                | "if"
                | "else"
                | "switch"
                | "case"
                | "for"
                | "in"
                | "while"
                | "return"
                | "async"
                | "await"
                | "throws"
                | "try"
                | "catch"
                | "self"
                | "true"
                | "false"
                | "nil"
        ),
        Language::Dart => matches!(
            word,
            "import"
                | "export"
                | "void"
                | "var"
                | "final"
                | "const"
                | "class"
                | "extends"
                | "implements"
                | "mixin"
                | "with"
                | "if"
                | "else"
                | "switch"
                | "case"
                | "for"
                | "in"
                | "while"
                | "return"
                | "async"
                | "await"
                | "try"
                | "catch"
                | "finally"
                | "throw"
                | "new"
                | "true"
                | "false"
                | "null"
        ),
        Language::Graphql => matches!(
            word,
            "query"
                | "mutation"
                | "subscription"
                | "fragment"
                | "on"
                | "type"
                | "input"
                | "interface"
                | "enum"
                | "union"
                | "scalar"
                | "schema"
                | "directive"
                | "extend"
                | "implements"
                | "true"
                | "false"
                | "null"
        ),
        Language::Sql => matches!(
            word.to_ascii_uppercase().as_str(),
            "SELECT"
                | "DISTINCT"
                | "FROM"
                | "WHERE"
                | "INSERT"
                | "INTO"
                | "VALUES"
                | "UPDATE"
                | "SET"
                | "DELETE"
                | "CREATE"
                | "TABLE"
                | "VIEW"
                | "INDEX"
                | "DROP"
                | "ALTER"
                | "ADD"
                | "COLUMN"
                | "PRIMARY"
                | "FOREIGN"
                | "KEY"
                | "REFERENCES"
                | "DEFAULT"
                | "UNIQUE"
                | "CHECK"
                | "CONSTRAINT"
                | "JOIN"
                | "LEFT"
                | "RIGHT"
                | "FULL"
                | "OUTER"
                | "INNER"
                | "CROSS"
                | "ON"
                | "AS"
                | "AND"
                | "OR"
                | "NOT"
                | "IN"
                | "IS"
                | "NULL"
                | "EXISTS"
                | "BETWEEN"
                | "LIKE"
                | "ILIKE"
                | "CASE"
                | "WHEN"
                | "THEN"
                | "ELSE"
                | "END"
                | "UNION"
                | "ALL"
                | "GROUP"
                | "HAVING"
                | "ORDER"
                | "BY"
                | "ASC"
                | "DESC"
                | "LIMIT"
                | "OFFSET"
                | "WITH"
                | "RECURSIVE"
                | "OVER"
                | "PARTITION"
                | "RETURNING"
                | "BEGIN"
                | "COMMIT"
                | "ROLLBACK"
                | "EXPLAIN"
                | "ANALYZE"
                | "COALESCE"
                | "CAST"
                | "TRUE"
                | "FALSE"
        ),
        Language::Json | Language::Yaml | Language::Toml | Language::Ini => {
            matches!(word, "true" | "false" | "null" | "yes" | "no")
        }
        Language::HtmlXml | Language::Css | Language::Markdown | Language::Diff | Language::PlainText => {
            false
        }
    }
}

fn line_comment_prefix(lang: Language) -> Option<&'static str> {
    match lang {
        Language::Rust
        | Language::TypeScript
        | Language::Go
        | Language::CStyle
        | Language::Java
        | Language::Kotlin
        | Language::CSharp
        | Language::Php
        | Language::Swift
        | Language::Dart => Some("//"),
        Language::Python
        | Language::Yaml
        | Language::Toml
        | Language::Shell
        | Language::Ruby
        | Language::Dockerfile
        | Language::Graphql
        | Language::Ini => Some("#"),
        Language::Sql => Some("--"),
        _ => None,
    }
}

fn has_type_names(lang: Language) -> bool {
    matches!(
        lang,
        Language::Rust
            | Language::TypeScript
            | Language::Go
            | Language::CStyle
            | Language::Java
            | Language::Kotlin
            | Language::CSharp
            | Language::Php
            | Language::Ruby
            | Language::Swift
            | Language::Dart
            | Language::Graphql
    )
}

pub fn tokenize_line(line: &str, lang: Language) -> Vec<Token> {
    if line.is_empty() {
        return Vec::new();
    }

    // Whole-line rules for Diff
    if lang == Language::Diff {
        let kind = if line.starts_with("+++")
            || line.starts_with("---")
            || line.starts_with("diff ")
            || line.starts_with("index ")
        {
            TokenKind::Key
        } else if line.starts_with("@@") {
            TokenKind::Type
        } else if line.starts_with('+') {
            TokenKind::String
        } else if line.starts_with('-') {
            TokenKind::Keyword
        } else {
            TokenKind::Plain
        };
        return vec![Token {
            text: line.to_string(),
            kind,
        }];
    }

    // Markdown headings and blockquotes
    if lang == Language::Markdown {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            return vec![Token {
                text: line.to_string(),
                kind: TokenKind::Keyword,
            }];
        }
        if trimmed.starts_with('>') {
            return vec![Token {
                text: line.to_string(),
                kind: TokenKind::Comment,
            }];
        }
    }

    // INI / TOML section headers `[section]`
    if matches!(lang, Language::Ini | Language::Toml) {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            return vec![Token {
                text: line.to_string(),
                kind: TokenKind::Type,
            }];
        }
    }

    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut tokens = Vec::new();
    let comment_prefix = line_comment_prefix(lang);

    while i < len {
        // HTML/XML comments
        if lang == Language::HtmlXml && line[i..].starts_with("<!--") {
            let end = line[i..].find("-->").map_or(len, |pos| i + pos + 3);
            tokens.push(Token {
                text: line[i..end].to_string(),
                kind: TokenKind::Comment,
            });
            i = end;
            continue;
        }

        // Line comments
        if let Some(prefix) = comment_prefix {
            if line[i..].starts_with(prefix) {
                tokens.push(Token {
                    text: line[i..].to_string(),
                    kind: TokenKind::Comment,
                });
                break;
            }
        }
        // INI also supports `;` comments
        if lang == Language::Ini && bytes[i] == b';' {
            tokens.push(Token {
                text: line[i..].to_string(),
                kind: TokenKind::Comment,
            });
            break;
        }

        let ch = match line[i..].chars().next() {
            Some(c) => c,
            None => break,
        };

        // HTML/XML tags (`<tag`, `</tag`, `>`, `/>`)
        if lang == Language::HtmlXml && ch == '<' {
            let start = i;
            i += 1;
            if i < len && bytes[i] == b'/' {
                i += 1;
            }
            while i < len
                && (bytes[i].is_ascii_alphanumeric()
                    || bytes[i] == b'_'
                    || bytes[i] == b'-'
                    || bytes[i] == b':')
            {
                i += 1;
            }
            tokens.push(Token {
                text: line[start..i].to_string(),
                kind: TokenKind::Keyword,
            });
            continue;
        }
        if lang == Language::HtmlXml && (ch == '>' || line[i..].starts_with("/>")) {
            let step = if ch == '>' { 1 } else { 2 };
            tokens.push(Token {
                text: line[i..i + step].to_string(),
                kind: TokenKind::Keyword,
            });
            i += step;
            continue;
        }

        // Shell / PHP variables (`$var`)
        if ch == '$' && matches!(lang, Language::Shell | Language::Php) {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            tokens.push(Token {
                text: line[start..i].to_string(),
                kind: TokenKind::Key,
            });
            continue;
        }

        // Quoted strings (and Markdown inline code backticks)
        if ch == '"' || ch == '\'' || ch == '`' {
            let quote = ch as u8;
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 1 + line[i + 1..].chars().next().map_or(1, char::len_utf8);
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += line[i..].chars().next().map_or(1, char::len_utf8);
            }
            let text = line[start..i].to_string();
            let mut look = i;
            while look < len && bytes[look] == b' ' {
                look += 1;
            }
            let kind = if lang == Language::Json && look < len && bytes[look] == b':' {
                TokenKind::Key
            } else {
                TokenKind::String
            };
            tokens.push(Token { text, kind });
            continue;
        }

        // Numbers
        if ch.is_ascii_digit() {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            tokens.push(Token {
                text: line[start..i].to_string(),
                kind: TokenKind::Number,
            });
            continue;
        }

        // Identifiers / keywords / keys
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-')
            {
                i += 1;
            }
            let word = &line[start..i];
            let mut look = i;
            while look < len && bytes[look] == b' ' {
                look += 1;
            }
            let is_kv_key = (matches!(lang, Language::Yaml | Language::Toml | Language::Css | Language::Ini)
                && look < len
                && (bytes[look] == b':' || bytes[look] == b'='))
                || (lang == Language::HtmlXml && look < len && bytes[look] == b'=');

            let kind = if is_kv_key {
                TokenKind::Key
            } else if is_keyword(word, lang) {
                TokenKind::Keyword
            } else if word.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
                && has_type_names(lang)
            {
                TokenKind::Type
            } else {
                TokenKind::Plain
            };
            tokens.push(Token {
                text: word.to_string(),
                kind,
            });
            continue;
        }

        // Punctuation
        if ch.is_ascii_punctuation() {
            tokens.push(Token {
                text: line[i..i + 1].to_string(),
                kind: TokenKind::Punctuation,
            });
            i += 1;
            continue;
        }

        // Whitespace / Unicode text run
        let start = i;
        while i < len {
            let next_ch = match line[i..].chars().next() {
                Some(c) => c,
                None => break,
            };
            if next_ch.is_ascii_alphanumeric() || next_ch.is_ascii_punctuation() || next_ch == '_'
            {
                break;
            }
            i += next_ch.len_utf8();
        }
        tokens.push(Token {
            text: line[start..i].to_string(),
            kind: TokenKind::Plain,
        });
    }

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_languages_from_filenames_and_names() {
        assert_eq!(Language::from_filename("main.rs"), Language::Rust);
        assert_eq!(Language::from_filename("config.yaml"), Language::Yaml);
        assert_eq!(Language::from_filename("package.json"), Language::Json);
        assert_eq!(Language::from_filename("Dockerfile"), Language::Dockerfile);
        assert_eq!(Language::from_filename("api.dockerfile"), Language::Dockerfile);
        assert_eq!(Language::from_filename("App.java"), Language::Java);
        assert_eq!(Language::from_filename("Main.kt"), Language::Kotlin);
        assert_eq!(Language::from_filename("Program.cs"), Language::CSharp);
        assert_eq!(Language::from_filename("index.php"), Language::Php);
        assert_eq!(Language::from_filename("Gemfile"), Language::Ruby);
        assert_eq!(Language::from_filename("View.swift"), Language::Swift);
        assert_eq!(Language::from_filename("main.dart"), Language::Dart);
        assert_eq!(Language::from_filename("schema.graphql"), Language::Graphql);
        assert_eq!(Language::from_filename("app.ini"), Language::Ini);
        assert_eq!(Language::from_filename("fix.patch"), Language::Diff);
        assert_eq!(Language::from_name("postgres"), Language::Sql);
        assert_eq!(Language::from_name("gql"), Language::Graphql);
        assert_eq!(Language::from_name("c#"), Language::CSharp);
    }

    #[test]
    fn tokenizes_rust_json_and_sql_lines() {
        let rust_tokens = tokenize_line("pub fn hello() -> String { // hi", Language::Rust);
        assert!(rust_tokens
            .iter()
            .any(|t| t.text == "pub" && t.kind == TokenKind::Keyword));
        assert!(rust_tokens
            .iter()
            .any(|t| t.text == "String" && t.kind == TokenKind::Type));
        assert!(rust_tokens
            .iter()
            .any(|t| t.text == "// hi" && t.kind == TokenKind::Comment));

        let json_tokens = tokenize_line(r#"  "port": 2221"#, Language::Json);
        assert!(json_tokens
            .iter()
            .any(|t| t.text == "\"port\"" && t.kind == TokenKind::Key));
        assert!(json_tokens
            .iter()
            .any(|t| t.text == "2221" && t.kind == TokenKind::Number));

        let sql_tokens = tokenize_line(
            "SELECT DISTINCT id FROM users WHERE status = 'ok' ORDER BY id DESC -- end",
            Language::Sql,
        );
        assert!(sql_tokens
            .iter()
            .any(|t| t.text == "DISTINCT" && t.kind == TokenKind::Keyword));
        assert!(sql_tokens
            .iter()
            .any(|t| t.text == "DESC" && t.kind == TokenKind::Keyword));
        assert!(sql_tokens
            .iter()
            .any(|t| t.text == "-- end" && t.kind == TokenKind::Comment));
    }

    #[test]
    fn tokenizes_new_languages_and_utf8() {
        let diff_add = tokenize_line("+added line", Language::Diff);
        assert_eq!(diff_add[0].kind, TokenKind::String);
        let diff_del = tokenize_line("-removed line", Language::Diff);
        assert_eq!(diff_del[0].kind, TokenKind::Keyword);

        let md_h = tokenize_line("# Tiêu đề tiếng Việt", Language::Markdown);
        assert_eq!(md_h[0].kind, TokenKind::Keyword);

        let ini_sec = tokenize_line("[database]", Language::Ini);
        assert_eq!(ini_sec[0].kind, TokenKind::Type);

        let html = tokenize_line(r#"<div class="box"><!-- cmt --></div>"#, Language::HtmlXml);
        assert!(html
            .iter()
            .any(|t| t.text == "<div" && t.kind == TokenKind::Keyword));
        assert!(html
            .iter()
            .any(|t| t.text == "class" && t.kind == TokenKind::Key));
        assert!(html
            .iter()
            .any(|t| t.text == "<!-- cmt -->" && t.kind == TokenKind::Comment));

        let sh = tokenize_line("echo $HOME # đường dẫn", Language::Shell);
        assert!(sh
            .iter()
            .any(|t| t.text == "$HOME" && t.kind == TokenKind::Key));
        assert!(sh
            .iter()
            .any(|t| t.text.starts_with('#') && t.kind == TokenKind::Comment));
    }
}
