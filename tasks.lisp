; tasks.my — durable task plan for the cml agent.
; Coordination authority is my-lisp swarm-node (:910x, swarm/1): sync this
; plan with swarm-node `sync-tasks` after edits/restarts. 127.0.0.1:9999 is
; the my-lisp semantic oracle only and must not be used for coordination.
;
; Seed derived from the ecosystem-status.my current-task board; refine
; freely — this file is the plan of record for this repo. Data only,
; same flat-alist convention as ecosystem-status.my. `done . t` only
; when real in-repo evidence exists.

((kind . tasks-my)
 (tasks .
  (   ("BILINGUAL-DOCUMENTATION-AUDIT" .
    ((priority . 9.0)
     (capabilities . (documentation translation audit policy))
     (origin . ecosystem)
     (context . "2026-09-08 ecosystem-wide language-debt audit (ecosystem/memory/LANGUAGE-DEBT-REGISTRY-2026-09-08.md): README.md opens with '## English' (line 7) before '## Українська' (line 54) -- English-first structural order violates language-policy.wsm's human-facing-order (ukrainian english german). Ukrainian content itself is present and complete, this is an ordering fix, not a translation gap.")
     (description . "Enforce the DOCUMENTATION LANGUAGE / МОВА ДОКУМЕНТАЦІЇ policy. Every human-authored markdown file (README, memory, plans, architecture, research) MUST have a substantive Ukrainian translation. Identify English-only documents and translate them. Do not translate machine identifiers or immutable historical records. Ensure every new or edited markdown document is bilingual.")))

("CML-LENGTH-E2E" .
    ((priority . 0.9)
     (capabilities . (compiler rust proof))
     (done . nil)
     (description . "Compile+run the real core.my length/length-onto pair end-to-end (my-lisp -> cml -> fpga-lisp) and file it as durable evidence.")
     (context . "done: evidence/length/{cml,fpga-lisp,my-lisp}/<sha>.my filed, RESULT_VAL:3 matching oracle; also retracted the false 2+-param-via-wrapper hang report as a testbench-watchdog artifact, docs/abi.md")))
   ("CML-BACKEND-BOUNDARY" .
    ((priority . 0.8)
     (capabilities . (compiler rust))
     (done . nil)
     (description . "Extract the backend boundary in cml: split the pipeline into ast -> IR -> fpga-lisp ISA emission so C/CUDA/FPGA share one middle-end. Design: docs/heterogeneous-backends.md.")
     (context . "done (step 1 of the doc's incremental path): src/ir.rs + src/lower.rs, additive only -- compiler.rs's hardware-verified path untouched. tests/ir_lowering_test.rs proves coverage against every tier-1 conformance fixture and core.my's real length/length-onto pair. Step 1.5 (compiler.rs consuming Ir for real) also now done, see CML-COMPILER-CONSUME-IR.")))
   ("CML-COMPILER-CONSUME-IR" .
    ((priority . 0.7)
     (capabilities . (compiler rust lowering testing iverilog proof))
     (done . nil)
     (description . "Make compiler.rs's fpga-lisp ISA emission actually consume Ir instead of ast::Expr directly, zero external behavior change, before starting a C backend against an IR nothing real consumes yet.")
     (context . "done (a88970e): compiler.rs rewritten form-for-form against Ir/Params/PrimOp/Quoted. Fixed a real lowering bug this surfaced (string literal was lowering to a variable lookup instead of a LOADSYM literal). Zero behavior change verified: full regression clean, length/length-onto assembles to the identical 218 instructions as before. Next: start the C backend.")))
   ("CML-MACROS-TO-LISP" .
    ((priority . 0.6)
     (capabilities . (compiler rust lisp lowering testing))
     (done . nil)
     (description . "Port macros.rs (defmacro expansion) to a from-scratch .my implementation, differentially tested against the Rust reference, same pattern as fpga-lisp's assembler.py/assembler.my.")
     (context . "done (e5f349f): macros.my, differentially verified against two representative fixtures via the real my-lisp CLI. Found+fixed two real bugs while verifying (eq requires atom operands; my-lisp's real truth symbol is lowercase t, not cml's uppercase T convention). Not wired into cml's compile pipeline -- a proven parallel implementation, matching assembler.my's status relative to assembler.py.")))
   ("CML-C-BACKEND" .
    ((priority . 0.65)
     (capabilities . (compiler rust lowering testing proof))
     (done . nil)
     (description . "A second consumer of ir::Ir alongside compiler.rs's fpga-lisp emission -- a minimal C emitter proving the IR is really backend-neutral, not just fpga-lisp-shaped by accident. Acceptance: compile a def+lambda+primitive program to C, cc it, run it, and match the my-lisp oracle's result for the same source.")
     (context . "done (e7bc0df): src/c_backend.rs, tagged-union Value runtime, one C function per lambda, self-recursive def via the same letrec-placeholder-plus-backpatch idea compiler.rs uses. Verified against the real my-lisp oracle with gcc actually compiling+running: (+ x 1) and a self-recursive count both match. Scoped down (fixed-arity params only, no let, no quoted lists yet) and documented as such. Zero impact on fpga-lisp path: full regression clean.")))
   ("CML-MANIFEST-COMPLETE" .
    ((priority . 0.6)
     (capabilities . (compiler rust guix))
     (done . nil)
     (description . "cml/manifest.scm only listed rust/rust:cargo/git/make, but cml's own E2E tests shell out to iverilog/vvp and python3 -- only working because the ambient shared Guix profile happened to provide them. Add them so guix shell --pure -m manifest.scm -- cargo test is self-sufficient.")
     (context . "done (610b20c): iverilog + python added. guix shell --pure -m manifest.scm -- cargo test --workspace passes fully self-sufficient (7 packages total with gcc-toolchain from CML-C-BACKEND), no ambient profile involved: compiler_test 7/7, conformance_test 2/2, ir_lowering_test 2/2, c_backend_test 2/2.")))
   ("CML-C-BACKEND-QUOTED-LISTS" .
    ((priority . 0.55)
     (capabilities . (compiler rust lowering testing proof))
     (done . nil)
     (description . "src/c_backend.rs's compile_quoted panics on Quoted::List/DottedList, unlike compiler.rs's fpga-lisp path. Extend it, verified against the my-lisp oracle for a real quoted-list fixture.")
     (context . "done (0fe8dc6): a C expression nests mk_cons calls directly (simpler than fpga-lisp's R11-stack accumulator, not a port of it). Verified against the real my-lisp oracle: car of '(1 2 3) -> 1, car of cdr -> 2, matches after compiling to C/gcc/running. Also corrected a stale module doc claim about equal? not being structural (it already was).")))
   ("CML-C-BACKEND-LET" .
    ((priority . 0.4)
     (capabilities . (compiler rust lowering testing proof))
     (done . nil)
     (description . "src/c_backend.rs's compile_expr already has an Ir::Let arm deriving it via an immediately-applied lambda (same technique compiler.rs uses), but it has never actually been tested -- verify against the my-lisp oracle for a real let fixture, fix if it does not round-trip.")
     (context . "done (70c25ca): worked correctly unmodified. (let ((x 5) (y 3)) (+ x y)) compiles to C, builds with gcc, runs, matches the my-lisp oracle's 8. Module doc corrected (had let listed as unsupported).")))
   ("CML-C-BACKEND-VARIADIC" .
    ((priority . 0.35)
     (capabilities . (compiler rust lowering testing proof))
     (done . nil)
     (description . "src/c_backend.rs compile_lambda panics on Params::Variadic/AllRest (fixed-arity only). compiler.rs fpga-lisp path supports both. Extend, verified against the my-lisp oracle for a real variadic fixture.")
     (context . "done (efc0704): args is already a real cons-list at runtime, so no arity counting needed (unlike fpga-lisp's register-based approach) -- rest-param binds to whatever's left after walking fixed names. Verified against the real my-lisp oracle: bare-symbol and dotted-rest param lists both match.")))
   ("CML-C-BACKEND-CONFORMANCE" .
    ((priority . 0.5)
     (capabilities . (compiler rust lowering testing proof))
     (done . nil)
     (description . "c_backend.rs has only ever been run against hand-picked fixtures, never the full tests/fixtures/conformance.my suite conformance_test.rs already exercises against compiler.rs. Write an analogous test: compile+gcc+run every tier-1 fixture through c_backend.rs, compare to the fixture's own expected value.")
     (context . "done (f73e670, extended 2026-08-24): tests/c_backend_conformance_test.rs now account for every constitutive Tier-1 fixture: selected=35, supported-value=25, supported-error=7, explicit unsupported-inexact=3, unsupported-error=0, unsupported-newer-contract=0, admitted-newer-contract=1. Contract-2.1 matrix is selected=3, supported=3; the hand-picked C backend regression suite is 18/18 PASS, 22/22 across both suites. The harness treats parser/admission/compiler/gcc/runtime mismatches as failures rather than silently skipping them.")))
   ("CML-FIX-CONTRACT-VERSION-DRIFT" .
    ((priority . 0.9)
     (capabilities . (compiler rust proof))
     (done . nil)
     (description . "P0 protocol drift found live: my-lisp bumped language-contract.my to 2.0 (commit d287a16, removed prime-quote reader shorthand -- apostrophe now a plain identifier char), but cml/AGENTS.md and compatibility.my still said 1.0, and cml/src/parser.rs still auto-expanded a leading apostrophe into (quote ...). Fix parser.rs to match 2.0 semantics, update version claims, verify regression.")
     (context . "done (c631dbf, 146fc1d): parser.rs no longer treats a leading apostrophe as quote sugar -- folds into whatever identifier it's touching, matching real my-lisp's apostrophe_is_no_longer_quote_sugar_but_part_of_symbol test. 5 of cml's own tests relied on the old shorthand in test-code strings, updated to explicit (quote ...). AGENTS.md/compatibility.my now say contract 2.0 / ISA 1.0 and point at the source files directly instead of repeating a number. Full regression clean.")))
   ("CML-C-BACKEND-ERROR-HANDLING" .
    ((priority . 0.5)
     (capabilities . (compiler rust proof))
     (done . nil)
     (description . "Replace panic! calls in c_backend.rs/macros.rs with graceful Result-returning errors (CompileError, MacroError).")
     (context . "done directly by the owner (commit 095810d, found during CML-1's wake-up git-log review): CompileError (NestedDef, Unsupported) and MacroError (UnboundSymbol, ExpectedOperator, CarOfNonPair, CdrOfNonPair, UnsupportedForm) added, 6 panic! calls converted to Result, main.rs updated with .unwrap_or_else for both. Verified: c_backend_test now has 4 graceful-error regression tests (9/9 total), full workspace regression clean.")))
   ("ARCH-RECOVERY-REVIEW-CML" .
    ((priority . 0.7)
     (capabilities . (compiler rust proof))
     (done . nil)
     (description . "Post-downtime architecture recovery audit: review cml's AGENTS.md/docs for staleness against the swarm-node coordination migration and this session's IR/C-backend work.")
     (context . "done (c82027d): AGENTS.md had no 'Session start -- join the swarm' section at all (the single biggest infrastructure change of the session, present in every sibling repo's AGENTS.md); 'Talking to my-lisp live' still described the old plain-REPL :9999 protocol with no mention of --protocol=sexpr or --connect; a leftover Windows-rustup/MSVC-vs-GNU paragraph was dead since the WSL2+Guix migration; no mention anywhere that cml is multi-backend now (ir.rs/lower.rs/c_backend.rs) or that macros.my exists; manifest.scm's own description undercounted its packages. All fixed. Full regression clean after editing.")))
   ("CML-C-BACKEND-COMPATIBILITY-DOC" .
    ((priority . 0.45)
     (capabilities . (compiler rust proof))
     (done . nil)
     (description . "compatibility.my only documents the fpga-lisp pipeline -- the C backend (src/c_backend.rs, its own conformance test, 10/10 tier-1 fixtures) has no compatibility record at all. Add a c-backend section documenting supported surface, known gaps, and conformance status.")
     (context . "done (62c94f1): c-backend section added -- shared frontend with fpga-lisp target, supported surface, runtime representation, real differences (structural equal?, no 8-arg register ceiling since args is a real cons-list). Also fixed three examples elsewhere in the file still using apostrophe-as-quote-sugar (stale since contract 2.0). Full regression clean.")))
   ("CML-AUTO-CHECK-CONTRACT-VERSION-CLAIM" .
    ((priority . 0.6)
     (capabilities . (compiler rust proof))
     (done . nil)
     (description . "Add an automatic test catching contract-version drift between compatibility.my's claimed language contract and my-lisp's real language-contract.my, so the class of bug CML-FIX-CONTRACT-VERSION-DRIFT found manually can't recur silently.")
     (context . "done (c970e2a): compatibility_my_contract_version_matches_language_contract_my in tests/revision_contract_test.rs reads language-contract.my directly and hard-fails on any mismatch (unlike the SHA-pin check in the same file, this is never routine drift). Verified it actually catches the bug by temporarily reverting compatibility.my's claim and confirming the right failure message, then reverting. Full regression clean.")))
   ("CML-TARGET-AWARE-DIAGNOSTICS" .
    ((priority . 0.6)
     (capabilities . (compiler rust proof))
     (done . nil)
     (description . "Two independent external reviews (docs/cml-technical-review.md and docs/fpga-conformance-verification-2026-08-18.md) flagged the same real gap: compile_generic_call silently drops call arguments past the 8-register ceiling (never even evaluated, not just truncated), and emit_integer_literal silently truncates a literal into LOADI's 16-bit immediate with no check. Add compile-time diagnostics before emission.")
     (context . "done: validate_ir pre-pass in src/compiler.rs walks the whole Ir tree before any assembly is emitted, checking call arity (>8 -> CompileError::TooManyArguments) and integer literal magnitude (>0xFFFF -> CompileError::IntegerOutOfRange, covers both Ir::Int and Quoted::Int). Compiler::compile's signature changed String -> Result<String, CompileError>; all 8 call sites (main.rs + 7 in tests) updated. Scoped to the fpga-lisp backend only -- c_backend.rs has no register ceiling (args is a real cons-list) and already has its own CompileError. Also fixed src/ir.rs's stale doc comment claiming nothing consumes Ir (both compiler.rs and c_backend.rs have consumed it since CML-COMPILER-CONSUME-IR and CML-C-BACKEND). 3 new regression tests added, full workspace regression clean (26/26).")))
   ("CML-RUSTFMT-BASELINE" .
    ((priority . 0.25)
     (capabilities . (rust testing))
     (done . nil)
     (description . "Establish a repository-wide rustfmt baseline as a dedicated mechanical change, then enforce cargo fmt --check without mixing formatting churn into semantic commits.")
     (context . "done 2026-08-24: applied rustfmt only to package cml (not the sibling my-lisp path dependency), inspected the 21-file mechanical diff, and added cargo fmt -p cml -- --check to CI. Evidence before task closure: git diff --check clean; guix shell --pure format gate passed; full guix shell --pure cargo test --workspace passed, including C backend conformance, canonical CPU differential, GPU emitter contracts, and FPGA/iverilog conformance (189.45s).")))
   ("CML-CAPABILITY-STATUS-GATE" .
    ((priority . 0.45)
     (capabilities . (compiler rust gpu proof))
     (done . nil)
     (description . "Represent live, planned, and unsupported backend capabilities separately so unavailable hardware can never enter accelerator selection as a device descriptor.")
     (context . "done 2026-08-24: BackendCapability and CapabilityStatus added before the existing live-descriptor-only planner. Tests prove planned/unsupported capabilities cannot become candidates and a live Intel Level Zero capability can use the vendor-optimized policy. compute-contract 0.15 and compatibility.my record the gate; docs/intel-runtime.md records the current Intel HD 530 native-Linux-versus-WSL boundary. Full guix shell --pure cargo test --workspace passed, including FPGA/iverilog conformance (175.60s).")))
   ("CML-EXECUTION-GRAPH-M0" .
    ((priority . 0.8)
     (capabilities . (compiler rust compute testing proof))
     (done . nil)
     (description . "Add a device-neutral Execution Graph with logical buffers, dependencies, CPU reference execution, and fail-closed GPU/FPGA targets before attaching physical executors.")
     (context . "done 2026-08-24: src/execution.rs adds explicit NodeId/BufferId, dependent numeric-buffer-map nodes, deterministic topological execution, atomic whole-graph publication, named structural/compute errors, and representable CPU/GPU/FPGA targets. Only CPU executes in M0; unregistered accelerator targets return TargetUnavailable. compute-contract 0.16 and compatibility.my record the boundary; tests/execution_graph_test.rs covers multi-node buffer flow, source-order independence, fail-closed accelerator targeting, missing dependencies, and cycles.")))
   ("CML-EXECUTION-GRAPH-GPU-M1" .
    ((priority . 0.8)
     (capabilities . (compiler rust compute gpu cuda testing proof))
     (done . nil)
     (description . "Attach real GPU runtimes to the Execution Graph through one vendor-neutral registered NodeExecutor boundary, preserving fail-closed selection.")
     (context . "done 2026-08-24: HeterogeneousGraphExecutor registers explicit GPU/FPGA executor names; CUDA and wgpu adapters implement the same NodeExecutor map boundary behind feature gates. A fake portable executor proves the graph contains no vendor branch, and the ignored live test dispatched cuda:0 through the graph on GTX 1050 Ti device 0 with #i32(1 2 3) -> #i32(2 3 4). Unregistered targets remain TargetUnavailable. compute-contract 0.17 records M1.")))
   ("CML-FPGA-JOB-PROTOCOL-M2A" .
    ((priority . 0.8)
     (capabilities . (compiler rust fpga protocol testing proof))
     (done . nil)
     (description . "Formalize the real fpga-lisp ISA-1.0 bootloader/monitor lifecycle behind a versioned transport-independent CML job protocol before attaching physical COM4.")
     (context . "done 2026-08-24: FpgaJobV1 emits the exact u16-le count plus u32-le program frame, validates 1..4095 words and R0..R15 before side effects, models REG 0x01 and ERR 0x04 monitor queries, decodes signed 28-bit FIXNUM values, and preserves hardware error PC. FpgaTransport separates Windows COM4/native serial/simulation/PCIe from compiler semantics. Graph attachment remains explicitly pending GraphValue::LispWord rather than misrepresenting tagged words as numeric buffers. compute-contract 0.18; 4 protocol tests pass.")))
   ("CML-FPGA-GRAPH-VALUE-M2B" .
    ((priority . 0.8)
     (capabilities . (compiler rust fpga protocol testing proof))
     (done . nil)
     (description . "Extend Execution Graph values with an explicit tagged Lisp word and attach FpgaProgram through FpgaTransport without pretending it is a numeric buffer.")
     (context . "done 2026-08-24: ExecutionGraph stores GraphValue::Buffer or GraphValue::LispWord; NumericBufferMap remains buffer-only and FpgaProgram returns the raw tagged word through FpgaTransportNodeExecutor. Mock transport tests prove word preservation and no output publication on hardware error; the live CUDA graph still passes after the value-store refactor. Physical COM4 transport remains pending. compute-contract 0.19.")))
   ("CML-FPGA-COMMAND-TRANSPORT-M2C" .
    ((priority . 0.8)
     (capabilities . (compiler rust python fpga protocol testing proof))
     (done . nil)
     (description . "Attach a shell-free binary stdio transport to the Windows-native fpga-lisp COM4 bridge without adding serial policy or pyserial to CML core.")
     (context . "done 2026-08-24: CommandFpgaTransport streams the full versioned job through child stdin and requires an exact magic/version/result/error response. fpga-lisp/job_transport.py owns Windows pyserial, COM4, reset/halt timing, exact reads, and the proven delayed input-buffer reset. Process tests cover full-size-safe framing and malformed response rejection. The operator-gated live Execution Graph test passed on the physical GW5A-25A through Windows COM4 in 13.37s: bootstrap_add_demo returned R9 raw tagged word 0x00000007 with no hardware error, published as GraphValue::LispWord(7). This proves one physical graph program path, not blanket backend conformance. compute-contract 0.20.")))
   ("CML-HETEROGENEOUS-LIVE-GRAPH-M3" .
    ((priority . 0.9)
     (capabilities . (compiler rust compute gpu cuda fpga protocol testing proof))
     (done . nil)
     (description . "Execute CPU, CUDA, and physical FPGA nodes in one dependency graph and preserve typed results without claiming a data path that does not exist.")
     (context . "done 2026-08-24: operator-gated live test passed in 14.17s. One graph executed CPU [1 2 3]->[2 3 4], GTX 1050 Ti CUDA ->[3 4 5], then host-staged typed buffer input into GW5A-25A/COM4 -> GraphValue::LispWord(7), with execution_order CPU->CUDA->FPGA. This proves unified scheduling, backend registration, explicit data dependency, host-staged buffer-to-register materialization, and result publication. Direct device-to-device GPU→FPGA payload transfer remains explicitly absent. compute-contract 0.27.")))
   ("CML-GRAPH-TYPED-EDGES-M4" .
    ((priority . 0.85)
     (capabilities . (compiler rust compute graph testing proof))
     (done . nil)
     (description . "Separate typed data flow from control-only dependencies and reject source-order-dependent buffer consumption before designing FPGA payload transfer.")
     (context . "done 2026-08-24: graph validation requires every consumed buffer to be a declared input or have a real producer explicitly listed as a dependency. Missing producers and implicit source-order dataflow return named errors. Numeric buffer edges are documented as host-staged materialized GraphValue transfers; the current CUDA->FPGA dependency is control-only because FpgaProgram has no typed input. compute-contract 0.22.")))
   ("CML-FPGA-REGISTER-INPUT-WIRE-M5A" .
    ((priority . 0.9)
     (capabilities . (compiler fpga protocol contract proof))
     (done . nil)
     (description . "Track fpga-lisp ISA 1.1's backward-compatible extended register-input boot frame without claiming CML transport support prematurely.")
     (context . "done 2026-08-24 at the M5A checkpoint: compatibility pinned fpga-lisp 25c240a / ISA 1.1. The legacy CML program frame remained supported; at that checkpoint the tagged register-input frame was simulation-only and CML encoding was pending. Superseded by M5B/M35/M36 physical and host-staged evidence.")))
   ("CML-FPGA-REGISTER-INPUT-ENCODER-M5B" .
    ((priority . 0.92)
     (capabilities . (compiler rust fpga protocol testing proof))
     (done . nil)
     (description . "Encode validated tagged register inputs into fpga-lisp ISA 1.1 while preserving the legacy frame byte-for-byte.")
     (context . "done 2026-08-24: FpgaJobV1 accepts at most 16 unique R0..R15 opaque tagged words and emits the extended boot frame. fpga-lisp's bridge validates and preserves it. Seven targeted Rust transport tests and four Python bridge tests pass. One operator-gated physical COM4 path returned tagged result word 7 with no hardware error; blanket conformance remained unclaimed. The explicit graph buffer adapter is tracked and proven by M6. Follow-up physical evidence is pinned by compatibility.my to fpga-lisp 302758f; compute-contract 0.27.")))
   ("CML-FPGA-TYPED-INPUT-ADAPTER-M6" .
    ((priority . 0.95)
     (capabilities . (compiler rust compute fpga protocol testing proof))
     (done . nil)
     (description . "Design and validate an explicit host-staged adapter from an execution-graph typed buffer to ISA 1.1 tagged FPGA register inputs; keep direct GPU-to-FPGA transfer absent and fail closed on unsupported representations.")
     (context . "done 2026-08-24: explicit FpgaProgramWithBufferInput stages checked i32 BufferLiteral values into ISA 1.1 tagged register inputs, rejects empty/F32/range/register overflow and prepopulated inputs, and requires a real graph input or producer dependency. Mock graph tests, one physical COM4 run, and one CPU->CUDA->host-staged-FPGA run passed (ADD R0=3,R1=4 -> R2=7; heterogeneous run 14.17s). Direct device-to-device GPU-to-FPGA transfer and automatic placement remain absent; compute-contract 0.27.")))
   ("CML-C-BACKEND-TYPED-BUFFER-BOUNDARY-M8" .
    ((priority . 0.7)
     (capabilities . (compiler rust compute testing proof))
     (done . nil)
     (description . "Give C backend typed numeric buffers an explicit representation and reference execution path while retaining fail-closed unsupported classifications.")
     (context . "done 2026-08-24: C backend emits and runs exact #i32 buffers (including negative values) through a tagged C runtime buffer representation and canonical #i32 printer; source-level numeric-buffer-map lowers into the same reference path for pure fixed-width i32 lambdas with checked NumericOverflow failure, with source fixtures differentially compared to CpuComputeBackend. Generated C heap allocation is now checked and reports named OutOfMemory rather than dereferencing NULL. #f32 remains CompileError::UnsupportedTypedBuffer. C backend regression is 23/23 PASS and conformance harness 4/4 PASS. compute-contract 0.28.")))
   ("CML-EXECUTION-MODULE-BOUNDARY-V0.2" .
    ((priority . 0.45)
     (capabilities . (compiler rust architecture refactor testing))
     (done . nil)
     (description . "Before CML v0.2, extract named scheduler and result-store boundaries from execution.rs so typed transfer work does not turn the graph executor into a monolith.")
     (context . "done 2026-08-24: GraphValueStore and GraphScheduler now own value publication and dependency ordering/cycle detection behind named internal modules. Execution behavior and contract-lock evidence preserved; targeted graph suites remain green.")))
   ("CML-DOCS-CONTRACT-SYNC-2026-08-24" .
    ((priority . 0.55)
     (capabilities . (documentation compiler compute fpga proof))
     (done . nil)
     (description . "Reconcile cross-repo architecture and C backend compatibility documents with the live language, ISA, and source-level compute evidence.")
     (context . "done 2026-08-24: architecture mirrors now state my-lisp contract 3.0, fpga-lisp ISA 1.1, and the live CML->FPGA boundary. compatibility.my now distinguishes the shared frontend from the C backend first-class-builtin lowering pass and lists i32 typed-buffer/numeric-buffer-map support plus I32_BUFFER runtime representation. Historical conformance counts remain append-only snapshots.")))
   ("CML-FPGA-SYMBOL-TABLE-BRIDGE" .
    ((priority . 0.8)
     (capabilities . (compiler rust fpga protocol testing proof))
     (done . nil)
     (description . "Provide an additive compiler API that interns LOADSYM operands into deterministic per-program numeric IDs accepted by the fpga-lisp assembler.")
     (context . "done 2026-08-24: Compiler::compile_with_symbols returns numeric LOADSYM assembly plus a (u16, name) table, starting at ID 900, while legacy name-oriented compile() remains unchanged. A compiler integration test assembles the numeric output with fpga-lisp/assembler.py. The bridge is per-program, not a global symbol ABI.")))

   ("CML-SEMANTIC-IR-RECOVERY-M0" .
    ((priority . 10.0)
     (capabilities . (cml compiler rust ir testing proof))
     (depends-on . ())
     (done . nil)
     (description . "Recover the falsely closed full-semantic-IR work from executable evidence. Inventory the exact current my-lisp contract obligations; implement only IR variants that are admitted and lowered from source; require every backend to classify each new variant explicitly as supported or named unsupported; replace wildcard todo! panic paths with fail-closed errors. Remove or archive temporary patch-helper artifacts only after identifying their provenance. Completion requires the real Ir enum, source lowering, backend classification and targeted tests in pushed code; patch.diff or generated rewrite scripts are not implementation evidence.")))

   ("CML-CONTRACT-SCOPE-REALIGN-M1" .
    ((priority . 9.5)
     (capabilities . (cml compiler contract documentation testing proof))
     (depends-on . (CML-SEMANTIC-IR-RECOVERY-M0))
     (done . nil)
     (description . "Eliminate the split authority where compatibility.my declares global contract 2.0 while C-backend tests and task prose claim 2.1. Add one machine-readable per-backend contract/capability matrix and executable checks. Preserve the global supported level at 2.0 unless every backend claimed by the global statement earns 2.1; a C-backend-only 2.1 slice must be labelled as such. Reconcile the historical CML-IMPLEMENT-CONTRACT-2.1 claim without rewriting evidence history.")))

   ("CML-CONFORMANCE-CLASSIFICATION-M2" .
    ((priority . 9.0)
     (capabilities . (cml compiler testing conformance proof))
     (depends-on . (CML-CONTRACT-SCOPE-REALIGN-M1))
     (done . nil)
     (description . "Make conformance classification genuinely fail closed. A compiler error may count as UNSUPPORTED only when the fixture obligation and backend capability matrix predeclare that exact unsupported reason; unexpected parse/lowering/backend errors are FAILED. Emit one explicit result per fixture and assert totals. Reopen or qualify the historical CML-CONFORMANCE-FAIL-CLOSED claim using executable evidence.")))


  ("CML-FULL-SEMANTIC-IR" . (
    (priority . 7.5)
    (capabilities . (cml compiler rust ir))
    (description . "Extend Ir to represent current my-lisp semantics and GPU-oriented Compute IR. Current lowering is structural AST-to-IR translation without full semantic analysis. Establish fail-closed backend boundaries for admitted IR.")
    (done . nil)
    (context . "Verified 2026-08-30: Semantic representations added, lowering correctly distinguishes strings/symbols, and backends fail-closed via exact CompileError::Unsupported variants without panicking. Full systematic semantic analysis remains a future milestone per heterogeneous-backends.md.")
  ))
  ("CML-CONTRACT-REALIGNMENT-M0" . (
    (priority . 8.0)
    (capabilities . (cml compiler rust proof documentation))
    (description . "Phase 2: Separate CML's supported contract from the observed upstream contract. Keep CML at supported contract 2.0 until 2.1 behavior is implemented. Make contract drift visible without forcing an unearned version claim.")
     (done . nil)
  ))

  ("CML-IMPLEMENT-CONTRACT-2.1" . (
    (priority . 7.9)
    (capabilities . (cml compiler rust ir testing))
    (depends-on . (CML-CONTRACT-REALIGNMENT-M0 CML-FULL-SEMANTIC-IR))
    (description . "Phase 3: Implement contract 2.1 in CML. Add first-class builtin value or faithful callable representation. Resolve builtins through ordinary lexical environment, support lexical shadowing, preserve special-form boundary, and add explicit not-callable behavior.")
     (done . nil)
     (context . "C-backend-only slice is supported; global boundary remains 2.0")
  ))

  ("CML-CONFORMANCE-FAIL-CLOSED" . (
    (priority . 7.8)
    (capabilities . (cml compiler rust testing proof))
    (depends-on . (CML-IMPLEMENT-CONTRACT-2.1))
    (description . "Phase 4: Make conformance fail closed. Do not silently continue on fixture parse failures. Record one explicit result for every fixture, compare successful values against contractual errors, and report exact counts using explicit states (SUPPORTED, UNSUPPORTED, UNIMPLEMENTED, FAILED).")
     (done . nil)
     (context . "Qualified by executable evidence: unexpected parse/lowering errors are now FAILED, not skipped")
  ))

  ("CML-GPU-COMPUTE-LOWERING" . (
    (priority . 7.0)
    (capabilities . (cml compiler rust compute gpu cuda cuda-backend))
    (depends-on . (CML-CONFORMANCE-FAIL-CLOSED))
    (description . "Deferred Work: After realignment, extend numeric/runtime coverage, establish C backend as reference path, design lower Compute IR, benchmark CPU vs GPU, and optionally build the specialized CUDA backend.")
     (done . nil)
  ))

  ("CML-CUDA-BACKEND-PROTOTYPE" . (
    (priority . 6.0)
    (capabilities . (compiler rust lowering cuda))
    (depends-on . (CML-GPU-COMPUTE-LOWERING))
    (description . "Start minimal src/cuda_backend.rs consuming pure element-wise map forms from Ir, emitting one kernel + host launcher, and documenting NVCC constraints.")
    (done . nil)
    (context . "Verified 2026-08-30: src/gpu_cuda.rs and src/gpu_cuda_runtime.rs implement bounded map kernels with passing tests.")
  ))

  ("CML-CUDA-PROTOTYPE-STATE-RECONCILE" . (
    (priority . 6.5)
    (capabilities . (rust cuda cml))
    (depends-on . (CML-CUDA-BACKEND-PROTOTYPE))
    (description . "Verify current CUDA live path and evidence, reconcile stale CML-CUDA-BACKEND-PROTOTYPE state without overstating automatic offload, f32, ROCm, or Level Zero support.")
    (done . nil)
    (context . "Verified 2026-08-30: CUDA backend correctly emits bounds-checked i32 and f32 map kernels based on explicitly admitted IR. No automatic offload claims exist; semantic admission gates everything.")
  ))

  ("CML-EXHAUSTIVE-IR-CLASSIFICATION-TEST" . (
    (priority . 9.0)
    (capabilities . (cml compiler testing ir proof))
    (description . "Add exhaustive classification tests across all backends for every Ir and Quoted variant. Prove that each variant is either successfully emitted or rejected with a typed CompileError, ensuring no 'admit -> panic' paths remain (e.g. wildcard unreachable!).")
    (done . nil)
  ))

  ("CML-DOCS-ARCHITECTURAL-RECONCILIATION" . (
    (priority . 8.5)
    (capabilities . (cml documentation architecture))
    (depends-on . (CML-EXHAUSTIVE-IR-CLASSIFICATION-TEST))
    (description . "Reconcile authoritative documentation with the current executable state. Update README, compatibility.my (e.g. string vs symbol lowering), heterogeneous-backends.md, and x86-freestanding-backend.md. Consider splitting historical plans from current execution reality.")
    (done . nil)
  ))

  ("CML-TARGET-ABI-PINNING" . (
    (priority . 8.0)
    (capabilities . (cml wsm-os cross-repo architecture))
    (description . "Pin and verify the specific target ABI identity (schema, version, digest) consumed by CML. Update the git pin of wsm-os-target to align with the current ABI and implement stronger validation in artifacts so that target ABI can evolve without silent cross-repo drift.")
  ))
  ("CML-WSM-FS-TARGET-ADMISSION" . (
    (priority . 8.7)
    (capabilities . (cml wsm filesystem x86 freestanding contract testing))
    (origin . cml)
    (description . "Audit every FS-relevant IR path at the freestanding boundary. Keep hosted strings distinct from image-local symbols; reject unsupported string/name/object forms before emission; document the admitted data-only subset and prove deterministic lowering plus explicit unsupported classification. Do not add filesystem semantics or raw persistent pointers to CML.")
  ))
  ("CML-CONSTITUTION-FIRST-CLASS-CLOSURES" . (
    (priority . 9.9)
    (done . nil)
    (capabilities . (cml compiler x86 closures environments conformance))
    (origin . cml)
    (context . "Completed 2026-09-01: CML 1266c83 admits/materializes a bounded escaping unary closure with heap-owned captured environment and image-local definition dispatch. Unchanged fixture oracle=(A B); wsm-os ba899a7 hosted=(A B) and QEMU=(A B), provenance chain verified. N-ary/variadic/general defs remain separate gates.")
    (description . "Compile an escaping closure value with captured lexical environment and later application. Preserve fail-closed admission for unsupported closure shapes; prove unchanged fixture against my-lisp, hosted runtime and QEMU before widening arity.")
  ))
  ("CML-CONSTITUTION-GENERAL-APPLICATION-DEFS" . (
    (priority . 9.7)
    (capabilities . (cml compiler x86 application definitions recursion conformance))
    (origin . cml)
    (depends-on . (CML-CONSTITUTION-FIRST-CLASS-CLOSURES))
    (context . "Verified slices 2026-09-08: ordinary fixed-arity named Def is emitted out of line after wsm_entry rather than falling through from it; its own SysV-aligned frame stores parameters and bounded spills. tests/x86_freestanding_test.rs links and executes (def increment (lambda (x) (+ x 1))) (increment 41), yielding target fixnum 42; my-lisp oracle yields 42. It also executes ordinary self recursion (down 4), where the recursive call is inside (+ 1 ...), therefore uses a real call/frame rather than the tail-loop path. Verified slice 2026-09-13 (Upamāna, commit 06f4a94): generalized direct lambda application ((lambda (...) ...) ...) from unary-only to bounded N-ary (0..=5 parameters) mirroring Def calling convention (%rsi, %rdx, %rcx, %r8, %r9, with parent %rsp passed via %r10). Propagated lexical bindings through preflight_env. Added 3 x86 unit tests and 4 C-harness execution witness tests (nullary, binary, 5-arg, and capture from outer let). Verified slice 2026-09-13b (Upamāna): admitted direct variadic (Params::Variadic { fixed, rest }) and all-rest (Params::AllRest) lambda application via caller-side right-to-left wsm_cons folding into WSM heap lists. Verified exact Row 12 fixture ((lambda (a b . rest) rest) 1 2 3 4 5) -> (3 4 5), exact Row 13 fixture ((lambda args args) 1 2 3) -> (1 2 3), and exact Row 14 arity error ((lambda (a b . rest) a) 1). Forward references and mutual recursion remain open.")
    (description . "Admit fixed/N-ary and variadic application, def/global bindings, ordinary recursion, mutual recursion and tail calls required by constitutional fixtures; each added shape needs oracle→host→QEMU evidence.")
  ))
  ("CML-X86-BOXED-RATIONAL-LITERAL-P0" . (
    (priority . 9.85)
    (capabilities . (cml compiler x86 rational boxed-runtime target-abi-v11))
    (origin . cml)
    (depends-on . (CML-CONSTITUTION-FIRST-CLASS-CLOSURES))
    (context . "Verified 2026-12-06 at CML master 3763d90c23130b112bc9e3eb4a2b12ef64984244 (implementation b833d146728fc62306dfe9215fd4906aa2b4e360): unquoted canonical Ir::Rational literals use only ABI v11 wsm_rational_new; cargo test --test x86_freestanding_test passed 7/7 including exact SysV assembly/import allowlist and denominator fail-closed cases. GitHub Actions Contract 12 D1 target v11 replay #47676973940 and current-SENS x86 bridge #47676973986 both passed. Consumer runtime is juv4uk/wsm-os-lisp main 92b6f5ea39c2e4988b500aab319bf775a765f507; its Boxed Rational native gate passed. This closes only literal representation; exact Rational arithmetic, execution parity, quoted Rational data, GC reclamation and the global compatibility claim remain open.")
    (description . "Admit only canonical unquoted Ir::Rational literals in the x86-64 freestanding backend. Pass raw numerator and a positive denominator <= INT64_MAX through wsm_rational_new; reject invalid/unrepresentable denominators before emission. Prove exact SysV argument registers, GAS assembly, and pinned ABI import admission. Do not claim Rational arithmetic, quoted Rational data, GC reclamation, or global language compatibility.")
  ))
  ("CML-CONSTITUTION-VALUE-ERROR-PARITY" . (
    (priority . 9.6)
    (capabilities . (cml compiler x86 strings bignum rational errors contract-3))
    (origin . cml)
    (depends-on . (CML-CONSTITUTION-FIRST-CLASS-CLOSURES))
    (description . "Lower strings/bytes, bignums and exact rationals plus contract-3 named errors without approximation or silent fallback. Advance one value/error fixture at a time and keep unsupported forms rejected before emission.")
  ))
  ("CML-CONSTITUTION-DERIVED-CORE" . (
    (priority . 9.3)
    (capabilities . (cml compiler macros core-library conformance))
    (origin . cml)
    (depends-on . (CML-CONSTITUTION-GENERAL-APPLICATION-DEFS CML-CONSTITUTION-VALUE-ERROR-PARITY))
    (description . "Compile host-expanded defmacro/core.my definitions needed by constitutional fixtures. Do not require target-side macro expansion yet; preserve source/provenance links from expanded artifact to canonical WSM input.")
  ))
  ("CML-CONSTITUTION-BATCH-MANIFEST" . (
    (priority . 9.5)
    (capabilities . (cml compiler constitution manifest provenance testing))
    (origin . cml)
    (depends-on . (CML-CONSTITUTION-DERIVED-CORE))
    (description . "Consume the canonical my-lisp fixture inventory and emit one bounded artifact/result expectation per stable fixture ID with exact CML, language-contract and target-ABI provenance. Unsupported fixtures must remain explicit records, not disappear from coverage.")
  ))
  ("CML-X86-CLOSURE-DISPATCH-SCALABILITY" . (
    (priority . 5.5)
    (capabilities . (cml compiler x86 closures performance documentation))
    (origin . cml)
    (description . "src/x86_freestanding.rs's emit_single_argument_closure_call dispatches an escaping closure call via a linear chain of cmpl/jne against every closure definition ID ever compiled in the unit, falling through to wsm_fail(AbiViolation) on no match -- correct and honestly fail-closed, but O(n) per call site where n = total closures in the compiled program, not just ones reachable at that site. Fine at current bounded-fixture scale; not yet a proven problem. This task is scoped narrowly: name the limit explicitly in a comment near the dispatch chain (so a future reader doesn't assume O(1)) and add one benchmark/regression fixture with enough closures to make the linear cost visible in a test run. Do not redesign dispatch (jump table, hash, sorted binary search) unless the benchmark shows it's actually needed -- that redesign is a separate task if warranted.")
    (done . (t . "wsl-nidana-1 2026-09-01: named the limit in a doc comment on emit_single_argument_closure_call. Added tests/x86_closure_dispatch_scale_test.rs -- empirically measured, not asserted: total emitted cmpl comparisons across N sequential escaping closures follow the exact triangular number N*(N+1)/2 (3 closures->6, 30 closures->465), i.e. quadratic total cost, worse than the O(n)-per-call-site framing alone implied. No dispatch redesign attempted, per scope."))
  ))
  ("CML-GPU-CUDA-INT-FLOAT-ADMISSION-DOCS" . (
    (priority . 5.0)
    (capabilities . (cml compiler gpu cuda documentation correctness))
    (origin . cml)
    (description . "src/gpu_cuda.rs admits a general CheckedAdd/ExactInteger expression tree for the int kernel-body path, but restricts the float path to exactly one shape (x + constant via f32_affine_offset) -- no general float arithmetic. This asymmetry is real and (per the code read this session) deliberate given the file's honest NotEligible/UnsupportedRegion error handling, but nothing in the file documents that the restriction is an intentional first-slice scope decision rather than an oversight. Add a doc comment directly on the float-path admission function stating this is deliberately narrower than the int path and why (or, if it turns out to be an actual gap rather than a decision, widen it) -- do not change kernel-admission behavior without evidence one way or the other.")
    (done . (t . "wsl-nidana-1 2026-09-01: confirmed the real reason by reading f32_rounding_proven (compute.rs): float admission is bit-exactness-proven per input element against the f64 canonical evaluator, and that proof technique only scales to a single rounding step (one add) -- a general add tree would need its own multi-step rounding-parity proof, not a copy of the int path's admission rule. Documented this directly on f32_affine_offset in compute.rs. No admission behavior changed. cargo build + cargo test --lib both pass."))
  ))
  ("CML-X86-CAPABILITY-CALL-IN-BOUNDED-TAIL-LOOP" . (
    (priority . 8.0)
    (capabilities . (cml compiler x86 pci capability-abi tail-call conformance))
    (origin . ecosystem)
    (depends-on . (WSM-OS-WSM-PCI-CONFIG-CAPABILITY-D1))
    (context . "From docs/WSM-TRAJECTORY-SYNTHESIS-2026-09-01.md (ecosystem, owner+session dialogue 2026-09-01): Line B of the two converging witnesses is machine control (capability -> PCI -> virtio-blk -> WSM driver -> real device protocol), feeding WSM-OS-VIRTIO-BLK-GUEST-DRIVER-Q6B and ultimately WSM-OS-TWO-WITNESSES-GRADUATION-CHECK (wsm-os tasks.my). ADR-003 names retries and timeout policy as things the WSM driver itself must own, not the substrate. Found this session, source-confirmed by reading the real code: tests/x86_freestanding_test.rs's pci_config_calls_are_explicit_target_abi_imports proves pci-config-read16 works ONLY inside a single-argument escaping-closure application; preflight_tail_body (src/x86_freestanding.rs) separately admits Ir::Cond+Ir::TailSelfCall bounded polling loops, but nothing proves a capability call (pci-config-read16 or the wsm_pci_config_capability handle itself) is admissible inside that tail-loop's condition or body. No test currently exercises the combination.")
    (description . "Prove (or, if genuinely blocked, name exactly why not) that a bounded self-tail-call polling loop can call a provisioned PCI capability inside its own condition -- the concrete shape a real 'wait for device status register bit' driver protocol needs: (def wait-ready (lambda (pci tries) (cond ((ready? (pci-config-read16 pci ...)) (quote ok)) ((zerop tries) (quote timeout)) (t (wait-ready pci (sub1 tries)))))). Add one x86_freestanding integration test proving this compiles and (if a hosted/QEMU harness is convenient) actually terminates correctly on both the ready and timeout branches. Do not add MMIO/DMA capability classes or general (non-tail) recursion in this task -- scoped strictly to composing the two admission paths (bounded capability calls, bounded tail loops) that already separately exist.")
    (done . (t . "wsl-nidana-1 2026-09-01: PREMISE WAS WRONG, corrected honestly rather than forcing a fix for a non-problem. Empirically probed the exact wait-ready shape (ready-check via pci-config-read16 in a Cond test, timeout via countdown, self-tail-call) -- it already compiles and correctly emits both call wsm_pci_config_capability and call wsm_pci_config_read16 with a real jmp .Ltcloop_ (not a call chain), through lower::lower_program_with_tail_calls -- the exact entry point wsm-os/crates/m4-generator's real fixture pipeline already uses (confirmed by reading m4-generator/src/main.rs directly). My first probe using plain lower_program (not the tail-call-aware one) gave a false 'unbound variable' failure -- a probe bug, not a compiler gap; a control test with zero capability calls failed identically, proving it wasn't PCI-specific. What genuinely didn't exist before: a regression test for this exact combination -- added pci_config_read_composes_with_a_bounded_self_tail_call_retry_loop to tests/x86_freestanding_test.rs (18/18 tests pass, cargo fmt clean, assembles with the expected symbol set including wsm_fail from checked subtraction's overflow path)."))
  ))
  ("CML-X86-DEF-BOUNDED-SELF-TAIL-RECURSIVE-FUNCTION" . (
    (priority . 8.8)
    (capabilities . (cml compiler x86 wsm-self-hosting named-functions))
    (origin . wsm-my-lisp)
    (context . "Owner's 2026-09-02 bootstrap-boundary strategy (WSM-SELFHOST-META-EVAL-PARITY-C0, my-lisp tasks.my): the minimal self-hosting nucleus is meant to run lib/meta-eval.my's my-eval on the owner's own x86_64 hardware via the wsm-my-lisp asm nucleus (asm/nucleus.s, hand-written wsm_cons/car/cdr/eq/atom, already executed and oracle-checked today). Diagnosis-only pass 2026-09-02 (no code changed, per its own directive) found the actual first gate: src/x86_freestanding.rs's preflight rejects Ir::Def unconditionally (line 317, Unsupported(\"def\")) -- there is currently no path to compile any *named* function through this backend at all, so nothing in meta-eval.my (every function there is a top-level (def name (lambda ...))) can even be loaded, let alone executed. Three further gates stack behind Def once it's admitted: general/mutually-recursive Ir::App+Ir::Lambda (only a bounded single-argument immediately-applied case is admitted today), Ir::Let (unconditionally unsupported, used in my-eval-top-form), and list/variadic forms (no backend support). Do not attempt those in this task -- scoped strictly to the first gate.")
    (description . "Admit Ir::Def for the single, narrowly bounded case of one self-tail-recursive named function with no free variables beyond its own parameters -- exactly env-lookup's shape in lib/meta-eval.my (recursive call already in tail position). Prove one such function compiles through x86_freestanding, links against wsm-my-lisp's asm/nucleus.s, and actually runs (not just assembles) with a result checked against the my-lisp oracle. Do not admit general/mutual recursion, Ir::Let, or variadic forms in this task -- each is a separate, later gate on the same path to meta-eval.my running on the asm core.")
    (done . ())
  ))
  ("CML-CONFORMANCE-TEST-STABLE-SYMBOL-IDS" . (
    (priority . 8.5)
    (capabilities . (cml compiler testing fpga conformance reliability))
    (origin . cml)
    (context . "Found 2026-09-04 investigating a real test_conformance failure (6x \"unknown symbol id\" decode errors) while verifying unrelated, unattributed C-backend rational-arithmetic work. Confirmed via git stash the failure reproduces identically with that work entirely removed -- pre-existing, unrelated to any specific backend change. Root cause traced to tests/conformance_test.rs itself: it builds symbol_table: HashMap<String,u32> by walking each fixture's expressions IN SEQUENCE and assigning the next free id to each newly-seen symbol name (next_sym_id, incremented per new symbol) -- the numeric id any given symbol ends up with depends entirely on which fixtures ran before it and in what order within the same test process, not on the symbol itself. REVISED same day: the owner caught that the first fix idea (sort all symbols by name, assign once, still one table shared across the whole run) fixed the symptom (nondeterminism) but kept the actual mistake -- a single accumulated symbol table across fixtures that are each compiled and run as SEPARATE, ISOLATED FPGA programs (a fresh vvp invocation per fixture; nothing in the ISA or the test's own architecture requires symbol RADIO to carry the same id across two unrelated fixtures). Grounded in my-lisp's own axiom G1 (docs/language-core-axioms.md): \"A value's meaning can be fully defined by observable behavior... `symbol = a 28-bit id` are implementation facts, not language facts.\" A symbol's numeric encoding on this hardware is exactly the kind of representation choice G1 says an implementation is free to make however it likes -- there is no WSM-level distinction that requires the SAME symbol to keep the SAME id across independently-run programs. The shared, growing symbol_table was invented structure the test imposed on itself, not something the language or the FPGA ISA actually needs.")
    (description . "Give each fixture its own fresh, LOCAL symbol table (always starting at id 10, containing only the symbols that fixture's own program actually uses) instead of one table accumulated across the whole test run. This removes the order/fixture-set dependence at its root rather than just making id assignment deterministic (rejected: sorting all symbols by name once still keeps an unnecessary shared table). Prove the fix by reordering/subsetting fixtures.my in a test-only copy and confirming decode still succeeds -- do not just make today's specific failure go away without breaking the actual order-dependence.")
    (done . ())
  ))
  ("CML-CONFORMANCE-TEST-FIXTURE-VERSION-PIN" . (
    (priority . 7.5)
    (capabilities . (cml compiler testing conformance cross-repo reliability))
    (origin . cml)
    (depends-on . (CML-CONFORMANCE-TEST-STABLE-SYMBOL-IDS))
    (context . "Same 2026-09-04 investigation as CML-CONFORMANCE-TEST-STABLE-SYMBOL-IDS. tests/conformance_test.rs reads ../my-lisp/tests/fixtures/conformance.my directly off whatever the sibling my-lisp checkout happens to contain on this machine right now, with no version/commit pin and no vendored copy -- cml's own test result for this file therefore silently depends on unrelated, frequently-changing state in a different repository (my-lisp had dozens of commits the same day this was found). This is a live example of the exact cross-repo document-duplication-vs-drift class of problem GUARD-CROSS-REPO-AUTHORITY-DRIFT already tracks for documentation, applied here to an executable test dependency instead.")
    (description . "Give cml's conformance test a stable, explicit reference to the fixture set it is actually meant to verify against, instead of a live, unpinned relative path into a sibling checkout. Acceptable shapes: vendor a copy of conformance.my into cml with a recorded source commit SHA and an explicit sync step, or pin/read a specific my-lisp git ref (matching how other cross-repo pins in this ecosystem work, e.g. wsm-os-target's git rev in Cargo.toml). Do not silently freeze the fixture content without a way to deliberately re-sync it later -- the goal is controlled, visible updates, not permanent staleness.")
    (done . ())
  ))

  ("CML-C-BACKEND-TAG-TRUE-MANUFACTURED-PRIMITIVE" . (
    (priority . 8.5)
    (capabilities . (cml compiler c-backend conformance))
    (origin . ecosystem)
    (context . "Owner's paradigm (2026-09-04, docs/language-core-axioms.md G1/G6/G7 boundary note in my-lisp): substrates (Rust, C+asm, FPGA, Guile) must witness my-lisp's own semantics, never invent their own. Same violation already found and FIXED in fpga-lisp's RTL (FPGA-TAG-TRUE-MANUFACTURED-PRIMITIVE, fpga-lisp/tasks.my): canonical WSM has no standalone `true` primitive -- t is plain Symbol(\"t\"). Found live in a second, independent substrate 2026-09-04: src/c_backend.rs's `typedef enum { TAG_NIL, TAG_TRUE, TAG_INT, TAG_SYM, ... }` gives true its own manufactured tag (TRUE_V global, line 90), used directly as eq/atom's positive result (e.g. line 172: symbol eq returns &TRUE_V) instead of routing through the C backend's own already-working, already-general symbol machinery (TAG_SYM + mk_sym, already used for every other symbol including t itself when quoted). Not yet audited for full blast radius (unlike the fpga-lisp case, which was audited before any RTL change) -- do that first, per the same discipline, before changing anything.")
    (description . "Audit every producer/consumer of TAG_TRUE and TRUE_V in c_backend.rs (not just the ones already spotted), plus any test fixture or C-backend regression test that asserts on TAG_TRUE by name. Then apply the same minimal fix shape fpga-lisp already proved: t becomes an ordinary interned symbol (TAG_SYM, via mk_sym(\"t\")) wherever it's currently produced as TRUE_V, with truthy()/print and every equality path updated to match. Do not invent a new TRUE-like entity to replace it -- that repeats the identical mistake fpga-lisp's task explicitly warned against. Re-run the full c_backend_test.rs suite (30+ tests as of 2026-09-04) and the C-backend conformance harness; report before/after pass counts, not just 'still passes'.")
    (done . (t . "Claude Sonnet 5 (Pramana) 2026-09-04, commit 7108185: full audit done first (5 producer/consumer sites: enum decl, TRUE_V definition, v_eq, v_equal_p, print_value -- no test fixture asserted on TAG_TRUE by name). Fixed exactly as scoped: TAG_TRUE removed from the enum, TRUE_V redefined as { TAG_SYM, \"T\" } (uppercase, matching mk_sym's own canonical case -- caught live by the new regression test, which found a real bug in a first lowercase-\"t\" attempt: (eq t (quote t)) compiled to strcmp(\"t\",\"T\") internally, genuinely unequal). Every existing &TRUE_V call site left untouched. New regression test c_backend_true_is_an_ordinary_symbol_not_a_manufactured_tag added. Before/after: c_backend_test.rs 30/30 -> 31/31 (0 regressions, 1 new); c_backend_conformance_test.rs's full Tier-1 constitutive fixture sweep still passes."))
  ))

  ("CML-MYLISP-SEMANTIC-SYNC-GATE" . (
    (priority . 10.0)
    (capabilities . (cml compiler my-lisp semantics contract ci provenance testing))
    (origin . owner)
    (depends-on . (MYLISP-CML-SEMANTIC-EXPORT-V1))
    (description . "Зробити CML залежним від versioned semantic export my-lisp, а не від вручну дубльованих чисел contract або вибіркових parser/semantic правил. CI мусить fail-closed з точним diff, якщо contract identity чи semantic digest змінився, але CML mapping/coverage evidence не оновлено. Не змінювати backend semantics у цій задачі.")
    (context . "Пряма настанова власника 2026-09-10: CML є компілятором Lisp і має завжди синхронізуватися з ним. Backend capability — окрема вісь: вона відповідає, що вже може x86/C/FPGA, але не визначає значення Lisp. Поточний global claim 2.0 поруч із частково прийнятими Contract 5/6 формами є симптомом drift, який gate має зробити видимим." )
    (done . nil)))

  ("CML-MYLISP-SEMANTIC-IR-BRIDGE-V1" . (
    (priority . 9.8)
    (capabilities . (cml compiler my-lisp semantics ir lowering testing))
    (origin . owner)
    (depends-on . (CML-MYLISP-SEMANTIC-SYNC-GATE))
    (description . "Побудувати перший вузький міст від авторитетного my-lisp semantic export до наявного CML IR. Почати з named fixed-arity def + recursion, які вже мають x86 runtime witness. Довести однаковий semantic identity та observable result через my-lisp oracle і CML x86; не переносити весь parser, macro system або всі backend-и одним rewrite." )
    (context . "Мета — прибрати два незалежні уявлення про мову, але зберегти CML IR як спільне фізичне представлення для C/x86/FPGA. Після кожного малого зрізу показувати власникові: language fact, Rust/IR representation, x86 calling convention/memory representation та runtime witness." )
    (done . nil)))

  ("CML-BACKEND-COVERAGE-FROM-LISP-SEMANTICS" . (
    (priority . 9.4)
    (capabilities . (cml compiler semantics backend capability evidence testing))
    (origin . owner)
    (depends-on . (CML-MYLISP-SEMANTIC-IR-BRIDGE-V1))
    (description . "Згенерувати або перевірити backend coverage matrix від semantic identities Lisp: кожна форма має мати статус supported-with-witness, explicitly-unsupported або pending для кожного CML backend-а. Global language contract не занижувати до найслабшого backend-а; окремо показувати x86/C/FPGA coverage і точну причину межі." )
    (context . "Це замінює розмиту практику, де parser уже частково читає нову форму, а global claim лишається старим числом без provenance. Результат має дозволяти agent-у й власнику одразу побачити: змінилася семантика Lisp, mapping у IR чи лише capability конкретної машини." )
    (done . nil)))

  ("CML-SENS-CONTRACT-12-MIGRATION" . (
    (priority . 10.0)
    (capabilities . (cml compiler sens contract-12 domain-identity reader ast ir backend conformance ci provenance))
    (origin . owner)
     (context . "Owner request 2026-12-07. Verified current state: CML master HEAD=fc311e7469a88c0c8666d89410da031037286923; SENS main=229ebbe06e8ea04b2d2bca485eda1b680c331f1b. Normative authority: SENS Contract 12.0, contracts/language-contract-12.lisp blob c0732b6403dfaf653415d3b13de94ad35a11202c; root/vendor language-contract blob 1f4a1bb167c518b31c735249b2a05834c6cb254d. CML external/sens gitlink, build-source and supported-pin=a1438816cd3fa4490e592a69dcc2b9084f68d960; observed-current=229ebbe06e8ea04b2d2bca485eda1b680c331f1b. Cargo.lock now has SENS 0.42.3 and was corrected by commit 58acba1d293842af69b0cdfc34ca71031187ded9. src/sens_compat.rs and its LegacyByteToken shim were deleted; active upstream sens::sid!/sens::sens! compatibility was removed; 233 historical SID call sites were mechanically changed to candidate DomainIdentity expressions, but this is not semantic admission. docs/sid-domain-map.tsv and scripts/sens_sid_domain_map.py remain inventory/candidate only: no identity or call permission may be inferred from legacy slot, width or name. Each executable call requires SENS-owned exact identity + law/proof + authority provenance + explicit role and a separate admitted CML mechanism; otherwise fail closed. The C backend callable key is now (domain width, packed bits); obsolete byte-projection helpers were removed; defmacro cases with no SENS 12 identity were removed; mod is matched by canonical en identifier. Two map items remain unresolved: equalp? and map (D6/D8 surface collision). Current D1 failure: run 47742390615 on source SHA e1ee5e6b849e5dc10309a173524bc6b193bcc11d passed Format but failed Target ABI, yielding 240 compiler errors: 224 from generated canon_spellings.rs still importing crate::sens_compat::LegacyByteToken/old macros, plus 16 remaining errors across C backend/compiler/lowerer/AST and other modules, including CoreDomainIdentity vs DomainIdentity mismatches. Candidate diagnostic audit 47742331522 reports candidate_full_cml_compiles=false and 317 diagnostics vs baseline 142; not a release run. Canonical rustfmt workflow 47742223657 succeeded (format only). C1-to-C2 run 47742446939 on a9603259ca07815baf229703ae410ce3bd5d7ce2 was in progress at SENS export inventory integration; no exact-head green result is established. compatibility.lisp stays contract=(2 0), observed-upstream-contract=(12 0), status=upgrade-required. Full CML Contract 12 production compatibility is not complete until the generated Canon path and remaining root AST/IR/lowering/backend paths consume only SENS-owned exact identities and exact-head D1/C1/C2 plus positive/negative backend conformance pass. Local execution devices are offline and custom-agent spawning is not available in this session; no additional subagents were launched.")
    (description . "Migrate CML incrementally to the SENS-owned Contract 12.0 authority without creating branches or false compatibility claims. Sequence: (1) reconcile build-source/supported-pin/observed-current authority and exact contract digest; (2) consume the current SENS proof-carrying compiler export using exact DomainIdentity and canonical reader inputs; (3) preserve domain-qualified identity through CML AST and IR; (4) retire Sid8/Sens8/Function8 from active reader/evaluator/compiler/backend paths while retaining historical evidence only outside executable paths; (5) add positive and negative conformance witnesses for domain collisions, unsupported/research identities, stale provenance, and blocked mechanisms per backend. Keep unsupported cases fail-closed. Acceptance: exact upstream revision and authority digest are pinned, current producer/consumer schemas agree, every promoted compiler/backend slice has owner-authoritative semantic evidence and CI, and only then may compatibility.lisp's global claim be considered for change. Do not mass-rewrite legacy consumers or merge stale PRs without source-SHA and semantic review.")
    (done . nil)))


   ((id . cml-contract12-coordination-hazard)
    (origin . agent)
    (context . "2026-12-07. Owner-directed build/support pin і external/sens gitlink зафіксовані на SENS 12.0 snapshot a1438816. Після f6ede47 виконано масову заміну legacy SID8 references на DomainIdentity, але mapping generator/TSV позначені як candidate inventory only.")
    (description . "МЕХАНІЧНЕ ВИДАЛЕННЯ LEGACY CARRIER ТА МАСОВА ЗАМІНА REFERENCES НЕ РІВНЯЮТЬСЯ ДО ЗАВЕРШЕНОГО SEMANTIC PORT. Commit f6ede47 застосував surface-name candidates із docs/sid-domain-map.tsv, хоча сам файл і scripts/sens_sid_domain_map.py застерігають: candidate/inventory only, no admission or rewrite. До завершення SENS-owned exact identity + role + law/proof + provenance та CML mechanism admission кожне таке перенесення залишається нератифікованим. Заборонено виводити координату з назви, ширини, старого слота або рішення CML. Пін 12.0 не відкочувати до 11.8; compatibility claim не підвищувати без exact-head D1/C1/backend доказів.")
    (state . ((build-pin . "a1438816 (SENS 12.0) — чинний owner-directed pin; не повертати 11.8")
              (observed-current . "окремий channel: SENS main 229ebbe06e8ea04b2d2bca485eda1b680c331f1b; не змінює build-source")
              (port-scope . "f6ede47 змінив 233 references на DomainIdentity; semantic audit/admission для кожного перенесення ОБОВ'ЯЗКОВИЙ; не рахувати як завершений порт")
              (unresolved-surfaces . "mod: decision required D6:010100 vs D8:00101100; equalp?: no match; def: no match; defmacro: no match; 11111111: no match. Інші one-candidate рядки TSV також не є admission.")
              (verified-without-cargo . "31 literal/source comparisons = inventory evidence only; не право на rewrite. Розбіжність mod/remainder НЕ вирішує CML; потрібен SENS-owned decision/witness.")
              (ci . "D1 47742208677 (на 0d34b748) завершився RED лише на Format до final formatter; C1 47742208812 на 0d34b748 був in_progress. Після final formatter 47742223657 success на 5f1ee832; нові exact-head D1 47742304755, C1 47742304879 та GPU 47742304946 на a22b9229 — in_progress, не PASS.")
              (plan . "1) audit every f6ede47 rewrite against SENS-owned compiler-semantic-input/1, role, law/proof, provenance and mechanism admission; 2) keep all no-match/ambiguous fail-closed; 3) prove root CLI and each backend on exact HEAD; 4) only then revisit compatibility.lisp")
              (guard . "scripts/sens_sid_domain_map.py та docs/sid-domain-map.tsv — candidate inventory only; жодного SID/Dn crosswalk із них не виводити")))
    (done . nil)))

   ((id . cml-post-port-verification)
    (origin . agent)
    (context . "2026-12-07, після порту f6ede47. Перевірено без cargo: що саме вдалося встановити статично й де межа.")
    (description . "Порт на Contract 12 виконано, але ЖОДНА збірка не запускалась. Цей запис фіксує, що перевірено статично, щоб наступний агент не переперевіряв те саме й не вірив звітам.")
    (verified . ((flat-registry . "semantic-registry.flat.lisp @ a1438816: 181 рядок, усі 8-бітні, формат сумісний із наявним парсером; 24 з 24 операцій CML знайдено; 75 відсутніх слотів CML не вживає")
                 (include-str . "7 із 7 файлів SENS, які CML вбудовує, існують на піні a1438816")
                 (c-template . "дужки збалансовані, 11 case унікальні, літерали вирівняні за шириною домену, порядок оголошень правильний")
                 (removed-refs . "sens_compat / LegacyByteToken / Sid8 / Sens8 / crate::sid! / crate::sens! — 0 у коді; єдиний Sid8 лишився в доккоментарі, який пояснює, чому НЕ роблять псевдонім")
                 (manifest . "build-source = supported-pin = gitlink = a1438816; observed-current = 229ebbe0 окремо")
                 (contract . "24 операції, semantic-id усі є у flat; гвард 7 перевірок PASS")
                 (ci . "мертвих --test посилань 0; sens_compat прибрано з paths-фільтра")))
    (not-verified . ("cargo build", "cargo test --lib", "компіляція C-шаблону", "регенерація contracts/cml-operations.lisp із build.rs", "233 заміни в Rust"))
    (hazard . "observed-current (229ebbe0) НЕ МІСТИТЬ language-contract.lisp у корені — SENS його перемістив. include_str! впаде, якщо підняти пін до observed-current. Піднімати лише після правки sens_domain_bridge.rs")
    (done . nil))
  ))
