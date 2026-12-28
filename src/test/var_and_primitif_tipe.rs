use std::cell::RefCell;
use std::rc::Rc;

use crate::backend::codegen::CodeGeneration;
use crate::constan::core::ENTRYPOINT;
use crate::exec::interpreter::Interpreter;
use crate::lang_type::expr::Expr;
use crate::lang_type::statement::Statement;
use crate::lang_type::symbols::SymbolsInfo;
use crate::lang_type::token::{
    AritmatikOpType, IdentifierType, KeywordType, NumberType, PrimitifType, TokenType,
    VisibilityType,
};

// paksa mengikuti aturan bahasa c , untuk sementara aja , jika belum memnggil backend
// type JitMainFunc = unsafe extern "C" fn() -> i64;

#[test]
fn execusi_code_gen_global_variabel() {
    // Simulasi representasi kode: int hasil = 100 + 4 * 2
    let parsed_statements = vec![Statement::VarDecl {
        type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
         var_name: TokenType::Identifier(IdentifierType {
            name: "hasil".to_string(),
            line: 1,
        }),
        visibility: VisibilityType::Private,
        //value berupa Expr dengan BinaryExpr yang menampung TokenType untuk operatornya
        value: Expr::BinaryExpr(
            Box::new(Expr::Number(NumberType::Int(100))),
            TokenType::OperatorAritmatika(AritmatikOpType::Plus),
            Box::new(Expr::BinaryExpr(
                Box::new(Expr::Number(NumberType::Int(4))),
                TokenType::OperatorAritmatika(AritmatikOpType::Star), // Operator perkalian (*)
                Box::new(Expr::Number(NumberType::Int(2))),
            )),
        ),
    }];
    let context = inkwell::context::Context::create();
    let main_module = Rc::new(RefCell::new(context.create_module("main")));
    let mut code_gen = CodeGeneration::new(&context, Rc::clone(&main_module), None, None);

    // Pembuatan fungsi wrapper utama agar JIT bisa dieksekusi di Rust: `fn main_jit() -> i64`
    let i64_type = context.i64_type();
    let fn_type = i64_type.fn_type(&[], false);
    let main_func = {
        code_gen
            .module
            .borrow()
            .add_function(ENTRYPOINT, fn_type, None)
    };

    let basic_block = context.append_basic_block(main_func, "entry");
    code_gen.builder.position_at_end(basic_block);

    for stmt in &parsed_statements {
        code_gen.compile_statement(stmt, Some(main_func));
    }

    let hasil_info = code_gen
        .global_symbols
        .get("hasil")
        .expect("Variabel tidak ditemukan");

    if let SymbolsInfo::Variabel(data) = hasil_info {
        let load_val = code_gen
            .builder
            .build_load(i64_type, data.pointer, "return_val")
            .unwrap();
        code_gen.builder.build_return(Some(&load_val)).unwrap();

        code_gen.module.borrow().print_to_stderr();

        // comab interpreter
        let mut interpreter =
            Interpreter::new(Rc::clone(&code_gen.module), &context, None, None, None);

        // let execution_engine = compiler
        //     .module
        //     .create_jit_execution_engine(inkwell::OptimizationLevel::None)
        //     .unwrap();
        // unsafe {
        //     let jit_func: execution_engine::JitFunction<JitMainFunc> = execution_engine
        //         .get_function(ENTRYPOINT)
        //         .expect("Fungsi main_jit gagal ditemukan di JIT");
        //
        //     // Eksekusi fungsi dinamis langsung di memori RAM!
        //     let hasil_eksekusi = jit_func.call();
        //     println!("Hasil akhir dari JIT: {}", hasil_eksekusi); // Output: 20
        //     assert_eq!(hasil_eksekusi, 108);
        // }

        // jalakan aja
        // interpreter.runJit(code_gen.module);
        // jalkan dengan hasil
        let hasil = interpreter.run_jit_with_return();

        println!("hasil  : {}", hasil);
    } else {
        panic!("Simbol 'hasil' ditemukan, tetapi bukan sebuah variabel biasa!");
    }
}
