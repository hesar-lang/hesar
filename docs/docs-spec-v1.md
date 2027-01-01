# Hesar Documentation System Specification (RFC-001 v1.2)

- **Status:** Final Sign-Off Candidate
- **Authors:** Piyush & Brother (Hesar Core Team)
- **Scope:** Hesar Compiler (Stage-0 Rust → Stage-1 Self-Hosted) & All `--docgen true` Hesar Projects
- **Target Forge:** Public on Codeberg Day 1; Portable to Any Forgejo Instance

---

## 0. Mental Model (TL;DR)

Instead of generating HTML directly from Rust source code (which breaks the moment Hesar becomes self-hosting), Hesar treats documentation like a two-stage compiler:

1. **The Reader (Frontend):** Scans the codebase and produces one language-agnostic middleman file (`doc-ir.json`) containing every function, its docs, its full source code, its signature types, and every internal function it calls.
2. **The Website Maker (Backend):** Combines `doc-ir.json` with timeless Markdown guides (`docs/`) to build a static HTML/CSS site (`./dist/`) featuring dual themes (`minimal-dark` and `latex`).

When Hesar transitions from **Stage-0 (Rust)** to **Stage-1 (Self-Hosted Hesar)**, **only the Reader changes**. The `Doc-IR` contract, the Website Maker, both themes, and all written language guides remain 100% intact.

---

## 1. Core Principles

1. **Zero Dead Ends:** Every function in the project—public or private—is indexed, rendered with its complete body inline, and hyperlinked across both signature types and internal function calls.
2. **Low Writer Friction, High Boundary Rigor:** Missing docs must never block local prototyping. Local builds emit Rust-style warnings; CI enforces hard gates before anything merges to `main`.
3. **Anti-Doc-Rot Guarantee:** Every ` ```hesar ` code example inside documentation is compiled and verified automatically on every Pull Request.
4. **Toolchain Propagation:** Any new tool or project created with `hesar new --docgen true` inherits this exact documentation system automatically.

---

## 2. Pipeline Architecture & Bootstrap Plan

```text
  [Stage-0: rustdoc JSON + Body Resolver] ──┐
                                            ├──▶ doc-ir.json (Doc-IR) ──▶ [Static Renderer] ──▶ ./dist/
  [Stage-1: hesarc --emit-doc-ir]         ──┘             ▲
                                                          │
                                              [Timeless Markdown Specs]
```

### 2.1 Stage-0 Frontend (Current — Rust)
To avoid reinventing Rust's type system while capturing full function bodies and intra-body calls:
* **Primary Metadata (`rustdoc` JSON):** Nightly `rustdoc --output-format json --document-private-items` serves as the authoritative source for crate items, visibility, docstrings, source file/line spans, and **`types_referenced`** inside signatures.
* **Intra-Body Call Resolution (Body Resolver):** Because `rustdoc` JSON records only `has_body: bool` and omits function body ASTs/statements, Stage-0 pairs `rustdoc` JSON with a lightweight body-span call extractor (`ra_ap_ide` or a `syn` body visitor matched against the `rustdoc` item index) strictly to resolve `calls` inside `source.body`.
* **Macro Policy (v1):** Macro invocations inside function bodies are treated as **opaque syntax** (left unexpanded) so the rendered function body stays readable and matches what the programmer wrote.

### 2.2 Stage-1 Frontend (Self-Hosted — Hesar)
* Once Hesar compiles itself, the Stage-0 Rust extractor is retired and `hesarc --emit-doc-ir` emits the identical `doc-ir.json` directly from Hesar's own AST and typechecker.

### 2.3 Prose Separation & Clean Replacement Policy
* **Part I — Language & Architecture Prose (`docs/`):** Written in Markdown. **Prose must never hardcode source file paths (e.g., `src/parser.rs`).** Prose links to implementation items exclusively via **stable logical symbol IDs** (e.g., `[[cite:parser::parse_expr]]`).
* **Part II — Code Internals:** Generated exclusively from `Doc-IR`.
* **Stage-0 → Stage-1 Transition:** **Clean replacement.** Stage-0 Rust documentation is preserved permanently under a git tag (e.g., `v0.9-rust-final`). Live `main` branch documentation always reflects only the current Stage-1 self-hosted truth.

---

## 3. Visibility Rules & Cognitive-Load Policy

Documentation requirements follow **strict file boundaries** to keep writer friction low while guaranteeing clean module contracts for auditors:

| Visibility | Stage-0 (Rust) | Stage-1 (Hesar) | Doc Block Required? | Indexed & Full Source Rendered? | Types & Internal Calls Cited? |
| :--- | :--- | :--- | :---: | :---: | :---: |
| **Boundary / Exported** | `pub`, `pub(crate)`, `pub(super)` | Non-`priv` items | **YES (Mandatory)** | **YES** | **YES** |
| **File-Private** | Private `fn` (no `pub`) | `priv` items | **NO (Optional)** | **YES** | **YES** |

### Rationale
* `priv` functions in Hesar are strictly file-scoped and physically uncallable from outside their file.
* Exempting `priv` helpers from mandatory prose doc blocks encourages clean, small-function refactoring instead of bloated functions or trivial boilerplate comments.
* Because `priv` functions remain **fully indexed, source-visible, and citation-linked**, an auditor reading a public function can click any `priv` call inside it and immediately inspect the helper's full body and downstream calls.
* If a `priv` helper contains subtle invariants, an optional doc block is permitted and rendered normally.

---

## 4. Function Page Layout & Citation Behavior

Every function documentation page displays:

1. **Interactive Signature & Metadata:** Canonical ID, module path, visibility badge, source location, and **clickable custom types** (`Block`, `SemaErr`, etc.) mapped from `types_referenced`.
2. **Documentation Prose:** Rendered from `docs_markdown` (if present).
3. **Complete Inline Source Body:** The entire function body rendered directly on the page (macros unexpanded).
4. **Call-Site Citations Inside the Body:**
   * **Internal / Project Calls:** Every call targeting a function inside the workspace/project is **directly hyperlinked** to the callee's page and annotated with an academic superscript (`[1]`, `[2]`, …).
   * **External / `std` Calls:** Standard library and external dependency calls are **excluded** from numbered `[n]` citations to avoid bibliography clutter (cleanly styled; optional external doc links).
5. **References Block:** Numbered academic bibliography right beneath the function body (`[1] sema::enter_scope — src/sema/scope.rs:18`).
6. **Called By (Backlinks):** Auto-generated reverse index showing every function, type reference, and prose section (`§4.1`) that links to this item.

### Visual Structure Example
```text
§ 2.4.1  sema::check_block
─────────────────────────────────────────────────────────────────────────
pub fn check_block(&mut self, block: &Block) -> Result<Type, SemaErr>
                                      ^^^^^                   ^^^^^^^
                             (link -> ast::Block)       (link -> SemaErr)

