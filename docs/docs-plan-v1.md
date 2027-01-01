# Hesar Documentation System — Parallel Implementation Plan

- **Goal:** Ship the v1 documentation pipeline (`RFC-001 v1.2`) without blocking ongoing Cranelift/Parser work in `bootstrap/`.
- **Rule of Isolation:** Every step and track below **compiles and runs independently**. No track needs to wait on another track's unfinished code.
- **Target Location for New Tooling:** `tools/hesar-doc/` (kept completely separate from `bootstrap/Cargo.toml` so compiler builds stay fast and conflict-free).

---

## Target Directory Additions

```text
.
├── bootstrap/                  # Untouched by docgen tracks (Cranelift/Parser stays clean)
├── docs/
│   ├── docs-spec-v1.md
│   ├── guide/                  # New: user & architecture guides
│   └── spec/                   # Organized formal language specs (migrated from spec*.md)
├── tools/
│   └── hesar-doc/              # New: standalone Rust doc toolchain
│       ├── Cargo.toml
│       ├── fixtures/
│       │   └── sample-doc-ir.json   # Frozen test fixture for parallel Tracks B & C
│       └── src/
│           ├── main.rs         # CLI entry (`extract`, `check`, `build`)
│           ├── doc_ir.rs       # Shared Doc-IR schema structs
│           ├── extractor/      # Track A (Rust -> Doc-IR)
│           ├── renderer/       # Track B (Doc-IR + Markdown -> HTML/CSS)
│           └── checker/        # Track C (Boundary checks + Doctests)
├── .forgejo/
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── workflows/
│       └── doc-gate.yml        # Track D (CI Gate + Codeberg Pages deploy)
└── hesar.toml                  # Project-level `[docs]` config
```

---

## Phase 0: Shared Contract & Skeleton (Sequential Prerequisite — 1 Person)

**Why first:** Locks down the `Doc-IR` Rust types and CLI subcommands so Tracks A, B, C, and D can immediately work in parallel with zero merge conflicts.

### Tasks
1. Create `hesar.toml` at repo root with `[docs]` settings (`enforce = true`, `default_theme = "minimal-dark"`, `themes = ["minimal-dark", "latex"]`).
2. Initialize `tools/hesar-doc/Cargo.toml` (with `serde`, `serde_json`, `clap`).
3. Create `tools/hesar-doc/src/doc_ir.rs` implementing the exact `Doc-IR v1.2` structs (`ProjectInfo`, `DocItem`, `TypeRef`, `SourceSpan`, `CallRef`).
4. Create `tools/hesar-doc/fixtures/sample-doc-ir.json` containing 3 realistic mock items (1 `public` function calling 1 `priv` helper, 1 `struct` referenced in a signature, 1 broken-case fixture for testing).
5. Create `tools/hesar-doc/src/main.rs` with runnable stub subcommands: `extract`, `check`, `build`.

### Independent Compile & Run Gate
```bash
cargo test --manifest-path tools/hesar-doc/Cargo.toml
cargo run --manifest-path tools/hesar-doc/Cargo.toml -- --help
```
**Done when:** `doc_ir.rs` deserializes `fixtures/sample-doc-ir.json` cleanly in a unit test and all CLI subcommands run.

---

## Phase 1: Parallel Execution Tracks (Up to 4 People Simultaneously)

> **File Ownership Rule:** Each track edits **only** its assigned directory. Zero overlapping files.

| Track | Owner | Assigned Paths (Exclusive) | Dependency |
| :--- | :--- | :--- | :--- |
| **Track A: Stage-0 Extractor** | *TBD* | `tools/hesar-doc/src/extractor/` | Phase 0 only |
| **Track B: Dual-Theme Renderer** | *TBD* | `tools/hesar-doc/src/renderer/`, `tools/hesar-doc/assets/` | Phase 0 + `fixtures/sample-doc-ir.json` |
| **Track C: Gatekeeper & Doctests** | *TBD* | `tools/hesar-doc/src/checker/` | Phase 0 + `fixtures/sample-doc-ir.json` |
| **Track D: Docs, CLI & Forgejo CI** | *TBD* | `docs/`, `.forgejo/`, `bootstrap/src/cli/` | Phase 0 only |

---

