use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::fs;

use wasmparser::{Parser, Payload};

fn main() -> Result<(), Box<dyn Error>> {
    let Some(path) = env::args_os().nth(1) else {
        eprintln!("usage: cml-wasm-imports <module.wasm>");
        std::process::exit(2);
    };
    let wasm = fs::read(path)?;

    for import in collect_imports(&wasm)? {
        println!("{import}");
    }
    Ok(())
}

fn collect_imports(wasm: &[u8]) -> Result<BTreeSet<String>, Box<dyn Error>> {
    if !wasm.starts_with(b"\0asm\x01\0\0\0") {
        return Err("expected a WebAssembly core module (not a component)".into());
    }

    let mut imports = BTreeSet::new();
    for payload in Parser::new(0).parse_all(wasm) {
        if let Payload::ImportSection(section) = payload? {
            for import in section {
                let import = import?;
                imports.insert(format!("{}.{}", import.module, import.name));
            }
        }
    }
    Ok(imports)
}

#[cfg(test)]
mod tests {
    use super::collect_imports;
    use std::collections::BTreeSet;

    #[test]
    fn lists_module_and_field_for_each_import() {
        let mut wasm = b"\0asm\x01\0\0\0".to_vec();
        wasm.extend([1, 4, 1, 0x60, 0, 0]);
        wasm.extend([2, 0x23, 1, 0x16]);
        wasm.extend(b"wasi_snapshot_preview1");
        wasm.push(8);
        wasm.extend(b"fd_write");
        wasm.extend([0, 0]);

        assert_eq!(
            collect_imports(&wasm).unwrap(),
            BTreeSet::from(["wasi_snapshot_preview1.fd_write".to_owned()])
        );
    }

    #[test]
    fn rejects_malformed_wasm() {
        assert!(collect_imports(b"not wasm").is_err());
    }

    #[test]
    fn rejects_component_artifacts_instead_of_reporting_no_imports() {
        assert!(collect_imports(b"\0asm\x0d\0\x01\0").is_err());
    }
}
