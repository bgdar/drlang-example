use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
};

use inkwell::context::Context;

use crate::{
    backend::{codegen::CodeGeneration, std_module::StandarModuleManagement},
    constan::core::ENTRYPOINT,
    exec::compiler::Compiler,
    file::DrFile,
    frontend::semantic::SemanticAnalyzer,
    lang_type::{builtin_method::BuiltinMethodType, module_metadata_type::RegisteredModule},
    module::ModuleManagements,
    utility::{generate_init_fn, statements_from_texts},
};

#[test]
fn verifikasi_ir_singgle_module() {
    let home = std::env::var("HOME").expect("HOME tidak ditemukan");
    let file_path = PathBuf::from(format!("{}/developer/drlang/drlang-example/var.dr", home));

    let file_raw = DrFile::new(file_path.to_string_lossy().into_owned());

    let context = Context::create();
    let main_module = Rc::new(RefCell::new(context.create_module("main")));

    let mut module_handle = ModuleManagements::new(&context, file_path.clone());

    let mut code_generation = CodeGeneration::new(
        &context,
        Rc::clone(&main_module),
        Some(file_path.clone()),
        Some(Rc::clone(&module_handle.metadata_cache)),
    );
    let mut semantic = SemanticAnalyzer::new();

    let mut std_handle = StandarModuleManagement::new(Rc::clone(&main_module), &context);

    // // funtion utama selalu mengembalikan  0 berhasil atau 1 gagal
    let entry_fn_type = context.i64_type().fn_type(&[], false);
    let main_fn = code_generation
        .module
        .borrow_mut()
        .add_function(ENTRYPOINT, entry_fn_type, None);
    let basis_block = context.append_basic_block(main_fn, "entry");
    code_generation.builder.position_at_end(basis_block);

    let main_ast = statements_from_texts(
        file_raw.contents,
        Some(&mut module_handle),
        Some(&mut std_handle),
        false,
    );

    let root_dir = file_path.parent().unwrap_or(Path::new("."));

    BuiltinMethodType::register_builtin_method(Rc::clone(&main_module), &context);
    std_handle.register_std_method(Rc::clone(&main_module));

    semantic.set_module_handle(&module_handle);

    // generate kode LLVM IR file utam
    for statement in &main_ast {
        if let Err(e) = semantic.cek_statemen(statement) {
            println!("{}", e);
            std::process::exit(1);
        }
    }

    code_generation.builder.position_at_end(basis_block);
    // -------- PENANGANI INIT FN UNTUK MODULE
    let void_init_type = context.void_type().fn_type(&[], false);
    for registered in &module_handle.module_register {
        let mod_name = match registered {
            RegisteredModule::SingleFile(name) => name,
            RegisteredModule::SubFolder { mangled_name, .. } => mangled_name,
        };

        let init_fn_name = generate_init_fn(mod_name);
        // Jika belum ada di main_module (karena .bc-nya baru di-link nanti di JIT/AOT),
        // tambahkan deklarasi eksternalnya agar `link_in_module` menyambungkannya otomatis!
        let existing_init = main_module.borrow().get_function(&init_fn_name);
        let init_fn = match existing_init {
            Some(f) => f,
            None => main_module.borrow_mut().add_function(
                &init_fn_name,
                void_init_type,
                Some(inkwell::module::Linkage::External),
            ),
        };
        code_generation
            .builder
            .build_call(init_fn, &[], &format!("call_{}", init_fn_name))
            .unwrap();
    }
    // -------- PENANGANI INIT FN UNTUK MODULE

    // Pastikan kursor builder ditarik kembali ke block entry 'main' setelah diacak-acak oleh orkestrator!
    for statement in &main_ast {
        code_generation.compile_statement(statement, Some(main_fn));
    }
    //  selesaikan fungsi main llvm dengan 'ret i64 0' (wajib sebelum jit / aot)
    let zero = context.i64_type().const_int(0, false);

    code_generation.builder.build_return(Some(&zero)).unwrap();

    // if let Err(err_msg) = code_generation.module.borrow_mut().verify() {
    //     panic!(
    //         "Verifikasi LLVM IR gagal pada file {:?}:\n{}",
    //         file_path.file_name().unwrap(),
    //         err_msg.to_string()
    //     );
    // }

    println!("\nLLVM IR :");
    println!(
        "{}",
        code_generation
            .module
            .borrow()
            .print_to_string()
            .to_string()
    );
    println!("\n");
    match code_generation.module.borrow_mut().verify() {
        Ok(_) => {
            println!(
                "Verifikasi LLVM IR berhasil pada file {:?}",
                file_path.file_name().unwrap()
            );
        }
        Err(err_msg) => {
            panic!(
                "Verifikasi LLVM IR gagal pada file {:?}:\n{}",
                file_path.file_name().unwrap(),
                err_msg.to_string()
            );
        }
    }
}

