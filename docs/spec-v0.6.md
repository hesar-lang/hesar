# Hesar Language Specification — `v0.6-draft`

**Extension:** `.hr`  
**Pipeline:** `.hr` -> **Hesar IR** (dependency graph + profiler) -> **Cranelift** (host PC / `.a` static libs) & **Custom RV32IM-Zicsr** (bare-metal)

---

## Major Diffs (`v0.5-draft` -> `v0.6-draft`)

* **Removed `|>` Pipeline Operator:** Retired `|>` to preserve a single, unambiguous call grammar (`f(x, y)` for free functions, `obj.method(y)` for `impl` methods, and `impl Math` operators for arithmetic).
* **Error Struct String Optionality:** Updated `Error` to `struct Error { code: u32, msg: str? = None }` so bare-metal / RV32IM firmware can omit error messages (`..`) with zero `.rodata` string bloat.
* **Explicit Fallible Variable Tagging & Strict Struct Fields:** Added explicit `?` / `!` / `?!` variable-binding tags when storing un-unwrapped fallible values (`let val?! = call();`), enforced strict `T?`-only optional fields inside `struct` definitions (forbidding `T!` / `T?!` in resting structs), and allowed tuple destructuring + inline handling (`?`, `!`, `?!`, `else`) alongside `match` for partial failures.
* **Logical `bool` vs `u1` & Arity-Based Negation:** Clarified `bool` as strictly logical (`true`/`false`), `u1` as an exact alias for `bit`, and arity-based distinction between unary `-` (`func -(a: Self)`) and binary `-` (`func -(a: Self, b: Self)`) inside `impl Math`.
* **Fat-Pointer Representation Consistency:** Clarified `str` and `[]T` internal pointer fields as multi-pointers (`[*]u8` / `[*]T`) rather than single-element `*T`.
* **Documentation System (`Section 6`):** Added initial `hesar doc` dual-mode specification (`[SUBJECT TO CHANGE]`).

---

## 1. Project Structure: `uset` & `set`s (No `mod.rs`)

* **Project Root:** `uset` (the Universal Set).
* **Module (`set`):** Every folder is a `set` (a subset of `uset`).
* **Visibility (3 levels):**
  * `pub` -> exported outside the current `set` (via `import`).
  * *(default)* -> shared automatically across all `.hr` files in the same `set`.
  * `priv` -> private to the current `.hr` file only.
* **Imports (Root-Relative Relations):** No relative (`super`) imports. Every cross-`set` import is rooted at `uset`:
  ```hesar
  import uset/core/math;
  import uset/decoder;
  ```

---

## 2. Types, Mutability, Pointers & Hardware Primitives

* **Variables & Mutability:**
  * `let x: T = expr;` — immutable binding (explicit type required).
  * `let mut x: T = expr;` — mutable binding (explicit type required).
  * `let x := expr;` / `let mut x := expr;` — type-inferred binding using `:=`.
* **Primitives:**
  * **Root Bit & Numeric Types:** `bit` (1-bit atomic unit), `u<N>` (unsigned `N`-bit integer), `i<N>` (signed `N`-bit integer), `f32`, `f64`, `usize`, `isize`, `bool`, `None`, `Error`.
  * **Boolean Rule:** `bool` is strictly logical (`true` / `false`; arithmetic is forbidden).
  * **Numeric Shorthand:** `uN` and `iN` (e.g., `u1`, `u5`, `u7`, `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32`, `i64`) are built-in shorthand aliases for `u<N>` and `i<N>`. In particular, `u1` is an exact alias for `bit`.
  * **Error Type:** `struct Error { code: u32, msg: str? = None }` (`msg` points to static `.rodata` or `Arena`-backed memory when present, and may be omitted via `..` for zero-bloat bare-metal builds).
* **Strings (`str`):** Fat pointer `{ ptr: [*]u8, len: usize }` — read-only by default, no `\0` terminator.
* **Tuples:** `(T1, T2, ...)` — fixed heterogeneous product types with destructuring (`let (a, b) = expr;`).
* **Bit Slicing (SV-Style):** Inclusive `[MSB:LSB]` on integers (`inst[31:0]`, `inst[11:7] -> u5`, `inst[31] -> u1`).
* **Pointers & Arrays:**
  * `*T` / `*mut T` — single non-null pointer (`p.field` auto-deref, no pointer arithmetic).
  * `*volatile T` — MMIO pointer (*"The Ghost"*: exact single load/store, never cached or reordered).
  * `[]T` / `[]mut T` — fat-pointer slice `{ ptr: [*]T, len: usize }` / `{ ptr: [*]mut T, len: usize }`.
  * `[*]T` / `[*]mut T` — raw multi-pointer (for `extern "C"`, `Arena` internals, raw buffers).
  * `[N]T` — fixed-size array of length `N` and element type `T`.
* **Casting:** Explicit conversions via `as` (e.g., `val as u32`, `0x4000_0000 as *volatile u32`).
* **Structs (with Default Fields & Layout Directives):**
  * Optional default field values + `..` rest-fill.
  * Struct fields may be optional (`T?`), **not** fallible (`T!` and `T?!` are disallowed in struct fields).
  * `@packed` removes all inter-field padding (bit/byte-exact layout for hardware instructions/registers).
  * `@align(N)` enforces `N`-byte alignment on struct start address and size.
* **Simple Generics & Type Aliases:**
  * Type and `usize` parameters: `struct Vec<N: usize> { data: [N]f32 }`, `func swap<T>(a: *mut T, b: *mut T)`.
  * Explicit `type` aliases for shorthand naming:
    ```hesar
    type Vec3 = Vec<3>;
    type Vec5 = Vec<5>;
    ```
