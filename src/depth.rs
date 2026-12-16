//! Bounded, iterative structural-depth checks shared by CML frontends and backends.
//!
//! The guard uses an explicit worklist so it does not recurse on the tree it checks.

use crate::ast::Expr;
use crate::ir::{Ir, Quoted};

/// Maximum number of nested AST/IR containers admitted by the legacy pipeline.
pub const MAX_NESTING_DEPTH: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NestingLimitExceeded {
    pub found_depth: usize,
    pub max_depth: usize,
}

impl std::fmt::Display for NestingLimitExceeded {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "maximum nesting depth exceeded: found {}, maximum {}",
            self.found_depth, self.max_depth
        )
    }
}

impl std::error::Error for NestingLimitExceeded {}

/// Check an AST forest without using the Rust call stack.
pub fn check_ast_depth(expressions: &[Expr]) -> Result<(), NestingLimitExceeded> {
    let mut pending: Vec<(&Expr, usize)> = expressions
        .iter()
        .map(|expression| (expression, 0))
        .collect();

    while let Some((expression, depth)) = pending.pop() {
        if depth > MAX_NESTING_DEPTH {
            return Err(NestingLimitExceeded {
                found_depth: depth,
                max_depth: MAX_NESTING_DEPTH,
            });
        }

        match expression {
            Expr::List(items) => {
                pending.extend(items.iter().map(|item| (item, depth + 1)));
            }
            Expr::DottedList(items, tail) => {
                pending.extend(items.iter().map(|item| (item, depth + 1)));
                pending.push((tail, depth + 1));
            }
            Expr::Sid(_)
            | Expr::DomainIdentity(_)
            | Expr::Integer(_)
            | Expr::Rational(_, _)
            | Expr::Symbol(_)
            | Expr::String(_)
            | Expr::NumericBuffer(_) => {}
        }
    }

    Ok(())
}

/// Check executable IR and quoted data without using the Rust call stack.
pub fn check_ir_depth(program: &[Ir]) -> Result<(), NestingLimitExceeded> {
    enum Node<'a> {
        Ir(&'a Ir, usize),
        Quoted(&'a Quoted, usize),
    }

    let mut pending: Vec<Node<'_>> = program.iter().map(|ir| Node::Ir(ir, 0)).collect();

    while let Some(node) = pending.pop() {
        match node {
            Node::Ir(ir, depth) => {
                if depth > MAX_NESTING_DEPTH {
                    return Err(NestingLimitExceeded {
                        found_depth: depth,
                        max_depth: MAX_NESTING_DEPTH,
                    });
                }

                let child_depth = depth + 1;
                match ir {
                    Ir::Lambda { body, .. } | Ir::Def { value: body, .. } => {
                        pending.push(Node::Ir(body, child_depth));
                    }
                    Ir::App { func, args } => {
                        pending.push(Node::Ir(func, child_depth));
                        pending.extend(args.iter().map(|arg| Node::Ir(arg, child_depth)));
                    }
                    Ir::Cond { branches } => {
                        for (test, body) in branches {
                            pending.push(Node::Ir(test, child_depth));
                            pending.push(Node::Ir(body, child_depth));
                        }
                    }
                    Ir::CondMatch { branches } => {
                        for (query, expected, body) in branches {
                            pending.push(Node::Ir(query, child_depth));
                            pending.push(Node::Quoted(expected, child_depth));
                            pending.push(Node::Ir(body, child_depth));
                        }
                    }
                    Ir::Let { bindings, body } => {
                        pending.extend(
                            bindings
                                .iter()
                                .map(|(_, value)| Node::Ir(value, child_depth)),
                        );
                        pending.push(Node::Ir(body, child_depth));
                    }
                    Ir::Prim { args, .. }
                    | Ir::MachinePrim { args, .. }
                    | Ir::TailSelfCall { args } => {
                        pending.extend(args.iter().map(|arg| Node::Ir(arg, child_depth)));
                    }
                    Ir::Quote(quoted) => pending.push(Node::Quoted(quoted, child_depth)),
                    Ir::Sid(_)
                    | Ir::Int(_)
                    | Ir::Float(_)
                    | Ir::Rational(_, _)
                    | Ir::String(_)
                    | Ir::Buffer(_)
                    | Ir::Nil
                    | Ir::True
                    | Ir::PredicateBit(_)
                    | Ir::Var(_)
                    | Ir::Builtin(_) => {}
                }
            }
            Node::Quoted(quoted, depth) => {
                if depth > MAX_NESTING_DEPTH {
                    return Err(NestingLimitExceeded {
                        found_depth: depth,
                        max_depth: MAX_NESTING_DEPTH,
                    });
                }

                let child_depth = depth + 1;
                match quoted {
                    Quoted::List(items) => {
                        pending.extend(items.iter().map(|item| Node::Quoted(item, child_depth)));
                    }
                    Quoted::DottedList(items, tail) => {
                        pending.extend(items.iter().map(|item| Node::Quoted(item, child_depth)));
                        pending.push(Node::Quoted(tail, child_depth));
                    }
                    Quoted::Int(_)
                    | Quoted::Float(_)
                    | Quoted::Rational(_, _)
                    | Quoted::Sym { .. }
                    | Quoted::Str(_)
                    | Quoted::Nil => {}
                }
            }
        }
    }

    Ok(())
}
