use std::{collections::HashMap, ops::Index};

#[derive(Debug, Clone)]
/*pub enum Expr {
    Int(i64),
    Boolean(bool),
    Add(Box<Expr>, Box<Expr>),
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
    //Lambda,
}*/
pub struct Expr {
    kind: ExprKind<Expr>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    Int,
    Boolean,
    MetaType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value {
    Int(i64),
    Boolean(bool),
    Type(Type),
}

/*pub struct TypeCheckedExpr<'a> {
    expr: &'a Expr,
    t: Type,
}*/
#[derive(Debug, Clone)]
pub enum ExprKind<E> {
    Int(i64),
    Boolean(bool),
    Add(Box<E>, Box<E>),
    Cond(Box<E>, Box<E>, Box<E>),
    TypeOf(Box<E>),

    Var(String),
    Let(String, Box<E>, Box<E>),
}

type TypeEnv = HashMap<String, Type>;
type ValueEnv = HashMap<String, Value>;

#[derive(Debug)]
pub struct TypeCheckedExpr {
    kind: ExprKind<TypeCheckedExpr>,
    t: Type,
}

#[derive(Debug)]
pub struct TypeError {}
#[derive(Debug)]
pub enum EvalError {
    InvalidOperandTypes,
    InvalidCondition,
    Incomputable,
    Overflow,
    Unimplemented,
    MetaTypeError,
}

#[derive(Debug)]
pub enum InterpreterError {
    Type(TypeError),
    Eval(EvalError),
}

impl From<TypeError> for InterpreterError {
    fn from(err: TypeError) -> Self {
        Self::Type(err)
    }
}

impl From<EvalError> for InterpreterError {
    fn from(err: EvalError) -> Self {
        Self::Eval(err)
    }
}

#[derive(Debug)]
pub enum StaticDiagnostics<'a> {
    Overflow(&'a Expr),
}

pub enum AbstractValue {
    Constant(Value),
    Unknown,
    Invalid,
}

impl Expr {
    pub fn new(kind: ExprKind<Self>) -> Self {
        Self { kind }
    }

    pub fn int(i: i64) -> Self {
        Self {
            kind: ExprKind::Int(i),
        }
    }

    pub fn boolean(b: bool) -> Self {
        Self {
            kind: ExprKind::Boolean(b),
        }
    }

    pub fn add(lhs: Self, rhs: Self) -> Self {
        Self {
            kind: ExprKind::Add(Box::new(lhs), Box::new(rhs)),
        }
    }

    pub fn cond(pred: Self, then: Self, orelse: Self) -> Self {
        Self {
            kind: ExprKind::Cond(Box::new(pred), Box::new(then), Box::new(orelse)),
        }
    }

    pub fn var(name: &String) -> Self {
        Self {
            kind: ExprKind::Var(name.to_string()),
        }
    }

    pub fn let_var(name: &String, init: Self, body: Self) -> Self {
        Self {
            kind: ExprKind::Let(name.to_string(), Box::new(init), Box::new(body)),
        }
    }

    #[warn(deprecated)]
    pub fn type_of(expr: Self) -> Self {
        Self {
            kind: ExprKind::TypeOf(Box::new(expr)),
        }
    }

    pub fn as_type(&self) -> Result<Type, TypeError> {
        Ok(self.to_checked()?.t)
    }

    pub fn to_checked(&self) -> Result<TypeCheckedExpr, TypeError> {
        self.try_into()
    }

    #[warn(deprecated)]
    fn eval(&self) -> Result<Value, EvalError> {
        match &self.kind {
            ExprKind::Int(i) => Ok(Value::Int(*i)),
            ExprKind::Boolean(b) => Ok(Value::Boolean(*b)),
            ExprKind::Add(lhs, rhs) => {
                let lv = lhs.eval()?;
                let rv = rhs.eval()?;
                match (lv, rv) {
                    (Value::Int(li), Value::Int(ri)) => {
                        if let Some(sum) = li.checked_add(ri) {
                            Ok(Value::Int(sum))
                        } else {
                            Err(EvalError::Overflow)
                        }
                    }
                    (Value::Boolean(lb), Value::Boolean(rb)) => Ok(Value::Boolean(lb || rb)),
                    (Value::Boolean(_), Value::Int(_)) | (Value::Int(_), Value::Boolean(_)) => {
                        Err(EvalError::InvalidOperandTypes)
                    }
                    (Value::Type(_), _) | (_, Value::Type(_)) => unimplemented!(),
                }
            }
            ExprKind::Cond(pred, then, orelse) => {
                //predicate在eval前应已完成类型检查,
                //then与orelse同理
                match pred.eval()? {
                    Value::Boolean(true) => then.eval(),
                    Value::Boolean(false) => orelse.eval(),
                    _ => Err(EvalError::InvalidCondition),
                }
            }
            ExprKind::TypeOf(e) =>
            /* match e.as_ref().to_checked() {
                Ok(te) => {
                    match te {
                        Expr::
                    }
                },
                Err(_) => Err(EvalError::MetaTypeError),
            }, */
            {
                unimplemented!()
            }
            _ => unimplemented!(),
        }
    }
    pub fn run(&self) -> Result<Value, InterpreterError> {
        let checked = self.to_checked()?;
        Ok(checked.eval()?)
    }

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
                ExprKind::TypeOf(e) => Some(Value::Type(e.to_checked().ok()?.ty())),
                ExprKind::Var(_) | ExprKind::Let(_, _, _) => unimplemented!(),
            }
        }
        analyzer(expr_root, &mut diagnostics);
        Ok(diagnostics)
    }
}