Validates all statements within a lexical block and verifies return paths.

  pub fn check_block(&mut self, block: &Block) -> Result<Type, SemaErr> {
      self.enter_scope()[1];
      for stmt in &block.stmts {
          self.check_stmt(stmt)[2]?;
      }
      self.exit_scope()[3]
  }

References
  [1] sema::enter_scope   (src/sema/scope.rs:18)
  [2] sema::check_stmt    (src/sema/stmt.rs:54)
  [3] sema::exit_scope    (src/sema/scope.rs:29)

Cited By
  • Language Spec §4.1 (Lexical Scoping)
  • sema::check_fn
```

---

## 5. `Doc-IR` Contract (Schema v1.2)

All frontends must emit UTF-8 JSON conforming to this contract:
* `types_referenced` byte offsets (`byte_start`, `byte_end`) are relative to `signature`.
* `calls` byte offsets (`byte_start`, `byte_end`) are relative to `source.body`.

```json
{
  "schema_version": "1.2",
  "project": {
    "name": "hesar",
    "stage": "stage0-rust",
    "commit": "abc1234"
  },
  "items": [
    {
      "id": "hesar::sema::check_block",
      "kind": "function",
      "visibility": "public",
      "module": "hesar::sema",
      "signature": "pub fn check_block(&mut self, block: &Block) -> Result<Type, SemaErr>",
      "types_referenced": [
        {
          "name": "Block",
          "target_id": "hesar::ast::Block",
          "byte_start": 38,
          "byte_end": 43
        },
        {
          "name": "Type",
          "target_id": "hesar::types::Type",
          "byte_start": 56,
          "byte_end": 60
        },
        {
          "name": "SemaErr",
          "target_id": "hesar::sema::SemaErr",
          "byte_start": 62,
          "byte_end": 69
        }
      ],
      "docs_markdown": "Validates all statements within a lexical block...",
      "source": {
        "file": "src/sema/block.rs",
        "start_line": 42,
        "body": "pub fn check_block(...) { ... }"
      },
      "calls": [
        {
          "target_id": "hesar::sema::enter_scope",
          "kind": "internal",
          "byte_start": 74,
          "byte_end": 90,
          "citation_index": 1
        }
      ]
    }
  ]
}
```

---

## 6. Rendering & Dual-Theme System

### 6.1 Rendering Layer (v1)
* **Pure Semantic HTML + CSS:** Zero runtime JS frameworks required for reading. Preserves native browser `Ctrl+F`, text selection, accessibility, offline usage, and clean print/PDF output.
* **Deferred Roadmap Note:** Dynamic layout-measurement engines (e.g., `Pretext`) for collision-free floating marginalia or virtualized massive call graphs are explicitly **deferred beyond v1**.

### 6.2 Themes (`localStorage`-persisted `html[data-theme="..."]`)
1. **`minimal-dark` (Default):**
   * Targets low-level systems engineers first with a zero-distraction canvas (`#0c0d10`), sharp monospace code, clean sans-serif prose, and quiet syntax highlighting.
