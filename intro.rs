fn main() {
    println!("Hello, World!");

    primitive_types();
    formatting_examples();
}

// To compile:
// rustc filename.rs

// To execute it:
// rust filename

// Primitive Types
fn primitive_types() {
    println!("Primitive Types");
    // bool -- boolean
    // char -- character
    // f32, f64 -- 32-bits & 64-bits floats
    // i64, i32, i16, i8 -- signed 16-bits,... integers
    // u64, u32, u16, u8 -- unsigned 16-bits,... integers
    // isize -- pointer-sized signed integers
    // usize -- pointer-sized unsigned integers
}

// Formatting
fn formatting_examples() {
    println!("{}", 1);

    println!("{} {}", 1, 3);
}
