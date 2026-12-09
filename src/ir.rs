//! Backend-neutral intermediate representation.
//!
//! Step 1 of docs/heterogeneous-backends.md: "draw the backend boundary
//! inside cml" -- an IR the fpga-lisp emitter (and, later, a C emitter)
//! can both consume, so closures/env-chains/call structure become
//! explicit data here instead of being hardcoded directly into register
//! allocation the way `compiler.rs` does today (see `docs/abi.md`).
//!
//! `compiler.rs` (fpga-lisp) and `c_backend.rs` (C) both compile this same
//! `Ir` -- see `lower.rs` for the `ast::Expr -> Ir` step that feeds both,
//! and `main.rs` for the live `parse -> macro-expand -> lower -> backend`
//! pipeline.

use crate::compiler_mechanism::RichCompilerMechanismRef;

// These proof-carrying modern variants are separate from the historical
// Ir::Sid route until all legacy lowering/backends are migrated and tested.
#[cfg(feature = "core1-t5-candidate")]
pub use crate::current_exact_model::{
    CmlMechanism, ModernIr, VerifiedProgramIr, lower as lower_verified_modern_ast,
};

/// A fully self-contained literal produced by `quote` -- data, never
/// executed. Kept separate from `Ir` itself because quoted data has no
/// binding structure (no `Var`, no `App`) to normalize.
#[derive(Debug, Clone, PartialEq)]
pub enum Quoted {
    Int(i64),
    Float(f64),
    Rational(i64, u64),
    /// cml#13: a quoted symbol carries both forms without picking one at
    /// lowering time. `uppercased` is cml's historical target-identifier
    /// convention (fpga-lisp/C backends key their symbol tables on it,
    /// unchanged); `original` is the exact spelling `my-lisp` admitted as
    /// data identity (e.g. `radio` vs `RADIO` stay distinct). A backend
    /// that needs `eq`-correct quoted-symbol data identity (x86
    /// freestanding) reads `original`; a backend that has always keyed on
    /// the uppercased form keeps doing exactly that, unaffected.
    Sym {
        uppercased: String,
        original: String,
    },
    Str(String),
    Nil,
    List(Vec<Quoted>),
    DottedList(Vec<Quoted>, Box<Quoted>),
}

/// The primitive operations `compiler.rs` currently lowers directly to
/// fpga-lisp opcodes (`compile_call`'s non-`_` arms). Kept as a closed
/// set here, mirroring what's actually implemented -- not aspirational.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimOp {
    Add,
    Sub,
    Cons,
    Car,
    Cdr,
    Cddr,
    Cadddr,
    Caar,
    Cadr,
    Caddr,
    List,
    Eq,
    Atom,
    EqualP,
    /// Exact-Q numeric < (semantic 1014), distinct from atom identity Eq.
    /// Backends must preserve the upstream exact numeric 0/1 result domain.
    ExactQLt,
    /// Exact-Q numeric <= (semantic 1017), distinct from atom identity Eq.
    /// Backends must preserve the upstream exact numeric 0/1 result domain.
    ExactQLe,
    /// Exact-Q numeric >= (semantic 1018), distinct from atom identity Eq.
    /// Backends must preserve the upstream exact numeric 0/1 result domain.
    ExactQGe,
    /// Integer quotient (truncate toward zero). Distinct from `/` which may
    /// return rationals; quotient always returns an exact integer.
    Quotient,
    /// CML-private current-SENS mechanism marker. The semantic role has already
    /// been admitted by SENS; this IR value contains only target mechanism data.
    CompilerMechanism(RichCompilerMechanismRef),
    /// CML-private exact-D1 conditional mechanism. Its arguments encode
    /// consecutive (test, body) pairs after SENS has validated D3 COND.
    CompilerConditionalExactD1(RichCompilerMechanismRef),
}

/// Bounded machine-level primitives for direct physical machine access.
///
/// These operations represent irreducible CPU/hardware instructions
/// (e.g. `rdtsc`, `in`, `out`) that provide physical machine mechanism
/// directly to Lisp without any intermediate Rust or C runtime layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachineOp {
    Rdtsc,
    PciConfigCapability,
    PciConfigRead16,
    MmioCapability,
    MmioRead32,
    MmioWrite32,
}