impl TypeCheckedExpr {
    /* pub fn eval(&self) -> Result<Value, EvalError> {
        match self.expr {
            Expr::Boolean(_) | Expr::Int(_) => self.expr.value(),
            Expr::Add(lhs, rhs) => {
                let le =
            }
        }
    } */

    fn check(expr: &Expr, env: &TypeEnv) -> Result<Self, TypeError> {
        match &expr.kind {
            ExprKind::Int(i) => Ok(Self {
                kind: ExprKind::Int(*i),
                t: Type::Int,
            }),

            ExprKind::Boolean(b) => Ok(Self {
                kind: ExprKind::Boolean(*b),
                t: Type::Boolean,
            }),

            ExprKind::Add(lhs, rhs) => {
                let left = Self::check(lhs.as_ref(), env)?;
                let right = Self::check(rhs.as_ref(), env)?;

                let t = match (left.t, right.t) {
                    (Type::Int, Type::Int) => Type::Int,
                    (Type::Boolean, Type::Boolean) => Type::Boolean,
                    _ => return Err(TypeError {}),
                };

                Ok(Self {
                    kind: ExprKind::Add(Box::new(left), Box::new(right)),
                    t,
                })
            }

            ExprKind::Cond(pred, then, orelse) => {
                let predchild = Self::check(pred.as_ref(), env)?;
                let thenchild = Self::check(then.as_ref(), env)?;
                let elsechild = Self::check(orelse.as_ref(), env)?;
                let t = match (thenchild.t, elsechild.t) {
                    (t1, t2) if t1 == t2 => t1,
                    (t2, t3) if t2 == t3 => Err(TypeError {})?,
                    (_, _) => Err(TypeError {})?,
                };
                Ok(Self {
                    kind: ExprKind::Cond(
                        Box::new(predchild),
                        Box::new(thenchild),
                        Box::new(elsechild),
                    ),
                    t: t,
                })
            }
            ExprKind::TypeOf(e) => {
                let te = Self::check(e.as_ref(), env)?;
                Ok(Self {
                    kind: ExprKind::TypeOf(Box::new(te)),
                    t: Type::MetaType,
                })
            }

            ExprKind::Var(v) => {
                let vt = env.index(v);
                Ok(Self {
                    kind: ExprKind::Var(v.to_string()),
                    t: *vt,
                })
            }

            ExprKind::Let(name, value_expr, body) => {
                let checked_var_expr = Self::check(value_expr, env)?;
                let mut new_env = env.clone();
                new_env.insert(name.to_string(), checked_var_expr.t);
                let checked_body = Self::check(body, &new_env)?;

                let t = checked_body.t;

                Ok(Self {
                    kind: ExprKind::Let(
                        name.to_string(),
                        Box::new(checked_var_expr),
                        Box::new(checked_body),
                    ),
                    t,
                })
            }
        }
    }

    pub fn eval(&self) -> Result<Value, EvalError> {
        let env = ValueEnv::new();
        self.eval_env(&env)
        /* match &self.kind {
            ExprKind::Int(i) => Ok(Value::Int(*i)),
            ExprKind::Boolean(b) => Ok(Value::Boolean(*b)),
            ExprKind::Add(lhs, rhs) => {
                let lv = lhs.eval()?;
                let rv = rhs.eval()?;
                match (lv, rv) {
                    // (Value::Int(li), Value::Int(ri)) => Ok(Value::Int(li + ri)),
                    (Value::Int(li), Value::Int(ri)) => {
                        if let Some(sum) = li.checked_add(ri) {
                            Ok(Value::Int(sum))
                        } else {
                            Err(EvalError::Overflow)
                        }
                    }
                    (Value::Boolean(lb), Value::Boolean(rb)) => Ok(Value::Boolean(lb || rb)),
                    (Value::Boolean(_), Value::Int(_)) | (Value::Int(_), Value::Boolean(_)) => {
                        Err(EvalError::InvalidOperandTypes)
                    }
                    (Value::Type(_), _) | (_, Value::Type(_)) => unimplemented!(),
                }
            }
            ExprKind::Cond(pred, then, orelse) => {
                //predicate在eval前应已完成类型检查,
                //then与orelse同理
                match pred.eval()? {
                    Value::Boolean(true) => then.eval(),
                    Value::Boolean(false) => orelse.eval(),
                    _ => Err(EvalError::InvalidCondition),
                }
            }
            ExprKind::TypeOf(e) => Ok(Value::Type(e.t)),
            ExprKind::Let(_, _, _) | ExprKind::Var(_) => unimplemented!(),
        } */
    }

