//! DRM/KMS backend — direct-to-hardware display output
//!
//! Uses Smithay's DrmCompositor with GbmAllocator and GlesRenderer.
//! Targets Intel iGPU on ThinkPad via /dev/dri/card0.

use std::{
    io,
    os::unix::fs::OpenOptionsExt,
    os::unix::io::OwnedFd,
    path::PathBuf,
    sync::Arc,
    // time::Duration,
};

use rustix::fs::OFlags;
use smithay::backend::session::{
    libseat::{LibSeatSession, LibSeatSessionNotifier},
    Event as SessionEvent, Session,
};

use smithay::{
    backend::{
        allocator::gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        drm::{
            compositor::{DrmCompositor, FrameFlags},
            exporter::gbm::GbmFramebufferExporter,
            DrmDevice, DrmDeviceFd, DrmDeviceNotifier, DrmEvent,
        },
        egl::{context::ContextPriority, EGLContext, EGLDisplay},
        input::{
            Event, InputEvent, KeyboardKeyEvent, PointerMotionEvent,
            PointerButtonEvent, PointerAxisEvent, AbsolutePositionEvent, Axis,
            ButtonState,
        },
        libinput::LibinputInputBackend,
        renderer::{
            element::solid::{SolidColorBuffer, SolidColorRenderElement},
            gles::GlesRenderer,
            Color32F,
        },
    },
    input::{
        keyboard::FilterResult,
        pointer::{AxisFrame, ButtonEvent, MotionEvent},
        Seat,
    },
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
    reexports::{
        calloop::EventLoop,
        wayland_server::{protocol::wl_surface::WlSurface, Display},
    },
    utils::{DeviceFd, Logical, Point, Size, Transform, SERIAL_COUNTER},
    wayland::{
        seat::WaylandFocus,
        socket::ListeningSocketSource,
    },
};

use input::Libinput;
use smithay::backend::input::Device;

use drm::control::{connector, crtc, Device as DrmControlDevice};
use drm_fourcc::DrmFourcc;

use crate::state::{AuraCompositorState, ClientState};

/// Combined output render elements (space + cursor)
pub enum AuraOutputRenderElements<'a> {
    Space(smithay::desktop::space::SpaceRenderElements<GlesRenderer, smithay::backend::renderer::element::surface::WaylandSurfaceRenderElement<GlesRenderer>>),
    Cursor(&'a smithay::backend::renderer::element::solid::SolidColorRenderElement),
}

impl<'a> smithay::backend::renderer::element::Element for AuraOutputRenderElements<'a> {
    fn id(&self) -> &smithay::backend::renderer::element::Id {
        match self {
            AuraOutputRenderElements::Space(e) => e.id(),
            AuraOutputRenderElements::Cursor(e) => e.id(),
        }
    }

    fn current_commit(&self) -> smithay::backend::renderer::utils::CommitCounter {
        match self {
            AuraOutputRenderElements::Space(e) => e.current_commit(),
            AuraOutputRenderElements::Cursor(e) => e.current_commit(),
        }
    }

    fn src(&self) -> smithay::utils::Rectangle<f64, smithay::utils::Buffer> {
        match self {
            AuraOutputRenderElements::Space(e) => e.src(),
            AuraOutputRenderElements::Cursor(e) => e.src(),
        }
    }

    fn geometry(&self, scale: smithay::utils::Scale<f64>) -> smithay::utils::Rectangle<i32, smithay::utils::Physical> {
        match self {
            AuraOutputRenderElements::Space(e) => e.geometry(scale),
            AuraOutputRenderElements::Cursor(e) => e.geometry(scale),
        }
    }

    fn damage_since(&self, scale: smithay::utils::Scale<f64>, commit: Option<smithay::backend::renderer::utils::CommitCounter>) -> smithay::backend::renderer::utils::DamageSet<i32, smithay::utils::Physical> {
        match self {
            AuraOutputRenderElements::Space(e) => e.damage_since(scale, commit),
            AuraOutputRenderElements::Cursor(e) => e.damage_since(scale, commit),
        }
    }

    fn opaque_regions(&self, scale: smithay::utils::Scale<f64>) -> smithay::backend::renderer::utils::OpaqueRegions<i32, smithay::utils::Physical> {
        match self {
            AuraOutputRenderElements::Space(e) => e.opaque_regions(scale),
            AuraOutputRenderElements::Cursor(e) => e.opaque_regions(scale),
        }
    }

