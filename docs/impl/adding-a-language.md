# Adding a language

1. Add the official Tree-sitter grammar crate to workspace dependencies.
2. Add an extension mapping in `detect_language`.
3. Add one `LanguageDefinition` entry.
4. Provide four declarative queries:
   - definitions with `@definition.<kind>` and `@name`;
   - calls with `@call.name`;
   - imports with `@import.path`;
   - branch points with `@branch`.
5. Add parser tests with a small valid snippet and a malformed snippet.
6. Run the fuzz target against the updated registry.

Do not add a regex parser, custom lexer, or language-specific graph implementation. Exact semantic resolution, when needed, belongs in an optional compiler/LSP adapter outside the universal crawler.
