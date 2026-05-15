use chumsky::container::Seq;

use crate::parser::{self, Program};

use std::{collections::HashMap};

#[derive(Debug)]
pub struct StackFrame<'src>  {
    pub variables: std::collections::HashMap<String, parser::Expr<'src>>,
    pub functions: std::collections::HashMap<String, parser::Expr<'src>>,
    pub return_address: Option<&'src StackFrame<'src>>,
}


pub(crate) struct Runtime<'src> {
    pub function_stack: Vec<StackFrame<'src>>,
}

impl<'src> Runtime<'src> {
    pub fn new() -> Self {
        let initial_frame: StackFrame<'src> = StackFrame {
            variables: HashMap::new(),
            functions: HashMap::new(),
            return_address: None,
        };
        Runtime { function_stack: vec![initial_frame] }
    }
    

    pub fn eval_program(&mut self, program: Program<'src>) -> Result<(), String> {
        for stmt in program.decls {
            self.eval_decl(stmt)?;
        }
        Ok(())
    }

    pub fn eval_decl(&mut self, stmt: parser::Decl<'src>) -> Result<(), String> {
        match stmt {
            parser::Decl::Binding { identifier, type_annotation, patterns, value } => {
                if patterns.len() > 0 {
                    // This is a function declaration
                    println!("{:?}", patterns)

                }
                let rhs_val: parser::Expr<'src> = self.eval_expr(value)?;

                println!("Binding statement: name = {}, rhs = {:?}", identifier, rhs_val);
                let current_frame: &mut StackFrame<'src> = self.function_stack.last_mut().unwrap();
                current_frame.variables.insert(identifier.to_string(), rhs_val);
                Ok(())
            }
            parser::Decl::Use { path, alias} => {
                println!("Function definition: name = {}, args = {:?} ", path, alias);
                Ok(())
            },
        }
    }

    pub fn eval_expr(&mut self, expr: parser::Expr<'src>) -> Result<parser::Expr<'src>, String> {
        match expr {
            parser::Expr::Number(n) => Ok(parser::Expr::Number(n)),
            parser::Expr::Boolean(b) => Ok(parser::Expr::Boolean(b)),
            parser::Expr::Identifier(name) => {
                match self.function_stack.last() {
                    Some(stack) => {
                        match stack.variables.get(name) {
                            Some(variable) => Ok(variable.clone()),
                            None => Err(format!("Variable not found"))
                        }
                    },
                    None => {
                        Err(format!("No function stacks somehow, underflow of stack"))
                    }
                }
            },
            parser::Expr::Binary(left, op, right) => {
                let left_val = self.eval_expr(*left)?;
                let right_val = self.eval_expr(*right)?;
                match (left_val, right_val) {
                    (parser::Expr::Number(l), parser::Expr::Number(r)) => {
                        match op {
                            parser::BinaryOp::Add => Ok(parser::Expr::Number(l + r)),
                            parser::BinaryOp::Sub => Ok(parser::Expr::Number(l - r)),
                            parser::BinaryOp::Mul => Ok(parser::Expr::Number(l * r)),
                            parser::BinaryOp::Div => Ok(parser::Expr::Number(l / r)),
                            _ => Err("Unsupported binary operator".to_string()),
                        }
                    },
                    _ => Err("Type error: expected numbers".to_string()),
                }
            },
            parser::Expr::Str(str) => Ok(parser::Expr::Str(str)),
            parser::Expr::Record(records) => Ok(parser::Expr::Record(records)),
            
            _ => Err(format!("Unsupported expression: {:?}", expr)),
        }
    }

}