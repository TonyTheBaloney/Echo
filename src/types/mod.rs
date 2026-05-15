use std::{collections::HashMap, rc::Rc};

use chumsky::span::SimpleSpan;

use crate::parser::{BinaryOp, Expr, Statement};

type Env<'src> = HashMap<&'src str, TypeVar>;

// A few type definitions to be used by our parsers below
pub type Span = SimpleSpan;
pub type Spanned<T> = (T, Span);

#[derive(Clone, Debug, PartialEq, Copy)]
struct TypeVar(usize);

#[derive(Clone, Debug)]
pub enum TypeInfo {
    Unknown,
    Ref(TypeVar),
    Num,
    Bool,
    Func(TypeVar, TypeVar),
}

#[derive(Debug)]
pub enum Type {
    Num,
    Bool,
    Func(Box<Type>, Box<Type>),
}

pub struct Solver {
    src: Rc<String>,
    pub vars: Vec<(TypeInfo, SimpleSpan)>,
}

impl Solver {
    pub fn new(src: Rc<String>) -> Solver {
        Solver {
            src: src,
            vars: Vec::new(),
        }
    }

    fn find(&mut self, var: TypeVar) -> TypeVar {
        match self.vars[var.0].0 {
            TypeInfo::Ref(ref other) => {
                let root: TypeVar = self.find(*other);
                self.vars[var.0].0 = TypeInfo::Ref(root);
                root
            }
            _ => var,
        }
    }

    fn unify(&mut self, a: TypeVar, b: TypeVar) -> Result<(), String> {
        let a: TypeVar = self.find(a);
        let b: TypeVar = self.find(b);
        if a == b {
            return Ok(());
        }
        let (a_info, a_span) = self.vars[a.0].clone();
        let (b_info, b_span) = self.vars[b.0].clone();
        match (a_info, b_info) {
            (TypeInfo::Unknown, _) => {
                if self.occurs(a, b) {
                    return Err("Occurs check failed".to_string());
                }
                self.vars[a.0] = (TypeInfo::Ref(b), a_span);
                Ok(())
            }
            (_, TypeInfo::Unknown) => {
                if self.occurs(a, b) {
                    return Err("Occurs check failed".to_string());
                }
                self.vars[b.0] = (TypeInfo::Ref(a), b_span);
                Ok(())
            }
            (TypeInfo::Num, TypeInfo::Num) => Ok(()),
            (TypeInfo::Bool, TypeInfo::Bool) => Ok(()),
            (TypeInfo::Func(a_arg, a_ret), TypeInfo::Func(b_arg, b_ret)) => {
                self.unify(a_arg, b_arg)?;
                self.unify(a_ret, b_ret)
            }
            _ => {
                let (_, span_a) = &self.vars[a.0];
                let (_, span_b) = &self.vars[b.0];

                let snippet_a = &self.src[span_a.start..span_a.end];
                let snippet_b = &self.src[span_b.start..span_b.end];

                Err(format!(
                    "Type mismatch between `{}` and `{}`",
                    snippet_a, snippet_b
                ))
            }
        }
    }

    fn occurs(&mut self, var: TypeVar, in_var: TypeVar) -> bool {
        let in_var: TypeVar = self.find(in_var);

        match self.vars[in_var.0].0.clone() {
            TypeInfo::Ref(other) => self.occurs(var, other),
            TypeInfo::Func(arg, ret) => self.occurs(var, arg) || self.occurs(var, ret),
            _ => var == in_var,
        }
    }

    fn fresh(&mut self, span: SimpleSpan) -> TypeVar {
        let var: TypeVar = TypeVar(self.vars.len());
        self.vars.push((TypeInfo::Unknown, span));
        var
    }
}

pub fn infer_program<'src>(solver: &mut Solver, program: &[Statement<'src>]) -> Result<(), String> {
    let mut env: Env<'src> = HashMap::new();
    for stmt in program {
        infer_stmt(solver, &mut env, stmt)?;
    }
    Ok(())
}

pub fn infer_stmt<'src>(
    solver: &mut Solver,
    env: &mut Env<'src>,
    stmt: &Statement<'src>,
) -> Result<(), String> {
    match stmt {
        Statement::Let { name, rhs, then } => {
            let rhs_type = infer_expr(solver, env, rhs)?;
            env.insert(name, rhs_type);
            if let Some(then) = then {
                infer_stmt(solver, env, then)?;
            }
            Ok(())
        }
        Statement::Fn { name, args, body } => {
            let arg_types: Vec<TypeVar> = args
                .iter()
                .map(|_| solver.fresh(SimpleSpan::default()))
                .collect();
            let ret_type = solver.fresh(SimpleSpan::default());
            env.insert(name, TypeVar(arg_types.len() + 1)); // Placeholder for function type
            for (arg_name, arg_type) in args.iter().zip(arg_types.iter()) {
                env.insert(arg_name, *arg_type);
            }
            let body_type = infer_expr(solver, env, body)?;
            solver.unify(ret_type, body_type)?;
            Ok(())
        }
        Statement::Expr(expr) => infer_expr(solver, env, expr).map(|_| ()),
    }
}

fn infer_expr<'src>(
    solver: &mut Solver,
    env: &mut Env<'src>,
    expr: &Expr<'src>,
) -> Result<TypeVar, String> {
    match expr {
        Expr::Number(_) => {
            let tv = solver.fresh(SimpleSpan::default());
            solver.vars[tv.0].0 = TypeInfo::Num;
            Ok(tv)
        }
        Expr::Bool(_) => {
            let tv = solver.fresh(SimpleSpan::default());
            solver.vars[tv.0].0 = TypeInfo::Bool;
            Ok(tv)
        }
        Expr::Identifier(name) => env
            .get(name)
            .copied()
            .ok_or_else(|| format!("Undefined variable: {}", name)),
        Expr::Binary(lhs, op, rhs) => {
            let l = infer_expr(solver, env, lhs)?;
            let r = infer_expr(solver, env, rhs)?;
            let result = solver.fresh(SimpleSpan::default());

            match op {
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                    let num = solver.fresh(SimpleSpan::default());
                    solver.vars[num.0].0 = TypeInfo::Num;

                    solver.unify(l, num)?;
                    solver.unify(r, num)?;
                    solver.unify(result, num)?;
                }

                BinaryOp::Eq | BinaryOp::NotEq => {
                    solver.unify(l, r)?;
                    let bool_ty = solver.fresh(SimpleSpan::default());
                    solver.vars[bool_ty.0].0 = TypeInfo::Bool;
                    solver.unify(result, bool_ty)?;
                }

                BinaryOp::Lt | BinaryOp::Gt | BinaryOp::Lte | BinaryOp::Gte => {
                    let num = solver.fresh(SimpleSpan::default());
                    solver.vars[num.0].0 = TypeInfo::Num;

                    solver.unify(l, num)?;
                    solver.unify(r, num)?;

                    let bool_ty = solver.fresh(SimpleSpan::default());
                    solver.vars[bool_ty.0].0 = TypeInfo::Bool;
                    solver.unify(result, bool_ty)?;
                }
            }

            Ok(result)
        }
        _ => Err(format!("Unsupported expression: {:?}", expr)),
    }
}
