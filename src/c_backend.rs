//! A second consumer of `ir::Ir` (docs/heterogeneous-backends.md step 2):
//! a minimal C emitter, proving the IR extracted in `ir.rs`/`lower.rs` is
//! really backend-neutral and not just fpga-lisp-shaped by accident.
//!
//! Deliberately scoped down from full language coverage -- this is the
//! first C backend increment, not a claim of parity with `compiler.rs`.
//! Supported: integers, `nil`/`t`, variables, `quote` of integers/symbols/
//! lists/dotted lists (CML-C-BACKEND-QUOTED-LISTS), `lambda` with fixed,
//! variadic (`(a b . rest)`), and bare-symbol (`args`) param lists
//! (CML-C-BACKEND-VARIADIC), application, `cond`, `let`
//! (CML-C-BACKEND-LET, derived via an immediately-applied lambda, same
//! technique `compiler.rs` uses), structural `equal?` (`v_equal_p`,
//! recursive -- not just pointer equality), top-level `def` (including
//! self-recursive, via the same letrec-placeholder-plus-backpatch
//! technique `compiler.rs`'s `compile_def` uses on fpga-lisp -- see that
//! function's doc comment and `docs/abi.md`'s `def` section for the
//! shared idea), and exact DomainIdentity callable values: higher-order use, lexical
//! shadowing, presentation-only builtin labels, and fail-closed arity/type
//! boundaries. The C path consumes the same standard DomainIdentity-preserving lowering
//! as every other backend; legacy `Ir::Prim` callable identity is rejected.
//!
//! The runtime is a small tagged-union `Value` with a mutable-cons alist
//! for environments -- the same conceptual model `compiler.rs` uses on
//! fpga-lisp (env is an alist chain; a name's binding is looked up by
//! walking it), just implemented directly as C structs instead of tagged
//! 32-bit words on a heap array.

use crate::c1_driver_runtime::C1_DRIVER_RUNTIME;
use crate::compiler_mechanism::RichCompilerMechanismRef;
use crate::ir::{BufferLiteral, Ir, Params, PrimOp, Quoted};
use std::fmt;

/// Encodes a my-lisp def name as a collision-free C identifier for use as a
/// raw token, e.g. the `ph_<name>` placeholder in `compile_def_placeholder`
/// and `compile_def_backpatch`. Non-alphanumeric characters are encoded by
/// their Unicode scalar value; source names used in `mk_sym` remain unchanged.
fn c_ident(name: &str) -> String {
    let mut out = String::from("c");
    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            out.push(character);
        } else {
            out.push('_');
            out.push_str(&format!("{:X}", character as u32));
            out.push('_');
        }
    }
    out
}

fn c_i64_literal(value: i64) -> String {
    match value {
        i64::MIN => "INT64_MIN".to_string(),
        value if value < 0 => format!("(-INT64_C({}))", value.unsigned_abs()),
        value => format!("INT64_C({value})"),
    }
}

fn c_rational_expr(num: i64, den: u64) -> Result<String, CompileError> {
    let den = i64::try_from(den).map_err(|_| {
        CompileError::UnsupportedVariant("rational denominator exceeds signed 64-bit C runtime")
    })?;
    Ok(format!(
        "mk_rational({}, {})",
        c_i64_literal(num),
        c_i64_literal(den)
    ))
}

/// Errors that can occur during C code generation.
#[derive(Debug, Clone)]
pub enum CompileError {
    /// A `def` form appeared in a non-top-level position.
    NestedDef,
    /// Floating buffers are not yet represented by this scalar C runtime.
    UnsupportedTypedBuffer,
    /// An IR variant that this backend does not yet support.
    UnsupportedVariant(&'static str),
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompileError::NestedDef => write!(
                f,
                "def is only supported at the top level of a program, not nested"
            ),
            CompileError::UnsupportedTypedBuffer => write!(
                f,
                "unsupported typed numeric buffer in C backend: use a compute backend"
            ),
            CompileError::UnsupportedVariant(variant) => {
                write!(f, "unsupported IR variant in C backend: {variant}")
            }
        }
    }
}

impl std::error::Error for CompileError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CConditionalMechanism {
    /// Historical two-part COND compatibility: any non-NIL runtime value is true.
    CompatibilityTruthiness,
    /// Current exact D3 COND mechanism: tests must return exact D1 PredicateBit.
    CurrentExactD1,
}

pub struct CBackend {
    functions: Vec<String>,
    fn_counter: usize,
    conditional_mechanism: CConditionalMechanism,
    preserve_quoted_symbol_spelling: bool,
}

/// Літерали `mk_sid_callable(width, bits)` для C-рантайму.
///
/// Замінює колишній `0b{sid}`: `Display` у `CoreDomainIdentity` друкує рівно
/// `width` бітів, тому після переходу на доменні тотожності `car` (D3:100)
/// давав `0b100` = 4 і виконував `cons`. Тепер ширина й біти передаються
/// окремо, і C-рантайм адресує за парою, а не за плоским байтом.
fn callable_identity_literal(identity: sens::DomainIdentity) -> Result<String, CompileError> {
    let callable = identity
        .core_operation()
        .ok_or(CompileError::UnsupportedVariant(
            "non-core domain identity is not a callable value",
        ))?;
    Ok(format!(
        "{}, 0b{:b}",
        callable.width(),
        callable.packed_bits()
    ))
}

const RUNTIME: &str = r##"
#if defined(__wasi__)
#include <errno.h>
#include <stdarg.h>
#include <unistd.h>
#else
#include <stdio.h>
#endif
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <limits.h>
#include <stdint.h>
#include <inttypes.h>

typedef struct Value Value;
typedef enum { TAG_NIL, TAG_INT, TAG_SYM, TAG_CONS, TAG_I32_BUFFER, TAG_CLOSURE, TAG_BUILTIN, TAG_SID_CALLABLE, TAG_RATIONAL, TAG_STRING, TAG_PREDICATE_BIT, TAG_DOMAIN_IDENTITY } Tag;
struct Value {
    Tag tag;
    union {
        int64_t i;
        const char *sym;
        struct { Value *car; Value *cdr; } cons;
        struct { int32_t *data; size_t len; } i32_buffer;
        struct { Value *(*fn)(Value *args, Value *env); Value *env; } closure;
        struct { const char *name; Value *(*fn)(Value *args, Value *env); } builtin;
        struct { uint8_t width; uint16_t packed_bits; } sid_callable;
        uint8_t predicate_bit;
        struct { uint8_t width; uint8_t packed_bits; } domain_identity;
        struct { int64_t num; int64_t den; } rat;
        const char *str;
    } u;
};
#if defined(__wasi__)
_Static_assert(sizeof(void *) == 4, "WASI backend requires wasm32 pointers");
_Static_assert(sizeof(size_t) == 4, "WASI backend requires wasm32 size_t");
_Static_assert(sizeof(Tag) == 4, "WASI backend requires a 32-bit C enum Tag");
_Static_assert(sizeof(int32_t) == 4, "CML I32 buffers require 32-bit int32_t");
_Static_assert(sizeof(int64_t) == 8, "CML integers require 64-bit int64_t");
_Static_assert(offsetof(Value, u) == 8, "unexpected wasm32 CML Value union offset");
_Static_assert(sizeof(Value) == 24, "unexpected wasm32 CML Value layout");

static void cml_wasi_write_all(int fd, const char *data, size_t length) {
    while (length != 0) {
        ssize_t written = write(fd, data, length);
        if (written < 0) {
            if (errno == EINTR) continue;
            return;
        }
        if (written == 0) return;
        data += written;
        length -= (size_t)written;
    }
}

static void cml_wasi_write_u64(int fd, uint64_t value) {
    char digits[20];
    size_t length = 0;
    do {
        digits[length++] = (char)('0' + value % 10);
        value /= 10;
    } while (value != 0);
    while (length != 0) cml_wasi_write_all(fd, &digits[--length], 1);
}

static void cml_wasi_write_i64(int fd, int64_t value) {
    uint64_t magnitude;
    if (value < 0) {
        cml_wasi_write_all(fd, "-", 1);
        magnitude = (uint64_t)(-(value + 1)) + UINT64_C(1);
    } else {
        magnitude = (uint64_t)value;
    }
    cml_wasi_write_u64(fd, magnitude);
}

static void cml_wasi_write_string(int fd, const char *value) {
    if (value == NULL) value = "(null)";
    cml_wasi_write_all(fd, value, strlen(value));
}

static void cml_wasi_vprintf_fd(int fd, const char *format, va_list arguments) {
    while (*format != '\0') {
        if (*format != '%') {
            const char *start = format;
            while (*format != '\0' && *format != '%') ++format;
            cml_wasi_write_all(fd, start, (size_t)(format - start));
            continue;
        }
        ++format;
        if (*format == '%') {
            cml_wasi_write_all(fd, "%", 1);
            ++format;
            continue;
        }
        int is_long = 0;
        while (*format == 'l') { is_long = 1; ++format; }
        switch (*format++) {
            case 's': cml_wasi_write_string(fd, va_arg(arguments, const char *)); break;
            case 'd':
            case 'i':
                if (is_long) cml_wasi_write_i64(fd, va_arg(arguments, int64_t));
                else cml_wasi_write_i64(fd, (int64_t)va_arg(arguments, int));
                break;
            case 'u':
                if (is_long) cml_wasi_write_u64(fd, va_arg(arguments, uint64_t));
                else cml_wasi_write_u64(fd, (uint64_t)va_arg(arguments, unsigned int));
                break;
            default: cml_wasi_write_all(fd, "<?>", 3); break;
        }
    }
}

