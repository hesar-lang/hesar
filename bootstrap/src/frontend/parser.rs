// bootstrap/src/frontend/parser.rs

use super::lexer::Lexer;
use super::token::Token;
use crate::ast::*; 

// 1. THE STICKINESS LEVELS (Precedence)
#[derive(PartialEq, PartialOrd, Debug, Clone, Copy)]
pub enum Precedence {
    Lowest = 1,
    Equals = 2,      // == or !=
    LessGreater = 3, // < or >
    Sum = 4,         // + or -
    Product = 5,     // * or /
    Prefix = 6,      // -X or !X
}

// Map our Lexer tokens to their Stickiness level
fn token_precedence(token: &Token) -> Precedence {
    match token {
        Token::EqEq | Token::NotEq => Precedence::Equals,
        Token::Less | Token::Greater | Token::LessEq | Token::GreaterEq => Precedence::LessGreater,
        Token::Plus | Token::Minus => Precedence::Sum,
        Token::Star | Token::Slash => Precedence::Product,
        _ => Precedence::Lowest,
    }
}

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token,
    peek_token: Token,
    pub errors: Vec<String>,
}

impl<'a> Parser<'a> {
    pub fn new(mut lexer: Lexer<'a>) -> Self {
        let current_token = lexer.next_token();
        let peek_token = lexer.next_token();

        Parser {
            lexer,
            current_token,
            peek_token,
            errors: Vec::new(),
        }
    }

    pub fn next_token(&mut self) {
        self.current_token = self.peek_token.clone();
        self.peek_token = self.lexer.next_token();
    }

    fn current_span(&self) -> Span {
        Span { line: self.lexer.line, col: self.lexer.col }
    }

    fn expect_peek(&mut self, expected: Token) -> bool {
        if self.peek_token == expected {
            self.next_token();
            true
        } else {
            let msg = format!("Expected {:?}, got {:?}", expected, self.peek_token);
            self.errors.push(msg);
            false
        }
    }

    fn peek_precedence(&self) -> Precedence {
        token_precedence(&self.peek_token)
    }

    fn current_precedence(&self) -> Precedence {
        token_precedence(&self.current_token)
    }

    // THE TOP LEVEL
    pub fn parse_program(&mut self) -> Program {
        let mut program = Program { functions: Vec::new() };
        while self.current_token != Token::EOF {
            if self.current_token == Token::Func {
                if let Some(func) = self.parse_function() {
                    program.functions.push(func);
                }
            } else {
                self.next_token();
            }
        }
        program
    }

    fn parse_function(&mut self) -> Option<Spanned<Function>> {
        let span = self.current_span();
        if !matches!(self.peek_token, Token::Ident(_)) { return None; }
        self.next_token(); 
        
        let name = match &self.current_token {
            Token::Ident(n) => n.clone(),
            _ => return None,
        };

        while self.current_token != Token::LBrace && self.current_token != Token::EOF {
            self.next_token();
        }

        let body = self.parse_block_statement();
        Some(Spanned {
            node: Function { name, params: Vec::new(), return_type: None, body },
            span,
        })
    }

    fn parse_block_statement(&mut self) -> BlockStatement {
        let mut statements = Vec::new();
        self.next_token(); 
        while self.current_token != Token::RBrace && self.current_token != Token::EOF {
            if let Some(stmt) = self.parse_statement() {
                statements.push(stmt);
            }
            self.next_token();
        }
        BlockStatement { statements }
    }

    // ROUTER
    fn parse_statement(&mut self) -> Option<Spanned<Statement>> {
        match self.current_token {
            Token::Let => self.parse_let_statement(),
            Token::Return => self.parse_return_statement(),
            _ => self.parse_expression_statement(), // If it's not a keyword, it must be math!
        }
    }

