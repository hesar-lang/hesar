// bootstrap/src/frontend/parser/expressions.rs

use super::Parser;
use crate::frontend::lexer::token::Token;
use crate::ast::ast::*;

#[derive(PartialEq, PartialOrd, Debug, Clone, Copy)]
pub enum Precedence {
    Lowest = 1,
    Or = 2,          // ||
    And = 3,         // &&
    Equals = 4,      // ==, !=
    LessGreater = 5, // <, >, <=, >=
    BitOr = 6,       // |
    BitXor = 7,      // ^
    BitAnd = 8,      // &
    Shift = 9,       // <<, >>
    Sum = 10,        // +, -
    Product = 11,    // *, /, %
    Prefix = 12,     // -X, !X, ~X
    Call = 13,       // my_func(x)
    Index = 14,      // array[x] or obj.field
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
            Token::OrOr => Precedence::Or,
            Token::AndAnd => Precedence::And,
            Token::EqEq | Token::NotEq => Precedence::Equals,
            Token::Less | Token::Greater | Token::LessEq | Token::GreaterEq => Precedence::LessGreater,
            Token::Pipe => Precedence::BitOr,
            Token::Caret => Precedence::BitXor,
            Token::Ampersand => Precedence::BitAnd,
            Token::Shl | Token::Shr => Precedence::Shift,
            Token::Plus | Token::Minus => Precedence::Sum,
            Token::Star | Token::Slash | Token::Mod => Precedence::Product,
            Token::LParen => Precedence::Call,
            Token::Dot => Precedence::Index,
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
            Token::True => Some(Spanned { node: Expression::Boolean(true), span }),
            Token::False => Some(Spanned { node: Expression::Boolean(false), span }),
            
            Token::Minus | Token::Bang | Token::Tilde => {
                let op = match self.current_token {
                    Token::Minus => UnaryOp::Neg,
                    Token::Bang => UnaryOp::Not,
                    Token::Tilde => UnaryOp::BitNot,
                    _ => unreachable!(),
                };
                self.next_token();
                let expr = Box::new(self.parse_expression(Precedence::Prefix)?);
                Some(Spanned { node: Expression::Unary { op, expr }, span })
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
            Token::Star => BinOp::Mul, Token::Slash => BinOp::Div, Token::Mod => BinOp::Mod,
            Token::EqEq => BinOp::Eq, Token::NotEq => BinOp::NotEq,
            Token::Less => BinOp::Less, Token::LessEq => BinOp::LessEq,
            Token::Greater => BinOp::Greater, Token::GreaterEq => BinOp::GreaterEq,
            Token::AndAnd => BinOp::And, Token::OrOr => BinOp::Or,
            Token::Ampersand => BinOp::BitAnd, Token::Pipe => BinOp::BitOr, Token::Caret => BinOp::BitXor,
            Token::Shl => BinOp::Shl, Token::Shr => BinOp::Shr,
            _ => return None, 
        };

        let precedence = self.current_precedence();
        self.next_token(); 
        
        let right = Box::new(self.parse_expression(precedence)?);
        Some(Spanned { node: Expression::Infix { left: Box::new(left), op, right }, span })
    }
}
