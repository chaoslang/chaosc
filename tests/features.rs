use chaosc::lexer::*;
use chaosc::parser::Parser;

fn analyze(src: &str) {
    // TODO: finish semantic then actually place it here
    Parser::new(Lexer::new(src))
        .parse_program()
        .unwrap_or_else(|e| panic!("{e:?}"));
}


#[test]
fn generic_fn() {
    analyze("fn id<T>(value: T): T { value }");
}

#[test]
fn ret_zero() {
    analyze("fn main(): i32 { 0 }");
}

#[test]
fn function_call() {
    analyze("fn add(a: i32, b: i32): i32 { a + b } fn main(): i32 { add(1, 2) }");
}

#[test]
fn if_else_expression() {
    analyze("fn main(): i32 { if true { 1 } else { 2 } }");
}

#[test]
fn while_loop() {
    analyze("fn main(): i32 { var x = 0; while x < 3 { x = x + 1; } x }");
}

#[test]
fn return_statement() {
    analyze("fn main(): i32 { return 5; }");
}

#[test]
fn var_reassignment() {
    analyze("fn main(): i32 { var x = 0; x = 1; x }");
}

#[test]
fn recursion() {
    analyze(
        "fn fact(n: i32): i32 { if n < 2 { 1 } else { n * fact(n - 1) } } fn main(): i32 { fact(5) }",
    );
}

#[test]
fn nested_block_expression() {
    analyze("fn main(): i32 { { 1 } }");
}

#[test]
fn struct_literal_and_field_access() {
    analyze("struct Point { x: i32, y: i32 } fn main(): i32 { let p = Point { x: 1, y: 2 }; p.x }");
}

#[test]
fn generic_struct() {
    analyze("struct Vec<T> { items: *T, count: u64 } fn main(): i32 { 0 }");
}

#[test]
fn enum_declaration() {
    analyze("enum Color { Red, Green = 4, Blue } fn main(): i32 { 0 }");
}

#[test]
fn enum_variant_value() {
    analyze("enum Color { Red, Green } fn main(): i32 { let c = Color.Red; 0 }");
}

#[test]
fn generic_enum_declaration() {
    analyze("enum Maybe<T> { None, Some(T) } fn main(): i32 { 0 }");
}

#[test]
fn pointer_deref() {
    analyze("fn main(): i32 { let x = 5; let p = &x; *p }");
}

#[test]
fn cast() {
    analyze("fn main(): u64 { 5 as u64 }");
}

#[test]
fn bool_logic() {
    analyze("fn main(): bool { 1 < 2 && 3 > 2 }");
}

#[test]
fn void_function() {
    analyze("fn main(): void { }");
}

#[test]
fn unit_call() {
    analyze("fn noop(): void { } fn main(): void { noop(); }");
}

#[test]
fn variadic_parameter_parses() {
    let mut parser = Parser::new(Lexer::new("fn log(...numbers: i32) {}"));

    parser.parse_program().unwrap_or_else(|e| panic!("{e:?}"));
}

#[test]
fn intrinsic_print_and_strof() {
    analyze("fn main(): i32 { @print(\"hi\"); @print(1); @strof(true); 0 }");
}

#[test]
fn intrinsic_panic_and_todo() {
    analyze("fn main(): i32 { @panic(); @todo(\"later\"); 0 }");
}

#[test]
fn intrinsic_alloc() {
    analyze("fn main(): i32 { let p = @alloc(i32, 10); 0 }");
}