/// untuk ouput yang sah

#[test]
fn test_compile_ouput() {
    //
    // cek hasil binnery  :
    // nm -C ./nama_binary | grep -E "__asan_|__ubsan_" | head -n 10
    //
    // • Jika aktif: Akan muncul simbol-simbol seperti __asan_init, __asan_report_load8, __ubsan_handle_add_overflow, atau __ubsan_handle_type_mismatch_v1.
    // • Jika kosong: Berarti binary dikompilasi tanpa -fsanitize atau simbol sudah di-strip.
    //

    let home = std::env::var("HOME").expect("HOME tidak ditemukan");
    let file_path = PathBuf::from(format!("{}/developer/drlang/drlang-example/var.dr", home));

    let file_raw = DrFile::new(file_path.to_string_lossy().into_owned());

    let context = Context::create();
    let main_module = Rc::new(RefCell::new(context.create_module("main")));

    let mut module_handle = ModuleManagements::new(&context, file_path.clone());
    let mut code_generation = CodeGeneration::new(
        &context,
        Rc::clone(&main_module),
        Some(file_path.clone()),
        Some(Rc::clone(&module_handle.metadata_cache)),
    );
    let mut semantic = SemanticAnalyzer::new();

    let mut std_handle = StandarModuleManagement::new(Rc::clone(&main_module), &context);

    // // funtion utama selalu mengembalikan  0 berhasil atau 1 gagal
    let entry_fn_type = context.i64_type().fn_type(&[], false);
    let main_fn = code_generation
        .module
        .borrow_mut()
        .add_function(ENTRYPOINT, entry_fn_type, None);
    let basis_block = context.append_basic_block(main_fn, "entry");
    code_generation.builder.position_at_end(basis_block);
    let main_ast = statements_from_texts(
        file_raw.contents,
        Some(&mut module_handle),
        Some(&mut std_handle),
        false,
    );

    let root_dir = file_path.parent().unwrap_or(Path::new("."));

    BuiltinMethodType::register_builtin_method(Rc::clone(&main_module), &context);
    std_handle.register_std_method(Rc::clone(&main_module));

    semantic.set_module_handle(&module_handle);

    // generate kode LLVM IR file utam
    for statement in &main_ast {
        if let Err(e) = semantic.cek_statemen(statement) {
            println!("{}", e);
            std::process::exit(1);
        }
    }

    code_generation.builder.position_at_end(basis_block);

    // -------- PENANGANI INIT FN UNTUK MODULE
    let void_init_type = context.void_type().fn_type(&[], false);
    for registered in &module_handle.module_register {
        let mod_name = match registered {
            RegisteredModule::SingleFile(name) => name,
            RegisteredModule::SubFolder { mangled_name, .. } => mangled_name,
        };

        let init_fn_name = generate_init_fn(mod_name);
        // Jika belum ada di main_module (karena .bc-nya baru di-link nanti di JIT/AOT),
        // tambahkan deklarasi eksternalnya agar `link_in_module` menyambungkannya otomatis!
        let existing_init = main_module.borrow().get_function(&init_fn_name);
        let init_fn = match existing_init {
            Some(f) => f,
            None => main_module.borrow_mut().add_function(
                &init_fn_name,
                void_init_type,
                Some(inkwell::module::Linkage::External),
            ),
        };
        code_generation
            .builder
            .build_call(init_fn, &[], &format!("call_{}", init_fn_name))
            .unwrap();
    }
    // -------- PENANGANI INIT FN UNTUK MODULE

    // Pastikan kursor builder ditarik kembali ke block entry 'main' setelah diacak-acak oleh orkestrator!
    for statement in &main_ast {
        code_generation.compile_statement(statement, Some(main_fn));
    }
    //  selesaikan fungsi main llvm dengan 'ret i64 0' (wajib sebelum jit / aot)
    let zero = context.i64_type().const_int(0, false);
    code_generation.builder.build_return(Some(&zero)).unwrap();

    println!("\nMemulai Mode Kompilasi (AOT) ");
    let compiler = Compiler::new(
        Rc::clone(&code_generation.module),
        "verify_result",
        Some(file_path.clone()),
        None,
    );
    compiler.run_compile_binery(Some(true));
}
