// Macro expansion: a compile-time-only pass, run before `Compiler::compile`.
// `defmacro` bodies are evaluated over unevaluated argument ASTs using a
// tiny meta-evaluator (quote/cons/car/cdr/atom/eq/cond), then the resulting
// Expr replaces the call site and is expanded again (for nested macros)
// before ever reaching the FPGA compiler.
// Розгортання макросів — прохід лише на етапі компіляції, до Compiler::compile.
// Erweiterung von Makros — ein reiner Kompilierzeit-Durchlauf vor Compiler::compile.

use crate::ast::Expr;
use std::collections::HashMap;
use std::fmt;

/// Errors that can occur during macro expansion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacroError {
    /// An unbound symbol was referenced in a macro body.
    UnboundSymbol(String),
    /// A list form in a macro body didn't start with a symbol operator.
    ExpectedOperator,
    /// `car` was applied to a non-pair expression.
    CarOfNonPair,
    /// `cdr` was applied to a non-pair expression.
    CdrOfNonPair,
    /// An operator or macro call received a non-matching number of arguments.
    InvalidArity {
        form: String,
        expected: String,
        actual: usize,
    },
    /// A `defmacro` form is malformed rather than an ordinary function call.
    InvalidDefmacro(String),
    /// A macro parameter list is not a supported symbol/fixed/rest shape.
    InvalidMacroParameters(String),
    /// A cond clause is not a proper list.
    InvalidCondClause { index: usize },
    /// An unsupported form was encountered in a macro body.
    UnsupportedForm(String),
}

impl fmt::Display for MacroError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MacroError::UnboundSymbol(s) => write!(f, "macro body: unbound symbol `{s}`"),
            MacroError::ExpectedOperator => write!(f, "macro body: expected operator symbol"),
            MacroError::CarOfNonPair => write!(f, "macro body: car of non-pair"),
            MacroError::CdrOfNonPair => write!(f, "macro body: cdr of non-pair"),
            MacroError::InvalidArity {
                form,
                expected,
                actual,
            } => write!(
                f,
                "macro expansion: `{form}` expects {expected} argument(s), got {actual}"
            ),
            MacroError::InvalidDefmacro(reason) => {
                write!(f, "macro definition: {reason}")
            }
            MacroError::InvalidMacroParameters(reason) => {
                write!(f, "macro definition: invalid parameter list: {reason}")
            }
            MacroError::InvalidCondClause { index } => {
                write!(f, "macro body: cond clause #{index} must be a proper list")
            }
            MacroError::UnsupportedForm(form) => {
                write!(f, "macro body: unsupported form `{form}`")
            }
        }
    }
}

impl std::error::Error for MacroError {}

struct MacroDef {
    params: Expr,
    body: Expr,
}

pub struct MacroExpander {
    macros: HashMap<String, MacroDef>,
}

fn is_nil(expr: &Expr) -> bool {
    matches!(expr, Expr::List(l) if l.is_empty())
}

fn nil() -> Expr {
    Expr::List(Vec::new())
}

fn truthy(cond: bool) -> Expr {
    if cond {
        Expr::Symbol("T".to_string())
    } else {
        nil()
    }
}

fn cons_expr(head: Expr, tail: Expr) -> Expr {
    match tail {
        Expr::List(mut list) => {
            list.insert(0, head);
            Expr::List(list)
        }
        Expr::DottedList(mut list, dtail) => {
            list.insert(0, head);
            Expr::DottedList(list, dtail)
        }
        other => Expr::DottedList(vec![head], Box::new(other)),
    }
}

fn split(expr: &Expr) -> Option<(Expr, Expr)> {
    match expr {
        Expr::List(list) if !list.is_empty() => {
            let head = list[0].clone();
            let tail = Expr::List(list[1..].to_vec());
            Some((head, tail))
        }
        Expr::DottedList(list, dtail) if !list.is_empty() => {
            let head = list[0].clone();
            let tail = if list.len() == 1 {
                (**dtail).clone()
            } else {
                Expr::DottedList(list[1..].to_vec(), dtail.clone())
            };
            Some((head, tail))
        }
        _ => None,
    }
}