    fn parse_let_statement(&mut self) -> Option<Spanned<Statement>> {
        let span = self.current_span();
        let mut is_mut = false;

        if self.peek_token == Token::Mut {
            self.next_token(); 
            is_mut = true;
        }

        if !matches!(self.peek_token, Token::Ident(_)) { return None; }
        self.next_token(); 
        let name = match &self.current_token {
            Token::Ident(n) => n.clone(),
            _ => return None,
        };

        let mut ty = None;
        if self.peek_token == Token::Colon {
            self.next_token(); 
            if !matches!(self.peek_token, Token::Ident(_)) { return None; }
            self.next_token(); 
            let ty_span = self.current_span();
            let ty_name = match &self.current_token {
                Token::Ident(n) => n.clone(),
                _ => return None,
            };
            ty = Some(Spanned { node: ty_name, span: ty_span });
            if !self.expect_peek(Token::Assign) { return None; }
        } else if self.peek_token == Token::AssignDecl {
            self.next_token(); 
        } else {
            return None;
        }

        self.next_token(); 
        let value = self.parse_expression(Precedence::Lowest)?; 

        if !self.expect_peek(Token::Semicolon) { return None; }

        Some(Spanned { node: Statement::Let { name, is_mut, ty, value }, span })
    }

    fn parse_return_statement(&mut self) -> Option<Spanned<Statement>> {
        let span = self.current_span();
        self.next_token(); 

        if self.current_token == Token::Semicolon {
            return Some(Spanned { node: Statement::Return { value: None }, span });
        }

        let value = Some(self.parse_expression(Precedence::Lowest)?);
        if !self.expect_peek(Token::Semicolon) { return None; }

        Some(Spanned { node: Statement::Return { value }, span })
    }

    // Parses a line that is just pure math (e.g., `40 + 2;`)
    fn parse_expression_statement(&mut self) -> Option<Spanned<Statement>> {
        let span = self.current_span();
        let expr = self.parse_expression(Precedence::Lowest)?;
        
        if self.peek_token == Token::Semicolon {
            self.next_token();
        }

        Some(Spanned { node: Statement::Expression(expr), span })
    }

    // ==========================================
    // THE PRATT PARSER ENGINE
    // ==========================================
    fn parse_expression(&mut self, precedence: Precedence) -> Option<Spanned<Expression>> {
        // 1. Grab the prefix (the first number, variable, or negative sign)
        let mut left = self.parse_prefix()?;

        // 2. The Gravity Battle! Keep eating tokens as long as the NEXT token is stickier!
        while self.peek_token != Token::Semicolon && precedence < self.peek_precedence() {
            self.next_token(); // Move onto the infix operator (+, -, *, /)
            left = self.parse_infix(left)?;
        }

        Some(left)
    }

    // Parses the left side of the math
    fn parse_prefix(&mut self) -> Option<Spanned<Expression>> {
        let span = self.current_span();
        match &self.current_token {
            Token::Ident(name) => Some(Spanned { node: Expression::Identifier(name.clone()), span }),
            Token::Int(val) => Some(Spanned { node: Expression::Integer(*val as u64), span }),
            Token::Minus => {
                self.next_token();
                // Pass the Prefix stickiness to pull the next number tightly!
                let expr = Box::new(self.parse_expression(Precedence::Prefix)?);
                Some(Spanned { node: Expression::Unary { op: UnaryOp::Neg, expr }, span })
            }
            _ => {
                self.errors.push(format!("No prefix parse function for {:?}", self.current_token));
                None
            }
        }
    }

    // Parses the operator and the right side of the math, merging them into Piyush's AST
    fn parse_infix(&mut self, left: Spanned<Expression>) -> Option<Spanned<Expression>> {
        let span = self.current_span();
        
        let op = match self.current_token {
            Token::Plus => BinOp::Add,
            Token::Minus => BinOp::Sub,
            Token::Star => BinOp::Mul,
            Token::Slash => BinOp::Div,
            _ => return None, // Not a valid math operator
        };

        // Note the stickiness of the current operator
        let precedence = self.current_precedence();
        self.next_token(); 
        
        // Parse the right side using this operator's stickiness!
        let right = Box::new(self.parse_expression(precedence)?);

        Some(Spanned {
            node: Expression::Infix { left: Box::new(left), op, right },
            span, 
        })
    }
}
