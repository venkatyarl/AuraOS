//! XWayland support — run X11 apps inside the Wayland compositor

use smithay::{
    reexports::wayland_server::{Client, DisplayHandle},
    utils::Rectangle,
    wayland::xwayland_shell::XWaylandShellHandler,
    xwayland::{
        xwm::{Reorder, ResizeEdge, X11Window, XwmId, XwmHandler},
        X11Surface, X11Wm, XWayland,
    },
};

use crate::state::AuraCompositorState;

/// Tracks XWayland state and X11 windows
pub struct XWaylandState {
    pub xwayland: XWayland,
    pub xwm: Option<X11Wm>,
    pub windows: Vec<X11Surface>,
    pub display_number: Option<u32>,
    pub client: Option<Client>,
}

impl XWaylandState {
    pub fn spawn(dh: &DisplayHandle) -> Option<Self> {
        let (xwayland, client) = match XWayland::spawn(
            dh,
            None::<u32>,
            std::iter::empty::<(String, String)>(),
            true,
            std::process::Stdio::null(),
            std::process::Stdio::null(),
            |_| {},
        ) {
            Ok((xw, client)) => (xw, client),
            Err(e) => {
                log::warn!("[xwayland] Failed to spawn XWayland: {}", e);
                return None;
            }
        };

        log::info!("[xwayland] XWayland spawned");

        Some(Self {
            xwayland,
            xwm: None,
            windows: Vec::new(),
            display_number: None,
            client: Some(client),
        })
    }

    pub fn set_display_env(&self) {
        if let Some(num) = self.display_number {
            unsafe {
                std::env::set_var("DISPLAY", format!(":{}", num));
            }
            log::info!("[xwayland] DISPLAY=:{}", num);
        }
    }
}

// ── XwmHandler implementation ────────────────────────────────────────────────

impl XwmHandler for AuraCompositorState {
    fn xwm_state(&mut self, _xwm: XwmId) -> &mut X11Wm {
        self.xwayland.as_mut().unwrap().xwm.as_mut().unwrap()
    }

    fn new_window(&mut self, _xwm: XwmId, window: X11Surface) {
        let wid = window.window_id();
        log::info!("[xwayland] New X11 window: {:?}", wid);
        if let Some(ref mut xw) = self.xwayland {
            xw.windows.push(window.clone());
        }
        if let Some(ref mut bus) = self.bus {
            bus.publish("surface.created", serde_json::json!({
                "id": wid,
                "type": "x11",
                "title": window.title(),
                "app_id": window.class(),
            }));
        }
        // Do NOT map here — wait for map_window_request so the WM can reparent first
    }

    fn new_override_redirect_window(&mut self, _xwm: XwmId, window: X11Surface) {
        log::info!(
            "[xwayland] New override-redirect X11 window: {:?}",
            window.window_id()
        );
        if let Some(ref mut xw) = self.xwayland {
            xw.windows.push(window.clone());
        }
        window.set_mapped(true).ok();
    }

    fn map_window_request(&mut self, _xwm: XwmId, window: X11Surface) {
        let wid = window.window_id();
        log::info!("[xwayland] X11 window map request: {:?}", wid);
        if let Some(ref mut bus) = self.bus {
            bus.publish("surface.mapped", serde_json::json!({ "id": wid, "type": "x11" }));
        }
        window.set_mapped(true).ok();
    }

    fn mapped_override_redirect_window(&mut self, _xwm: XwmId, _window: X11Surface) {
        log::debug!("[xwayland] Override-redirect window mapped");
    }

    fn unmapped_window(&mut self, _xwm: XwmId, window: X11Surface) {
        let wid = window.window_id();
        log::debug!("[xwayland] Window unmapped: {:?}", wid);
        if let Some(ref mut xw) = self.xwayland {
            xw.windows.retain(|w| w.window_id() != wid);
        }
        if let Some(ref mut bus) = self.bus {
            bus.publish("surface.unmapped", serde_json::json!({ "id": wid, "type": "x11" }));
        }
    }

    fn destroyed_window(&mut self, _xwm: XwmId, window: X11Surface) {
        let wid = window.window_id();
        log::debug!("[xwayland] Window destroyed: {:?}", wid);
        if let Some(ref mut xw) = self.xwayland {
            xw.windows.retain(|w| w.window_id() != wid);
        }
        if let Some(ref mut bus) = self.bus {
            bus.publish("surface.destroyed", serde_json::json!({ "id": wid, "type": "x11" }));
        }
    }

    fn configure_request(
        &mut self,
        _xwm: XwmId,
        window: X11Surface,
        x: Option<i32>,
        y: Option<i32>,
        w: Option<u32>,
        h: Option<u32>,
        _reorder: Option<Reorder>,
    ) {
        let geo = window.geometry();
        let new_x = x.unwrap_or(geo.loc.x);
        let new_y = y.unwrap_or(geo.loc.y);
        let new_w = w.unwrap_or(geo.size.w as u32) as i32;
        let new_h = h.unwrap_or(geo.size.h as u32) as i32;
        window
            .configure(Rectangle::new(
                smithay::utils::Point::from((new_x, new_y)),
                smithay::utils::Size::from((new_w, new_h)),
            ))
            .ok();
    }

    fn configure_notify(
        &mut self,
        _xwm: XwmId,
        _window: X11Surface,
        _geometry: Rectangle<i32, smithay::utils::Logical>,
        _above: Option<X11Window>,
    ) {
    }

    fn maximize_request(&mut self, _xwm: XwmId, _window: X11Surface) {}
    fn unmaximize_request(&mut self, _xwm: XwmId, _window: X11Surface) {}
    fn fullscreen_request(&mut self, _xwm: XwmId, _window: X11Surface) {}
    fn unfullscreen_request(&mut self, _xwm: XwmId, _window: X11Surface) {}
    fn minimize_request(&mut self, _xwm: XwmId, _window: X11Surface) {}
    fn resize_request(&mut self, _xwm: XwmId, _window: X11Surface, _button: u32, _resize_edge: ResizeEdge) {}
    fn move_request(&mut self, _xwm: XwmId, _window: X11Surface, _button: u32) {}
}

// ── XWaylandShellHandler implementation ──────────────────────────────────────

impl XWaylandShellHandler for AuraCompositorState {
    fn xwayland_shell_state(&mut self) -> &mut smithay::wayland::xwayland_shell::XWaylandShellState {
        &mut self.xwayland_shell_state
    }
}
