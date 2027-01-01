# Hesar Language Specification — `v0.4-draft`

**Extension:** `.hr`  
**Pipeline:** `.hr` $\to$ **Hesar IR** (dependency graph + profiler) $\to$ **Cranelift** (host PC / `.a` static libs) & **Custom RV32IM-Zicsr** (bare-metal)

---

## Major Diffs (`v0.3-draft` $\to$ `v0.4-draft`)

- **Replacing `[f32; N]` with `[N]f32` (and typing generic size parameters as `<N: usize>`), as** `[N]T` aligns with Hesar's prefix type-modifier convention (`*T`, `[]T`, `[*]T`) and resolves the syntax conflict between `[N]T` and `[T; N]`.
- **Replacing the fixed integer primitive list with `bit` as the root numeric unit (`u<N>`, `i<N>`, shorthand `uN`/`iN`, plus `f32`, `f64`), as** bit-width types (`u5`, `u7`) and SV-style bit-slicing return types require arbitrary-width integer definitions.
- **Adding Tuple types `(T1, T2, ...)` and `type` aliases (e.g., `type Vec5 = Vec<5>;`), as** Tuples are required by Section 3 multi-returns and `type` aliases enable shorthand type names without creating lexical ambiguity against non-generic identifiers such as `Sha256`.
- **Replacing `str` field `len: u32` with `len: usize`, as** matching `[]T` ensures identical fat-pointer layout between `str` and `[]u8` on both 32-bit (`RV32IM`) and 64-bit host targets.
- **Adding explicit mutability (`let` / `let mut`, `:=` inference, `*T` / `*mut T`, `[]T` / `[]mut T`, `[*]T` / `[*]mut T`), as** variable/pointer mutability rules were unspecified and read-only `.rodata` data (such as `str` literals) must be protected from mutation.
- **Replacing `func a() -> Error` with `func a() -> None!` and defining `Error { code: u32, msg: str }`, as** `-> Error` denotes unconditionally returning an `Error` rather than `None | Error`, and an explicit `Error` struct defines an allocation-free failure payload.
- **Restoring Section 3 Ergonomic Handling (`?`, `!`, `?!`, inline `else`, flow-sensitive `if x is Error`), as** it was omitted in `v0.3-draft` and is required to unwrap or propagate `T?`, `T!`, and `T?!` values.
- **Replacing `impl Math for (Vec)` with nameless `impl (S1, S2)` blocks, dedicated `impl<N: usize> Math (Vec<N>)` operator blocks, unified `func` syntax, and removing *"unless explicitly requested"* dynamic dispatch, as** normal `impl` blocks attach methods without naming, `Math` specifically aliases arithmetic operators, unified `func` syntax avoids dual function grammars, and no dynamic dispatch mechanism exists in `v0.4`.
- **Removing Section 6 (`|>` pipeline syntax) in favor of standard nested function composition (`f(g(x))`), as** unparenthesized pipeline calls conflict with Hesar's parenthesized call grammar and nested composition is the chosen idiom.
- **Adding `@packed`, `@align(N)`, `as` casting, and extending `defer` restrictions to forbid `break`, `continue`, and unhandled `Error`s, as** bare-metal register/instruction layouts and scope-exit safety require explicit layout control and non-escaping `defer` blocks.
- **Deferring `for` loops to Future / Experimental (retaining `while` only in `v0.4`), as** iterator semantics require further research before specification.
- **Wrapping all generic and code snippets in backticks, as** unescaped `<N>` and `);` tokens were stripped or altered during Markdown rendering.

---

## 1. Project Structure: `uset` & `set`s (No `mod.rs`)

- **Project Root:** `uset` (the Universal Set).
- **Module (`set`):** Every folder is a `set` (subset of `uset`).
- **Visibility (3 levels):**
  - `pub` $\to$ exported outside the `set` (via `import`).
  - *(default)* $\to$ shared automatically across all `.hr` files in the same `set`.
  - `priv` $\to$ private to the current `.hr` file only.
- **Imports (Root-Relative Relations):** No relative (`super`) imports. Always rooted at `uset`:
  ```text
  import uset/core/math;
  import uset/decoder;
  ```

---

## 2. Types, Mutability, Pointers & Hardware Primitives

- **Variables & Mutability:**
  - `let x: T = expr;` — immutable binding (explicit type required).
  - `let mut x: T = expr;` — mutable binding (explicit type required).
  - `let x := expr;` / `let mut x := expr;` — type-inferred binding using `:=`.
- **Primitives:**
  - **Root Bit & Numeric Types:** `bit` (`1`-bit atomic unit), `u<N>` (unsigned `N`-bit integer), `i<N>` (signed `N`-bit integer), `f32`, `f64`, `usize`, `isize`, `bool`, `None`, `Error`.
  - **Numeric Shorthand:** `uN` and `iN` (e.g., `u1`, `u5`, `u7`, `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32`, `i64`) are built-in shorthand aliases for `u<N>` and `i<N>`.
  - **`Error` Type:** `struct Error { code: u32, msg: str }` (`msg` points to static `.rodata` or `Arena`-backed memory).
- **Strings (`str`):** Fat pointer `{ ptr: *u8, len: usize }` — read-only by default, no `\0` terminator.
- **Tuples:** `(T1, T2, ...)` — fixed heterogeneous product types with destructuring (`let (a, b) = expr;`).
- **Bit Slicing (SV-Style):** Inclusive `[MSB:LSB]` on integers (`inst[31:0]`, `inst[11:7]` $\to$ `u5`, `inst[31]` $\to$ `u1`).
- **Pointers & Arrays:**
  - `*T` / `*mut T` — single non-null pointer (`p.field` auto-deref, no pointer math).
  - `*volatile T` — MMIO pointer (*"The Ghost"*: exact single load/store, never cached/reordered).
  - `[]T` / `[]mut T` — fat-pointer slice `{ ptr: *T, len: usize }` / `{ ptr: *mut T, len: usize }`.
  - `[*]T` / `[*]mut T` — raw multi-pointer (for `extern "C"`, `Arena` internals, raw buffers).
  - `[N]T` — fixed-size array of length `N` and element type `T`.