static void cml_wasi_printf_fd(int fd, const char *format, ...) {
    va_list arguments;
    va_start(arguments, format);
    cml_wasi_vprintf_fd(fd, format, arguments);
    va_end(arguments);
}

static void cml_wasi_printf(const char *format, ...) {
    va_list arguments;
    va_start(arguments, format);
    cml_wasi_vprintf_fd(STDOUT_FILENO, format, arguments);
    va_end(arguments);
}

static int cml_wasi_putchar(int character) {
    char byte = (char)character;
    cml_wasi_write_all(STDOUT_FILENO, &byte, 1);
    return (unsigned char)byte;
}

#define printf cml_wasi_printf
#define putchar cml_wasi_putchar
#endif

static Value NIL_V = { TAG_NIL, { .i = 0 } };
/* Canonical `t` as an ordinary Symbol, not a manufactured Tag::True
 * primitive -- 2026-09-04, applying the owner's paradigm (substrates
 * witness my-lisp's semantics, never invent their own; see
 * docs/language-core-axioms.md's G1/G6/G7 boundary note in my-lisp).
 * Same fix shape already proven in fpga-lisp's RTL and wsm-my-lisp's
 * asm nucleus: t goes through the exact same representation any other
 * interned symbol already uses. Every existing `&TRUE_V` call site is
 * left untouched -- only what TRUE_V itself is changes. */
static Value TRUE_V = { TAG_SYM, { .sym = "T" } };
static Value *global_env = &NIL_V;

static void runtime_error(const char *kind, const char *detail);
/* COMPILER-08: optional bounded heap. Default unbounded (SIZE_MAX).
 * Compile with -DCML_HEAP_LIMIT=N to cap total bytes from checked_malloc. */
#ifndef CML_HEAP_LIMIT
#define CML_HEAP_LIMIT ((size_t)-1)
#endif
static size_t cml_bytes_allocated = 0;
static void *checked_malloc(size_t bytes) {
    size_t need = bytes == 0 ? 1 : bytes;
    if (CML_HEAP_LIMIT != ((size_t)-1)) {
        if (cml_bytes_allocated > CML_HEAP_LIMIT || need > CML_HEAP_LIMIT - cml_bytes_allocated)
            runtime_error("OutOfMemory", "C backend heap limit exceeded");
    }
    void *memory = malloc(need);
    if (memory == NULL) runtime_error("OutOfMemory", "C backend heap allocation");
    cml_bytes_allocated += need;
    return memory;
}

static Value *mk_int(int64_t n) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_INT; v->u.i = n; return v; }
static Value *mk_sym(const char *s) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_SYM; v->u.sym = s; return v; }
static Value *mk_cons(Value *a, Value *b) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_CONS; v->u.cons.car = a; v->u.cons.cdr = b; return v; }
static Value *mk_i32_buffer(const int32_t *data, size_t len) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_I32_BUFFER; v->u.i32_buffer.data = checked_malloc(len * sizeof(int32_t)); v->u.i32_buffer.len = len; memcpy(v->u.i32_buffer.data, data, len * sizeof(int32_t)); return v; }
static Value *mk_closure(Value *(*fn)(Value*, Value*), Value *env) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_CLOSURE; v->u.closure.fn = fn; v->u.closure.env = env; return v; }
static Value *mk_builtin(const char *name, Value *(*fn)(Value*, Value*)) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_BUILTIN; v->u.builtin.name = name; v->u.builtin.fn = fn; return v; }
static Value *mk_sid_callable(uint8_t width, uint16_t packed_bits) {
    Value *v = checked_malloc(sizeof(Value));
    v->tag = TAG_SID_CALLABLE;
    v->u.sid_callable.width = width;
    v->u.sid_callable.packed_bits = packed_bits;
    return v;
}
/* Current SENS D1 is an exact one-bit domain value, not NIL, integer 0/1,
 * a one-element list, a symbol, or host/C truth. This is a backend-private
 * carrier only; SENS still owns when a computation has D1 semantics. */
static Value *mk_predicate_bit(int bit) {
    if (bit != 0 && bit != 1) runtime_error("Type", "PredicateBit must be exactly 0 or 1");
    Value *v = checked_malloc(sizeof(Value));
    v->tag = TAG_PREDICATE_BIT;
    v->u.predicate_bit = (uint8_t)bit;
    return v;
}
static Value *mk_string(const char *s) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_STRING; v->u.str = s; return v; }

/* Exact-domain program-data carrier for the C1 driver. This is representation
 * only: width/payload are preserved exactly; no compiler role or mechanism is
 * selected here. */
static Value *mk_domain_identity(uint8_t width, uint8_t packed_bits) {
    if (width < 1 || width > 8) runtime_error("Type", "DomainIdentity width must be 1..8");
    uint16_t limit = (uint16_t)1u << width;
    if ((uint16_t)packed_bits >= limit)
        runtime_error("Type", "DomainIdentity payload exceeds declared width");
    Value *v = checked_malloc(sizeof(Value));
    v->tag = TAG_DOMAIN_IDENTITY;
    v->u.domain_identity.width = width;
    v->u.domain_identity.packed_bits = packed_bits;
    return v;
}

static Value *domain_identity_shape(Value *identity) {
    if (identity->tag != TAG_DOMAIN_IDENTITY)
        runtime_error("Type", "domain identity shape expects exact DomainIdentity");
    uint8_t width = identity->u.domain_identity.width;
    uint8_t bits = identity->u.domain_identity.packed_bits;
    Value *bit_list = &NIL_V;
    /* cons prepends, so consume packed bits LSB->MSB to materialize the
     * source-order list MSB-first, matching SENS domain_identity_shape_mechanism. */
    for (uint8_t index = 0; index < width; ++index) {
        bit_list = mk_cons(mk_predicate_bit((bits >> index) & 1u), bit_list);
    }
    return mk_cons(mk_int(width), mk_cons(bit_list, &NIL_V));
}


static int64_t checked_i64_add(int64_t a, int64_t b);
static int64_t checked_i64_sub(int64_t a, int64_t b);

static uint64_t rational_gcd(int64_t a, int64_t b) {
    uint64_t left = a < 0 ? (uint64_t)(-(a + 1)) + UINT64_C(1) : (uint64_t)a;
    uint64_t right = b < 0 ? (uint64_t)(-(b + 1)) + UINT64_C(1) : (uint64_t)b;
    while (right != 0) { uint64_t t = left % right; left = right; right = t; }
    return left;
}

static int64_t rational_checked_mul(int64_t a, int64_t b) {
    // Contract 3.0 named kind: NumericOverflow
    if (a > 0) {
        if (b > 0) { if (a > INT64_MAX / b) runtime_error("NumericOverflow", "rational numerator/denominator overflow"); }
        else if (b < 0) { if (b < INT64_MIN / a) runtime_error("NumericOverflow", "rational numerator/denominator overflow"); }
    } else if (a < 0) {
        if (b > 0) { if (a < INT64_MIN / b) runtime_error("NumericOverflow", "rational numerator/denominator overflow"); }
        else if (b < 0) { if (a != 0 && b < INT64_MAX / a) runtime_error("NumericOverflow", "rational numerator/denominator overflow"); }
    }
    return a * b;
}

// Build a normalized rational: denominator normalized positive (a negative
// value lives in the numerator), and both divided by their gcd. Values that
// reduce to an integer are not collapsed here -- they stay TAG_RATIONAL so
// the printed form is stable and the exact denominator is preserved -- but a
// zero denominator is a hard Type error, matching the WSM exact-arithmetic
// contract.
static Value *mk_rational(int64_t num, int64_t den) {
    if (den == 0) runtime_error("Type", "rational denominator is zero");
    if (den < 0) {
        num = rational_checked_mul(num, -1);
        den = rational_checked_mul(den, -1);
    }
    uint64_t g = rational_gcd(num, den);
    if (g != 0) {
        int64_t signed_g = (int64_t)g;
        num /= signed_g;
        den /= signed_g;
    }
    Value *v = checked_malloc(sizeof(Value));
    v->tag = TAG_RATIONAL;
    v->u.rat.num = num;
    v->u.rat.den = den;
    return v;
}

static int rat_is_integer(Value *v) { return v->tag == TAG_RATIONAL && v->u.rat.den == 1; }

