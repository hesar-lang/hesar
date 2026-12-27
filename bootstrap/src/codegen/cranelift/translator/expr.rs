use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{InstBuilder, Type, Value, types};
use cranelift_module::Module;

use super::infix::translate_infix;
use super::state::FuncTranslator;
use crate::ast::ast::{BinOp, Expression, Spanned, UnaryOp};
use crate::codegen::error::CodegenError;

pub(super) fn infer_expr_type(
    expr: &Spanned<Expression>,
    state: &FuncTranslator,
) -> Result<Type, CodegenError> {
    match &expr.node {
        Expression::Integer(_) => Ok(types::I32),
        Expression::Boolean(_) => Ok(types::I8),
        Expression::Identifier(name) => state.lookup_var(name).map(|v| v.ty).ok_or_else(|| CodegenError {
            msg: format!("unknown variable '{name}'"),
            span: expr.span,
        }),
        Expression::Unary { op: UnaryOp::Not, .. } => Ok(types::I8),
        Expression::Unary { expr: inner, .. } => infer_expr_type(inner, state),
        Expression::Infix { op, left, .. } => {
            if matches!(
                op,
                BinOp::Eq | BinOp::NotEq | BinOp::Less | BinOp::LessEq
                | BinOp::Greater | BinOp::GreaterEq | BinOp::And | BinOp::Or
            ) {
                Ok(types::I8)
            } else {
                infer_expr_type(left, state)
            }
        }
        Expression::Call { function, .. } => infer_call_type(function, state),
        Expression::StringLit(_) | Expression::MemberAccess { .. } => Err(CodegenError {
            msg: "strings and member access are not implemented yet".to_string(),
            span: expr.span,
        }),
    }
}

pub(super) fn translate_stmt_expr(
    state: &mut FuncTranslator,
    expr: &Spanned<Expression>,
) -> Result<(), CodegenError> {
    if let Expression::Call { function, arguments } = &expr.node {
        let _ = translate_call_raw(state, function, arguments)?;
        return Ok(());
    }
    let ty = infer_expr_type(expr, state)?;
    let _ = translate_expr(state, expr, ty)?;
    Ok(())
}

pub(super) fn translate_expr(
    state: &mut FuncTranslator,
    expr: &Spanned<Expression>,
    target_ty: Type,
) -> Result<Value, CodegenError> {
    match &expr.node {
        Expression::Integer(n) => Ok(state.builder.ins().iconst(target_ty, *n as i64)),
        Expression::Boolean(b) => Ok(state.builder.ins().iconst(types::I8, if *b { 1 } else { 0 })),
        Expression::Identifier(name) => {
            let info = state.lookup_var(name).ok_or_else(|| CodegenError {
                msg: format!("unknown variable '{name}'"),
                span: expr.span,
            })?;
            if info.ty != target_ty {
                return Err(CodegenError { msg: format!("type mismatch on '{name}'"), span: expr.span });
            }
            Ok(state.builder.use_var(info.var))
        }
        Expression::Unary { op, expr: inner } => translate_unary(state, *op, inner, target_ty),
        Expression::Infix { left, op, right } => translate_infix(state, left, *op, right, target_ty),
        Expression::Call { function, arguments } => {
            translate_call_raw(state, function, arguments)?.ok_or_else(|| CodegenError {
                msg: "cannot use `None`-returning function as a value".to_string(),
                span: expr.span,
            })
        }
        Expression::StringLit(_) | Expression::MemberAccess { .. } => Err(CodegenError {
            msg: "strings and member access are not implemented yet".to_string(),
            span: expr.span,
        }),
    }
}

fn translate_unary(
    state: &mut FuncTranslator,
    op: UnaryOp,
    inner: &Spanned<Expression>,
    target_ty: Type,
) -> Result<Value, CodegenError> {
    let val = translate_expr(state, inner, target_ty)?;
    match op {
        UnaryOp::Neg => Ok(state.builder.ins().ineg(val)),
        UnaryOp::BitNot => Ok(state.builder.ins().bnot(val)),
        UnaryOp::Not => Ok(state.builder.ins().icmp_imm_u(IntCC::Equal, val, 0i64)),
    }
}

fn infer_call_type(callee: &Spanned<Expression>, state: &FuncTranslator) -> Result<Type, CodegenError> {
    let Expression::Identifier(name) = &callee.node else {
        return Err(CodegenError { msg: "member calls not implemented yet".to_string(), span: callee.span });
    };
    let (_, sig) = state.funcs.get(name).ok_or_else(|| CodegenError {
        msg: format!("unknown function '{name}'"),
        span: callee.span,
    })?;
    sig.returns.first().map(|p| p.value_type).ok_or_else(|| CodegenError {
        msg: format!("function '{name}' returns None and has no value"),
        span: callee.span,
    })
}

fn translate_call_raw(
    state: &mut FuncTranslator,
    callee: &Spanned<Expression>,
    args: &[Spanned<Expression>],
) -> Result<Option<Value>, CodegenError> {
    let Expression::Identifier(name) = &callee.node else {
        return Err(CodegenError { msg: "member calls not implemented yet".to_string(), span: callee.span });
    };
    let (func_id, sig) = state.funcs.get(name).cloned().ok_or_else(|| CodegenError {
        msg: format!("unknown function '{name}'"),
        span: callee.span,
    })?;
    if args.len() != sig.params.len() {
        return Err(CodegenError { msg: format!("wrong arg count for '{name}'"), span: callee.span });
    }
    let mut arg_vals = Vec::with_capacity(args.len());
    for (arg, param) in args.iter().zip(sig.params.iter()) {
        arg_vals.push(translate_expr(state, arg, param.value_type)?);
    }
    let func_ref = state.module.declare_func_in_func(func_id, state.builder.func);
    let inst = state.builder.ins().call(func_ref, &arg_vals);
    Ok(state.builder.inst_results(inst).first().copied())
}
