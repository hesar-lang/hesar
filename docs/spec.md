# Hesar Language Specification
**Version:** 0.1.0-draft  
**Authors:** Piyush & Hasnain  
**Target:** RISC-V (RV32IM + Zicsr, Bare-Metal / `crex`)  

---

## 1. Overview & Philosophy
Hesar is a lean, data-oriented systems programming language designed for bare-metal operating system and firmware development. It eliminates hidden runtime overhead, guarantees explicit control over memory and memory-mapped I/O (MMIO), and replaces arbitrary null pointers with flow-sensitive, zero-cost error propagation.

---

## 2. v0.1.0 Target & Scope (The Bootstrap MVP)
The immediate goal of `v0.1.0` is compiling a single-file source file directly into valid RV32IM GNU assembly (`.s`), linked against a minimal bare-metal boot vector to output characters over MMIO UART in `crex`.

### Supported Types
| Type | Bitwidth | Representation | Notes |
| :--- | :--- | :--- | :--- |
| `u8`, `u16`, `u32` | 8, 16, 32 | Unsigned integers | Direct register mapping / standard RV32 load-stores |
| `bool` | 8 (in memory), 32 (register) | `0` (false), `1` (true) | Boolean truth value |
| `*T` | 32 | Pointer to normal RAM | Compiler may reorder / optimize reads and writes |
| `*volatile T` | 32 | Pointer to MMIO | Emits strictly non-cached, non-reordered `lw`/`sw`/`lb`/`sb` |
| `str` | 64 (2 words) | Fat Pointer `{ ptr: *u8, len: u32 }` | Sized slice; no null-termination overhead |
| `struct` | Sum of fields (aligned) | Flat aggregate | Packed/natural alignment; no nested structs in v0.1.0 |
| `T?` | Tagged Pair | `(a0: T, a1: u32)` | Fallible union (Result). `a1 == 0` is OK; `a1 != 0` is Error ID |

---

## 3. Lexical Grammar

### 3.1 Keywords
```
func    struct    let    mut    if    else    while    return    as    volatile    is    Error
```

### 3.2 Literals
* **Decimal:** `1234`
* **Hexadecimal:** `0x10000000`
* **Binary:** `0b1010`
* **Byte literal:** `b'A'` (resolves to `u8`)
* **String literal:** `"Hello, Crex\n"` (raw byte array placed in `.rodata` via `.ascii`, resolves to fat pointer `str`)

### 3.3 Operators & Punctuation
* **Arithmetic:** `+`, `-`, `*`, `/`, `%`
* **Bitwise:** `&`, `|`, `^`, `~`, `<<`, `>>`
* **Comparison:** `==`, `!=`, `<`, `<=`, `>`, `>=`
* **Assignment:** `=`
* **Error Bubble:** `?`
* **Delimiters:** `(`, `)`, `{`, `}`, `[`, `]`, `,`, `;`, `:`, `.`
* **Arrows:** `->`

---

## 4. Syntax & Program Structure

### 4.1 Variables & Right-Hand Type Inference
Variables are immutable by default unless declared with `mut`.
```hesar
let uart_base = 0x10000000 as *volatile u8;  // Inferred as *volatile u8
let mut counter = 0;                        // Inferred as u32
let msg = "Booting OS\n";                   // Inferred as str
```

### 4.2 Struct Definitions (Flat)
```hesar
struct Uart {
    data: *volatile u8,
    status: *volatile u8,
}
```

### 4.3 Function Declarations & Slices
```hesar
func write_byte(uart: *Uart, byte: u8) {
    *uart.data = byte;
}

func print(uart: *Uart, msg: str) {
    let mut i: u32 = 0;
    while i < msg.len {
        write_byte(uart, *(msg.ptr + i));
        i = i + 1;
    }
}

func init_uart(base: u32) -> Uart? {
    if base == 0 {
        return Error;
    }
    return Uart {
        data: base as *volatile u8,
        status: (base + 4) as *volatile u8,
    };
}
```

### 4.4 Flow-Sensitive Error Handling & Bubble (`?`)
1. **Error Bubbling (`?`):**
   Calling a fallible function with `?` evaluates the error status. If an error is returned, the current function immediately returns the error upstream:
   ```hesar
   let uart = init_uart(0x10000000)?;
   ```
2. **Branch Narrowing (`is Error`):**
   ```hesar
   let result = init_uart(0x10000000);
   if result is Error {
       // inside this block, result is recognized as Error
       return;
   }
   // past this branch, result is narrowed to Uart
   ```

### 4.5 Control Flow
Only `if / else` and `while` loops are supported in v0.1.0:
```hesar
let mut i = 0;
while i < 10 {
    write_byte(uart, b'A');
    i = i + 1;
}
```

---

## 5. ABI & Machine Lowering (RV32IM)

### 5.1 Register Usage
Adheres to the standard RISC-V ILP32 Calling Convention:
* `a0`–`a7`: Function arguments and return values.
* `a0`: Primary return value / payload.
* `a1`: Fallible Error Code tag (for `T?`). `0 = OK`, `> 0 = Error ID`.
* **Fat Pointer Passing (`str`):** Passed in register pairs (e.g. `(a0: ptr, a1: len)` or `(a2: ptr, a3: len)`).
* `t0`–`t6`: Temporary registers (caller-saved).
* `s0`–`s11`: Saved registers (callee-saved). `s0` used as Frame Pointer (`fp`).
* `sp`: Stack pointer (16-byte aligned).
* `ra`: Return address.

### 5.2 Volatile Semantics ("The Ghost")
* Any dereference of `*volatile T` **must never** be cached in registers across sequence points or reordered by optimization passes.
* Must directly emit explicit single memory instructions:
  * 8-bit: `lb` / `sb`
  * 16-bit: `lh` / `sh`
  * 32-bit: `lw` / `sw`

### 5.3 Bare-Metal Bootstrap (`_start`)
The Hesar compiler does not emit runtime bootstrap code. A separate assembly file `boot.s` sets up `sp` and jumps to `main`:
```assembly
.section .text.entry
.globl _start
_start:
    la sp, _stack_top
    call main
1:  wfi
    j 1b