    fn alpha(&self) -> f32 {
        match self {
            AuraOutputRenderElements::Space(e) => e.alpha(),
            AuraOutputRenderElements::Cursor(e) => e.alpha(),
        }
    }

    fn kind(&self) -> smithay::backend::renderer::element::Kind {
        match self {
            AuraOutputRenderElements::Space(e) => e.kind(),
            AuraOutputRenderElements::Cursor(e) => e.kind(),
        }
    }
}

impl<'a> smithay::backend::renderer::element::RenderElement<GlesRenderer> for AuraOutputRenderElements<'a> {
    fn draw(
        &self,
        frame: &mut <GlesRenderer as smithay::backend::renderer::RendererSuper>::Frame<'_, '_>,
        src: smithay::utils::Rectangle<f64, smithay::utils::Buffer>,
        dst: smithay::utils::Rectangle<i32, smithay::utils::Physical>,
        damage: &[smithay::utils::Rectangle<i32, smithay::utils::Physical>],
        opaque_regions: &[smithay::utils::Rectangle<i32, smithay::utils::Physical>],
    ) -> Result<(), <GlesRenderer as smithay::backend::renderer::RendererSuper>::Error> {
        match self {
            AuraOutputRenderElements::Space(e) => smithay::backend::renderer::element::RenderElement::<GlesRenderer>::draw(e, frame, src, dst, damage, opaque_regions),
            AuraOutputRenderElements::Cursor(e) => smithay::backend::renderer::element::RenderElement::<GlesRenderer>::draw(*e, frame, src, dst, damage, opaque_regions),
        }
    }

    fn underlying_storage(&self, renderer: &mut GlesRenderer) -> Option<smithay::backend::renderer::element::UnderlyingStorage<'_>> {
        match self {
            AuraOutputRenderElements::Space(e) => e.underlying_storage(renderer),
            AuraOutputRenderElements::Cursor(e) => e.underlying_storage(renderer),
        }
    }
}

/// A single DRM output with its compositor and state
struct DrmOutput {
    output: Output,
    compositor: DrmCompositor<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, (), DrmDeviceFd>,
    mode: Mode,
    crtc: crtc::Handle,
    needs_render: bool,
}

/// DRM backend state
pub struct DrmBackend {
    pub display: Display<AuraCompositorState>,
    socket_path: PathBuf,
    socket_name: String,
    renderer: GlesRenderer,
    drm_device: DrmDevice,
    drm_notifier: Option<DrmDeviceNotifier>,
    _gbm_device: GbmDevice<DrmDeviceFd>,
    _egl_display: EGLDisplay,
    _session: LibSeatSession,
    session_notifier: Option<LibSeatSessionNotifier>,

    outputs: Vec<DrmOutput>,
    seat: Option<Seat<AuraCompositorState>>,
    pointer_location: Point<f64, Logical>,
    pointer_focus: Option<WlSurface>,
    cursor_buffer: SolidColorBuffer,
}

struct PathLibinputInterface;

impl input::LibinputInterface for PathLibinputInterface {
    fn open_restricted(
        &mut self,
        path: &std::path::Path,
        flags: i32,
    ) -> Result<OwnedFd, i32> {
        std::fs::OpenOptions::new()
            .custom_flags(flags)
            .open(path)
            .map(|file| file.into())
            .map_err(|e| e.raw_os_error().unwrap_or(1))
    }

    fn close_restricted(&mut self, fd: OwnedFd) {
        drop(fd);
    }
}

impl DrmBackend {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        log::info!("[drm] Initializing DRM backend");

        // ── Create libseat session ──────────────────────────────────────────
        let (mut session, session_notifier) = LibSeatSession::new()?;
        log::info!("[drm] libseat session active on seat: {}", session.seat());

        // ── Open DRM device ─────────────────────────────────────────────────
        let drm_path = find_drm_card()?;
        log::info!("[drm] Using DRM device: {}", drm_path.display());

        let owned_fd = session.open(&drm_path, OFlags::RDWR | OFlags::CLOEXEC)?;
        let drm_fd = DrmDeviceFd::new(DeviceFd::from(owned_fd));

        // ── Create DrmDevice ────────────────────────────────────────────────
        let (mut drm_device, drm_notifier) = DrmDevice::new(drm_fd.clone(), true)?;
        log::info!("[drm] DrmDevice created (atomic={})", drm_device.is_atomic());

        // ── GBM device ──────────────────────────────────────────────────────
        let gbm_device = GbmDevice::new(drm_fd.clone())?;
        log::info!("[drm] GBM device created");

