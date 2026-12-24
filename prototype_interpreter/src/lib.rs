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
}

impl TryFrom<&Expr> for TypeCheckedExpr {
    type Error = TypeError;

    fn try_from(expr: &Expr) -> Result<Self, Self::Error> {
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
                let lt = type_of(lhs)?;
                let rt = type_of(rhs)?;
                if lt != rt {
                    return Err(TypeError {});
                }
                Ok(Self {
                    kind: ExprKind::Add(
                        Box::new(Self::try_from(lhs.as_ref())?),
                        Box::new(Self::try_from(rhs.as_ref())?),
                    ),
                    t: lt,
                })
            }

            ExprKind::Cond(pred, then, orelse) => {
                let pt = type_of(pred)?;
                let tt = type_of(then)?;
                let et = type_of(orelse)?;
                if (pt != Type::Boolean) || (tt != et) {
                    return Err(TypeError {});
                }
                Ok(Self {
                    kind: ExprKind::Cond(
                        Box::new(Self::try_from(pred.as_ref())?),
                        Box::new(Self::try_from(then.as_ref())?),
                        Box::new(Self::try_from(orelse.as_ref())?),
                    ),
                    t: tt,
                })
            }
        }
    }
}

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

/*
pub fn simplify(e: &Expr) -> Result<Expr, TypeError> {
    match e {
        Expr::Int(i) => Ok(Expr::Int(*i)),
        Expr::Boolean(b) => Ok(Expr::Boolean(*b)),
        Expr::Add(l, r) => match (&**l, &**r) {
            (Expr::Int(li), Expr::Int(ri)) => Ok(Expr::Int(*li + *ri)),
            (Expr::Boolean(lb), Expr::Boolean(rb)) => Ok(Expr::Boolean(*lb || *rb)),
            (lexp @ Expr::Add(_, _), rexp @ _) => simplify(&Expr::Add(
                Box::new(simplify(lexp)?),
                Box::new((*rexp).clone()),
            )),
            (lexp @ _, rexp @ Expr::Add(_, _)) => simplify(&Expr::Add(
                Box::new((*lexp).clone()),
                Box::new(simplify(rexp)?),
            )),
            _ => Err(TypeError {}),
        },
        Expr::Cond(pred, then, orelse) => {
            if let Expr::Boolean(ref b) = **pred {
                if *b {
                    simplify(&**then)
                } else {
                    simplify(&**orelse)
                }
            } else {
                if let Ok(Expr::Boolean(b)) = simplify(pred) {
                    if b {
                        simplify(&**then)
                    } else {
                        simplify(&**orelse)
                    }
                } else {
                    Err(TypeError {})
                }
            }
        }
        _ => unreachable!(),
    }
}
*/
pub fn type_of(e: &Expr) -> Result<Type, TypeError> {
    match &e.kind {
        ExprKind::Int(_) => Ok(Type::Int),
        ExprKind::Boolean(_) => Ok(Type::Boolean),
        ExprKind::Add(lhs, rhs) => {
            let lt = type_of(&*lhs)?;
            let rt = type_of(&*rhs)?;
            if (lt == rt) && ((lt == Type::Int) || (lt == Type::Boolean)) {
                Ok(lt)
            } else {
                Err(TypeError {})
            }
        }
        ExprKind::Cond(pred, then, orelse) => {
            if let Ok(Type::Boolean) = type_of(&*pred) {
                match (type_of(&*then), type_of(&*orelse)) {
                    (Ok(t), Ok(o)) if t == o => Ok(t),
                    (Ok(t), Ok(o)) if t != o => Err(TypeError {}),
                    (Err(_), _) | (_, Err(_)) => Err(TypeError {}),
                    _ => unreachable!(),
                }
            } else {
                Err(TypeError {})
            }
        }
    }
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

    pub fn as_type(&self) -> Result<Type, TypeError> {
        Ok(self.to_checked()?.t)
    }
    fn is_basic_value(&self) -> bool {
        match &self.kind {
            ExprKind::Int(_) => true,
            ExprKind::Boolean(_) => true,
            _ => false,
        }
    }
    fn value(&self) -> Result<Value, EvalError> {
        match &self.kind {
            ExprKind::Int(i) => Ok(Value::Int(*i)),
            ExprKind::Boolean(b) => Ok(Value::Boolean(*b)),
            _ => Err(EvalError::Unimplemented),
        }
    }
    pub fn to_checked(&self) -> Result<TypeCheckedExpr, TypeError> {
        self.try_into()
    }

    fn eval(&self) -> Result<Value, EvalError> {
        match &self.kind {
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
            //        ) -> Result<(), InterpreterError> {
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
                    // None //uhhhh
                    /* if t.is_some() && e.is_some() {
                        Some(Value::Int(0))
                    } else {
                        None
                    } */ //Nope
                    match p {
                        Some(Value::Boolean(true)) => t,
                        Some(Value::Boolean(false)) => e,
                        None => None,
                        _ => None,
                    }
                }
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
    pub fn eval(&self) -> Result<Value, EvalError> {
        match &self.kind {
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
        }
    }

    pub fn ty(&self) -> Type {
        self.t
    }

    pub fn kind(&self) -> &ExprKind<Self> {
        &self.kind
    }
}