* **Enums (Both Forms):**
  * **Value `enum`:** `enum Opcode : u7 { LUI = 0b0110111, OP = 0b0110011 }`
  * **Tagged `union`:** `union Inst { RType { rd: u5, rs1: u5, rs2: u5 }, Invalid }`

---

## 3. `None`, `Error` & Result Handling

* **Explicit Base Types:** `None` and `Error` are real types.
  * `func b()` (or `func b() -> None`) -> normal function returning `None` by default.
  * `func a() -> None!` -> fallible void function returning `None | Error` (no value payload).
* **Value + Option/Error Suffixes (`?`, `!`, `?!`):** Used when a data value `T` can also return `None` and/or `Error`:
  * `T?` -> `T | None`
  * `T!` -> `T | Error`
  * `T?!` -> `T | None | Error`
* **Mandatory Consumption & Explicit Assignment Rules:**
  * Any return that can carry a value or `Error` **must** be bound or handled (cannot be left hanging).
  * Assigning a pure `None` return (`let x = b();`) is a compile error (*"unaddressed `None` value"*).
  * **Explicit Call-Site Visibility:** Storing an un-unwrapped optional/fallible return into a local variable requires explicitly tagging the variable name (`let res! = init_uart(0);` or `let val?! = get_cache();`). Unhandled tagged variables trigger a compile error if left unresolved before use as `T` or before scope exit.
* **Ergonomic Handling:**
  * 1-token bubble (`?`, `!`, `?!`) to propagate `None` / `Error` to the caller.
  * Inline `else` fallbacks (`else 0`, `else { None => ..., Error => ... }`).
  * Flow-sensitive narrowing (`if x is Error { ... }`, `if x is None { ... }`).
* **Multi-Return Partial Failure / `None`:**
  * Multi-returns are handled via Tuples. Every optional/fallible element in a returned tuple must be explicitly handled—either via `match`, or via destructuring combined with explicit `?`/`!`/`?!` tags or inline `else` handling (e.g., `let (id, name?) = process();`). No silent failures allowed.

---

## 4. Nameless `impl` Blocks & `Math` Operator Aliasing

* **Nameless `impl` Blocks:** Attach functions directly to listed structs sharing a compatible signature, inheriting each struct's privacy rules unless overridden on the function. Duplicate method names attached to the same struct across `impl` blocks produce a compile error.
  ```hesar
  impl (Struct1, Struct2) {
      pub func reset(self: *mut Self) -> None { ... }
  }
  ```
* **`Math` Arithmetic Aliasing Block:** Dedicated `impl Math` block binds arithmetic operators (`+`, `-`, `*`, etc.) on user-defined types to generic implementations, allowing standard operator expressions (`v1 + v2`, `-v1`) to lower to those generic functions.
  * **Arity Resolution:** Operators like `-` distinguish unary vs. binary operations strictly by parameter count (`1` parameter = unary `-v`, `2` parameters = binary `a - b`).
  ```hesar
  impl<N: usize> Math (Vec<N>) {
      pub func -(a: Self) -> Self { ... }
      pub func +(a: Self, b: Self) -> Self { ... }
      pub func -(a: Self, b: Self) -> Self { ... }
  }
  ```
* **Strict Compile-Time Evaluation (1-Level Flat):** No struct inheritance, no `impl` chains. All `impl` and `Math` blocks are resolved 100% at compile time via static dispatch.

---

## 5. Control Flow, `match`, `defer` & Memory

* **Control Flow:** `if` / `else`, `while` (`for` loops are deferred to Future / Experimental pending iterator research).
* **Canonical Function Calls & Method Chaining:** Standard parenthesized calls (`f(g(x))`) and `impl` dot-chaining (`ctx.depth_prepass(draws)` or `builder.step1().step2()`).
* **Robust `match`:** Exhaustive pattern matching for `enum`, tagged `union`, tuples, `None` / `Error`, and values.
* **`defer`:** LIFO execution at `{ ... }` scope exit. Scope-escaping control flow (`return`, `break`, `continue`) and unhandled `Error` values are forbidden inside `defer`.
* **Memory:** No borrow checker. Standard-library `Arena` struct (dynamic chained chunks + dedicated large-block linear fallback + single `defer mem.free();`).

---

## 6. Directives, Profiler, Tests, FFI & Documentation

* **Directives (`@`):** `@packed`, `@align(N)`, `@allow_dup`, `@bench`.
* **Tests:** `test "name" { ... }` — executed via `hesar test`, stripped completely in `hesar build`.
* **FFI:** `extern "C"` for `.a` static libs linking directly into Rust (`Cargo.toml`).
* **Compiler Profiler (on Hesar IR):** `uset` & function-level dependency graph, redundancy detector, struct padding/cache/stack size reports, loop-nesting warnings, and `@bench` empirical complexity fitter.
* **Documentation System (`hesar doc`) `[🚧 SUBJECT TO CHANGE 🚧]`:**
  * **Mode 1 (Language Docs):** Browser-served Hesar reference & guide.
  * **Mode 2 (Per-Project Docs):** `hesar doc --serve` parses `///` item docs and `//!` `set` docs, compiles doctests under `hesar test`, and emits a searchable browser portal + Markdown/JSON enriched with Hesar IR layout & `uset` graph metadata.

---

## Appendix: Future / Experimental (`Post-v0.6`)

* **`[PENDING RESEARCH]` `for` Loops & Iterators:** Excluded from `v0.6` until iterator protocol and loop semantics are finalized.
* **Built-in Type Matching (`match` on generic types):** Treating built-in/first-class types as matchable variants inside generics—resolved 100% at compile time with zero runtime cost.
* **Dynamic Dispatch:** Deferred; `v0.6` supports static compile-time dispatch only.
