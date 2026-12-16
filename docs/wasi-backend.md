# WASI Preview 1 backend

`src/wasi_backend.rs` is an experimental, separate target adapter over the
existing C backend. It compiles CML's existing `ir::Ir` to a WASI command-line
module; it does not change `src/x86_freestanding.rs`, the x86-64 ABI, or the
UEFI/QEMU parity path.

## Build and run

The selected target is `wasm32-wasip1` (WASI Preview 1). The pinned validation
toolchain is wasi-sdk 34.0 Clang plus Wasmtime 51.0.0:

```text
cargo run -- wasi tests/fixtures/vertical_witness_add.lisp witness.wasm
wasmtime run witness.wasm
```

`WASI_CC` selects the C compiler; without it, `clang` is resolved from `PATH`.
The selected compiler must have a WASI Preview 1 sysroot. The backend pipes
generated C to the compiler's stdin using this target invocation:

```text
clang --target=wasm32-wasip1 -O2 -ffunction-sections -fdata-sections -Wl,--gc-sections -std=gnu11 -x c - -o witness.wasm
```

## SENS source to WASI

`cml wasi-sens <source.lisp> <compiler-export.lisp> <output.wasm>` compiles
the admitted SENS source path, separately from the historical CML reader used
by `cml wasi`. Generate the proof-carrying export from this checkout's pinned
SENS source, then compile and run a source file:

```text
mkdir -p target
cargo run --manifest-path external/sens/Cargo.toml -p xtask -- compiler-export > target/sens-compiler-export.lisp
cargo run --locked -- wasi-sens path/to/program.lisp target/sens-compiler-export.lisp target/program.wasm
wasmtime run target/program.wasm
```

The current-source CLI E2E compiles both a pair construction and a conditional
from one SENS source file:

```lisp
(сполучити (як-є A) (як-є B))
(за-умовою ((тотожне? (як-є A) (як-є B)) (як-є B)) ((тотожне? (як-є A) (як-є A)) (як-є A)))
```

The test runs the module and compares the complete stdout byte-for-byte with
the pinned SENS evaluator; the observed output is `(A . B)\nA\n`. The
compiler verifies the exported nine-mechanism closure and its pinned
compiler-nucleus digest before lowering; unsupported source forms and IR still
fail closed. This demonstrates only the current-source subset admitted by
`lower_current_sens_source` and the WASI backend. It does not claim complete
SENS Contract 12.0 source parity, Preview 2/component support, a shared WIT
interface, or a change to CML's global compatibility contract.

The exact SENS reader rejects unqualified decimal numbers and accepts numeric
source only through an explicit `#d<24*2^k>:<bits>` carrier with exactly that
domain width. CML currently rejects the resulting `BinaryNumber` IR, so numeric
source remains fail-closed until a SENS-authorized D24+ lowering and backend
mechanism are admitted; the supported witness uses quoted symbols instead.

Before spawning Clang, the backend removes host `CPATH`, `C_INCLUDE_PATH`,
`CPLUS_INCLUDE_PATH`, Objective-C include paths, `LIBRARY_PATH`,
`COMPILER_PATH`, and `GCC_EXEC_PREFIX`. This prevents a host sysroot from
silently overriding the selected WASI sysroot.

## ABI and value representation

This target uses the C ABI for `wasm32-wasip1`, not the freestanding x86-64
packed-word ABI:

- `void *` and `size_t` are 32-bit; CML integer payloads are explicit `int64_t`
  and I32 buffer elements are explicit `int32_t`.
- A closure call passes `Value *args` and `Value *env` and returns a `Value *`;
  pointers address objects in WebAssembly linear memory. Heap objects are
  allocated with `malloc`, using the existing C runtime's tagged-union model.
- In the pinned WASI ABI, `Tag` is 4 bytes, the union starts at offset 8, its
  largest member (the two-`int64_t` rational) is 16 bytes, and `Value` is 24
  bytes. WASI-only `_Static_assert`s enforce those widths and offsets at build
  time; this layout is not a language-level identity or a cross-target ABI.
- Signed integer arithmetic uses checked 64-bit bounds. Generated constants
  use `INT64_C`/`INT64_MIN`; I32 mapping checks `INT32_MIN`/`INT32_MAX` before
  storing the result.

