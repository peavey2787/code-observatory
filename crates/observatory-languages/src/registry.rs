use std::path::Path;

use observatory_domain::LanguageKind;
use tree_sitter::Language;

#[derive(Clone)]
pub struct LanguageDefinition {
    pub kind: LanguageKind,
    pub language: Language,
    pub symbol_query: &'static str,
    pub call_query: &'static str,
    pub import_query: &'static str,
    pub complexity_query: &'static str,
    pub comment_prefixes: &'static [&'static str],
}

#[must_use]
pub fn detect_language(path: &Path) -> LanguageKind {
    let extension = path.extension().and_then(|value| value.to_str()).unwrap_or_default();
    match extension.to_ascii_lowercase().as_str() {
        "rs" => LanguageKind::Rust,
        "py" | "pyi" => LanguageKind::Python,
        "js" | "mjs" | "cjs" | "jsx" => LanguageKind::JavaScript,
        "ts" | "mts" | "cts" => LanguageKind::TypeScript,
        "tsx" => LanguageKind::Tsx,
        "go" => LanguageKind::Go,
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => LanguageKind::Cpp,
        "cs" => LanguageKind::CSharp,
        "json" => LanguageKind::Json,
        "toml" => LanguageKind::Toml,
        "yaml" | "yml" => LanguageKind::Yaml,
        "md" | "mdx" => LanguageKind::Markdown,
        "sh" | "bash" => LanguageKind::Shell,
        _ => LanguageKind::Other,
    }
}

#[must_use]
pub fn definition_for(kind: LanguageKind) -> Option<LanguageDefinition> {
    match kind {
        LanguageKind::Rust => Some(LanguageDefinition {
            kind,
            language: tree_sitter_rust::LANGUAGE.into(),
            symbol_query: RUST_SYMBOLS,
            call_query: RUST_CALLS,
            import_query: RUST_IMPORTS,
            complexity_query: RUST_COMPLEXITY,
            comment_prefixes: &["//", "/*", "*"],
        }),
        LanguageKind::Python => Some(LanguageDefinition {
            kind,
            language: tree_sitter_python::LANGUAGE.into(),
            symbol_query: PYTHON_SYMBOLS,
            call_query: PYTHON_CALLS,
            import_query: PYTHON_IMPORTS,
            complexity_query: PYTHON_COMPLEXITY,
            comment_prefixes: &["#"],
        }),
        LanguageKind::JavaScript => Some(LanguageDefinition {
            kind,
            language: tree_sitter_javascript::LANGUAGE.into(),
            symbol_query: JAVASCRIPT_SYMBOLS,
            call_query: JAVASCRIPT_CALLS,
            import_query: JAVASCRIPT_IMPORTS,
            complexity_query: JAVASCRIPT_COMPLEXITY,
            comment_prefixes: &["//", "/*", "*"],
        }),
        LanguageKind::TypeScript => Some(LanguageDefinition {
            kind,
            language: tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            symbol_query: TYPESCRIPT_SYMBOLS,
            call_query: JAVASCRIPT_CALLS,
            import_query: JAVASCRIPT_IMPORTS,
            complexity_query: JAVASCRIPT_COMPLEXITY,
            comment_prefixes: &["//", "/*", "*"],
        }),
        LanguageKind::Tsx => Some(LanguageDefinition {
            kind,
            language: tree_sitter_typescript::LANGUAGE_TSX.into(),
            symbol_query: TYPESCRIPT_SYMBOLS,
            call_query: JAVASCRIPT_CALLS,
            import_query: JAVASCRIPT_IMPORTS,
            complexity_query: JAVASCRIPT_COMPLEXITY,
            comment_prefixes: &["//", "/*", "*"],
        }),
        LanguageKind::Go => Some(LanguageDefinition {
            kind,
            language: tree_sitter_go::LANGUAGE.into(),
            symbol_query: GO_SYMBOLS,
            call_query: GO_CALLS,
            import_query: GO_IMPORTS,
            complexity_query: GO_COMPLEXITY,
            comment_prefixes: &["//", "/*", "*"],
        }),
        LanguageKind::Cpp => Some(LanguageDefinition {
            kind,
            language: tree_sitter_cpp::LANGUAGE.into(),
            symbol_query: CPP_SYMBOLS,
            call_query: CPP_CALLS,
            import_query: CPP_IMPORTS,
            complexity_query: CPP_COMPLEXITY,
            comment_prefixes: &["//", "/*", "*"],
        }),
        LanguageKind::CSharp => Some(LanguageDefinition {
            kind,
            language: tree_sitter_c_sharp::LANGUAGE.into(),
            symbol_query: CSHARP_SYMBOLS,
            call_query: CSHARP_CALLS,
            import_query: CSHARP_IMPORTS,
            complexity_query: CSHARP_COMPLEXITY,
            comment_prefixes: &["//", "/*", "*"],
        }),
        _ => None,
    }
}

const RUST_SYMBOLS: &str = r#"
(function_item name: (identifier) @name) @definition.function
(struct_item name: (type_identifier) @name) @definition.struct
(enum_item name: (type_identifier) @name) @definition.enum
(trait_item name: (type_identifier) @name) @definition.trait
(type_item name: (type_identifier) @name) @definition.type
(mod_item name: (identifier) @name) @definition.module
(const_item name: (identifier) @name) @definition.constant
"#;
const RUST_CALLS: &str = r#"
(call_expression function: (identifier) @call.name)
(call_expression function: (field_expression field: (field_identifier) @call.name))
(macro_invocation macro: (identifier) @call.name)
"#;
const RUST_IMPORTS: &str = "(use_declaration argument: (_) @import.path)";
const RUST_COMPLEXITY: &str = r#"
(if_expression) @branch
(match_arm) @branch
(for_expression) @branch
(while_expression) @branch
(loop_expression) @branch
(binary_expression) @branch
"#;

