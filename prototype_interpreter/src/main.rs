use prototype_interpreter::{Expr, Type, Value};
fn main() {
    println!("Hello, world!");
    /* if let Ok(Expr::Int(i)) = simplify(&Expr::Add(Box::new(Expr::Int(39)), Box::new(Expr::Int(3))))
    {
        println!("39 + 3 = {}", i);
    }
    println!(
        "1 + true = {:?}",
        simplify(&Expr::Add(
            Box::new(Expr::Int(1)),
            Box::new(Expr::Boolean(true))
        ))
    ); */
}
