// bootstrap/src/frontend/parser/mod.rs

pub mod statements;
pub mod expressions;

use crate::frontend::lexer::Lexer;
use crate::frontend::lexer::token::Token;
use crate::ast::*;

pub struct Parser<'a> {
    pub(super) lexer: Lexer<'a>,
    pub(super) current_token: Token,
    pub(super) peek_token: Token,
    pub errors: Vec<String>,
}

impl<'a> Parser<'a> {
    pub fn new(mut lexer: Lexer<'a>) -> Self {
        let current_token = lexer.next_token();
        let peek_token = lexer.next_token();
        Parser { lexer, current_token, peek_token, errors: Vec::new() }
    }

    pub fn next_token(&mut self) {
        self.current_token = self.peek_token.clone();
        self.peek_token = self.lexer.next_token();
    }

    pub(super) fn current_span(&self) -> Span {
        Span { line: self.lexer.line, col: self.lexer.col }
    }

    pub(super) fn expect_peek(&mut self, expected: Token) -> bool {
        if self.peek_token == expected {
            self.next_token();
            true
        } else {
            let msg = format!("Expected {:?}, got {:?}", expected, self.peek_token);
            self.errors.push(msg);
            false
        }
    }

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
}
