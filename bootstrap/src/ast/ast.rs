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
    pub return_type: Option<Spanned<String>>, // None => defaults to `-> None`
    pub body: BlockStatement,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Spanned<String>,
}

// 3. The Block (The code inside { ... })
#[derive(Debug, Clone, PartialEq)]
pub struct BlockStatement {
    pub statements: Vec<Spanned<Statement>>,
}

// 4. Statements (Actions like Let or Return)
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Let {
        name: String,
        is_mut: bool,
        ty: Option<Spanned<String>>, // None when inferred via `:=`
        value: Spanned<Expression>,
    },
    Return {
        value: Option<Spanned<Expression>>, // None for bare `return;`
    },
    Expression(Spanned<Expression>),
}

// 5. Expressions (The Leaves & Operations)
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Identifier(String), // 'x', 'y'
    Integer(u64),       // 40, 2, 0xFF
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
    Neg, // -x
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add, // +
    Sub, // -
    Mul, // *
    Div, // /
}
