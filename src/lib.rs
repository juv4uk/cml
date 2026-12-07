pub mod accelerator;
pub mod ast;
pub mod build;
mod c1_driver_runtime;
pub mod c_backend;
pub mod canon;
pub mod compiler;
pub mod compiler_artifact;
pub mod compiler_mechanism;
pub mod compiler_passes;
pub mod compute;
pub mod core_profile;
pub mod wasi_backend;
// Modern SENS proof-carrying AST/IR types are admitted only on candidate.
// Historical pinned production continues to use its unmodified old modules.
pub mod coverage;
pub mod cpu_profile;
#[cfg(feature = "core1-t5-candidate")]
pub mod current_exact_model;
#[cfg(feature = "core1-t5-candidate")]
pub mod current_exact_optimizer;
pub mod elf64;
pub mod exact_q_rep;
pub mod execution;
// Внутрішній місток: спадковий 8-бітний слот -> точна доменна тотожність.
// Свідомо НЕ pub: коміт 63d8a6b прибрав SID8-подібні містки з публічного API,
// і це рішення лишається чинним. Але модуль мусить компілюватися й тестуватися,
// інакше 32 перевірені відповідності ніхто ніколи не прогонить.
mod execution_scheduler;
mod execution_store;
pub mod fpga_transport;
pub mod fs;
#[cfg(unix)]
pub mod gpu_admission;
pub mod gpu_cuda;
#[cfg(feature = "gpu-cuda")]
pub mod gpu_cuda_runtime;
pub mod gpu_host;
#[cfg(feature = "gpu-wgpu")]
pub mod gpu_wgpu_runtime;
pub mod gpu_wgsl;
pub mod gpu_worker_client;
pub mod ir;
pub mod lisp_asm_vertical;
pub mod lisp_encoder_bridge;
pub mod lower;
pub mod machine_boundary;
pub mod machine_inst;
pub mod machine_substrate;
pub mod macros;
pub mod native_baseline;
pub mod numeric_specialization;
pub mod parser;
pub mod placement;
pub mod pratyahara;
pub mod runtime_abi;
pub mod semantic;
pub mod semantic_export;
pub mod sens_c1_artifact;
pub mod sens_compiler_export;
pub mod sens_current_lowering;
pub mod sens_domain_bridge;
mod sens_legacy_identity;
pub mod sens_rich_bridge;
pub mod sens_compat;
pub mod sens_slot_bridge;
pub mod slot_vm;
pub mod substrate_dispatch;
pub mod upstream_sid_bridge;
pub mod witness_bridge;
pub mod x86_avx2;
pub mod x86_elf;
pub mod x86_freestanding;
pub mod x86_freestanding_metadata;
pub mod x86_inline;
pub mod x86_isel;
pub mod x86_lir;
pub mod x86_opt;
pub mod x86_regalloc;