static Value *v_rat_add(Value *a, Value *b) {
    int64_t n = checked_i64_add(rational_checked_mul(a->u.rat.num, b->u.rat.den), rational_checked_mul(b->u.rat.num, a->u.rat.den));
    int64_t d = rational_checked_mul(a->u.rat.den, b->u.rat.den);
    return mk_rational(n, d);
}
static Value *v_rat_sub(Value *a, Value *b) {
    int64_t n = checked_i64_sub(rational_checked_mul(a->u.rat.num, b->u.rat.den), rational_checked_mul(b->u.rat.num, a->u.rat.den));
    int64_t d = rational_checked_mul(a->u.rat.den, b->u.rat.den);
    return mk_rational(n, d);
}
static Value *v_rat_mul(Value *a, Value *b) {
    int64_t n = rational_checked_mul(a->u.rat.num, b->u.rat.num);
    int64_t d = rational_checked_mul(a->u.rat.den, b->u.rat.den);
    return mk_rational(n, d);
}
static Value *v_rat_div(Value *a, Value *b) {
    if (b->u.rat.num == 0) runtime_error("DivisionByZero", "rational division by zero");
    int64_t n = rational_checked_mul(a->u.rat.num, b->u.rat.den);
    int64_t d = rational_checked_mul(a->u.rat.den, b->u.rat.num);
    return mk_rational(n, d);
}

static Value *v_car(Value *v) { return v->u.cons.car; }
static Value *v_cdr(Value *v) { return v->u.cons.cdr; }
static int is_atom(Value *v) { return v->tag != TAG_CONS; }
static int truthy(Value *v) { return v->tag != TAG_NIL; }

/* Compatibility Ir::Cond is narrower than historical Lisp truthiness.
 * It consumes only the already-existing one-element (1)/(0) compatibility
 * predicate record. Current exact D1 uses require_predicate_bit instead. */
static int compatibility_cond_selects(Value *value) {
    if (value->tag != TAG_CONS) {
        runtime_error("Type", "compatibility cond test must be (1) or (0)");
    }
    Value *head = value->u.cons.car;
    Value *tail = value->u.cons.cdr;
    if (tail->tag != TAG_NIL || head->tag != TAG_INT ||
        (head->u.i != 0 && head->u.i != 1)) {
        runtime_error("Type", "compatibility cond test must be (1) or (0)");
    }
    return head->u.i == 1;
}

static Value *relation_record(const char *kind, const char *value) {
    return mk_cons(mk_sym(kind), mk_cons(mk_sym(value), &NIL_V));
}

/// Truthy result for primitives per corpus: (1) for true, (0) for false, () for nil/false in atom?.
static Value *truthy_val(int same) {
    return same ? mk_cons(mk_int(1), &NIL_V) : mk_cons(mk_int(0), &NIL_V);
}

static Value *falsy_val(void) {
    return &NIL_V;
}

static Value *v_structural_kind(Value *v) {
    if (v->tag == TAG_NIL) return &NIL_V;           // nil -> ()
    if (!is_atom(v)) return truthy_val(0);          // pair -> (0)
    return truthy_val(1);                           // atom -> (1)
}

static Value *identity_relation(int same) {
    return truthy_val(same);
}

static Value *structural_relation(int same) {
    return truthy_val(same);
}

static int v_eq_same(Value *a, Value *b) {
    if (a->tag != b->tag) return 0;
    switch (a->tag) {
        case TAG_NIL: return 1;
        case TAG_INT: return a->u.i == b->u.i;
        case TAG_RATIONAL:
            return rational_checked_mul(a->u.rat.num, b->u.rat.den)
                == rational_checked_mul(b->u.rat.num, a->u.rat.den);
        case TAG_SYM: return strcmp(a->u.sym, b->u.sym) == 0;
        case TAG_STRING: return strcmp(a->u.str, b->u.str) == 0;
        case TAG_PREDICATE_BIT: return a->u.predicate_bit == b->u.predicate_bit;
        /* Callable identity is the SID payload, not the allocation address.
         * Без цієї гілки обидві функції падали в `default: return a == b`,
         * тобто порівнювали ВКАЗІВНИКИ: два викличні об'єкти з однаковими
         * бітами вважалися різними. Це суперечило коментарю в коді
         * («The callable identity is the DomainIdentity payload») і робило рівність
         * залежною від алокації. */
        case TAG_SID_CALLABLE:
            return a->u.sid_callable.width == b->u.sid_callable.width
                && a->u.sid_callable.packed_bits == b->u.sid_callable.packed_bits;
        case TAG_DOMAIN_IDENTITY:
            return a->u.domain_identity.width == b->u.domain_identity.width
                && a->u.domain_identity.packed_bits == b->u.domain_identity.packed_bits;
        default: return a == b;
    }
}

static Value *v_eq(Value *a, Value *b) {
    return truthy_val(v_eq_same(a, b));
}

/* Current exact-domain predicate mechanisms. They are deliberately separate
 * from the historical builtin/DomainIdentity mechanisms below, whose observable result
 * carrier remains the compatibility (1)/(0) list representation. */
static Value *v_atom_predicate(Value *v) {
    return mk_predicate_bit(is_atom(v));
}

static Value *v_eq_predicate(Value *a, Value *b) {
    if (a->tag == TAG_CONS || b->tag == TAG_CONS) runtime_error("Type", "eq");
    return mk_predicate_bit(v_eq_same(a, b));
}

static int v_equal_p(Value *a, Value *b) {
    if (a->tag != b->tag) return 0;
    switch (a->tag) {
        case TAG_NIL: return 1;
        case TAG_INT: return a->u.i == b->u.i;
        case TAG_RATIONAL: return rational_checked_mul(a->u.rat.num, b->u.rat.den) == rational_checked_mul(b->u.rat.num, a->u.rat.den);
        case TAG_SYM: return strcmp(a->u.sym, b->u.sym) == 0;
        case TAG_DOMAIN_IDENTITY:
            return a->u.domain_identity.width == b->u.domain_identity.width
                && a->u.domain_identity.packed_bits == b->u.domain_identity.packed_bits;
        case TAG_PREDICATE_BIT: return a->u.predicate_bit == b->u.predicate_bit;
        /* Callable identity is the SID payload, not the allocation address.
         * Без цієї гілки обидві функції падали в `default: return a == b`,
         * тобто порівнювали ВКАЗІВНИКИ: два викличні об'єкти з однаковими
         * бітами вважалися різними. Це суперечило коментарю в коді
         * («The callable identity is the DomainIdentity payload») і робило рівність
         * залежною від алокації. */
        case TAG_SID_CALLABLE:
            return a->u.sid_callable.width == b->u.sid_callable.width
                && a->u.sid_callable.packed_bits == b->u.sid_callable.packed_bits;
        case TAG_CONS: return v_equal_p(a->u.cons.car, b->u.cons.car) && v_equal_p(a->u.cons.cdr, b->u.cons.cdr);
        case TAG_I32_BUFFER:
            if (a->u.i32_buffer.len != b->u.i32_buffer.len) return 0;
            for (size_t i = 0; i < a->u.i32_buffer.len; i++) if (a->u.i32_buffer.data[i] != b->u.i32_buffer.data[i]) return 0;
            return 1;
        default: return a == b;
    }
}

// If either operand is rational, compute exactly using cross-multiplication;
// otherwise use plain fixnum traces, preserving the existing fast path.
static Value *to_rational(Value *v) {
    if (v->tag == TAG_RATIONAL) return v;
    if (v->tag == TAG_INT) return mk_rational(v->u.i, 1);
    return NULL;
}

// Backend mechanism for semantic 1014. The semantic identity/result domain
// remains upstream-owned; this projection returns exact numeric 0/1 rather
// than C truth or Lisp t/nil. Cross multiplication preserves exact rational
// ordering within this backend's existing checked-long representation.
static Value *v_exact_q_lt(Value *a, Value *b) {
    if ((a->tag != TAG_INT && a->tag != TAG_RATIONAL) ||
        (b->tag != TAG_INT && b->tag != TAG_RATIONAL))
        runtime_error("Type", "<");
    int64_t a_num = a->tag == TAG_INT ? a->u.i : a->u.rat.num;
    int64_t a_den = a->tag == TAG_INT ? 1 : a->u.rat.den;
    int64_t b_num = b->tag == TAG_INT ? b->u.i : b->u.rat.num;
    int64_t b_den = b->tag == TAG_INT ? 1 : b->u.rat.den;
    int64_t left = rational_checked_mul(a_num, b_den);
    int64_t right = rational_checked_mul(b_num, a_den);
    return mk_int(left < right ? 1 : 0);
}
static int64_t checked_i64_add(int64_t a, int64_t b) {
    if ((b > 0 && a > INT64_MAX - b) || (b < 0 && a < INT64_MIN - b))
        runtime_error("NumericOverflow", "integer addition overflow");
    return a + b;
}
static int64_t checked_i64_sub(int64_t a, int64_t b) {
    if ((b < 0 && a > INT64_MAX + b) || (b > 0 && a < INT64_MIN + b))
        runtime_error("NumericOverflow", "integer subtraction overflow");
    return a - b;
}
static int64_t checked_i64_mul(int64_t a, int64_t b) {
    if (a > 0) {
        if (b > 0) { if (a > INT64_MAX / b) runtime_error("NumericOverflow", "integer multiplication overflow"); }
        else if (b < 0) { if (b < INT64_MIN / a) runtime_error("NumericOverflow", "integer multiplication overflow"); }
    } else if (a < 0) {
        if (b > 0) { if (a < INT64_MIN / b) runtime_error("NumericOverflow", "integer multiplication overflow"); }
        else if (b < 0) { if (a != 0 && b < INT64_MAX / a) runtime_error("NumericOverflow", "integer multiplication overflow"); }
    }
    return a * b;
}
static Value *v_add(Value *a, Value *b) {
    if (a->tag == TAG_RATIONAL || b->tag == TAG_RATIONAL)
        return v_rat_add(to_rational(a), to_rational(b));
    return mk_int(checked_i64_add(a->u.i, b->u.i));
}
static Value *v_sub(Value *a, Value *b) {
    if (a->tag == TAG_RATIONAL || b->tag == TAG_RATIONAL)
        return v_rat_sub(to_rational(a), to_rational(b));
    return mk_int(checked_i64_sub(a->u.i, b->u.i));
}

