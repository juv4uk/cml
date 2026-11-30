use cml::ir::{Ir, PrimOp};
use cml::sens_current_lowering::lower_current_sens_source;
use cml::{lower, macros::MacroExpander, parser, wasi_backend::WasiBackend};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};
use wasmparser::{Parser, Payload};

struct TempModule(PathBuf);

struct TempDirectory(PathBuf);

impl TempDirectory {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is after Unix epoch")
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("cml-wasi-cli-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).expect("temporary directory is created");
        Self(path)
    }
}

impl Drop for TempDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl TempModule {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is after Unix epoch")
            .as_nanos();
        Self(std::env::temp_dir().join(format!("cml-wasi-{}-{nonce}.wasm", std::process::id())))
    }
}

impl Drop for TempModule {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn pinned_compiler_export() -> &'static str {
    static EXPORT: OnceLock<String> = OnceLock::new();
    EXPORT
        .get_or_init(|| {
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            let manifest = root.join("external/sens/Cargo.toml");
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock after epoch")
                .as_nanos();
            let target = std::env::temp_dir().join(format!(
                "cml-wasi-sens-export-{}-{nonce}",
                std::process::id()
            ));
            let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
            let output = Command::new(cargo)
                .current_dir(root.join("external/sens"))
                .env("CARGO_TARGET_DIR", &target)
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
            let _ = fs::remove_dir_all(&target);
            assert!(
                output.status.success(),
                "pinned SENS compiler-export failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).expect("compiler export is UTF-8")
        })
        .as_str()
}

fn compile_and_run(program: &[Ir], module: &TempModule) -> std::process::Output {
    WasiBackend::new()
        .compile_program(program, &module.0)
        .expect("WASI compiler produces a WebAssembly module");

    let wasm = fs::read(&module.0).expect("compiled WASM module is readable");
    assert!(wasm.starts_with(b"\0asm"), "output is a WebAssembly binary");

    let mut imports = BTreeSet::new();
    let mut exports = BTreeMap::new();
    let mut has_start_section = false;
    for payload in Parser::new(0).parse_all(&wasm) {
        match payload.expect("valid WebAssembly section") {
            Payload::ImportSection(section) => {
                for import in section {
                    let import = import.expect("valid WebAssembly import");
                    imports.insert((import.module.to_owned(), import.name.to_owned()));
                }
            }
            Payload::ExportSection(section) => {
                for export in section {
                    let export = export.expect("valid WebAssembly export");
                    exports.insert(export.name.to_owned(), export.kind);
                }
            }
            Payload::StartSection { .. } => has_start_section = true,
            _ => {}
        }
    }
    assert!(imports.contains(&("wasi_snapshot_preview1".into(), "fd_write".into())));
    assert!(imports.contains(&("wasi_snapshot_preview1".into(), "proc_exit".into())));
    let unexpected: Vec<_> = imports
        .iter()
        .filter(|(module, name)| {
            module != "wasi_snapshot_preview1" || !matches!(name.as_str(), "fd_write" | "proc_exit")
        })
        .collect();
    assert!(
        unexpected.is_empty(),
        "unexpected WASI capability imports {unexpected:?}; full import set: {imports:?}"
    );
    assert_eq!(
        exports,
        BTreeMap::from([
            ("_start".to_owned(), wasmparser::ExternalKind::Func),
            ("memory".to_owned(), wasmparser::ExternalKind::Memory),
        ]),
        "unexpected WebAssembly exports"
    );
    assert!(
        !has_start_section,
        "the WASI command module must not define a WebAssembly Start section"
    );

    let wasmtime = std::env::var_os("WASMTIME").unwrap_or_else(|| "wasmtime".into());
    Command::new(wasmtime)
        .arg("run")
        .arg(&module.0)
        .output()
        .expect("Wasmtime is available on PATH")
}

#[test]
fn wasi_preview1_matches_sens_for_cons_and_full_width_integer() {
    let pair_source = "(cons (quote A) (quote B))";
    let integer_source = "(+ 9223372036854775806 1)";
    let typed_source = "(numeric-buffer-map (lambda (x) (+ x 1)) #i32(1 -2 3))";
    let parsed = parser::parse(&format!("{pair_source}\n{integer_source}\n{typed_source}"))
        .expect("witness source parses");
    let expanded = MacroExpander::new()
        .process(&parsed)
        .expect("witness macro expansion succeeds");
    let program = lower::lower_program(&expanded).expect("witness lowers to shared IR");
    let module = TempModule::new();

    let mut sens_session = sens::Session::default();
    let sens_pair = sens::eval_program(pair_source, &mut sens_session)
        .expect("SENS evaluates the cons witness");
    let sens_integer = sens::eval_program(integer_source, &mut sens_session)
        .expect("SENS evaluates the 64-bit integer witness");
    let sens_typed = sens::eval_program(typed_source, &mut sens_session)
        .expect("SENS evaluates the typed i32 map witness");
    let result = compile_and_run(&program, &module);
    assert!(
        result.status.success(),
        "Wasmtime failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        String::from_utf8(result.stdout).expect("WASI stdout is UTF-8"),
        format!(
            "{}\n{}\n{}\n",
            sens_pair.value, sens_integer.value, sens_typed.value
        ),
        "WASI output must match canonical SENS values"
    );
}

#[test]
fn wasi_preview1_preserves_exact_d1_eq_and_two_field_cond() {
    let source = "(тотожне? (як-є A) (як-є A))\n(за-умовою ((тотожне? (як-є A) (як-є A)) 23) ((тотожне? (як-є A) (як-є B)) 31))";
    let current = lower_current_sens_source(source, pinned_compiler_export())
        .expect("SENS-verified D1 EQ and two-field COND lower to current mechanism IR");
    let module = TempModule::new();
    let result = compile_and_run(&current.ir, &module);

    assert!(
        result.status.success(),
        "Wasmtime failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"#<d1 1>\n23\n");
}

#[test]
fn wasi_cli_compiles_verified_current_sens_source() {
    let source = concat!(
        "(сполучити (як-є A) (як-є B))\n",
        "(за-умовою ((тотожне? (як-є A) (як-є A)) 23) ((тотожне? (як-є A) (як-є B)) 31))\n",
    );
    let directory = TempDirectory::new();
    let source_path = directory.0.join("program.lisp");
    let export_path = directory.0.join("compiler-export.lisp");
    let module_path = directory.0.join("program.wasm");
    fs::write(&source_path, source).expect("SENS source is written");
    fs::write(&export_path, pinned_compiler_export()).expect("verified SENS export is written");

    let compile = Command::new(env!("CARGO_BIN_EXE_cml"))
        .arg("wasi-sens")
        .arg(&source_path)
        .arg(&export_path)
        .arg(&module_path)
        .output()
        .expect("CML CLI starts");
    assert!(
        compile.status.success(),
        "CML SENS-to-WASI compilation failed: {}",
        String::from_utf8_lossy(&compile.stderr)
    );

    let mut session = sens::Session::default();
    let expected = source
        .lines()
        .map(|form| {
            let result = sens::eval_program(form, &mut session)
                .expect("SENS oracle evaluates each source form");
            format!("{}\n", result.value)
        })
        .collect::<String>();
    let wasmtime = std::env::var_os("WASMTIME").unwrap_or_else(|| "wasmtime".into());
    let execution = Command::new(wasmtime)
        .arg("run")
        .arg(&module_path)
        .output()
        .expect("Wasmtime is available on PATH");
    assert!(
        execution.status.success(),
        "Wasmtime failed: {}",
        String::from_utf8_lossy(&execution.stderr)
    );
    assert_eq!(execution.stdout, expected.as_bytes());
}

#[test]
fn current_sens_lowering_checks_exact_integer_source_range() {
    let boundary = lower_current_sens_source("9007199254740992", pinned_compiler_export())
        .expect("the inclusive exact-integer boundary remains admitted");
    assert_eq!(boundary.ir, vec![Ir::Int(9_007_199_254_740_992)]);

    let source = "9007199254740993";
    let lowered = lower_current_sens_source(source, pinned_compiler_export());

    assert!(
        matches!(
            lowered.as_ref(),
            Err(
                cml::sens_current_lowering::CurrentLowerError::UnsupportedLiteral(
                    "exact number outside supported CML integer subset"
                )
            )
        ),
        "integer literal beyond the exact f64 range must be rejected, got {lowered:?}"
    );
}

#[test]
fn wasi_cli_rejects_unadmitted_binary_number_without_writing_module() {
    let directory = TempDirectory::new();
    let source_path = directory.0.join("program.lisp");
    let export_path = directory.0.join("compiler-export.lisp");
    let module_path = directory.0.join("program.wasm");
    fs::write(&source_path, "#b101\n").expect("SENS source is written");
    fs::write(&export_path, pinned_compiler_export()).expect("verified SENS export is written");

    let compile = Command::new(env!("CARGO_BIN_EXE_cml"))
        .arg("wasi-sens")
        .arg(&source_path)
        .arg(&export_path)
        .arg(&module_path)
        .output()
        .expect("CML CLI starts");

    assert!(
        !compile.status.success(),
        "unadmitted source must be rejected"
    );
    assert!(
        String::from_utf8_lossy(&compile.stderr)
            .contains("current SENS nucleus literal is unsupported in CML IR: binary number"),
        "unexpected rejection diagnostic: {}",
        String::from_utf8_lossy(&compile.stderr)
    );
    assert!(
        !module_path.exists(),
        "rejected source must not create a WebAssembly module"
    );
}

#[test]
fn wasi_rejects_unimplemented_ir_before_invoking_a_compiler() {
    for (ir, expected_error) in [
        (Ir::Float(1.5), "unsupported IR variant in C backend: Float"),
        (
            Ir::MachinePrim {
                op: cml::ir::MachineOp::MmioCapability,
                args: Vec::new(),
            },
            "unsupported IR variant in C backend: MachinePrim",
        ),
        (
            Ir::Prim {
                op: PrimOp::Add,
                args: vec![Ir::Int(1), Ir::Int(2)],
            },
            "unsupported IR variant in C backend: Prim",
        ),
        (
            Ir::Buffer(cml::ir::BufferLiteral::F32(Vec::new())),
            "unsupported typed numeric buffer in C backend",
        ),
    ] {
        let module = TempModule::new();
        let error = WasiBackend::new()
            .compile_program(&[ir], &module.0)
            .expect_err("unsupported IR must be rejected before invoking a compiler");

        assert!(error.to_string().contains(expected_error));
        assert!(
            !module.0.exists(),
            "rejected programs must not create output"
        );
    }
}
