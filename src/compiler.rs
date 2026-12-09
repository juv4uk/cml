use crate::ir::{Ir, Params, Quoted};
use std::collections::BTreeMap;
use std::fmt;

/// The fpga-lisp target's hard limits, checked before any assembly is
/// emitted (docs/abi.md / isa-contract.lisp). Both are silent-corruption
/// risks if left unchecked: extra call args past MAX_ARGS are never even
/// evaluated (compile_generic_call only compiles args[..MAX_ARGS]), and an
/// out-of-range literal truncates into LOADI's 16-bit immediate.
const MAX_CALL_ARGS: usize = 8;
const MAX_LOADI_MAGNITUDE: i64 = 0xFFFF;

/// Errors caught before emission by validating the IR against fpga-lisp's
/// target limits -- see docs/abi.md and isa-contract.lisp.
#[derive(Debug, Clone)]
pub enum CompileError {
    /// A call site passes more arguments than the target's fixed register
    /// bank (R1..R3, R5..R9) can carry.
    TooManyArguments { found: usize, max: usize },
    /// An integer literal doesn't fit LOADI's 16-bit immediate (negatives
    /// are emitted via `LOADI 0; SUB` of the same-magnitude positive).
    IntegerOutOfRange { value: i64, max_magnitude: i64 },
    /// Contract 2.2 buffers have no fpga-lisp descriptor/BRAM ABI yet.
    UnsupportedNumericBuffer,
    /// A symbol-table-aware emission would exceed the 16-bit LOADSYM field.
    SymbolTableOverflow,
    /// An IR variant that is semantically supported by CML but lacks an fpga-lisp emission path.
    UnsupportedVariant(&'static str),
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompileError::TooManyArguments { found, max } => write!(
                f,
                "Arity: call has {found} arguments, but the fpga-lisp target supports at most {max}"
            ),
            CompileError::IntegerOutOfRange {
                value,
                max_magnitude,
            } => write!(
                f,
                "NumericOverflow: integer literal {value} exceeds the fpga-lisp target's LOADI range (magnitude > {max_magnitude})"
            ),
            CompileError::UnsupportedNumericBuffer => {
                write!(f, "Unsupported: typed numeric buffer for FPGA target")
            }
            CompileError::SymbolTableOverflow => {
                write!(
                    f,
                    "NumericOverflow: symbol table overflow (max {})",
                    MAX_LOADI_MAGNITUDE
                )
            }
            CompileError::UnsupportedVariant(variant) => {
                write!(f, "Unsupported: IR variant for FPGA target: {variant}")
            }
        }
    }
}

impl std::error::Error for CompileError {}

/// SID8, які fpga-lisp бекенд справді вміє емітувати.
///
/// Список мусить збігатися з гілками compile_sid_call. Якщо вони розійдуться,
/// validate_ir пропустить SID, на якому compile_sid_call зробить panic!.
///
/// Чому ця перевірка не може зламати жодного зеленого тесту: до неї validate_ir
/// пропускав SID-функцію без перевірки, і будь-який SID поза цим списком
/// доходив до panic! у compile_sid_call. Тобто все, що ця перевірка тепер
/// відхиляє, раніше валило процес — а на паніці не тримається жоден прохідний
/// тест.
fn validate_callable_sid(sid: &sens::DomainIdentity) -> Result<(), CompileError> {
    // Порівняння тим самим способом, що й у compile_sid_call: через
    // `sens::DomainIdentity` з явними доменними словами, бо DomainIdentity — тип із зовнішнього крейта, і його внутрішнє
    // подання тут не є частиною контракту.
    let callable = [
        sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap())),
        sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b101).unwrap())),
        sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b111).unwrap())),
        sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b100).unwrap())),
        sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b011).unwrap())),
        sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01010).unwrap())),
        sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01011).unwrap())),
        sens::DomainIdentity::D9(sens::CoreD9::from_word(
            sens::Bit9::new(0b110100101).unwrap(),
        )),
        sens::DomainIdentity::D8(sens::CoreD8::from_word(
            sens::Bit8::new(0b11110111).unwrap(),
        )),
        sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1110).unwrap())),
        sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1000).unwrap())),
        sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1001).unwrap())),
        sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0111).unwrap())),
        sens::DomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b100111).unwrap())),
    ];
    if callable.iter().any(|c| c == sid) {
        Ok(())
    } else {
        Err(CompileError::UnsupportedVariant(
            "SID8 callable not emitted by fpga-lisp",
        ))
    }
}