const PYTHON_SYMBOLS: &str = r#"
(function_definition name: (identifier) @name) @definition.function
(class_definition name: (identifier) @name) @definition.class
"#;
const PYTHON_CALLS: &str = r#"
(call function: (identifier) @call.name)
(call function: (attribute attribute: (identifier) @call.name))
"#;
const PYTHON_IMPORTS: &str = r#"
(import_statement name: (_) @import.path)
(import_from_statement module_name: (_) @import.path)
"#;
const PYTHON_COMPLEXITY: &str = r#"
(if_statement) @branch
(elif_clause) @branch
(for_statement) @branch
(while_statement) @branch
(except_clause) @branch
(conditional_expression) @branch
(boolean_operator) @branch
"#;

const JAVASCRIPT_SYMBOLS: &str = r#"
(function_declaration name: (identifier) @name) @definition.function
(class_declaration name: (identifier) @name) @definition.class
(method_definition name: (property_identifier) @name) @definition.method
(variable_declarator name: (identifier) @name value: [(arrow_function) (function_expression)]) @definition.function
"#;
const TYPESCRIPT_SYMBOLS: &str = r#"
(function_declaration name: (identifier) @name) @definition.function
(class_declaration name: (type_identifier) @name) @definition.class
(interface_declaration name: (type_identifier) @name) @definition.interface
(type_alias_declaration name: (type_identifier) @name) @definition.type
(method_definition name: (property_identifier) @name) @definition.method
(variable_declarator name: (identifier) @name value: [(arrow_function) (function_expression)]) @definition.function
"#;
const JAVASCRIPT_CALLS: &str = r#"
(call_expression function: (identifier) @call.name)
(call_expression function: (member_expression property: (property_identifier) @call.name))
"#;
const JAVASCRIPT_IMPORTS: &str = r#"
(import_statement source: (string) @import.path)
(call_expression function: (identifier) @require (#eq? @require "require") arguments: (arguments (string) @import.path))
"#;
const JAVASCRIPT_COMPLEXITY: &str = r#"
(if_statement) @branch
(switch_case) @branch
(for_statement) @branch
(for_in_statement) @branch
(while_statement) @branch
(do_statement) @branch
(catch_clause) @branch
(ternary_expression) @branch
(binary_expression) @branch
"#;

const GO_SYMBOLS: &str = r#"
(function_declaration name: (identifier) @name) @definition.function
(method_declaration name: (field_identifier) @name) @definition.method
(type_spec name: (type_identifier) @name type: (struct_type)) @definition.struct
(type_spec name: (type_identifier) @name type: (interface_type)) @definition.interface
(type_spec name: (type_identifier) @name) @definition.type
(const_spec name: (identifier) @name) @definition.constant
"#;
const GO_CALLS: &str = r#"
(call_expression function: (identifier) @call.name)
(call_expression function: (selector_expression field: (field_identifier) @call.name))
"#;
const GO_IMPORTS: &str = r#"
(import_spec path: (interpreted_string_literal) @import.path)
"#;
const GO_COMPLEXITY: &str = r#"
(if_statement) @branch
(expression_case) @branch
(default_case) @branch
(for_statement) @branch
(type_case) @branch
(binary_expression) @branch
"#;

const CPP_SYMBOLS: &str = r#"
(function_definition declarator: (function_declarator declarator: (identifier) @name)) @definition.function
(function_definition declarator: (function_declarator declarator: (qualified_identifier name: (identifier) @name))) @definition.function
(class_specifier name: (type_identifier) @name) @definition.class
(struct_specifier name: (type_identifier) @name) @definition.struct
(enum_specifier name: (type_identifier) @name) @definition.enum
(type_definition declarator: (type_identifier) @name) @definition.type
"#;
const CPP_CALLS: &str = r#"
(call_expression function: (identifier) @call.name)
(call_expression function: (field_expression field: (field_identifier) @call.name))
"#;
const CPP_IMPORTS: &str = r#"
(preproc_include path: (_) @import.path)
"#;
const CPP_COMPLEXITY: &str = r#"
(if_statement) @branch
(case_statement) @branch
(for_statement) @branch
(range_based_for_statement) @branch
(while_statement) @branch
(do_statement) @branch
(catch_clause) @branch
(conditional_expression) @branch
(binary_expression) @branch
"#;

const CSHARP_SYMBOLS: &str = r#"
(method_declaration name: (identifier) @name) @definition.method
(constructor_declaration name: (identifier) @name) @definition.method
(class_declaration name: (identifier) @name) @definition.class
(struct_declaration name: (identifier) @name) @definition.struct
(interface_declaration name: (identifier) @name) @definition.interface
(enum_declaration name: (identifier) @name) @definition.enum
(delegate_declaration name: (identifier) @name) @definition.type
"#;
const CSHARP_CALLS: &str = r#"
(invocation_expression function: (identifier) @call.name)
(invocation_expression function: (member_access_expression name: (identifier) @call.name))
"#;
const CSHARP_IMPORTS: &str = r#"
(using_directive (_) @import.path)
"#;
const CSHARP_COMPLEXITY: &str = r#"
(if_statement) @branch
(switch_section) @branch
(for_statement) @branch
(for_each_statement) @branch
(while_statement) @branch
(do_statement) @branch
(catch_clause) @branch
(conditional_expression) @branch
(binary_expression) @branch
"#;
