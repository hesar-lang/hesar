// bootstrap/src/frontend/parser/expressions.rs

use super::Parser;
use crate::frontend::lexer::token::Token;
use crate::ast::ast::*;

#[derive(PartialEq, PartialOrd, Debug, Clone, Copy)]
pub enum Precedence {
    Lowest = 1,
    Equals = 2,      
    LessGreater = 3, 
    Sum = 4,         
    Product = 5,     
    Prefix = 6,      
}

impl<'a> Parser<'a> {
    pub(super) fn peek_precedence(&self) -> Precedence {
        self.token_precedence(&self.peek_token)
    }

    pub(super) fn current_precedence(&self) -> Precedence {
        self.token_precedence(&self.current_token)
    }

    fn token_precedence(&self, token: &Token) -> Precedence {
        match token {
            Token::EqEq | Token::NotEq => Precedence::Equals,
            Token::Less | Token::Greater | Token::LessEq | Token::GreaterEq => Precedence::LessGreater,
            Token::Plus | Token::Minus => Precedence::Sum,
            Token::Star | Token::Slash => Precedence::Product,
            _ => Precedence::Lowest,
        }
    }

    pub(super) fn parse_expression(&mut self, precedence: Precedence) -> Option<Spanned<Expression>> {
        let mut left = self.parse_prefix()?;
        while self.peek_token != Token::Semicolon && precedence < self.peek_precedence() {
            self.next_token(); 
            left = self.parse_infix(left)?;
        }
        Some(left)
    }

    fn parse_prefix(&mut self) -> Option<Spanned<Expression>> {
        let span = self.current_span();
        match &self.current_token {
            Token::Ident(name) => Some(Spanned { node: Expression::Identifier(name.clone()), span }),
            Token::Int(val) => Some(Spanned { node: Expression::Integer(*val as u64), span }),
            Token::Minus => {
                self.next_token();
                let expr = Box::new(self.parse_expression(Precedence::Prefix)?);
                Some(Spanned { node: Expression::Unary { op: UnaryOp::Neg, expr }, span })
            }
            Token::LParen => {
                self.next_token();
                let expr = self.parse_expression(Precedence::Lowest)?;
                if !self.expect_peek(Token::RParen) {
                    return None;
                }
                Some(expr)
            }
            _ => {
                self.errors.push(format!("No prefix parse function for {:?}", self.current_token));
                None
            }
        }
    }

    fn parse_infix(&mut self, left: Spanned<Expression>) -> Option<Spanned<Expression>> {
        let span = self.current_span();
        let op = match self.current_token {
            Token::Plus => BinOp::Add, Token::Minus => BinOp::Sub,
            Token::Star => BinOp::Mul, Token::Slash => BinOp::Div,
            _ => return None, 
        };

        let precedence = self.current_precedence();
        self.next_token(); 
        
        let right = Box::new(self.parse_expression(precedence)?);
        Some(Spanned { node: Expression::Infix { left: Box::new(left), op, right }, span })
    }
}
