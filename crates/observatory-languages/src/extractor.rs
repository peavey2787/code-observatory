use anyhow::{Context, Result};
use observatory_domain::{LanguageKind, SourceRange, SymbolKind, Visibility};
use streaming_iterator::StreamingIterator;
use tree_sitter::{Node, Parser, Query, QueryCursor};

use crate::definition_for;

#[derive(Debug, Clone)]
pub struct RawSymbol {
    pub name: String,
    pub kind: SymbolKind,
    pub visibility: Visibility,
    pub range: SourceRange,
    pub signature: String,
    pub complexity: usize,
    pub is_test: bool,
}

#[derive(Debug, Clone)]
pub struct RawCall {
    pub name: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct RawImport {
    pub path: String,
    pub line: usize,
}

#[derive(Debug, Clone, Default)]
pub struct ParsedFile {
    pub symbols: Vec<RawSymbol>,
    pub calls: Vec<RawCall>,
    pub imports: Vec<RawImport>,
    pub branch_lines: Vec<usize>,
    pub parse_error_count: usize,
}

pub fn parse_source(kind: LanguageKind, source: &str) -> Result<ParsedFile> {
    let Some(definition) = definition_for(kind) else {
        return Ok(ParsedFile::default());
    };

    let mut parser = Parser::new();
    parser
        .set_language(&definition.language)
        .with_context(|| format!("install {} Tree-sitter grammar", kind.display_name()))?;
    let tree = parser.parse(source, None).context("Tree-sitter returned no syntax tree")?;
    let root = tree.root_node();

    let mut parsed = ParsedFile {
        parse_error_count: count_error_nodes(root),
        ..ParsedFile::default()
    };
    match capture_lines(
        &definition.language,
        definition.complexity_query,
        root,
        source,
        "branch",
    ) {
        Ok(lines) => parsed.branch_lines = lines,
        Err(_) => parsed.parse_error_count = parsed.parse_error_count.saturating_add(1),
    }
    match capture_texts(
        &definition.language,
        definition.call_query,
        root,
        source,
        "call.name",
    ) {
        Ok(calls) => {
            parsed.calls = calls
                .into_iter()
                .map(|(name, line)| RawCall { name, line })
                .collect();
        }
        Err(_) => parsed.parse_error_count = parsed.parse_error_count.saturating_add(1),
    }
    match capture_texts(
        &definition.language,
        definition.import_query,
        root,
        source,
        "import.path",
    ) {
        Ok(imports) => {
            parsed.imports = imports
                .into_iter()
                .map(|(path, line)| RawImport {
                    path: strip_quotes(&path),
                    line,
                })
                .collect();
        }
        Err(_) => parsed.parse_error_count = parsed.parse_error_count.saturating_add(1),
    }
    match extract_symbols(
        &definition.language,
        definition.symbol_query,
        root,
        source,
        &parsed.branch_lines,
    ) {
        Ok(symbols) => parsed.symbols = symbols,
        Err(_) => parsed.parse_error_count = parsed.parse_error_count.saturating_add(1),
    }
    Ok(parsed)
}

fn extract_symbols(
    language: &tree_sitter::Language,
    query_text: &str,
    root: Node<'_>,
    source: &str,
    branch_lines: &[usize],
) -> Result<Vec<RawSymbol>> {
    let query = Query::new(language, query_text).context("compile symbol query")?;
    let capture_names = query.capture_names();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, root, source.as_bytes());
    let mut output = Vec::new();

    while let Some(query_match) = matches.next() {
        let mut definition = None;
        let mut name = None;
        let mut kind = SymbolKind::Unknown;
        for capture in query_match.captures {
            let capture_name = capture_names[capture.index as usize];
            if capture_name == "name" {
                name = capture.node.utf8_text(source.as_bytes()).ok().map(str::to_owned);
            } else if let Some(value) = capture_name.strip_prefix("definition.") {
                definition = Some(capture.node);
                kind = symbol_kind(value);
            }
        }
        let (Some(node), Some(name)) = (definition, name) else {
            continue;
        };
        let range = node_range(node);
        let complexity = 1 + branch_lines
            .iter()
            .filter(|line| **line >= range.start_line && **line <= range.end_line)
            .count();
        let signature = signature_for(node, source);
        output.push(RawSymbol {
            visibility: visibility_for(&signature),
            is_test: is_test_symbol(&name, &signature),
            name,
            kind,
            range,
            signature,
            complexity,
        });
    }
    output.sort_by_key(|symbol| (symbol.range.start_line, symbol.range.start_column));
    output.dedup_by(|left, right| {
        left.name == right.name && left.range.start_line == right.range.start_line && left.kind == right.kind
    });
    Ok(output)
}

