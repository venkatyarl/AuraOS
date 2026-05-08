//! AuraOS Files App — CLI / TUI entry point
//!
//! Phase 1: Command-line file browser with bus integration.
//! Phase 4: GPU-accelerated surface with semantic browsing.

use aura_apps_files::FileBrowser;
use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use crossterm::{
    ExecutableCommand,
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind, MouseButton, MouseEventKind},
    queue,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};
use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    let mut path = std::env::var("AURA_FILES_HOME")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| "/".into());
    let mut search = None;

    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--path" | "-p" => {
                if i + 1 < args.len() {
                    path = args[i + 1].clone();
                    i += 1;
                }
            }
            "--search" | "-s" => {
                if i + 1 < args.len() {
                    search = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--help" | "-h" => {
                println!("AuraOS Files — Semantic file browser");
                println!("Usage: aura-files [OPTIONS]");
                println!();
                println!("Options:");
                println!(
                    "  -p, --path <DIR>     Start at directory (default: $AURA_FILES_HOME or $HOME)"
                );
                println!("  -s, --search <QUERY> Search with optional filters");
                println!("  -h, --help           Show this help");
                return;
            }
            _ => {}
        }
        i += 1;
    }

    let mut browser = FileBrowser::at(&path);
    if let Some(q) = search {
        browser.state.search = Some(q);
    }

    let mut bus = OptionalBusClient::connect("aura-files");
    bus.subscribe("files.navigate");
    bus.subscribe("files.select");
    bus.subscribe("files.search");

    let has_tty = io::stdout().is_terminal();

    if !has_tty {
        run_headless(browser, bus);
    } else {
        run_tui(browser, bus);
    }
}

fn run_headless(mut browser: FileBrowser, mut bus: OptionalBusClient) {
    let mut selected: usize = 0;
    bus.publish(
        "files.current_dir",
        serde_json::json!({
            "path": browser.state.current_path.display().to_string(),
        }),
    );

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-files] SIGTERM received — shutting down");
            break;
        }
        process_bus(&mut browser, &mut selected, &mut bus);
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn run_tui(mut browser: FileBrowser, mut bus: OptionalBusClient) {
    let mut stdout = io::stdout();
    let mut selected: usize = 0;
    let mut last_click: Option<(Instant, (u16, u16))> = None;

    enable_raw_mode().ok();
    stdout.execute(Hide).ok();
    stdout.execute(crossterm::event::EnableMouseCapture).ok();

    bus.publish(
        "files.current_dir",
        serde_json::json!({
            "path": browser.state.current_path.display().to_string(),
        }),
    );

    let mut dirty = true;

    let result = loop {
        if aura_bus::signals::shutdown_requested() {
            break Ok(());
        }

        process_bus(&mut browser, &mut selected, &mut bus);

        if event::poll(Duration::from_millis(50)).unwrap_or(false) {
            match event::read() {
                Ok(Event::Key(key)) => {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Up | KeyCode::Char('k') => {
                                if selected > 0 {
                                    selected -= 1;
                                    dirty = true;
                                }
                            }
                            KeyCode::Down | KeyCode::Char('j') => {
                                let entries = browser.list_current();
                                if selected + 1 < entries.len() {
                                    selected += 1;
                                    dirty = true;
                                }
                            }
                            KeyCode::Enter => {
                                let entries = browser.list_current();
                                if let Some(entry) = entries.get(selected) {
                                    if entry.is_dir {
                                        browser.state.navigate_to(entry.path.clone());
                                        selected = 0;
                                        bus.publish("files.current_dir", serde_json::json!({
                                            "path": browser.state.current_path.display().to_string(),
                                        }));
                                    } else {
                                        bus.publish(
                                            "files.opened",
                                            serde_json::json!({
                                                "path": entry.path.display().to_string(),
                                                "name": entry.name,
                                            }),
                                        );
                                    }
                                    dirty = true;
                                }
                            }
                            KeyCode::Backspace | KeyCode::Left => {
                                if browser.state.go_back() {
                                    selected = 0;
                                    bus.publish("files.current_dir", serde_json::json!({
                                        "path": browser.state.current_path.display().to_string(),
                                    }));
                                    dirty = true;
                                }
                            }
                            KeyCode::Char('q') => break Ok(()),
                            _ => {}
                        }
                    }
                }
                Ok(Event::Mouse(me)) => {
                    if me.kind == MouseEventKind::Down(MouseButton::Left) {
                        let (_cols, rows) = crossterm::terminal::size().unwrap_or((80, 24));
                        let header_rows = 3usize;
                        let footer_rows = 2usize;
                        let list_rows = (rows as usize).saturating_sub(header_rows + footer_rows);
                        let entries = browser.list_current();
                        let scroll = compute_scroll(selected, entries.len(), list_rows);
                        let idx = (me.row as usize).saturating_sub(header_rows) + scroll;
                        if idx < entries.len() {
                            selected = idx;
                            dirty = true;
                            let pos = (me.column, me.row);
                            let is_double = last_click.map_or(false, |(t, p)| {
                                t.elapsed() < Duration::from_millis(300) && p == pos
                            });
                            if is_double {
                                let entry = &entries[selected];
                                if entry.is_dir {
                                    browser.state.navigate_to(entry.path.clone());
                                    selected = 0;
                                    bus.publish("files.current_dir", serde_json::json!({
                                        "path": browser.state.current_path.display().to_string(),
                                    }));
                                } else {
                                    bus.publish(
                                        "files.opened",
                                        serde_json::json!({
                                            "path": entry.path.display().to_string(),
                                            "name": entry.name,
                                        }),
                                    );
                                }
                                dirty = true;
                            }
                            last_click = Some((Instant::now(), pos));
                        }
                    }
                }
                Ok(Event::Resize(_, _)) => dirty = true,
                _ => {}
            }
        }

        if dirty {
            if let Err(e) = draw(&mut stdout, &browser, selected) {
                log::error!("Draw error: {}", e);
                break Err(e);
            }
            dirty = false;
        }
    };

    stdout.execute(crossterm::event::DisableMouseCapture).ok();
    stdout.execute(Show).ok();
    disable_raw_mode().ok();

    if let Err(e) = result {
        log::error!("[aura-files] TUI error: {}", e);
    }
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

