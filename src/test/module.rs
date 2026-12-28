use std::{cell::RefCell, fs, rc::Rc};

use inkwell::context::Context;

use crate::{
    backend::{codegen::CodeGeneration, std_module::StandarModuleManagement},
    constan::core::{EXTMETADATA, METADATAFOLDER},
    exec::interpreter::Interpreter,
    lang_type::{
        expr::Expr,
        module_metadata::{MetaDataType, MetaFunction, MetaVariable, ModuleMetadata},
        module_metadata_type::RegisteredModule,
        statement::Statement,
        token::{IdentifierType, KeywordType, PrimitifType, TokenType, VisibilityType},
    },
};

#[test]
fn eksekusi_code_gen_module_access_variable() {
    let context = inkwell::context::Context::create();

    // SIMULASI FRONTEND: Buat file metadata palsu "var.meta" di disk proyek sementara
    let sub_mod_name = "var".to_string();
    let var_name = "test".to_string();
    let mangled_name = RegisteredModule::make_mangled_name(&sub_mod_name, &var_name); // Hasilnya: "var_test"

    let meta_path = std::path::Path::new("src")
        .join("example")
        .join(METADATAFOLDER);
    if !meta_path.exists() {
        std::fs::create_dir_all(&meta_path).unwrap();
    }
    let file_meta_path = meta_path.join(format!("{}.{}", sub_mod_name, EXTMETADATA));

    // Buat objek metadata tiruan yang mengekspor variabel 'test' bertipe Float
    let fake_metadata = ModuleMetadata {
        module_name: sub_mod_name.clone(),
        exported_functions: vec![],
        exported_variabels: vec![MetaVariable {
            name: var_name.clone(),
            data_type: MetaDataType::Primitif(PrimitifType::Float),
            llvm_mangled_name: mangled_name.clone(),
            doc_comment: None,
        }],
    };

    // Serialisasikan ke disk menggunakan rkyv serializer
    let serializer = rkyv::to_bytes::<rkyv::rancor::Failure>(&fake_metadata).unwrap();
    fs::write(&file_meta_path, serializer).unwrap();

    let sub_module = context.create_module(&sub_mod_name);
    let f64_type = context.f64_type();
    let real_global_var = sub_module.add_global(
        f64_type,
        Some(inkwell::AddressSpace::from(0)),
        &mangled_name,
    );
    real_global_var.set_linkage(inkwell::module::Linkage::External);
    let initial_val = f64_type.const_float(50.5);
    real_global_var.set_initializer(&initial_val);

    let main_module = Rc::new(RefCell::new(context.create_module("main")));

    let main_file_path = std::path::PathBuf::from("src/example/module.dr");
    let mut code_gen = CodeGeneration::new(&context, Rc::clone(&main_module), Some(main_file_path));

    let std_handle = StandarModuleManagement::new(Rc::clone(&main_module), &context);

    // Susun AST buatan: int hasil_lokal = var.test
    let parsed_statements = vec![Statement::VarDecl {
        type_name: TokenType::Keyword(KeywordType::Primitif(PrimitifType::Float)),
        var_name: TokenType::Identifier(IdentifierType {
            name: "hasil_lokal".to_string(),
            line: 1,
        }),

        value: Expr::ModuleAccess {
            module_name: sub_mod_name.clone(),
            member: Box::new(Expr::Variabel("hasil_lokal".to_string())),
        },
        visibility: VisibilityType::Private,
    }];

    let fn_type = f64_type.fn_type(&[], false);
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

    let hasil_info = CodeGeneration::lookup_symbol(&code_gen, "hasil_lokal");
    let load_val = code_gen
        .builder
        .build_load(f64_type, hasil_info.get_pointer().unwrap(), "final_val")
        .unwrap();
    code_gen.builder.build_return(Some(&load_val)).unwrap();

    code_gen.module.borrow().print_to_stderr();

    // TAUTKAN (LINK) KEDUA MODUL KE RUNTIME JIT INTERPRETER
    // Masukkan informasi registrasi modul buatan kita secara paksa ke stack registrasi
    let mut module_register = Vec::new();
    module_register.push(RegisteredModule::SingleFile(sub_mod_name.clone()));

    let mut interpreter = Interpreter::new(
        Rc::clone(&code_gen.module),
        &context,
        Some(std::path::PathBuf::from("src/example/module.dr")),
        Some(module_register),
        Some(std_handle),
    );

    // Jalankan eksekusi RAM JIT
    // interpreter.load_bitcode();
    let execution_engine = code_gen
        .module
        .borrow_mut()
        .create_jit_execution_engine(inkwell::OptimizationLevel::None)
        .unwrap();

    unsafe {
        let jit_func: inkwell::execution_engine::JitFunction<unsafe extern "C" fn() -> f64> =
            execution_engine
                .get_function("main_jit")
                .expect("Gagal memanggil fungsi");

        let hasil_eksekusi = jit_func.call();
        println!(
            "\nHasil eksekusi JIT ModuleAccess Variabel: {}",
            hasil_eksekusi
        );

        // Membuktikan nilai 50.5 berhasil ter-load lintas berkas .bc secara akurat!
        assert_eq!(hasil_eksekusi, 50.5);
    }
}