static void runtime_error(const char *kind, const char *detail) {
#if defined(__wasi__)
    cml_wasi_printf_fd(STDERR_FILENO, "%s: %s\n", kind, detail);
    _Exit(1);
#else
    fprintf(stderr, "%s: %s\n", kind, detail);
    exit(1);
#endif
}

static int list_length(Value *args) {
    int length = 0;
    while (args->tag == TAG_CONS) { length++; args = v_cdr(args); }
    if (args->tag != TAG_NIL) runtime_error("Type", "call arguments must form a proper list");
    return length;
}

static void require_arity(Value *args, int expected, const char *name) {
    if (list_length(args) != expected) runtime_error("Arity", name);
}

static void require_min_arity(Value *args, int minimum, const char *name) {
    if (list_length(args) < minimum) runtime_error("Arity", name);
}

static void require_tag(Value *value, Tag expected, const char *name) {
    if (value->tag != expected) runtime_error("Type", name);
}

/* Mechanism seam for current exact COND (#609/#1663): D1:1 selects,
 * D1:0 skips, and structural EMPTY is the distinct no-witness non-selection.
 * Never use generic truthiness or numeric/list coercion here. */
static int require_predicate_bit(Value *value, const char *name) {
    if (value->tag == TAG_NIL) return 0;
    if (value->tag != TAG_PREDICATE_BIT) runtime_error("Type", name);
    return value->u.predicate_bit == 1;
}

static Value *arg_at(Value *args, int index) {
    while (index-- > 0) args = v_cdr(args);
    return v_car(args);
}

static void require_number(Value *value, const char *name) {
    if (value->tag != TAG_INT && value->tag != TAG_RATIONAL) runtime_error("Type", name);
}

static Value *builtin_add(Value *args, Value *env) { (void)env; require_arity(args, 2, "+"); require_number(arg_at(args, 0), "+"); require_number(arg_at(args, 1), "+"); return v_add(arg_at(args, 0), arg_at(args, 1)); }
static Value *builtin_subtract(Value *args, Value *env) {
    (void)env;
    require_min_arity(args, 1, "-");
    Value *result = arg_at(args, 0);
    require_number(result, "-");
    args = v_cdr(args);
    if (args->tag == TAG_NIL) {
        if (result->tag == TAG_RATIONAL)
            return mk_rational(rational_checked_mul(result->u.rat.num, -1), result->u.rat.den);
        return mk_int(checked_i64_sub(0, result->u.i));
    }
    while (args->tag == TAG_CONS) {
        Value *operand = v_car(args);
        require_number(operand, "-");
        result = v_sub(result, operand);
        args = v_cdr(args);
    }
    return result;
}
static Value *builtin_mul(Value *args, Value *env) {
    (void)env;
    require_min_arity(args, 2, "*");
    Value *result = arg_at(args, 0);
    require_number(result, "*");
    args = v_cdr(args);
    while (args->tag == TAG_CONS) {
        Value *operand = v_car(args);
        require_number(operand, "*");
        if (result->tag == TAG_RATIONAL || operand->tag == TAG_RATIONAL)
            result = v_rat_mul(to_rational(result), to_rational(operand));
        else result = mk_int(checked_i64_mul(result->u.i, operand->u.i));
        args = v_cdr(args);
    }
    return result;
}
static Value *builtin_div(Value *args, Value *env) {
    (void)env;
    require_min_arity(args, 2, "/");
    Value *result = arg_at(args, 0);
    require_number(result, "/");
    args = v_cdr(args);
    while (args->tag == TAG_CONS) {
        Value *operand = v_car(args);
        require_number(operand, "/");
        result = v_rat_div(to_rational(result), to_rational(operand));
        args = v_cdr(args);
    }
    return result;
}
/* Ratified SENS syntax wire SW\x01 decoder for C1 program-data.
 *
 * This is transport only. DomainCall is not a special runtime node on the
 * wire: it is a list whose head is TAG_DOMAIN_IDENTITY. The decoder therefore
 * cannot select a compiler role or backend mechanism. Unsupported/historical
 * tags fail closed.
 */
static uint64_t sw_get_varint(const uint8_t *bytes, size_t len, size_t *pos) {
    uint64_t value = 0;
    for (unsigned shift = 0; shift < 64; shift += 7) {
        if (*pos >= len) runtime_error("Wire", "truncated SW varint");
        uint8_t byte = bytes[(*pos)++];
        value |= ((uint64_t)(byte & 0x7fu)) << shift;
        if (byte < 0x80u) return value;
    }
    runtime_error("Wire", "overlong SW varint");
    return 0;
}

static Value *sw_decode_expr(const uint8_t *bytes, size_t len, size_t *pos, unsigned depth);

static Value *sw_decode_list(
    const uint8_t *bytes,
    size_t len,
    size_t *pos,
    size_t count,
    unsigned depth
) {
    if (count > len - *pos) runtime_error("Wire", "impossible SW list length");
    if (count > SIZE_MAX / sizeof(Value *))
        runtime_error("Wire", "SW list allocation overflow");
    Value **items = checked_malloc(count * sizeof(Value *));
    for (size_t i = 0; i < count; ++i)
        items[i] = sw_decode_expr(bytes, len, pos, depth + 1);

    Value *list = &NIL_V;
    for (size_t i = count; i > 0; --i)
        list = mk_cons(items[i - 1], list);
    free(items);
    return list;
}

static char *sw_decode_text(const uint8_t *bytes, size_t len, size_t *pos) {
    uint64_t raw_len = sw_get_varint(bytes, len, pos);
    if (raw_len > SIZE_MAX - 1) runtime_error("Wire", "SW text length overflow");
    size_t text_len = (size_t)raw_len;
    if (text_len > len - *pos) runtime_error("Wire", "truncated SW text");
    char *text = checked_malloc(text_len + 1);
    memcpy(text, bytes + *pos, text_len);
    text[text_len] = '\0';
    *pos += text_len;
    return text;
}

static Value *sw_decode_expr(const uint8_t *bytes, size_t len, size_t *pos, unsigned depth) {
    if (depth > 768u) runtime_error("Wire", "SW structure nesting limit exceeded");
    if (*pos >= len) runtime_error("Wire", "truncated SW expression");

    uint8_t tag = bytes[(*pos)++];
    if (tag < 0x40u) return mk_int((int64_t)tag);
    if (tag >= 0x40u && tag < 0x50u)
        return sw_decode_list(bytes, len, pos, (size_t)(tag - 0x40u), depth);

    switch (tag) {
        case 0x50u: {
            uint64_t raw_count = sw_get_varint(bytes, len, pos);
            if (raw_count > SIZE_MAX) runtime_error("Wire", "SW list length overflow");
            return sw_decode_list(bytes, len, pos, (size_t)raw_count, depth);
        }
        case 0x51u:
            runtime_error("Wire", "legacy byte identity is forbidden in current C1 program-data");
            return &NIL_V;
        case 0x52u: {
            uint64_t zigzag = sw_get_varint(bytes, len, pos);
            int64_t integer = (int64_t)(zigzag >> 1) ^ -(int64_t)(zigzag & 1u);
            return mk_int(integer);
        }
        case 0x53u:
            runtime_error("Wire", "floating SW number unsupported in current C1 nucleus");
            return &NIL_V;
        case 0x54u:
            runtime_error("Wire", "rational SW literal unsupported in current C1 nucleus");
            return &NIL_V;
        case 0x55u:
            return mk_string(sw_decode_text(bytes, len, pos));
        case 0x56u:
            return mk_sym(sw_decode_text(bytes, len, pos));
        case 0x57u: {
            Value *head = sw_decode_expr(bytes, len, pos, depth + 1);
            Value *tail = sw_decode_expr(bytes, len, pos, depth + 1);
            return mk_cons(head, tail);
        }
        case 0x58u:
            runtime_error("Wire", "resolved Local is forbidden in source-shaped C1 program-data");
            return &NIL_V;
        case 0x59u: {
            if (*pos + 2 > len) runtime_error("Wire", "truncated DomainIdentity");
            uint8_t width = bytes[(*pos)++];
            uint8_t payload = bytes[(*pos)++];
            if (width == 1) return mk_predicate_bit(payload);
            return mk_domain_identity(width, payload);
        }
        case 0x5au:
            runtime_error("Wire", "binary-number SW literal unsupported in current C1 nucleus");
            return &NIL_V;
        default:
            runtime_error("Wire", "unknown SENS SW tag");
            return &NIL_V;
    }
}

static Value *decode_sens_program_wire(const uint8_t *bytes, size_t len) {
    if (len < 4 || bytes[0] != 0x53u || bytes[1] != 0x57u || bytes[2] != 0x01u)
        runtime_error("Wire", "invalid SENS SW\\x01 magic");

    size_t pos = 3;
    uint64_t raw_count = sw_get_varint(bytes, len, &pos);
    if (raw_count > SIZE_MAX) runtime_error("Wire", "SW program length overflow");
    Value *program = sw_decode_list(bytes, len, &pos, (size_t)raw_count, 0);
    if (pos != len) runtime_error("Wire", "trailing bytes after SENS program");
    return program;
}