    fn eval_env(&self, env: &ValueEnv) -> Result<Value, EvalError> {
        match &self.kind {
            ExprKind::Int(i) => Ok(Value::Int(*i)),
            ExprKind::Boolean(b) => Ok(Value::Boolean(*b)),
            ExprKind::Add(lhs, rhs) => {
                let lv = lhs.eval_env(env)?;
                let rv = rhs.eval_env(env)?;
                match (lv, rv) {
                    // (Value::Int(li), Value::Int(ri)) => Ok(Value::Int(li + ri)),
                    (Value::Int(li), Value::Int(ri)) => {
                        if let Some(sum) = li.checked_add(ri) {
                            Ok(Value::Int(sum))
                        } else {
                            Err(EvalError::Overflow)
                        }
                    }
                    (Value::Boolean(lb), Value::Boolean(rb)) => Ok(Value::Boolean(lb || rb)),
                    (Value::Boolean(_), Value::Int(_)) | (Value::Int(_), Value::Boolean(_)) => {
                        Err(EvalError::InvalidOperandTypes)
                    }
                    (Value::Type(_), _) | (_, Value::Type(_)) => unimplemented!(),
                }
            }
            ExprKind::Cond(pred, then, orelse) => {
                //predicate在eval前应已完成类型检查,
                //then与orelse同理
                match pred.eval_env(env)? {
                    Value::Boolean(true) => then.eval_env(env),
                    Value::Boolean(false) => orelse.eval_env(env),
                    _ => Err(EvalError::InvalidCondition),
                }
            }
            ExprKind::TypeOf(e) => Ok(Value::Type(e.t)),
            ExprKind::Var(v) => Ok(*(env.index(v))),
            ExprKind::Let(name, expr, body) => {
                let expr_value = Self::eval_env(expr, env)?;
                let mut new_env = env.clone();
                new_env.insert(name.to_string(), expr_value);
                body.eval_env(&new_env)
            }
        }
    }

    pub fn ty(&self) -> Type {
        self.t
    }

    pub fn kind(&self) -> &ExprKind<Self> {
        &self.kind
    }
}

impl TryFrom<&Expr> for TypeCheckedExpr {
    type Error = TypeError;

    fn try_from(expr: &Expr) -> Result<Self, Self::Error> {
        Self::check(expr, &TypeEnv::new())

        /* match &expr.kind {
            ExprKind::Int(i) => Ok(Self {
                kind: ExprKind::Int(*i),
                t: Type::Int,
            }),

            ExprKind::Boolean(b) => Ok(Self {
                kind: ExprKind::Boolean(*b),
                t: Type::Boolean,
            }),

            ExprKind::Add(lhs, rhs) => {
                let left = Self::try_from(lhs.as_ref())?;
                let right = Self::try_from(rhs.as_ref())?;

                let t = match (left.t, right.t) {
                    (Type::Int, Type::Int) => Type::Int,
                    (Type::Boolean, Type::Boolean) => Type::Boolean,
                    _ => return Err(TypeError {}),
                };

                Ok(Self {
                    kind: ExprKind::Add(Box::new(left), Box::new(right)),
                    t,
                })
            }

            ExprKind::Cond(pred, then, orelse) => {
                let predchild = Self::try_from(pred.as_ref())?;
                let thenchild = Self::try_from(then.as_ref())?;
                let elsechild = Self::try_from(orelse.as_ref())?;
                let t = match (thenchild.t, elsechild.t) {
                    (t1, t2) if t1 == t2 => t1,
                    (t2, t3) if t2 == t3 => Err(TypeError {})?,
                    (_, _) => Err(TypeError {})?,
                };
                Ok(Self {
                    kind: ExprKind::Cond(
                        Box::new(predchild),
                        Box::new(thenchild),
                        Box::new(elsechild),
                    ),
                    t: t,
                })
            }
            ExprKind::TypeOf(e) => {
                let te = Self::try_from(e.as_ref())?;
                Ok(Self {
                    kind: ExprKind::TypeOf(Box::new(te)),
                    t: Type::MetaType,
                })
            }

            ExprKind::Var(_) | ExprKind::Let(_, _, _) => unimplemented!(),
        } */
    }
}
