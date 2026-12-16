//! cml#14: generate the Canon surface tables, operations table, and
//! machine-readable metadata from the real, vendored my-lisp
//! `lib/surface/semantic-registry.wsm` instead of hand-transcribed duplicates.
//!
//! Build-time generator validates:
//! - All admitted Canon operations exist in semantic-registry.wsm.
//! - Non-empty surface coverage for every admitted operation.
//! - No surface collisions between distinct operations (fail-closed).
//! - Generates `canon_spellings.rs` for `src/canon.rs`.
//! - Generates `contracts/cml-operations.my` machine-readable table.

use std::collections::{BTreeSet, HashMap};
use std::env;
use std::fs;
use std::path::PathBuf;

#[allow(dead_code)]
const RETIRED_SEMANTIC_IDS: &[&str] = &["1153"];

/// Current SENS names whose admitted exact surfaces feed Canon reservation.
const TARGET_SURFACES: &[&str] = &["quote", "atom?", "eq?", "cons", "car", "cdr", "cond"];

/// Canonical current SENS surface and target builtin display name.
const BUILTIN_PROJECTIONS: &[(&str, &str)] = &[
    ("atom?", "ATOM"),
    ("eq?", "EQ"),
    ("cons", "CONS"),
    ("car", "CAR"),
    ("cdr", "CDR"),
    ("plus", "+"),
    ("difference", "-"),
    ("times", "*"),
    ("divide", "/"),
    ("quotient", "QUOTIENT"),
    ("lessp?", "<"),
    ("greaterp?", ">"),
    ("equal?", "EQUAL?"),
    ("numeric-buffer-map", "NUMERIC-BUFFER-MAP"),
];

/// Special forms are resolved through current SENS surfaces.
/// DEFMACRO is reserved solely so it can be rejected; it has no identity.
const DISPATCH_FORMS: &[(&str, &[&str])] = &[
    ("QUOTE", &["quote"]),
    ("COND", &["cond"]),
    ("LAMBDA", &["lambda"]),
    ("DEFINE", &["define"]),
    ("DEFMACRO", &[]),
];

struct OperationSpec {
    canonical_name: &'static str,
    formal_action: &'static str,
    cml_ir_projection: &'static str,
    backend_projections: &'static [(&'static str, &'static str)],
    status: &'static str,
    authority_owner: &'static str,
    provenance_witness: &'static str,
}

