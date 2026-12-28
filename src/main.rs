mod ast;
mod interpreter;
mod lexer;
mod parser;

fn print_version() {
    println!("dotcub {}", env!("CARGO_PKG_VERSION"));
}

fn collect_dotcub_paths() -> Vec<std::path::PathBuf> {
    let mut paths = Vec::new();

    if let Ok(home) = std::env::var("HOME") {
        paths.push(std::path::PathBuf::from(&home).join(".local/share/dotcub"));
        paths.push(std::path::PathBuf::from(&home).join(".local/bin/dotcub"));
    }

    if let Ok(prefix) = std::env::var("PREFIX") {
        paths.push(std::path::PathBuf::from(prefix).join("bin/dotcub"));
    }

    paths.push(std::path::PathBuf::from("/usr/local/bin/dotcub"));

    if let Ok(exe_path) = std::env::current_exe() {
        if let Ok(real_exe) = std::fs::canonicalize(&exe_path) {
            if let Some(target_dir) = real_exe.parent() {
                if target_dir.ends_with("target/release") || target_dir.ends_with("target/debug") {
                    if let Some(target_root) = target_dir.parent() {
                        if let Some(proj_root) = target_root.parent() {
                            if proj_root.join("Cargo.toml").exists() {
                                paths.push(proj_root.to_path_buf());
                            }
                        }
                    }
                }
            }
        }
        paths.push(exe_path);
    }

    let mut existing = Vec::new();
    for path in paths {
        if path.symlink_metadata().is_ok() && !existing.contains(&path) {
            existing.push(path);
        }
    }
    existing
}

fn confirm_remove(targets: &[std::path::PathBuf]) -> Result<bool, String> {
    println!("The following dotcub files/folders will be permanently removed:");
    for path in targets {
        println!("  - {}", path.display());
    }
    print!("Continue? [y/N]: ");
    std::io::Write::flush(&mut std::io::stdout()).map_err(|e| e.to_string())?;

    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .map_err(|e| e.to_string())?;

    let answer = input.trim().to_ascii_lowercase();
    Ok(answer == "y" || answer == "yes")
}

fn remove_dotcub_data(skip_confirm: bool) -> Result<(), String> {
    let targets = collect_dotcub_paths();
    if targets.is_empty() {
        println!("No dotcub installation data found to remove.");
        return Ok(());
    }

    if !skip_confirm && !confirm_remove(&targets)? {
        println!("Cancelled. Nothing was removed.");
        return Ok(());
    }

    let mut removed = Vec::new();
    for path in targets {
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

    if removed.is_empty() {
        println!("No dotcub data could be removed.");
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
                let skip_confirm = args.iter().skip(1).any(|a| a == "-y" || a == "--yes");
                if let Err(err) = remove_dotcub_data(skip_confirm) {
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
