//! Nested backend — runs the compositor inside a winit window
//!
//! Uses Smithay's winit backend + GlesRenderer to display Wayland clients.

use smithay::{
    backend::{
        input::{InputEvent, KeyboardKeyEvent},
        renderer::{
            gles::GlesRenderer,
            utils::draw_render_elements,
            Color32F, Frame, Renderer,
        },
        winit::{self, WinitEvent, WinitGraphicsBackend},
    },
    input::{keyboard::FilterResult, Seat},
    utils::{Point, Rectangle, Transform},
    wayland::compositor::{with_surface_tree_downward, SurfaceAttributes, TraversalAction},
};
use wayland_server::protocol::wl_surface;

use crate::state::{AuraCompositorState, ClientState};
use std::{sync::Arc, time::Instant};

pub struct NestedBackend {
    backend: WinitGraphicsBackend<GlesRenderer>,
    winit: winit::WinitEventLoop,
}

impl NestedBackend {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (backend, winit) = winit::init::<GlesRenderer>()?;
        log::info!("[compositor] Nested backend initialized (winit window created)");
        Ok(Self { backend, winit })
    }

    pub fn window_size(&self) -> smithay::utils::Size<i32, smithay::utils::Physical> {
        self.backend.window_size()
    }

    pub fn run(
        mut self,
        mut display: wayland_server::Display<AuraCompositorState>,
        mut state: AuraCompositorState,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let start_time = Instant::now();

        // Set up socket path (handle missing XDG_RUNTIME_DIR)
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
        let socket_path = std::path::PathBuf::from(&runtime_dir).join("aura-nested");
        let listener = wayland_server::ListeningSocket::bind_absolute(socket_path)?;

        unsafe {
            std::env::set_var("WAYLAND_DISPLAY", "aura-nested");
        }

        // Create a seat for input handling
        let mut seat: Seat<AuraCompositorState> = state.seat_state.new_wl_seat(&display.handle(), "winit");
        let keyboard = seat.add_keyboard(Default::default(), 200, 200).ok();

        let size = self.window_size();
        state.create_output("NESTED-1", size.w, size.h);
        log::info!("[compositor] Nested compositor running. Window: {:?}", size);

        loop {
            // ── Handle winit events ──────────────────────────────────────────
            let mut close_requested = false;
            let _status = self.winit.dispatch_new_events(|event| match event {
                WinitEvent::Resized { .. } => {
                    log::debug!("[compositor] Window resized");
                }
                WinitEvent::CloseRequested => {
                    log::info!("[compositor] Window close requested");
                    close_requested = true;
                }
                WinitEvent::Input(event) => match event {
                    InputEvent::Keyboard { event } => {
                        if let Some(ref kb) = keyboard {
                            let _ = kb.input::<(), _>(
                                &mut state,
                                event.key_code(),
                                event.state(),
                                0.into(),
                                0,
                                |_, _, _| FilterResult::Forward,
                            );
                        }
                    }
                    InputEvent::PointerMotionAbsolute { event } => {
                        use smithay::backend::input::AbsolutePositionEvent;
                        log::debug!("[compositor] Pointer: {:.0},{:.0}", event.x(), event.y());
                    }
                    _ => {}
                },
                _ => (),
            });

            if close_requested {
                log::info!("[compositor] Shutting down");
                break;
            }

            // ── Render frame ─────────────────────────────────────────────────
            let size = self.window_size();
            let damage = Rectangle::from_size(size);

            {
                let (renderer, mut framebuffer) = self.backend.bind()?;

                // Collect render elements from the space
                let output = state.space.outputs().next()
                    .ok_or("No output mapped in space")?;
                let elements = state.space.render_elements_for_output(renderer, output, 1.0)
                    .map_err(|e| format!("Render error: {:?}", e))?;

                // Collect render elements from X11 surfaces
                let mut x11_elements: Vec<smithay::backend::renderer::element::surface::WaylandSurfaceRenderElement<GlesRenderer>> = Vec::new();
                if let Some(ref xw) = state.xwayland {
                    for window in &xw.windows {
                        if window.is_mapped() {
                            use smithay::backend::renderer::element::AsRenderElements;
                            x11_elements.extend(window.render_elements(renderer, Point::from((0, 0)), 1.0.into(), 1.0));
                        }
                    }
                }

                // Render background + surfaces
                let mut frame = renderer.render(&mut framebuffer, size, Transform::Normal)?;
                frame.clear(Color32F::new(0.05, 0.02, 0.1, 1.0), &[damage])?;
                draw_render_elements(&mut frame, 1.0, &elements, &[damage])?;
                draw_render_elements(&mut frame, 1.0, &x11_elements, &[damage])?;
                let _sync = frame.finish()?;

                // Send frame callbacks to clients
                let time_ms = start_time.elapsed().as_millis() as u32;
                for surface in state.xdg_shell_state.toplevel_surfaces() {
                    send_frames_surface_tree(surface.wl_surface(), time_ms);
                }

                // ── Accept new Wayland clients ─────────────────────────────
                if let Ok(Some(stream)) = listener.accept() {
                    log::info!("[compositor] New Wayland client connected");
                    if let Err(e) = display.handle().insert_client(
                        stream,
                        Arc::new(ClientState::default()),
                    ) {
                        log::warn!("[compositor] Failed to insert client: {}", e);
                    }
                }

                display.dispatch_clients(&mut state)?;
                state.space.refresh();
                display.flush_clients()?;
            }

            // Submit frame to window
            self.backend.submit(Some(&[damage]))?;
        }

        Ok(())
    }
}

fn send_frames_surface_tree(surface: &wl_surface::WlSurface, time: u32) {
    with_surface_tree_downward(
        surface,
        (),
        |_, _, &()| TraversalAction::DoChildren(()),
        |_surf, states, &()| {
            for callback in states
                .cached_state
                .get::<SurfaceAttributes>()
                .current()
                .frame_callbacks
                .drain(..)
            {
                callback.done(time);
            }
        },
        |_, _, &()| true,
    );
}