fn validate_ir(ir: &Ir) -> Result<(), CompileError> {
    match ir {
        Ir::Sid(_) => Err(CompileError::UnsupportedVariant("standalone SID8 value")),
        Ir::Int(n) => validate_int(*n),
        Ir::Float(_) => Err(CompileError::UnsupportedVariant("Float")),
        Ir::Rational(_, _) => Err(CompileError::UnsupportedVariant("Rational")),
        Ir::String(_) => Err(CompileError::UnsupportedVariant("String")),
        Ir::Buffer(_) => Err(CompileError::UnsupportedNumericBuffer),
        Ir::Nil | Ir::True | Ir::Var(_) => Ok(()),
        Ir::PredicateBit(_) => Err(CompileError::UnsupportedVariant("PredicateBit")),
        Ir::Builtin(_) => Err(CompileError::UnsupportedVariant("Builtin")),
        Ir::Quote(q) => validate_quoted(q),
        Ir::Lambda { body, .. } => validate_ir(body),
        Ir::App { func, args } => {
            if args.len() > MAX_CALL_ARGS {
                return Err(CompileError::TooManyArguments {
                    found: args.len(),
                    max: MAX_CALL_ARGS,
                });
            }
            // SID-виклик НЕ можна пропускати без перевірки: compile_sid_call
            // диспетчеризує лише 14 механізмів, а на решті робить panic!.
            // Panic — не названа відмова, тож перевіряємо тут, де є Result.
            if let Ir::Sid(sid) = func.as_ref() {
                validate_callable_sid(sid)?;
            } else {
                validate_ir(func)?;
            }
            args.iter().try_for_each(validate_ir)
        }
        Ir::Cond { branches } => branches.iter().try_for_each(|(test, body)| {
            validate_ir(test)?;
            validate_ir(body)
        }),
        Ir::CondMatch { branches } => branches.iter().try_for_each(|(query, expected, body)| {
            validate_ir(query)?;
            validate_quoted(expected)?;
            validate_ir(body)
        }),
        Ir::Let { bindings, body } => {
            bindings
                .iter()
                .try_for_each(|(_, value)| validate_ir(value))?;
            validate_ir(body)
        }
        Ir::Def { value, .. } => validate_ir(value),
        Ir::Prim { .. } => Err(CompileError::UnsupportedVariant("Prim")),
        Ir::MachinePrim { .. } => Err(CompileError::UnsupportedVariant("MachinePrim")),
        Ir::TailSelfCall { .. } => Err(CompileError::UnsupportedVariant("TailSelfCall")),
    }
}

fn validate_int(n: i64) -> Result<(), CompileError> {
    if n.unsigned_abs() > MAX_LOADI_MAGNITUDE as u64 {
        return Err(CompileError::IntegerOutOfRange {
            value: n,
            max_magnitude: MAX_LOADI_MAGNITUDE,
        });
    }
    Ok(())
}

fn validate_quoted(q: &Quoted) -> Result<(), CompileError> {
    match q {
        Quoted::Int(n) => validate_int(*n),
        Quoted::List(items) => items.iter().try_for_each(validate_quoted),
        Quoted::DottedList(items, tail) => {
            items.iter().try_for_each(validate_quoted)?;
            validate_quoted(tail)
        }
        // Рядок під quote — ЦЕ РЯДОК, а не символ. SENS дає для
        // (як-є "рядок") значення Value::String (eval/special_forms/core.rs:313),
        // окремий варіант, і (тотожне? (як-є "x") (як-є x)) → 0.
        // fpga-lisp рядків не має, тож мовчазне перетворення в символ — це інше
        // значення, а не інше представлення. Тому fail-closed, як у x86
        // (x86_freestanding.rs:1513) і як вимагає docs/heterogeneous-backends.md:96.
        Quoted::Str(_) => Err(CompileError::UnsupportedVariant("Quoted::Str")),
        Quoted::Sym { .. } | Quoted::Nil => Ok(()),
        Quoted::Float(_) => Err(CompileError::UnsupportedVariant("Quoted::Float")),
        Quoted::Rational(_, _) => Err(CompileError::UnsupportedVariant("Quoted::Rational")),
    }
}

pub struct Compiler {
    output: Vec<String>,
    label_counter: usize,
    used_lookup: bool,
    used_equal: bool,
}

/// FPGA-ready assembly plus the per-program symbol table required to turn
/// `LOADSYM Rn NAME` into the ISA's numeric tagged-symbol immediate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledAssembly {
    pub assembly: String,
    pub symbols: Vec<(u16, String)>,
}

impl Compiler {
    pub fn new() -> Self {
        Compiler {
            output: Vec::new(),
            label_counter: 0,
            used_lookup: false,
            used_equal: false,
        }
    }

    fn next_label(&mut self, prefix: &str) -> String {
        self.label_counter += 1;
        format!("{}_{}", prefix, self.label_counter)
    }

    // --- Register preservation helpers (see docs/abi.md) -------------
    //
    // No register allocator exists here; every compile_* function
    // hardcodes its own scratch registers. These three helpers are the
    // only mechanism this codebase has for protecting a value across a
    // nested compile_* call that might clobber it as scratch.

    fn push(&mut self, reg: &str) {
        self.emit(&format!("CONS R11 {} R11", reg));
    }

    fn pop(&mut self, reg: &str) {
        self.emit(&format!("CAR {} R11", reg));
        self.emit("CDR R11 R11");
    }

    /// Runs `body`, having pushed `reg`'s current value onto R11 first and
    /// popped it back after -- protects `reg` across any compile_* call
    /// inside `body` that might use it as scratch (docs/abi.md's "one rule
    /// that matters"), regardless of that call's own target_reg.
    fn preserve_across(&mut self, reg: &str, body: impl FnOnce(&mut Self)) {
        self.push(reg);
        body(self);
        self.pop(reg);
    }

