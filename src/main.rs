use cml::build::{self, BuildOptions};
use cml::compiler::{CompiledAssembly, Compiler};
use cml::lower;
use cml::macros::MacroExpander;
use cml::parser;
use cml::wasi_backend::WasiBackend;
use cml::x86_freestanding::X86FreestandingBackend;
use std::env;
use std::fs;
use std::path::PathBuf;

fn usage() -> ! {
    eprintln!(
        "Usage:\n  cml <file.lisp>                  emit fpga-lisp assembly\n  cml build <file.lisp> [-o out] [--keep-c]\n                                   COMPILER-01: C backend \u{2192} native executable\n  cml wasi <file.lisp> <output.wasm> compile for wasm32-wasip1\n  cml wasi-sens <source.lisp> <compiler-export.lisp> <output.wasm>\n                                   compile admitted SENS source for wasm32-wasip1\n  cml x86-asm <file.lisp>          emit x86 freestanding assembly\n  cml x86-elf <file.lisp> <output> link x86 freestanding ELF"
    );
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
    }

    // COMPILER-01: cml build <file.lisp> [-o out] [--keep-c]
    if args.get(1).map(|s| s.as_str()) == Some("build") {
        run_build(&args[2..]);
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("wasi-sens") {
        match args.as_slice() {
            [_, _, source, compiler_export, output] => {
                run_wasi_sens(source, compiler_export, output);
                return;
            }
            _ => usage(),
        }
    }

    let (x86_asm, x86_elf, wasi, filename, output) = match args.as_slice() {
        [_, command, filename, output] if command == "wasi" => {
            (false, false, true, filename, Some(output))
        }
        [_, command, filename, output] if command == "x86-elf" => {
            (false, true, false, filename, Some(output))
        }
        [_, command, filename] if command == "x86-asm" => (true, false, false, filename, None),
        [_, filename] => (false, false, false, filename, None),
        _ => usage(),
    };
    let contents = fs::read_to_string(filename).unwrap_or_else(|err| {
        eprintln!("Error reading file {}: {}", filename, err);
        std::process::exit(1);
    });

    let exprs = match parser::parse(&contents) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };
    let exprs = MacroExpander::new().process(&exprs).unwrap_or_else(|err| {
        eprintln!("Macro expansion error: {err}");
        std::process::exit(1);
    });
    let program = lower::lower_program(&exprs).unwrap_or_else(|err| {
        eprintln!("Lowering error: {}", err);
        std::process::exit(1);
    });
    if x86_asm || x86_elf {
        let assembly = X86FreestandingBackend::new()
            .compile_program(&program)
            .unwrap_or_else(|err| {
                eprintln!("x86 freestanding compile error: {err}");
                std::process::exit(1);
            });
        if let Some(output) = output {
            cml::x86_elf::link_x86_elf(&assembly, std::path::Path::new(output))
                .unwrap_or_else(|err| fatal(&err));
        } else {
            print!("{assembly}");
        }
        return;
    }
    if wasi {
        let output = output.expect("WASI target requires an output path");
        WasiBackend::new()
            .compile_program(&program, output)
            .unwrap_or_else(|err| {
                eprintln!("WASI compile error: {err}");
                std::process::exit(1);
            });
        return;
    }
    let mut compiler = Compiler::new();
    let compiled: CompiledAssembly =
        compiler
            .compile_with_symbols(&program)
            .unwrap_or_else(|err| {
                eprintln!("Compile error: {err}");
                std::process::exit(1);
            });

    println!("{}", compiled.assembly);
    if !compiled.symbols.is_empty() {
        println!("; SYMBOL TABLE (id name) — LOADSYM immediates above");
        for (id, name) in &compiled.symbols {
            println!("; SYM {id} {name}");
        }
    }
}

fn run_build(args: &[String]) {
    let mut file: Option<&str> = None;
    let mut output = PathBuf::from("a.out");
    let mut keep_c = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("build: -o requires a path");
                    std::process::exit(1);
                }
                output = PathBuf::from(&args[i]);
            }
            "--keep-c" => keep_c = true,
            "-h" | "--help" => usage(),
            flag if flag.starts_with('-') => {
                eprintln!("build: unknown flag {flag}");
                usage();
            }
            path => {
                if file.is_some() {
                    eprintln!("build: unexpected extra argument {path}");
                    usage();
                }
                file = Some(path);
            }
        }
        i += 1;
    }
    let file = file.unwrap_or_else(|| {
        eprintln!("build: missing <file.lisp>");
        usage();
    });
    let opts = BuildOptions {
        output: output.clone(),
        keep_c,
        c_path: None,
    };
    if let Err(err) = build::build_file(std::path::Path::new(file), &opts) {
        eprintln!("{err}");
        std::process::exit(1);
    }
    eprintln!("wrote {}", output.display());
}

fn run_wasi_sens(source_path: &str, compiler_export_path: &str, output_path: &str) {
    let source = fs::read_to_string(source_path).unwrap_or_else(|err| {
        eprintln!("Error reading SENS source {source_path}: {err}");
        std::process::exit(1);
    });
    let compiler_export = fs::read_to_string(compiler_export_path).unwrap_or_else(|err| {
        eprintln!("Error reading SENS compiler export {compiler_export_path}: {err}");
        std::process::exit(1);
    });
    let lowered = cml::sens_current_lowering::lower_current_sens_source(&source, &compiler_export)
        .unwrap_or_else(|err| {
            eprintln!("SENS source lowering error: {err}");
            std::process::exit(1);
        });

    WasiBackend::new()
        .compile_program(&lowered.ir, output_path)
        .unwrap_or_else(|err| {
            eprintln!("SENS WASI compile error: {err}");
            std::process::exit(1);
        });
}

fn fatal(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(1)
}
