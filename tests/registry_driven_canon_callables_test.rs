use cml::canon::{
    CANON_OPERATIONS_TABLE, callable_semantic_id, find_operation_by_id, find_operation_by_surface,
};
use cml::ir::{Ir, PrimOp};
use cml::{lower, parser};
use sens::DomainIdentity;

fn lower_one(source: &str) -> Ir {
    let expressions = parser::parse(source).expect("source must parse");
    let mut lowered = lower::lower_program(&expressions).expect("source must lower");
    assert_eq!(lowered.len(), 1, "fixture must contain one expression");
    lowered.remove(0)
}

#[test]
fn callable_resolution_is_owned_by_my_lisp_registry_not_a_cml_allowlist() {
    // FILTER was never present in CML's historical CALLABLE_IDS allowlist.
    // Its identity must nevertheless be available because my-lisp owns the
    // admitted surface -> SID projection.
    assert_eq!(
        callable_semantic_id("filter"),
        Some(sens::DomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b101001).unwrap()
        )))
    );
    assert_eq!(
        callable_semantic_id("FILTER"),
        Some(sens::DomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b101001).unwrap()
        ))),
        "ordinary Latin Lisp lookup remains case-insensitive"
    );
    assert_eq!(
        callable_semantic_id("відсіяти"),
        Some(sens::DomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b101001).unwrap()
        ))),
        "Ukrainian surface comes from the same Lisp-owned registry row"
    );

    // Structural forms have registry identities too, but they are not
    // ordinary callable values at this lowering boundary.
    for form in ["quote", "cond", "lambda", "define", "def", "defmacro"] {
        assert_eq!(
            callable_semantic_id(form),
            None,
            "{form} must remain a structural form, not an ordinary callable"
        );
    }
}

#[test]
fn list_sid_is_generated_as_a_callable_and_lowers_through_sid_identity() {
    assert_eq!(
        callable_semantic_id("list"),
        Some(sens::DomainIdentity::D4(sens::CoreD4::from_word(
            sens::Bit4::new(0b1110).unwrap()
        ))),
        "LIST must be admitted from the upstream registry, not a spelling special case"
    );
    assert_eq!(
        callable_semantic_id("LIST"),
        Some(sens::DomainIdentity::D4(sens::CoreD4::from_word(
            sens::Bit4::new(0b1110).unwrap()
        ))),
        "Latin callable lookup remains case-folded"
    );

    let lowered = lower_one("(list (quote A) (quote B) (quote C))");
    assert!(
        matches!(lowered, Ir::App { ref func, ref args } if matches!(func.as_ref(), Ir::Sid(sid) if *sid == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1110).unwrap()))) && args.len() == 3),
        "LIST call must lower to Ir::App with DomainIdentity function key (SID8 contract #246); got {lowered:?}"
    );

    let empty = lower_one("(list)");
    assert!(
        matches!(empty, Ir::App { ref func, ref args } if matches!(func.as_ref(), Ir::Sid(sid) if *sid == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1110).unwrap()))) && args.is_empty()),
        "zero-arity LIST must lower to Ir::App with DomainIdentity function key (SID8 contract #246); got {empty:?}"
    );
}

#[test]
fn every_admitted_canon_callable_surface_lowers_to_one_semantic_operation() {
    // Registry-driven Canon dispatch:
    // These peer spellings are the stable surfaces of semantic IDs 0002..0006, 0104, 1001, 1022
    // in my-lisp/lib/surface/semantic-registry.wsm.
    let cases: &[(sens::DomainIdentity, &str, &str, &[&str])] = &[
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap())),
            "atom?",
            "1",
            &["атом?", "aṇu", ".?"],
        ),
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b101).unwrap())),
            "eq?",
            "1 1",
            &["тотожне?", "abheda", "=?"],
        ),
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b111).unwrap())),
            "cons",
            "1 (quote ())",
            &["сполучити", "saṃyuj"],
        ),
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b100).unwrap())),
            "car",
            "(quote (1 2))",
            &["перше", "ādi", ":п"],
        ),
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b011).unwrap())),
            "cdr",
            "(quote (1 2))",
            &["решта", "śeṣa", ":р"],
        ),
        (
            sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01010).unwrap())),
            "plus",
            "1 2",
            &["додати", "yoga", "+"],
        ),
        (
            sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01011).unwrap())),
            "difference",
            "3 1",
            &["відняти", "viyoga", "-"],
        ),
        (
            sens::DomainIdentity::D8(sens::CoreD8::from_word(
                sens::Bit8::new(0b11110111).unwrap(),
            )),
            "equal?",
            "(quote (1 2)) (quote (1 2))",
            &["однакові?", "tulya?"],
        ),
    ];

    for (semantic_id, english, args, peers) in cases {
        let baseline = lower_one(&format!("({english} {args})"));
        for peer in *peers {
            let actual = lower_one(&format!("({peer} {args})"));
            assert_eq!(
                actual, baseline,
                "surface {peer:?} must lower through semantic identity {semantic_id}, not through spelling-specific dispatch"
            );
        }
    }
}