    /// Emits a protected `CALL R14 <label>` for a subroutine (cml_lookup,
    /// cml_equal) that itself returns via `RET R14` -- preserves the
    /// *caller's* pending return address (already sitting in R14) across
    /// the nested call, since `CALL` unconditionally overwrites R14 with
    /// its own return address on real hardware (see docs/abi.md). Without
    /// this, a subroutine call from inside a function body silently
    /// destroys that function's own eventual `RET R14` target.
    fn call_subroutine(&mut self, label: &str) {
        self.preserve_across("R14", |c| {
            let ret_label = c.next_label("call_ret");
            c.emit(&format!("LOADI R14 {}", ret_label));
            c.emit(&format!("CALL R14 {}", label));
            c.emit(&format!("{}:", ret_label));
        });
    }

    pub fn compile(&mut self, program: &[Ir]) -> Result<String, CompileError> {
        program.iter().try_for_each(validate_ir)?;

        // Initialize R4 (ENV) and R11 (Stack) to NIL at program start
        self.emit("LOADI R13 0");
        self.emit("LOADI R12 1");
        self.emit("EQ R4 R12 R13"); // R4 = NIL
        self.emit("MOV R11 R4"); // R11 = NIL

        for ir in program {
            self.compile_expr(ir, "R15");
        }
        self.emit("HALT");

        if self.used_lookup {
            self.emit_cml_lookup();
        }
        if self.used_equal {
            self.emit_cml_equal();
        }

        Ok(self.output.join("\n"))
    }

    /// Compile and intern symbolic LOADSYM operands deterministically for one
    /// program. The legacy `compile` API remains name-oriented for readable
    /// diagnostics; this additive API is the direct CML -> fpga-lisp bridge.
    pub fn compile_with_symbols(
        &mut self,
        program: &[Ir],
    ) -> Result<CompiledAssembly, CompileError> {
        let named = self.compile(program)?;
        let mut ids = BTreeMap::<String, u16>::new();
        let mut next_id: u32 = 900;
        let mut lines = Vec::new();
        for line in named.lines() {
            let mut parts = line.splitn(3, char::is_whitespace);
            let opcode = parts.next().unwrap_or_default();
            let register = parts.next();
            let operand = parts.next();
            if opcode == "LOADSYM" {
                if let (Some(register), Some(operand)) = (register, operand) {
                    let id = if let Ok(existing) = operand.parse::<u16>() {
                        existing
                    } else {
                        let entry = ids.entry(operand.to_string()).or_insert_with(|| {
                            let assigned = u16::try_from(next_id).unwrap_or(u16::MAX);
                            next_id = next_id.saturating_add(1);
                            assigned
                        });
                        if next_id > u32::from(u16::MAX) + 1 {
                            return Err(CompileError::SymbolTableOverflow);
                        }
                        *entry
                    };
                    lines.push(format!("LOADSYM {register} {id}"));
                    continue;
                }
            }
            lines.push(line.to_string());
        }
        let symbols = ids.into_iter().map(|(name, id)| (id, name)).collect();
        Ok(CompiledAssembly {
            assembly: lines.join("\n"),
            symbols,
        })
    }

    fn compile_expr(&mut self, ir: &Ir, target_reg: &str) {
        match ir {
            Ir::Sid(_) => unreachable!("standalone SID8 rejected by validate_ir"),
            Ir::Int(n) => {
                self.emit_integer_literal(*n, target_reg);
            }
            Ir::Float(_) => unreachable!("Float rejected by validate_ir"),
            Ir::Rational(_, _) => unreachable!("Rational rejected by validate_ir"),
            Ir::String(_) => unreachable!("String rejected by validate_ir"),
            Ir::Buffer(_) => unreachable!("Buffer rejected by validate_ir"),
            Ir::Nil => {
                self.emit("LOADI R13 0");
                self.emit("LOADI R12 1");
                self.emit(&format!("EQ {} R12 R13", target_reg));
            }
            Ir::True => {
                self.emit(&format!("LOADI {} 0", target_reg));
                self.emit(&format!("ATOM {} {}", target_reg, target_reg));
            }
            Ir::PredicateBit(_) => unreachable!("exact D1 predicate rejected by validate_ir"),
            Ir::Var(s) => {
                self.used_lookup = true;
                self.emit(&format!("; LOOKUP {}", s));
                self.emit(&format!("LOADSYM R12 {}", s));
                self.emit("MOV R13 R4");
                self.call_subroutine("cml_lookup");
                self.emit(&format!("MOV {} R15", target_reg));
            }
            Ir::Builtin(_) => unreachable!("Builtin rejected by validate_ir"),
            Ir::Quote(q) => self.compile_quoted(q, target_reg),
            Ir::Lambda { params, body } => self.compile_lambda(params, body, target_reg),
            Ir::App { func, args } if matches!(func.as_ref(), Ir::Sid(_)) => {
                if let Ir::Sid(sid) = func.as_ref() {
                    self.compile_sid_call(*sid, args, target_reg)
                } else {
                    unreachable!()
                }
            }
            Ir::App { func, args } => self.compile_generic_call(func, args, target_reg),
            Ir::Cond { branches } => self.compile_cond(branches, target_reg),
            Ir::CondMatch { branches } => self.compile_cond_match(branches, target_reg),
            Ir::Let { bindings, body } => self.compile_let(bindings, body, target_reg),
            Ir::Def { name, value } => self.compile_def(name, value, target_reg),
            Ir::Prim { .. } => unreachable!("Prim rejected by validate_ir"),
            Ir::MachinePrim { .. } => unreachable!("MachinePrim rejected by validate_ir"),
            Ir::TailSelfCall { .. } => unreachable!("TailSelfCall rejected by validate_ir"),
        }
    }