For WASI only, CML formats output itself and writes to file descriptor 1 or 2
through POSIX `write`, which wasi-libc maps to the Preview 1 `fd_write`
capability. It does not use buffered `stdio`; normal termination and runtime
errors use the Preview 1 process-exit path.

## Capability and IR boundary

The E2E test parses each generated module and permits exactly these imports:

| Import | Use |
| --- | --- |
| `wasi_snapshot_preview1.fd_write` | Program output and runtime diagnostics |
| `wasi_snapshot_preview1.proc_exit` | Process termination |

It also requires exactly two exports, `_start` (function) and `memory` (memory),
and rejects a core WebAssembly `Start` section. This is a regression check for
the measured CML Preview 1 command-module shape, not a shared-profile ratification.

There are no clock, random, filesystem, socket, JavaScript, or `wasm-bindgen`
imports. The complete `Ir`/operation boundary is:

| CML IR form or operation | WASI result | Boundary |
| --- | --- | --- |
| `Int`, `Nil`, `True`, `String`, `Var` | Supported | Integers are signed 64-bit; strings use the existing C runtime representation. |
| `Rational` | Bounded support | Signed 64-bit numerator and denominator; denominators above `INT64_MAX` reject at compile time, arithmetic overflow is a named runtime error. |
| `Float`, quoted float | Rejected | `CompileError::UnsupportedVariant`. |
| `Buffer(I32)` | Supported | Packed `int32_t` values in WASM linear memory. |
| `Buffer(F32)` | Rejected | `CompileError::UnsupportedTypedBuffer`. |
| `Quote` | Partial support | Integers, symbols, nil, proper/dotted lists, and bounded rationals; the existing C backend maps quoted strings to symbols, not string values. |
| `Lambda`, `App`, `Let` | Supported | C closures receive `Value *args` and `Value *env`; calls use the tagged runtime. |
| `Def` | Top-level only | Two-pass placeholder/backpatch; nested `def` rejects. |
| `Cond` | Compatibility only | Existing `Ir::Cond` uses non-nil truthiness by default; this is not current SENS exact-D1 conditional semantics. |
| `CondMatch` | Supported | Three-field query/expected/body matching via structural equality; distinct from the current two-field D1 `COND` mechanism. |
| `PrimOp` legacy variants | Rejected as direct `Ir::Prim` | `Add`, `Sub`, `Cons`, `Car`, `Cdr`, `Cddr`, `Cadddr`, `Caar`, `Cadr`, `Caddr`, `List`, `Eq`, `Atom`, `EqualP`, `ExactQLt`, `ExactQLe`, `ExactQGe`, and `Quotient` have no direct C backend primitive arm. Existing source calls may instead enter through the historical callable compatibility path below. |
| `CompilerMechanism` | Selective support | `AtomPredicateD1`, `AtomEqualityD1`, `SelectorHead`, `SelectorTail`, and `PairConstruct`; syntax roles (`Quote`, `Lambda`, `Define`, `ConditionalD1`) are not callable primitives and reject here. |
| `CompilerConditionalExactD1(ConditionalD1)` | Supported | Even-length test/body pairs; D1:1 selects, D1:0 or empty skips. |
| `Builtin` | Rejected | No generic first-class `Ir::Builtin` representation in this backend. |
| `MachinePrim` | Rejected | All `MachineOp`s (`Rdtsc`, PCI-config, MMIO) fail before Clang; none is mapped to a host import. |
| `TailSelfCall` | Rejected | No WASI-specific loop lowering is implemented. |

## Import inventory / Перелік імпортів

For a generated module, list its observed imports with:

```text
cargo run --locked --bin cml-wasm-imports -- witness.wasm
```

The command accepts only a WebAssembly core module, reads its `ImportSection`,
and prints unique `module.field` names in sorted order. It rejects Preview 2
components rather than reporting them as empty core-module inventories, and it
does not replace WebAssembly validation or runtime execution.

Reproduce the checked-in CONS witness with:

```text
cargo run --locked --bin cml -- wasi tests/fixtures/wasi_cons_witness.lisp target/cml-cons.wasm
cargo run --locked --bin cml-wasm-imports -- target/cml-cons.wasm
wasmtime run target/cml-cons.wasm
```

The observed output is `(A . B)` and the imports are
`wasi_snapshot_preview1.fd_write` and `wasi_snapshot_preview1.proc_exit`.