static Value *builtin_domain_identity_shape(Value *args, Value *env) {
    (void)env;
    require_arity(args, 1, "domain-identity-shape");
    return domain_identity_shape(arg_at(args, 0));
}
static Value *builtin_domain_identity_shape_or_empty(Value *args, Value *env) {
    (void)env;
    require_arity(args, 1, "domain-identity-shape-or-empty");
    Value *value = arg_at(args, 0);
    if (value->tag != TAG_DOMAIN_IDENTITY) return &NIL_V;
    return domain_identity_shape(value);
}
static Value *builtin_cons(Value *args, Value *env) { (void)env; require_arity(args, 2, "cons"); return mk_cons(arg_at(args, 0), arg_at(args, 1)); }
static Value *builtin_car(Value *args, Value *env) { (void)env; require_arity(args, 1, "car"); require_tag(arg_at(args, 0), TAG_CONS, "car"); return v_car(arg_at(args, 0)); }
static Value *builtin_cdr(Value *args, Value *env) { (void)env; require_arity(args, 1, "cdr"); require_tag(arg_at(args, 0), TAG_CONS, "cdr"); return v_cdr(arg_at(args, 0)); }
static Value *builtin_eq(Value *args, Value *env) {
    (void)env;
    require_arity(args, 2, "eq");
    Value *left = arg_at(args, 0);
    Value *right = arg_at(args, 1);
    if (left->tag == TAG_CONS || right->tag == TAG_CONS) runtime_error("Type", "eq");
    return v_eq(left, right);
}
static Value *builtin_atom(Value *args, Value *env) { (void)env; require_arity(args, 1, "atom"); return v_structural_kind(arg_at(args, 0)); }
static Value *builtin_equal_p(Value *args, Value *env) { (void)env; require_arity(args, 2, "equal?"); return structural_relation(v_equal_p(arg_at(args, 0), arg_at(args, 1))); }
static Value *builtin_exact_q_lt(Value *args, Value *env) {
    (void)env;
    require_arity(args, 2, "<");
    require_number(arg_at(args, 0), "<");
    require_number(arg_at(args, 1), "<");
    return v_exact_q_lt(arg_at(args, 0), arg_at(args, 1));
}

static Value *apply_sid_callable(uint8_t width, uint16_t packed_bits, Value *args) {
    switch ((width << 16) | packed_bits) {
        case (3 << 16) | 0b010: return builtin_atom(args, &NIL_V);
        case (3 << 16) | 0b101: return builtin_eq(args, &NIL_V);
        case (3 << 16) | 0b111: return builtin_cons(args, &NIL_V);
        case (3 << 16) | 0b100: return builtin_car(args, &NIL_V);
        case (3 << 16) | 0b011: return builtin_cdr(args, &NIL_V);
        case (5 << 16) | 0b01010: return builtin_add(args, &NIL_V);
        case (5 << 16) | 0b01011: return builtin_subtract(args, &NIL_V);
        case (5 << 16) | 0b10110: return builtin_mul(args, &NIL_V);
        case (8 << 16) | 0b11110110: return builtin_div(args, &NIL_V);
        case (5 << 16) | 0b11010: return builtin_exact_q_lt(args, &NIL_V);
        /* Числова рівність (`exact-q-equal`, identity 00011100) у C-бекенді НЕ
         * реалізована. Раніше тут стояло `return builtin_equal_p(...)` — тобто
         * СТРУКТУРНА рівність під виглядом числової, і програма отримувала
         * тихо неправильну відповідь. Контракт (`cml-operations.lisp`) увесь
         * час казав `(c . "unsupported")`, а `compiler.rs:538` правильно
         * розрізняє 00011100 (numeric) і 00100010 (structural). Розходився
         * лише C-бекенд.
         *
         * Тепер fail-closed: явна відмова замість хибного результату. */
        /* Числова рівність (`exact-q-equal`) не має доменної координати —
         * вона живе в `exact-q-binary-contract.lisp`, а не в драбині. Тому
         * окремої гілки немає: виклик потрапляє в `default` і відмовляє. */
        case (8 << 16) | 0b11110111: return builtin_equal_p(args, &NIL_V);
        default:
            runtime_error("Type", "unsupported callable identity");
            return &NIL_V;
    }
}

static Value *v_apply(Value *callable, Value *args) {
    if (callable->tag == TAG_CLOSURE) return callable->u.closure.fn(args, callable->u.closure.env);
    if (callable->tag == TAG_SID_CALLABLE) return apply_sid_callable(callable->u.sid_callable.width, callable->u.sid_callable.packed_bits, args);
    if (callable->tag == TAG_BUILTIN) return callable->u.builtin.fn(args, &NIL_V);
    // Issue cml#3 item 4: my-lisp authority classifies a non-callable
    // application under ErrorKind::Type (crates/my-lisp/src/eval/closures.rs),
    // not a dedicated NotCallable kind -- observable output must agree with
    // authority even though "not callable" is a distinct internal condition.
    runtime_error("Type", "attempted to call a non-callable value");
    return &NIL_V;
}

static Value *v_map_i32_buffer(Value *callable, Value *buffer) {
    require_tag(buffer, TAG_I32_BUFFER, "numeric-buffer-map");
    size_t len = buffer->u.i32_buffer.len;
    int32_t *out = checked_malloc(len * sizeof(int32_t));
    for (size_t i = 0; i < len; i++) {
        Value *mapped = v_apply(callable, mk_cons(mk_int(buffer->u.i32_buffer.data[i]), &NIL_V));
        require_tag(mapped, TAG_INT, "numeric-buffer-map");
        if (mapped->u.i < INT32_MIN || mapped->u.i > INT32_MAX) {
            runtime_error("NumericOverflow", "numeric-buffer-map");
        }
        out[i] = (int32_t)mapped->u.i;
    }
    Value *result = mk_i32_buffer(out, len);
    free(out);
    return result;
}

// Environment lookup: env is an alist chain, ((sym . val) . rest), same
// shape as compiler.rs's cml_lookup on fpga-lisp.
static Value *env_lookup(Value *env, const char *name) {
    while (env->tag == TAG_CONS) {
        Value *pair = env->u.cons.car;
        if (strcmp(pair->u.cons.car->u.sym, name) == 0) {
            return pair->u.cons.cdr;
        }
        env = env->u.cons.cdr;
    }
    runtime_error("UnknownSymbol", name);
    return &NIL_V;
}

static void bind_global(const char *name, Value *value) {
    global_env = mk_cons(mk_cons(mk_sym(name), value), global_env);
}

static void bootstrap_builtins(void) {
    bind_global("+", mk_builtin("+", builtin_add));
    bind_global("-", mk_builtin("-", builtin_subtract));
    bind_global("*", mk_builtin("*", builtin_mul));
    bind_global("/", mk_builtin("/", builtin_div));
    bind_global("CONS", mk_builtin("cons", builtin_cons));
    bind_global("CAR", mk_builtin("car", builtin_car));
    bind_global("CDR", mk_builtin("cdr", builtin_cdr));
    bind_global("EQ", mk_builtin("eq", builtin_eq));
    bind_global("ATOM", mk_builtin("atom", builtin_atom));
    bind_global("EQUAL?", mk_builtin("equal?", builtin_equal_p));
    bind_global("<", mk_builtin("<", builtin_exact_q_lt));
}

