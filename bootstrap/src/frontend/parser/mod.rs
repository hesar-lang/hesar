// bootstrap/src/frontend/parser/mod.rs

pub mod statements;
pub mod expressions;

use crate::frontend::lexer::Lexer;
use crate::frontend::lexer::token::Token;
use crate::ast::ast::*;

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
                } else if self.current_token == Token::Func {
                    self.next_token();
                }
            } else {
                self.next_token();
            }
        }
        program
    }

    fn parse_function(&mut self) -> Option<Spanned<Function>> {
        let span = self.current_span();
        if !matches!(self.peek_token, Token::Ident(_)) {
            self.errors.push(format!("Expected function name, got {:?}", self.peek_token));
            return None;
        }
        self.next_token();

        let name = match &self.current_token {
            Token::Ident(n) => n.clone(),
            _ => return None,
        };

        // 1. Parse parameter list: (...)
        if !self.expect_peek(Token::LParen) {
            return None;
        }

        let mut params = Vec::new();
        if self.peek_token == Token::RParen {
            self.next_token();
        } else {
            loop {
                if !matches!(self.peek_token, Token::Ident(_)) {
                    self.errors.push(format!("Expected parameter name, got {:?}", self.peek_token));
                    return None;
                }
                self.next_token();
                let param_span = self.current_span();
                let param_name = match &self.current_token {
                    Token::Ident(n) => n.clone(),
                    _ => return None,
                };

                if !self.expect_peek(Token::Colon) {
                    return None;
                }

                if !matches!(self.peek_token, Token::Ident(_)) {
                    self.errors.push(format!("Expected parameter type, got {:?}", self.peek_token));
                    return None;
                }
                self.next_token();
                let ty_span = self.current_span();
                let ty_name = match &self.current_token {
                    Token::Ident(n) => n.clone(),
                    _ => return None,
                };

                params.push(Spanned {
                    node: Param {
                        name: param_name,
                        ty: Spanned { node: ty_name, span: ty_span },
                    },
                    span: param_span,
                });

                if self.peek_token == Token::Comma {
                    self.next_token();
                    if self.peek_token == Token::RParen {
                        self.next_token();
                        break;
                    }
                } else if self.peek_token == Token::RParen {
                    self.next_token();
                    break;
                } else {
                    self.errors.push(format!("Expected ',' or ')', got {:?}", self.peek_token));
                    return None;
                }
            }
        }

        // 2. Parse optional return type: -> Type (or -> None)
        let mut return_type = None;
        if self.peek_token == Token::Arrow {
            self.next_token();
            match &self.peek_token {
                Token::Ident(t) => {
                    let ty_name = t.clone();
                    self.next_token();
                    let rt_span = self.current_span();
                    return_type = Some(Spanned { node: ty_name, span: rt_span });
                }
                Token::NoneVal => {
                    self.next_token();
                    return_type = None;
                }
                other => {
                    self.errors.push(format!("Expected return type after '->', got {:?}", other));
                    return None;
                }
            }
        }

        // 3. Parse function body: { ... }
        if !self.expect_peek(Token::LBrace) {
            return None;
        }

        let body = self.parse_block_statement();
        Some(Spanned {
            node: Function { name, params, return_type, body },
            span,
        })
    }
}
