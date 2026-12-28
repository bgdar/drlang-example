use std::{cell::Cell, rc::Rc};

// test untuk parse  ,   lexer dan  semantic

// ini jika menjalan sub module test , cuman karena sya sudah pisah perfile jadi gak perlu mod mod
// segala
// #[cfg(test)]
// mod  frontend {
// t
use crate::{
    file::DrFile,
    frontend::{lexel::Lexer, parse::Parse, semantic::SemanticAnalyzer},
    lang_type::token::{
        AritmatikOpType, IdentifierType, KeywordType, NumberType, PrimitifType, SeparatorType,
        TokenType,
    },
};

#[test]
fn test_file() {
    // baca file entry point

    let content = "src/example/scoop.dr".to_string();

    let file = DrFile::new(content);
    println!("content :  {:?} ", file.contents);
}

#[test]
fn test_file_module() {
    let content = "src/example/module.dr".to_string();
    let file = DrFile::new(content);

    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    for cnt in file.contents {
        let mut lexer = Lexer::new(cnt, Rc::clone(&current_line));
        let token = lexer.generate_lexer(true);
        println!("token : {:?}", token);

        let mut parse = Parse::new(token, Rc::clone(&current_line));
        println!("parse {:?}", parse.parse_statement());
    }
}

#[test]
fn test_lexer() {
    let example_dr: [&str; 5] = [
        "int x = 10\n",
        "float y = 20.0 + 5 - 8\n",
        "fn pow(int x , int y) :\n    int result = x * y \n    return result\n",
        "fn pow(int x , int y) :\n    int result = x * y \n    if( 2 <=2 ):\n        x =2\n    y=4", // dapatkan deindent saat kembali ke spasi 4
        "float bsb = 300.0\n",
    ];

    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    let mut lexer = Lexer::new(example_dr[2].to_string(), Rc::clone(&current_line));
    let token = lexer.generate_lexer(true);
    println!("token : {:?}", token);
}

#[test]
fn test_parse() {
    //  contoh 1: int x = 10
    let example_lexer_var1 = Vec::from([
        // Menggunakan enum berlapis PrimitifType::Int
        TokenType::Keyword(KeywordType::Primitif(PrimitifType::Int)),
        TokenType::Identifier(IdentifierType {
            name: String::from("x"),
            line: 1,
        }),
        TokenType::Separator(SeparatorType::Assign), // Merepresentasikan operator penugasan (=)
        TokenType::Number(NumberType::Int(10)),      // Menggunakan NumberType::Int
        TokenType::Newline,
    ]);

    // contoh 2: float y = 20 + 5 - 8
    let example_lexer_var2 = Vec::from([
        // Menggunakan enum berlapis PrimitifType::Float
        TokenType::Keyword(KeywordType::Primitif(PrimitifType::Float)),
        TokenType::Identifier(IdentifierType {
            name: String::from("y"),
            line: 2,
        }),
        TokenType::Separator(SeparatorType::Assign),
        TokenType::Number(NumberType::Int(20)),
        TokenType::OperatorAritmatika(AritmatikOpType::Plus), // Menggunakan AritmatikOpType
        TokenType::Number(NumberType::Int(5)),
        TokenType::OperatorAritmatika(AritmatikOpType::Minus),
        TokenType::Number(NumberType::Int(8)),
        TokenType::Eof,
    ]);

    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    let mut parse_var1 = Parse::new(example_lexer_var1, Rc::clone(&current_line));
    println!("parse example 1: {:?}", parse_var1.parse_statement());

    let mut parse_var2 = Parse::new(example_lexer_var2, Rc::clone(&current_line));
    println!("parse example 2: {:?}", parse_var2.parse_statement());
}

#[test]
fn test_arr() {
    let example: [&str; 3] = [
        "arr test = [3,int][1,2,3]",
        "arr test = [3,int][1,2,3]",
        "arr test = [3,int][1,2,3]",
    ];
    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    let mut lexer = Lexer::new(example[2].to_string(), Rc::clone(&current_line));
    let token = lexer.generate_lexer(true);
    println!("cek token array : {:?}", token);

    let mut parse = Parse::new(token, Rc::clone(&current_line));
    let statement = parse.parse_statement();
    println!("result statement : {}", statement);

    let mut sematic = SemanticAnalyzer::new();

    match sematic.cek_statemen(&statement) {
        Ok(_) => {}
        Err(e) => {
            println!("{e}");
        }
    };
}

#[test]
fn test_for_loop() {
    let example: [&str; 1] = ["for true:\n    int a = 2\n"];
    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));
    let mut lexer = Lexer::new(example[0].to_string(), Rc::clone(&current_line));
    let token = lexer.generate_lexer(true);
    println!("cek token array : {:?}", token);

    let mut parse = Parse::new(token, Rc::clone(&current_line));
    let statement = parse.parse_statement();
    println!("\nresult statement : {}", statement);
}

#[test]
fn test_semantic() {
    let example_dr: [&str; 5] = [
        "int x = ''",
        "str uws = 'ni hellop word'",
        "float y = 'agus' + 5 - 8",
        "fn pow(int x , int y) :\n    int result = x * y \n    if( 2 <=2 ):\n        x =2\n    y=4", // dapatkan deindent saat kembali ke spasi 4
        "float bsb = 300",
    ];

    let current_line: Rc<Cell<u32>> = Rc::new(Cell::new(1));

    let mut lexer = Lexer::new(example_dr[0].to_string(), Rc::clone(&current_line));
    let token = lexer.generate_lexer(true);
    println!("token1 : {:?}", token);

    let mut parse_var2 = Parse::new(token, Rc::clone(&current_line));
    let statement = parse_var2.parse_statement();

    // semntic
    let mut sematic = SemanticAnalyzer::new();
    match sematic.cek_statemen(&statement) {
        Ok(_) => {}
        Err(e) => println!("{e}"),
    };
}
