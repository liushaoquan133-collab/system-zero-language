use prototype_interpreter::{Expr, ExprKind, Type, Value, interpret_source};
use std::env::{self, args};
use std::error::Error;
use std::fs;
use std::io::{self, Read};
use std::process;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();

    let source = match args.as_slice() {
        [] => {
            let mut source = String::new();
            io::stdin().read_to_string(&mut source)?;
            source
        }

        [flag, path] if flag == "-f" => fs::read_to_string(path)?,

        [source] if source != "-f" => source.clone(),

        _ => {
            eprintln!("usage: prototype_interpreter [SOURCE | -f FILE]");
            process::exit(2);
        }
    };
    println!("{:?}", interpret_source(&source));
    Ok(())
    /*
    let args: Vec<String> = env::args().collect();
    if let None = args.get(1) {
        println!("System-Zero-Lang Treewalk Interpreter v0.1.0\n");
        println!(
            "usage: prototype_interpreter <source_string> | prototype_interpreter -f <path_to_source_file>"
        );
    }
    let file_param_or_source = &args[1];

    if file_param_or_source == "-f" {
        let file_path = &args[2];
        let source = fs::read_to_string(file_path).expect("Something went wrong reading the file");
        println!("{:?}", interpret_source(&source));
    } else {
        println!("{:?}", interpret_source(file_param_or_source))
    }

    // println!("Hello, world!"); */
}