For the `vertical_witness_add.lisp` artifact built from source commit
`cdb70a57e4a6ce9d6e7ec0a15ec7586c06e3e77c`, `llvm-objdump` reported exports
`memory` (kind `Memory`) and `_start` (kind `Func`), with no `Start` section.
This describes the measured CML P1 artifact; it does not ratify or adopt an
emerging cross-repository WASI profile.

Для переліку імпортів згенерованого модуля використовуйте команду
`cml-wasm-imports` вище. Вона приймає лише WebAssembly core module, читає його
`ImportSection` і друкує унікальні `module.field` у відсортованому порядку.
P2-компоненти відхиляються, а не подаються як модулі без імпортів; це не
замінює валідацію модуля чи запуск runtime.

Повторне виконання свідка CONS: спочатку зберіть `.wasm` командою `cml wasi`
вище, потім перелічіть імпорти й запустіть його через `wasmtime`. Очікуваний
stdout — `(A . B)`, дозволені імпорти —
`wasi_snapshot_preview1.fd_write` та `wasi_snapshot_preview1.proc_exit`.
Для зібраного з `vertical_witness_add.lisp` артефакту на source commit
`cdb70a57e4a6ce9d6e7ec0a15ec7586c06e3e77c` `llvm-objdump` показав exports
`memory` (kind `Memory`) і `_start` (kind `Func`), без секції `Start`. Це
спостереження про конкретний CML P1 артефакт, а не ратифікація спільного
WASI-профілю.

The existing C backend also retains a bounded **historical CML callable
compatibility projection** for source forms lowered as `Ir::Sid`/`App(Sid)`:
`atom`, `eq`, `cons`, `car`, `cdr`, `+`, `-`, `*`, `/`, `<`, `=`, `equal?`,
`<=`, `>=`, `list`, `caar`, `cadr`, `cddr`, `cadddr`, and I32
`numeric-buffer-map`. `quotient` and unknown callable identities reject. The
WASI adapter does not decode or assign meaning to those identities; this
legacy route is not current SENS Contract 12.0 authority.

Compute-graph operations (`Map`, `Reduce`, `Scan`, `Index`,
`ParallelRegion`) belong to the separate execution-graph IR and are not inputs
to `WasiBackend::compile_program`. No additional WASI capability is required
for any admitted operation.

The E2E test compares the pair/I64/I32 witness with the CML build-source SENS
runtime (Contract 11.8). The explicit D1 equality/two-field conditional
witness is lowered with the compiler export from that same pinned build
source; this does not establish current Contract 12.0 source-lowering parity.

## Contract boundary

CML build-source, supported-pin and external/sens use API-only backport
325b85b461252558c000ff5bc74e3c94d04cd9ed, parented directly on Contract-12 snapshot a1438816cd3fa4490e592a69dcc2b9084f68d960. Its
language-contract.lisp blob remains the supported Contract-12 authority.
SENS main 3a589cbaa48360ba8b88413e93a9a5dd022312ea is observed-current only and records Contract-13
ratification; it is not the CML build/support pin.
Support for the 11.8 pin was blocked by owner decision on 2026-12-07, so
unported legacy paths remain fail-closed (docs/PIN-MOVE-CHECKLIST.md);
CML's global supported-language claim remains 2.0. Accordingly, this backend
is an execution-target proof for the existing CML IR subset; it does **not**
claim that the normal `cml wasi` parser/lowering path implements current SENS
Contract 12.0 source semantics. `compatibility.lisp` records that gap
explicitly. Do not infer semantic roles from surface names, domain widths, or
historical Sid8 values in the WASI adapter.

## Verification

Run the opt-in end-to-end proof with the pinned compiler/runtime available via
`WASI_CC` and `WASMTIME`:

```text
cargo test --locked --features wasi-e2e --test wasi_backend_test -- --nocapture
```

The CI job downloads both release assets by version and verifies their
published SHA-256 digests before running this test. The existing x86-64/QEMU
tests remain a separate, unchanged check.

The import inventory CLI unit tests are run with
`cargo test --locked --bin cml-wasm-imports`. The WASI E2E suite remains the
separate check that compiled modules have only the permitted imports.

Модуль імпортів перевіряється командою
`cargo test --locked --bin cml-wasm-imports`; окремий набір тестів WASI E2E
підтверджує, що зібрані модулі містять лише дозволені імпорти.
