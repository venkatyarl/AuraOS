//! AuraOS Settings App — CLI / TUI entry point
//!
//! Phase 1: Command-line settings manager with bus integration.
//! Phase 4: GUI surface with live preview.

use aura_apps_settings::{SettingKey, SettingValue, SettingsStore, default_settings};
use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use crossterm::{
    ExecutableCommand,
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind},
    queue,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};
use std::io::{self, IsTerminal, Write};
use std::time::Duration;

const CATEGORIES: &[&str] = &["Display", "Audio", "Network", "Users", "Privacy"];

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    let mut store = SettingsStore::system().unwrap_or_else(|_| {
        log::warn!("Could not load system settings, using defaults");
        let mut s = SettingsStore::load("/tmp/aura-settings-fallback.json").unwrap();
        for (k, v) in default_settings() {
            let _ = s.set(k, v);
        }
        s
    });

    let mut bus = OptionalBusClient::connect("aura-settings");
    bus.subscribe("settings.get");
    bus.subscribe("settings.set");
    bus.subscribe("settings.list");

    let mode = std::env::var("AURA_SETTINGS_MODE").unwrap_or_default();
    let has_tty = io::stdout().is_terminal();
    let headless = match mode.as_str() {
        "headless" => true,
        "gui" => false,
        _ => !has_tty,
    };

    let args: Vec<String> = std::env::args().collect();
    if !headless && args.len() > 1 {
        run_cli(&args, &mut store, &mut bus);
        return;
    }

    if headless {
        run_headless(store, bus);
    } else {
        run_tui(store, bus);
    }
}