fn validate_macro_parameters(params: &Expr) -> Result<(), MacroError> {
    let validate_names = |names: &[Expr]| -> Result<(), MacroError> {
        for (index, name) in names.iter().enumerate() {
            if !matches!(name, Expr::Symbol(_)) {
                return Err(MacroError::InvalidMacroParameters(format!(
                    "fixed parameter #{index} must be a symbol"
                )));
            }
        }
        Ok(())
    };

    match params {
        Expr::Symbol(_) => Ok(()),
        Expr::List(names) => validate_names(names),
        Expr::DottedList(names, tail) => {
            validate_names(names)?;
            if !matches!(tail.as_ref(), Expr::Symbol(_)) {
                return Err(MacroError::InvalidMacroParameters(
                    "rest parameter after dot must be a symbol".to_string(),
                ));
            }
            Ok(())
        }
        _ => Err(MacroError::InvalidMacroParameters(
            "expected a symbol, a list of symbols, or a dotted rest list".to_string(),
        )),
    }
}

impl MacroExpander {
    pub fn new() -> Self {
        MacroExpander {
            macros: HashMap::new(),
        }
    }

    pub fn process(&mut self, exprs: &[Expr]) -> Result<Vec<Expr>, MacroError> {
        let mut out = Vec::new();
        for expr in exprs {
            if let Some((name, params, body)) = as_defmacro(expr)? {
                self.macros.insert(name, MacroDef { params, body });
            } else {
                out.push(self.expand(expr)?);
            }
        }
        Ok(out)
    }

    fn expand(&self, expr: &Expr) -> Result<Expr, MacroError> {
        match expr {
            Expr::List(list) if !list.is_empty() => {
                if let Expr::Symbol(name) = &list[0] {
                    if name == "quote" {
                        return Ok(expr.clone());
                    }
                    if let Some(mac) = self.macros.get(name) {
                        let bindings = bind_params(name, &mac.params, &list[1..])?;
                        let expanded_value = eval_macro_body(&mac.body, &bindings)?;
                        return self.expand(&expanded_value);
                    }
                }
                Ok(Expr::List(
                    list.iter()
                        .map(|e| self.expand(e))
                        .collect::<Result<Vec<_>, _>>()?,
                ))
            }
            _ => Ok(expr.clone()),
        }
    }
}

fn as_defmacro(expr: &Expr) -> Result<Option<(String, Expr, Expr)>, MacroError> {
    let Expr::List(list) = expr else {
        return Ok(None);
    };
    if !matches!(list.first(), Some(Expr::Symbol(keyword)) if keyword == "defmacro") {
        return Ok(None);
    }

    let actual = list.len().saturating_sub(1);
    if actual != 3 {
        return Err(MacroError::InvalidArity {
            form: "defmacro".to_string(),
            expected: "3".to_string(),
            actual,
        });
    }

    let Expr::Symbol(name) = &list[1] else {
        return Err(MacroError::InvalidDefmacro(
            "macro name must be a symbol".to_string(),
        ));
    };
    validate_macro_parameters(&list[2])?;

    Ok(Some((name.clone(), list[2].clone(), list[3].clone())))
}

fn bind_params(
    macro_name: &str,
    params: &Expr,
    args: &[Expr],
) -> Result<HashMap<String, Expr>, MacroError> {
    let mut env = HashMap::new();
    match params {
        Expr::Symbol(name) => {
            env.insert(name.clone(), Expr::List(args.to_vec()));
        }
        Expr::List(names) => {
            if args.len() != names.len() {
                return Err(MacroError::InvalidArity {
                    form: format!("macro {macro_name}"),
                    expected: names.len().to_string(),
                    actual: args.len(),
                });
            }
            for (name, arg) in names.iter().zip(args.iter()) {
                let Expr::Symbol(name) = name else {
                    return Err(MacroError::InvalidMacroParameters(
                        "fixed parameter must be a symbol".to_string(),
                    ));
                };
                env.insert(name.clone(), arg.clone());
            }
        }
        Expr::DottedList(names, tail) => {
            if args.len() < names.len() {
                return Err(MacroError::InvalidArity {
                    form: format!("macro {macro_name}"),
                    expected: format!("at least {}", names.len()),
                    actual: args.len(),
                });
            }
            for (name, arg) in names.iter().zip(args.iter()) {
                let Expr::Symbol(name) = name else {
                    return Err(MacroError::InvalidMacroParameters(
                        "fixed parameter before dot must be a symbol".to_string(),
                    ));
                };
                env.insert(name.clone(), arg.clone());
            }
            let Expr::Symbol(tail_name) = tail.as_ref() else {
                return Err(MacroError::InvalidMacroParameters(
                    "rest parameter after dot must be a symbol".to_string(),
                ));
            };
            let rest = args.iter().skip(names.len()).cloned().collect();
            env.insert(tail_name.clone(), Expr::List(rest));
        }
        _ => {
            return Err(MacroError::InvalidMacroParameters(
                "expected a symbol, a list of symbols, or a dotted rest list".to_string(),
            ));
        }
    }
    Ok(env)
}

