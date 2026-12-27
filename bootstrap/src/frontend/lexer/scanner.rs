// bootstrap/src/frontend/lexer/scanner.rs

use super::Lexer;
use super::token::Token;

impl<'a> Lexer<'a> {
    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let token = match self.ch {
            Some(':') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::AssignDecl
                } else {
                    Token::Colon
                }
            }
            Some('-') => {
                if self.peek_char() == Some('>') {
                    self.read_char();
                    Token::Arrow
                } else {
                    Token::Minus
                }
            }
            Some('=') => {
                if self.peek_char() == Some('>') {
                    self.read_char();
                    Token::FatArrow
                } else if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::EqEq
                } else {
                    Token::Assign
                }
            }
            Some('?') => {
                if self.peek_char() == Some('!') {
                    self.read_char();
                    Token::QuestionBang
                } else {
                    Token::Question
                }
            }
            Some('!') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::NotEq
                } else {
                    Token::Bang
                }
            }
            Some('<') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::LessEq
                } else if self.peek_char() == Some('<') {
                    self.read_char();
                    Token::Shl
                } else {
                    Token::Less
                }
            }
            Some('>') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::GreaterEq
                } else if self.peek_char() == Some('>') {
                    self.read_char();
                    Token::Shr
                } else {
                    Token::Greater
                }
            }
            Some('.') => {
                if self.peek_char() == Some('.') {
                    self.read_char();
                    Token::DotDot
                } else {
                    Token::Dot
                }
            }
            Some('&') => {
                if self.peek_char() == Some('&') {
                    self.read_char();
                    Token::AndAnd // &&
                } else {
                    Token::Ampersand // &
                }
            }
            Some('|') => {
                if self.peek_char() == Some('|') {
                    self.read_char();
                    Token::OrOr // ||
                } else {
                    Token::Pipe // |
                }
            }
            Some('~') => Token::Tilde,
            
            // --- THE NEW STRING PARSER ---
            Some('"') => self.read_string(),
            
            Some(';') => Token::Semicolon,
            Some(',') => Token::Comma,
            Some('(') => Token::LParen,
            Some(')') => Token::RParen,
            Some('{') => Token::LBrace,
            Some('}') => Token::RBrace,
            Some('[') => Token::LBracket,
            Some(']') => Token::RBracket,
            Some('+') => Token::Plus,
            Some('*') => Token::Star,
            Some('/') => Token::Slash,
            Some('%') => Token::Mod,
            Some('^') => Token::Caret,
            Some(c) if c.is_alphabetic() || c == '_' => {
                return self.read_identifier_or_keyword();
            }
            Some(c) if c.is_numeric() => {
                return self.read_number();
            }
            None => Token::EOF,
            Some(c) => Token::Illegal(c),
        };

        self.read_char();
        token
    }

    fn read_identifier_or_keyword(&mut self) -> Token {
        let start = self.position;
        while let Some(c) = self.ch {
            if c.is_alphabetic() || c.is_numeric() || c == '_' {
                self.read_char();
            } else {
                break;
            }
        }
        let word = &self.input[start..self.position];
        
        match word {
            "pub" => Token::Pub, "priv" => Token::Priv, "import" => Token::Import,
            "func" => Token::Func, "struct" => Token::Struct, "enum" => Token::Enum,
            "union" => Token::Union, "impl" => Token::Impl, "type" => Token::Type,
            "let" => Token::Let, "mut" => Token::Mut, "if" => Token::If,
            "else" => Token::Else, "while" => Token::While, "match" => Token::Match,
            "defer" => Token::Defer, "return" => Token::Return, "as" => Token::As,
            "is" => Token::Is, "extern" => Token::Extern, "test" => Token::Test,
            "Self" => Token::SelfKeyword, "true" => Token::True, "false" => Token::False,
            "None" => Token::NoneVal, "Error" => Token::ErrorVal,
            _ => Token::Ident(word.to_string()), 
        }
    }

    fn read_number(&mut self) -> Token {
        let start = self.position;
        while let Some(c) = self.ch {
            if c.is_numeric() {
                self.read_char();
            } else {
                break;
            }
        }
        let num_str = &self.input[start..self.position];
        Token::Int(num_str.parse::<i64>().unwrap_or(0)) 
    }

    // --- NEW: Read Strings cleanly ---
    fn read_string(&mut self) -> Token {
        let start = self.position + 1; // Skip the opening quote
        loop {
            self.read_char();
            if self.ch == Some('"') || self.ch.is_none() {
                break;
            }
        }
        let s = &self.input[start..self.position];
        Token::StringLit(s.to_string())
        // Note: The closing quote is consumed automatically by the 
        // self.read_char() at the very end of the next_token() function!
    }
}
