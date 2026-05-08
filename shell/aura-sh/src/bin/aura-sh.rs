use std::io::{self, BufRead, IsTerminal, Write};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    let args: Vec<String> = std::env::args().collect();

    if args.len() >= 3 && args[1] == "-c" {
        let mut shell = aura_sh::Shell::new();
        let cmd = args[2..].join(" ");
        match shell.run_line(&cmd) {
            Ok(code) => std::process::exit(code),
            Err(aura_sh::ShellError::Exit(code)) => std::process::exit(code),
            Err(e) => { eprintln!("aura-sh: {}", e); std::process::exit(1); }
        }
    }

    if args.len() >= 2 && !args[1].starts_with('-') {
        let path = &args[1];
        let script = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => { eprintln!("aura-sh: cannot read {}: {}", path, e); std::process::exit(1); }
        };
        let mut shell = aura_sh::Shell::new();
        let mut last_code = 0;
        for line in script.lines() {
            if aura_bus::signals::shutdown_requested() { break; }
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') { continue; }
            match shell.run_line(trimmed) {
                Ok(code) => last_code = code,
                Err(aura_sh::ShellError::Exit(code)) => { last_code = code; break; }
                Err(e) => { eprintln!("aura-sh: {}", e); last_code = 1; }
            }
        }
        std::process::exit(last_code);
    }

    let is_tty = io::stdin().is_terminal() && io::stdout().is_terminal();
    if is_tty {
        run_interactive();
    } else {
        run_pipe();
    }
}

fn run_interactive() {
    let mut shell = aura_sh::Shell::new();
    let mut nl = aura_sh::nl::NlTranslator::new(shell.cwd.clone());
    let mut bus = aura_bus::client::OptionalBusClient::connect("aura-sh");
    bus.subscribe("shell.nl_suggestion");

    let prompt = std::env::var("AURA_SH_PROMPT").unwrap_or_else(|_| "aura> ".into());
    loop {
        if aura_bus::signals::shutdown_requested() { break; }

        // Drain any pending bus messages (e.g. external NL suggestions)
        for msg in bus.drain() {
            if msg.topic.as_deref() == Some("shell.nl_suggestion") {
                if let Some(ref payload) = msg.payload {
                    if let (Some(query), Some(cmd)) = (
                        payload.get("query").and_then(|v| v.as_str()),
                        payload.get("command").and_then(|v| v.as_str()),
                    ) {
                        println!("[nl suggestion] '{}' → {}", query, cmd);
                    }
                }
            }
        }

        print!("{}", prompt);
        io::stdout().flush().unwrap();
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }

        let trimmed = line.trim();
        if trimmed.is_empty() { continue; }

        // Natural-language mode trigger: // <query>
        if let Some(nl_query) = trimmed.strip_prefix("//") {
            let nl_query = nl_query.trim();
            if nl_query.is_empty() {
                println!("Usage: // <natural language query>");
                continue;
            }

            // Publish the NL query to the bus
            bus.publish(
                "shell.nl_query",
                serde_json::json!({
                    "query": nl_query,
                    "cwd": shell.cwd.to_string_lossy(),
                }),
            );

            match nl.translate(nl_query) {
                aura_sh::nl::TranslationResult::Command(cmd) => {
                    println!("[nl] → {}", cmd);
                    bus.publish(
                        "shell.nl_query",
                        serde_json::json!({
                            "query": nl_query,
                            "translated": &cmd,
                            "cwd": shell.cwd.to_string_lossy(),
                        }),
                    );
                    nl.push_recent(cmd.clone());
                    match shell.run_line(&cmd) {
                        Ok(_) => {}
                        Err(aura_sh::ShellError::Exit(code)) => std::process::exit(code),
                        Err(e) => eprintln!("aura-sh: {}", e),
                    }
                    // Sync cwd in case cd changed it
                    nl.set_cwd(shell.cwd.clone());
                }
                aura_sh::nl::TranslationResult::Clarification(suggestion) => {
                    print!("{} [y/N] ", suggestion);
                    io::stdout().flush().unwrap();
                    let mut confirm = String::new();
                    if io::stdin().read_line(&mut confirm).is_ok() {
                        let c = confirm.trim().to_lowercase();
                        if c == "y" || c == "yes" {
                            // Extract command from clarification if possible
                            let cmd = suggestion
                                .split("Did you mean: ")
                                .nth(1)
                                .unwrap_or(&suggestion)
                                .trim()
                                .trim_end_matches('?')
                                .to_string();
                            println!("[nl] → {}", cmd);
                            nl.push_recent(cmd.clone());
                            match shell.run_line(&cmd) {
                                Ok(_) => {}
                                Err(aura_sh::ShellError::Exit(code)) => std::process::exit(code),
                                Err(e) => eprintln!("aura-sh: {}", e),
                            }
                            nl.set_cwd(shell.cwd.clone());
                        } else {
                            println!("Cancelled.");
                        }
                    }
                }
                aura_sh::nl::TranslationResult::Unknown => {
                    println!("I don't know how to do that.");
                    println!("Try one of these:");
                    for pat in nl.known_patterns().iter().take(8) {
                        println!("  // {}", pat);
                    }
                }
            }
            continue;
        }

        // Normal shell execution
        nl.push_recent(trimmed.to_string());
        match shell.run_line(&line) {
            Ok(_) => {}
            Err(aura_sh::ShellError::Exit(code)) => std::process::exit(code),
            Err(e) => eprintln!("aura-sh: {}", e),
        }
        // Sync cwd in case cd changed it
        nl.set_cwd(shell.cwd.clone());
    }
}

fn run_pipe() {
    let mut shell = aura_sh::Shell::new();
    let stdin = io::stdin();
    let mut last_code = 0;
    for line in stdin.lock().lines() {
        if aura_bus::signals::shutdown_requested() { break; }
        match line {
            Ok(line) => {
                match shell.run_line(&line) {
                    Ok(code) => last_code = code,
                    Err(aura_sh::ShellError::Exit(code)) => { last_code = code; break; }
                    Err(e) => { eprintln!("aura-sh: {}", e); last_code = 1; }
                }
            }
            Err(_) => break,
        }
    }
    std::process::exit(last_code);
}
