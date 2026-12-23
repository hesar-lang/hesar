use crate::ast::ast::{Function, Span};
use crate::codegen::error::CodegenError;
use cranelift_codegen::ir::{AbiParam, Signature, Type, types};

pub fn to_cl_type(name: &str, span: Span) -> Result<Type, CodegenError> {
    match name {
        "i32" | "u32" => Ok(types::I32),
        "i64" | "u64" => Ok(types::I64),
        "i16" | "u16" => Ok(types::I16),
        "i8" | "u8" | "bool" => Ok(types::I8),
        "f32" => Ok(types::F32),
        "f64" => Ok(types::F64),
        other => Err(CodegenError {
            msg: format!("unsupported type '{other}'"),
            span,
        }),
    }
}

pub fn build_signature(func: &Function, mut sig: Signature) -> Result<Signature, CodegenError> {
    for param in &func.params {
        let ty = to_cl_type(&param.node.ty.node, param.node.ty.span)?;
        sig.params.push(AbiParam::new(ty));
    }

    if let Some(ret) = &func.return_type {
        if ret.node != "None" {
            let ty = to_cl_type(&ret.node, ret.span)?;
            sig.returns.push(AbiParam::new(ty));
        }
    }

    Ok(sig)
}