### Track A — Stage-0 Rust Extractor (`bootstrap/` → `doc-ir.json`)
**Owner Path:** `tools/hesar-doc/src/extractor/` *(Reads `bootstrap/` read-only; never edits it).*

1. **Step A1 — `rustdoc` JSON Loader:**
   * Invoke `cargo +nightly rustdoc --manifest-path bootstrap/Cargo.toml --bin <bin_name> -- --document-private-items -Z unstable-options --output-format json`.
   * Parse output via `rustdoc-types` into items, visibility (`public` vs `priv`), `docs_markdown`, `source.file`, `start_line`, and signature `types_referenced` (`ResolvedPath` → internal item IDs).
   * *Note:* If nightly `rustdoc` requires a library target for full resolution, coordinate a 2-line `bootstrap/src/lib.rs` re-export in Phase 0.
2. **Step A2 — Source Body & Intra-Body Call Resolver:**
   * Slice the full function text from `bootstrap/src/*.rs` using `rustdoc` spans.
   * Run a `syn` body visitor (or `ra_ap_ide`) over the sliced function body to locate internal workspace calls (ignoring `std`/external crates and leaving macros opaque/unexpanded).
   * Populate `calls[]` with `byte_start`, `byte_end`, `target_id`, and sequential `citation_index`.

**Independent Compile & Run Gate:**
```bash
cargo run --manifest-path tools/hesar-doc/Cargo.toml -- extract \
  --manifest bootstrap/Cargo.toml \
  --out /tmp/bootstrap-doc-ir.json
```
**Done when:** Produces valid `doc-ir.json` covering all modules in `bootstrap/src/` (`ast`, `cli`, `codegen`, `frontend`), with non-empty `types_referenced` and `calls`.

---

### Track B — Static Site Renderer & Dual Themes (`doc-ir.json` → `./dist/`)
**Owner Paths:** `tools/hesar-doc/src/renderer/`, `tools/hesar-doc/assets/` *(Develops against `fixtures/sample-doc-ir.json`)*

1. **Step B1 — Semantic HTML Builder:**
   * Render `docs/` Markdown prose + module/item pages from `Doc-IR` into `./dist/`.
   * Render interactive signatures (hyperlinking every `types_referenced` byte span).
   * Render complete inline function bodies with hyperlinked internal calls + superscript `[1]`, `[2]` markers, `References` bibliography beneath, and `Called By` reverse-index backlinks.
   * Resolve `[[cite:...]]` tags inside Markdown prose into clickable links + register backlinks.
2. **Step B2 — Dual CSS Themes & Switcher:**
   * `minimal-dark.css` (Default: `#0c0d10`, clean sans/mono, low-distraction systems aesthetic).
   * `latex.css` (`#fcfbf7`, `Latin Modern` serif/mono, `0.5pt` hairlines, numbered sections, monograph styling).
   * Minimal vanilla JS theme toggle persisted via `localStorage` (`html[data-theme="..."]`). Zero runtime JS required for reading/searching (`Ctrl+F`).

**Independent Compile & Run Gate:**
```bash
cargo run --manifest-path tools/hesar-doc/Cargo.toml -- build \
  --ir tools/hesar-doc/fixtures/sample-doc-ir.json \
  --docs docs \
  --out /tmp/hesar-dist
# Open /tmp/hesar-dist/index.html in browser and test both themes + citation links
```
**Done when:** Clicking signature types, `[1]` inline calls, `References`, `Called By`, and the `minimal-dark`/`latex` toggle all work smoothly with zero broken local links.

---

### Track C — Doc Gatekeeper & Doctest Runner (`hesar doc check`)
**Owner Path:** `tools/hesar-doc/src/checker/` *(Develops against `fixtures/sample-doc-ir.json` and `bootstrap`)*

1. **Step C1 — Structural & Boundary Audits:**
   * Fail (Exit 1) if any item with `visibility == "public"` lacks `docs_markdown` (items with `visibility == "priv"` never fail here).
   * Fail if any `[[cite:...]]` in `docs/`, `types_referenced.target_id`, or `calls.target_id` points to a nonexistent item ID.