- **Casting:** Explicit conversions via `as` (e.g., `val as u32`, `0x4000_0000 as *volatile u32`).
- **Structs (with Default Fields & Layout Directives):**
  - Optional default field values + `..` rest-fill.
  - `@packed` removes all inter-field padding (bit/byte-exact layout for hardware instructions/registers).
  - `@align(N)` enforces `N`-byte alignment on struct start address and size.
- **Simple Generics & Type Aliases:**
  - Type and `usize` parameters: `struct Vec<N: usize> { data: [N]f32 }`, `func swap<T>(a: *mut T, b: *mut T)`.
  - Explicit `type` aliases for shorthand naming:
    ```text
    type Vec3 = Vec<3>;
    type Vec5 = Vec<5>;
    ```
- **Enums (Both Forms):**
  - **Value `enum`:** `enum Opcode : u7 { LUI = 0b0110111, OP = 0b0110011 }`
  - **Tagged `union`:** `union Inst { RType { rd: u5, rs1: u5, rs2: u5 }, Invalid }`

---

## 3. `None`, `Error` & Result Handling

- **Explicit Base Types:** `None` and `Error` are real types.
  - `func b()` (or `func b() -> None`) $\to$ normal function returning `None` by default.
  - `func a() -> None!` $\to$ fallible void function returning `None | Error` (no value payload).
- **Value + Option/Error Suffixes (`?`, `!`, `?!`):** Used when a data value `T` can also return `None` and/or `Error`:
  - `T?` $\to$ `T | None`
  - `T!` $\to$ `T | Error`
  - `T?!` $\to$ `T | None | Error`
- **Mandatory Consumption Rules:**
  - Any return that can carry a value or `Error` **must** be bound or handled (cannot be left hanging).
  - Assigning a pure `None` return (`let x = b();`) is a compile error (*"unaddressed `None` value"*).
- **Ergonomic Handling:**
  - `1`-token bubble (`?`, `!`, `?!`) to propagate `None` / `Error` to the caller.
  - Inline `else` fallbacks (`else 0`, `else { None => ..., Error => ... }`).
  - Flow-sensitive narrowing (`if x is Error { ... }`).
- **Multi-Return Partial Failure / `None`:**
  - Multi-returns are handled via Tuples. Partial failures must be strictly pattern-matched.
  - If `func process() -> (u32, str?)`, the caller **must** use `match` to handle the case where the integer succeeds while the string is `None`. No silent failures allowed.

---

## 4. Nameless `impl` Blocks & `Math` Operator Aliasing

- **Nameless `impl` Blocks:** Attach functions directly to listed structs, inheriting each struct's privacy rules unless overridden on the function. Duplicate method names attached to the same struct across `impl` blocks produce a compile error.
  ```text
  impl (Struct1, Struct2) {
      pub func reset(self: *mut Self) -> None { ... }
  }
  ```
- **`Math` Arithmetic Aliasing Block:** Dedicated `impl Math` block binds arithmetic operators (`+`, `-`, `*`, etc.) on user-defined types to generic implementations, allowing standard operator expressions (`v1 + v2`) to lower to those generic functions.
  ```text
  impl<N: usize> Math (Vec<N>) {
      pub func +(a: Self, b: Self) -> Self { ... }
  }
  ```
- **Strict Compile-Time Evaluation (1-Level Flat):** No struct inheritance, no `impl` chains. All `impl` and `Math` blocks are resolved 100% at compile time via static dispatch.

---

## 5. Control Flow, `match`, `defer` & Memory

- **Control Flow:** `if` / `else`, `while` (`for` loops are deferred to Future / Experimental pending iterator research).
- **Function Composition:** Standard nested function calls (`print(mul(sub(add(x, 3), 2), 4))`).
- **Robust `match`:** Exhaustive pattern matching for `enum`, tagged `union`, tuples, `None`/`Error`, and values.
- **`defer`:** LIFO execution at `{ ... }` scope exit. Scope-escaping control flow (`return`, `break`, `continue`) and unhandled `Error` values are forbidden inside `defer`.
- **Memory:** No borrow checker. Standard-library `Arena` struct (dynamic chained chunks + large linear block fallback + single `defer mem.free();`).

---

## 6. Directives, Profiler, Tests & FFI

- **Directives (`@`):** `@packed`, `@align(N)`, `@allow_dup`, `@bench`.
- **Tests:** `test "name" { ... }` — executed via `hesar test`, stripped completely in `hesar build`.
- **FFI:** `extern "C"` for `.a` static libs linking directly into Rust (`Cargo.toml`).
- **Compiler Profiler (on Hesar IR):** `uset` & function-level dependency graph, redundancy detector, struct padding/cache/stack size reports, loop-nesting warnings, and `@bench` empirical Big-O fitter.

---

## Appendix: Future / Experimental (`Post-v0.4`)

- **`[PENDING RESEARCH]` `for` Loops & Iterators:** Excluded from `v0.4` until iterator protocol and loop semantics are finalized.
- **Built-in Type Matching (`match` on generic types):** Treating built-in/first-class types (`u32`, `f32`, etc.) as matchable variants inside generics—resolved 100% at compile time with zero runtime cost.
- **Dynamic Dispatch:** Deferred; `v0.4` supports static compile-time dispatch only.
