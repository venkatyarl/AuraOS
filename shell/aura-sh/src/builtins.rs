use crate::Shell;
use std::path::Path;

pub const NAMES: &[&str] = &[
    "cd", "pwd", "echo", "export", "env", "exit", "clear", "which", "help",
];

pub fn is_builtin(name: &str) -> bool {
    NAMES.iter().any(|&b| b == name)
}

pub fn run(shell: &mut Shell, argv: &[String]) -> i32 {
    if argv.is_empty() { return 1; }
    match argv[0].as_str() {
        "cd" => cmd_cd(shell, &argv[1..]),
        "pwd" => cmd_pwd(shell),
        "echo" => cmd_echo(&argv[1..]),
        "export" => cmd_export(shell, &argv[1..]),
        "env" => cmd_env(shell),
        "exit" => cmd_exit(&argv[1..]),
        "clear" => cmd_clear(),
        "which" => cmd_which(shell, &argv[1..]),
        "help" => cmd_help(),
        _ => { eprintln!("{}: command not found", argv[0]); 127 }
    }
}

fn cmd_cd(shell: &mut Shell, args: &[String]) -> i32 {
    let target = args.first().map(|s| s.as_str()).unwrap_or("~");
    let path_str = if target == "-" {
        shell.previous_cwd.to_string_lossy().into_owned()
    } else if target.starts_with('~') {
        let home = shell.env.get("HOME").cloned().unwrap_or_else(|| "/".into());
        if target.len() == 1 { home } else { format!("{}{}", home, &target[1..]) }
    } else {
        target.to_string()
    };
    let new_path = if Path::new(&path_str).is_absolute() {
        Path::new(&path_str).to_path_buf()
    } else {
        shell.cwd.join(&path_str)
    };
    match std::env::set_current_dir(&new_path) {
        Ok(_) => {
            shell.previous_cwd = shell.cwd.clone();
            shell.cwd = std::env::current_dir().unwrap_or(new_path);
            shell.env.insert("PWD".into(), shell.cwd.to_string_lossy().into_owned());
            if target == "-" { println!("{}", shell.cwd.display()); }
            0
        }
        Err(e) => { eprintln!("cd: {}", e); 1 }
    }
}

fn cmd_pwd(shell: &mut Shell) -> i32 {
    println!("{}", shell.cwd.display());
    0
}

fn cmd_echo(args: &[String]) -> i32 {
    println!("{}", args.join(" "));
    0
}

fn cmd_export(shell: &mut Shell, args: &[String]) -> i32 {
    if args.is_empty() {
        let mut vars: Vec<_> = shell.env.iter().collect();
        vars.sort_by(|a, b| a.0.cmp(b.0));
        for (k, v) in vars { println!("{}={}", k, v); }
        return 0;
    }
    for arg in args {
        if let Some((k, v)) = arg.split_once('=') {
            shell.env.insert(k.to_string(), v.to_string());
        }
    }
    0
}

fn cmd_env(shell: &mut Shell) -> i32 {
    let mut vars: Vec<_> = shell.env.iter().collect();
    vars.sort_by(|a, b| a.0.cmp(b.0));
    for (k, v) in vars { println!("{}={}", k, v); }
    0
}

fn cmd_exit(args: &[String]) -> i32 {
    let code = args.first().and_then(|s| s.parse().ok()).unwrap_or(0);
    std::process::exit(code);
}

fn cmd_clear() -> i32 {
    print!("\x1B[2J\x1B[H");
    let _ = std::io::Write::flush(&mut std::io::stdout());
    0
}

fn cmd_which(shell: &mut Shell, args: &[String]) -> i32 {
    if args.is_empty() { eprintln!("which: missing argument"); return 1; }
    for arg in args {
        if is_builtin(arg) { println!("{}: builtin", arg); continue; }
        if let Some(path) = find_in_path(shell, arg) { println!("{}", path.display()); }
        else { eprintln!("{}: not found", arg); return 1; }
    }
    0
}

fn cmd_help() -> i32 {
    println!("aura-sh — native shell for AuraOS");
    println!("Builtins: cd, pwd, echo, export, env, exit, clear, which, help");
    0
}

pub fn find_in_path(shell: &Shell, name: &str) -> Option<std::path::PathBuf> {
    let path_var = shell.env.get("PATH").cloned().unwrap_or_else(|| "/usr/bin:/bin".into());
    for dir in path_var.split(':') {
        let candidate = std::path::Path::new(dir).join(name);
        if candidate.is_file() { return Some(candidate); }
    }
    None
}