#[test]
fn eksekusi_code_gen_module_access_function_call() {
    let context = Context::create();

    let sub_mod_name = "sub".to_string();
    let func_name = "test".to_string();
    let mangled_name = RegisteredModule::make_mangled_name(&sub_mod_name, &func_name); // Hasilnya: "sub_test"

    let meta_path = std::path::Path::new("src")
        .join("example")
        .join(METADATAFOLDER);
    let file_meta_path = meta_path.join(format!("{}.{}", sub_mod_name, EXTMETADATA));

    // Buat objek metadata tiruan yang mengekspor fungsi 'test()' beraliran Void/Null
    let fake_metadata = ModuleMetadata {
        module_name: sub_mod_name.clone(),
        exported_functions: vec![MetaFunction {
            name: func_name.clone(),
            params: vec![],                  // Tanpa argumen
            return_type: MetaDataType::Null, // Void Type
            llvm_mangled_name: mangled_name.clone(),
            doc_comment: None,
        }],
        exported_variabels: vec![],
    };

    let serializer = rkyv::to_bytes::<rkyv::rancor::Failure>(&fake_metadata).unwrap();
    std::fs::write(&file_meta_path, serializer).unwrap();

    // SIMULASI BACKEND SUB-MODUL: Buat isi tubuh fungsi asli di sub.bc terpisah
    let sub_module = context.create_module(&sub_mod_name);
    let void_type = context.void_type();
    let sub_fn_type = void_type.fn_type(&[], false);
    let sub_func = sub_module.add_function(&mangled_name, sub_fn_type, None);
    let sub_block = context.append_basic_block(sub_func, "entry");

    let builder_sub = context.create_builder();
    builder_sub.position_at_end(sub_block);
    // Berikan terminator 'ret void' yang resmi di sub-modul agar tidak panic
    builder_sub.build_return(None).unwrap();

    //SIMULASI BACKEND UTAMA: Jalankan Code Gen untuk file utama 'main' yang memanggil sub.test()
    let main_module = Rc::new(RefCell::new(context.create_module("main")));
    let main_file_path = std::path::PathBuf::from("src/example/module.dr");
    let mut code_gen = CodeGeneration::new(&context, Rc::clone(&main_module), Some(main_file_path));

    let std_handle = StandarModuleManagement::new(Rc::clone(&main_module), &context);

    // Susun AST buatan: sub.test()
    let parsed_statements = vec![Statement::ModuleAccess {
        module_name: sub_mod_name.clone(),
        member: Box::new(Statement::CallExpr {
            func_name: TokenType::Identifier(IdentifierType {
                name: func_name.clone(),
                line: 1,
            }),
            args: vec![],
        }),
    }];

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

    // Berikan default return 0 untuk main biner
    let zero = i64_type.const_int(0, false);
    code_gen.builder.build_return(Some(&zero)).unwrap();

    code_gen.module.borrow().print_to_stderr();

    // JALANKAN PROSES JIT INTERPRETER
    let mut module_register = Vec::new();
    module_register.push(RegisteredModule::SubFolder {
        mangled_name: sub_mod_name.clone(),
        relative_path: "sub".to_string(),
    });

    let mut interpreter = Interpreter::new(
        Rc::clone(&code_gen.module),
        &context,
        Some(std::path::PathBuf::from("src/example/module.dr")),
        Some(module_register),
        Some(std_handle),
    );

    // interpreter.load_bitcode();
    let execution_engine = code_gen
        .module
        .borrow_mut()
        .create_jit_execution_engine(inkwell::OptimizationLevel::None)
        .unwrap();

    unsafe {
        let jit_func: inkwell::execution_engine::JitFunction<unsafe extern "C" fn() -> i64> =
            execution_engine
                .get_function("main_jit")
                .expect("Gagal memanggil fungsi entrypoint");

        let hasil_eksekusi = jit_func.call();
        println!(
            "\nHasil eksekusi JIT ModuleAccess Function Call: {}",
            hasil_eksekusi
        );

        // Pembuktian alur program menembus ret void lintas modul luar dengan sukses!
        assert_eq!(hasil_eksekusi, 0);
    }
}
