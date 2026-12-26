mod ast;
mod codegen;

use ast::ast::*;
use codegen::compile_to_obj;

fn main() {
    println!("Hesar Compiler Bootstrap starting...");

    let program = Program {
        functions: vec![Spanned {
            node: Function {
                name: "main".to_string(),
                params: vec![],
                return_type: Some(Spanned {
                    node: "i32".to_string(),
                    span: Span { line: 1, col: 20 },
                }),
                body: BlockStatement {
                    statements: vec![
                        // let x := 40;
                        Spanned {
                            node: Statement::Let {
                                name: "x".to_string(),
                                is_mut: false,
                                ty: None,
                                value: Spanned {
                                    node: Expression::Integer(40),
                                    span: Span { line: 2, col: 14 },
                                },
                            },
                            span: Span { line: 2, col: 5 },
                        },
                        // let y := 2;
                        Spanned {
                            node: Statement::Let {
                                name: "y".to_string(),
                                is_mut: false,
                                ty: None,
                                value: Spanned {
                                    node: Expression::Integer(15),
                                    span: Span { line: 3, col: 14 },
                                },
                            },
                            span: Span { line: 3, col: 5 },
                        },
                        // return x + y;
                        Spanned {
                            node: Statement::Return {
                                value: Some(Spanned {
                                    node: Expression::Infix {
                                        left: Box::new(Spanned {
                                            node: Expression::Identifier("x".to_string()),
                                            span: Span { line: 4, col: 12 },
                                        }),
                                        op: BinOp::Add,
                                        right: Box::new(Spanned {
                                            node: Expression::Identifier("y".to_string()),
                                            span: Span { line: 4, col: 16 },
                                        }),
                                    },
                                    span: Span { line: 4, col: 12 },
                                }),
                            },
                            span: Span { line: 4, col: 5 },
                        },
                    ],
                },
            },
            span: Span { line: 1, col: 1 },
        }],
    };

    let obj = compile_to_obj(&program).expect("codegen failed");
    codegen::linker::write_and_link(&obj, "out.o", "out").expect("link failed");
    println!("Built ./out successfully!");
}

