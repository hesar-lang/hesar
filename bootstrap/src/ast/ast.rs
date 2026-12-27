// src/ast.rs

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Spanned<T> {
    pub node: T,
    pub span: Span,
}

// 1. The Root of the Tree
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub functions: Vec<Spanned<Function>>,
}

// 2. The Function Branch
#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: String,
    pub params: Vec<Spanned<Param>>,
    pub return_type: Option<Spanned<String>>,
    pub body: BlockStatement,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Spanned<String>,
}

// 3. The Block
#[derive(Debug, Clone, PartialEq)]
pub struct BlockStatement {
    pub statements: Vec<Spanned<Statement>>,
}

// 4. Statements
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Let {
        name: String,
        is_mut: bool,
        ty: Option<Spanned<String>>,
        value: Spanned<Expression>,
    },
    Assign {
        target: Spanned<Expression>,
        value: Spanned<Expression>,
    },
    Return {
        value: Option<Spanned<Expression>>,
    },
    If {
        condition: Spanned<Expression>,
        consequence: BlockStatement,
        alternative: Option<BlockStatement>,
    },
    While {
        condition: Spanned<Expression>,
        body: BlockStatement,
    },
    Break,
    Continue,
    Defer(BlockStatement),
    Expression(Spanned<Expression>),
}

// 5. Expressions (The Leaves & Operations)
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Identifier(String),
    Integer(u64),
    Boolean(bool),
    StringLit(String),

    MemberAccess {
        object: Box<Spanned<Expression>>,
        member: String,
    },
    Call {
        function: Box<Spanned<Expression>>, // e.g., Identifier("add") or MemberAccess(io, "print")
        arguments: Vec<Spanned<Expression>>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Spanned<Expression>>,
    },
    Infix {
        left: Box<Spanned<Expression>>,
        op: BinOp,
        right: Box<Spanned<Expression>>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,    // -x
    Not,    // !x (Logical Not)
    BitNot, // ~x (Bitwise Not)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    // Arithmetic
    Add, Sub, Mul, Div, Mod,

    // Comparisons
    Eq, NotEq, Less, LessEq, Greater, GreaterEq,

    // Logical (short-circuit bool)
    And, Or,

    // Bitwise
    BitAnd, BitOr, BitXor, Shl, Shr,
}