fn run_cli(args: &[String], store: &mut SettingsStore, bus: &mut OptionalBusClient) {
    match args[1].as_str() {
        "list" | "ls" => {
            println!("AuraOS Settings — Current Values\n");
            for (key, value) in default_settings() {
                let current = store.get(&key);
                let display = match current {
                    Some(v) => format!("{:?}", v),
                    None => format!("{:?} (default)", value),
                };
                println!("  {:<40} {}", format!("{:?}", key), display);
            }
        }
        "get" => {
            if args.len() < 3 {
                eprintln!("Usage: aura-settings get <key>");
                std::process::exit(1);
            }
            let key = parse_key(&args[2]);
            match store.get(&key) {
                Some(v) => println!("{:?}", v),
                None => {
                    eprintln!("Setting not found: {:?}", key);
                    std::process::exit(1);
                }
            }
        }
        "set" => {
            if args.len() < 4 {
                eprintln!("Usage: aura-settings set <key> <value>");
                std::process::exit(1);
            }
            let key = parse_key(&args[2]);
            let value = parse_value(&args[3]);
            match store.set(key.clone(), value.clone()) {
                Ok(_) => {
                    println!("Set {:?} = {:?}", key, value);
                    bus.publish(
                        "settings.changed",
                        serde_json::json!({
                            "key": key_name(&key),
                            "value": value,
                        }),
                    );
                }
                Err(e) => {
                    eprintln!("Failed to save setting: {e}");
                    std::process::exit(1);
                }
            }
        }
        "reset" => {
            if args.len() < 3 {
                eprintln!("Usage: aura-settings reset <key>");
                std::process::exit(1);
            }
            let key = parse_key(&args[2]);
            let defaults: std::collections::HashMap<_, _> =
                default_settings().into_iter().collect();
            if let Some(default) = defaults.get(&key) {
                match store.set(key.clone(), default.clone()) {
                    Ok(_) => {
                        println!("Reset {:?} to default", key);
                        bus.publish(
                            "settings.changed",
                            serde_json::json!({
                                "key": key_name(&key),
                                "value": default,
                            }),
                        );
                    }
                    Err(e) => {
                        eprintln!("Failed to reset setting: {e}");
                        std::process::exit(1);
                    }
                }
            } else {
                eprintln!("No default for {:?}", key);
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            print_help();
            std::process::exit(1);
        }
    }
}

fn print_help() {
    println!("AuraOS Settings — System configuration manager");
    println!("Usage: aura-settings <COMMAND> [ARGS]");
    println!();
    println!("Commands:");
    println!("  list              Show all settings and their values");
    println!("  get <key>         Get a specific setting value");
    println!("  set <key> <val>   Set a setting (bool: true/false, number, string)");
    println!("  reset <key>       Reset a setting to its default");
    println!();
    println!("Examples:");
    println!("  aura-settings get DisplayBrightness");
    println!("  aura-settings set DisplayTheme \"aura-light\"");
    println!("  aura-settings set CompanionEnabled true");
}

fn run_headless(mut store: SettingsStore, mut bus: OptionalBusClient) {
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-settings] SIGTERM received — shutting down");
            break;
        }
        process_bus(&mut store, &mut bus);
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn run_tui(mut store: SettingsStore, mut bus: OptionalBusClient) {
    let mut stdout = io::stdout();
    let mut state = TuiState {
        category: 0,
        selected: 0,
    };

    enable_raw_mode().ok();
    stdout.execute(Hide).ok();

    let mut dirty = true;

    let result = loop {
        if aura_bus::signals::shutdown_requested() {
            break Ok(());
        }

        process_bus(&mut store, &mut bus);

        if event::poll(Duration::from_millis(50)).unwrap_or(false) {
            match event::read() {
                Ok(Event::Key(key)) => {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Left => {
                                if state.category > 0 {
                                    state.category -= 1;
                                    state.selected = 0;
                                    dirty = true;
                                }
                            }
                            KeyCode::Right => {
                                if state.category + 1 < CATEGORIES.len() {
                                    state.category += 1;
                                    state.selected = 0;
                                    dirty = true;
                                }
                            }
                            KeyCode::Up => {
                                if state.selected > 0 {
                                    state.selected -= 1;
                                    dirty = true;
                                }
                            }
                            KeyCode::Down => {
                                let count = if state.category == 3 {
                                    list_users().len()
                                } else {
                                    category_keys(state.category).len()
                                };
                                if state.selected + 1 < count {
                                    state.selected += 1;
                                    dirty = true;
                                }
                            }
                            KeyCode::Enter => {
                                if state.category != 3 {
                                    let keys = category_keys(state.category);
                                    if let Some(key) = keys.get(state.selected) {
                                        let new_val = if let Some(current) = store.get(key).cloned()
                                        {
                                            match current {
                                                SettingValue::Bool(b) => {
                                                    Some(SettingValue::Bool(!b))
                                                }
                                                _ => match prompt_value(&mut stdout, "New value") {
                                                    Ok(Some(input)) => Some(parse_value(&input)),
                                                    _ => None,
                                                },
                                            }
                                        } else {
                                            match prompt_value(&mut stdout, "New value") {
                                                Ok(Some(input)) => Some(parse_value(&input)),
                                                _ => None,
                                            }
                                        };
                                        if let Some(new_val) = new_val {
                                            if store.set(key.clone(), new_val.clone()).is_ok() {
                                                bus.publish(
                                                    "settings.changed",
                                                    serde_json::json!({
                                                        "key": key_name(key),
                                                        "value": new_val,
                                                    }),
                                                );
                                            }
                                            dirty = true;
                                        }
                                    }
                                }
                            }
                            KeyCode::Char('q') => break Ok(()),
                            _ => {}
                        }
                    }
                }
                Ok(Event::Resize(_, _)) => dirty = true,
                _ => {}
            }
        }

        if dirty {
            if let Err(e) = draw(&mut stdout, &store, &state) {
                log::error!("Draw error: {}", e);
                break Err(e);
            }
            dirty = false;
        }
    };

    stdout.execute(Show).ok();
    disable_raw_mode().ok();

    if let Err(e) = result {
        log::error!("[aura-settings] TUI error: {}", e);
    }
}

struct TuiState {
    category: usize,
    selected: usize,
}

fn compute_scroll(selected: usize, total: usize, visible: usize) -> usize {
    if total <= visible {
        0
    } else {
        selected
            .saturating_sub(visible / 2)
            .min(total.saturating_sub(visible))
    }
}

