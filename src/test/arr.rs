use std::cell::{Cell, RefCell};
use std::rc::Rc;

use inkwell::execution_engine::{ JitFunction};
use inkwell::values::BasicValue;

use crate::backend::codegen::CodeGeneration;
use crate::constan::core::ENTRYPOINT;
use crate::exec::interpreter;
use crate::file::DrFile;
use crate::frontend::lexel::Lexer;
use crate::frontend::parse::Parse;
use crate::lang_type::statement::Statement;
use crate::lang_type::symbols::SymbolsInfo;
use crate::lang_type::token::{IdentifierType, KeywordType, NumberType, PrimitifType, TokenType};

// paksa mengikuti aturan bahasa c
type JitMainFunc = unsafe extern "C" fn() -> i64;

#[test]
fn execution_arr() {
    let parse_statement = vec![Statement::ArrDecl {
        arr_type: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
        arr_name: TokenType::Identifier(IdentifierType {
            name: "test".to_string(),
            line: 0,
        }),
        values: vec![
            TokenType::Number(NumberType::Int(2)),
            TokenType::Number(NumberType::Int(4)),
        ],
        arr_size: TokenType::Number(NumberType::Int(2)),
        values_type: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
    }];

    inkwell::targets::Target::initialize_native(&inkwell::targets::InitializationConfig::default())
        .expect("Gagal inisialisasi native target");

    let context = inkwell::context::Context::create();

    let main_module = Rc::new(RefCell::new(context.create_module("arr_module")));
    let mut compiler = CodeGeneration::new(&context, Rc::clone(&main_module), None, None);

    //Modifikasi fungsi agar mengembalikan Pointer (*mut i64) tempat array berada
    let i64_type = context.i64_type();
    let ptr_type = context.ptr_type(inkwell::AddressSpace::default());
    let fn_type = ptr_type.fn_type(&[], false);

    let main_func = {
        compiler
            .module
            .borrow_mut()
            .add_function(ENTRYPOINT, fn_type, None)
    };

    let basic_block = context.append_basic_block(main_func, "entry");
    compiler.builder.position_at_end(basic_block);

    for stmt in &parse_statement {
        compiler.compile_statement(stmt, Some(main_func));
    }

    //Ambil pointer pointer array dari symbol table dan jadikan Return Value fungsi
    let hasil_info = compiler
        .global_symbols
        .get("test")
        .expect("Symbol 'test' tidak ditemukan");

    // Asumsi compiler.global_symbols menyimpan PointerValue dari instruksi `alloca`
    let array_ptr = match hasil_info {
        SymbolsInfo::Array {
            pointer,
            tipe_elemen,
            len,
        } => pointer.as_basic_value_enum(),
        _ => {
            todo!("bukan tipe arr")
        }
    };
    compiler.builder.build_return(Some(&array_ptr)).unwrap();

    compiler.module.borrow().print_to_stderr();

    let execution_engine = {
        compiler
            .module
            .borrow_mut()
            .create_jit_execution_engine(inkwell::OptimizationLevel::None)
            .expect("Gagal membuat JIT Execution Engine")
    };

    //Definisikan signature fungsi: tidak menerima argumen, mengembalikan pointer mentah (*mut i64)

    unsafe {
        let jit_function: JitFunction<JitMainFunc> = execution_engine
            .get_function("main_arr")
            .expect("Fungsi main_arr tidak ditemukan");

        // Eksekusi fungsi LLVM IR
        let array_res_addr = jit_function.call();
        let array_res_ptr = array_res_addr as *const i64;

        // Ambil nilai dari pointer memori dan lakukan Assertion
        // Karena ukuran array adalah 2, kita bisa membaca indeks 0 dan 1
        let val_0 = *array_res_ptr.offset(0);
        let val_1 = *array_res_ptr.offset(1);

        assert_eq!(val_0, 2, "Elemen indeks 0 salah!");
        assert_eq!(val_1, 4, "Elemen indeks 1 salah!");

        println!(
            "Test JIT Array Berhasil! Indeks 0: {}, Indeks 1: {}",
            val_0, val_1
        );
    }
}

#[test]
fn parse_arr_statement() {
    let arr_content: [&str; 2] = ["arr test =[int,2][1,2]", "arr test =[int,2][1,2]"];

    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    let mut lexer = Lexer::new(arr_content[0].to_string(), Rc::clone(&current_line));
    let token = lexer.generate_lexer(true);
    println!("token : {:?}\n", token);

    let mut parse_var1 = Parse::new(token, Rc::clone(&current_line));
    println!("parse example array : {:?}", parse_var1.parse_statement());
}

#[test]
fn execution_arr_from_file() {
    let content = "src/example/arr.dr".to_string();
    let file = DrFile::new(content);
    let mut iter = file.contents.iter().peekable();

    let context = inkwell::context::Context::create();
    let main_module = Rc::new(RefCell::new(
        context.create_module("test_nested_function_with_statements"),
    ));
    let mut code_gen = CodeGeneration::new(&context, Rc::clone(&main_module), None,None);

    let ptr_type = context.ptr_type(inkwell::AddressSpace::default());
    let fn_type = ptr_type.fn_type(&[], false);

    let main_func = {
        code_gen
            .module
            .borrow_mut()
            .add_function(ENTRYPOINT, fn_type, None)
    };

    let basic_block = context.append_basic_block(main_func, "entry");
    code_gen.builder.position_at_end(basic_block);

    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    // Registrasi Builtin Functions ke Module (Berlaku untuk JIT & AOT)
    // register_builtin_std_methods(&code_generation.module, &context);

    while let Some(content) = iter.next() {
        // Lexer
        let mut lexer = Lexer::new(content.into(), Rc::clone(&current_line));
        let token = lexer.generate_lexer(true);

        if token.is_empty() {
            current_line.set(current_line.get() + 1);
            // let _trash_token = iter.next();
            continue;
        }
        //parse
        let mut parse_var = Parse::new(token, Rc::clone(&current_line));

        // statement
        code_gen.compile_statement(&parse_var.parse_statement(), Some(main_func));

        current_line.set(current_line.get() + 1);
    }

    code_gen.module.borrow().print_to_stderr();

    let mut interpreter =
        interpreter::Interpreter::new(Rc::clone(&code_gen.module), &context, None, None, None);
    interpreter.run_jit_void();
}
