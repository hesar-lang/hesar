// bootstrap/src/frontend/parser/statements.rs

use super::Parser;
use crate::frontend::lexer::token::Token;
use crate::ast::ast::*;
use super::expressions::Precedence; 

impl<'a> Parser<'a> {
    pub(super) fn parse_block_statement(&mut self) -> BlockStatement {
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

    pub(super) fn parse_statement(&mut self) -> Option<Spanned<Statement>> {
        match self.current_token {
            Token::Let => self.parse_let_statement(),
            Token::Return => self.parse_return_statement(),
            Token::If => self.parse_if_statement(),
            Token::While => self.parse_while_statement(),
            Token::Defer => self.parse_defer_statement(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_let_statement(&mut self) -> Option<Spanned<Statement>> {
        let span = self.current_span();
        let mut is_mut = false;

        if self.peek_token == Token::Mut {
            self.next_token(); 
            is_mut = true;
        }

        if !matches!(self.peek_token, Token::Ident(_)) { 
            self.errors.push("Expected a variable name after 'let'".to_string());
            return None; 
        }
        self.next_token(); 
        let name = match &self.current_token {
            Token::Ident(n) => n.clone(),
            _ => return None,
        };

        let mut ty = None;
        if self.peek_token == Token::Colon {
            self.next_token(); 
            if !matches!(self.peek_token, Token::Ident(_)) { 
                self.errors.push("Expected type after ':'".to_string());
                return None; 
            }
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
            self.errors.push("Expected ':' or ':=' in let statement".to_string());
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

    fn parse_if_statement(&mut self) -> Option<Spanned<Statement>> {
        let span = self.current_span();
        self.next_token(); // Move past 'if'

        let condition = self.parse_expression(Precedence::Lowest)?;

        if !self.expect_peek(Token::LBrace) { return None; }
        let consequence = self.parse_block_statement();

        let mut alternative = None;
        if self.peek_token == Token::Else {
            self.next_token(); // Move to 'else'
            if !self.expect_peek(Token::LBrace) { return None; }
            alternative = Some(self.parse_block_statement());
        }

        Some(Spanned {
            node: Statement::If { 
                condition: Spanned { node: condition.node, span: condition.span }, 
                consequence, 
                alternative 
            },
            span,
        })
    }

    fn parse_while_statement(&mut self) -> Option<Spanned<Statement>> {
        let span = self.current_span();
        self.next_token(); // Move past 'while'

        let condition = self.parse_expression(Precedence::Lowest)?;

        if !self.expect_peek(Token::LBrace) { return None; }
        let body = self.parse_block_statement();

        Some(Spanned {
            node: Statement::While { 
                condition: Spanned { node: condition.node, span: condition.span }, 
                body 
            },
            span,
        })
    }

    fn parse_defer_statement(&mut self) -> Option<Spanned<Statement>> {
        let span = self.current_span();
        self.next_token(); // Move past 'defer'

        if !self.expect_peek(Token::LBrace) { return None; }
        let block = self.parse_block_statement();

        Some(Spanned {
            node: Statement::Defer(block),
            span,
        })
    }

    pub(super) fn parse_expression_statement(&mut self) -> Option<Spanned<Statement>> {
        let span = self.current_span();
        let expr = self.parse_expression(Precedence::Lowest)?;
        
        // --- Intercept Assignment (e.g., x = 5) ---
        if self.peek_token == Token::Assign {
            self.next_token(); // move to '='
            self.next_token(); // move to the value
            let value = self.parse_expression(Precedence::Lowest)?;
            
            if self.peek_token == Token::Semicolon {
                self.next_token();
            }
            return Some(Spanned { 
                node: Statement::Assign { target: expr, value }, 
                span 
            });
        }

        if self.peek_token == Token::Semicolon {
            self.next_token();
        }
        Some(Spanned { node: Statement::Expression(expr), span })
    }
}
