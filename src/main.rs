mod ast;
mod interpreter;
mod lexer;
mod parser;

fn print_version() {
    println!("dotcub {}", env!("CARGO_PKG_VERSION"));
}

fn remove_dotcub_data() -> Result<(), String> {
    let mut removed = Vec::new();
    let mut paths_to_remove = Vec::new();

    if let Ok(home) = std::env::var("HOME") {
        paths_to_remove.push(std::path::PathBuf::from(&home).join(".local/share/dotcub"));
        paths_to_remove.push(std::path::PathBuf::from(&home).join(".local/bin/dotcub"));
    }

    if let Ok(prefix) = std::env::var("PREFIX") {
        paths_to_remove.push(std::path::PathBuf::from(prefix).join("bin/dotcub"));
    }

    paths_to_remove.push(std::path::PathBuf::from("/usr/local/bin/dotcub"));

    if let Ok(exe_path) = std::env::current_exe() {
        if let Ok(real_exe) = std::fs::canonicalize(&exe_path) {
            if let Some(target_dir) = real_exe.parent() {
                if target_dir.ends_with("target/release") || target_dir.ends_with("target/debug") {
                    if let Some(target_root) = target_dir.parent() {
                        if let Some(proj_root) = target_root.parent() {
                            if proj_root.join("Cargo.toml").exists() {
                                paths_to_remove.push(proj_root.to_path_buf());
                            }
                        }
                    }
                }
            }
        }
        paths_to_remove.push(exe_path);
    }

    for path in paths_to_remove {
        if path.symlink_metadata().is_ok() {
            let is_dir = path.is_dir() && !path.is_symlink();
            let res = if is_dir {
                std::fs::remove_dir_all(&path)
            } else {
                std::fs::remove_file(&path)
            };
            match res {
                Ok(()) => removed.push(path.display().to_string()),
                Err(e) => eprintln!("[WARN]: Cannot remove '{}': {}", path.display(), e),
            }
        }
    }

    if removed.is_empty() {
        println!("No dotcub installation data found to remove.");
    } else {
        println!("Removed dotcub data:");
        for item in removed {
            println!("  - {}", item);
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if let Some(first) = args.first() {
        match first.as_str() {
            "-v" | "--version" => {
                print_version();
                return;
            }
            "--remove" => {
                if let Err(err) = remove_dotcub_data() {
                    eprintln!("[ERROR]: {}", err);
                    std::process::exit(1);
                }
                return;
            }
            _ => {}
        }
    }

    let default_code = r#"print("Hello World")"#;
    let source = match args.first() {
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
