mod translator;
mod types;

use std::collections::HashMap;

use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{FuncId, Linkage, Module};
use cranelift_object::{ObjectBuilder, ObjectModule};

use crate::ast::ast::{Program, Span};
use crate::codegen::error::CodegenError;

pub fn compile(program: &Program) -> Result<Vec<u8>, CodegenError> {
    let mut flag_builder = settings::builder();
    flag_builder.set("use_colocated_libcalls", "false").unwrap();
    flag_builder.set("is_pic", "true").unwrap();

    let isa_builder = cranelift_native::builder().map_err(|e| CodegenError {
        msg: format!("host ISA unavailable: {e}"),
        span: Span { line: 0, col: 0 },
    })?;
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .map_err(|e| CodegenError {
            msg: format!("failed to build TargetIsa: {e}"),
            span: Span { line: 0, col: 0 },
        })?;

    let obj_builder = ObjectBuilder::new(
        isa,
        "hesar_bootstrap",
        cranelift_module::default_libcall_names(),
    )
    .map_err(|e| CodegenError {
        msg: format!("ObjectBuilder failed: {e}"),
        span: Span { line: 0, col: 0 },
    })?;

    let mut module = ObjectModule::new(obj_builder);
    let mut ctx = module.make_context();
    let mut builder_ctx = FunctionBuilderContext::new();
    let target_config = module.target_config();

    // Pass 1: Declare all functions
    let mut declared: HashMap<String, (FuncId, cranelift_codegen::ir::Signature)> = HashMap::new();
    for func in &program.functions {
        let sig = types::build_signature(&func.node, module.make_signature())?;
        let id = module
            .declare_function(&func.node.name, Linkage::Export, &sig)
            .map_err(|e| CodegenError {
                msg: format!("declare '{}' failed: {e}", func.node.name),
                span: func.span,
            })?;
        declared.insert(func.node.name.clone(), (id, sig));
    }

    // Pass 2: Compile function bodies
    for func in &program.functions {
        let (func_id, sig) = &declared[&func.node.name];
        ctx.func.signature = sig.clone();

        translator::translate_function(
            &func.node,
            func.span,
            &mut ctx.func,
            &mut builder_ctx,
            &mut module,
            &declared,
            target_config,
        )?;

        module
            .define_function(*func_id, &mut ctx)
            .map_err(|e| CodegenError {
                msg: format!("define '{}' failed: {e}", func.node.name),
                span: func.span,
            })?;
        module.clear_context(&mut ctx);
    }

    let product = module.finish();
    product.emit().map_err(|e| CodegenError {
        msg: format!("object emit failed: {e}"),
        span: Span { line: 0, col: 0 },
    })
}