fn draw(stdout: &mut io::Stdout, store: &SettingsStore, state: &TuiState) -> io::Result<()> {
    let (cols, rows) = crossterm::terminal::size().unwrap_or((80, 24));
    let header_rows = 2usize;
    let footer_rows = 2usize;
    let list_rows = (rows as usize).saturating_sub(header_rows + footer_rows);

    queue!(stdout, Clear(ClearType::All), MoveTo(0, 0))?;

    let mut tabs = String::new();
    for (i, cat) in CATEGORIES.iter().enumerate() {
        if i == state.category {
            tabs.push_str(&format!("[{}] ", cat));
        } else {
            tabs.push_str(&format!(" {}  ", cat));
        }
    }
    queue!(stdout, Print(format!("{}\r\n", tabs)))?;
    queue!(stdout, Print(format!("{:-<width$}\r\n", "", width = cols as usize)))?;

    if state.category == 3 {
        let users = list_users();
        let scroll = compute_scroll(state.selected, users.len(), list_rows);
        for (i, (name, is_current)) in users.iter().enumerate().skip(scroll).take(list_rows) {
            let marker = if i == state.selected { "> " } else { "  " };
            let current = if *is_current { " (current)" } else { "" };
            queue!(stdout, Print(format!("{}{}{}\r\n", marker, name, current)))?;
        }
    } else {
        let keys = category_keys(state.category);
        let scroll = compute_scroll(state.selected, keys.len(), list_rows);
        for (i, key) in keys.iter().enumerate().skip(scroll).take(list_rows) {
            let marker = if i == state.selected { "> " } else { "  " };
            let name = key_name(key);
            let value = match store.get(key) {
                Some(v) => format!("{:?}", v),
                None => "(unset)".to_string(),
            };
            let line = format!("{}{:<30} {}\r\n", marker, name, value);
            queue!(stdout, Print(&line))?;
        }
    }

    let footer_y = rows.saturating_sub(footer_rows as u16);
    queue!(stdout, MoveTo(0, footer_y))?;
    queue!(stdout, Print(
        "  ←/→ category | ↑/↓ select | Enter edit | q quit\r\n",
    ))?;

    stdout.flush()?;
    Ok(())
}

fn prompt_value(stdout: &mut io::Stdout, label: &str) -> io::Result<Option<String>> {
    disable_raw_mode()?;
    stdout.execute(Show)?;
    let (_cols, rows) = crossterm::terminal::size().unwrap_or((80, 24));
    queue!(stdout, MoveTo(0, rows - 1), Clear(ClearType::CurrentLine))?;
    stdout.flush()?;
    print!("{}: ", label);
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    enable_raw_mode()?;
    stdout.execute(Hide)?;
    let trimmed = input.trim();
    if trimmed.is_empty() {
        Ok(None)
    } else {
        Ok(Some(trimmed.to_string()))
    }
}