// Standard Lisp list printing (`(a b c)`, `(a b . c)` for a genuine
// dotted tail), not a raw nested-dotted-pair dump -- lets a compiled
// program's printed output be compared directly against my-lisp's own
// printer / tests/fixtures/conformance.lisp's `expected` field.
static void print_value(Value *v) {
    switch (v->tag) {
        case TAG_NIL: printf("()"); break;
        case TAG_INT: printf("%" PRId64, v->u.i); break;
        case TAG_RATIONAL:
            // Same shape as my-lisp's Value::Rational Display: `n` when the
            // reduced denominator is 1, else `n/d`. Keeps a compiled
            // program's output directly comparable against the oracle.
            if (v->u.rat.den == 1) printf("%" PRId64, v->u.rat.num);
            else printf("%" PRId64 "/%" PRId64, v->u.rat.num, v->u.rat.den);
            break;
        case TAG_SYM: printf("%s", v->u.sym); break;
        case TAG_STRING: printf("%s", v->u.str); break;
        case TAG_PREDICATE_BIT: printf("#<d1 %u>", (unsigned)v->u.predicate_bit); break;
        case TAG_DOMAIN_IDENTITY: {
            printf("#<domain D%u:", (unsigned)v->u.domain_identity.width);
            for (int bit = (int)v->u.domain_identity.width - 1; bit >= 0; --bit)
                putchar((v->u.domain_identity.packed_bits & (1u << bit)) ? '1' : '0');
            printf(">");
            break;
        }
        case TAG_CLOSURE: printf("<closure>"); break;
        case TAG_BUILTIN: printf("#<builtin %s>", v->u.builtin.name); break;
        case TAG_SID_CALLABLE: {
            const char *label = NULL;
            switch ((v->u.sid_callable.width << 16) | v->u.sid_callable.packed_bits) {
                case (3 << 16) | 0b010: label = "atom"; break;
                case (3 << 16) | 0b101: label = "eq"; break;
                case (3 << 16) | 0b111: label = "cons"; break;
                case (3 << 16) | 0b100: label = "car"; break;
                case (3 << 16) | 0b011: label = "cdr"; break;
                case (5 << 16) | 0b01010: label = "+"; break;
                case (5 << 16) | 0b01011: label = "-"; break;
                case (5 << 16) | 0b10110: label = "*"; break;
                case (8 << 16) | 0b11110110: label = "/"; break;
                case (5 << 16) | 0b11010: label = "<"; break;
                case 0b00011100: label = "="; break;
                case (8 << 16) | 0b11110111: label = "equal?"; break;
                default: break;
            }
            if (label != NULL) {
                printf("#<builtin %s>", label);
            } else {
                printf("#<identity D%u:", (unsigned)v->u.sid_callable.width);
                for (int bit = (int)v->u.sid_callable.width - 1; bit >= 0; --bit) {
                    putchar((v->u.sid_callable.packed_bits & (1u << bit)) ? '1' : '0');
                }
                printf(">");
            }
            break;
        }
        case TAG_I32_BUFFER:
            printf("#i32(");
            for (size_t i = 0; i < v->u.i32_buffer.len; i++) { if (i) printf(" "); printf("%" PRId32, v->u.i32_buffer.data[i]); }
            printf(")");
            break;
        case TAG_CONS: {
            printf("(");
            Value *cur = v;
            int first = 1;
            while (cur->tag == TAG_CONS) {
                if (!first) printf(" ");
                print_value(cur->u.cons.car);
                first = 0;
                cur = cur->u.cons.cdr;
            }
            if (cur->tag != TAG_NIL) {
                printf(" . ");
                print_value(cur);
            }
            printf(")");
            break;
        }
    }
}
"##;

impl CBackend {
    pub fn new() -> Self {
        CBackend {
            functions: Vec::new(),
            fn_counter: 0,
            conditional_mechanism: CConditionalMechanism::CompatibilityTruthiness,
            preserve_quoted_symbol_spelling: false,
        }
    }

    /// Select the backend-private current exact-D1 conditional mechanism.
    ///
    /// This method does not admit any language identity or choose SENS meaning.
    /// The verified compiler-role bridge (#605) is responsible for selecting
    /// this mechanism only after SENS returns the Conditional role.
    pub fn with_current_d1_conditional(mut self) -> Self {
        self.conditional_mechanism = CConditionalMechanism::CurrentExactD1;
        self
    }

    pub fn set_conditional_mechanism(&mut self, mechanism: CConditionalMechanism) {
        self.conditional_mechanism = mechanism;
    }

    pub const fn conditional_mechanism(&self) -> CConditionalMechanism {
        self.conditional_mechanism
    }

    fn next_fn_name(&mut self) -> String {
        self.fn_counter += 1;
        format!("cml_lambda_{}", self.fn_counter)
    }

    /// Compile a SENS nucleus with the C1 process driver.
    ///
    /// Top-level expressions run after all definitions and before the supplied
    /// driver body. Their values are discarded; semantic traversal remains in
    /// SENS.
    pub(crate) fn compile_program_with_c1_driver(
        &mut self,
        program: &[Ir],
        driver_body: &str,
    ) -> Result<String, CompileError> {
        // The historical C backend canonicalizes quoted symbols to uppercase.
        // Current SENS compiler evidence is case-sensitive data, so the C1
        // selfhost lane must preserve the exact quoted spelling emitted by
        // SENS. This flag is private backend mechanism policy; it does not
        // select any SENS role or identity.
        self.preserve_quoted_symbol_spelling = true;

        let mut main_body = String::new();
        let mut executable_forms_started = false;
        for ir in program {
            match ir {
                Ir::Def { name, .. } if !executable_forms_started => {
                    main_body.push_str(&self.compile_def_placeholder(name));
                }
                Ir::Def { .. } => {
                    return Err(CompileError::UnsupportedVariant(
                        "C1 driver requires definitions before top-level expressions",
                    ));
                }
                _ => executable_forms_started = true,
            }
        }
        for ir in program {
            if let Ir::Def { name, value } = ir {
                main_body.push_str(&self.compile_def_backpatch(name, value)?);
            }
        }
        for ir in program {
            if !matches!(ir, Ir::Def { .. }) {
                let expr = self.compile_expr(ir, "global_env")?;
                main_body.push_str(&format!("    (void)({expr});\n"));
            }
        }
        main_body.push_str(driver_body);

        Ok(format!(
            "{RUNTIME}\n{C1_DRIVER_RUNTIME}\n{}\n\nint main(void) {{\n    bootstrap_builtins();\n{}    return 0;\n}}\n",
            self.functions.join("\n"),
            main_body,
        ))
    }

    /// Compiles a whole program into a self-contained C source file. Every
    /// top-level `Ir::Def` becomes a global binding (self-recursive defs
    /// via the letrec-placeholder-plus-backpatch pattern, mirroring
    /// `compiler.rs`'s `compile_def`); the last non-`Def` top-level form's
    /// value is printed. Program shape assumed: zero or more `Def`s
    /// followed by exactly one expression -- the same shape every
    /// `evidence/`-worthy `cml` fixture in this repo already has.
    pub fn compile_program(&mut self, program: &[Ir]) -> Result<String, CompileError> {
        let mut main_body = String::new();
        // COMPILER-04 / COMPILER-12: two-pass top-level defs so mutual
        // recursion sees sibling placeholders before any closure captures
        // global_env (env list pointer at creation time).
        for ir in program {
            if let Ir::Def { name, .. } = ir {
                main_body.push_str(&self.compile_def_placeholder(name));
            }
        }
        for ir in program {
            if let Ir::Def { name, value } = ir {
                main_body.push_str(&self.compile_def_backpatch(name, value)?);
            }
        }
        // my-lisp empty-program semantics (TASK-001)
        let mut printed_result = false;
        for ir in program {
            match ir {
                Ir::Def { .. } => {}
                other => {
                    let expr = self.compile_expr(other, "global_env")?;
                    main_body.push_str(&format!(
                        "    {{ Value *result = {expr}; print_value(result); printf(\"\\n\"); }}\n"
                    ));
                    printed_result = true;
                }
            }
        }
        if !printed_result {
            main_body.push_str("    { print_value(&NIL_V); printf(\"\\n\"); }\n");
        }

        Ok(format!(
            "{RUNTIME}\n{}\n\nint main(void) {{\n    bootstrap_builtins();\n{}    return 0;\n}}\n",
            self.functions.join("\n"),
            main_body,
        ))
    }

    /// Install `(name . nil)` on `global_env` before any value is compiled.
    fn compile_def_placeholder(&self, name: &str) -> String {
        let ident = c_ident(name);
        format!(
            "    Value *ph_{ident} = mk_cons(mk_sym(\"{name}\"), &NIL_V);\n    global_env = mk_cons(ph_{ident}, global_env);\n"
        )
    }

    /// Compile `value` and SETCDR the placeholder.
    fn compile_def_backpatch(&mut self, name: &str, value: &Ir) -> Result<String, CompileError> {
        let ident = c_ident(name);
        let value_expr = self.compile_expr(value, "global_env")?;
        Ok(format!("    ph_{ident}->u.cons.cdr = {value_expr};\n"))
    }

    fn compile_def(&mut self, name: &str, value: &Ir) -> Result<String, CompileError> {
        let mut out = self.compile_def_placeholder(name);
        out.push_str(&self.compile_def_backpatch(name, value)?);
        Ok(out)
    }

