mod ast;
mod interpreter;
mod lexer;
mod parser;

fn print_version() {
    println!("dotcub {}", env!("CARGO_PKG_VERSION"));
}

fn extensions_dir() -> Result<std::path::PathBuf, String> {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        if cfg!(target_os = "windows") {
            return Ok(std::path::PathBuf::from(local_app_data)
                .join("dotcub")
                .join("extensions"));
        }
    }

    let home = std::env::var("HOME")
        .map_err(|_| "Cannot determine HOME directory for extensions".to_string())?;
    Ok(std::path::PathBuf::from(home)
        .join(".local/share/dotcub/extensions"))
}

fn install_cube_extension(file_arg: Option<&String>) -> Result<(), String> {
    let Some(raw_path) = file_arg else {
        return Err("Usage: dotcub install <path/to/file.cube>".to_string());
    };

    let src_path = std::path::PathBuf::from(raw_path);
    if !src_path.exists() || !src_path.is_file() {
        return Err(format!("Extension file not found: '{}'", src_path.display()));
    }

    let is_cube = src_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("cube"))
        .unwrap_or(false);

    if !is_cube {
        return Err(format!(
            "Expected a .cube extension file, got: '{}'",
            src_path.display()
        ));
    }

    let file_name = src_path
        .file_name()
        .ok_or_else(|| "Invalid file name".to_string())?;

    let ext_dir = extensions_dir()?;
    std::fs::create_dir_all(&ext_dir)
        .map_err(|e| format!("Cannot create extensions directory '{}': {}", ext_dir.display(), e))?;

    let dest_path = ext_dir.join(file_name);
    std::fs::copy(&src_path, &dest_path)
        .map_err(|e| format!("Failed to install extension to '{}': {}", dest_path.display(), e))?;

    println!("Installed extension: {}", dest_path.display());
    Ok(())
}


fn fetch_latest_github_tag(owner: &str, repo: &str) -> Option<String> {
    let url = format!("https://api.github.com/repos/{}/{}/releases/latest", owner, repo);
    let output = std::process::Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "2",
            "-H",
            "User-Agent: dotcub-cli",
            &url,
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let body = String::from_utf8_lossy(&output.stdout);
    // Tìm đơn giản khóa "tag_name": "v0.0.2" mà không cần thêm crate JSON
    let key = "\"tag_name\"";
    let key_pos = body.find(key)?;
    let after_key = &body[key_pos + key.len()..];
    let colon_pos = after_key.find(':')?;
    let after_colon = after_key[colon_pos + 1..].trim_start();
    let quote_start = after_colon.find('"')? + 1;
    let rest = &after_colon[quote_start..];
    let quote_end = rest.find('"')?;
    Some(rest[..quote_end].trim_start_matches('v').to_string())
}

fn check_and_prompt_update(owner: &str, repo: &str) -> Result<bool, String> {
    if std::env::var("DOTCUB_NO_UPDATE_CHECK").as_deref() == Ok("1") {
        return Ok(false);
    }

    let current = env!("CARGO_PKG_VERSION").trim_start_matches('v');
    let Some(latest) = fetch_latest_github_tag(owner, repo) else {
        return Ok(false);
    };

    if latest == current || latest.is_empty() {
        return Ok(false);
    }

    println!("New dotcub version available: v{} (current: v{})", latest, current);
    print!("Update now? [y/N]: ");
    std::io::Write::flush(&mut std::io::stdout()).map_err(|e| e.to_string())?;

    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .map_err(|e| e.to_string())?;

    let ans = input.trim().to_ascii_lowercase();
    if ans == "y" || ans == "yes" || ans == "u" || ans == "update" {
        let install_url = format!(
            "https://raw.githubusercontent.com/{}/{}/main/install/install.sh",
            owner, repo
        );
        let status = std::process::Command::new("sh")
            .args(["-c", &format!("curl -fsSL '{}' | bash", install_url)])
            .status()
            .map_err(|e| format!("Failed to run updater: {}", e))?;

        if !status.success() {
            return Err("Update failed.".to_string());
        }
        return Ok(true); // Đã update xong, có thể thoát để dùng bản mới
    }

    Ok(false)
}


fn collect_dotcub_paths() -> Vec<std::path::PathBuf> {
    let mut paths = Vec::new();

	if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let base = std::path::PathBuf::from(local_app_data).join("dotcub");
        paths.push(base.join("bin/dotcub.exe"));
        paths.push(base);
    }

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
			"install" => {
                if let Err(err) = install_cube_extension(args.get(1)) {
                    eprintln!("[ERROR]: {}", err);
                    std::process::exit(1);
                }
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

	match check_and_prompt_update("vinh-not-real", "dotCub-CubeScript-") {
	    Ok(true) => { println!("Updated! Please run your dotcub command again."); return; }
        Ok(false) => {}
        Err(err) => { eprintln!("[WARN]: {}", err); }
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
