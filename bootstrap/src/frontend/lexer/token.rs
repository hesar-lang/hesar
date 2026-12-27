// bootstrap/src/frontend/token.rs

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // 1. KEYWORDS 
    Pub, Priv, Import, Func, Struct, Enum, Union, Impl, Type,
    Let, Mut, If, Else, While, Match, Defer, Return, As, Is,
    Extern, Test, NoneVal, ErrorVal, SelfKeyword, True, False,

    // 2. OPERATORS & PUNCTUATION 
    AssignDecl,   // :=
    Arrow,        // ->
    FatArrow,     // =>
    DotDot,       // ..
    
    // The Bomb Tags
    Question,     // ?
    Bang,         // !
    QuestionBang, // ?!

    // Math & Bitwise
    Plus, Minus, Star, Slash, Mod,
    Ampersand, Pipe, Caret, Shl, Shr,
    Tilde,

    // Logic & Comparison
    EqEq, NotEq, Less, LessEq, Greater, GreaterEq, 
    Assign,
    AndAnd,
    OrOr,

    // Brackets & Delimiters
    LParen, RParen,     
    LBrace, RBrace,     
    LBracket, RBracket, 
    Colon, Semicolon, Comma, Dot, 

    // 3. LITERALS & IDENTIFIERS
    Ident(String),
    Int(i64),
    Float(f64),
    StringLit(String),
    ByteLit(u8),
    
    // 4. SPECIALS
    Directive(String),  
    DocComment(String), 

    // 5. CONTROL
    Illegal(char),
    EOF,
}
