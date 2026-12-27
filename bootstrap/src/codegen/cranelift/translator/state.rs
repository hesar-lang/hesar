use std::collections::HashMap;

use cranelift_codegen::ir::{Block, Signature, Type};
use cranelift_frontend::{FunctionBuilder, Variable};
use cranelift_module::FuncId;
use cranelift_object::ObjectModule;

use crate::ast::ast::{BlockStatement, Span};
use crate::codegen::error::CodegenError;

#[derive(Clone, Copy)]
pub(super) struct VarInfo {
    pub var: Variable,
    pub ty: Type,
    pub is_mut: bool,
}

pub(super) struct Scope {
    pub vars: HashMap<String, VarInfo>,
    pub defers: Vec<BlockStatement>,
}

#[derive(Clone, Copy)]
pub(super) struct LoopTarget {
    pub header_bb: Block,
    pub exit_bb: Block,
    pub scope_depth: usize,
}

pub(super) struct FuncTranslator<'a> {
    pub builder: FunctionBuilder<'a>,
    pub module: &'a mut ObjectModule,
    pub funcs: &'a HashMap<String, (FuncId, Signature)>,
    pub expected_ret: Option<Type>,
    pub scopes: Vec<Scope>,
    pub loops: Vec<LoopTarget>,
}

impl<'a> FuncTranslator<'a> {
    pub fn push_scope(&mut self) {
        self.scopes.push(Scope { vars: HashMap::new(), defers: Vec::new() });
    }

    pub fn pop_scope(&mut self) -> Option<Scope> {
        self.scopes.pop()
    }

    pub fn define_var(&mut self, name: String, var: Variable, ty: Type, is_mut: bool) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.vars.insert(name, VarInfo { var, ty, is_mut });
        }
    }

    pub fn lookup_var(&self, name: &str) -> Option<VarInfo> {
        self.scopes.iter().rev().find_map(|s| s.vars.get(name).copied())
    }

    pub fn push_defer(&mut self, blk: BlockStatement) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.defers.push(blk);
        }
    }

    pub fn push_loop(&mut self, header_bb: Block, exit_bb: Block) {
        self.loops.push(LoopTarget { header_bb, exit_bb, scope_depth: self.scopes.len() });
    }

    pub fn pop_loop(&mut self) {
        self.loops.pop();
    }

    pub fn current_loop(&self, span: Span) -> Result<LoopTarget, CodegenError> {
        self.loops.last().copied().ok_or_else(|| CodegenError {
            msg: "break/continue used outside of a loop".to_string(),
            span,
        })
    }
}
