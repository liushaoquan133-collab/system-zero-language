use crate::typing::Type;

// pub struct TypeError {}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeError {
    UnboundVariable { name: String },

    AssignToImmutable { name: String },

    TypeMismatch { expected: Type, found: Type },

    InvalidOperandTypes { left: Type, right: Type },

    UnsupportedOperandType { expected: Type, found: Type },

    NotAFunction { found: Type },

    BranchTypeMismatch { then_type: Type, else_type: Type },

    CannotInferElementType,

    ExpectedList { found: Type },

    ExpectedListOrPair { found: Type },

    InvalidRecursiveBinding,

    ResolveError(ResolveError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    UnboundVariable { name: String },
    NoScopesToResolve,
}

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
    InvalidLocation,
}

#[derive(Debug)]
pub enum ParseError {
    LexerError,
    UnexpectedEof,
    UnexpectedToken,
    ParserError,
}

#[derive(Debug)]
pub enum InterpreterError {
    Resolve(ResolveError),
    Type(TypeError),
    Eval(EvalError),
    Parse(ParseError),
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

impl From<ParseError> for InterpreterError {
    fn from(err: ParseError) -> Self {
        Self::Parse(err)
    }
}

impl From<ResolveError> for InterpreterError {
    fn from(err: ResolveError) -> Self {
        Self::Resolve(err)
    }
}
