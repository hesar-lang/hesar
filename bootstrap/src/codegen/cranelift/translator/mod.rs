mod control;
mod expr;
mod infix;
mod state;
mod stmt;

use std::collections::HashMap;

use cranelift_codegen::ir::{Function as ClFunction, InstBuilder, Signature};
use cranelift_codegen::isa::TargetFrontendConfig;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::FuncId;
use cranelift_object::ObjectModule;

use super::types::to_cl_type;
use crate::ast::ast::{Function, Span};
use crate::codegen::error::CodegenError;
use state::FuncTranslator;

pub fn translate_function(
    func: &Function,
    func_span: Span,
    cl_func: &mut ClFunction,
    builder_ctx: &mut FunctionBuilderContext,
    module: &mut ObjectModule,
    funcs: &HashMap<String, (FuncId, Signature)>,
    target_config: TargetFrontendConfig,
) -> Result<(), CodegenError> {
    let mut builder = FunctionBuilder::new(cl_func, builder_ctx);
    let entry = builder.create_block();
    builder.append_block_params_for_function_params(entry);
    builder.switch_to_block(entry);
    builder.seal_block(entry);

    let expected_ret = match &func.return_type {
        Some(rt) if rt.node != "None" => Some(to_cl_type(&rt.node, rt.span)?),
        _ => None,
    };

    let mut state = FuncTranslator {
        builder,
        module,
        funcs,
        expected_ret,
        scopes: Vec::new(),
        loops: Vec::new(),
    };

    state.push_scope();
    for (idx, param) in func.params.iter().enumerate() {
        let ty = to_cl_type(&param.node.ty.node, param.node.ty.span)?;
        let var = state.builder.declare_var(ty);
        let val = state.builder.block_params(entry)[idx];
        state.builder.def_var(var, val);
        state.define_var(param.node.name.clone(), var, ty, false);
    }

    let terminated = stmt::translate_block_statements(&mut state, &func.body)?;
    if !terminated {
        if expected_ret.is_some() {
            return Err(CodegenError {
                msg: format!("function '{}' missing return statement", func.name),
                span: func_span,
            });
        }
        control::flush_top_scope_defers(&mut state)?;
        state.builder.ins().return_(&[]);
    }
    state.pop_scope();

    state.builder.finalize(target_config);
    Ok(())
}
