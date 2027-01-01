use std::collections::HashSet;

use crate::TypeCheckedExpr;
use crate::ast::{Expr, ExprKind};
use crate::error::InterpreterError;
use crate::eval::Value;
use crate::resolve::{BindingId, ResolvedName};

#[warn(dead_code)]
#[derive(Debug)]
pub enum StaticDiagnostics<'a> {
    Overflow(&'a Expr),
}

#[warn(unused)]
pub enum AbstractValue {
    Constant(Value),
    Unknown,
    Invalid,
}

pub struct CaptureInfo {
    pub captures: HashSet<BindingId>,
}

#[warn(incomplete_features)]
impl Expr {
    #[warn(incomplete_features)]
    pub fn static_analysis<'a>(&'a self) -> Result<Vec<StaticDiagnostics<'a>>, InterpreterError> {
        self.as_type()?;
        let mut diagnostics: Vec<StaticDiagnostics> = Vec::new();
        let expr_root = &self;
        fn analyzer<'a>(
            expr_root: &'a Expr,
            diagnostics: &mut Vec<StaticDiagnostics<'a>>,
        ) -> Option<Value> {
            match &expr_root.kind {
                ExprKind::Int(i) => Some(Value::Int(*i)),
                ExprKind::Boolean(b) => Some(Value::Boolean(*b)),
                ExprKind::List(_) => todo!(),
                ExprKind::EmptyList(_) => todo!(),
                ExprKind::Pair(_, _) => todo!(),
                //               ExprKind::Pair(_, _) => todo!(),
                ExprKind::Add(lhs, rhs) => {
                    let lv = analyzer(lhs, diagnostics);
                    let rv = analyzer(rhs, diagnostics);
                    match (lv?, rv?) {
                        //在此处进行`?`,保证lhs和rhs均被静态分析
                        (Value::Int(li), Value::Int(ri)) if let None = li.checked_add(ri) => {
                            diagnostics.push(StaticDiagnostics::Overflow(expr_root));
                            None
                        }
                        (Value::Int(li), Value::Int(ri)) => Some(Value::Int(li + ri)),

                        (Value::Boolean(lb), Value::Boolean(rb)) => Some(Value::Boolean(lb || rb)),
                        (Value::Int(_), Value::Boolean(_)) | (Value::Boolean(_), Value::Int(_)) => {
                            None
                        }
                        (Value::Type(_), _) | (_, Value::Type(_)) => unimplemented!(),
                        (Value::Closure(_), _) | (_, Value::Closure(_)) => unimplemented!(),
                        (Value::List(_), _) | (_, Value::List(_)) => todo!(),
                        (Value::Pair(_, _), _) | (_, Value::Pair(_, _)) => unimplemented!(),
                        (_, _) => unimplemented!(),
                    }
                }
                ExprKind::Cond(pred, then, orelse) => {
                    let p = analyzer(pred, diagnostics);
                    let t = analyzer(then, diagnostics);
                    let e = analyzer(orelse, diagnostics);
                    match p {
                        Some(Value::Boolean(true)) => t,
                        Some(Value::Boolean(false)) => e,
                        None => None,
                        _ => None,
                    }
                }
                ExprKind::Length(_) | ExprKind::First(_) | ExprKind::Last(_) => todo!(),
                ExprKind::Cons(_, _) => todo!(),
                ExprKind::Tail(_) => todo!(),
                ExprKind::IsEmpty(_) => todo!(),
                ExprKind::TypeOf(e) => Some(Value::Type(e.to_checked().ok()?.ty())),
                ExprKind::Var(_)
                | ExprKind::Let {
                    name: _,
                    mutability: _,
                    init: _,
                    body: _,
                } => unimplemented!(),
                ExprKind::Apply(_, _)
                | ExprKind::Lambda {
                    param: _,
                    param_type: _,
                    body: _,
                } => unimplemented!(),
                ExprKind::TypeLiteral(_) => unimplemented!(),
                _ => todo!(),
            }
        }
        analyzer(expr_root, &mut diagnostics);
        Ok(diagnostics)
    }
}

impl TypeCheckedExpr {
    pub fn analyze_captures(&self) -> Vec<ResolvedName> {
        match &self.kind {
            _ => todo!(),
        }
    }
}
