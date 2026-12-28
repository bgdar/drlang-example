// terkair codegen , interpreter , compiler  , di sini aja

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use crate::{
    backend::{codegen::CodeGeneration, std_module::StandarModuleManagement},
    constan::core::ENTRYPOINT,
    exec::interpreter,
    frontend::{lexel::Lexer, parse::Parse, semantic::SemanticAnalyzer},
    lang_type::statement::Statement,
};

#[test]
fn interpreter() {
    // get file data  ✔
    // let file_drlang = get_file_drlang();
    // let file = DrFile::new(file_drlang); // untuk sementara
    // println!("content :  {:?} ", file.contents);

    // lexer ke token ✔
    let example_dr: [&str; 6] = [
        "int x = 10",
        "float y = 20.0 + 5 - 8",
        "fn pow(int x , int y) -> int :\n    int result = x * y \n    return result",
        "drout.log(x)",
        "fn pow(int x , int y) :\n    int result = x * y \n    if( 2 <=2 ):\n        x =2\n    y=4", // dapatkan deindent saat kembali ke spasi 4
        "float bsb = 300.0",
    ];
    let mut iter = example_dr.iter().peekable();
    let mut sematic = SemanticAnalyzer::new();
    // line yang menandakan  setiap baris  | Cell cocok untuk data yang di simapn di stack

    let context = inkwell::context::Context::create();

    let main_module = Rc::new(RefCell::new(context.create_module("main")));

    // code_generation declar di sini karena ada variabel ( global_symbols) yangdi gunakan untuk menyimpan pointer
    let mut code_generation = CodeGeneration::new(&context, Rc::clone(&main_module), None, None);

    let mut std_handle = StandarModuleManagement::new(Rc::clone(&main_module), &context);

    let entry_fn_type = context.void_type().fn_type(&[], false);
    let main_fn = code_generation
        .module
        .borrow_mut()
        .add_function(ENTRYPOINT, entry_fn_type, None);
    let basis_block = context.append_basic_block(main_fn, "entry");
    code_generation.builder.position_at_end(basis_block);

    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    while let Some(content) = iter.next() {
        let mut lexer = Lexer::new(content.to_string(), Rc::clone(&current_line)); // mumpung rust tidak memberatkan struct redeclar wkwkw , lagipun jika di pisah
        // pasti perlu reset , jaid enapa gak kirim  gini aja

        println!("file content {:?}", content);

        let last_element_empty = iter.peek().is_none();

        let token = lexer.generate_lexer(last_element_empty);

        if token.is_empty() {
            // pengecekan comentar mengembalikan array kosong
            let _trash_token = iter.next();
            continue;
        }

        println!("\n token : {:?}", token);
        let mut parse = Parse::new(token, Rc::clone(&current_line)); // parse sudah bagus ke sini
        let statement = parse.parse_statement();
        println!("parse : {:?}\n", statement);

        // Jika menemukan deklarasi modul, langsung daftarkan agar masuk stack antrean compile
        if let Statement::ModuleDeclaration { standar_module, .. } = &statement {
            if let Some(std) = standar_module {
                std_handle.set_declar(std);
            }
        }

        // semantic abalisis
        match sematic.cek_statemen(&statement) {
            Ok(_) => {}
            Err(e) => {
                println!("{e}");
            }
        };
        code_generation.compile_statement(&statement, Some(main_fn));

        // karena array content  gak menyimpan newline ||  block sudah di tingani dgn '\n'
        current_line.update(|l| l + 1);
    }
    code_generation.builder.position_at_end(basis_block);
    // karena fn entry point untuk sekarang tidak ada return
    code_generation.builder.build_return(None).unwrap(); // Menghasilkan `ret void` di LLVM IR

    code_generation.module.borrow().print_to_stderr();

    let mut interpreter = interpreter::Interpreter::new(
        code_generation.module,
        &context,
        None,
        None,
        Some(std_handle),
    );
    // //excecxui
    let status = interpreter.run_jit_with_return();
    println!("status {}", status);
}
