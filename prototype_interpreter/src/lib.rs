mod lexer;

mod parser;

mod error;
// use error::{EvalError, InterpreterError, TypeError};

mod ast;
// use ast::{Expr, ExprKind, TypeCheckedExpr};

mod resolve;

mod typing;
// use typing::Type;

mod eval;
// use eval::Value;
//
mod store;

mod builtin;

mod static_analysis;

pub use ast::{Expr, ExprKind, TypeCheckedExpr};
pub use builtin::Builtin;
pub use error::{EvalError, TypeError};
pub use eval::Value;
pub use lexer::Scanner;
pub use parser::Parser;
pub use typing::Type;

use crate::error::InterpreterError;
// pub use parser::parse;
//
//
pub fn interpret_source(source: &str) -> Result<Value, InterpreterError> {
    let mut scanner = Scanner::new(source);
    let tokens = scanner.scan_tokens()?;
    let mut parser = Parser::new(&tokens);
    Ok(parser.parse().unwrap().run()?)
}
