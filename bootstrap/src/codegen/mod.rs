pub mod error;
pub mod linker;
pub mod cranelift;

use crate::ast::ast::*;
pub use error::CodegenError;

pub fn compile_to_obj(program: &Program) -> Result<Vec<u8>, CodegenError> {
    cranelift::compile(program)
}