fn capture_lines(
    language: &tree_sitter::Language,
    query_text: &str,
    root: Node<'_>,
    source: &str,
    capture_filter: &str,
) -> Result<Vec<usize>> {
    Ok(capture_texts(language, query_text, root, source, capture_filter)?
        .into_iter()
        .map(|(_, line)| line)
        .collect())
}

fn capture_texts(
    language: &tree_sitter::Language,
    query_text: &str,
    root: Node<'_>,
    source: &str,
    capture_filter: &str,
) -> Result<Vec<(String, usize)>> {
    let query = Query::new(language, query_text).context("compile Tree-sitter query")?;
    let capture_names = query.capture_names();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, root, source.as_bytes());
    let mut output = Vec::new();
    while let Some(query_match) = matches.next() {
        for capture in query_match.captures {
            if capture_names[capture.index as usize] != capture_filter {
                continue;
            }
            if let Ok(text) = capture.node.utf8_text(source.as_bytes()) {
                output.push((text.to_owned(), capture.node.start_position().row + 1));
            }
        }
    }
    Ok(output)
}

fn count_error_nodes(root: Node<'_>) -> usize {
    let mut count = usize::from(root.is_error() || root.is_missing());
    let mut cursor = root.walk();
    for child in root.children(&mut cursor) {
        count += count_error_nodes(child);
    }
    count
}

fn node_range(node: Node<'_>) -> SourceRange {
    let start = node.start_position();
    let end = node.end_position();
    SourceRange {
        start_line: start.row + 1,
        start_column: start.column + 1,
        end_line: end.row + 1,
        end_column: end.column + 1,
    }
}

fn signature_for(node: Node<'_>, source: &str) -> String {
    let start = node.start_byte();
    let end = node.end_byte().min(source.len());
    let body = &source[start..end];
    let first = body.lines().next().unwrap_or_default().trim();
    let mut characters = first.chars();
    let shortened = characters.by_ref().take(180).collect::<String>();
    if characters.next().is_some() {
        format!("{shortened}…")
    } else {
        shortened
    }
}

fn visibility_for(signature: &str) -> Visibility {
    let trimmed = signature.trim_start();
    if trimmed.starts_with("pub ") || trimmed.starts_with("pub(") || trimmed.starts_with("public ") {
        Visibility::Public
    } else if trimmed.starts_with("protected ") {
        Visibility::Protected
    } else if trimmed.starts_with("internal ") {
        Visibility::Internal
    } else {
        Visibility::Private
    }
}

fn is_test_symbol(name: &str, signature: &str) -> bool {
    name.starts_with("test_")
        || name.ends_with("_test")
        || signature.contains("#[test]")
        || signature.contains("[Test]")
}

fn symbol_kind(value: &str) -> SymbolKind {
    match value {
        "function" => SymbolKind::Function,
        "method" => SymbolKind::Method,
        "class" => SymbolKind::Class,
        "struct" => SymbolKind::Struct,
        "interface" => SymbolKind::Interface,
        "trait" => SymbolKind::Trait,
        "enum" => SymbolKind::Enum,
        "module" => SymbolKind::Module,
        "constant" => SymbolKind::Constant,
        "type" => SymbolKind::TypeAlias,
        _ => SymbolKind::Unknown,
    }
}

fn strip_quotes(value: &str) -> String {
    value.trim().trim_matches(['\'', '"', '<', '>']).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_rust_symbols_and_calls() {
        let parsed = parse_source(
            LanguageKind::Rust,
            "pub fn outer() { if ready() { inner(); } }\nfn inner() {}\n",
        )
        .expect("parse Rust");
        assert!(parsed.symbols.iter().any(|symbol| symbol.name == "outer"));
        assert!(parsed.calls.iter().any(|call| call.name == "inner"));
    }

    #[test]
    fn extracts_python_symbols() {
        let parsed = parse_source(LanguageKind::Python, "def run():\n    return work()\n")
            .expect("parse Python");
        assert_eq!(parsed.symbols[0].name, "run");
    }
}
