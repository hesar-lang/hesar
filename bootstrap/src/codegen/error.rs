use crate::ast::ast::Span;
use std::fmt;

#[derive(Debug)]
pub struct CodegenError {
    pub msg: String,
    pub span: Span
}

impl fmt::Display for CodegenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}|{}]: {}", self.span.line, self.span.col, self.msg)
    } 
}
