# Product specification

## Purpose

Code Observatory is a codebase comprehension and governance environment. Its default action is observation, not editing. It continuously builds a four-layer model:

1. physical files and folders;
2. Tree-sitter definitions and syntax structure;
3. imports, calls, and confidence-scored cross-references;
4. Git changes, history, and temporal coupling.

The model answers five questions quickly:

- What exists?
- How is it connected?
- What changed?
- What quality or structure regressed?
- Which APIs, behaviors, callers, and tests are affected?

## Primary workflows

### Open and observe

The user opens any local project. Observatory-owned state is created outside the inspected tree under the user state directory, keyed by the canonical project path. The application scans without holding source-file handles, imports Git and LCOV data when available, and publishes one immutable repository snapshot.

### Navigate visually

The Observe workspace is the primary navigation surface. It provides three switchable views:

- **Files and folders** — exact physical containment arranged from top to bottom with click-to-drill folder focus.
- **Symbols** — classes, interfaces, traits, structures, functions, and methods linked by exact containment plus incoming, outgoing, and unresolved references with confidence labels.
- **Dependencies** — file and reference neighborhoods with pan, zoom, depth control, unresolved targets, and visible confidence scores.

Selecting a node or link populates a responsive Actions section that can be hidden per project. File actions include opening the editor, copying contents or paths, revealing the item in the system file manager, and launching a selected `.sh` file through Bash in a visible terminal. Folder actions include a file manifest and Copy all files as text, which preserves UTF-8 files directly and represents binary files as hexadecimal text. Guarded management supports create, rename, staged cut/paste, move to external Observatory Trash, and immediate undo; it never silently overwrites an existing path. Breadcrumbs preserve location while drilling down and can return directly to any ancestor. Search applies to paths, symbol names, and symbol roles.

Every visible depth groups folders first, then case-insensitive README files, then user-defined file groups, Git metadata, Rust/Cargo files, and remaining files. One-click quick views show only folders, only README files, or only Rust/Cargo files; Reset restores the default visibility state. Users can create project-specific groups from comma-separated extensions and exact filenames, assign each group a color, reorder it, and toggle its visibility. Built-in categories retain independent colors and visibility controls. Every graph node has a compact hide control. Hidden nodes persist per project and can be restored individually or all at once from the hidden-items panel. Clicking a depth background selects it in Actions, where its saved name, description, and background color can be edited. Depth metadata follows the owning folder across branch expansion and focused-root changes: the project root begins as `Root`, and every child section uses the name and description of the parent folder whose contents it displays. Bands with no descendable folders use a second outline and a leaf-depth marker.

Observe is the single repository-mapping workspace; there is no parallel list-only mapping surface. Filters and view settings and Actions appear side by side at desktop widths, followed by a dedicated Breadcrumbs section and Graph view section; narrow layouts stack collapsible sections. Graph nodes wrap long names and grow vertically. The physical topology is collected independently from source indexing: Git-ignored paths, binary and non-UTF-8 files, oversized files, empty directories, and files excluded from metrics remain navigable. Topology begins with only the focused root. Clicking a folder toggles its direct children without an arbitrary depth cap. Every expanded parent owns an independent bordered section; sections produced by different parents at the same numeric depth are placed side by side instead of merged. Clicking a second sibling folder adds another section on the same horizontal depth row, while clicking an expanded folder again or using its section-level × button removes that branch and every descendant section. Each node has a non-overlapping × button that immediately hides it; hidden folders also hide their subtrees and can be restored individually or all at once. Review entries target and reveal their exact file in Observe. Graph controls live in the Graph view section as one consolidated toolbar: zoom, Fit view, Expand all levels, Project root, hidden items, and color customization. The canvas grows with its rendered branches instead of clipping at a fixed height, so navigation continues through arbitrary repository depth. The graph contains no instructional footer text.

### Correct inferred relationships

Cross-language links may be probabilistic. The Actions section shows a confidence category and numeric score. A user may override confidence, retarget a link to the correct symbol, suppress an incorrect link, or clear a prior correction. Corrections are saved per project and applied before impact analysis.

### Review changes

The diff view displays the working-tree patch. The impact view maps changed files to public symbols, executable definitions, callers, temporally coupled files, and tests. Observatory-owned state is excluded from crawling, Git status, diff, and impact.

### Govern structure

Basic settings control automatic review and subjective team choices such as lines per file, functions per file, complexity, readability, coverage, and duplication. Advanced policy supports per-language overrides and generic structure locks. Both policy levels are saved per project outside the inspected repository.

### Edit deliberately

The editor is a fallback tool. A source save uses the project write lease, a content-hash precondition, an external backup, and same-directory replacement. A detected concurrent edit aborts the save and preserves the in-memory buffer.

## Non-goals

- Replacing a full language compiler or language server.
- Claiming exact cross-language type resolution from names alone.
- Acting as a security sandbox for arbitrary processes with the same OS permissions.
- Holding project files open or using mandatory source-file locks during analysis.
- Becoming a configuration platform with hundreds of independent toggles.

## Validation commands

Projects may opt into continuous test or verification commands in the advanced policy. Each command is a program plus argument vector rather than a shell string. The reviewer records status, exit code, duration, and bounded output. A timeout terminates the child process and reports a warning; a non-zero exit reports an error. Commands are not enabled by default because appropriate validation is project-specific and may be expensive.
