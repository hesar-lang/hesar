use cranelift_codegen::ir::InstBuilder;

use super::control;
use super::expr::{infer_expr_type, translate_expr, translate_stmt_expr};
use super::state::FuncTranslator;
use crate::ast::ast::{BlockStatement, Expression, Span, Spanned, Statement};
use crate::codegen::cranelift::types::to_cl_type;
use crate::codegen::error::CodegenError;

pub(super) fn translate_block(
    state: &mut FuncTranslator,
    block: &BlockStatement,
) -> Result<bool, CodegenError> {
    state.push_scope();
    let terminated = translate_block_statements(state, block)?;
    if !terminated {
        control::flush_top_scope_defers(state)?;
    }
    state.pop_scope();
    Ok(terminated)
}

pub(super) fn translate_block_statements(
    state: &mut FuncTranslator,
    block: &BlockStatement,
) -> Result<bool, CodegenError> {
    let mut terminated = false;
    for stmt in &block.statements {
        if terminated {
            return Err(CodegenError {
                msg: "unreachable statement after terminator".to_string(),
                span: stmt.span,
            });
        }
        terminated = translate_stmt(state, stmt)?;
    }
    Ok(terminated)
}

fn translate_stmt(state: &mut FuncTranslator, stmt: &Spanned<Statement>) -> Result<bool, CodegenError> {
    match &stmt.node {
        Statement::Let { name, is_mut, ty, value } => translate_let(state, name, *is_mut, ty, value),
        Statement::Assign { target, value } => translate_assign(state, target, value),
        Statement::Return { value } => translate_return(state, value, stmt.span),
        Statement::If { condition, consequence, alternative } => {
            control::translate_if(state, condition, consequence, alternative)
        }
        Statement::While { condition, body } => control::translate_while(state, condition, body),
        Statement::Break => control::translate_break(state, stmt.span),
        Statement::Continue => control::translate_continue(state, stmt.span),
        Statement::Defer(blk) => control::translate_defer(state, blk, stmt.span),
        Statement::Expression(expr) => {
            translate_stmt_expr(state, expr)?;
            Ok(false)
        }
    }
}

fn translate_let(
    state: &mut FuncTranslator,
    name: &str,
    is_mut: bool,
    ty: &Option<Spanned<String>>,
    value: &Spanned<Expression>,
) -> Result<bool, CodegenError> {
    let var_ty = match ty {
        Some(t) => to_cl_type(&t.node, t.span)?,
        None => infer_expr_type(value, state)?,
    };
    let val = translate_expr(state, value, var_ty)?;
    let var = state.builder.declare_var(var_ty);
    state.builder.def_var(var, val);
    state.define_var(name.to_string(), var, var_ty, is_mut);
    Ok(false)
}

fn translate_assign(
    state: &mut FuncTranslator,
    target: &Spanned<Expression>,
    value: &Spanned<Expression>,
) -> Result<bool, CodegenError> {
    let Expression::Identifier(name) = &target.node else {
        return Err(CodegenError { msg: "invalid assignment target".to_string(), span: target.span });
    };
    let info = state.lookup_var(name).ok_or_else(|| CodegenError {
        msg: format!("unknown variable '{name}'"),
        span: target.span,
    })?;
    if !info.is_mut {
        return Err(CodegenError {
            msg: format!("cannot assign to immutable variable '{name}'"),
            span: target.span,
        });
    }
    let val = translate_expr(state, value, info.ty)?;
    state.builder.def_var(info.var, val);
    Ok(false)
}

fn translate_return(
    state: &mut FuncTranslator,
    value: &Option<Spanned<Expression>>,
    span: Span,
) -> Result<bool, CodegenError> {
    let ret_val = match (value, state.expected_ret) {
        (Some(expr), Some(ret_ty)) => Some(translate_expr(state, expr, ret_ty)?),
        (None, None) => None,
        _ => {
            return Err(CodegenError {
                msg: "return value does not match function signature".to_string(),
                span,
            });
        }
    };
    control::flush_all_defers(state)?;
    match ret_val {
        Some(v) => { state.builder.ins().return_(&[v]); }
        None => { state.builder.ins().return_(&[]); }
    }
    Ok(true)
}