fn list_users() -> Vec<(String, bool)> {
    let current = std::env::var("USER").unwrap_or_default();
    std::fs::read_to_string("/etc/passwd")
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let parts: Vec<_> = line.split(':').collect();
            if parts.len() >= 7 {
                let uid: u32 = parts[2].parse().ok()?;
                let shell = parts[6];
                if uid >= 1000 && !shell.contains("false") && !shell.contains("nologin") {
                    let name = parts[0].to_string();
                    let is_current = name == current;
                    Some((name, is_current))
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect()
}

fn category_keys(cat: usize) -> Vec<SettingKey> {
    match cat {
        0 => vec![
            SettingKey::DisplayBrightness,
            SettingKey::DisplayResolution,
            SettingKey::DisplayTheme,
            SettingKey::DisplayScaleFactor,
            SettingKey::DisplayNightMode,
        ],
        1 => vec![
            SettingKey::Custom("AudioOutputVolume".into()),
            SettingKey::Custom("AudioInputVolume".into()),
            SettingKey::Custom("AudioMute".into()),
            SettingKey::Custom("AudioDevice".into()),
        ],
        2 => vec![
            SettingKey::Custom("NetworkWiFiEnabled".into()),
            SettingKey::Custom("NetworkWiFiSSID".into()),
            SettingKey::Custom("NetworkDNS".into()),
        ],
        4 => vec![
            SettingKey::PrivacyBiometricEnabled,
            SettingKey::PrivacyDefaultTrustTier,
            SettingKey::PrivacyShareUsageData,
            SettingKey::PrivacyScreenLockTimeout,
            SettingKey::Custom("NotificationsDoNotDisturb".into()),
        ],
        _ => vec![],
    }
}

fn key_name(key: &SettingKey) -> String {
    match key {
        SettingKey::Custom(s) => s.clone(),
        _ => format!("{:?}", key),
    }
}

fn parse_key(s: &str) -> SettingKey {
    match s {
        "DisplayBrightness" => SettingKey::DisplayBrightness,
        "DisplayResolution" => SettingKey::DisplayResolution,
        "DisplayTheme" => SettingKey::DisplayTheme,
        "DisplayScaleFactor" => SettingKey::DisplayScaleFactor,
        "DisplayNightMode" => SettingKey::DisplayNightMode,
        "PrivacyBiometricEnabled" => SettingKey::PrivacyBiometricEnabled,
        "PrivacyDefaultTrustTier" => SettingKey::PrivacyDefaultTrustTier,
        "PrivacyShareUsageData" => SettingKey::PrivacyShareUsageData,
        "PrivacyScreenLockTimeout" => SettingKey::PrivacyScreenLockTimeout,
        "FabricEnabled" => SettingKey::FabricEnabled,
        "FabricAutoConnectHubs" => SettingKey::FabricAutoConnectHubs,
        "FabricTrustedHubs" => SettingKey::FabricTrustedHubs,
        "FabricOffloadThreshold" => SettingKey::FabricOffloadThreshold,
        "CompanionEnabled" => SettingKey::CompanionEnabled,
        "CompanionWakeWord" => SettingKey::CompanionWakeWord,
        "CompanionVoice" => SettingKey::CompanionVoice,
        "CompanionResponseStyle" => SettingKey::CompanionResponseStyle,
        "CompanionPreferredModel" => SettingKey::CompanionPreferredModel,
        "AccessibilityFontSize" => SettingKey::AccessibilityFontSize,
        "AccessibilityHighContrast" => SettingKey::AccessibilityHighContrast,
        "AccessibilityReduceMotion" => SettingKey::AccessibilityReduceMotion,
        "AccessibilityTtsSpeed" => SettingKey::AccessibilityTtsSpeed,
        other => SettingKey::Custom(other.into()),
    }
}

fn parse_value(s: &str) -> SettingValue {
    if let Ok(b) = s.parse::<bool>() {
        return SettingValue::Bool(b);
    }
    if let Ok(i) = s.parse::<i64>() {
        return SettingValue::Int(i);
    }
    if let Ok(f) = s.parse::<f64>() {
        return SettingValue::Float(f);
    }
    SettingValue::String(s.trim_matches('"').to_string())
}

fn process_bus(store: &mut SettingsStore, bus: &mut OptionalBusClient) {
    for msg in bus.drain() {
        if msg.op != BusOp::Event && msg.op != BusOp::Req {
            continue;
        }
        match msg.topic.as_deref() {
            Some("settings.get") => {
                if let Some(ref payload) = msg.payload {
                    if let Some(key_str) = payload.get("key").and_then(|v| v.as_str()) {
                        let key = parse_key(key_str);
                        let value = store.get(&key).cloned();
                        bus.publish(
                            "settings.value",
                            serde_json::json!({
                                "key": key_str,
                                "value": value,
                            }),
                        );
                    }
                }
            }
            Some("settings.set") => {
                if let Some(ref payload) = msg.payload {
                    if let (Some(key_str), Some(val)) = (
                        payload.get("key").and_then(|v| v.as_str()),
                        payload.get("value"),
                    ) {
                        let key = parse_key(key_str);
                        if let Ok(value) = serde_json::from_value::<SettingValue>(val.clone()) {
                            if store.set(key, value.clone()).is_ok() {
                                bus.publish(
                                    "settings.changed",
                                    serde_json::json!({
                                        "key": key_str,
                                        "value": value,
                                    }),
                                );
                            }
                        }
                    }
                }
            }
            Some("settings.list") => {
                let prefix = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("prefix").and_then(|v| v.as_str()));
                let items: Vec<_> = store
                    .list_all()
                    .into_iter()
                    .filter(|(k, _)| prefix.map_or(true, |p| k.starts_with(p)))
                    .map(|(k, v)| (k, v.clone()))
                    .collect();
                bus.publish(
                    "settings.list_result",
                    serde_json::json!({
                        "settings": items,
                    }),
                );
            }
            _ => {}
        }
    }
}
