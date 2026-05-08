//! Core compositor state
//!
//! Implements Smithay trait handlers for the Wayland protocol.

use smithay::{
    delegate_compositor, delegate_data_device, delegate_output, delegate_seat, delegate_shm, delegate_xdg_shell, delegate_xwayland_shell,
    desktop::{Space, Window},
    input::{Seat, SeatHandler, SeatState},
    output::Output,
    reexports::wayland_server::{
        protocol::{wl_buffer::WlBuffer, wl_output::WlOutput, wl_seat::WlSeat, wl_surface::WlSurface},
        Client, DisplayHandle,
    },
    utils::{Logical, Point, Serial},
    wayland::{
        buffer::BufferHandler,
        compositor::{CompositorClientState, CompositorHandler, CompositorState},
        output::{OutputHandler, OutputManagerState},

        selection::{
            data_device::{ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler},
            SelectionHandler,
        },
        shell::xdg::{
            PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
        },
        shm::{ShmHandler, ShmState},
        xwayland_shell::XWaylandShellState,
    },
};

use std::collections::HashMap;

/// Unique ID for a surface in the compositor
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuraSurfaceId(pub u64);

/// A client surface tracked by AuraOS
#[derive(Debug)]
pub struct AuraSurface {
    pub id: AuraSurfaceId,
    pub wl_surface: WlSurface,
    pub title: Option<String>,
    pub app_id: Option<String>,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    #[allow(dead_code)]
    pub mapped: bool,
    pub focused: bool,
}

/// Per-client state (required by Smithay)
#[derive(Default)]
pub struct ClientState {
    pub compositor_state: CompositorClientState,
}

impl wayland_server::backend::ClientData for ClientState {
    fn initialized(&self, _client_id: wayland_server::backend::ClientId) {}
    fn disconnected(
        &self,
        _client_id: wayland_server::backend::ClientId,
        _reason: wayland_server::backend::DisconnectReason,
    ) {
    }
}

/// Main compositor state — owns all Wayland protocol state
pub struct AuraCompositorState {
    pub display_handle: DisplayHandle,
    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    pub shm_state: ShmState,
    #[allow(dead_code)]
    pub output_state: OutputManagerState,
    pub seat_state: SeatState<AuraCompositorState>,
    pub data_device_state: DataDeviceState,

    /// Surfaces tracked by the compositor (legacy)
    pub surfaces: HashMap<AuraSurfaceId, AuraSurface>,
    pub surface_counter: u64,

    /// Desktop windows (Wayland toplevels + X11 windows)
    pub windows: Vec<Window>,

    /// Window positioning space
    pub space: Space<Window>,

    /// Bus client for publishing surface events
    pub bus: Option<aura_bus::client::OptionalBusClient>,

    /// XWayland state (if enabled)
    pub xwayland: Option<crate::xwayland::XWaylandState>,

    /// XWayland shell state for X11<->Wayland surface association
    pub xwayland_shell_state: XWaylandShellState,
}

impl AuraCompositorState {
    pub fn new(display_handle: DisplayHandle) -> Self {
        let compositor_state = CompositorState::new::<Self>(&display_handle);
        let xdg_shell_state = XdgShellState::new::<Self>(&display_handle);
        let shm_state = ShmState::new::<Self>(&display_handle, vec![]);
        let output_state = OutputManagerState::new_with_xdg_output::<Self>(&display_handle);
        let seat_state = SeatState::new();
        let data_device_state = DataDeviceState::new::<Self>(&display_handle);

        let bus = aura_bus::client::OptionalBusClient::connect("aura-compositor");
        if bus.is_connected() {
            log::info!("[compositor] Connected to Aura Bus");
        } else {
            log::warn!("[compositor] Aura Bus unavailable, running standalone");
        }

        let xwayland_shell_state = XWaylandShellState::new::<Self>(&display_handle);

        Self {
            display_handle,
            compositor_state,
            xdg_shell_state,
            shm_state,
            output_state,
            seat_state,
            data_device_state,
            surfaces: HashMap::new(),
            surface_counter: 0,
            windows: Vec::new(),
            space: Space::default(),
            bus: Some(bus),
            xwayland: None,
            xwayland_shell_state,
        }
    }