fn draw(stdout: &mut io::Stdout, browser: &FileBrowser, selected: usize) -> io::Result<()> {
    let (cols, rows) = crossterm::terminal::size().unwrap_or((80, 24));
    let header_rows = 3usize;
    let footer_rows = 2usize;
    let list_rows = (rows as usize).saturating_sub(header_rows + footer_rows);

    let entries = browser.list_current();
    let scroll = compute_scroll(selected, entries.len(), list_rows);

    queue!(stdout, Clear(ClearType::All), MoveTo(0, 0))?;

    let header = format!(
        "AuraOS Files — {}\r\n",
        browser.state.current_path.display()
    );
    queue!(stdout, Print(&header))?;
    queue!(stdout, Print(format!("{:-<width$}\r\n", "", width = cols as usize)))?;
    queue!(stdout, Print(
        "  Name                         Size       Modified\r\n",
    ))?;

    let _end = (scroll + list_rows).min(entries.len());
    for (i, entry) in entries.iter().enumerate().skip(scroll).take(list_rows) {
        let marker = if i == selected { "> " } else { "  " };
        let size = if entry.is_dir {
            "<dir>".to_string()
        } else {
            format_size(entry.size_bytes)
        };
        let modified = entry
            .modified
            .map(|ts| {
                chrono::DateTime::from_timestamp(ts as i64, 0)
                    .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_else(|| "?".into())
            })
            .unwrap_or_else(|| "-".into());
        let icon = if entry.is_dir { "📁" } else { "📄" };
        let name = if entry.name.len() > 28 {
            &entry.name[..28]
        } else {
            &entry.name
        };
        let line = format!(
            "{}{} {:<28} {:>10}  {}\r\n",
            marker, icon, name, size, modified
        );
        queue!(stdout, Print(line))?;
    }

    let footer_y = rows.saturating_sub(footer_rows as u16);
    queue!(stdout, MoveTo(0, footer_y))?;
    let footer = format!(
        "  {} items | ↑/↓ navigate | Enter open | ← back | q quit\r\n",
        entries.len()
    );
    queue!(stdout, Print(footer))?;

    stdout.flush()?;
    Ok(())
}

fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "K", "M", "G", "T"];
    if bytes == 0 {
        return "0 B".into();
    }
    let exp = (bytes as f64).log(1024.0).min(UNITS.len() as f64 - 1.0) as usize;
    let val = bytes as f64 / 1024f64.powi(exp as i32);
    if exp == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else {
        format!("{:.1} {}", val, UNITS[exp])
    }
}

fn process_bus(browser: &mut FileBrowser, selected: &mut usize, bus: &mut OptionalBusClient) {
    for msg in bus.drain() {
        if msg.op != BusOp::Event && msg.op != BusOp::Req {
            continue;
        }
        match msg.topic.as_deref() {
            Some("files.navigate") => {
                if let Some(ref payload) = msg.payload {
                    if let Some(p) = payload.get("path").and_then(|v| v.as_str()) {
                        browser.state.navigate_to(std::path::PathBuf::from(p));
                        *selected = 0;
                        bus.publish(
                            "files.current_dir",
                            serde_json::json!({
                                "path": browser.state.current_path.display().to_string(),
                            }),
                        );
                    }
                }
            }
            Some("files.select") => {
                if let Some(ref payload) = msg.payload {
                    if let Some(idx) = payload.get("index").and_then(|v| v.as_u64()) {
                        let entries = browser.list_current();
                        if (idx as usize) < entries.len() {
                            *selected = idx as usize;
                            bus.publish(
                                "files.selection_changed",
                                serde_json::json!({
                                    "index": *selected,
                                    "name": entries[*selected].name,
                                }),
                            );
                        }
                    }
                }
            }
            Some("files.search") => {
                if let Some(ref payload) = msg.payload {
                    if let Some(q) = payload.get("query").and_then(|v| v.as_str()) {
                        browser.state.search = Some(q.to_string());
                        *selected = 0;
                        bus.publish(
                            "files.current_dir",
                            serde_json::json!({
                                "path": browser.state.current_path.display().to_string(),
                                "search": q,
                            }),
                        );
                    }
                }
            }
            _ => {}
        }
    }
}
