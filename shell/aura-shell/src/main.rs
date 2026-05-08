//! AuraOS Shell — The visual face of the AI-native operating system
//!
//! A fullscreen, GPU-accelerated shell that replaces the traditional desktop.
//! Phase 4: Surface management — apps launch as cards inside the shell.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::{WindowEvent, ElementState, KeyEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

mod renderer;
mod text;
mod surface;

use renderer::Renderer;
use surface::{SurfaceManager, parse_app_command};

/// Time uniform sent to shaders each frame
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TimeUniform {
    time: f32,
    resolution_x: f32,
    resolution_y: f32,
    mouse_x: f32,
    mouse_y: f32,
    companion_state: f32, // 0=idle, 1=listening, 2=thinking, 3=acting
    _pad: [f32; 2],
}

/// Companion state for visual feedback
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanionState {
    Idle = 0,
    Listening = 1,
    Thinking = 2,
    Acting = 3,
}

/// Status bar state rendered at the top of the screen
#[derive(Debug, Clone, Default)]
pub struct StatusBarState {
    pub active_app: String,
    pub time: String,
    pub network_online: bool,
    pub battery_percent: Option<u8>,
    pub user_name: String,
    pub theme: String,
    pub show_status_bar: bool,
    pub wake_word_active: bool,
}

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Shell v0.4 — Surface Management");
    println!("========================================");

    let event_loop = EventLoop::new().expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = ShellApp::new();
    event_loop.run_app(&mut app).expect("Event loop failed");
}

struct ShellApp {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    start_time: Instant,
    mouse_pos: (f32, f32),
    typed_text: String,
    response_text: Arc<Mutex<String>>,
    companion_state: Arc<AtomicU8>,
    status_bar: Arc<Mutex<StatusBarState>>,
    bus_tx: std::sync::mpsc::Sender<(String, serde_json::Value)>,
    surface_manager: SurfaceManager,
}

