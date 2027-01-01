# Hesar Language Specification — `v0.2-draft`

**Extension:** `.hr`  
**Pipeline:** `.hr` $\to$ **Hesar IR** (dependency graph + profiler) $\to$ **Cranelift** (host PC / `.a` static libs) & **Custom RV32IM-Zicsr** (bare-metal)

---

### 1. Project Structure: `uset` & `set`s (No `mod.rs`)
- **Project Root:** **`uset`** (the Universal Set).
- **Module (`set`):** Every folder is a `set` (subset of `uset`).
- **Visibility (3 levels):**
  - `pub` $\to$ exported outside the `set` (via `import`).
  - *(default)* $\to$ shared automatically across all `.hr` files in the same `set`.
  - `priv` $\to$ private to the current `.hr` file only.
- **Imports (Root-Relative Relations):** No relative (`super`) imports. Always rooted at `uset`:
  ```hesar
  import uset/core/math;
  import uset/decoder;
  ```

---

### 2. Types, Pointers & Hardware Primitives
- **Primitives:** `u8`, `u16`, `u32`, `i32`, `f32`, `usize`, `bool`, `None`, `Error`.
- **Strings (`str`):** Fat pointer `{ ptr: *u8, len: u32 }` — **no `\0` terminator**.
- **Bit Slicing (SV-Style):** Inclusive `[MSB:LSB]` on integers (`inst[31:0]`, `inst[11:7]`, `inst[31]`).
- **Pointers & Arrays:**
  - `*T` — single non-null pointer (`p.field` auto-deref, no pointer math).
  - `*volatile T` — MMIO pointer (*"The Ghost"*: exact single load/store, never cached/reordered).
  - `[]T` — fat-pointer slice `{ ptr: *T, len: usize }`.
  - `[*]T` — raw multi-pointer (for `extern "C"`, `Arena` internals, raw buffers).
  - `[N]T` — fixed-size array.
- **Structs (with Default Fields):** Optional default values + `..` rest-fill (cuts Vulkan struct bloat).
- **Simple Generics:** Type and size parameters (`struct Vec<N> { data: [f32; N] }`, `func swap<T>(a: *T, b: *T)`).
- **Enums (Both Forms):**
  - **Value `enum`:** `enum Opcode : u7 { LUI = 0b0110111, OP = 0b0110011 }`
  - **Tagged `union`:** `union Inst { RType { rd: u5, rs1: u5, rs2: u5 }, Invalid }`

---

### 3. `None`, `Error` & Result Handling `[Subject to Change]`
- **Explicit Base Types:** `None` and `Error` are real types.
  - `func b()` (or `func b() -> None`) $\to$ normal function returning `None` by default.
  - `func a() -> Error` $\to$ explicitly typed when returning only `Error` (no value payload).
- **Value + Option/Error Suffixes (`?`, `!`, `?!`):** Used **only** when a data value `T` can also return `None` and/or `Error`:
  - `T?` $\to$ `T` or `None`
  - `T!` $\to$ `T` or `Error`
  - `T?!` $\to$ `T` or `None` or `Error`
- **Mandatory Consumption Rules:**
  - Any return that can carry a value or `Error` **must** be bound or handled (cannot be left hanging).
  - Assigning a pure `None` return (`let x = b();`) is a compile error (*"unaddressed `None` value"*).
- **Ergonomic Handling (`[Subject to Change]`):**
  - 1-token bubble (`?`, `!`, `?!`), inline `else` fallback (`else 0` / `else { None => ..., Error => ... }`), and flow-sensitive narrowing (`if x is Error { ... }`).
- **Multi-Return Partial Failure / `None`:** `[PENDING — Piyush to specify exact rule!]`

---

### 4. Flat Multi-Parent `impl` Pits
- Reusable method/operator pits attached as a **whole block** to structs sharing a single compatible signature.
- **1-level multi-parent only** (no struct inheritance, no `impl` chains; max 1 copy of a given `impl` pit per struct):
  ```hesar
  impl Math for (Vec<N>) {
      pub +: (a: Self, b: Self) -> Self => { ... };
  }
  ```

---

### 5. Control Flow, `match`, `defer` & Memory
- **Control Flow:** `if` / `else`, `while`, `for`.
- **Robust `match`:** Exhaustive pattern matching for `enum`, tagged `union`, `None`/`Error`, and values.
- **`defer`:** LIFO execution at `{ ... }` scope exit. **`return` forbidden inside `defer`.**
- **Memory:** No borrow checker. Standard-library **`Arena` struct** (dynamic chained chunks + large linear block fallback + single `defer mem.free()`).

---

### 6. Directives, Profiler, Tests & FFI
- **Directives (`@`):** `@allow_dup`, `@bench`.
- **`test "name" { ... }`:** Run via `hesar test`, stripped completely in `hesar build`.
- **FFI:** `extern "C"` for `.a` static libs linking directly into Rust (`Cargo.toml`).
- **Compiler Profiler (on Hesar IR):** `uset` & function-level dependency graph, redundancy detector, struct padding/cache/stack size reports, loop-nesting warnings, and `@bench` empirical Big-O fitter.

---

### Appendix: Future / Experimental (Post-v0.2)
- **Built-in Type Matching (`match` on generic types):** Treating built-in/first-class types (`u32`, `f32`, etc.) as matchable variants inside generics—resolved **100% at compile time** with zero runtime cost.
