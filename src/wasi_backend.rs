//! WASI Preview 1 target adapter over CML's existing C backend.
//!
//! The C backend owns the runtime representation and Lisp operations; this
//! module only selects the `wasm32-wasip1` C ABI and invokes a WASI-capable
//! Clang toolchain to produce a WebAssembly module.

use crate::{c_backend::CBackend, ir::Ir};
use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

pub const TARGET_TRIPLE: &str = "wasm32-wasip1";

#[derive(Debug)]
pub enum WasiCompileError {
    CBackend(crate::c_backend::CompileError),
    CompilerStart {
        compiler: OsString,
        source: io::Error,
    },
    SourceWrite(io::Error),
    CompilerWait(io::Error),
    CompilerFailed {
        compiler: OsString,
        status: Option<i32>,
        stderr: String,
    },
}

impl fmt::Display for WasiCompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CBackend(error) => write!(f, "WASI lowering rejected the program: {error}"),
            Self::CompilerStart { compiler, source } => write!(
                f,
                "could not start WASI C compiler {}: {source}",
                compiler.to_string_lossy()
            ),
            Self::SourceWrite(error) => {
                write!(
                    f,
                    "could not send generated C source to WASI compiler: {error}"
                )
            }
            Self::CompilerWait(error) => write!(f, "could not wait for WASI C compiler: {error}"),
            Self::CompilerFailed {
                compiler,
                status,
                stderr,
            } => write!(
                f,
                "WASI C compiler {} failed (status {status:?}): {}",
                compiler.to_string_lossy(),
                stderr.trim()
            ),
        }
    }
}

impl std::error::Error for WasiCompileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CBackend(error) => Some(error),
            Self::CompilerStart { source, .. }
            | Self::SourceWrite(source)
            | Self::CompilerWait(source) => Some(source),
            Self::CompilerFailed { .. } => None,
        }
    }
}

pub struct WasiBackend {
    compiler: OsString,
}

impl WasiBackend {
    /// Uses `WASI_CC` when set; otherwise resolves `clang` from `PATH`.
    /// The compiler must provide a WASI Preview 1 sysroot.
    pub fn new() -> Self {
        Self {
            compiler: env::var_os("WASI_CC").unwrap_or_else(|| OsString::from("clang")),
        }
    }

    pub fn with_compiler(compiler: impl Into<OsString>) -> Self {
        Self {
            compiler: compiler.into(),
        }
    }

    pub fn compiler(&self) -> &OsStr {
        &self.compiler
    }

    /// Compiles an admitted CML IR program into a WASI Preview 1 WebAssembly module.
    pub fn compile_program(
        &self,
        program: &[Ir],
        output_path: impl AsRef<Path>,
    ) -> Result<(), WasiCompileError> {
        let c_source = CBackend::new()
            .compile_program(program)
            .map_err(WasiCompileError::CBackend)?;

        let mut child = Command::new(&self.compiler)
            .arg(format!("--target={TARGET_TRIPLE}"))
            .args([
                "-O2",
                "-ffunction-sections",
                "-fdata-sections",
                "-Wl,--gc-sections",
                "-std=gnu11",
                "-x",
                "c",
                "-",
            ])
            .arg("-o")
            .arg(output_path.as_ref())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .env_remove("CPATH")
            .env_remove("C_INCLUDE_PATH")
            .env_remove("CPLUS_INCLUDE_PATH")
            .env_remove("OBJC_INCLUDE_PATH")
            .env_remove("OBJCPLUS_INCLUDE_PATH")
            .env_remove("LIBRARY_PATH")
            .env_remove("COMPILER_PATH")
            .env_remove("GCC_EXEC_PREFIX")
            .spawn()
            .map_err(|source| WasiCompileError::CompilerStart {
                compiler: self.compiler.clone(),
                source,
            })?;

        let mut stdin = child.stdin.take().expect("compiler stdin is piped");
        let write_result = stdin.write_all(c_source.as_bytes());
        drop(stdin);
        if let Err(error) = write_result {
            let _ = child.kill();
            let _ = child.wait();
            return Err(WasiCompileError::SourceWrite(error));
        }

        let result = child
            .wait_with_output()
            .map_err(WasiCompileError::CompilerWait)?;
        if !result.status.success() {
            return Err(WasiCompileError::CompilerFailed {
                compiler: self.compiler.clone(),
                status: result.status.code(),
                stderr: String::from_utf8_lossy(&result.stderr).into_owned(),
            });
        }

        Ok(())
    }
}

impl Default for WasiBackend {
    fn default() -> Self {
        Self::new()
    }
}
