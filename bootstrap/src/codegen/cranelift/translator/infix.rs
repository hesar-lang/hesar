use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{BlockArg, InstBuilder, Type, Value, types};

use super::expr::{infer_expr_type, translate_expr};
use super::state::FuncTranslator;
use crate::ast::ast::{BinOp, Expression, Spanned};
use crate::codegen::error::CodegenError;

pub(super) fn translate_infix(
    state: &mut FuncTranslator,
    left: &Spanned<Expression>,
    op: BinOp,
    right: &Spanned<Expression>,
    target_ty: Type,
) -> Result<Value, CodegenError> {
    match op {
        BinOp::And | BinOp::Or => translate_short_circuit(state, left, op, right),
        BinOp::Eq
        | BinOp::NotEq
        | BinOp::Less
        | BinOp::LessEq
        | BinOp::Greater
        | BinOp::GreaterEq => translate_icmp(state, left, op, right),
        _ => translate_alu(state, left, op, right, target_ty),
    }
}

fn translate_short_circuit(
    state: &mut FuncTranslator,
    left: &Spanned<Expression>,
    op: BinOp,
    right: &Spanned<Expression>,
) -> Result<Value, CodegenError> {
    let lhs = translate_expr(state, left, types::I8)?;
    let rhs_bb = state.builder.create_block();
    let merge_bb = state.builder.create_block();
    state.builder.append_block_param(merge_bb, types::I8);

    match op {
        BinOp::And => {
            let f = state.builder.ins().iconst(types::I8, 0);
            state.builder.ins().brif(lhs, rhs_bb, &[], merge_bb, &[BlockArg::Value(f)]);
        }
        BinOp::Or => {
            let t = state.builder.ins().iconst(types::I8, 1);
            state.builder.ins().brif(lhs, merge_bb, &[BlockArg::Value(t)], rhs_bb, &[]);
        }
        _ => unreachable!(),
    }

    state.builder.switch_to_block(rhs_bb);
    state.builder.seal_block(rhs_bb);
    let rhs = translate_expr(state, right, types::I8)?;
    state.builder.ins().jump(merge_bb, &[BlockArg::Value(rhs)]);

    state.builder.switch_to_block(merge_bb);
    state.builder.seal_block(merge_bb);
    Ok(state.builder.block_params(merge_bb)[0])
}

fn translate_icmp(
    state: &mut FuncTranslator,
    left: &Spanned<Expression>,
    op: BinOp,
    right: &Spanned<Expression>,
) -> Result<Value, CodegenError> {
    let operand_ty = infer_expr_type(left, state)?;
    let lhs = translate_expr(state, left, operand_ty)?;
    let rhs = translate_expr(state, right, operand_ty)?;
    let cc = match op {
        BinOp::Eq => IntCC::Equal,
        BinOp::NotEq => IntCC::NotEqual,
        BinOp::Less => IntCC::SignedLessThan,
        BinOp::LessEq => IntCC::SignedLessThanOrEqual,
        BinOp::Greater => IntCC::SignedGreaterThan,
        BinOp::GreaterEq => IntCC::SignedGreaterThanOrEqual,
        _ => unreachable!(),
    };
    Ok(state.builder.ins().icmp(cc, lhs, rhs))
}

fn translate_alu(
    state: &mut FuncTranslator,
    left: &Spanned<Expression>,
    op: BinOp,
    right: &Spanned<Expression>,
    target_ty: Type,
) -> Result<Value, CodegenError> {
    let lhs = translate_expr(state, left, target_ty)?;
    let rhs = translate_expr(state, right, target_ty)?;
    let res = match op {
        BinOp::Add => state.builder.ins().iadd(lhs, rhs),
        BinOp::Sub => state.builder.ins().isub(lhs, rhs),
        BinOp::Mul => state.builder.ins().imul(lhs, rhs),
        BinOp::Div => state.builder.ins().sdiv(lhs, rhs),
        BinOp::Mod => state.builder.ins().srem(lhs, rhs),
        BinOp::BitAnd => state.builder.ins().band(lhs, rhs),
        BinOp::BitOr => state.builder.ins().bor(lhs, rhs),
        BinOp::BitXor => state.builder.ins().bxor(lhs, rhs),
        BinOp::Shl => state.builder.ins().ishl(lhs, rhs),
        BinOp::Shr => state.builder.ins().sshr(lhs, rhs),
        _ => unreachable!(),
    };
    Ok(res)
}