#[test]
fn every_admitted_canon_callable_surface_is_the_same_first_class_value() {
    // Call-position identity is not enough: Canon callables are first-class.
    // A peer surface used as a value must therefore lower to the same builtin
    // identity as its English peer instead of becoming a spelling-named Var.
    let cases: &[(sens::DomainIdentity, &str, &[&str])] = &[
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap())),
            "atom?",
            &["атом?", "aṇu", ".?"],
        ),
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b101).unwrap())),
            "eq?",
            &["тотожне?", "abheda", "=?"],
        ),
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b111).unwrap())),
            "cons",
            &["сполучити", "saṃyuj"],
        ),
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b100).unwrap())),
            "car",
            &["перше", "ādi", ":п"],
        ),
        (
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b011).unwrap())),
            "cdr",
            &["решта", "śeṣa", ":р"],
        ),
        (
            sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01010).unwrap())),
            "plus",
            &["додати", "yoga", "+"],
        ),
        (
            sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01011).unwrap())),
            "difference",
            &["відняти", "viyoga", "-"],
        ),
        (
            sens::DomainIdentity::D8(sens::CoreD8::from_word(
                sens::Bit8::new(0b11110111).unwrap(),
            )),
            "equal?",
            &["однакові?", "tulya?"],
        ),
    ];

    for (semantic_id, english, peers) in cases {
        let baseline = lower_one(english);
        for peer in *peers {
            let actual = lower_one(peer);
            assert_eq!(
                actual, baseline,
                "first-class surface {peer:?} must denote semantic identity {semantic_id}, not a spelling-specific variable"
            );
        }
    }
}

#[test]
fn canon_operations_table_is_fully_populated_and_queryable() {
    assert!(
        CANON_OPERATIONS_TABLE.len() >= 15,
        "operations table must contain all admitted operations"
    );

    // Verify lookup by ID and by surface
    let add_op = find_operation_by_id(sens::DomainIdentity::D5(sens::CoreD5::from_word(
        sens::Bit5::new(0b01010).unwrap(),
    )))
    .expect("0104 (+) must exist in operations table");
    assert_eq!(add_op.canonical_name, "plus");
    assert_eq!(add_op.formal_action, "primitive:add");
    assert_eq!(
        find_operation_by_surface("додати"),
        Some(add_op),
        "Ukrainian surface додати must resolve to 0104"
    );
    assert_eq!(
        find_operation_by_surface("yoga"),
        Some(add_op),
        "Sanskrit surface yoga must resolve to 0104"
    );
    assert_eq!(
        find_operation_by_surface("+"),
        Some(add_op),
        "Symbol surface + must resolve to 0104"
    );

    let equal_op = find_operation_by_id(sens::DomainIdentity::D8(sens::CoreD8::from_word(
        sens::Bit8::new(0b11110111).unwrap(),
    )))
    .expect("1022 (equal?) must exist in operations table");
    assert_eq!(equal_op.canonical_name, "equal?");
    assert_eq!(
        find_operation_by_surface("однакові?"),
        Some(equal_op),
        "Ukrainian surface однакові? must resolve to 1022"
    );
}

#[test]
fn backend_lowering_parity_across_backends_for_ukrainian_surfaces() {
    use cml::c_backend::CBackend;
    use cml::compiler::Compiler;
    use cml::x86_freestanding::{CompileError, X86FreestandingBackend};

    // English and Ukrainian surfaces still lower to the same historical
    // operation identity, but the freestanding x86 backend refuses this
    // pre-Contract-12 flat identity rather than emitting legacy machine code.
    let x86 = X86FreestandingBackend::new();
    let ir_en = lower::lower_program(&parser::parse("(+ 1 2)").unwrap()).unwrap();
    let ir_uk = lower::lower_program(&parser::parse("(додати 1 2)").unwrap()).unwrap();
    assert_eq!(ir_en, ir_uk, "peer surfaces must preserve source identity");
    assert_eq!(
        x86.compile_program(&ir_en),
        Err(CompileError::LegacyIdentityForbidden)
    );

    // C backend parity: (- 5 3) vs (відняти 5 3)
    let mut c_backend = CBackend::new();
    let ir_sub_en = lower::lower_program(&parser::parse("(- 5 3)").unwrap()).unwrap();
    let ir_sub_uk = lower::lower_program(&parser::parse("(відняти 5 3)").unwrap()).unwrap();
    let c_en = c_backend.compile_program(&ir_sub_en).unwrap();
    let c_uk = c_backend.compile_program(&ir_sub_uk).unwrap();
    assert_eq!(
        c_en, c_uk,
        "C backend must emit identical code for peer surfaces"
    );

    // FPGA compiler parity: (cons 1 2) vs (сполучити 1 2)
    let mut fpga = Compiler::new();
    let ir_cons_en = lower::lower_program(&parser::parse("(cons 1 2)").unwrap()).unwrap();
    let ir_cons_uk = lower::lower_program(&parser::parse("(сполучити 1 2)").unwrap()).unwrap();
    let fpga_en = fpga.compile(&ir_cons_en).unwrap();
    let mut fpga_uk_compiler = Compiler::new();
    let fpga_uk = fpga_uk_compiler.compile(&ir_cons_uk).unwrap();
    assert_eq!(
        fpga_en, fpga_uk,
        "FPGA compiler must emit identical instructions for peer surfaces"
    );
}