const OPERATIONS: &[OperationSpec] = &[
    OperationSpec {
        canonical_name: "quote",
        formal_action: "syntax:quote",
        cml_ir_projection: "Ir::Quote",
        backend_projections: &[
            ("fpga-lisp", "LOADSYM/QUOTE"),
            ("c", "mk_int/mk_sym/mk_cons"),
            ("x86_freestanding", "literal_encoding"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/canon_dispatch_test.rs",
    },
    OperationSpec {
        canonical_name: "atom?",
        formal_action: "primitive:atom",
        cml_ir_projection: "Ir::App(Sid(00000010))",
        backend_projections: &[
            ("fpga-lisp", "OP_ATOM"),
            ("c", "builtin_atom"),
            ("x86_freestanding", "unsupported-legacy-flat-identity"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/registry_driven_canon_callables_test.rs",
    },
    OperationSpec {
        canonical_name: "eq?",
        formal_action: "primitive:eq",
        cml_ir_projection: "Ir::App(Sid(00000011))",
        backend_projections: &[
            ("fpga-lisp", "OP_EQ"),
            ("c", "builtin_eq"),
            ("x86_freestanding", "unsupported-legacy-flat-identity"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/registry_driven_canon_callables_test.rs",
    },
    OperationSpec {
        canonical_name: "cons",
        formal_action: "primitive:cons",
        cml_ir_projection: "Ir::App(Sid(00000100))",
        backend_projections: &[
            ("fpga-lisp", "OP_CONS"),
            ("c", "mk_cons"),
            ("x86_freestanding", "unsupported-legacy-flat-identity"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/registry_driven_canon_callables_test.rs",
    },
    OperationSpec {
        canonical_name: "car",
        formal_action: "primitive:car",
        cml_ir_projection: "Ir::App(Sid(00000101))",
        backend_projections: &[
            ("fpga-lisp", "OP_CAR"),
            ("c", "v_car"),
            ("x86_freestanding", "unsupported-legacy-flat-identity"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/registry_driven_canon_callables_test.rs",
    },
    OperationSpec {
        canonical_name: "cdr",
        formal_action: "primitive:cdr",
        cml_ir_projection: "Ir::App(Sid(00000110))",
        backend_projections: &[
            ("fpga-lisp", "OP_CDR"),
            ("c", "v_cdr"),
            ("x86_freestanding", "unsupported-legacy-flat-identity"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/registry_driven_canon_callables_test.rs",
    },
    OperationSpec {
        canonical_name: "cond",
        formal_action: "syntax:cond",
        cml_ir_projection: "Ir::Cond",
        backend_projections: &[
            ("fpga-lisp", "CJMP/JMP"),
            ("c", "if-else-chain"),
            ("x86_freestanding", "unsupported-legacy-truthiness-cond"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/canon_dispatch_test.rs",
    },
    OperationSpec {
        canonical_name: "lambda",
        formal_action: "syntax:lambda",
        cml_ir_projection: "Ir::Lambda",
        backend_projections: &[
            ("fpga-lisp", "closure/alist-env"),
            ("c", "env_tuple_closure"),
            ("x86_freestanding", "closure_alloc/direct_call"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/canon_dispatch_test.rs",
    },
    OperationSpec {
        canonical_name: "define",
        formal_action: "syntax:define",
        cml_ir_projection: "Ir::Def",
        backend_projections: &[
            ("fpga-lisp", "top-level-binding"),
            ("c", "top_level_def"),
            ("x86_freestanding", "top_level_symbol"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/canon_dispatch_test.rs",
    },
    OperationSpec {
        canonical_name: "def",
        formal_action: "compatibility:def",
        cml_ir_projection: "Ir::Def",
        backend_projections: &[
            ("fpga-lisp", "top-level-binding"),
            ("c", "top_level_def"),
            ("x86_freestanding", "top_level_symbol"),
        ],
        status: "compatibility",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/canon_dispatch_test.rs",
    },
    OperationSpec {
        canonical_name: "defmacro",
        formal_action: "syntax:defmacro",
        cml_ir_projection: "macro_expansion",
        backend_projections: &[
            ("fpga-lisp", "frontend_macro_expand"),
            ("c", "frontend_macro_expand"),
            ("x86_freestanding", "frontend_macro_expand"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/macro_pipeline_test.rs",
    },
    OperationSpec {
        canonical_name: "plus",
        formal_action: "primitive:add",
        cml_ir_projection: "Ir::App(Sid(00001100))",
        backend_projections: &[
            ("fpga-lisp", "OP_ADD"),
            ("c", "builtin_add"),
            ("x86_freestanding", "unsupported-legacy-flat-identity"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/registry_driven_canon_callables_test.rs",
    },
    OperationSpec {
        canonical_name: "difference",
        formal_action: "primitive:sub",
        cml_ir_projection: "Ir::App(Sid(00001101))",
        backend_projections: &[
            ("fpga-lisp", "OP_SUB"),
            ("c", "builtin_subtract"),
            ("x86_freestanding", "unsupported-legacy-flat-identity"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/registry_driven_canon_callables_test.rs",
    },
    OperationSpec {
        canonical_name: "times",
        formal_action: "primitive:exact-q-mul",
        cml_ir_projection: "Ir::App(Sid(00001110))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "builtin_mul"),
            ("x86_freestanding", "unsupported"),
        ],
        status: "partial",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/exact_q_mul_admission_test.rs",
    },
    OperationSpec {
        canonical_name: "mod",
        formal_action: "primitive:exact-q-mod",
        cml_ir_projection: "Ir::App(Sid(00010011))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "unsupported"),
            ("x86_freestanding", "unsupported"),
        ],
        status: "partial",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/exact_q_mod_admission_test.rs",
    },
    OperationSpec {
        canonical_name: "divide",
        formal_action: "primitive:exact-q-div",
        cml_ir_projection: "Ir::App(Sid(00001111))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "builtin_div"),
            ("x86_freestanding", "unsupported"),
        ],
        status: "partial",
        authority_owner: "sens:exact-q-binary cml:compiler-middle-end",
        provenance_witness: "sens/contracts/exact-q-binary-contract.lisp tests/exact_q_div_admission_test.rs",
    },
    OperationSpec {
        canonical_name: "quotient",
        formal_action: "primitive:exact-q-quotient",
        cml_ir_projection: "Ir::App(Sid(00010100))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "unsupported"),
            ("x86_freestanding", "unsupported"),
        ],
        status: "partial",
        authority_owner: "sens:exact-q-binary cml:compiler-middle-end",
        provenance_witness: "sens/contracts/exact-q-binary-contract.lisp tests/exact_q_quotient_admission_test.rs",
    },
    OperationSpec {
        canonical_name: "lessp?",
        formal_action: "primitive:exact-q-less-than",
        cml_ir_projection: "Ir::App(Sid(00011010))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "v_exact_q_lt/builtin_exact_q_lt"),
            ("x86_freestanding", "unsupported"),
        ],
        status: "partial",
        authority_owner: "sens:exact-q-binary cml:compiler-middle-end",
        provenance_witness: "sens/contracts/exact-q-binary-contract.lisp tests/exact_q_compare_lowering_test.rs tests/exact_q_lt_encoder_consumer_test.rs",
    },
    OperationSpec {
        canonical_name: "greaterp?",
        formal_action: "primitive:exact-q-greater-than",
        cml_ir_projection: "Ir::App(Sid(00011011))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "unsupported"),
            ("x86_freestanding", "unsupported"),
        ],
        status: "partial",
        authority_owner: "sens:exact-q-binary cml:compiler-middle-end",
        provenance_witness: "sens/contracts/exact-q-binary-contract.lisp tests/exact_q_compare_lowering_test.rs",
    },
    OperationSpec {
        canonical_name: "equalp?",
        formal_action: "primitive:exact-q-equal",
        cml_ir_projection: "Ir::App(Sid(00011100))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "unsupported"),
            ("x86_freestanding", "unsupported"),
        ],
        status: "partial",
        authority_owner: "sens:exact-q-binary cml:compiler-middle-end",
        provenance_witness: "sens/contracts/exact-q-binary-contract.lisp tests/exact_q_compare_lowering_test.rs",
    },
    OperationSpec {
        canonical_name: "not-greaterp?",
        formal_action: "primitive:exact-q-less-equal",
        cml_ir_projection: "Ir::App(Sid(00011101))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "v_exact_q_lt/v_equal_p"),
            ("x86_freestanding", "unsupported-legacy-flat-identity"),
        ],
        status: "partial",
        authority_owner: "sens:exact-q-binary cml:compiler-middle-end",
        provenance_witness: "sens/contracts/exact-q-binary-contract.lisp tests/exact_q_compare_lowering_test.rs",
    },
    OperationSpec {
        canonical_name: "not-lessp?",
        formal_action: "primitive:exact-q-greater-equal",
        cml_ir_projection: "Ir::App(Sid(00011110))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "v_exact_q_lt/v_equal_p"),
            ("x86_freestanding", "unsupported-legacy-flat-identity"),
        ],
        status: "partial",
        authority_owner: "sens:exact-q-binary cml:compiler-middle-end",
        provenance_witness: "sens/contracts/exact-q-binary-contract.lisp tests/exact_q_compare_lowering_test.rs",
    },
    OperationSpec {
        canonical_name: "equal?",
        formal_action: "primitive:equalp",
        cml_ir_projection: "Ir::App(Sid(00100010))",
        backend_projections: &[
            ("fpga-lisp", "cml_equal"),
            ("c", "builtin_equal_p"),
            ("x86_freestanding", "unsupported"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/registry_driven_canon_callables_test.rs",
    },
    OperationSpec {
        canonical_name: "numeric-buffer-map",
        formal_action: "library:numeric-buffer-map",
        cml_ir_projection: "Ir::App(Sid(01011001))",
        backend_projections: &[
            ("fpga-lisp", "unsupported"),
            ("c", "v_map_i32_buffer"),
            ("x86_freestanding", "unsupported"),
        ],
        status: "supported",
        authority_owner: "sens:language-core cml:compiler-middle-end",
        provenance_witness: "lib/surface/semantic-registry.lisp tests/c_backend_test.rs",
    },
];

#[derive(Debug, Clone)]
enum Sexp {
    Atom(String),
    List(Vec<Sexp>),
}

fn parse_all(source: &str) -> Vec<Sexp> {
    let mut tokens = tokenize(source);
    let mut forms = Vec::new();
    while !tokens.is_empty() {
        forms.push(parse_one(&mut tokens));
    }
    forms
}

/// Токенізатор, який знає про рядки.
///
/// Стара версія різала `;` усередині лапок і трактувала `(`/`)` усередині
/// лапок як структуру. На плоскому реєстрі 11.8 це було непомітно: жоден
/// рядок не містить `;`, `(` чи `)` у лапках — перевірено, вихід ідентичний
/// на всіх 6502 токенах.
///
/// Але на `lib/domains/*.lisp` (Contract 12.0) це дає:
///   d4:19  (sym ":;")           -> обрізано, +1 незакрита дужка
///   d7:59  (ук ";")             -> ламає дерево
///   d8:253 (en "any(not p)?")   -> ТИХА КОРУПЦІЯ: 4 токени замість одного
///
/// Рядковий літерал збирається в один токен РАЗОМ із лапками — точно як
/// робила стара версія, тож поведінка сьогодні не змінюється.
fn tokenize(source: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
                let mut literal = String::from("\"");
                while let Some(c) = chars.next() {
                    if c == '\\' {
                        literal.push(c);
                        if let Some(next) = chars.next() {
                            literal.push(next);
                        }
                    } else {
                        literal.push(c);
                        if c == '"' {
                            break;
                        }
                    }
                }
                tokens.push(literal);
            }
            ';' => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '(' | ')' => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
                tokens.push(ch.to_string());
            }
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens.reverse();
    tokens
}

fn parse_one(tokens: &mut Vec<String>) -> Sexp {
    let token = tokens
        .pop()
        .expect("unexpected end of semantic-registry.wsm while reading a form");
    if token == "(" {
        let mut items = Vec::new();
        loop {
            match tokens.last().map(String::as_str) {
                Some(")") => {
                    tokens.pop();
                    break;
                }
                None => panic!("unclosed '(' in semantic-registry.wsm"),
                _ => items.push(parse_one(tokens)),
            }
        }
        Sexp::List(items)
    } else if token == ")" {
        panic!("unexpected ')' in semantic-registry.wsm");
    } else {
        Sexp::Atom(token)
    }
}

fn atom(sexp: &Sexp) -> &str {
    match sexp {
        Sexp::Atom(s) => s,
        Sexp::List(_) => panic!("expected an atom, found a list in semantic-registry.wsm"),
    }
}

fn list(sexp: &Sexp) -> &[Sexp] {
    match sexp {
        Sexp::List(items) => items,
        Sexp::Atom(_) => panic!("expected a list, found an atom in semantic-registry.wsm"),
    }
}

/// Opaque semantic ID: an 8-bit binary token rendered as eight ASCII digits.
/// Ключ доменної таблиці: двійкове слово завдовжки 1..=11.
///
/// Було `len == 8` — це працює лише для D8. У Contract 12.0 ключі змінної
/// ширини: `d1.lisp` дає 1 біт, `d11.lisp` — 11. На поточному реєстрі всі
/// ключі рівно 8-бітні, тож розширення діапазону нічого не змінює.
///
/// Ширина тут лише ФОРМА перевірки. Справжня ідентичність — пара
/// (ширина, біти), і саме її треба нести далі; ця функція не має права
/// вважати 8-бітне слово адресою в драбині.
fn is_semantic_id(token: &str) -> bool {
    let len = token.len();
    (1..=11).contains(&len) && token.chars().all(|c| c == '0' || c == '1')
}

/// #106: collect the complete build-source semantic denominator from the
/// same upstream registry parse already used to generate CML's admitted
/// operation table. IDs remain opaque numeric strings; this does not assign
/// meaning or backend support to rows that CML has not admitted.
fn collect_build_source_semantic_ids(root: &[Sexp]) -> Vec<u8> {
    let mut ids = Vec::with_capacity(root.len());
    let mut seen = BTreeSet::new();

    for row in root {
        let Sexp::List(items) = row else {
            panic!("cml#106: semantic-registry row must be a list");
        };
        let Some(Sexp::Atom(id)) = items.first() else {
            panic!("cml#106: semantic-registry row must begin with an opaque semantic ID");
        };
        if !is_semantic_id(id) {
            panic!("cml#106: semantic ID must be an 8-bit binary token: {id:?}");
        }
        let numeric = u8::from_str_radix(id, 2)
            .unwrap_or_else(|_| panic!("cml#106: semantic ID must fit in u8: {id:?}"));
        if !seen.insert(numeric) {
            panic!("cml#106: duplicate semantic ID {id}");
        }
        ids.push(numeric);
    }

    ids
}

/// Deterministic drift fingerprint for the exact build-source registry bytes.
/// This is evidence metadata only, not a semantic identity or security hash.
fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Читання плоского експорту точних доменних поверхонь Contract 12.0.
 ///
 /// Це лише інвентар D1–D11: домен, точні біти та шість джерельних поверхонь.
 /// Парсер не виводить ролі, викличність, admission, laws, proofs або механізми.
 fn read_domain_export_tsv(path: &std::path::Path) -> Vec<DomainExportRow> {
     let source = std::fs::read_to_string(path).unwrap_or_else(|error| {
         panic!(
             "cml#14: cannot read pinned SENS domain export {}: {error}",
             path.display()
         )
     });
     let mut lines = source.lines();
     if lines.next() != Some("# sens-domain-export-v1\t1") {
         panic!("cml#14: wrong or missing sens-domain-export-v1 header");
     }
     if !source.lines().any(|line| {
         line == "# Columns: domain\tbits\tук\tукр\tsan\ten\tLISP\tsym"
     }) {
         panic!("cml#14: domain export has wrong surface-column schema");
     }
     let source_blob_count = source
         .lines()
         .filter(|line| line.starts_with("# source-blob\t"))
         .count();
     if source_blob_count != 11 {
         panic!(
             "cml#14: domain export has {source_blob_count} source-blob pins, expected 11"
         );
     }

     let mut rows = Vec::new();
     for (index, line) in source.lines().enumerate() {
         if line.is_empty() || line.starts_with('#') {
             continue;
         }
         let fields: Vec<&str> = line.split('\t').collect();
         if fields.len() != 8 {
             panic!(
                 "cml#14: domain export line {} has {} fields, expected 8",
                 index + 1,
                 fields.len()
             );
         }
         rows.push(DomainExportRow {
             domain: fields[0].to_string(),
             bits: fields[1].to_string(),
             surfaces: fields[2..8].iter().map(|surface| surface.to_string()).collect(),
         });
     }
     rows
 }

 /// Перевіряє лише структуру експортованого SENS inventory.
 /// Точні координати не перетворюються на семантичні ролі чи право виклику.
 fn validate_domain_export_tsv(rows: &[DomainExportRow]) {
     const EXPECTED_ROWS: [usize; 11] = [2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 512];
     let mut counts = [0usize; 11];
     let mut coordinates = BTreeSet::new();

     for row in rows {
         let width = row
             .domain
             .strip_prefix('D')
             .and_then(|value| value.parse::<usize>().ok())
             .filter(|value| (1..=11).contains(value))
             .unwrap_or_else(|| panic!("cml#14: invalid domain tag {}", row.domain));
         if row.bits.len() != width || !row.bits.bytes().all(|byte| byte == b'0' || byte == b'1') {
             panic!(
                 "cml#14: {} coordinate {} is not exactly {width} binary bits",
                 row.domain, row.bits
             );
         }
         if row.surfaces.len() != 6 || row.surfaces.iter().any(|surface| surface.is_empty()) {
             panic!(
                 "cml#14: {}:{} does not carry all six source surface fields",
                 row.domain, row.bits
             );
         }
         if !coordinates.insert((width, row.bits.clone())) {
             panic!("cml#14: duplicate exact coordinate {}:{}", row.domain, row.bits);
         }
         counts[width - 1] += 1;
     }

     if counts != EXPECTED_ROWS || rows.len() != 2558 {
         panic!(
             "cml#14: exact-domain inventory row census changed: counts={counts:?}, total={}",
             rows.len()
         );
     }
 }

 /// Один рядок плоского експорту доменів.
 struct DomainExportRow {
     /// `D1`..`D11` — номер домену, тобто його ширина.
     domain: String,
     /// Двійкове слово рівної довжини з шириною домену.
     bits: String,
     /// `ук`, `укр`, `san`, `en`, `LISP`, `sym` — дослівно з джерела.
     surfaces: Vec<String>,
 }

fn collect_surfaces_detailed(root: &[Sexp], id: &str) -> Vec<(String, String)> {
    if RETIRED_SEMANTIC_IDS.contains(&id) {
        panic!(
            "cml: semantic ID {id} is retired/forbidden by my-lisp authority and cannot be collected as an active surface"
        );
    }
    let entry = match root.iter().find(
        |form| matches!(form, Sexp::List(items) if !items.is_empty() && atom(&items[0]) == id),
    ) {
        Some(e) => e,
        None => {
            panic!("cml#14: semantic-registry has no entry for Canon id {id}");
        }
    };
    let fields = &list(entry)[1..];
    let mut surfaces = Vec::new();
    for field in fields {
        let parts = list(field);
        if parts.len() < 2 {
            continue;
        }
        let lang = atom(&parts[0]);
        // Current registry marks absent surfaces with ().
        if matches!(&parts[1], Sexp::List(items) if items.is_empty()) {
            continue;
        }
        let word = atom(&parts[1]);
        let status = if parts.len() >= 3 {
            atom(&parts[2])
        } else {
            "stable"
        };
        if word == "—" || lang == "compat" || (status != "stable" && status != "compatibility-only")
        {
            continue;
        }
        surfaces.push((lang.to_string(), word.to_string()));
    }
    if surfaces.is_empty() {
        panic!("cml#14: Canon id {id} has zero real surfaces in semantic-registry.wsm");
    }
    surfaces
}

/// Resolve each admitted operation's canonical name to the exact 8-bit SID
/// owned by the upstream registry. The canonical name matches either the `en`
/// surface or, when `en` is absent, the `sym` surface of the row.
fn resolve_operation_semantic_ids(root: &[Sexp]) -> HashMap<String, u8> {
    let mut map = HashMap::new();
    for row in root {
        let Sexp::List(items) = row else { continue };
        let (first, fields) = match items.split_first() {
            Some(pair) => pair,
            None => continue,
        };
        let Sexp::Atom(id_text) = first else { continue };
        if !is_semantic_id(id_text) {
            continue;
        }
        let id = u8::from_str_radix(id_text, 2).unwrap();

        let mut en_name: Option<String> = None;
        let mut sym_name: Option<String> = None;
        let mut fallback_name: Option<String> = None;
        for field in fields {
            let Sexp::List(parts) = field else { continue };
            if parts.len() < 2 {
                continue;
            }
            let Sexp::Atom(marker) = &parts[0] else {
                continue;
            };
            let value = &parts[1];
            if matches!(value, Sexp::List(items) if items.is_empty()) {
                continue;
            }
            if marker == "en" {
                if let Sexp::Atom(word) = value {
                    en_name = Some(word.clone());
                }
            } else if marker == "sym" {
                if let Sexp::Atom(word) = value {
                    sym_name = Some(word.clone());
                }
            } else if marker == "LISP" || marker == "san" {
                // Contract 12.0 додає колонки `LISP` і перейменовує `sa` на
                // `san`. Приймаємо їх як ЗАПАСНІ ключі — після `en` і `sym`,
                // щоб на поточному реєстрі (де кожен рядок має `en` або `sym`)
                // вихід не змінився.
                if let Sexp::Atom(word) = value {
                    fallback_name.get_or_insert_with(|| word.clone());
                }
            }
        }
        if let Some(name) = en_name.or(sym_name).or(fallback_name) {
            map.insert(name, id);
        }
    }
    map
}

fn collect_surfaces(root: &[Sexp], ids: &[&str]) -> (Vec<String>, Vec<String>) {
    let mut upper_surfaces: Vec<String> = Vec::new();
    let mut exact_surfaces: Vec<String> = Vec::new();

    for id in ids {
        let surfaces = collect_surfaces_detailed(root, id);
        for (lang, word) in surfaces {
            match lang.as_str() {
                "en" | "sym" => upper_surfaces.push(word.to_uppercase()),
                // Contract 12.0 перейменовує `sa` на `san` і додає `LISP`.
                // Приймаємо обидві форми: на поточному реєстрі трапляється
                // лише `sa`, на 12.0 — лише `san`.
                "uk" | "ук" | "ukr" | "укр" | "sa" | "san" => exact_surfaces.push(word),
                "LISP" => upper_surfaces.push(word.to_uppercase()),
                other => panic!("cml#14: unknown surface language {other:?} for id {id}"),
            }
        }
    }

    upper_surfaces.sort();
    upper_surfaces.dedup();
    exact_surfaces.sort();
    exact_surfaces.dedup();
    (upper_surfaces, exact_surfaces)
}

/// Stage the *current* domain identity coordinates from SENS's own ratified
/// compiler fixture corpus. This is intentionally separate from the retained
/// historical Canon generator below: its 8-bit IDs MUST NOT be projected
/// into domain meanings or silently repurposed.
///
/// An older production SENS gitlink may have no such fixture. In that case
/// emit a clearly unavailable/empty coordinate table; a modern consumer
/// must reject it, never guess a mapping from the historical table.
fn generate_exact_domain_candidates(manifest_dir: &std::path::Path, out_dir: &std::path::Path) {
    let corpus =
        manifest_dir.join("external/sens/contracts/compiler-nucleus-identity-corpus-v1.tsv");
    println!("cargo:rerun-if-changed={}", corpus.display());
    let output = out_dir.join("sens_current_compiler_candidates.rs");
    let Some(source) = std::fs::read_to_string(&corpus)
        .map(Some)
        .unwrap_or_else(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                None
            } else {
                panic!("BLOCK: cannot read current SENS domain corpus: {err}");
            }
        })
    else {
        std::fs::write(
            &output,
            "// Current SENS fixture corpus absent from historical production pin.\n\
             pub const SENS_CURRENT_DOMAIN_CORPUS_AVAILABLE: bool = false;\n\
             pub const SENS_CURRENT_COMPILER_COORDINATES: &[(&str, &str, &str)] = &[];\n",
        )
        .expect("BLOCK: cannot write unavailable modern-domain coordinate sentinel");
        return;
    };

    let mut seen = BTreeSet::<(String, String)>::new();
    let mut rows = Vec::<(String, String, String)>::new();
    let mut d3 = 0usize;
    let mut d4 = 0usize;
    for (line_number, line) in source.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols = line.split('\t').collect::<Vec<_>>();
        assert!(
            cols.len() == 3,
            "BLOCK: invalid SENS fixture TSV at line {}",
            line_number + 1
        );
        let (fixture, domain, bits) = (cols[0], cols[1], cols[2]);
        let width = match domain {
            "D3" => {
                d3 += 1;
                3
            }
            "D4" => {
                d4 += 1;
                4
            }
            _ => panic!("BLOCK: unexpected domain in compiler fixture"),
        };
        assert!(
            bits.len() == width && bits.bytes().all(|b| b == b'0' || b == b'1'),
            "BLOCK: non-canonical exact-width compiler coordinate"
        );
        assert!(
            fixture == format!("nucleus-{}-{bits}", domain.to_ascii_lowercase()),
            "BLOCK: source-owned compiler fixture name mismatch"
        );
        assert!(
            seen.insert((domain.to_owned(), bits.to_owned())),
            "BLOCK: duplicate exact domain coordinate"
        );
        rows.push((fixture.to_owned(), domain.to_owned(), bits.to_owned()));
    }
    assert!(
        rows.len() == 9 && d3 == 7 && d4 == 2,
        "BLOCK: current D3/D4 nine-role coordinate closure has changed"
    );
    let mut body = String::from(
        "// GENERATED: SENS-owned exact candidate COORDINATES, never roles/semantics.\n\
         pub const SENS_CURRENT_DOMAIN_CORPUS_AVAILABLE: bool = true;\n\
         pub const SENS_CURRENT_COMPILER_COORDINATES: &[(&str, &str, &str)] = &[\n",
    );
    for (fixture, domain, bits) in rows {
        body.push_str(&format!("    ({fixture:?}, {domain:?}, {bits:?}),\n"));
    }
    body.push_str("];\n");
    std::fs::write(&output, body)
        .expect("BLOCK: cannot write current compiler domain candidate projection");
}

fn domain_identity_literal(identity: sens::CoreDomainIdentity) -> String {
    let core = match identity {
        sens::CoreDomainIdentity::D3(value) => format!(
            "sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new({}).unwrap()))",
            value.word().packed_bits()
        ),
        sens::CoreDomainIdentity::D4(value) => format!(
            "sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new({}).unwrap()))",
            value.word().packed_bits()
        ),
        sens::CoreDomainIdentity::D5(value) => format!(
            "sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new({}).unwrap()))",
            value.word().packed_bits()
        ),
        sens::CoreDomainIdentity::D6(value) => format!(
            "sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new({}).unwrap()))",
            value.word().packed_bits()
        ),
        sens::CoreDomainIdentity::D8(value) => format!(
            "sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(sens::Bit8::new({}).unwrap()))",
            value.word().packed_bits()
        ),
        sens::CoreDomainIdentity::D9(value) => format!(
            "sens::CoreDomainIdentity::D9(sens::CoreD9::from_word(sens::Bit9::new({}).unwrap()))",
            value.word().packed_bits()
        ),
    };
    format!("sens::DomainIdentity::from({core})")
}

fn domain_identity_label(identity: sens::CoreDomainIdentity) -> String {
    format!("D{}:{}", identity.width(), identity)
}

fn current_surfaces(identity: sens::CoreDomainIdentity) -> Vec<(String, String)> {
    sens::semantic_registry_export::admitted_surfaces_for_semantic_id(identity)
        .into_iter()
        .map(|surface| (surface.namespace.to_string(), surface.name.to_string()))
        .collect()
}

fn collect_current_surfaces(names: &[&str]) -> (Vec<String>, Vec<String>) {
    let mut upper = BTreeSet::new();
    let mut exact = BTreeSet::new();

    for name in names {
        let Some(identity) = sens::semantic_registry_export::admitted_core_domain_for_surface(name)
        else {
            continue;
        };
        for (namespace, spelling) in current_surfaces(identity) {
            if namespace == "en" || namespace == "sym" {
                upper.insert(spelling.to_uppercase());
            } else {
                exact.insert(spelling);
            }
        }
        if name.is_ascii() {
            upper.insert(name.to_uppercase());
        } else {
            exact.insert((*name).to_string());
        }
    }

    (upper.into_iter().collect(), exact.into_iter().collect())
}

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR must be set");
    let current_out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR must be set"));
    generate_exact_domain_candidates(std::path::Path::new(&manifest_dir), &current_out_dir);
    // SENS Contract 12.0 exact-domain inventory is vendored as a source-pinned
    // surface projection. Validate its structure only; do not infer callability,
    // lowering roles, admission, laws, proofs, or backend mechanisms from it.
    let domain_export_path = PathBuf::from(&manifest_dir)
        .join("contracts")
        .join("sens-domain-export-v1.tsv");
    println!("cargo:rerun-if-changed={}", domain_export_path.display());
    let domain_export_rows = read_domain_export_tsv(&domain_export_path);
    validate_domain_export_tsv(&domain_export_rows);
    println!(
        "cargo:warning=CML_SENS_DOMAIN_EXPORT_INVENTORY_OK rows={}",
        domain_export_rows.len()
    );
    // #84 build-source channel: semantic build inputs come from the
    // external/sens gitlink, never from the observed-current sibling checkout.
    // Contract 12 publishes a generated flat projection because the canonical
    // semantic-registry.lisp is now a SENS API call, not a statically parseable
    // row table. Prefer that projection when present; keep the two historical
    // formats as fallbacks for older exact gitlink pins.
    let registry_root = PathBuf::from(&manifest_dir)
        .join("external")
        .join("sens")
        .join("lib")
        .join("surface");
    println!("cargo:rerun-if-changed={}", registry_root.display());
    let registry_candidates = [
        registry_root.join("semantic-registry.flat.lisp"),
        registry_root.join("semantic-registry.lisp"),
        registry_root.join("semantic-registry.wsm"),
    ];
    let registry_path = registry_candidates
        .iter()
        .find(|candidate| candidate.exists())
        .cloned()
        .unwrap_or_else(|| registry_root.join("semantic-registry.lisp"));
    println!("cargo:rerun-if-changed={}", registry_path.display());

    let source = fs::read_to_string(&registry_path).unwrap_or_else(|e| {
        panic!(
            "cml#14: could not read the real semantic-registry at {} ({e}). \
             This build depends on the external/sens submodule being \
             checked out (`git submodule update --init`).",
            registry_path.display()
        )
    });

    let forms = parse_all(&source);
    let root: &[Sexp] = if let Some(root) = forms.iter().find_map(|form| match form {
        // Legacy schema: (sr/1 (id ...) ...)
        Sexp::List(items)
            if !items.is_empty() && matches!(&items[0], Sexp::Atom(a) if a == "sr/1") =>
        {
            Some(&items[1..])
        }
        // Historical aggregate form: ((id ...) (id ...) ...)
        Sexp::List(items)
            if !items.is_empty()
                && matches!(&items[0], Sexp::List(first)
                    if matches!(&first.first(), Some(Sexp::Atom(id))
                        if is_semantic_id(id))) =>
        {
            Some(items.as_slice())
        }
        _ => None,
    }) {
        root
    } else if !forms.is_empty()
        && forms.iter().all(|form| {
            matches!(
                form,
                // Contract-12 flat projection: one complete row per top-level form.
                Sexp::List(items)
                    if !items.is_empty()
                        && matches!(&items[0], Sexp::Atom(id) if is_semantic_id(id))
            )
        })
    {
        forms.as_slice()
    } else {
        panic!(
            "cml#14: no (sr/1 ...), aggregate row list, or top-level flat rows found in semantic-registry"
        );
    };

    let build_source_semantic_ids = collect_build_source_semantic_ids(root);
    let build_source_semantic_id_set: BTreeSet<u8> =
        build_source_semantic_ids.iter().copied().collect();
    let name_to_sid = resolve_operation_semantic_ids(root);

    let mut operation_ids: Vec<(usize, u8, sens::CoreDomainIdentity)> =
        Vec::with_capacity(OPERATIONS.len());
    for (index, operation) in OPERATIONS.iter().enumerate() {
        let Some(source_slot) = name_to_sid.get(operation.canonical_name).copied() else {
            println!(
                "cargo:warning=Canon operation {} has no source-projection row; keeping it fail-closed",
                operation.canonical_name
            );
            continue;
        };
        if !build_source_semantic_id_set.contains(&source_slot) {
            println!(
                "cargo:warning=Canon source projection {:08b} is absent from the build-source inventory",
                source_slot
            );
            continue;
        }

        // The source slot is provenance only. The actual current identity is
        // independently resolved by the pinned SENS Contract 12 authority.
        let Some(identity) = sens::semantic_registry_export::admitted_core_domain_for_surface(
            operation.canonical_name,
        ) else {
            println!(
                "cargo:warning=Canon operation {} has no admitted SENS Contract 12 identity; keeping it fail-closed",
                operation.canonical_name
            );
            continue;
        };
        operation_ids.push((index, source_slot, identity));
    }
    let build_source_registry_digest = fnv1a64(source.as_bytes());

    // Fail-closed collision detection across all admitted operations
    let mut seen_upper: HashMap<String, String> = HashMap::new();
    let mut seen_exact: HashMap<String, String> = HashMap::new();
    for (index, _source_slot, identity) in &operation_ids {
        let _operation = &OPERATIONS[*index];
        let identity_label = domain_identity_label(*identity);
        for (namespace, word) in current_surfaces(*identity) {
            if namespace == "en" || namespace == "sym" {
                let folded = word.to_uppercase();
                if let Some(previous) = seen_upper.insert(folded.clone(), identity_label.clone()) {
                    if previous != identity_label {
                        panic!(
                            "cml#14: collision on upper surface {folded:?} between {previous} and {identity_label}"
                        );
                    }
                }
            } else if let Some(previous) = seen_exact.insert(word.clone(), identity_label.clone()) {
                if previous != identity_label {
                    panic!(
                        "cml#14: collision on exact surface {word:?} between {previous} and {identity_label}"
                    );
                }
            }
        }
    }

    let (upper_surfaces, exact_surfaces) = collect_current_surfaces(TARGET_SURFACES);

    let mut generated = String::new();
    generated.push_str("// @generated by build.rs from sens/lib/surface/semantic-registry.wsm (cml#14). Do not edit by hand.\n\n");
    generated.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n");
    generated.push_str("pub struct CanonOperation {\n");
    generated.push_str("    pub canonical_name: &'static str,\n");
    generated.push_str("    pub semantic_id: sens::DomainIdentity,\n");
    generated.push_str("    pub formal_action: &'static str,\n");
    generated.push_str("    pub surfaces: &'static [(&'static str, &'static str)],\n");
    generated.push_str("    pub cml_ir_projection: &'static str,\n");
    generated.push_str("    pub backend_projections: &'static [(&'static str, &'static str)],\n");
    generated.push_str("    pub status: &'static str,\n");
    generated.push_str("    pub authority_owner: &'static str,\n");
    generated.push_str("    pub provenance_witness: &'static str,\n");
    generated.push_str("}\n\n");

    generated.push_str("pub const CANON_OPERATIONS_TABLE: &[CanonOperation] = &[\n");
    for (index, _source_slot, identity) in &operation_ids {
        let op = &OPERATIONS[*index];
        let surfaces = current_surfaces(*identity);
        generated.push_str("    CanonOperation {\n");
        generated.push_str(&format!(
            "        canonical_name: {:?},\n",
            op.canonical_name
        ));
        generated.push_str(&format!(
            "        semantic_id: {},\n",
            domain_identity_literal(*identity)
        ));
        generated.push_str(&format!("        formal_action: {:?},\n", op.formal_action));
        generated.push_str("        surfaces: &[\n");
        for (lang, word) in &surfaces {
            generated.push_str(&format!("            ({lang:?}, {word:?}),\n"));
        }
        generated.push_str("        ],\n");
        generated.push_str(&format!(
            "        cml_ir_projection: {:?},\n",
            op.cml_ir_projection
        ));
        generated.push_str("        backend_projections: &[\n");
        for (backend, proj) in op.backend_projections {
            generated.push_str(&format!("            ({backend:?}, {proj:?}),\n"));
        }
        generated.push_str("        ],\n");
        generated.push_str(&format!("        status: {:?},\n", op.status));
        generated.push_str(&format!(
            "        authority_owner: {:?},\n",
            op.authority_owner
        ));
        generated.push_str(&format!(
            "        provenance_witness: {:?},\n",
            op.provenance_witness
        ));
        generated.push_str("    },\n");
    }
    generated.push_str("];\n\n");

    generated.push_str(&format!(
        "pub const CANON_BUILD_SOURCE_REGISTRY_FNV1A64: u64 = 0x{build_source_registry_digest:016x};\n\n"
    ));

    generated.push_str("pub const CANON_BUILTIN_NAMES: &[(sens::DomainIdentity, &str)] = &[\n");
    for (canonical_surface, target_name) in BUILTIN_PROJECTIONS {
        let Some(identity) =
            sens::semantic_registry_export::admitted_core_domain_for_surface(canonical_surface)
        else {
            println!(
                "cargo:warning=first-class builtin {canonical_surface} is not admitted by SENS Contract 12; omitting it"
            );
            continue;
        };
        generated.push_str(&format!(
            "    ({}, {target_name:?}),\n",
            domain_identity_literal(identity)
        ));
    }
    generated.push_str("];\n\n");

    generated.push_str("pub const CANON_UPPER_SURFACES: &[&str] = &[\n");
    for surface in &upper_surfaces {
        generated.push_str(&format!("    {surface:?},\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub const CANON_EXACT_SURFACES: &[&str] = &[\n");
    for surface in &exact_surfaces {
        generated.push_str(&format!("    {surface:?},\n"));
    }
    generated.push_str("];\n\n");

    for (name, names) in DISPATCH_FORMS {
        let (mut upper, mut exact) = collect_current_surfaces(names);
        if *name == "DEFMACRO" {
            upper.push("DEFMACRO".to_string());
            exact.push("defmacro".to_string());
        }
        generated.push_str(&format!("pub const CANON_{name}_UPPER: &[&str] = &[\n"));
        for surface in &upper {
            generated.push_str(&format!("    {surface:?},\n"));
        }
        generated.push_str("];\n");
        generated.push_str(&format!("pub const CANON_{name}_EXACT: &[&str] = &[\n"));
        for surface in &exact {
            generated.push_str(&format!("    {surface:?},\n"));
        }
        generated.push_str("];\n\n");
    }

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR must be set");
    let out_path = PathBuf::from(out_dir).join("canon_spellings.rs");
    fs::write(&out_path, generated)
        .unwrap_or_else(|e| panic!("cml#14: could not write {}: {e}", out_path.display()));

    // Generate machine-readable table: contracts/cml-operations.lisp
    let mut s_expr = String::new();
    s_expr.push_str(
        "; cml-operations.lisp — machine-readable table of CML operations and Canon projections\n",
    );
    s_expr.push_str(
        "; Generated with the pinned SENS Contract 12 exact-identity API. DO NOT EDIT BY HAND.\n\n",
    );
    s_expr.push_str("((kind . cml-operations-table)\n");
    s_expr.push_str(" (version . (1 0))\n");
    s_expr.push_str(" (authority . ((language . juv4uk/sens)\n");
    s_expr.push_str("               (compiler . juv4uk/cml)))\n");
    s_expr.push_str(" (operations\n  . (");
    for (i, (index, _source_slot, identity)) in operation_ids.iter().enumerate() {
        let op = &OPERATIONS[*index];
        let surfaces = current_surfaces(*identity);
        let identity_text = domain_identity_label(*identity);
        if i > 0 {
            s_expr.push_str("\n     ");
        }
        s_expr.push_str(&format!("((canonical-name . {:?})\n", op.canonical_name));
        s_expr.push_str(&format!(
            "      (semantic-identity . {:?})\n",
            identity_text
        ));
        s_expr.push_str(&format!("      (formal-action . {:?})\n", op.formal_action));
        s_expr.push_str("      (surfaces . (");
        for (j, (lang, word)) in surfaces.iter().enumerate() {
            if j > 0 {
                s_expr.push(' ');
            }
            s_expr.push_str(&format!("({lang} . {word:?})"));
        }
        s_expr.push_str("))\n");
        s_expr.push_str(&format!(
            "      (cml-ir-projection . {:?})\n",
            op.cml_ir_projection
        ));
        s_expr.push_str("      (backend-projections . (");
        for (j, (backend, proj)) in op.backend_projections.iter().enumerate() {
            if j > 0 {
                s_expr.push(' ');
            }
            s_expr.push_str(&format!("({backend} . {proj:?})"));
        }
        s_expr.push_str("))\n");
        s_expr.push_str(&format!("      (status . {})\n", op.status));
        s_expr.push_str(&format!(
            "      (authority-owner . {:?})\n",
            op.authority_owner
        ));
        s_expr.push_str(&format!(
            "      (provenance-witness . {:?}))",
            op.provenance_witness
        ));
    }
    // Current x86 semantics are admitted through verified CML-private
    // mechanism IR, never by reconstructing a flat SID8 callable address.
    // Keep these rows separate from the historical Canon operation registry:
    // equal payload spelling does not grant a current-domain identity.
    s_expr.push_str("))\n");
    s_expr.push_str(" (current-x86-mechanisms\n  . (");
    let current_mechanisms = [
        (
            "atom-predicate-d1",
            "PrimOp::CompilerMechanism(AtomPredicateD1)",
            "wsm_atom_predicate_bit",
            "tests/wsm_os_current_x86_bridge_test.rs",
        ),
        (
            "atom-equality-d1",
            "PrimOp::CompilerMechanism(AtomEqualityD1)",
            "wsm_eq_predicate_bit",
            "tests/wsm_os_current_x86_bridge_test.rs",
        ),
        (
            "pair-construct",
            "PrimOp::CompilerMechanism(PairConstruct)",
            "wsm_cons",
            "tests/wsm_os_current_x86_bridge_test.rs",
        ),
        (
            "pair-head",
            "PrimOp::CompilerMechanism(SelectorHead)",
            "wsm_car",
            "tests/wsm_os_current_x86_bridge_test.rs",
        ),
        (
            "pair-tail",
            "PrimOp::CompilerMechanism(SelectorTail)",
            "wsm_cdr",
            "tests/wsm_os_current_x86_bridge_test.rs",
        ),
        (
            "conditional-exact-d1",
            "PrimOp::CompilerConditionalExactD1(ConditionalD1)",
            "wsm_predicate_bit_bits",
            "tests/wsm_os_current_x86_bridge_test.rs",
        ),
    ];
    for (i, (name, ir, import, witness)) in current_mechanisms.iter().enumerate() {
        if i > 0 {
            s_expr.push_str("\n    ");
        }
        s_expr.push_str(&format!(
            "((mechanism . {name}) (cml-ir . {:?}) (runtime-import . {import}) (target-abi-version . 11) (status . evidence-backed) (witness . {witness}))",
            ir
        ));
    }
    s_expr.push_str(")))\n");

    let operations_path = PathBuf::from(&manifest_dir)
        .join("contracts")
        .join("cml-operations.lisp");
    fs::write(&operations_path, s_expr)
        .unwrap_or_else(|e| panic!("cml#14: could not write {}: {e}", operations_path.display()));
}
