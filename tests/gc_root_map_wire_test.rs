use cml::compiler_mechanism::RichCompilerMechanismRef;
use cml::ir::{Ir, PrimOp, Quoted};
use cml::lower;
use cml::parser;
use cml::sens_current_lowering::lower_current_sens_binary_projection;
use cml::x86_freestanding::{CompileError, X86FreestandingBackend};
use cml::x86_freestanding_metadata::parse_gc_root_map_manifest;
use std::process::Command;
use std::sync::OnceLock;

fn pair_construct(head: Ir, tail: Ir) -> Ir {
    Ir::Prim {
        op: PrimOp::CompilerMechanism(RichCompilerMechanismRef::PairConstruct),
        args: vec![head, tail],
    }
}

fn quoted_symbol(name: &str) -> Ir {
    Ir::Quote(Quoted::Sym {
        uppercased: name.to_uppercase(),
        original: name.to_string(),
    })
}

#[test]
fn certified_comments_project_to_deterministic_machine_readable_records() {
    let expressions = parser::parse("((lambda (a b . rest) rest) 10 20 30 40 50)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();

    let compiled = X86FreestandingBackend::new()
        .compile_program_with_metadata(&program)
        .expect("bounded variadic fixture must compile");

    assert_eq!(compiled.gc_root_maps.len(), 3);
    assert!(compiled.validate_gc_root_maps());

    for (expected_id, record) in compiled.gc_root_maps.iter().enumerate() {
        assert_eq!(record.id, expected_id);
        assert_eq!(record.return_label, format!(".Lgc_return_{expected_id}"));
        assert_eq!(record.allocator, "wsm_cons");
        assert_eq!(record.certificate_kind, "pack-rest-bounded");
        assert_eq!(record.register_roots, vec!["%rdx", "%rsi"]);
        assert!(!record.stack_offsets.is_empty());
        assert!(
            record
                .stack_offsets
                .iter()
                .all(|offset| offset % 8 == 0 && *offset < record.frame_bytes)
        );

        let comment = format!(
            "# GC_SAFEPOINT id={} kind={} allocator={} frame={} return_label={}",
            record.id,
            record.certificate_kind,
            record.allocator,
            record.frame_bytes,
            record.return_label
        );
        assert!(compiled.assembly.contains(&comment));

        let call_and_label = format!("    call {}\n{}:", record.allocator, record.return_label);
        assert!(
            compiled.assembly.contains(&call_and_label),
            "return label must denote the PC immediately after the certified allocation"
        );
    }

    let manifest = compiled.gc_root_map_manifest();
    let decoded = parse_gc_root_map_manifest(&manifest).expect("manifest must decode");
    assert_eq!(decoded, compiled.gc_root_maps);

    let replay = X86FreestandingBackend::new()
        .compile_program_with_metadata(&program)
        .expect("same fixture must recompile");
    assert_eq!(
        replay.gc_root_map_manifest(),
        manifest,
        "wire projection must be byte-deterministic"
    );
}

#[test]
fn absent_certificate_stays_absent_not_certified_empty() {
    let expressions = parser::parse("((lambda (x) x) 7)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();

    let compiled = X86FreestandingBackend::new()
        .compile_program_with_metadata(&program)
        .expect("non-allocating fixture must compile");

    assert!(compiled.gc_root_maps.is_empty());
    assert_eq!(compiled.gc_root_map_manifest(), "CML_GC_ROOT_MAP_V1\n");
    assert_eq!(
        parse_gc_root_map_manifest(&compiled.gc_root_map_manifest()).unwrap(),
        Vec::new()
    );
}

#[test]
fn manifest_parser_fails_closed_on_corrupt_root_metadata() {
    let good = concat!(
        "CML_GC_ROOT_MAP_V1\n",
        "site id=0 label=.Lgc_return_0 allocator=wsm_cons ",
        "kind=runtime-call-structured frame=16 stack=0,8 regs=%rdx,%rsi\n"
    );
    assert_eq!(parse_gc_root_map_manifest(good).unwrap().len(), 1);

    let duplicate = format!("{good}{}", good.lines().nth(1).unwrap()) + "\n";
    assert!(parse_gc_root_map_manifest(&duplicate).is_err());

    let bad_offset = concat!(
        "CML_GC_ROOT_MAP_V1\n",
        "site id=0 label=.Lgc_return_0 allocator=wsm_cons ",
        "kind=runtime-call-structured frame=16 stack=16 regs=%rdx,%rsi\n"
    );
    assert!(parse_gc_root_map_manifest(bad_offset).is_err());

    let bad_register = concat!(
        "CML_GC_ROOT_MAP_V1\n",
        "site id=0 label=.Lgc_return_0 allocator=wsm_cons ",
        "kind=runtime-call-structured frame=16 stack=0 regs=%rax\n"
    );
    assert!(parse_gc_root_map_manifest(bad_register).is_err());

    let wrong_label = concat!(
        "CML_GC_ROOT_MAP_V1\n",
        "site id=0 label=.Lgc_return_9 allocator=wsm_cons ",
        "kind=runtime-call-structured frame=16 stack=0 regs=%rdx\n"
    );
    assert!(parse_gc_root_map_manifest(wrong_label).is_err());

    let wrong_version = good.replacen("CML_GC_ROOT_MAP_V1", "CML_GC_ROOT_MAP_V2", 1);
    assert!(parse_gc_root_map_manifest(&wrong_version).is_err());
}

#[test]
fn quote_bounded_certificates_project_to_machine_readable_wire() {
    let expressions = parser::parse("(quote (A B C))").unwrap();
    let program = lower::lower_program(&expressions).unwrap();

    let compiled = X86FreestandingBackend::new()
        .compile_program_with_metadata(&program)
        .expect("quoted proper list must compile with metadata");

    let quote: Vec<_> = compiled
        .gc_root_maps
        .iter()
        .filter(|record| record.certificate_kind == "quote-bounded")
        .collect();

    assert_eq!(quote.len(), 3);
    assert!(compiled.validate_gc_root_maps());

    for record in quote {
        assert_eq!(record.allocator, "wsm_cons");
        assert_eq!(record.register_roots, vec!["%rdx", "%rsi"]);
        assert_eq!(record.stack_offsets.len(), 1);
        assert!(record.stack_offsets[0] < record.frame_bytes);
        let call_and_label = format!("    call wsm_cons\n{}:", record.return_label);
        assert!(compiled.assembly.contains(&call_and_label));
    }

    let manifest = compiled.gc_root_map_manifest();
    let decoded = parse_gc_root_map_manifest(&manifest).expect("quote manifest must decode");
    assert_eq!(decoded, compiled.gc_root_maps);
    assert_eq!(
        decoded
            .iter()
            .filter(|record| record.certificate_kind == "quote-bounded")
            .count(),
        3
    );
}

#[test]
fn pair_construct_certificates_project_to_machine_readable_wire() {
    // This is intentionally a mechanism-level fixture. Current SENS lowering
    // authorizes PairConstruct through its verified role/export; this test
    // exercises only the CML-owned mechanism projection and GC wire.
    let mut value = Ir::Nil;
    for name in ["D", "C", "B", "A"] {
        value = pair_construct(quoted_symbol(name), value);
    }
    let program = vec![value];

    let compiled = X86FreestandingBackend::new()
        .compile_program_with_metadata(&program)
        .expect("nested verified PairConstruct mechanism fixture must compile");

    let pairs: Vec<_> = compiled
        .gc_root_maps
        .iter()
        .filter(|record| record.certificate_kind == "runtime-call-structured")
        .collect();

    assert_eq!(pairs.len(), 4);
    assert!(compiled.validate_gc_root_maps());

    for record in pairs {
        assert_eq!(record.allocator, "wsm_cons");
        assert_eq!(record.register_roots, vec!["%rdx", "%rsi"]);
        assert!(
            record
                .stack_offsets
                .iter()
                .all(|offset| offset % 8 == 0 && *offset < record.frame_bytes)
        );
        let call_and_label = format!("    call wsm_cons\n{}:", record.return_label);
        assert!(compiled.assembly.contains(&call_and_label));
    }

    let manifest = compiled.gc_root_map_manifest();
    let decoded =
        parse_gc_root_map_manifest(&manifest).expect("PairConstruct manifest must decode");
    assert_eq!(decoded, compiled.gc_root_maps);
    assert_eq!(
        decoded
            .iter()
            .filter(|record| record.certificate_kind == "runtime-call-structured")
            .count(),
        4
    );

    let replay = X86FreestandingBackend::new()
        .compile_program_with_metadata(&program)
        .expect("same PairConstruct fixture must recompile");
    assert_eq!(
        replay.gc_root_map_manifest(),
        manifest,
        "PairConstruct wire projection must be byte-deterministic"
    );
}

#[test]
fn legacy_sid8_list_fixture_is_rejected_before_root_map_projection() {
    let expressions = parser::parse("(list (quote A) (quote B) (quote C) (quote D))").unwrap();
    let program = lower::lower_program(&expressions).unwrap();

    let error = X86FreestandingBackend::new()
        .compile_program_with_metadata(&program)
        .expect_err("legacy SID8 LIST must not bypass current SENS admission");

    assert_eq!(error, CompileError::LegacyIdentityForbidden);
}

fn pinned_compiler_export() -> &'static str {
    static EXPORT: OnceLock<String> = OnceLock::new();
    EXPORT
        .get_or_init(|| {
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            let manifest = root.join("external/sens/Cargo.toml");
            let output = Command::new("cargo")
                .current_dir(root.join("external/sens"))
                .args([
                    "run",
                    "--quiet",
                    "--manifest-path",
                    manifest.to_str().expect("UTF-8 SENS manifest path"),
                    "-p",
                    "xtask",
                    "--",
                    "compiler-export",
                ])
                .output()
                .expect("pinned SENS compiler-export must execute");

            assert!(
                output.status.success(),
                "pinned SENS compiler-export failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).expect("compiler export is UTF-8")
        })
        .as_str()
}

fn count_pair_construct(ir: &Ir) -> usize {
    match ir {
        Ir::Prim { op, args } => {
            usize::from(matches!(
                op,
                PrimOp::CompilerMechanism(RichCompilerMechanismRef::PairConstruct)
            )) + args.iter().map(count_pair_construct).sum::<usize>()
        }
        Ir::App { func, args } => {
            count_pair_construct(func) + args.iter().map(count_pair_construct).sum::<usize>()
        }
        Ir::Lambda { body, .. } | Ir::Def { value: body, .. } => count_pair_construct(body),
        Ir::Cond { branches } => branches
            .iter()
            .map(|(test, body)| count_pair_construct(test) + count_pair_construct(body))
            .sum(),
        Ir::CondMatch { branches } => branches
            .iter()
            .map(|(test, _, body)| count_pair_construct(test) + count_pair_construct(body))
            .sum(),
        Ir::Let { bindings, body } => {
            bindings
                .iter()
                .map(|(_, value)| count_pair_construct(value))
                .sum::<usize>()
                + count_pair_construct(body)
        }
        _ => 0,
    }
}

fn assert_no_legacy_callable(ir: &Ir) {
    match ir {
        Ir::Sid(_) | Ir::Builtin(_) => {
            panic!("verified current SENS source leaked legacy callable IR: {ir:?}")
        }
        Ir::Prim { args, .. } => args.iter().for_each(assert_no_legacy_callable),
        Ir::App { func, args } => {
            assert_no_legacy_callable(func);
            args.iter().for_each(assert_no_legacy_callable);
        }
        Ir::Lambda { body, .. } | Ir::Def { value: body, .. } => assert_no_legacy_callable(body),
        Ir::Cond { branches } => {
            for (test, body) in branches {
                assert_no_legacy_callable(test);
                assert_no_legacy_callable(body);
            }
        }
        Ir::CondMatch { branches } => {
            for (test, _, body) in branches {
                assert_no_legacy_callable(test);
                assert_no_legacy_callable(body);
            }
        }
        Ir::Let { bindings, body } => {
            for (_, value) in bindings {
                assert_no_legacy_callable(value);
            }
            assert_no_legacy_callable(body);
        }
        _ => {}
    }
}

#[test]
fn pinned_sens_pair_construct_source_projects_to_x86_root_map_wire() {
    // Reuse the canonical D3 constructor/selector witness already admitted by
    // the pinned SENS binary reader and SLOT bridge. This test intentionally
    // does NOT hand-build Ir::Prim: role admission must come from the real
    // pinned SENS compiler export consumed by CML's verified registry.
    let source = "10 100 00 10 111 00 10 111 00 000 00 000 01 00 000 01 01";
    let lowered = lower_current_sens_binary_projection(source, pinned_compiler_export())
        .expect("pinned SENS canonical PairConstruct source must lower");

    assert_eq!(
        lowered.authority,
        cml::sens_domain_bridge::pinned_authority().expect("pinned SENS authority")
    );
    assert_eq!(lowered.ir.len(), 1);
    for expression in &lowered.ir {
        assert_no_legacy_callable(expression);
    }
    let pair_count = count_pair_construct(&lowered.ir[0]);
    assert_eq!(
        pair_count, 2,
        "SENS fixture contains two PairConstruct calls"
    );

    let compiled = X86FreestandingBackend::new()
        .compile_program_with_metadata(&lowered.ir)
        .expect("SENS-verified PairConstruct source must compile to x86 metadata");

    let pairs: Vec<_> = compiled
        .gc_root_maps
        .iter()
        .filter(|record| record.certificate_kind == "runtime-call-structured")
        .collect();
    assert_eq!(
        pairs.len(),
        pair_count,
        "each SENS-admitted PairConstruct must have one exact wsm_cons root map"
    );
    assert!(compiled.validate_gc_root_maps());

    for record in pairs {
        assert_eq!(record.allocator, "wsm_cons");
        assert_eq!(record.register_roots, vec!["%rdx", "%rsi"]);
        assert!(
            record.stack_offsets.len() <= 2,
            "WSM wire v1 admits at most two stack roots"
        );
        assert!(
            record
                .stack_offsets
                .iter()
                .all(|offset| offset % 8 == 0 && *offset < record.frame_bytes)
        );
        let call_and_label = format!("    call wsm_cons\n{}:", record.return_label);
        assert!(compiled.assembly.contains(&call_and_label));
    }

    let manifest = compiled.gc_root_map_manifest();
    let decoded =
        parse_gc_root_map_manifest(&manifest).expect("SENS PairConstruct manifest decodes");
    assert_eq!(decoded, compiled.gc_root_maps);
    assert_eq!(
        decoded
            .iter()
            .filter(|record| record.certificate_kind == "runtime-call-structured")
            .count(),
        2
    );
}
