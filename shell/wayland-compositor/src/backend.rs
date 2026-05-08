//! Headless backend — Wayland socket only, no display output
//!
//! Uses calloop for event dispatching, which also enables XWayland integration.

use smithay::{
    reexports::{
        calloop::EventLoop,
        wayland_server::Display,
    },
    wayland::socket::ListeningSocketSource,
};

use crate::state::{AuraCompositorState, ClientState};
use std::{io, path::PathBuf, sync::Arc, time::Duration};

pub struct Backend {
    pub display: Display<AuraCompositorState>,
    pub socket_path: PathBuf,
    pub socket_name: String,
}

impl Backend {
    pub fn new_headless() -> io::Result<Self> {
        let display: Display<AuraCompositorState> = Display::new()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

        let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| {
            let fallback = format!("/tmp/aura-runtime-{}", std::process::id());
            std::fs::create_dir_all(&fallback).ok();
            unsafe { std::env::set_var("XDG_RUNTIME_DIR", &fallback); }
            fallback
        });
        let socket_name = std::env::var("WAYLAND_DISPLAY")
            .unwrap_or_else(|_| "aura-wayland.sock".to_string());
        let socket_path = PathBuf::from(&runtime_dir).join(&socket_name);

        unsafe {
            std::env::set_var("WAYLAND_DISPLAY", &socket_name);
        }
        log::info!("[compositor] Wayland socket: {}", socket_path.display());

        Ok(Self {
            display,
            socket_path,
            socket_name,
        })
    }

    pub fn run(mut self, mut state: AuraCompositorState) -> io::Result<()> {
        log::info!("[compositor] Running Headless backend");

        state.create_output("HEADLESS-1", 1920, 1080);

        if let Some(ref mut bus) = state.bus {
            bus.publish("compositor.ready", serde_json::json!({
                "backend": "headless",
                "socket": self.socket_path.to_string_lossy().to_string(),
            }));
        }

        let mut event_loop = EventLoop::try_new()?;
        let loop_handle = event_loop.handle();

        // Wayland client listener
        let listener = ListeningSocketSource::with_name(&self.socket_name)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

        let mut display_handle = state.display_handle.clone();
        loop_handle
            .insert_source(listener, move |stream, _, _| {
                if let Err(e) = display_handle.insert_client(stream, Arc::new(ClientState::default())) {
                    log::warn!("[compositor] Failed to insert client: {}", e);
                }
            })
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

        // XWayland integration
        state.xwayland = crate::xwayland::XWaylandState::spawn(&state.display_handle);
        if state.xwayland.is_some() {
            log::info!("[compositor] XWayland spawned, waiting for ready...");
        }

        while crate::RUNNING.load(std::sync::atomic::Ordering::SeqCst) {
            // Poll XWayland readiness
            if let Some(ref mut xw) = state.xwayland {
                if xw.xwm.is_none() {
                    match xw.xwayland.take_socket() {
                        Ok(Some(stream)) => {
                            if let Some(ref client) = xw.client {
                                match smithay::xwayland::X11Wm::start_wm(
                                    loop_handle.clone(),
                                    stream,
                                    client.clone(),
                                ) {
                                    Ok(xwm) => {
                                        let display_num = xw.xwayland.display_number();
                                        xw.xwm = Some(xwm);
                                        xw.display_number = Some(display_num);
                                        xw.set_display_env();
                                        log::info!("[compositor] X11 WM started on DISPLAY=:{}", display_num);
                                    }
                                    Err(e) => {
                                        log::warn!("[xwayland] Failed to start X11 WM: {}", e)
                                    }
                                }
                            }
                        }
                        Ok(None) => {}
                        Err(e) => log::warn!("[xwayland] XWayland error: {}", e),
                    }
                }
            }

            event_loop
                .dispatch(Some(Duration::from_millis(16)), &mut state)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

            if let Err(e) = self.display.dispatch_clients(&mut state) {
                log::warn!("[compositor] Display dispatch error: {}", e);
            }
            state.space.refresh();
            let _ = state.display_handle.flush_clients();
        }

        Ok(())
    }
}
