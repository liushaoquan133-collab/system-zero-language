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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Int,
    Boolean,
    MetaType,
    Fn(Box<Type>, Box<Type>),
    List(Box<Type>),
    Pair(Box<Type>, Box<Type>),
    // Array(Type),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Boolean(bool),
    Type(Type),
    Closure(Box<Closure>),
    List(Vec<Value>),
    Pair(Box<Value>, Box<Value>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closure {
    param: String,
    body: TypeCheckedExpr,
    env: ValueEnv,
}

/*pub struct TypeCheckedExpr<'a> {
    expr: &'a Expr,
    t: Type,
}*/
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExprKind<E> {
    Int(i64),
    Boolean(bool),

    List(Vec<E>),
    EmptyList(Type),
    Pair(Box<E>, Box<E>),

    Add(Box<E>, Box<E>),
    Cond(Box<E>, Box<E>, Box<E>),

    First(Box<E>),
    Last(Box<E>),
    Length(Box<E>),

    TypeOf(Box<E>),
    TypeLiteral(Type),

    Var(String),
    Let(String, Box<E>, Box<E>),

    Lambda {
        param: String,
        param_type: Type,
        body: Box<E>,
    },
    Apply(Box<E>, Box<E>),

    Cons(Box<E>, Box<E>),
    /* FoldRight {
        function: Box<E>,
        initial: Box<E>,
        list: Box<E>,
    }, */
}

type TypeEnv = HashMap<String, Type>;
type ValueEnv = HashMap<String, Value>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeCheckedExpr {
    kind: ExprKind<TypeCheckedExpr>,
    t: Type,
}

#[derive(Debug, PartialEq)]
pub struct TypeError {}

#[derive(Debug)]
pub enum EvalError {
    InvalidOperandTypes,
    InvalidCondition,
    Incomputable,
    Overflow,
    Unimplemented,
    MetaTypeError,
    NotAFunction,
    IndexError,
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

impl Type {
    /* #[warn(dead_code)]
    fn is_well_formed_type(&self) -> bool {
        match self {
            Type::MetaType => true,

            Type::Int => true,
            Type::Boolean => true,

            Type::List(x) => x.is_well_formed_type(),
            //Type::Pair(a, b) => {
            //    Self::is_well_formed_type(a.as_ref()) && Self::is_well_formed_type(b.as_ref())
            //}
            Type::Fn(param, result) => {
                Self::is_well_formed_type(param.as_ref())
                    && Self::is_well_formed_type(result.as_ref())
            }
        }
    } */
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

    pub fn list(elements: Vec<Self>) -> Self {
        Self {
            kind: ExprKind::List(elements),
        }
    }

    pub fn empty_list(t: Type) -> Self {
        Self {
            kind: ExprKind::EmptyList(t),
        }
    }

    pub fn pair(element_0: Self, element_1: Self) -> Self {
        Self {
            kind: ExprKind::Pair(Box::new(element_0), Box::new(element_1)),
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

    pub fn first(x: Self) -> Self {
        Self {
            kind: ExprKind::First(Box::new(x)),
        }
    }
    pub fn last(x: Self) -> Self {
        Self {
            kind: ExprKind::Last(Box::new(x)),
        }
    }

    pub fn len(list: Self) -> Self {
        Self {
            kind: ExprKind::Length(Box::new(list)),
        }
    }

    pub fn cons(head: Self, tail: Self) -> Self {
        Self {
            kind: ExprKind::Cons(Box::new(head), Box::new(tail)),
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

    pub fn lambda(param: &String, param_type: Type, body: Self) -> Self {
        Self {
            kind: ExprKind::Lambda {
                param: param.to_string(),
                param_type,
                body: Box::new(body),
            },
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

    /* #[warn(deprecated)]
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
                    _ => unimplemented!(),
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
            ExprKind::TypeOf(_) =>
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
    } */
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
                ExprKind::TypeOf(e) => Some(Value::Type(e.to_checked().ok()?.ty())),
                ExprKind::Var(_) | ExprKind::Let(_, _, _) => unimplemented!(),
                ExprKind::Apply(_, _)
                | ExprKind::Lambda {
                    param: _,
                    param_type: _,
                    body: _,
                } => unimplemented!(),
                ExprKind::TypeLiteral(_) => unimplemented!(),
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
    #[warn(deprecated)]
    pub fn empty_list(elem_type: Type) -> Self {
        Self {
            kind: ExprKind::List(vec![]),
            t: elem_type,
        }
    }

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

            ExprKind::List(elements) => {
                let checked_elements: Vec<_> = elements
                    .iter()
                    .map(|element| Self::check(element, env))
                    .collect::<Result<_, _>>()?;

                let element_type = match checked_elements.first() {
                    Some(first) => first.t.clone(),
                    None => {
                        // 空列表需要额外的类型信息
                        return Err(TypeError {});
                    }
                };

                if checked_elements
                    .iter()
                    .any(|element| element.t != element_type)
                {
                    return Err(TypeError {});
                }

                Ok(Self {
                    kind: ExprKind::List(checked_elements),
                    t: Type::List(Box::new(element_type)),
                })
            }
            /* ExprKind::List(v) => {
                let init = Self::check(&v[0], env)?;
                let v_map = v
                    .iter()
                    .map(|e| -> Result<Self, TypeError> { Ok(Self::check(e, env)?) });
                let v_result: Vec<Result<Self, TypeError>> = v_map.collect();
                let mut v_checked: VecDeque<Self> = VecDeque::new();
                for e in v_result {
                    match e {
                        Err(TypeError {}) => {
                            return e;
                        }
                        Ok(expr) => {
                            if &expr.t == &init.t {
                                v_checked.push_front(expr);
                            } else {
                                return Err(TypeError {});
                            }
                        }
                    }
                }
                Ok(Self {
                    kind: ExprKind::List(v_checked.into()),
                    t: init.t,
                })
            } */
            ExprKind::EmptyList(t) => Ok(Self {
                kind: ExprKind::List(vec![]),
                t: Type::List(Box::new(t.clone())),
            }),
            ExprKind::Pair(a, b) => {
                let a_checked = Self::check(a.as_ref(), env)?;
                let b_checked = Self::check(b.as_ref(), env)?;
                let t: (Type, Type) = (a_checked.t.clone(), b_checked.t.clone());

                Ok(Self {
                    kind: ExprKind::Pair(Box::new(a_checked), Box::new(b_checked)),
                    t: Type::Pair(Box::new(t.0), Box::new(t.1)),
                })
            }

            ExprKind::Add(lhs, rhs) => {
                let left = Self::check(lhs.as_ref(), env)?;
                let right = Self::check(rhs.as_ref(), env)?;

                let t = match (&left.t, &right.t) {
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
                if &predchild.t != &Type::Boolean {
                    Err(TypeError {})?
                }
                let thenchild = Self::check(then.as_ref(), env)?;
                let elsechild = Self::check(orelse.as_ref(), env)?;
                let t = match (&thenchild.t, &elsechild.t) {
                    (t1, t2) if t1 == t2 => t1,
                    (t3, t4) if t3 == t4 => Err(TypeError {})?,
                    (_, _) => Err(TypeError {})?,
                }
                .clone();
                Ok(Self {
                    kind: ExprKind::Cond(
                        Box::new(predchild),
                        Box::new(thenchild),
                        Box::new(elsechild),
                    ),
                    t: t,
                })
            }

            ExprKind::First(l) => {
                let checked = Self::check(l, env)?;

                let t = match &checked.t {
                    Type::List(elem_type) => elem_type.as_ref().clone(),
                    Type::Pair(a_type, _) => a_type.as_ref().clone(),
                    _ => Err(TypeError {})?,
                };

                Ok(Self {
                    kind: ExprKind::First(Box::new(checked)),
                    t,
                })
            }
            ExprKind::Last(l) => {
                let checked = Self::check(l, env)?;

                let t = match &checked.t {
                    Type::List(elem_type) => elem_type.as_ref().clone(),
                    Type::Pair(_, b_type) => b_type.as_ref().clone(),
                    _ => Err(TypeError {})?,
                };

                Ok(Self {
                    kind: ExprKind::Last(Box::new(checked)),
                    t,
                })
            }
            ExprKind::Length(l) => {
                if let e @ TypeCheckedExpr {
                    kind: _,
                    t: Type::List(_) | Type::Pair(_, _),
                } = Self::check(l, env)?
                {
                    Ok(Self {
                        kind: ExprKind::Length(Box::new(e)),
                        t: Type::Int,
                    })
                } else {
                    Err(TypeError {})
                }
            }

            ExprKind::Cons(head, list) => {
                let head_checked = Self::check(head.as_ref(), env)?;
                let list_checked = Self::check(list.as_ref(), env)?;
                let list_type = list_checked.t.clone();
                match (&head_checked.t, &list_type) {
                    (h, Type::List(l)) => {
                        if h == l.as_ref() {
                            Ok(Self {
                                kind: ExprKind::Cons(
                                    Box::new(head_checked),
                                    Box::new(list_checked),
                                ),
                                t: list_type,
                            })
                        } else {
                            Err(TypeError {})
                        }
                    }
                    _ => Err(TypeError {}),
                }
            }

            ExprKind::TypeOf(e) => {
                let te = Self::check(e.as_ref(), env)?;
                Ok(Self {
                    kind: ExprKind::TypeLiteral(te.t),
                    t: Type::MetaType,
                })
            }

            ExprKind::TypeLiteral(t) => Ok(Self {
                kind: ExprKind::TypeLiteral(t.clone()),
                t: Type::MetaType,
            }),

            ExprKind::Var(v) => {
                let vt = env.index(v).clone();
                Ok(Self {
                    kind: ExprKind::Var(v.to_string()),
                    t: vt,
                })
            }

            ExprKind::Let(name, value_expr, body) => {
                let checked_var_expr = Self::check(value_expr, env)?;
                let mut new_env = env.clone();
                new_env.insert(name.to_string(), checked_var_expr.t.clone());
                let checked_body = Self::check(body, &new_env)?;

                let t = checked_body.t.clone();

                Ok(Self {
                    kind: ExprKind::Let(
                        name.to_string(),
                        Box::new(checked_var_expr),
                        Box::new(checked_body),
                    ),
                    t,
                })
            }
            ExprKind::Lambda {
                param,
                param_type,
                body,
            } => {
                let mut fn_env = env.clone();
                fn_env.insert(param.to_string(), param_type.clone());
                let body_typed = Self::check(body, &fn_env)?;
                let body_type = body_typed.t.clone();
                let function_type = Type::Fn(Box::new(param_type.clone()), Box::new(body_type));

                Ok(Self {
                    kind: ExprKind::Lambda {
                        param: param.to_string(),
                        param_type: param_type.clone(),
                        body: Box::new(body_typed),
                    },
                    t: function_type,
                })
            }
            ExprKind::Apply(func, arg) => {
                let typed_func = Self::check(func.as_ref(), env)?;
                let argument = Self::check(arg, env)?;
                let result_type = match &typed_func.t {
                    Type::Fn(parameter_type, result_type)
                        if parameter_type.as_ref() == &argument.t =>
                    {
                        result_type.as_ref().clone()
                    }

                    _ => return Err(TypeError {}),
                };
                Ok(Self {
                    kind: ExprKind::Apply(Box::new(typed_func), Box::new(argument)),
                    t: result_type,
                })

                //match (Self::check(func, env)?, Self::check(arg, env)?) {
                /* (
                    typed_func @ TypeCheckedExpr {
                        kind:
                            ExprKind::Lambda {
                                param: _,
                                param_type: _,
                                body: _,
                            },
                        t: _,
                    },
                    argument,
                ) => match (&typed_func.ty(), &argument.t) {
                    (ft @ Type::Fn(_, x), a) => {
                        // "f" == t
                        if x.as_ref() != a {
                            Err(TypeError {})?
                        } else {
                            Ok(Self {
                                kind: ExprKind::Apply(
                                    Box::new(typed_func.clone()),
                                    Box::new(argument.clone()),
                                ),
                                t: ft.clone(),
                            })
                        }
                    }
                    (_, _) => Err(TypeError {}),
                }, */
                // (TypeCheckedExpr { kind: _, .. }, _) => Err(TypeError {}),
            }
        }
    }
    pub fn run(&self) -> Result<Value, InterpreterError> {
        Ok(self.eval()?)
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
         fn is_well_formed_type(t: &Type) -> bool   }
            ExprKind::TypeOf(e) => Ok(Value::Type(e.t)),
            ExprKind::Let(_, _, _) | ExprKind::Var(_) => unimplemented!(),
        } */
    }

    fn eval_env(&self, env: &ValueEnv) -> Result<Value, EvalError> {
        match &self.kind {
            ExprKind::Int(i) => Ok(Value::Int(*i)),
            ExprKind::Boolean(b) => Ok(Value::Boolean(*b)),

            ExprKind::List(elements) => {
                let values = elements
                    .iter()
                    .map(|element| element.eval_env(env))
                    .collect::<Result<Vec<_>, _>>()?;

                Ok(Value::List(values))
            }

            /* ExprKind::List(v) => {
                let v_evaled = v
                    .iter()
                    .map(|e| -> Result<Value, EvalError> { Self::eval_env(e, env) });
                let mut v_ok: VecDeque<Value> = VecDeque::new();
                for e in v_evaled {
                    match e {
                        Err(e) => return Err(e),
                        Ok(val) => {
                            v_ok.push_front(val);
                        }
                    }
                }
                Ok(Value::List(v_ok.into()))
            } */
            ExprKind::EmptyList(t) => Ok(TypeCheckedExpr {
                kind: ExprKind::List(vec![]),
                t: t.clone(),
            }
            .eval_env(env)?),
            ExprKind::Pair(a, b) => {
                let values: (Value, Value) = (a.eval_env(env)?, b.eval_env(env)?);

                Ok(Value::Pair(Box::new(values.0), Box::new(values.1)))
            }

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

                    (Value::List(_), Value::List(_)) => todo!(),
                    (Value::List(_), _) | (_, Value::List(_)) => {
                        Err(EvalError::InvalidOperandTypes)
                    }
                    (Value::Pair(_, _), _) | (_, Value::Pair(_, _)) => {
                        Err(EvalError::InvalidOperandTypes)
                    }

                    (Value::Type(_), _) | (_, Value::Type(_)) => unimplemented!(),

                    (Value::Closure(_), _) | (_, Value::Closure(_)) => unimplemented!(),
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
            ExprKind::First(e) => {
                //We'll make it lazy some time later
                match e.eval_env(env)? {
                    Value::List(values) => values.into_iter().next().ok_or(EvalError::IndexError),
                    Value::Pair(first, _) => Ok(*first),
                    _ => Err(EvalError::InvalidOperandTypes),
                }
            }
            ExprKind::Last(e) => {
                //We'll make it lazy some time later
                match e.eval_env(env)? {
                    Value::List(values) => {
                        values.into_iter().next_back().ok_or(EvalError::IndexError)
                    }
                    Value::Pair(_, last) => Ok(*last),
                    _ => Err(EvalError::InvalidOperandTypes),
                }
            }
            ExprKind::Length(l) => {
                if let Value::List(v) = l.eval_env(env)? {
                    if let Ok(converted) = v.len().try_into() {
                        Ok(Value::Int(converted))
                    } else {
                        Err(EvalError::Overflow) //不确定这算不算Overflow......希望如此 
                        //EDIT: usize->i64转换算Overflow,暂不需要细分
                    }
                } else {
                    Err(EvalError::InvalidOperandTypes)
                }
            }
            ExprKind::Cons(head, tail) => {
                let head_eval = head.eval_env(env)?;
                let tail_eval = tail.eval_env(env)?;
                match tail_eval {
                    Value::List(mut v) => {
                        v.insert(0, head_eval);
                        Ok(Value::List(v))
                    }
                    _ => Err(EvalError::InvalidOperandTypes),
                }
            }
            ExprKind::TypeOf(e) => Ok(Value::Type(e.t.clone())),
            ExprKind::TypeLiteral(t) => Ok(Value::Type(t.clone())),
            ExprKind::Var(v) => Ok((env.index(v)).clone()),
            ExprKind::Let(name, expr, body) => {
                let expr_value = Self::eval_env(expr, env)?;
                let mut new_env = env.clone();
                new_env.insert(name.to_string(), expr_value);
                body.eval_env(&new_env)
            }
            ExprKind::Lambda {
                param,
                param_type: _,
                body,
            } => {
                //let mut new_env = env.clone();
                Ok(Value::Closure(Box::new(Closure {
                    param: param.clone(),
                    body: body.as_ref().clone(),
                    env: env.clone(),
                })))
            }
            ExprKind::Apply(func, arg) => {
                let function = func.eval_env(env)?;
                let argument = arg.eval_env(env)?;

                match function {
                    Value::Closure(closure) => {
                        let mut call_env = closure.env.clone();
                        call_env.insert(closure.param, argument);
                        closure.body.eval_env(&call_env)
                    }
                    _ => Err(EvalError::NotAFunction),
                }
            }
        }
    }

    pub fn ty(&self) -> Type {
        self.t.clone()
    }

    pub fn kind(&self) -> &ExprKind<Self> {
        &self.kind
    }
}

impl TryFrom<&Expr> for TypeCheckedExpr {
    type Error = TypeError;

    fn try_from(expr: &Expr) -> Result<Self, Self::Error> {
        Self::check(expr, &TypeEnv::new())
    }
}
