// bootstrap/src/frontend/lexer.rs

use super::token::Token;

pub struct Lexer<'a> {
    input: &'a str,
    position: usize,      // Current byte position
    read_position: usize, // Next byte position
    pub ch: Option<char>, // The current character under inspection

    // The GPS Coordinates for Piyush's AST
    pub line: usize,
    pub col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer {
            input,
            position: 0,
            read_position: 0,
            ch: None,
            line: 1, 
            col: 0,  
        };
        lexer.read_char();
        lexer
    }

    pub fn read_char(&mut self) {
        if let Some('\n') = self.ch {
            self.line += 1;
            self.col = 0; 
        }

        if self.read_position >= self.input.len() {
            self.ch = None; 
        } else {
            self.ch = self.input.chars().nth(self.read_position);
        }

        self.position = self.read_position;
        self.read_position += 1;
        self.col += 1; 
    }

    pub fn peek_char(&self) -> Option<char> {
        if self.read_position >= self.input.len() {
            None
        } else {
            self.input.chars().nth(self.read_position)
        }
    }

    pub fn skip_whitespace(&mut self) {
        while let Some(c) = self.ch {
            if c.is_whitespace() {
                self.read_char();
            } else {
                break;
            }
        }
    }

    // THE COMPLETE ENGINE
    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let token = match self.ch {
            // --- Multi-Character Operators (v0.6) ---
            Some(':') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::AssignDecl // :=
                } else {
                    Token::Colon // :
                }
            }
            Some('-') => {
                if self.peek_char() == Some('>') {
                    self.read_char();
                    Token::Arrow // ->
                } else {
                    Token::Minus // -
                }
            }
            Some('=') => {
                if self.peek_char() == Some('>') {
                    self.read_char();
                    Token::FatArrow // =>
                } else if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::EqEq // ==
                } else {
                    Token::Assign // =
                }
            }
            Some('?') => {
                if self.peek_char() == Some('!') {
                    self.read_char();
                    Token::QuestionBang // ?!
                } else {
                    Token::Question // ?
                }
            }
            Some('!') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::NotEq // !=
                } else {
                    Token::Bang // !
                }
            }
            Some('<') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::LessEq // <=
                } else if self.peek_char() == Some('<') {
                    self.read_char();
                    Token::Shl // <<
                } else {
                    Token::Less // <
                }
            }
            Some('>') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    Token::GreaterEq // >=
                } else if self.peek_char() == Some('>') {
                    self.read_char();
                    Token::Shr // >>
                } else {
                    Token::Greater // >
                }
            }
            Some('.') => {
                if self.peek_char() == Some('.') {
                    self.read_char();
                    Token::DotDot // ..
                } else {
                    Token::Dot // .
                }
            }

            // --- Single Character Operators ---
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
            Some('&') => Token::Ampersand,
            Some('|') => Token::Pipe,
            Some('^') => Token::Caret,

            // --- Identifiers, Keywords, and Numbers ---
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
            "pub" => Token::Pub,
            "priv" => Token::Priv,
            "import" => Token::Import,
            "func" => Token::Func,
            "struct" => Token::Struct,
            "enum" => Token::Enum,
            "union" => Token::Union,
            "impl" => Token::Impl,
            "type" => Token::Type,
            "let" => Token::Let,
            "mut" => Token::Mut,
            "if" => Token::If,
            "else" => Token::Else,
            "while" => Token::While,
            "match" => Token::Match,
            "defer" => Token::Defer,
            "return" => Token::Return,
            "as" => Token::As,
            "is" => Token::Is,
            "extern" => Token::Extern,
            "test" => Token::Test,
            "Self" => Token::SelfKeyword,
            "true" => Token::True,
            "false" => Token::False,
            "None" => Token::NoneVal,
            "Error" => Token::ErrorVal,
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
}
