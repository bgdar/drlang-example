use std::cell::RefCell;
use std::rc::Rc;

use crate::backend::codegen::CodeGeneration;
use crate::constan::core::ENTRYPOINT;
use crate::exec::interpreter;
use crate::lang_type::expr::Expr;
use crate::lang_type::statement::Statement;
use crate::lang_type::token::{
    AritmatikOpType, IdentifierType, KeywordType, NumberType, PrimitifType, TokenType,
    VisibilityType,
};

#[test]
fn test_standard_function_with_statements() {
    let context = inkwell::context::Context::create();
    let main_module = Rc::new(RefCell::new(context.create_module("main")));

    let mut code_gen = CodeGeneration::new(&context, Rc::clone(&main_module), None,None);

    let main_type = context.i64_type().fn_type(&[], false);
    let main_func = {
        code_gen.module.borrow_mut().add_function(
            ENTRYPOINT,
            main_type,
            Some(inkwell::module::Linkage::External),
        )
    };
    let entry = context.append_basic_block(main_func, "entry");
    code_gen.builder.position_at_end(entry);

    // Simulasikan fungsi: fn hitung() -> Int { int hasil = 10 + (5 * 2); return hasil; }
    let ast_function = Statement::FuncDecl {
        func_name: TokenType::Identifier(IdentifierType {
            name: "hitung".to_string(),
            line: 2,
        }),
        type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
        args: vec![],
        visibility: VisibilityType::Private,
        body: Box::new(vec![
            Statement::VarDecl {
                type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
                var_name: TokenType::Identifier(IdentifierType {
                    name: "hasil".to_string(),
                    line: 3,
                }),

                value: Expr::BinaryExpr(
                    Box::new(Expr::Number(NumberType::Int(10))),
                    TokenType::OperatorAritmatika(AritmatikOpType::Plus),
                    Box::new(Expr::BinaryExpr(
                        Box::new(Expr::Number(NumberType::Int(5))),
                        TokenType::OperatorAritmatika(AritmatikOpType::Star),
                        Box::new(Expr::Number(NumberType::Int(2))),
                    )),
                ),
                visibility: VisibilityType::Private,
            },
            // Tambahkan statement Return agar fungsi LLVM memiliki terminator valid
            Statement::ReturnStmt {
                value: Expr::Variabel("hasil".to_string()),
            },
        ]),
    };
    // Jalankan kompilasi statement fungsi dalam konteks 'main_func'
    code_gen.compile_statement(&ast_function, Some(main_func));

    // Tutup 'main_func' dengan instruksi return agar valid saat dijalankan JIT
    let zero = context.i64_type().const_int(0, false);
    code_gen.builder.build_return(Some(&zero)).unwrap();

    // Pastikan fungsi terdaftar dengan Name Mangling: ENTRYPOINT + "_" + "hitung"
    let expected_func_name = format!("{}_{}", ENTRYPOINT, "hitung");
    let llvm_func = { code_gen.module.borrow().get_function(&expected_func_name) };

    assert!(
        llvm_func.is_some(),
        "Fungsi standar '{}' harus sukses terdaftar di LLVM Module",
        expected_func_name
    );

    assert!(
        code_gen.local_symbols.is_empty(),
        "Scope lokal harus dikosongkan total setelah FuncDecl selesai"
    );

    code_gen.module.borrow().print_to_stderr();
    let mut interpreter =
        interpreter::Interpreter::new(Rc::clone(&code_gen.module), &context, None, None, None);
    interpreter.run_jit_void();
}

#[test]
/// test pemanggilan function CallExpr
fn test_call_expression_inside_main() {
    let context = inkwell::context::Context::create();
    let main_module = Rc::new(RefCell::new(context.create_module("main")));

    let mut code_gen = CodeGeneration::new(&context, Rc::clone(&main_module), None,None);

    //Inisialisasi Fungsi Main (ENTRYPOINT)
    let main_type = context.i64_type().fn_type(&[], false);
    let main_func = {
        code_gen.module.borrow_mut().add_function(
            ENTRYPOINT,
            main_type,
            Some(inkwell::module::Linkage::External),
        )
    };
    let entry = context.append_basic_block(main_func, "entry");
    code_gen.builder.position_at_end(entry);

    //   AST untuk fungsi 'hitung': fn hitung() -> Int { return 42; }
    let ast_func_hitung = Statement::FuncDecl {
        func_name: TokenType::Identifier(IdentifierType {
            name: "hitung".to_string(),
            line: 1,
        }),

        visibility: VisibilityType::Private,
        type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
        args: vec![],
        body: Box::new(vec![Statement::ReturnStmt {
            value: Expr::Number(NumberType::Int(42)),
        }]),
    };

    // Kompilasi deklarasi fungsi 'hitung' (tersimpan sebagai fungsi nested di bawah main)
    code_gen.compile_statement(&ast_func_hitung, Some(main_func));

    // Definisi AST untuk pemanggilan fungsi: hitung()
    let ast_call_hitung = Statement::CallExpr {
        func_name: TokenType::Identifier(IdentifierType {
            name: "hitung".to_string(),
            line: 2,
        }),
        args: vec![],
    };

    // Kompilasi pemanggilan fungsi 'hitung()' di dalam 'main_func'
    code_gen.compile_statement(&ast_call_hitung, Some(main_func));

    // Tutup 'main_func' dengan instruksi return 0
    let zero = context.i64_type().const_int(0, false);
    code_gen.builder.build_return(Some(&zero)).unwrap();

    //  Validasi LLVM Module
    let expected_func_name = format!("{}_{}", ENTRYPOINT, "hitung");
    assert!(
        code_gen
            .module
            .borrow()
            .get_function(&expected_func_name)
            .is_some(),
        "Fungsi '{}' harus terdaftar di modul",
        expected_func_name
    );

    code_gen.module.borrow().print_to_stderr();
    let mut interpreter =
        interpreter::Interpreter::new(Rc::clone(&code_gen.module), &context, None, None, None);
    interpreter.run_jit_void();
}