        // ── EGL display + context ───────────────────────────────────────────
        let egl_display = unsafe { EGLDisplay::new(gbm_device.clone())? };
        log::info!("[drm] EGL display initialized");

        let egl_context = EGLContext::new_with_priority(&egl_display, ContextPriority::High)?;
        log::info!("[drm] EGL context created");

        // ── GLES renderer ───────────────────────────────────────────────────
        let renderer = unsafe { GlesRenderer::new(egl_context)? };
        log::info!("[drm] GlesRenderer created");

        // ── Wayland display ─────────────────────────────────────────────────
        let display: Display<AuraCompositorState> = Display::new()?;
        let display_handle = display.handle();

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
        log::info!("[drm] Wayland socket: {}", socket_path.display());

        // ── Discover outputs ────────────────────────────────────────────────
        let mut outputs = Vec::new();
        let resources = drm_device.resource_handles()?;

        for conn_handle in resources.connectors() {
            let info = drm_device.get_connector(*conn_handle, true)?;
            if info.state() != connector::State::Connected {
                continue;
            }

            let name = format!("{}-{}",
                info.interface().as_str(),
                info.interface_id()
            );

            let modes = info.modes();
            if modes.is_empty() {
                log::warn!("[drm] Connector {} has no modes", name);
                continue;
            }

            // Pick preferred mode, or first mode
            let drm_mode = modes.iter()
                .find(|m| m.mode_type().contains(drm::control::ModeTypeFlags::PREFERRED))
                .unwrap_or(&modes[0])
                .clone();

            let (width, height) = drm_mode.size();
            let refresh = drm_mode.vrefresh();
            log::info!("[drm] Connector {}: {}x{}@{}Hz", name, width, height, refresh);

            // Find a suitable CRTC
            let encoders = info.encoders();
            let mut selected_crtc = None;
            for enc_handle in encoders.iter() {
                if let Ok(enc_info) = drm_device.get_encoder(*enc_handle) {
                    for crtc_handle in resources.filter_crtcs(enc_info.possible_crtcs()) {
                        selected_crtc = Some(crtc_handle);
                        break;
                    }
                }
                if selected_crtc.is_some() {
                    break;
                }
            }

            let crtc_handle = match selected_crtc {
                Some(c) => c,
                None => {
                    log::warn!("[drm] No CRTC found for {}", name);
                    continue;
                }
            };

            // Create smithay Output
            let output = Output::new(
                name.clone(),
                PhysicalProperties {
                    size: (width as i32, height as i32).into(),
                    subpixel: Subpixel::Unknown,
                    make: "AuraOS".into(),
                    model: "DRM Output".into(),
                },
            );

            let mode = Mode {
                size: (width as i32, height as i32).into(),
                refresh: (refresh as i32) * 1000,
            };
            output.change_current_state(
                Some(mode),
                Some(Transform::Normal),
                Some(Scale::Integer(1)),
                Some((0, 0).into()),
            );
            output.set_preferred(mode);

            // Create DrmSurface
            let drm_surface = drm_device.create_surface(
                crtc_handle,
                drm_mode,
                &[*conn_handle],
            )?;
            log::info!("[drm] DrmSurface created for CRTC {:?}", crtc_handle);

            // Create allocator and exporter
            let allocator = GbmAllocator::new(gbm_device.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);
            let exporter = GbmFramebufferExporter::new(gbm_device.clone(), None);

            // Query renderer formats
            let renderer_formats = renderer
                .egl_context()
                .display()
                .dmabuf_render_formats()
                .clone();

            // Create DrmCompositor
            let compositor = DrmCompositor::new(
                &output,
                drm_surface,
                None,
                allocator,
                exporter,
                [DrmFourcc::Argb8888, DrmFourcc::Xrgb8888],
                renderer_formats.iter().cloned(),
                drm_device.cursor_size(),
                Some(gbm_device.clone()),
            )?;
            log::info!("[drm] DrmCompositor initialized for {}", name);

            output.create_global::<AuraCompositorState>(&display_handle);
            log::info!("[drm] Output global advertised: {} {}x{}@{}", name, width, height, refresh);

            outputs.push(DrmOutput {
                output,
                compositor,
                mode,
                crtc: crtc_handle,
                needs_render: false,
            });

            // For now, only support one output
            break;
        }

        if outputs.is_empty() {
            return Err("No connected DRM outputs found".into());
        }