    fn compile_cons_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.preserve_across("R1", |c| c.compile_expr(&args[1], "R2"));
        self.emit(&format!("CONS {} R1 R2", target_reg));
    }

    fn compile_car_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.emit(&format!("CAR {} R1", target_reg));
    }

    fn compile_cdr_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.emit(&format!("CDR {} R1", target_reg));
    }

    fn materialize_relation_result(&mut self, raw_reg: &str, target_reg: &str) {
        let false_label = self.next_label("relation_false");
        let end_label = self.next_label("relation_end");

        self.emit(&format!("JF {} {}", raw_reg, false_label));
        self.compile_quoted(&Quoted::List(vec![Quoted::Int(1)]), target_reg);
        self.emit(&format!("JMP {}", end_label));
        self.emit(&format!("{}:", false_label));
        self.compile_quoted(&Quoted::List(vec![Quoted::Int(0)]), target_reg);
        self.emit(&format!("{}:", end_label));
    }

    fn compile_eq_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.preserve_across("R1", |c| c.compile_expr(&args[1], "R2"));

        // SENS 00000011 is defined only on atoms. Keep the domain decision
        // in the compiler and use fpga-lisp ISA 1.4 only as the target-owned
        // named-failure mechanism.
        let type_error = self.next_label("eq_type_error");
        let end_label = self.next_label("eq_domain_end");
        self.emit("ATOM R5 R1");
        self.emit(&format!("JF R5 {}", type_error));
        self.emit("ATOM R5 R2");
        self.emit(&format!("JF R5 {}", type_error));
        self.emit("EQ R3 R1 R2");
        self.materialize_relation_result("R3", target_reg);
        self.emit(&format!("JMP {}", end_label));
        self.emit(&format!("{}:", type_error));
        self.emit("HALT R0 R0 R1 0");
        self.emit(&format!("{}:", end_label));
    }

    fn compile_numeric_eq_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.preserve_across("R1", |c| c.compile_expr(&args[1], "R2"));
        self.emit("EQ R3 R1 R2");
        self.materialize_relation_result("R3", target_reg);
    }

    fn compile_atom_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");

        // Корпус розрізняє три спостережувані результати:
        // NIL -> (), інший атом -> (1), пара -> (0).
        self.emit("LOADI R13 0");
        self.emit("LOADI R12 1");
        self.emit("EQ R9 R12 R13"); // R9 = NIL
        self.emit("EQ R2 R1 R9"); // R2 = raw TRUE лише для NIL

        let non_nil_label = self.next_label("atom_non_nil");
        let end_label = self.next_label("atom_result_end");
        self.emit(&format!("JF R2 {}", non_nil_label));
        self.compile_expr(&Ir::Nil, target_reg);
        self.emit(&format!("JMP {}", end_label));

        self.emit(&format!("{}:", non_nil_label));
        self.emit("ATOM R3 R1");
        self.materialize_relation_result("R3", target_reg);
        self.emit(&format!("{}:", end_label));
    }

    fn compile_equal_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.preserve_across("R1", |c| c.compile_expr(&args[1], "R2"));
        self.used_equal = true;
        self.call_subroutine("cml_equal");
        self.materialize_relation_result("R15", target_reg);
    }

    fn compile_add_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.preserve_across("R1", |c| c.compile_expr(&args[1], "R2"));
        self.emit(&format!("ADD {} R1 R2", target_reg));
    }

    fn compile_sub_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.preserve_across("R1", |c| c.compile_expr(&args[1], "R2"));
        self.emit(&format!("SUB {} R1 R2", target_reg));
    }

    fn compile_list_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        for arg in args.iter().rev() {
            self.compile_expr(arg, "R1");
            self.emit("PUSH R1");
        }
        self.emit("MOV R1 0");
        for _ in 0..args.len() {
            self.emit("POP R2");
            self.emit("CONS R1 R2 R1");
        }
        if target_reg != "R1" {
            self.emit(&format!("MOV {} R1", target_reg));
        }
    }

    fn compile_caar_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.emit("CAR R1");
        self.emit("CAR R1");
        if target_reg != "R1" {
            self.emit(&format!("MOV {} R1", target_reg));
        }
    }

    fn compile_cadr_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.emit("CDR R1");
        self.emit("CAR R1");
        if target_reg != "R1" {
            self.emit(&format!("MOV {} R1", target_reg));
        }
    }

    fn compile_cddr_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.emit("CDR R1");
        self.emit("CDR R1");
        if target_reg != "R1" {
            self.emit(&format!("MOV {} R1", target_reg));
        }
    }

    fn compile_cadddr_mechanism(&mut self, args: &[Ir], target_reg: &str) {
        self.compile_expr(&args[0], "R1");
        self.emit("CDR R1");
        self.emit("CDR R1");
        self.emit("CDR R1");
        if target_reg != "R1" {
            self.emit(&format!("MOV {} R1", target_reg));
        }
    }

    fn compile_sid_call(&mut self, sid: sens::DomainIdentity, args: &[Ir], target_reg: &str) {
        // Exact DomainIdentity is the callable identity. Dispatch directly from that
        // identity to the private fpga-lisp mechanism; do not translate it
        // through PrimOp or any surface/backend name.
        if sid == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap()))
        {
            self.compile_atom_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b101).unwrap()))
        {
            self.compile_eq_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D9(sens::CoreD9::from_word(
                sens::Bit9::new(0b110100101).unwrap(),
            ))
        {
            // `equalp?` — ЧИСЛОВА рівність (`D9:110100101`, «числовий-рівність»),
            // а не структурна `equal?`. Раніше обидві тотожності збігалися з
            // `D8:11110111`, і друга гілка була недосяжною: `equal?` компілювався
            // як сирий `EQ`, а `compile_equal_mechanism` ніколи не викликався.
            self.compile_numeric_eq_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D8(sens::CoreD8::from_word(
                sens::Bit8::new(0b11110111).unwrap(),
            ))
        {
            self.compile_equal_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b111).unwrap()))
        {
            self.compile_cons_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b100).unwrap()))
        {
            self.compile_car_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b011).unwrap()))
        {
            self.compile_cdr_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01010).unwrap()))
        {
            self.compile_add_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01011).unwrap()))
        {
            self.compile_sub_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1110).unwrap()))
        {
            self.compile_list_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1000).unwrap()))
        {
            self.compile_caar_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1001).unwrap()))
        {
            self.compile_cadr_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0111).unwrap()))
        {
            self.compile_cddr_mechanism(args, target_reg);
        } else if sid
            == sens::DomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b100111).unwrap()))
        {
            self.compile_cadddr_mechanism(args, target_reg);
        } else {
            panic!("unsupported SID8 call in fpga-lisp compiler: {sid:?}");
        }
    }

    fn compile_generic_call(&mut self, func: &Ir, args: &[Ir], target_reg: &str) {
        self.emit("; CALL START");
        // 1. Evaluate arguments (support up to 8 args mapped to R1..R3, R5..R9)
        let arg_regs = ["R1", "R2", "R3", "R5", "R6", "R7", "R8", "R9"];
        let bound_arg_count = args.len().min(arg_regs.len());

        // Push each argument onto the R11 stack immediately after computing
        // it, before compiling the next one. A primitive call used as an
        // argument expression (+, cdr, eq, cons, equal?, ...) always
        // hardcodes R1/R2/R3 as scratch, regardless of its own target_reg --
        // so without this, evaluating argument i+1 could silently clobber
        // argument i's already-computed value still sitting in arg_regs[i]
        // (e.g. `(f (cdr values) (+ acc 1))`: `(+ acc 1)` clobbers R1, which
        // `(cdr values)` had just written its result into).
        // Пушимо кожен аргумент на стек R11 одразу після обчислення, до
        // компіляції наступного -- інакше примітив-аргумент (напр. `+`)
        // тихо затирає R1..R3 попереднього вже обчисленого аргументу.
        for (i, arg) in args.iter().enumerate() {
            if i < arg_regs.len() {
                self.compile_expr(arg, arg_regs[i]);
                self.push(arg_regs[i]);
            }
        }

        // 2. Evaluate the closure expression (into R15) while every computed
        // argument sits safely on the stack -- this also protects them from
        // cml_lookup's own R0/R1/R2 scratch use when func_expr is a symbol.
        self.compile_expr(func, "R15");

        // 3. Pop the arguments back off, in reverse push order.
        for reg in arg_regs.iter().take(bound_arg_count).rev() {
            self.pop(reg);
        }

        // R0 carries the complete evaluated argument list. Fixed-arity
        // lambdas keep using the fast argument registers; dotted and bare
        // parameter lists take their rest value from this structural form.
        // R0 несе повний список аргументів для variadic lambda.
        // R0 traegt die vollstaendige Argumentliste fuer variadische Lambdas.
        self.emit("LOADI R13 0");
        self.emit("LOADI R12 1");
        self.emit("EQ R0 R12 R13"); // R0 = NIL
        for reg in arg_regs.iter().take(args.len()).rev() {
            self.emit(&format!("CONS R0 {} R0", reg));
        }

        // Save ENV (R4) and Link Register (R14), jump into the closure body
        // (RET, not CALL: the target is a runtime label pointer in a
        // register, and RET's hardware form doesn't auto-link R14 the way
        // CALL does -- see docs/abi.md), then restore both on return.
        self.push("R4");
        self.push("R14");

        // Closure is (LABEL_PTR . CAPTURED_ENV)
        let ret_label = self.next_label("call_ret");
        self.emit("CAR R10 R15"); // Extract LABEL_PTR to R10
        self.emit("CDR R4 R15"); // Extract CAPTURED_ENV to R4 (current ENV register)

        self.emit(&format!("LOADI R14 {}", ret_label)); // Return address
        self.emit("RET R10"); // Indirect jump to lambda body

        self.emit(&format!("{}:", ret_label));
        self.pop("R14");
        self.pop("R4");

        self.emit(&format!("MOV {} R15", target_reg)); // Lambda returns in R15 by convention
        self.emit("; CALL END");
    }

    // (def name value) binds `name` in the current environment (R4) via the
    // fpga-lisp letrec pattern proven in M28/M29: extend R4 with a
    // placeholder pair (name . NIL) *before* compiling `value`, so a lambda
    // captures the extended frame and can look itself up by name; then
    // SETCDR-backpatch the placeholder's cdr to the compiled value. This is
    // the only mutation permitted after CONS allocates a cell (see fpga-lisp
    // M26). Only self-recursion is supported this way -- two mutually
    // recursive defs where the first calls the second before the second is
    // defined would need two-pass forward declaration, not implemented.
    // (def name value) прив'язує `name` у поточному середовищі (R4) через
    // letrec-патерн fpga-lisp (M28/M29): розширюємо R4 placeholder-парою
    // ДО компіляції value, потім SETCDR-бекпатчимо її cdr на скомпільоване
    // значення.
    fn compile_def(&mut self, name: &str, value: &Ir, target_reg: &str) {
        self.emit("; DEF START");
        self.emit("LOADI R13 0");
        self.emit("LOADI R12 1");
        self.emit("EQ R9 R12 R13"); // R9 = NIL
        self.emit(&format!("LOADSYM R12 {}", name));
        self.emit("CONS R13 R12 R9"); // R13 = ph_pair = (NAME . NIL)
        self.emit("CONS R4 R13 R4"); // env = (ph_pair . env) -- captured by `value` if it's a lambda
        self.emit("CONS R11 R13 R11"); // save ph_pair pointer across compiling `value`

        self.compile_expr(value, target_reg);

        self.emit("CAR R13 R11"); // restore ph_pair pointer
        self.emit("CDR R11 R11");
        self.emit(&format!("SETCDR R12 R13 {}", target_reg)); // backpatch: ph_pair.cdr = value
        self.emit("; DEF END");
    }

    // `let` is a derived Lisp form, not an FPGA primitive. Lower
    // (let ((name value) ...) body) to ((lambda (name ...) body) value ...).
    // `let` — похідна форма Lisp, а не примітив FPGA.
    // `let` ist eine abgeleitete Lisp-Form, keine FPGA-Primitive.
    fn compile_let(&mut self, bindings: &[(String, Ir)], body: &Ir, target_reg: &str) {
        let params = Params::Fixed(bindings.iter().map(|(name, _)| name.clone()).collect());
        let values: Vec<Ir> = bindings.iter().map(|(_, value)| value.clone()).collect();
        let lambda = Ir::Lambda {
            params,
            body: Box::new(body.clone()),
        };
        self.compile_generic_call(&lambda, &values, target_reg);
    }

    fn compile_quoted(&mut self, q: &Quoted, target_reg: &str) {
        match q {
            Quoted::Int(n) => self.emit_integer_literal(*n, target_reg),
            // Недосяжно після fail-closed у validate_quoted; тримаємо як
            // запобіжник, як для Float/Rational нижче.
            Quoted::Str(_) => unreachable!("Quoted::Str відхиляється у validate_quoted"),
            // fpga-lisp keys its symbol/label table on the uppercased form,
            // exactly as before cml#13 -- unaffected by that fix, which is
            // scoped to backends that need my-lisp's own exact spelling.
            Quoted::Sym { uppercased, .. } => {
                self.emit(&format!("LOADSYM {} {}", target_reg, uppercased))
            }
            Quoted::Nil => {
                self.emit("LOADI R13 0");
                self.emit("LOADI R12 1");
                self.emit(&format!("EQ {} R12 R13", target_reg));
            }
            Quoted::List(list) => {
                self.emit("LOADI R13 0");
                self.emit("LOADI R12 1");
                self.emit(&format!("EQ {} R12 R13", target_reg));
                for item in list.iter().rev() {
                    self.emit(&format!("CONS R11 {} R11", target_reg)); // Push accumulated list tail
                    self.compile_quoted(item, target_reg); // Evaluate item into target_reg
                    self.emit("CAR R12 R11"); // Pop list tail into R12
                    self.emit("CDR R11 R11");
                    self.emit(&format!("CONS {} {} R12", target_reg, target_reg)); // target_reg = cons(item, tail)
                }
            }
            Quoted::DottedList(list, tail) => {
                self.compile_quoted(tail, target_reg);
                for item in list.iter().rev() {
                    self.emit(&format!("CONS R11 {} R11", target_reg)); // Push accumulated list tail
                    self.compile_quoted(item, target_reg); // Evaluate item into target_reg
                    self.emit("CAR R12 R11"); // Pop list tail into R12
                    self.emit("CDR R11 R11");
                    self.emit(&format!("CONS {} {} R12", target_reg, target_reg)); // target_reg = cons(item, tail)
                }
            }
            Quoted::Float(_) => unreachable!("Quoted::Float rejected by validate_quoted"),
            Quoted::Rational(_, _) => unreachable!("Quoted::Rational rejected by validate_quoted"),
        }
    }

    fn compile_cond(&mut self, branches: &[(Ir, Ir)], target_reg: &str) {
        let end_label = self.next_label("cond_end");

        for (test, body) in branches {
            let next_label = self.next_label("cond_next");

            self.compile_expr(test, "R1");

            // fpga-lisp's JF treats 0 as falsy, but my-lisp requires 0 to be truthy.
            // We generate a strict NIL check by creating NIL and comparing against it twice.
            // R9 is scratch here, not R4: R4 is the ENV register, and this NIL-check
            // runs unconditionally for every branch (even ones not taken), so clobbering
            // R4 here destroyed the environment before a taken branch's body could look
            // up any variable or recursive call in it -- the actual cause of self-recursive
            // `def` failing with RESULT_ERROR:Type (env lookups saw an empty/NIL env).
            self.emit("LOADI R2 0");
            self.emit("LOADI R3 1");
            self.emit("EQ R9 R2 R3"); // R9 = NIL

            self.emit("EQ R2 R1 R9"); // R2 = TRUE if R1 was NIL, else NIL
            self.emit("EQ R3 R2 R9"); // R3 = TRUE if R1 was NOT NIL, else NIL

            self.emit(&format!("JF R3 {}", next_label));

            self.compile_expr(body, target_reg);
            self.emit(&format!("JMP {}", end_label));

            self.emit(&format!("{}:", next_label));
        }
        self.emit(&format!("{}:", end_label));
    }

    fn compile_cond_match(&mut self, branches: &[(Ir, Quoted, Ir)], target_reg: &str) {
        let end_label = self.next_label("cond_match_end");

        for (query, expected, body) in branches {
            let next_label = self.next_label("cond_match_next");
            self.compile_expr(query, "R1");
            self.preserve_across("R1", |c| c.compile_quoted(expected, "R2"));
            self.used_equal = true;
            self.call_subroutine("cml_equal");
            self.emit(&format!("JF R15 {}", next_label));
            self.compile_expr(body, target_reg);
            self.emit(&format!("JMP {}", end_label));
            self.emit(&format!("{}:", next_label));
        }
        // Canonical control law: if no explicit query/result pair matches,
        // the value is Canon 0 (). Matched bodies jump over this fallthrough.
        self.compile_expr(&Ir::Nil, target_reg);
        self.emit(&format!("{}:", end_label));
    }

    fn compile_lambda(&mut self, params: &Params, body: &Ir, target_reg: &str) {
        let lambda_label = self.next_label("lambda_body");
        let skip_label = self.next_label("lambda_skip");

        self.emit("; LAMBDA START");
        self.emit(&format!("LOADI R15 {}", lambda_label));
        self.emit(&format!("CONS {} R15 R4", target_reg)); // Closure = (LABEL_PTR . ENV)
        self.emit(&format!("JMP {}", skip_label));

        self.emit(&format!("{}:", lambda_label));
        // Lambda Body
        // We must bind parameters (up to 3 mapped from R1, R2, R3)
        // We bind parameters mapped from R1..R3, R5..R9
        let arg_regs = ["R1", "R2", "R3", "R5", "R6", "R7", "R8", "R9"];

        match params {
            Params::Fixed(names) => {
                for (i, name) in names.iter().enumerate() {
                    if i < arg_regs.len() {
                        self.emit(&format!("LOADSYM R12 {}", name));
                        self.emit(&format!("CONS R13 R12 {}", arg_regs[i])); // (param_sym . arg_val)
                        self.emit("CONS R4 R13 R4"); // env = (pair . env)
                    }
                }
            }
            Params::Variadic { fixed, rest } => {
                // Normal params
                for (i, name) in fixed.iter().enumerate() {
                    if i < arg_regs.len() {
                        self.emit(&format!("LOADSYM R12 {}", name));
                        self.emit(&format!("CONS R13 R12 {}", arg_regs[i])); // (param_sym . arg_val)
                        self.emit("CONS R4 R13 R4"); // env = (pair . env)
                    }
                }
                // Variable arity tail: bind rest of args into a list
                self.emit("MOV R10 R0");
                for _ in 0..fixed.len() {
                    self.emit("CDR R10 R10");
                }

                self.emit(&format!("LOADSYM R12 {}", rest));
                self.emit("CONS R13 R12 R10"); // (param_sym . rest_args_list)
                self.emit("CONS R4 R13 R4"); // env = (pair . env)
            }
            Params::AllRest(rest) => {
                self.emit(&format!("LOADSYM R12 {}", rest));
                self.emit("CONS R13 R12 R0");
                self.emit("CONS R4 R13 R4");
            }
        }

        self.compile_expr(body, "R15"); // Return value in R15
        // Note: Caller saved return address in R14
        self.emit("RET R14");

        self.emit(&format!("{}:", skip_label));
        self.emit("; LAMBDA END");
    }

    fn emit_cml_lookup(&mut self) {
        self.emit("");
        self.emit("cml_lookup:");
        self.emit("; input: R12 = target symbol ID");
        self.emit("; input: R13 = environment list");
        self.emit("; output: R15 = value");
        self.emit("CAR R0 R13");
        self.emit("CAR R1 R0");
        self.emit("EQ  R2 R1 R12");
        self.emit("JF  R2 cml_lookup_next");
        self.emit("CDR R15 R0");
        self.emit("RET R14");
        self.emit("cml_lookup_next:");
        self.emit("CDR R13 R13");
        self.emit("JMP cml_lookup");
    }

    // Structural equality without letrec/recursion: an explicit worklist of
    // (a . b) pairs pushed onto the shared stack register R11, drained
    // iteratively back to the R11 value observed on entry. The caller may
    // already have saved its link register on R11; that caller-owned prefix
    // is a stack base, never part of this subroutine's worklist.
    // Структурна рівність без letrec/рекурсії: явний worklist пар (a . b)
    // на спільному регістрі-стеку R11.
    // Strukturelle Gleichheit ohne letrec/Rekursion: explizite Arbeitsliste
    // von (a . b)-Paaren auf dem gemeinsamen Stapelregister R11.
    fn emit_cml_equal(&mut self) {
        self.emit("");
        self.emit("cml_equal:");
        self.emit("; input: R1 = a, R2 = b");
        self.emit("; output: R15 = TRUE/NIL");
        self.emit("MOV R10 R11"); // caller-owned stack base; do not consume it
        self.emit("CONS R12 R1 R2");
        self.emit("CONS R11 R12 R11"); // push initial (a . b)
        self.emit("LOADI R15 0");
        self.emit("ATOM R15 R15"); // R15 = TRUE (running result)

        self.emit("cml_equal_loop:");
        self.emit("EQ R6 R11 R10"); // TRUE iff our worklist returned to entry base
        self.emit("JF R6 cml_equal_pop");
        self.emit("JMP cml_equal_done");

        self.emit("cml_equal_pop:");
        self.emit("CAR R12 R11"); // top pair
        self.emit("CDR R11 R11"); // pop
        self.emit("CAR R1 R12");
        self.emit("CDR R2 R12");

        self.emit("ATOM R5 R1");
        self.emit("ATOM R6 R2");
        self.emit("JF R5 cml_equal_a_not_atom");
        self.emit("JF R6 cml_equal_mismatch"); // a atom, b cons
        self.emit("EQ R7 R1 R2");
        self.emit("JF R7 cml_equal_setfail");
        self.emit("JMP cml_equal_loop");

        self.emit("cml_equal_a_not_atom:");
        self.emit("JF R6 cml_equal_both_cons"); // a cons, b atom -> mismatch below
        self.emit("JMP cml_equal_mismatch");

        self.emit("cml_equal_both_cons:");
        self.emit("CAR R7 R1");
        self.emit("CAR R8 R2");
        self.emit("CONS R9 R7 R8");
        self.emit("CONS R11 R9 R11"); // push (car a . car b)
        self.emit("CDR R7 R1");
        self.emit("CDR R8 R2");
        self.emit("CONS R9 R7 R8");
        self.emit("CONS R11 R9 R11"); // push (cdr a . cdr b)
        self.emit("JMP cml_equal_loop");

        self.emit("cml_equal_mismatch:");
        self.emit("cml_equal_setfail:");
        self.emit("LOADI R13 0");
        self.emit("LOADI R12 1");
        self.emit("EQ R15 R12 R13"); // R15 = NIL, keep draining
        self.emit("JMP cml_equal_loop");

        self.emit("cml_equal_done:");
        self.emit("RET R14");
    }

    // fpga-lisp's assembler encodes LOADI's immediate as a bare 16-bit
    // field (`imm & 0xFFFF`), with no sign extension into the fixnum
    // value's wider field -- `LOADI R2 -1` loads 0xFFFF (65535), not the
    // register-width two's-complement -1. Negative literals must instead
    // be built with a real ALU op (SUB is register-register, no immediate
    // truncation) so the tagged word downstream ops see is the hardware's
    // actual negative representation. R13 is this codebase's established
    // disposable scratch register (see the NIL/TRUE-construction idiom
    // used throughout).
    // Асемблер fpga-lisp кодує LOADI-immediate як голе 16-бітне поле, без
    // sign extension -- `LOADI R2 -1` завантажує 0xFFFF, не справжнє
    // two's-complement -1. Від'ємні літерали будуємо через SUB (rr-опція,
    // без обрізання immediate).
    fn emit_integer_literal(&mut self, n: i64, target_reg: &str) {
        if n >= 0 {
            self.emit(&format!("LOADI {} {}", target_reg, n));
        } else {
            self.emit(&format!("LOADI {} 0", target_reg));
            self.emit(&format!("LOADI R13 {}", -n));
            self.emit(&format!("SUB {} {} R13", target_reg, target_reg));
        }
    }

    fn emit(&mut self, instr: &str) {
        self.output.push(instr.to_string());
    }
}