2. **`latex` (Instant Toggle):**
   * Academic monograph aesthetic: warm paper canvas (`#fcfbf7`), ink text (`#141414`), `Latin Modern Roman` / `CMU Serif` + `Latin Modern Mono` (or `Iosevka`), `0.5pt` hairline rules, numbered sections (`1`, `1.1`, `1.1.1`), theorem/invariant callouts, and formal reference lists—without forcing artificial math formulas.

---

## 7. Local Ergonomics, Doctests & CI Gates

When `[docs] enforce = true` is active in `hesar.toml`:

| Command / Context | Missing Non-`priv` Docs | Broken `[[cite:...]]`, Type, or Call Link | Failing ` ```hesar ` Doctest | Exit Status |
| :--- | :---: | :---: | :---: | :--- |
| **`hesar build` (Local Dev)** | Rust-style `warning` | Rust-style `warning` | *Skipped for fast iteration* | **Exit 0 (Never blocks dev)** |
| **`hesar doc check` (Local / CI)** | **Hard Error** | **Hard Error** | **Hard Error** | **Exit 1 (Blocks PR merge)** |
| **`hesar doc build`** | Warning / Strict flag | **Hard Error** | *Verified via `doc check`* | Emits static site `./dist/` |

### 7.1 Doctest Enforcement Rules
* `hesar doc check` extracts every fenced ` ```hesar ` code block across `docs/` **and** all `docs_markdown` fields inside `Doc-IR`, and compiles them with Hesar.
* Any example that fails to compile triggers a **Hard Error** (with file/line diagnostics) and fails CI.
* **Supported Block Modifiers:**
  * ` ```hesar,no_run ` — Must parse and typecheck cleanly; execution skipped (for destructive/I/O demos).
  * ` ```hesar,compile_fail ` — Asserts that an invalid snippet *must* fail compilation (for error/diagnostic specs).
  * ` ```hesar,ignore ` — Exempts incomplete pseudo-syntax snippets (flagged during PR review).

---

## 8. Project Scaffolding (`hesar new --docgen true`)

To make documentation discipline standard across every tool built in Hesar, `hesar new <project> --docgen true` (or `hesar init --docgen`) generates:

### 8.1 `hesar.toml` Configuration
```toml
[package]
name = "my-tool"
version = "0.1.0"

[docs]
enforce = true
require_docs_for = "non-priv"
cite_internal_calls = true
cite_external_calls = false
run_doctests = true
default_theme = "minimal-dark"
themes = ["minimal-dark", "latex"]
```

### 8.2 Scaffolded Files
```text
my-tool/
├── hesar.toml
├── docs/
│   ├── guide/                  # User & architecture narrative
│   └── spec/                   # Formal specifications (uses [[cite:...]] IDs)
├── src/
└── .forgejo/
    ├── PULL_REQUEST_TEMPLATE.md
    └── workflows/
        └── doc-gate.yml        # Runs `hesar doc check`, `hesar doc build`, & pages deploy
```

---

## 9. Hosting, Forgejo Governance & CI Workflow

* **Public from Day 1:** Open-source on Codeberg (`git-pages`) deploying directly from the main repository.
* **Forge-Agnostic Portability:** All workflows use standard `.forgejo/workflows/` and emit static `./dist/` output so moving to any self-hosted Forgejo instance (with `git-pages`, Caddy, or Nginx) requires changing only the deploy step.
* **Protected `main` Branch Rules:**
  1. Direct pushes blocked.
  2. Requires maintainer approval (Piyush / Brother).
  3. Requires passing `.forgejo/workflows/doc-gate.yml` (`hesar doc check` + `hesar doc build`).
  4. On merge to `main`, CI automatically publishes `./dist/` to the `pages` branch (`git-pages`).

---

## 10. Frozen Executive Decisions & Final Sign-Off

| ID | Decision |
| :--- | :--- |
| **Q1** | **Stage-0 Extractor:** `rustdoc --output-format json --document-private-items` (items, visibility, docs, spans, `types_referenced`) + lightweight body-span call resolver for intra-body `calls`. |
| **Q2** | **Macros:** Opaque syntax in v1 (unexpanded inside rendered function bodies). |
| **Q3** | **Stage-0 Archive:** Clean replacement on `main`; Stage-0 Rust preserved permanently via git tag (e.g., `v0.9-rust-final`). |
| **Q4** | **Hosting & Repo:** Public on Codeberg Day 1; Codeberg Pages deployed from main repo; Forgejo-portable. |
| **Q5** | **Default Theme:** `minimal-dark` default; `latex` one-click toggle. |
| **Add-1** | `types_referenced` array included in `Doc-IR` for clickable signature types. |
| **Add-2** | ` ```hesar ` Doctests compiled and enforced as Hard Errors by `hesar doc check`. |

**Final Sign-Off:** `[ ] Piyush`  `[ ] Brother`