        Ok(Self {
            display,
            socket_path,
            socket_name,
            renderer,
            drm_device,
            drm_notifier: Some(drm_notifier),
            _gbm_device: gbm_device,
            _egl_display: egl_display,
            _session: session,
            session_notifier: Some(session_notifier),
            outputs,
            seat: None,
            pointer_location: Point::from((0.0, 0.0)),
            pointer_focus: None,
            cursor_buffer: SolidColorBuffer::new(Size::from((16, 16)), Color32F::new(1.0, 1.0, 1.0, 1.0)),
        })
    }

    pub fn run(mut self, mut state: AuraCompositorState) -> io::Result<()> {
        log::info!("[drm] Running DRM backend");

        // Map DRM outputs into the space
        for output in &self.outputs {
            state.space.map_output(&output.output, Point::from((0, 0)));
        }

        if let Some(ref mut bus) = state.bus {
            bus.publish("compositor.ready", serde_json::json!({
                "backend": "drm",
                "socket": self.socket_path.to_string_lossy().to_string(),
                "outputs": self.outputs.iter().map(|o| serde_json::json!({
                    "name": o.output.name(),
                    "size": [o.mode.size.w, o.mode.size.h],
                    "refresh": o.mode.refresh,
                })).collect::<Vec<_>>(),
            }));
        }

        let mut event_loop = EventLoop::try_new()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
        let loop_handle = event_loop.handle();

        // ── Wayland socket ──────────────────────────────────────────────────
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

        // ── DRM page flip events ────────────────────────────────────────────
        let drm_notifier = self.drm_notifier.take()
            .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "drm notifier missing"))?;

        let outputs_ptr = &mut self.outputs as *mut Vec<DrmOutput>;

        loop_handle
            .insert_source(drm_notifier, move |event, _metadata, _data| {
                match event {
                    DrmEvent::VBlank(crtc_handle) => {
                        unsafe {
                            for output in &mut *outputs_ptr {
                                if output.crtc == crtc_handle {
                                    if let Err(e) = output.compositor.frame_submitted() {
                                        log::warn!("[drm] frame_submitted failed: {}", e);
                                    }
                                    output.needs_render = true;
                                    break;
                                }
                            }
                        }
                    }
                    DrmEvent::Error(e) => {
                        log::error!("[drm] DRM error: {}", e);
                    }
                }
            })
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

        // ── Session events (VT switch / pause-resume) ───────────────────────
        let session_notifier = self.session_notifier.take()
            .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "session notifier missing"))?;

        let drm_device_ptr = &mut self.drm_device as *mut DrmDevice;

        loop_handle
            .insert_source(session_notifier, move |event, _, _| {
                match event {
                    SessionEvent::PauseSession => {
                        log::info!("[drm] Session paused (VT switch away)");
                        unsafe {
                            (*drm_device_ptr).pause();
                            for output in &mut *outputs_ptr {
                                output.needs_render = false;
                            }
                        }
                    }
                    SessionEvent::ActivateSession => {
                        log::info!("[drm] Session activated (VT switch back)");
                        unsafe {
                            if let Err(e) = (*drm_device_ptr).activate(true) {
                                log::error!("[drm] Failed to activate DRM device: {}", e);
                            }
                            for output in &mut *outputs_ptr {
                                output.needs_render = true;
                            }
                        }
                    }
                }
            })
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

        // ── XWayland ────────────────────────────────────────────────────────
        state.xwayland = crate::xwayland::XWaylandState::spawn(&state.display_handle);
        if state.xwayland.is_some() {
            log::info!("[compositor] XWayland spawned, waiting for ready...");
        }

        // ── Input (libinput) ────────────────────────────────────────────────
        let mut seat: Seat<AuraCompositorState> = state.seat_state.new_wl_seat(&self.display.handle(), "drm-seat");
        seat.add_keyboard(Default::default(), 200, 200).ok();
        seat.add_pointer();
        self.seat = Some(seat);

        let output_size = self.outputs.first().map(|o| o.mode.size);

        let mut libinput = Libinput::new_from_path(PathLibinputInterface);
        match std::fs::read_dir("/dev/input") {
            Ok(entries) => {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if let Some(name) = path.file_name() {
                        if name.to_string_lossy().starts_with("event") {
                            log::info!("[drm] Adding input device: {}", path.display());
                            libinput.path_add_device(&path.to_string_lossy());
                        }
                    }
                }
            }
            Err(e) => {
                log::warn!("[drm] Could not scan /dev/input: {}", e);
            }
        }

        let libinput_backend = LibinputInputBackend::new(libinput);

        let seat_ptr = &mut self.seat as *mut Option<Seat<AuraCompositorState>>;
        let pointer_loc_ptr = &mut self.pointer_location as *mut Point<f64, Logical>;
        let pointer_focus_ptr = &mut self.pointer_focus as *mut Option<WlSurface>;

        loop_handle
            .insert_source(libinput_backend, move |event, _metadata, state| {
                let seat = unsafe { &*seat_ptr }.as_ref().unwrap();
                let pointer_loc = unsafe { &mut *pointer_loc_ptr };
                let pointer_focus = unsafe { &mut *pointer_focus_ptr };

                // Helper: update pointer focus based on cursor position
                let update_pointer_focus = |state: &mut AuraCompositorState, pointer_loc: Point<f64, Logical>, pointer_focus: &mut Option<WlSurface>| {
                    let new_focus = state.space.element_under(pointer_loc)
                        .and_then(|(window, _loc)| {
                            window.wl_surface().map(|s| s.into_owned())
                        });

                    *pointer_focus = new_focus;
                };

                match event {
                    InputEvent::Keyboard { event } => {
                        let serial = SERIAL_COUNTER.next_serial();
                        let time = event.time_msec();
                        if let Some(ref keyboard) = seat.get_keyboard() {
                            keyboard.input::<(), _>(
                                state,
                                event.key_code(),
                                event.state(),
                                serial,
                                time,
                                |_, _, _| FilterResult::Forward,
                            );
                        }
                    }
                    InputEvent::PointerMotion { event } => {
                        let serial = SERIAL_COUNTER.next_serial();
                        let time = event.time_msec();
                        let dx = event.delta_x();
                        let dy = event.delta_y();

                        let (max_x, max_y) = output_size
                            .map(|size| (size.w as f64, size.h as f64))
                            .unwrap_or((f64::MAX, f64::MAX));

                        let new_x = (pointer_loc.x + dx).clamp(0.0, max_x);
                        let new_y = (pointer_loc.y + dy).clamp(0.0, max_y);
                        *pointer_loc = Point::from((new_x, new_y));

                        update_pointer_focus(state, *pointer_loc, pointer_focus);

                        if let Some(ref pointer) = seat.get_pointer() {
                            let focus = pointer_focus.as_ref().map(|s| (s.clone(), *pointer_loc));
                            pointer.motion(
                                state,
                                focus,
                                &MotionEvent {
                                    location: *pointer_loc,
                                    serial,
                                    time,
                                },
                            );
                            pointer.frame(state);
                        }
                    }
                    InputEvent::PointerMotionAbsolute { event } => {
                        let serial = SERIAL_COUNTER.next_serial();
                        let time = event.time_msec();

                        let (max_x, max_y) = output_size
                            .map(|size| (size.w as f64, size.h as f64))
                            .unwrap_or((f64::MAX, f64::MAX));

                        let new_x = event.x_transformed(max_x as i32);
                        let new_y = event.y_transformed(max_y as i32);
                        *pointer_loc = Point::from((new_x, new_y));

                        update_pointer_focus(state, *pointer_loc, pointer_focus);

                        if let Some(ref pointer) = seat.get_pointer() {
                            let focus = pointer_focus.as_ref().map(|s| (s.clone(), *pointer_loc));
                            pointer.motion(
                                state,
                                focus,
                                &MotionEvent {
                                    location: *pointer_loc,
                                    serial,
                                    time,
                                },
                            );
                            pointer.frame(state);
                        }
                    }
                    InputEvent::PointerButton { event } => {
                        let serial = SERIAL_COUNTER.next_serial();
                        let time = event.time_msec();
                        let button = event.button_code();
                        let button_state = event.state();

                        // Click-to-focus on left button press
                        if button == 0x110 && button_state == ButtonState::Pressed {
                            if let Some((window, _)) = state.space.element_under(*pointer_loc) {
                                let window = window.clone();
                                // Activate the window
                                window.set_activated(true);
                                // Raise to front
                                state.space.raise_element(&window, true);
                                // Set keyboard focus
                                if let Some(surface) = window.wl_surface() {
                                    if let Some(ref keyboard) = seat.get_keyboard() {
                                        keyboard.set_focus(state, Some(surface.into_owned()), serial);
                                    }
                                }
                            }
                        }

                        if let Some(ref pointer) = seat.get_pointer() {
                            pointer.button(
                                state,
                                &ButtonEvent {
                                    serial,
                                    time,
                                    button,
                                    state: button_state,
                                },
                            );
                            pointer.frame(state);
                        }
                    }
                    InputEvent::PointerAxis { event } => {
                        let time = event.time_msec();
                        let source = event.source();
                        let mut frame = AxisFrame::new(time).source(source);

                        if let Some(value) = event.amount(Axis::Horizontal) {
                            frame = frame.value(Axis::Horizontal, value);
                        }
                        if let Some(value) = event.amount(Axis::Vertical) {
                            frame = frame.value(Axis::Vertical, value);
                        }
                        if let Some(v120) = event.amount_v120(Axis::Horizontal) {
                            frame = frame.v120(Axis::Horizontal, v120 as i32);
                        }
                        if let Some(v120) = event.amount_v120(Axis::Vertical) {
                            frame = frame.v120(Axis::Vertical, v120 as i32);
                        }
                        let relative_direction = event.relative_direction(Axis::Horizontal);
                        frame = frame.relative_direction(Axis::Horizontal, relative_direction);
                        let relative_direction = event.relative_direction(Axis::Vertical);
                        frame = frame.relative_direction(Axis::Vertical, relative_direction);

                        if let Some(ref pointer) = seat.get_pointer() {
                            pointer.axis(state, frame);
                            pointer.frame(state);
                        }
                    }
                    InputEvent::DeviceAdded { device } => {
                        log::info!("[drm] Input device added: {} ({})", device.name(), device.id());
                    }
                    InputEvent::DeviceRemoved { device } => {
                        log::info!("[drm] Input device removed: {} ({})", device.name(), device.id());
                    }
                    _ => {}
                }
            })
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

        // ── Initial render ──────────────────────────────────────────────────
        for output in &mut self.outputs {
            if let Err(e) = render_output(
                output,
                &mut self.renderer,
                &state,
                self.pointer_location,
                &self.cursor_buffer,
            ) {
                log::warn!("[drm] Initial render error: {}", e);
            }
        }

        log::info!("[drm] Entering main loop");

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
                .dispatch(None, &mut state)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

            if let Err(e) = self.display.dispatch_clients(&mut state) {
                log::warn!("[compositor] Display dispatch error: {}", e);
            }
            state.space.refresh();
            let _ = state.display_handle.flush_clients();

            // Render outputs that have been scheduled by vblank
            for output in &mut self.outputs {
                if output.needs_render {
                    output.needs_render = false;
                    if let Err(e) = render_output(
                        output,
                        &mut self.renderer,
                        &state,
                        self.pointer_location,
                        &self.cursor_buffer,
                    ) {
                        log::warn!("[drm] Render error: {}", e);
                    }
                }
            }
        }

        log::info!("[drm] Shutting down");
        Ok(())
    }
}