    fn compile_expr(&mut self, ir: &Ir, env: &str) -> Result<String, CompileError> {
        match ir {
            Ir::Sid(sid) => Ok(format!(
                "mk_sid_callable({})",
                callable_identity_literal(*sid)?
            )),
            Ir::Int(n) => Ok(format!("mk_int({})", c_i64_literal(*n))),
            Ir::Float(_) => Err(CompileError::UnsupportedVariant("Float")),
            Ir::Rational(num, den) => c_rational_expr(*num, *den),
            Ir::String(s) => {
                let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
                Ok(format!("mk_string(\"{escaped}\")"))
            }
            Ir::Buffer(BufferLiteral::I32(values)) => {
                let data = values
                    .iter()
                    .map(i32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                Ok(format!(
                    "mk_i32_buffer((int32_t[]){{{data}}}, {})",
                    values.len()
                ))
            }
            Ir::Buffer(BufferLiteral::F32(_)) => Err(CompileError::UnsupportedTypedBuffer),
            Ir::Nil => Ok("(&NIL_V)".to_string()),
            Ir::True => Ok("(&TRUE_V)".to_string()),
            Ir::PredicateBit(value) => Ok(format!("mk_predicate_bit({})", u8::from(*value))),
            Ir::Var(name) => Ok(format!("env_lookup({env}, \"{name}\")")),
            Ir::Builtin(_) => Err(CompileError::UnsupportedVariant("Builtin")),
            Ir::Quote(q) => self.compile_quoted(q),
            Ir::Lambda { params, body } => self.compile_lambda(params, body, env),
            Ir::App { func, args } => self.compile_app(func, args, env),
            Ir::Cond { branches } => self.compile_cond(branches, env),
            Ir::CondMatch { branches } => self.compile_cond_match(branches, env),
            Ir::Let { bindings, body } => {
                let params = Params::Fixed(bindings.iter().map(|(n, _)| n.clone()).collect());
                let args: Vec<Ir> = bindings.iter().map(|(_, v)| v.clone()).collect();
                let lambda = Ir::Lambda {
                    params,
                    body: Box::new((**body).clone()),
                };
                self.compile_app(&lambda, &args, env)
            }
            Ir::Def { .. } => Err(CompileError::NestedDef),
            Ir::MachinePrim { .. } => Err(CompileError::UnsupportedVariant("MachinePrim")),
            Ir::TailSelfCall { .. } => Err(CompileError::UnsupportedVariant("TailSelfCall")),
            Ir::Prim { op, args } => self.compile_compiler_prim(op, args, env),
        }
    }

    fn compile_compiler_prim(
        &mut self,
        op: &PrimOp,
        args: &[Ir],
        env: &str,
    ) -> Result<String, CompileError> {
        match op {
            PrimOp::CompilerMechanism(mechanism) => match mechanism {
                RichCompilerMechanismRef::AtomPredicateD1 => {
                    if args.len() != 1 {
                        return Err(CompileError::UnsupportedVariant("current ATOM arity"));
                    }
                    let value = self.compile_expr(&args[0], env)?;
                    Ok(format!("v_atom_predicate({value})"))
                }
                RichCompilerMechanismRef::SelectorTail => {
                    if args.len() != 1 {
                        return Err(CompileError::UnsupportedVariant("current CDR arity"));
                    }
                    let value = self.compile_expr(&args[0], env)?;
                    Ok(format!(
                        "({{ Value *_v = {value}; require_tag(_v, TAG_CONS, \"cdr\"); v_cdr(_v); }})"
                    ))
                }
                RichCompilerMechanismRef::SelectorHead => {
                    if args.len() != 1 {
                        return Err(CompileError::UnsupportedVariant("current CAR arity"));
                    }
                    let value = self.compile_expr(&args[0], env)?;
                    Ok(format!(
                        "({{ Value *_v = {value}; require_tag(_v, TAG_CONS, \"car\"); v_car(_v); }})"
                    ))
                }
                RichCompilerMechanismRef::AtomEqualityD1 => {
                    if args.len() != 2 {
                        return Err(CompileError::UnsupportedVariant("current EQ arity"));
                    }
                    let left = self.compile_expr(&args[0], env)?;
                    let right = self.compile_expr(&args[1], env)?;
                    Ok(format!("v_eq_predicate({left}, {right})"))
                }
                RichCompilerMechanismRef::PairConstruct => {
                    if args.len() != 2 {
                        return Err(CompileError::UnsupportedVariant("current CONS arity"));
                    }
                    let head = self.compile_expr(&args[0], env)?;
                    let tail = self.compile_expr(&args[1], env)?;
                    Ok(format!("mk_cons({head}, {tail})"))
                }
                RichCompilerMechanismRef::Quote
                | RichCompilerMechanismRef::ConditionalD1
                | RichCompilerMechanismRef::Lambda
                | RichCompilerMechanismRef::Define => Err(CompileError::UnsupportedVariant(
                    "non-call compiler mechanism",
                )),
            },
            PrimOp::CompilerConditionalExactD1(mechanism) => {
                if *mechanism != RichCompilerMechanismRef::ConditionalD1 {
                    return Err(CompileError::UnsupportedVariant(
                        "compiler conditional mechanism",
                    ));
                }
                if args.len() % 2 != 0 {
                    return Err(CompileError::UnsupportedVariant(
                        "current COND branch arity",
                    ));
                }

                let mut out = String::from("({ Value *_c;");
                for (index, pair) in args.chunks_exact(2).enumerate() {
                    let test_expr = self.compile_expr(&pair[0], env)?;
                    let body_expr = self.compile_expr(&pair[1], env)?;
                    let keyword = if index == 0 { " if " } else { " else if " };
                    out.push_str(&format!(
                        "{keyword}(require_predicate_bit({test_expr}, \"current-cond\")) {{ _c = {body_expr}; }}"
                    ));
                }
                out.push_str(" else { _c = &NIL_V; } _c; })");
                Ok(out)
            }
            _ => Err(CompileError::UnsupportedVariant("Prim")),
        }
    }

    fn compile_quoted(&mut self, q: &Quoted) -> Result<String, CompileError> {
        match q {
            Quoted::Int(n) => Ok(format!("mk_int({})", c_i64_literal(*n))),
            Quoted::Float(_) => Err(CompileError::UnsupportedVariant("Quoted::Float")),
            Quoted::Rational(num, den) => c_rational_expr(*num, *den),
            // Compatibility compilation keeps the historical uppercase
            // spelling; the C1 selfhost driver preserves exact SENS data.
            Quoted::Sym {
                uppercased,
                original,
            } => {
                let spelling = if self.preserve_quoted_symbol_spelling {
                    original
                } else {
                    uppercased
                };
                Ok(format!("mk_sym(\"{spelling}\")"))
            }
            Quoted::Str(s) => Ok(format!("mk_sym(\"{s}\")")),
            Quoted::Nil => Ok("(&NIL_V)".to_string()),
            Quoted::List(items) => {
                let mut acc = "(&NIL_V)".to_string();
                for item in items.iter().rev() {
                    let item_expr = self.compile_quoted(item)?;
                    acc = format!("mk_cons({item_expr}, {acc})");
                }
                Ok(acc)
            }
            Quoted::DottedList(items, tail) => {
                let mut acc = self.compile_quoted(tail)?;
                for item in items.iter().rev() {
                    let item_expr = self.compile_quoted(item)?;
                    acc = format!("mk_cons({item_expr}, {acc})");
                }
                Ok(acc)
            }
        }
    }

    /// A lambda becomes its own top-level C function (`fn_ptr(args, env)`,
    /// `args` a cons-list of the actual arguments) plus a closure value
    /// pairing that function pointer with the *current* env -- captured
    /// at the point the closure is created, same as `compiler.rs`'s
    /// `CONS closure_reg label env_reg`.
    fn compile_lambda(
        &mut self,
        params: &Params,
        body: &Ir,
        env: &str,
    ) -> Result<String, CompileError> {
        let fn_name = self.next_fn_name();

        let mut fn_body = String::new();
        fn_body.push_str("    Value *args_cursor = args;\n");
        match params {
            Params::Fixed(names) => {
                fn_body.push_str(&format!(
                    "    require_arity(args, {}, \"lambda\");\n",
                    names.len()
                ));
                for name in names {
                    fn_body.push_str(&format!(
                        "    env = mk_cons(mk_cons(mk_sym(\"{name}\"), v_car(args_cursor)), env);\n    args_cursor = v_cdr(args_cursor);\n"
                    ));
                }
            }
            Params::Variadic { fixed, rest } => {
                fn_body.push_str(&format!(
                    "    require_min_arity(args, {}, \"lambda\");\n",
                    fixed.len()
                ));
                for name in fixed {
                    fn_body.push_str(&format!(
                        "    env = mk_cons(mk_cons(mk_sym(\"{name}\"), v_car(args_cursor)), env);\n    args_cursor = v_cdr(args_cursor);\n"
                    ));
                }
                fn_body.push_str(&format!(
                    "    env = mk_cons(mk_cons(mk_sym(\"{rest}\"), args_cursor), env);\n"
                ));
            }
            Params::AllRest(rest) => {
                fn_body.push_str(&format!(
                    "    env = mk_cons(mk_cons(mk_sym(\"{rest}\"), args), env);\n"
                ));
            }
        }
        let body_expr = self.compile_expr(body, "env")?;
        fn_body.push_str(&format!("    return {body_expr};\n"));

        self.functions.push(format!(
            "static Value *{fn_name}(Value *args, Value *env) {{\n{fn_body}}}\n"
        ));

        Ok(format!("mk_closure({fn_name}, {env})"))
    }

    fn compile_app(&mut self, func: &Ir, args: &[Ir], env: &str) -> Result<String, CompileError> {
        if let Ir::Sid(sid) = func {
            return self.compile_sid8_call(*sid, args, env);
        }

        if let Ir::Var(name) = func {
            if name == "NUMERIC-BUFFER-MAP" && args.len() == 2 {
                let function = self.compile_expr(&args[0], env)?;
                let buffer = self.compile_expr(&args[1], env)?;
                return Ok(format!("v_map_i32_buffer({function}, {buffer})"));
            }
        }
        let func_expr = self.compile_expr(func, env)?;
        let mut args_list = "(&NIL_V)".to_string();
        for arg in args.iter().rev() {
            let arg_expr = self.compile_expr(arg, env)?;
            args_list = format!("mk_cons({arg_expr}, {args_list})");
        }
        Ok(format!(
            "({{ Value *_f = {func_expr}; v_apply(_f, ({args_list})); }})"
        ))
    }

    fn compile_sid8_runtime_apply(
        &mut self,
        sid: sens::DomainIdentity,
        args: &[Ir],
        env: &str,
    ) -> Result<String, CompileError> {
        let mut args_list = "(&NIL_V)".to_string();
        for arg in args.iter().rev() {
            let arg_expr = self.compile_expr(arg, env)?;
            args_list = format!("mk_cons({arg_expr}, {args_list})");
        }
        Ok(format!(
            "v_apply(mk_sid_callable({}), ({args_list}))",
            callable_identity_literal(sid)?
        ))
    }

    fn compile_sid8_call(
        &mut self,
        sid: sens::DomainIdentity,
        args: &[Ir],
        env: &str,
    ) -> Result<String, CompileError> {
        if args.is_empty()
            && sid
                == sens::DomainIdentity::D4(sens::CoreD4::from_word(
                    sens::Bit4::new(0b1110).unwrap(),
                ))
        {
            return Ok("&NIL_V".to_string());
        }

        let require_arity = |expected: usize| {
            if args.len() == expected {
                Ok(())
            } else {
                Err(CompileError::UnsupportedVariant("SID8 call arity mismatch"))
            }
        };

        // Runtime-backed semantic callables use one exact path for direct,
        // first-class and higher-order application. The callable identity is
        // the DomainIdentity payload; arity/type rules live in the existing runtime
        // mechanism selected only after that SID dispatch.
        if sid == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap()))
            || sid
                == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b101).unwrap()))
            || sid
                == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b111).unwrap()))
            || sid
                == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b100).unwrap()))
            || sid
                == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b011).unwrap()))
            || sid
                == sens::DomainIdentity::D5(sens::CoreD5::from_word(
                    sens::Bit5::new(0b01010).unwrap(),
                ))
            || sid
                == sens::DomainIdentity::D5(sens::CoreD5::from_word(
                    sens::Bit5::new(0b01011).unwrap(),
                ))
            || sid
                == sens::DomainIdentity::D5(sens::CoreD5::from_word(
                    sens::Bit5::new(0b10110).unwrap(),
                ))
            || sid
                == sens::DomainIdentity::D8(sens::CoreD8::from_word(
                    sens::Bit8::new(0b11110110).unwrap(),
                ))
            || sid
                == sens::DomainIdentity::D5(sens::CoreD5::from_word(
                    sens::Bit5::new(0b11010).unwrap(),
                ))
            || sid
                == sens::DomainIdentity::D8(sens::CoreD8::from_word(
                    sens::Bit8::new(0b11110111).unwrap(),
                ))
        {
            return self.compile_sid8_runtime_apply(sid, args, env);
        }

        if sid
            == sens::DomainIdentity::D9(sens::CoreD9::from_word(
                sens::Bit9::new(0b110011111).unwrap(),
            ))
        {
            require_arity(2)?;
            let function = self.compile_expr(&args[0], env)?;
            let buffer = self.compile_expr(&args[1], env)?;
            return Ok(format!("v_map_i32_buffer({function}, {buffer})"));
        }

        if sid
            == sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b10111).unwrap()))
        {
            return Err(CompileError::UnsupportedVariant("quotient in C backend"));
        }

        if sid
            == sens::DomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b110100).unwrap()))
        {
            require_arity(2)?;
            let a = self.compile_expr(&args[0], env)?;
            let b = self.compile_expr(&args[1], env)?;
            return Ok(format!(
                "(v_exact_q_lt({a}, {b}) == &TRUE_V || v_equal_p({a}, {b}) ? &TRUE_V : &NIL_V)"
            ));
        }

        if sid
            == sens::DomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b110110).unwrap()))
        {
            require_arity(2)?;
            let a = self.compile_expr(&args[0], env)?;
            let b = self.compile_expr(&args[1], env)?;
            return Ok(format!(
                "(v_exact_q_lt({b}, {a}) == &TRUE_V || v_equal_p({a}, {b}) ? &TRUE_V : &NIL_V)"
            ));
        }

        if sid
            == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1110).unwrap()))
        {
            // Variadic list: build a chain of mk_cons ending in &NIL_V.
            let mut list = "&NIL_V".to_string();
            for arg in args.iter().rev() {
                let arg_expr = self.compile_expr(arg, env)?;
                list = format!("mk_cons({arg_expr}, {list})");
            }
            return Ok(list);
        }

        if sid
            == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1000).unwrap()))
        {
            require_arity(1)?;
            let x = self.compile_expr(&args[0], env)?;
            return Ok(format!("v_car(v_car({x}))"));
        }

        if sid
            == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1001).unwrap()))
        {
            require_arity(1)?;
            let x = self.compile_expr(&args[0], env)?;
            return Ok(format!("v_car(v_cdr({x}))"));
        }

        if sid
            == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0111).unwrap()))
        {
            require_arity(1)?;
            let x = self.compile_expr(&args[0], env)?;
            return Ok(format!("v_cdr(v_cdr({x}))"));
        }

        if sid
            == sens::DomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b100111).unwrap()))
        {
            require_arity(1)?;
            let x = self.compile_expr(&args[0], env)?;
            return Ok(format!("v_car(v_cdr(v_cdr(v_cdr({x}))))"));
        }

        Err(CompileError::UnsupportedVariant("unimplemented SID8 call"))
    }

    fn compile_cond(&mut self, branches: &[(Ir, Ir)], env: &str) -> Result<String, CompileError> {
        let mut out = String::from("({ Value *_c;");
        let mut first = true;
        for (test, body) in branches {
            let test_expr = self.compile_expr(test, env)?;
            let body_expr = self.compile_expr(body, env)?;
            let predicate = match self.conditional_mechanism {
                CConditionalMechanism::CompatibilityTruthiness => {
                    format!("compatibility_cond_selects({test_expr})")
                }
                CConditionalMechanism::CurrentExactD1 => {
                    format!("require_predicate_bit({test_expr}, \"current-cond\")")
                }
            };
            if first {
                out.push_str(&format!(" if ({predicate}) {{ _c = {body_expr}; }}"));
                first = false;
            } else {
                out.push_str(&format!(" else if ({predicate}) {{ _c = {body_expr}; }}"));
            }
        }
        out.push_str(" else { _c = &NIL_V; } _c; })");
        Ok(out)
    }

    fn compile_cond_match(
        &mut self,
        branches: &[(Ir, Quoted, Ir)],
        env: &str,
    ) -> Result<String, CompileError> {
        let mut out = String::from("({ Value *_c;");
        let mut first = true;
        for (query, expected, body) in branches {
            let query_expr = self.compile_expr(query, env)?;
            let expected_expr = self.compile_quoted(expected)?;
            let body_expr = self.compile_expr(body, env)?;
            if first {
                out.push_str(&format!(
                    " if (v_equal_p({query_expr}, {expected_expr})) {{ _c = {body_expr}; }}"
                ));
                first = false;
            } else {
                out.push_str(&format!(
                    " else if (v_equal_p({query_expr}, {expected_expr})) {{ _c = {body_expr}; }}"
                ));
            }
        }
        out.push_str(" else { _c = &NIL_V; } _c; })");
        Ok(out)
    }
}