    pub fn next_surface_id(&mut self) -> AuraSurfaceId {
        self.surface_counter += 1;
        AuraSurfaceId(self.surface_counter)
    }

    pub fn create_output(&mut self, name: &str, width: i32, height: i32) {
        use smithay::output::{Mode, Output, PhysicalProperties, Scale, Subpixel};

        let output = Output::new(
            name.to_string(),
            PhysicalProperties {
                size: (width, height).into(),
                subpixel: Subpixel::Unknown,
                make: "AuraOS".into(),
                model: "Virtual Display".into(),
            },
        );
        let _global = output.create_global::<Self>(&self.display_handle);

        let mode = Mode {
            size: (width, height).into(),
            refresh: 60000,
        };
        output.change_current_state(
            Some(mode),
            Some(smithay::utils::Transform::Normal),
            Some(Scale::Integer(1)),
            Some((0, 0).into()),
        );
        output.set_preferred(mode);

        self.space.map_output(&output, Point::from((0, 0)));

        log::info!("[compositor] Output created: {} {}x{}", name, width, height);
    }

    pub fn publish_surface_created(&mut self, surface: &AuraSurface) {
        if let Some(ref mut bus) = self.bus {
            bus.publish("surface.created", serde_json::json!({
                "id": surface.id.0,
                "title": surface.title,
                "app_id": surface.app_id,
                "x": surface.x,
                "y": surface.y,
                "width": surface.width,
                "height": surface.height,
            }));
        }
    }

    pub fn publish_surface_destroyed(&mut self, id: AuraSurfaceId) {
        if let Some(ref mut bus) = self.bus {
            bus.publish("surface.destroyed", serde_json::json!({
                "id": id.0,
            }));
        }
    }

    pub fn map_window(&mut self, window: Window, position: Point<i32, Logical>) {
        self.space.map_element(window.clone(), position, true);
        self.windows.push(window);
    }

    pub fn unmap_window(&mut self, window: &Window) {
        self.space.unmap_elem(window);
    }

    #[allow(dead_code)]
    pub fn window_position(&self, window: &Window) -> Point<i32, Logical> {
        self.space.element_location(window).unwrap_or(Point::from((0, 0)))
    }
}

// ── BufferHandler ────────────────────────────────────────────────────────────

impl BufferHandler for AuraCompositorState {
    fn buffer_destroyed(&mut self, _buffer: &WlBuffer) {}
}

// ── CompositorHandler ────────────────────────────────────────────────────────

impl CompositorHandler for AuraCompositorState {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        client
            .get_data::<ClientState>()
            .map(|s| &s.compositor_state)
            .or_else(|| {
                client
                    .get_data::<smithay::xwayland::XWaylandClientData>()
                    .map(|s| &s.compositor_state)
            })
            .expect("Client has no compositor state")
    }

    fn commit(&mut self, surface: &WlSurface) {
        smithay::backend::renderer::utils::on_commit_buffer_handler::<Self>(surface);
        if let Some(id) = self.surfaces.values().find(|s| s.wl_surface == *surface).map(|s| s.id) {
            log::debug!("[compositor] Surface {} committed", id.0);
        }
    }
}

delegate_compositor!(AuraCompositorState);

// ── ShmHandler ───────────────────────────────────────────────────────────────

impl ShmHandler for AuraCompositorState {
    fn shm_state(&self) -> &ShmState {
        &self.shm_state
    }
}

delegate_shm!(AuraCompositorState);

// ── SeatHandler ──────────────────────────────────────────────────────────────

