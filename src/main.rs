mod ast;
mod interpreter;
mod lexer;
mod parser;

fn main() {
    let default_code = r#"print("Hello World")"#;
    let arg_path = std::env::args().nth(1);
    let source = match &arg_path {
        Some(path) => match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(err) => {
                eprintln!("[ERROR]: Cannot read '{}': {}", path, err);
                return;
            }
        },
        None => default_code.to_string(),
    };

    let result = (|| -> Result<(), String> {
        let tokens = lexer::tokenize(&source)?;
        let stmts = parser::Parser::new(tokens).parse_program()?;
        let mut interp = interpreter::Interpreter::new();
        interp.run(&stmts)?;
        Ok(())
    })();

    if let Err(err) = result {
        eprintln!("[ERROR]: {}", err);
    }
}
