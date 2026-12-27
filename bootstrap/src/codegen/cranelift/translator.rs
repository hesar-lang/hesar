// bootstrap/src/codegen/cranelift/translator.rs

use std::collections::HashMap;

use cranelift_codegen::ir::{Function as ClFunction, InstBuilder, Type, Value, types};
use cranelift_codegen::isa::TargetFrontendConfig;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};

use super::types::to_cl_type;
use crate::ast::ast::{BinOp, Expression, Function, Span, Spanned, Statement, UnaryOp};
use crate::codegen::error::CodegenError;

type VarScope = HashMap<String, (Variable, Type)>;

pub fn translate_function(
    func: &Function,
    func_span: Span,
    cl_func: &mut ClFunction,
    builder_ctx: &mut FunctionBuilderContext,
    target_config: TargetFrontendConfig,
) -> Result<(), CodegenError> {
    let mut builder = FunctionBuilder::new(cl_func, builder_ctx);
    let entry = builder.create_block();
    builder.append_block_params_for_function_params(entry);
    builder.switch_to_block(entry);
    builder.seal_block(entry);

    let mut vars: VarScope = HashMap::new();
    for (idx, param) in func.params.iter().enumerate() {
        let ty = to_cl_type(&param.node.ty.node, param.node.ty.span)?;
        let var = builder.declare_var(ty);
        let val = builder.block_params(entry)[idx];
        builder.def_var(var, val);
        vars.insert(param.node.name.clone(), (var, ty));
    }

    let expected_ret = match &func.return_type {
        Some(rt) if rt.node != "None" => Some(to_cl_type(&rt.node, rt.span)?),
        _ => None,
    };

    let mut terminated = false;
    for stmt in &func.body.statements {
        if terminated {
            return Err(CodegenError {
                msg: "unreachable statement after return".to_string(),
                span: stmt.span,
            });
        }
        terminated = translate_stmt(&mut builder, stmt, &mut vars, expected_ret)?;
    }

    if !terminated {
        if expected_ret.is_some() {
            return Err(CodegenError {
                msg: format!("function '{}' missing return statement", func.name),
                span: func_span,
            });
        }
        builder.ins().return_(&[]);
    }

    // Note: in Cranelift 0.136+, finalize takes target_config.
    // (If your Cargo.toml pinned <= 0.135, change this line to: builder.finalize();)
    builder.finalize(target_config);
    Ok(())
}

fn translate_stmt(
    builder: &mut FunctionBuilder,
    stmt: &Spanned<Statement>,
    vars: &mut VarScope,
    expected_ret: Option<Type>,
) -> Result<bool, CodegenError> {
    match &stmt.node {
        Statement::Let { name, ty, value, .. } => {
            let var_ty = match ty {
                Some(t) => to_cl_type(&t.node, t.span)?,
                None => infer_expr_type(value, vars)?,
            };
            let val = translate_expr(builder, value, vars, var_ty)?;
            let var = builder.declare_var(var_ty);
            builder.def_var(var, val);
            vars.insert(name.clone(), (var, var_ty));
            Ok(false)
        }
        Statement::Return { value } => {
            match (value, expected_ret) {
                (Some(expr), Some(ret_ty)) => {
                    let val = translate_expr(builder, expr, vars, ret_ty)?;
                    builder.ins().return_(&[val]);
                }
                (None, None) => {
                    builder.ins().return_(&[]);
                }
                _ => {
                    return Err(CodegenError {
                        msg: "return value does not match function signature".to_string(),
                        span: stmt.span,
                    });
                }
            }
            Ok(true)
        }
        Statement::Expression(expr) => {
            let ty = infer_expr_type(expr, vars)?;
            let _ = translate_expr(builder, expr, vars, ty)?;
            Ok(false)
        }
        
        // --- THE BANDAGE ---
        _ => todo!("Piyush, wake up! Implement the v2 AST Statements (Assign, If, While, Defer)"),
    }
}

fn infer_expr_type(expr: &Spanned<Expression>, vars: &VarScope) -> Result<Type, CodegenError> {
    match &expr.node {
        Expression::Integer(_) => Ok(types::I32),
        Expression::Identifier(name) => vars
            .get(name)
            .map(|(_, ty)| *ty)
            .ok_or_else(|| CodegenError {
                msg: format!("unknown variable '{name}'"),
                span: expr.span,
            }),
        Expression::Unary { expr: inner, .. } => infer_expr_type(inner, vars),
        Expression::Infix { left, .. } => infer_expr_type(left, vars),
        
        // --- THE BANDAGE ---
        _ => todo!("Pending v2 AST Expression type inference (Boolean, Call, etc.)"),
    }
}

fn translate_expr(
    builder: &mut FunctionBuilder,
    expr: &Spanned<Expression>,
    vars: &VarScope,
    target_ty: Type,
) -> Result<Value, CodegenError> {
    match &expr.node {
        Expression::Integer(n) => Ok(builder.ins().iconst(target_ty, *n as i64)),
        Expression::Identifier(name) => {
            let (var, var_ty) = vars.get(name).ok_or_else(|| CodegenError {
                msg: format!("unknown variable '{name}'"),
                span: expr.span,
            })?;
            if *var_ty != target_ty {
                return Err(CodegenError {
                    msg: format!("type mismatch on '{name}'"),
                    span: expr.span,
                });
            }
            Ok(builder.use_var(*var))
        }
        Expression::Unary { op, expr: inner } => {
            let val = translate_expr(builder, inner, vars, target_ty)?;
            match op {
                UnaryOp::Neg => Ok(builder.ins().ineg(val)),
                _ => todo!("Pending v2 UnaryOp translations (Not, BitNot)"),
            }
        }
        Expression::Infix { left, op, right } => {
            let lhs = translate_expr(builder, left, vars, target_ty)?;
            let rhs = translate_expr(builder, right, vars, target_ty)?;
            let res = match op {
                BinOp::Add => builder.ins().iadd(lhs, rhs),
                BinOp::Sub => builder.ins().isub(lhs, rhs),
                BinOp::Mul => builder.ins().imul(lhs, rhs),
                BinOp::Div => builder.ins().sdiv(lhs, rhs),
                _ => todo!("Pending v2 BinOp translations (Eq, And, Or, etc.)"),
            };
            Ok(res)
        }
        
        // --- THE BANDAGE ---
        _ => todo!("Pending v2 AST Expression translations (Boolean, Call, MemberAccess, etc.)"),
    }
}