impl SeatHandler for AuraCompositorState {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        log::debug!("[compositor] Focus changed on seat {:?}", seat.name());
        if let Some(surface) = focused {
            if let Some(id) = self.surfaces.values().find(|s| s.wl_surface == *surface).map(|s| s.id) {
                if let Some(s) = self.surfaces.get_mut(&id) {
                    s.focused = true;
                }
                for (sid, s) in self.surfaces.iter_mut() {
                    if *sid != id {
                        s.focused = false;
                    }
                }
            }
        }
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, _image: smithay::input::pointer::CursorImageStatus) {}
}

delegate_seat!(AuraCompositorState);

// ── Selection / DataDevice ───────────────────────────────────────────────────

impl SelectionHandler for AuraCompositorState {
    type SelectionUserData = ();
}

impl DataDeviceHandler for AuraCompositorState {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.data_device_state
    }
}

impl ClientDndGrabHandler for AuraCompositorState {}
impl ServerDndGrabHandler for AuraCompositorState {
    fn send(&mut self, _mime_type: String, _fd: std::os::unix::io::OwnedFd, _seat: Seat<Self>) {}
}

delegate_data_device!(AuraCompositorState);

// ── XdgShellHandler ──────────────────────────────────────────────────────────

impl XdgShellHandler for AuraCompositorState {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, toplevel: ToplevelSurface) {
        use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel;

        let id = self.next_surface_id();
        let wl_surface = toplevel.wl_surface().clone();

        log::info!("[compositor] New toplevel surface {}", id.0);

        // Activate and configure the surface
        toplevel.with_pending_state(|state| {
            state.states.set(xdg_toplevel::State::Activated);
        });
        toplevel.send_configure();

        let surface = AuraSurface {
            id,
            wl_surface,
            title: None,
            app_id: None,
            x: 100,
            y: 100,
            width: 800,
            height: 600,
            mapped: false,
            focused: false,
        };

        self.publish_surface_created(&surface);
        self.surfaces.insert(id, surface);

        // Create a desktop Window for rendering
        let window = Window::new_wayland_window(toplevel);
        let offset = (self.windows.len() as i32) * 20;
        let position = Point::from((100 + offset, 100 + offset));
        self.map_window(window, position);
    }

    fn new_popup(&mut self, _popup: PopupSurface, _positioner: PositionerState) {
        log::info!("[compositor] New popup surface");
    }

    fn grab(&mut self, _popup: PopupSurface, _seat: WlSeat, _serial: Serial) {
        log::debug!("[compositor] Popup grab requested");
    }

    fn reposition_request(&mut self, _popup: PopupSurface, _positioner: PositionerState, _token: u32) {
        log::debug!("[compositor] Popup reposition requested");
    }

    fn toplevel_destroyed(&mut self, toplevel: ToplevelSurface) {
        let wl_surface = toplevel.wl_surface();
        if let Some(id) = self.surfaces.values().find(|s| s.wl_surface == *wl_surface).map(|s| s.id) {
            log::info!("[compositor] Toplevel surface {} destroyed", id.0);
            self.publish_surface_destroyed(id);
            self.surfaces.remove(&id);
        }
        if let Some(window) = self.windows.iter().find(|w| w.toplevel() == Some(&toplevel)).cloned() {
            self.unmap_window(&window);
        }
        self.windows.retain(|w| w.toplevel() != Some(&toplevel));
    }

    fn popup_destroyed(&mut self, _popup: PopupSurface) {
        log::info!("[compositor] Popup surface destroyed");
    }
}

delegate_xdg_shell!(AuraCompositorState);

// ── OutputHandler ────────────────────────────────────────────────────────────

impl OutputHandler for AuraCompositorState {
    fn output_bound(&mut self, _output: Output, _wl_output: WlOutput) {
        log::debug!("[compositor] Output bound by client");
    }
}

delegate_output!(AuraCompositorState);

delegate_xwayland_shell!(AuraCompositorState);
