use prototype_interpreter::{Expr, ExprKind, Type, Value};
use std::env::{self, args};

fn main() {
    let args: Vec<String> = env::args().collect();

    println!("Hello, world!");
}