#[cfg(test)]
mod callable_identity_tests {
    use super::{c_ident, callable_identity_literal};
    use crate::c_backend::CBackend;
    use crate::c_backend::CompileError;
    use crate::ir::Ir;

    #[test]
    fn callable_literals_require_core_domain_identity() {
        let callable =
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap()));
        assert_eq!(callable_identity_literal(callable).unwrap(), "3, 0b10");

        let predicate =
            sens::DomainIdentity::D1(sens::PredicateBit::from_word(sens::Bit1::new(1).unwrap()));
        assert!(matches!(
            callable_identity_literal(predicate),
            Err(CompileError::UnsupportedVariant(
                "non-core domain identity is not a callable value"
            ))
        ));
    }

    #[test]
    fn c_ident_distinguishes_unicode_source_names() {
        let compiler_node = c_ident("ВУЗОЛ-ПРОГРАМИ-КОМПІЛЯТОРА");
        let artifact_field = c_ident("ПОЛЕ-АРТЕФАКТУ-КОМПІЛЯТОРА");

        assert_ne!(compiler_node, artifact_field);
        assert!(compiler_node.starts_with('c'));
        assert!(compiler_node.is_ascii());
        assert!(artifact_field.is_ascii());
    }

    #[test]
    fn c1_driver_executes_top_level_expressions_before_driver_body() {
        let mut backend = CBackend::new();
        let source = backend
            .compile_program_with_c1_driver(&[Ir::Int(7)], "    c1_driver_marker();\n")
            .unwrap();
        let main = source.split("int main(void) {").nth(1).unwrap();
        let expression = main
            .find("(void)(mk_int(INT64_C(7)));")
            .expect("top-level expression is emitted for execution");
        let driver = main.find("c1_driver_marker();").unwrap();

        assert!(expression < driver);
    }

    #[test]
    fn c1_driver_rejects_definitions_after_top_level_expressions() {
        let mut backend = CBackend::new();
        let program = [
            Ir::Int(7),
            Ir::Def {
                name: "LATE".into(),
                value: Box::new(Ir::Int(8)),
            },
        ];

        assert!(matches!(
            backend.compile_program_with_c1_driver(&program, ""),
            Err(CompileError::UnsupportedVariant(
                "C1 driver requires definitions before top-level expressions"
            ))
        ));
    }
}
