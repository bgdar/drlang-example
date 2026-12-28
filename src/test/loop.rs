use std::{cell::RefCell, rc::Rc};

use crate::{
    backend::codegen::CodeGeneration, constan::core::ENTRYPOINT, exec::interpreter::Interpreter, lang_type::{
        expr::Expr,
        statement::Statement,
        token::{
            BooleanType, IdentifierType, KeywordType, NumberType, PrimitifType, ScoopKeywordType,
            TokenType, VisibilityType,
        },
    },
};

#[test]
fn execusi_code_gen_for_statement() {
    let parsed_statements = vec![Statement::ForDecl {
        for_name: TokenType::Keyword(KeywordType::ScoopKeyword(ScoopKeywordType::For)),
        for_exp: Expr::Boolean(BooleanType::True),
        for_body: Box::new(vec![Statement::VarDecl {
            type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
            var_name: TokenType::Identifier(IdentifierType {
                name: "hasil".to_string(),
                line: 1,
            }),
            value: Expr::Number(NumberType::Int(0)),
            visibility: VisibilityType::Private,
        }]),
    }];

    let context = inkwell::context::Context::create();
    let main_module = Rc::new(RefCell::new(context.create_module("jit_for_module")));
    let mut code_gen = CodeGeneration::new(&context, Rc::clone(&main_module), None,None);

    let i64_type = context.i64_type();
    let fn_type = i64_type.fn_type(&[], false);
    let main_func = {
        code_gen
            .module
            .borrow_mut()
            .add_function(ENTRYPOINT, fn_type, None)
    };

    let basic_block = context.append_basic_block(main_func, "entry");
    code_gen.builder.position_at_end(basic_block);

    for stmt in &parsed_statements {
        code_gen.compile_statement(stmt, Some(main_func));
    }
    // let hasil_info = code_gen.global_symbols.get("hasil").unwrap();

    // Tutup 'main_func' dengan instruksi return agar valid saat dijalankan JIT
    let zero = context.i64_type().const_int(0, false);
    code_gen.builder.build_return(Some(&zero)).unwrap();

    code_gen.module.borrow().print_to_stderr();
    let mut interpreter = Interpreter::new(Rc::clone(&code_gen.module), &context, None, None, None);
    interpreter.run_jit_void();
}