2. **Step C2 — Hesar (`.hr`) Doctest Extractor & Compiler Runner:**
   * Scan `docs/**/*.md` and every `docs_markdown` field in `Doc-IR` for fenced ` ```hesar ` blocks (`no_run`, `compile_fail`, `ignore` modifiers supported).
   * Write each snippet to a temp `.hr` file and invoke the `bootstrap` compiler binary (`cargo run --manifest-path bootstrap/Cargo.toml -- ...`) to verify compilation (and execution unless `no_run`).
   * Print exact file, line, and compiler error on failure; exit 1.

**Independent Compile & Run Gate:**
```bash
# Should PASS on clean fixture:
cargo run --manifest-path tools/hesar-doc/Cargo.toml -- check \
  --ir tools/hesar-doc/fixtures/sample-doc-ir.json \
  --docs docs \
  --compiler-manifest bootstrap/Cargo.toml

# Unit tests verify Exit 1 on missing public docs, broken [[cite:...]], and failing ```hesar block:
cargo test --manifest-path tools/hesar-doc/Cargo.toml checker
```
**Done when:** Intentionally broken fixtures fail deterministically with clear error messages, and clean fixtures pass Exit 0.

---

### Track D — Docs Structure, `--docgen true` Scaffolding & Forgejo CI
**Owner Paths:** `docs/`, `.forgejo/`, `bootstrap/src/cli/`

1. **Step D1 — Organize `docs/` & Migrate Spec Prose:**
   * Group `docs/spec.md`, `spec-v0.6.md`, `spec-v2.md`, `spec-v3.md` cleanly under `docs/spec/` and create starter `docs/guide/`.
   * Replace any raw `.rs` path mentions in active spec prose with logical `[[cite:...]]` IDs (or mark legacy historical specs clearly).
2. **Step D2 — Forgejo Portable CI & Templates:**
   * Add `.forgejo/PULL_REQUEST_TEMPLATE.md` (boundary docs + doctests checklist).
   * Add `.forgejo/workflows/doc-gate.yml`:
     * On PR to `main`: runs `hesar-doc extract` → `hesar-doc check` → `hesar-doc build`.
     * On merge to `main`: pushes `./dist/` to `pages` branch (`git-pages`, works on Codeberg and self-hosted Forgejo).
3. **Step D3 — CLI Integration (`new --docgen true` & Non-Blocking Warnings):**
   * Add `new <name> --docgen true` scaffolding to `bootstrap/src/cli/mod.rs` (generates `hesar.toml`, `docs/`, `.forgejo/`).
   * Hook non-blocking Rust-style `warning[doc-missing]` emission during local `bootstrap` builds when `hesar.toml` has `[docs] enforce = true` (always exits 0 for doc issues).

**Independent Compile & Run Gate:**
```bash
cargo test --manifest-path bootstrap/Cargo.toml
cargo run --manifest-path bootstrap/Cargo.toml -- test/test.hr
# Verify scaffold command in /tmp:
cargo run --manifest-path bootstrap/Cargo.toml -- new /tmp/demo-tool --docgen true
```
**Done when:** Existing `bootstrap/test/test.hr` passes untouched, `new --docgen true` scaffolds a valid project, and `.forgejo/workflows/doc-gate.yml` is valid YAML.

---

## Phase 2: Integration & Branch Protection Cutover

Once Tracks A–D are merged to a staging branch or `main`:

1. **End-to-End Dry Run:**
   ```bash
   cargo run --manifest-path tools/hesar-doc/Cargo.toml -- extract --manifest bootstrap/Cargo.toml --out target/doc-ir.json
   cargo run --manifest-path tools/hesar-doc/Cargo.toml -- check --ir target/doc-ir.json --docs docs --compiler-manifest bootstrap/Cargo.toml
   cargo run --manifest-path tools/hesar-doc/Cargo.toml -- build --ir target/doc-ir.json --docs docs --out dist
   ```
2. **Initial Doc Backfill:** Fix any missing doc blocks flagged on `pub` items inside `bootstrap/src/` (or temporarily allowlist legacy modules only during backfill PR).
3. **Turn On Branch Protection (Codeberg):**
   * Protect `main` (require 1 maintainer approval + passing `doc-gate.yml` status check).
   * Enable Codeberg Pages serving from the `pages` branch.

---

## Team Approval

- `[+]` **Piyush** — Track Assignment: `_______`
- `[ ]` **Brother** — Track Assignment: `__________`
- `[ ]` **Additional Contributor (if any)** — Track Assignment: `__________`