#[test]
fn test_nested_function_with_statements() {
    let context = inkwell::context::Context::create();

    let main_module = Rc::new(RefCell::new(
        context.create_module("test_nested_function_with_statements"),
    ));
    let mut code_gen = CodeGeneration::new(&context, Rc::clone(&main_module), None, None);
    let main_type = context.i64_type().fn_type(&[], false);
    let main_func = {
        code_gen.module.borrow_mut().add_function(
            ENTRYPOINT,
            main_type,
            Some(inkwell::module::Linkage::External),
        )
    };
    let entry = context.append_basic_block(main_func, "entry");
    code_gen.builder.position_at_end(entry);

    // simulasikan ast fungsi bersarang (nested function)
    // fn luar() { fn dalam() { let hasil = 10 + (5 * 2); } }
    let ast_nested_function = Statement::FuncDecl {
        //  Nama fungsi luar menggunakan Identifier
        func_name: TokenType::Identifier(IdentifierType {
            name: "luar".to_string(),
            line: 1,
        }),

        visibility: VisibilityType::Private,
        type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
        args: vec![],
        body: Box::new(vec![
            // Fungsi 'dalam' disisipkan di dalam tubuh fungsi 'luar'
            Statement::FuncDecl {
                // Nama fungsi dalam menggunakan Identifier
                func_name: TokenType::Identifier(IdentifierType {
                    name: "dalam".to_string(),
                    line: 2,
                }),
                type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
                args: vec![],

                visibility: VisibilityType::Private,
                body: Box::new(vec![Statement::VarDecl {
                    type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
                    var_name: TokenType::Identifier(IdentifierType {
                        name: "hasil".to_string(),
                        line: 3,
                    }),

                    visibility: VisibilityType::Private,
                    // Ekspresi matematika disesuaikan ke NumberType dan AritmatikOpType
                    value: Expr::BinaryExpr(
                        Box::new(Expr::Number(NumberType::Int(10))),
                        TokenType::OperatorAritmatika(AritmatikOpType::Plus),
                        Box::new(Expr::BinaryExpr(
                            Box::new(Expr::Number(NumberType::Int(5))),
                            TokenType::OperatorAritmatika(AritmatikOpType::Star),
                            Box::new(Expr::Number(NumberType::Int(2))),
                        )),
                    ),
                }]),
            },
        ]),
    };

    code_gen.compile_statement(&ast_nested_function, Some(main_func));

    let fungsi_luar = {
        code_gen
            .module
            .borrow()
            .get_function(format!("{}_{}", ENTRYPOINT, "luar").as_str())
    };

    assert!(
        fungsi_luar.is_some(),
        "Fungsi tingkat teratas 'main_luar' gagal dibuat!"
    );

    let fungsi_dalam = {
        code_gen
            .module
            .borrow()
            .get_function(format!("{}_{}", ENTRYPOINT, "luar_dalam").as_str())
    };
    assert!(
        fungsi_dalam.is_some(),
        "Fungsi bersarang gagal menerapkan Name Mangling berlapis 'main_luar_dalam'!"
    );
    // Memastikan stack aman dan tidak ada kebocoran memori variabel lokal setelah keluar scope
    assert!(
        code_gen.local_symbols.is_empty(),
        "Setelah selesai kompilasi, stack scope harus bersih kembali ke 0"
    );

    code_gen.module.borrow().print_to_stderr();

    let mut interpreter =
        interpreter::Interpreter::new(Rc::clone(&code_gen.module), &context, None, None, None);
    interpreter.run_jit_void();
}
