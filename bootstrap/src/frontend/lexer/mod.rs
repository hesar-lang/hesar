// bootstrap/src/frontend/lexer/mod.rs

pub mod token;
pub mod scanner;

pub struct Lexer<'a> {
    pub input: &'a str,
    pub position: usize,
    pub read_position: usize,
    pub ch: Option<char>,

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
            } else if c == '/' && self.peek_char() == Some('/') {
                // It is a comment! We must skip the entire line.
                while let Some(cc) = self.ch {
                    if cc == '\n' {
                        break; // Stop skipping when we hit the next line
                    }
                    self.read_char();
                }
            } else {
                break;
            }
        }
    }
}
