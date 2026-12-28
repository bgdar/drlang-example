use std::cell::RefCell;
use std::rc::Rc;

use crate::backend::codegen::CodeGeneration;
use crate::lang_type::expr::Expr;
use crate::lang_type::statement::Statement;
use crate::lang_type::statement_type::ConditionStmt;
use crate::lang_type::symbols::SymbolsInfo;
use crate::lang_type::token::{
    ComparisonOpType, IdentifierType, KeywordType, NumberType, PrimitifType, TokenType,
    VisibilityType,
};

// paksa mengikuti aturan bahasa c , untuk sementara aja , jika belum memnggil backend
type JitMainFunc = unsafe extern "C" fn() -> i64;

#[test]
fn execusi_code_gen_if_else_statement() {
    let parsed_statements = vec![
        // int hasil = 0
        Statement::VarDecl {
            type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
            var_name: TokenType::Identifier(IdentifierType {
                name: "hasil".to_string(),
                line: 1,
            }),
            value: Expr::Number(NumberType::Int(0)),
            visibility: VisibilityType::Private,
        },
        // if (10 > 5): hasil = 100 else: hasil = 50
        Statement::IfDecl {
            if_condition: ConditionStmt {
                // Kondisi: 10 > 5
                values: Expr::BinaryExpr(
                    Box::new(Expr::Number(NumberType::Int(10))),
                    TokenType::OperatorComparison(ComparisonOpType::GreaterThan),
                    Box::new(Expr::Number(NumberType::Int(5))),
                ),
                // Tubuh IF: hasil = 100
                body: Box::new(vec![Statement::Assignment {
                    var_name: TokenType::Identifier(IdentifierType {
                        name: "hasil".to_string(),
                        line: 2,
                    }),
                    value: Expr::Number(NumberType::Int(100)),
                }]),
            },
            // Tidak ada blok elif (langsung None, tidak perlu dummy lagi)
            elif_condition: None,
            // Tubuh ELSE: hasil = 50
            else_condition: Some(Box::new(vec![Statement::Assignment {
                var_name: TokenType::Identifier(IdentifierType {
                    name: "hasil".to_string(),
                    line: 3,
                }),
                value: Expr::Number(NumberType::Int(50)),
            }])),
        },
    ];

    let context = inkwell::context::Context::create();

    let main_module = Rc::new(RefCell::new(context.create_module("main")));
    let mut code_gen = CodeGeneration::new(&context, Rc::clone(&main_module), None,None);

    let i64_type = context.i64_type();
    let fn_type = i64_type.fn_type(&[], false);
    let main_func = {
        code_gen
            .module
            .borrow_mut()
            .add_function("main_jit", fn_type, None)
    };

    let basic_block = context.append_basic_block(main_func, "entry");
    code_gen.builder.position_at_end(basic_block);

    for stmt in &parsed_statements {
        code_gen.compile_statement(stmt, Some(main_func));
    }

    let hasil_info = code_gen.global_symbols.get("hasil").unwrap();

    if let SymbolsInfo::Variabel(data) = hasil_info {
        // Lakukan instruksi LOAD untuk mengambil isi RAM pointer 'hasil' saat ini
        let load_val = code_gen
            .builder
            .build_load(i64_type, data.pointer, "final_return_val")
            .unwrap();

        // Buat instruksi return resmi LLVM IR
        code_gen.builder.build_return(Some(&load_val)).unwrap();

        {
            code_gen.module.borrow().print_to_stderr();
        }

        // eksekusi jit engine secara dinamis di memori ram
        let execution_engine = code_gen
            .module
            .borrow_mut()
            .create_jit_execution_engine(inkwell::OptimizationLevel::None)
            .unwrap();

        unsafe {
            let jit_func: inkwell::execution_engine::JitFunction<JitMainFunc> = execution_engine
                .get_function("main_jit")
                .expect("Fungsi main_jit gagal ditemukan di JIT Engine");

            // Eksekusi fungsi biner mesin secara langsung!
            let hasil_eksekusi = jit_func.call();
            println!("\nHasil eksekusi JIT If-Else: {}", hasil_eksekusi);

            // Karena 10 > 5 adalah TRUE, nilai 'hasil' harus berubah menjadi 100, bukan 0 atau 50
            assert_eq!(hasil_eksekusi, 100);
        }
    } else {
        panic!("Simbol 'hasil' ditemukan, tetapi strukturnya rusak/bukan variabel biasa!");
    }
}
