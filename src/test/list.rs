use crate::{
    backend::codegen::CodeGeneration,
    constan::core::ENTRYPOINT,
    frontend::{lexel::Lexer, parse::Parse},
};
use inkwell::execution_engine::JitFunction;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

type JitMainFunc = unsafe extern "C" fn() -> i64;

#[test]
fn parse_list_statement() {
    let arr_content: [&str; 2] = [
        "list example_list = [2 ,true, 'asas']",
        "list example_list = [2 ,true]",
    ];

    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    let mut lexer = Lexer::new(arr_content[0].to_string(), Rc::clone(&current_line));
    let token = lexer.generate_lexer(true);
    println!("token : {:?}\n", token);

    let mut parse_var1 = Parse::new(token, Rc::clone(&current_line));
    println!("parse example list : {:?}", parse_var1.parse_statement());
}

#[test]
fn interpreter_list() {
    let arr_content: [&str; 2] = [
        // samain aja karena akan di panggil sbg contoh
        "list example_list = [2 ,true, 'asas']",
        "list example_list = [2 ,true]",
    ];

    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    let mut lexer = Lexer::new(arr_content[0].to_string(), Rc::clone(&current_line));
    let token = lexer.generate_lexer(true);
    println!("token : {:?}\n", token);

    let mut parse_var1 = Parse::new(token, Rc::clone(&current_line));
    println!("parse example list : {:?}", parse_var1.parse_statement());

    let context = inkwell::context::Context::create();
    let main_module = Rc::new(RefCell::new(context.create_module("arr_module")));
    let mut compiler = CodeGeneration::new(&context, Rc::clone(&main_module), None,None);

    //Modifikasi fungsi agar mengembalikan Pointer (*mut i64) tempat list berada
    let ptr_type = context.ptr_type(inkwell::AddressSpace::default());
    let fn_type = ptr_type.fn_type(&[], false);

    let main_func = {
        compiler
            .module
            .borrow_mut()
            .add_function(ENTRYPOINT, fn_type, None)
    };

    compiler.compile_statement(&parse_var1.parse_statement(), Some(main_func));

    //Ambil pointer pointer list dari symbol table dan jadikan Return Value fungsi
    let hasil_info = compiler
        .global_symbols
        .get("example_list")
        .expect("Symbol 'test' tidak ditemukan");

    // manula execsi interpreter
    let execution_engine = {
        compiler
            .module
            .borrow_mut()
            .create_jit_execution_engine(inkwell::OptimizationLevel::None)
            .expect("Gagal membuat JIT Execution Engine")
    };

    unsafe {
        let jit_function: JitFunction<JitMainFunc> = execution_engine
            .get_function("main_arr")
            .expect("Fungsi main_arr tidak ditemukan");

        // Eksekusi fungsi LLVM IR
        let list_res_addr = jit_function.call();
        let list_res_ptr = list_res_addr as *const i64;

        // Ambil nilai dari pointer memori dan lakukan Assertion
        // Karena ukuran list adalah 2, kita bisa membaca indeks 0 dan 1
        let val_0 = *list_res_ptr.offset(0);
        let val_1 = *list_res_ptr.offset(1);

        assert_eq!(val_0, 2, "Elemen indeks 0 salah!");
        assert_eq!(val_1, 4, "Elemen indeks 1 salah!");

        println!(
            "Test JIT list Berhasil! Indeks 0: {}, Indeks 1: {}",
            val_0, val_1
        );
    }
}