impl ShellApp {
    fn new() -> Self {
        let theme = std::env::var("AURA_SHELL_THEME").unwrap_or_else(|_| "aura-dark".to_string());
        let show_status_bar = std::env::var("AURA_SHELL_STATUS_BAR")
            .ok()
            .map(|s| s == "true" || s == "1")
            .unwrap_or(true);

        let companion_state = Arc::new(AtomicU8::new(CompanionState::Idle as u8));
        let response_text = Arc::new(Mutex::new(String::new()));
        let status_bar = Arc::new(Mutex::new(StatusBarState {
            theme: theme.clone(),
            show_status_bar,
            ..Default::default()
        }));

        let (bus_tx, bus_rx) = std::sync::mpsc::channel::<(String, serde_json::Value)>();

        let state_clone = companion_state.clone();
        let response_clone = response_text.clone();
        let status_clone = status_bar.clone();
        std::thread::spawn(move || {
            let mut bus = aura_bus::client::OptionalBusClient::connect("aura-shell");
            // Companion subscriptions
            bus.subscribe("companion.listening");
            bus.subscribe("companion.thinking");
            bus.subscribe("companion.acting");
            bus.subscribe("companion.idle");
            bus.subscribe("action.completed");
            bus.subscribe("action.failed");
            bus.subscribe("companion.response");
            // Status bar subscriptions
            bus.subscribe("user.switched");
            bus.subscribe("user.recognized");
            bus.subscribe("network.online");
            bus.subscribe("network.offline");
            bus.subscribe("audio.wake_word");
            bus.subscribe("battery.changed");
            bus.subscribe("time.tick");

            loop {
                while let Ok((topic, payload)) = bus_rx.try_recv() {
                    bus.publish(&topic, payload);
                }

                for msg in bus.drain() {
                    if let (Some(topic), Some(payload)) = (msg.topic, msg.payload) {
                        match topic.as_str() {
                            "companion.listening" => {
                                state_clone.store(CompanionState::Listening as u8, Ordering::Relaxed);
                            }
                            "companion.thinking" => {
                                state_clone.store(CompanionState::Thinking as u8, Ordering::Relaxed);
                            }
                            "companion.acting" => {
                                state_clone.store(CompanionState::Acting as u8, Ordering::Relaxed);
                            }
                            "companion.idle" | "action.completed" | "action.failed" => {
                                state_clone.store(CompanionState::Idle as u8, Ordering::Relaxed);
                            }
                            "companion.response" => {
                                if let Some(text) = payload["text"].as_str() {
                                    let mut resp = response_clone.lock().unwrap();
                                    *resp = text.to_string();
                                }
                            }
                            "user.switched" => {
                                let mut sb = status_clone.lock().unwrap();
                                if let Some(user) = payload["user"].as_str() {
                                    sb.user_name = user.to_string();
                                }
                                if let Some(theme) = payload["theme"].as_str() {
                                    sb.theme = theme.to_string();
                                }
                                log::info!("[shell] User switched: {}", sb.user_name);
                            }
                            "user.recognized" => {
                                let mut sb = status_clone.lock().unwrap();
                                if let Some(name) = payload["name"].as_str() {
                                    sb.user_name = name.to_string();
                                }
                                log::info!("[shell] User recognized: {}", sb.user_name);
                            }
                            "network.online" => {
                                let mut sb = status_clone.lock().unwrap();
                                sb.network_online = true;
                            }
                            "network.offline" => {
                                let mut sb = status_clone.lock().unwrap();
                                sb.network_online = false;
                            }
                            "audio.wake_word" => {
                                let mut sb = status_clone.lock().unwrap();
                                sb.wake_word_active = payload["active"].as_bool().unwrap_or(true);
                                log::info!("[shell] Wake word detected");
                            }
                            "battery.changed" => {
                                let mut sb = status_clone.lock().unwrap();
                                sb.battery_percent = payload["percent"].as_u64().map(|p| p.min(100) as u8);
                            }
                            "time.tick" => {
                                let mut sb = status_clone.lock().unwrap();
                                if let Some(time) = payload["time"].as_str() {
                                    sb.time = time.to_string();
                                }
                            }
                            _ => {}
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });

        Self {
            window: None,
            renderer: None,
            start_time: Instant::now(),
            mouse_pos: (0.5, 0.5),
            typed_text: String::new(),
            response_text,
            companion_state,
            status_bar,
            bus_tx,
            surface_manager: SurfaceManager::new(),
        }
    }

    fn submit_typed_text(&mut self) {
        if self.typed_text.is_empty() {
            return;
        }
        let text = self.typed_text.clone();
        println!("[SHELL] Submit: '{}'", text);

        // Check if it's an app command
        if let Some(app_id) = parse_app_command(&text) {
            if app_id == "__show_grid" {
                self.surface_manager.toggle_app_grid();
            } else if let Some(id) = self.surface_manager.launch_by_id(app_id) {
                println!("[SHELL] Launched surface {}", id);
                self.publish_focus_change();
            }
        } else {
            // Send to companion for natural language processing
            let _ = self.bus_tx.send((
                "shell.input".to_string(),
                serde_json::json!({ "text": text, "source": "shell" }),
            ));
        }

        self.typed_text.clear();
    }

    fn publish_focus_change(&self) {
        let focused = self.surface_manager.surfaces.iter().find(|s| s.focused).map(|s| s.title.clone());
        let _ = self.bus_tx.send((
            "shell.focused_app".to_string(),
            serde_json::json!({
                "app": focused.unwrap_or_default(),
            }),
        ));
    }

    fn publish_status(&self, state: &str) {
        let _ = self.bus_tx.send((
            "shell.status".to_string(),
            serde_json::json!({ "state": state }),
        ));
    }
}

impl ApplicationHandler for ShellApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window_attrs = Window::default_attributes()
                .with_title("AuraOS")
                .with_fullscreen(Some(winit::window::Fullscreen::Borderless(None)))
                .with_decorations(false)
                .with_transparent(true);

            let window = Arc::new(event_loop.create_window(window_attrs).expect("Failed to create window"));
            let renderer = pollster::block_on(Renderer::new(window.clone()));

            self.window = Some(window);
            self.renderer = Some(renderer);
            self.publish_status("ready");
            println!("  Window: fullscreen borderless");
            println!("  Renderer: wgpu + ambient shader + SDF shapes");
            println!("  Shortcuts:");
            println!("    Escape  — quit (or close app grid)");
            println!("    F1      — toggle app grid");
            println!("    Type 'apps' or app name, then Enter");
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                println!("AuraOS Shell shutting down.");
                self.publish_status("shutting_down");
                event_loop.exit();
            }

            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    state: ElementState::Pressed,
                    logical_key: Key::Named(NamedKey::Escape),
                    ..
                },
                ..
            } => {
                if self.surface_manager.app_grid_visible {
                    self.surface_manager.toggle_app_grid();
                } else {
                    println!("AuraOS Shell shutting down.");
                    self.publish_status("shutting_down");
                    event_loop.exit();
                }
            }

            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    state: ElementState::Pressed,
                    logical_key: Key::Named(NamedKey::Enter),
                    ..
                },
                ..
            } => {
                if self.surface_manager.app_grid_visible {
                    // Launch selected app from grid
                    let idx = self.surface_manager.selected_app_index;
                    if let Some(id) = self.surface_manager.launch_app(idx) {
                        println!("[SHELL] Launched surface {} from grid", id);
                        self.publish_focus_change();
                    }
                    self.surface_manager.app_grid_visible = false;
                } else {
                    self.submit_typed_text();
                }
            }

            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    state: ElementState::Pressed,
                    logical_key: Key::Named(NamedKey::Backspace),
                    ..
                },
                ..
            } => {
                self.typed_text.pop();
            }

            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    state: ElementState::Pressed,
                    logical_key: Key::Named(NamedKey::ArrowRight),
                    ..
                },
                ..
            } => {
                if self.surface_manager.app_grid_visible {
                    self.surface_manager.grid_select_next();
                }
            }

            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    state: ElementState::Pressed,
                    logical_key: Key::Named(NamedKey::ArrowLeft),
                    ..
                },
                ..
            } => {
                if self.surface_manager.app_grid_visible {
                    self.surface_manager.grid_select_prev();
                }
            }

            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    state: ElementState::Pressed,
                    logical_key: Key::Named(NamedKey::F1),
                    ..
                },
                ..
            } => {
                self.surface_manager.toggle_app_grid();
            }

            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    state: ElementState::Pressed,
                    logical_key: Key::Character(c),
                    ..
                },
                ..
            } => {
                if c.len() == 1 {
                    let ch = c.chars().next().unwrap();
                    if ch.is_ascii() && !ch.is_control() {
                        self.typed_text.push(ch);
                    }
                }
            }

            WindowEvent::CursorMoved { position, .. } => {
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    if size.width > 0 && size.height > 0 {
                        self.mouse_pos = (
                            position.x as f32 / size.width as f32,
                            1.0 - (position.y as f32 / size.height as f32),
                        );
                    }
                }
            }

            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    let elapsed = self.start_time.elapsed().as_secs_f32();
                    let size = self.window.as_ref().map(|w| w.inner_size()).unwrap_or_default();
                    let companion_state = self.companion_state.load(Ordering::Relaxed) as f32;

                    let uniform = TimeUniform {
                        time: elapsed,
                        resolution_x: size.width as f32,
                        resolution_y: size.height as f32,
                        mouse_x: self.mouse_pos.0,
                        mouse_y: self.mouse_pos.1,
                        companion_state,
                        _pad: [0.0; 2],
                    };

                    let response = self.response_text.lock().unwrap().clone();
                    let status_bar = self.status_bar.lock().unwrap().clone();
                    renderer.render(uniform, &self.typed_text, &response, &self.surface_manager, &status_bar);
                }
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-shell] SIGTERM received — shutting down gracefully");
            self.publish_status("shutting_down");
            std::process::exit(0);
        }

        // Reap dead processes periodically
        self.surface_manager.reap_zombies();

        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