/// Render a single output
fn render_output(
    output: &mut DrmOutput,
    renderer: &mut GlesRenderer,
    state: &AuraCompositorState,
    pointer_location: Point<f64, Logical>,
    cursor_buffer: &SolidColorBuffer,
) -> Result<(), Box<dyn std::error::Error>> {
    let space_elements = state
        .space
        .render_elements_for_output(renderer, &output.output, 1.0)
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

    // Convert space elements to AuraOutputRenderElements
    let mut elements: Vec<AuraOutputRenderElements<'_>> = space_elements
        .into_iter()
        .map(AuraOutputRenderElements::Space)
        .collect();

    // Add software cursor at pointer location
    let output_scale = output.output.current_scale().fractional_scale();
    let cursor_location = pointer_location.to_physical_precise_round(output_scale);
    let cursor_element = SolidColorRenderElement::from_buffer(
        cursor_buffer,
        cursor_location,
        output_scale,
        1.0,
        smithay::backend::renderer::element::Kind::Cursor,
    );
    elements.push(AuraOutputRenderElements::Cursor(&cursor_element));

    let clear_color = Color32F::new(0.05, 0.02, 0.1, 1.0);
    let result = output.compositor.render_frame::<_, _>(
        renderer,
        &elements,
        clear_color,
        FrameFlags::DEFAULT,
    )?;

    if !result.is_empty {
        output.compositor.queue_frame(())?;
    }

    Ok(())
}

/// Find the first available DRM card device
fn find_drm_card() -> Result<PathBuf, io::Error> {
    let drm_dir = std::path::Path::new("/dev/dri");
    if !drm_dir.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "/dev/dri not found"));
    }

    for entry in std::fs::read_dir(drm_dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("card") && !name.contains('-') {
            return Ok(entry.path());
        }
    }

    Err(io::Error::new(io::ErrorKind::NotFound, "No DRM card device found"))
}


