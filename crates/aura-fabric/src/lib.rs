//! AuraOS Fabric
//!
//! The Fabric is the invisible distributed compute mesh that connects
//! human-centric AuraOS devices to agent-centric hub computers.
//!
//! When a human-centric OS needs to run app logic, it asks the Fabric:
//! "Who on this network can run com.southwest.flights logic layer?"
//!
//! The Fabric finds the best available hub, establishes a secure session,
//! and routes all Logic + Data layer calls through it transparently.
//! The UI stays on the local device. The user never knows or cares.
//!
//! If no hub is found → falls back to local execution automatically.

pub mod discovery;
pub mod trust;
pub mod session;
pub mod router;
pub mod identity;
pub mod protocol;

pub use discovery::{FabricDiscovery, HubNode};
pub use trust::TrustTier;
pub use session::FabricSession;
pub use router::FabricRouter;
pub use protocol::{FabricConn, FabricMsgType, Frame, FABRIC_PORT};