fn require_arity(form: &str, list: &[Expr], expected: usize) -> Result<(), MacroError> {
    let actual = list.len().saturating_sub(1);
    if actual != expected {
        return Err(MacroError::InvalidArity {
            form: form.to_string(),
            expected: expected.to_string(),
            actual,
        });
    }
    Ok(())
}

fn eval_macro_body(expr: &Expr, env: &HashMap<String, Expr>) -> Result<Expr, MacroError> {
    match expr {
        Expr::Sid(_)
        | Expr::DomainIdentity(_)
        | Expr::Integer(_)
        | Expr::Rational(_, _)
        | Expr::String(_)
        | Expr::NumericBuffer(_) => Ok(expr.clone()),
        Expr::Symbol(s) => {
            let upper = s.to_uppercase();
            if upper == "NIL" {
                Ok(nil())
            } else if upper == "T" {
                Ok(expr.clone())
            } else {
                Ok(env
                    .get(s)
                    .ok_or_else(|| MacroError::UnboundSymbol(s.clone()))?
                    .clone())
            }
        }
        Expr::DottedList(_, _) => Ok(expr.clone()),
        Expr::List(list) => {
            if list.is_empty() {
                return Ok(nil());
            }
            let Expr::Symbol(op) = &list[0] else {
                return Err(MacroError::ExpectedOperator);
            };
            match op.as_str() {
                "quote" => {
                    require_arity("quote", list, 1)?;
                    Ok(list[1].clone())
                }
                "cons" => {
                    require_arity("cons", list, 2)?;
                    let head = eval_macro_body(&list[1], env)?;
                    let tail = eval_macro_body(&list[2], env)?;
                    Ok(cons_expr(head, tail))
                }
                "car" => {
                    require_arity("car", list, 1)?;
                    split(&eval_macro_body(&list[1], env)?)
                        .map(|(h, _)| h)
                        .ok_or(MacroError::CarOfNonPair)
                }
                "cdr" => {
                    require_arity("cdr", list, 1)?;
                    split(&eval_macro_body(&list[1], env)?)
                        .map(|(_, t)| t)
                        .ok_or(MacroError::CdrOfNonPair)
                }
                "atom" => {
                    require_arity("atom", list, 1)?;
                    Ok(truthy(
                        split(&eval_macro_body(&list[1], env)?).is_none(),
                    ))
                }
                "eq" => {
                    require_arity("eq", list, 2)?;
                    let a = eval_macro_body(&list[1], env)?;
                    let b = eval_macro_body(&list[2], env)?;
                    Ok(truthy(a == b))
                }
                "cond" => {
                    for (index, branch) in list[1..].iter().enumerate() {
                        let Expr::List(pair) = branch else {
                            return Err(MacroError::InvalidCondClause { index });
                        };
                        if pair.len() != 2 {
                            return Err(MacroError::InvalidArity {
                                form: format!("cond clause #{index}"),
                                expected: "2".to_string(),
                                actual: pair.len(),
                            });
                        }
                        let test = eval_macro_body(&pair[0], env)?;
                        if !is_nil(&test) {
                            return eval_macro_body(&pair[1], env);
                        }
                    }
                    Ok(nil())
                }
                other => Err(MacroError::UnsupportedForm(other.to_string())),
            }
        }
    }
}