#[test]
fn target_v11_registry_separates_current_mechanisms_from_legacy_operations() {
    use cml::x86_freestanding::{CompileError, X86FreestandingBackend};

    let ops_path = "contracts/cml-operations.lisp";
    let table = std::fs::read_to_string(ops_path).expect("generated operations contract");
    assert!(table.contains("(current-x86-mechanisms"));
    for import in [
        "wsm_atom_predicate_bit",
        "wsm_eq_predicate_bit",
        "wsm_predicate_bit_bits",
        "wsm_cons",
        "wsm_car",
        "wsm_cdr",
    ] {
        assert!(
            table.contains(import),
            "current x86 mechanism registry omitted {import}"
        );
    }

    for retired_projection in [
        r#"(x86_freestanding . "unsupported-legacy-flat-identity")"#,
        r#"(x86_freestanding . "unsupported-legacy-truthiness-cond")"#,
    ] {
        assert!(
            table.contains(retired_projection),
            "historical operation table still grants an executable x86 path: {retired_projection}"
        );
    }

    let legacy = lower_one("(atom? (quote A))");
    assert_eq!(
        X86FreestandingBackend::new().compile_program(&[legacy]),
        Err(CompileError::LegacyIdentityForbidden)
    );
}

#[test]
fn operations_table_file_matches_compiled_canon_table() {
    let ops_path = if std::path::Path::new("contracts/cml-operations.lisp").exists() {
        "contracts/cml-operations.lisp"
    } else {
        "contracts/cml-operations.my"
    };
    let file_content =
        std::fs::read_to_string(ops_path).expect("contracts/cml-operations contract must exist");
    assert!(file_content.contains("((kind . cml-operations-table)"));
    assert!(file_content.contains("(version . (1 0))"));

    // Ensure every compiled operation ID is present in the machine-readable file
    // The file uses string format "00000001" not Rust Debug format "DomainIdentity(00000001)"
    for op in CANON_OPERATIONS_TABLE {
        let sid_spelling = op.semantic_id.to_string(); // exact 8-bit spelling
        assert!(
            file_content.contains(&format!("(semantic-id . {:?})", sid_spelling)),
            "operations table file must contain semantic-id {}",
            op.semantic_id
        );
        assert!(
            file_content.contains(&format!("(canonical-name . {:?})", op.canonical_name)),
            "operations table file must contain canonical-name {}",
            op.canonical_name
        );
    }
}

#[test]
fn lookup_policy_vs_quoted_data_identity_separation() {
    use cml::ir::Quoted;
    // Data identity: exact casing preserved for quoted symbols (radio != RADIO)
    let program = lower_one("(quote (radio RADIO))");
    match program {
        Ir::Quote(Quoted::List(items)) => {
            assert_eq!(items.len(), 2);
            match (&items[0], &items[1]) {
                (
                    Quoted::Sym {
                        original: orig1, ..
                    },
                    Quoted::Sym {
                        original: orig2, ..
                    },
                ) => {
                    assert_eq!(orig1, "radio");
                    assert_eq!(orig2, "RADIO");
                    assert_ne!(
                        orig1, orig2,
                        "quoted data identity must preserve exact casing: radio != RADIO"
                    );
                }
                other => panic!("expected Quoted::Sym pair, got {other:?}"),
            }
        }
        other => panic!("expected Ir::Quote(Quoted::List), got {other:?}"),
    }

    // Name lookup policy: uppercase case-folding for Latin builtins, exact Unicode for Ukrainian
    let lower_en = lower_one("car");
    let lower_en_upper = lower_one("CAR");
    assert_eq!(lower_en, lower_en_upper);

    let lower_uk = lower_one("перше");
    assert_eq!(lower_en, lower_uk);
}

#[test]
fn unknown_canon_operations_fail_closed() {
    // Маркер «невідомої тотожності». Раніше це був плоский слот `11111111` —
    // зарезервоване місце, якого немає в реєстрі. На Contract 12 плоских слотів
    // немає, тому беремо `D8:11111111` — справжню поверхню SENS
    // (`lib/domains/d8.lisp:267`, «довжина-вектора»), яку CML **не реєструє** як
    // canon-операцію. Твердження лишається тим самим: невідома для CML тотожність
    // мусить давати `None`, а не вигадану операцію.

    assert_eq!(
        find_operation_by_id(sens::DomainIdentity::D8(sens::CoreD8::from_word(
            sens::Bit8::new(0b11111111).unwrap()
        ))),
        None
    );
    assert_eq!(find_operation_by_surface("nonexistent-function-xyz"), None);
    assert_eq!(
        cml::canon::canonical_builtin_name(sens::DomainIdentity::D8(sens::CoreD8::from_word(
            sens::Bit8::new(0b11111111).unwrap()
        ))),
        None
    );
    assert_eq!(cml::canon::callable_semantic_id("unknown-op"), None);
}
