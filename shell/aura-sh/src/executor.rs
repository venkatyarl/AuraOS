use crate::builtins::{find_in_path, is_builtin, run};
use crate::parser::{Command, Pipeline};
use crate::{Shell, ShellError};
use std::process::{Command as StdCommand, Stdio};

pub fn execute_pipeline(shell: &mut Shell, pipeline: &Pipeline) -> Result<i32, ShellError> {
    if pipeline.commands.is_empty() { return Ok(0); }
    if pipeline.commands.len() == 1 {
        return execute_single(shell, &pipeline.commands[0], pipeline.background);
    }
    execute_multi_pipeline(shell, pipeline)
}

fn execute_single(shell: &mut Shell, cmd: &Command, background: bool) -> Result<i32, ShellError> {
    if cmd.argv.is_empty() { return Ok(0); }
    let name = &cmd.argv[0];

    if is_builtin(name) {
        let expanded = expand_argv(shell, &cmd.argv);
        return Ok(run(shell, &expanded));
    }

    if let Some(code) = try_coreutils(shell, cmd) {
        return Ok(code);
    }

    let path = find_in_path(shell, name).ok_or_else(|| ShellError::CommandNotFound(name.clone()))?;
    let mut command = StdCommand::new(&path);
    command.args(&expand_argv(shell, &cmd.argv)[1..])
        .current_dir(&shell.cwd)
        .envs(&shell.env);

    if background {
        let child = command.spawn().map_err(ShellError::IoError)?;
        println!("[1] {}", child.id());
        return Ok(0);
    }

    let out = command.output().map_err(ShellError::IoError)?;
    print!("{}", String::from_utf8_lossy(&out.stdout));
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    Ok(out.status.code().unwrap_or(1))
}

fn try_coreutils(_shell: &mut Shell, cmd: &Command) -> Option<i32> {
    let result: std::io::Result<i32> = match cmd.argv[0].as_str() {
        "ls" => crate::coreutils::ls::run(&cmd.argv[1..], &_shell.cwd),
        "cat" => crate::coreutils::cat::run(&cmd.argv[1..]),
        "cp" => crate::coreutils::cp::run(&cmd.argv[1..]),
        "mv" => crate::coreutils::mv::run(&cmd.argv[1..]),
        "rm" => crate::coreutils::rm::run(&cmd.argv[1..]),
        "mkdir" => crate::coreutils::mkdir::run(&cmd.argv[1..]),
        "touch" => crate::coreutils::touch::run(&cmd.argv[1..]),
        "head" => crate::coreutils::head::run(&cmd.argv[1..]),
        "tail" => crate::coreutils::tail::run(&cmd.argv[1..]),
        "grep" => crate::coreutils::grep::run(&cmd.argv[1..]),
        "find" => crate::coreutils::find::run(&cmd.argv[1..]),
        "df" => crate::coreutils::df::run(&cmd.argv[1..]),
        "du" => crate::coreutils::du::run(&cmd.argv[1..]),
        "chmod" => crate::coreutils::chmod::run(&cmd.argv[1..]),
        _ => return None,
    };
    match result {
        Ok(code) => Some(code),
        Err(e) => { eprintln!("{}", e); Some(1) }
    }
}

fn execute_multi_pipeline(shell: &mut Shell, pipeline: &Pipeline) -> Result<i32, ShellError> {
    let mut children = Vec::new();
    let mut prev_stdout: Option<std::process::ChildStdout> = None;
    let count = pipeline.commands.len();

    for (i, cmd) in pipeline.commands.iter().enumerate() {
        let is_first = i == 0;
        let is_last = i == count - 1;

        if is_builtin(&cmd.argv[0]) {
            let expanded = expand_argv(shell, &cmd.argv);
            let _ = run(shell, &expanded);
            if is_last { return Ok(0); }
            let mut next = StdCommand::new(&cmd.argv[0]);
            next.stdin(Stdio::piped());
            if i + 2 < count { next.stdout(Stdio::piped()); }
            let mut child = next.spawn().map_err(ShellError::IoError)?;
            prev_stdout = child.stdout.take();
            children.push(child);
            continue;
        }

        let path = find_in_path(shell, &cmd.argv[0]).ok_or_else(|| ShellError::CommandNotFound(cmd.argv[0].clone()))?;
        let mut command = StdCommand::new(&path);
        command.args(&expand_argv(shell, &cmd.argv)[1..])
            .current_dir(&shell.cwd)
            .envs(&shell.env);

        if !is_first {
            if let Some(stdout) = prev_stdout.take() { command.stdin(Stdio::from(stdout)); }
        }
        if !is_last { command.stdout(Stdio::piped()); }

        let mut child = command.spawn().map_err(ShellError::IoError)?;
        prev_stdout = child.stdout.take();
        children.push(child);
    }

    let mut last_code = 0i32;
    for mut child in children {
        let status = child.wait().map_err(ShellError::IoError)?;
        last_code = status.code().unwrap_or(-1);
    }
    Ok(last_code)
}

fn expand_argv(shell: &Shell, argv: &[String]) -> Vec<String> {
    argv.iter().map(|arg| expand_arg(shell, arg)).collect()
}

fn expand_arg(shell: &Shell, arg: &str) -> String {
    if arg.starts_with('~') {
        if let Some(home) = shell.env.get("HOME") {
            return if arg.len() == 1 { home.clone() } else { format!("{}{}", home, &arg[1..]) };
        }
    }
    let mut result = String::with_capacity(arg.len());
    let mut chars = arg.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '$' {
            let mut var_name = String::new();
            while let Some(&next_ch) = chars.peek() {
                if next_ch.is_alphanumeric() || next_ch == '_' { var_name.push(next_ch); chars.next(); }
                else { break; }
            }
            if let Some(val) = shell.env.get(&var_name) { result.push_str(val); }
        } else { result.push(ch); }
    }
    result
}
