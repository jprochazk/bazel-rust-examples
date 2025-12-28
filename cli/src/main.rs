use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <expression>", args[0]);
        process::exit(1);
    }

    let input = &args[1];

    match parse::parse(input) {
        Ok(expr) => {
            let result = eval::eval(&expr);
            println!("{}", result);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    }
}
