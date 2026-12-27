use cranelift_codegen::ir::{InstBuilder, types};

use super::expr::translate_expr;
use super::state::FuncTranslator;
use super::stmt::translate_block;
use crate::ast::ast::{BlockStatement, Expression, Span, Spanned, Statement};
use crate::codegen::error::CodegenError;

pub(super) fn translate_if(
    state: &mut FuncTranslator,
    cond: &Spanned<Expression>,
    consequence: &BlockStatement,
    alternative: &Option<BlockStatement>,
) -> Result<bool, CodegenError> {
    let cond_val = translate_expr(state, cond, types::I8)?;
    let then_bb = state.builder.create_block();
    let merge_bb = state.builder.create_block();
    let else_bb = if alternative.is_some() { state.builder.create_block() } else { merge_bb };

    state.builder.ins().brif(cond_val, then_bb, &[], else_bb, &[]);

    state.builder.switch_to_block(then_bb);
    state.builder.seal_block(then_bb);
    let then_term = translate_block(state, consequence)?;
    if !then_term {
        state.builder.ins().jump(merge_bb, &[]);
    }

    let else_term = if let Some(alt) = alternative {
        state.builder.switch_to_block(else_bb);
        state.builder.seal_block(else_bb);
        let term = translate_block(state, alt)?;
        if !term {
            state.builder.ins().jump(merge_bb, &[]);
        }
        term
    } else {
        false
    };

    state.builder.seal_block(merge_bb);
    if then_term && else_term {
        return Ok(true);
    }
    state.builder.switch_to_block(merge_bb);
    Ok(false)
}

pub(super) fn translate_while(
    state: &mut FuncTranslator,
    cond: &Spanned<Expression>,
    body: &BlockStatement,
) -> Result<bool, CodegenError> {
    let header_bb = state.builder.create_block();
    let body_bb = state.builder.create_block();
    let exit_bb = state.builder.create_block();

    state.builder.ins().jump(header_bb, &[]);
    state.builder.switch_to_block(header_bb);

    let cond_val = translate_expr(state, cond, types::I8)?;
    state.builder.ins().brif(cond_val, body_bb, &[], exit_bb, &[]);

    state.push_loop(header_bb, exit_bb);
    state.builder.switch_to_block(body_bb);
    state.builder.seal_block(body_bb);
    let body_term = translate_block(state, body)?;
    if !body_term {
        state.builder.ins().jump(header_bb, &[]);
    }
    state.pop_loop();

    state.builder.seal_block(header_bb);
    state.builder.seal_block(exit_bb);
    state.builder.switch_to_block(exit_bb);
    Ok(false)
}

pub(super) fn translate_break(state: &mut FuncTranslator, span: Span) -> Result<bool, CodegenError> {
    let target = state.current_loop(span)?;
    flush_defers_down_to(state, target.scope_depth)?;
    state.builder.ins().jump(target.exit_bb, &[]);
    Ok(true)
}

pub(super) fn translate_continue(state: &mut FuncTranslator, span: Span) -> Result<bool, CodegenError> {
    let target = state.current_loop(span)?;
    flush_defers_down_to(state, target.scope_depth)?;
    state.builder.ins().jump(target.header_bb, &[]);
    Ok(true)
}

pub(super) fn translate_defer(
    state: &mut FuncTranslator,
    blk: &BlockStatement,
    _span: Span,
) -> Result<bool, CodegenError> {
    validate_defer_block(blk)?;
    state.push_defer(blk.clone());
    Ok(false)
}

fn validate_defer_block(blk: &BlockStatement) -> Result<(), CodegenError> {
    for stmt in &blk.statements {
        match &stmt.node {
            Statement::Return { .. } | Statement::Break | Statement::Continue => {
                return Err(CodegenError {
                    msg: "return/break/continue forbidden inside defer".to_string(),
                    span: stmt.span,
                });
            }
            Statement::If { consequence, alternative, .. } => {
                validate_defer_block(consequence)?;
                if let Some(alt) = alternative { validate_defer_block(alt)?; }
            }
            Statement::While { body, .. } | Statement::Defer(body) => validate_defer_block(body)?,
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn flush_top_scope_defers(state: &mut FuncTranslator) -> Result<(), CodegenError> {
    let depth = state.scopes.len().saturating_sub(1);
    flush_defers_down_to(state, depth)
}

pub(super) fn flush_all_defers(state: &mut FuncTranslator) -> Result<(), CodegenError> {
    flush_defers_down_to(state, 0)
}

fn flush_defers_down_to(state: &mut FuncTranslator, min_depth: usize) -> Result<(), CodegenError> {
    for idx in (min_depth..state.scopes.len()).rev() {
        let defers = std::mem::take(&mut state.scopes[idx].defers);
        for blk in defers.into_iter().rev() {
            let _ = translate_block(state, &blk)?;
        }
    }
    Ok(())
}