/// Fixed vs. variadic parameter lists, mirroring `compile_lambda`'s three
/// cases (`Expr::List`, `Expr::DottedList`, bare `Expr::Symbol`).
#[derive(Debug, Clone, PartialEq)]
pub enum Params {
    Fixed(Vec<String>),
    Variadic { fixed: Vec<String>, rest: String },
    AllRest(String),
}

/// A ratified my-lisp 2.2 immutable, contiguous numeric value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BufferLiteral {
    I32(Vec<i32>),
    /// Stored IEEE-754 binary32 bits, not host-decimal approximations.
    F32(Vec<u32>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Ir {
    /// Transitional pre-Contract-12 SID8 carrier retained while legacy frontends
    /// and IR consumers are migrated. SID8 is not a current SENS identity and
    /// cannot prove Contract-12 admission, law, authority, or mechanism status.
    /// Current SENS lowering must carry exact DomainIdentity plus separately
    /// verified authority/role and an admitted CML mechanism; Contract-12
    /// backends must reject this legacy node rather than route or reinterpret it.
    Sid(sens::DomainIdentity),
    Int(i64),
    Float(f64),
    Rational(i64, u64),
    String(String),
    Buffer(BufferLiteral),
    /// `nil` / `()` -- the empty list value. Control truth is not implied by
    /// this representation; canonical current `cond` is carried by
    /// `CondMatch` below.
    Nil,
    /// Historical literal `t` compatibility value. Canonical current control
    /// does not treat this IR node as semantic authority for truth.
    True,
    /// Exact SENS D1 predicate value. The bool stores only its one-bit word;
    /// it is not host-language truthiness or a numeric coercion.
    PredicateBit(bool),
    /// A variable reference, resolved by the backend's own env mechanism
    /// (an alist walk on fpga-lisp today; a stack slot or register for a
    /// future C backend -- deliberately not specified here).
    Var(String),
    /// A first-class builtin value or callable representation.
    Builtin(String),
    Quote(Quoted),
    Lambda {
        params: Params,
        body: Box<Ir>,
    },
    /// `(f a b ...)` where `f` is itself an expression (a symbol looked
    /// up as a user function, or a literal `(lambda ...)`).
    App {
        func: Box<Ir>,
        args: Vec<Ir>,
    },
    /// Migration-only historical two-part `(test expression)` control.
    /// Backends may still implement its compatibility truthiness while
    /// upstream source migrates, but new canonical clauses use `CondMatch`.
    Cond {
        branches: Vec<(Ir, Ir)>,
    },
    /// Canonical my-lisp three-part control: `(query expected-result body)`.
    ///
    /// `expected` is quoted data, never executable IR. A backend must compare
    /// the evaluated query result with this data explicitly; it must not
    /// coerce the query result through historical truthiness.
    CondMatch {
        branches: Vec<(Ir, Quoted, Ir)>,
    },
    /// `(let ((n v) ...) body)`; `compiler.rs` itself lowers this to an
    /// immediately-applied lambda (`compile_let`) rather than treating it
    /// as primitive, but it's common enough across backends to keep as
    /// its own IR node instead of re-deriving the lambda-application shape
    /// downstream of every backend.
    Let {
        bindings: Vec<(String, Ir)>,
        body: Box<Ir>,
    },
    /// `(def name value)` -- self-recursive via the letrec placeholder
    /// pattern on whichever backend implements it (see `docs/abi.md`'s
    /// `def` section for fpga-lisp's).
    Def {
        name: String,
        value: Box<Ir>,
    },
    Prim {
        op: PrimOp,
        args: Vec<Ir>,
    },
    /// A bounded machine primitive instruction that lowers directly to native CPU instructions.
    MachinePrim {
        op: MachineOp,
        args: Vec<Ir>,
    },
    /// A self-tail-call recognised by the lowering pass inside a `Def` body.
    ///
    /// Produced only when a `Def`-named function calls *itself* in explicit
    /// tail position. The x86 backend lowers this to a register reload + `jmp`
    /// to the function loop-entry label rather than a native `call`, so the
    /// stack frame depth stays constant for any recursion depth.
    ///
    /// Non-self calls, mutual recursion and general closures remain
    /// `Ir::App` and are rejected by the x86 freestanding preflight.
    TailSelfCall {
        args: Vec<Ir>,
    },
}
