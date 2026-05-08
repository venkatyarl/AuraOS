//! AuraOS Power Management Daemon
//!
//! Replaces systemd-logind and UPower.
//! Monitors battery, thermal, backlight, AC adapter, lid state.
//! Publishes state to the bus so the shell and companion can react.

use aura_power::{Battery, Backlight, ThermalZone, PowerProfileManager, AcAdapter, LidSwitch};
use aura_bus::client::OptionalBusClient;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Power Management starting...");

    let _state_dir = std::env::var("AURA_POWER_STATE_DIR")
        .unwrap_or_else(|_| "/var/lib/auraos/power".to_string());
    let _ = std::fs::create_dir_all(&_state_dir);

    let mut bus = OptionalBusClient::connect("aura-power");
    let mut profiles = PowerProfileManager::new();
    let mut lid = LidSwitch::detect();

    // Initial scan
    let batteries = Battery::enumerate();
    let backlights = Backlight::enumerate();
    let thermal_zones = ThermalZone::enumerate();
    let adapters = AcAdapter::enumerate();

    if batteries.is_empty() {
        println!("  No battery detected");
    } else {
        for bat in &batteries {
            println!("  Battery {}: {}% — {:?}", bat.name, bat.capacity_percent, bat.status);
            if let Some(mins) = bat.time_remaining_minutes() {
                println!("    Time remaining: {}h {}m", mins / 60, mins % 60);
            }
        }
    }

    if let Some(ref l) = lid {
        println!("  Lid: {:?}", l.state);
    }

    if backlights.is_empty() {
        println!("  No backlight detected");
    } else {
        for bl in &backlights {
            println!("  Backlight {}: {:?}%", bl.name(), bl.percent());
        }
    }

    if thermal_zones.is_empty() {
        println!("  No thermal zones detected");
    } else {
        for zone in &thermal_zones {
            let c = zone.temp_millicelsius / 1000;
            println!("  Thermal {}: {}°C — {:?}", zone.name, c, zone.status);
            for trip in &zone.trip_points {
                println!("    Trip point: {} @ {}°C", trip.kind, trip.temp_millicelsius / 1000);
            }
        }
    }

    if adapters.is_empty() {
        println!("  No AC adapter detected");
    } else {
        for adp in &adapters {
            println!("  AC {}: {:?}", adp.name, adp.status);
        }
    }

    // Auto-select power profile
    let auto_profile = PowerProfileManager::auto_select(&batteries);
    if let Err(e) = profiles.set(auto_profile) {
        log::warn!("Failed to set initial power profile: {e}");
    }

    bus.publish("power.ready", serde_json::json!({
        "batteries": batteries.len(),
        "backlights": backlights.len(),
        "thermal_zones": thermal_zones.len(),
        "ac_adapters": adapters.len(),
        "has_lid": lid.is_some(),
        "profile": format!("{:?}", auto_profile),
    }));

    println!("  Power management ready.");

    // Main monitoring loop
    let mut last_battery_status = batteries.first().map(|b| (b.status, b.capacity_percent));
    let mut last_thermal_status = thermal_zones.first().map(|z| (z.name.clone(), z.status));
    let mut last_ac_status = adapters.first().map(|a| a.status);
    let mut last_lid_state = lid.as_ref().map(|l| l.state);

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-power] SIGTERM received — shutting down gracefully");
            break;
        }

        std::thread::sleep(Duration::from_secs(10));

        // Battery monitoring
        let batteries = Battery::enumerate();
        if let Some(bat) = batteries.first() {
            let current = (bat.status, bat.capacity_percent);
            if Some(current) != last_battery_status {
                log::info!("Battery: {}% — {:?}", bat.capacity_percent, bat.status);

                let event = match bat.status {
                    aura_power::BatteryStatus::Charging => "power.battery.charging",
                    aura_power::BatteryStatus::Discharging => "power.battery.discharging",
                    aura_power::BatteryStatus::Full => "power.battery.full",
                    _ => "power.battery.changed",
                };

                bus.publish(event, serde_json::json!({
                    "capacity": bat.capacity_percent,
                    "status": format!("{:?}", bat.status),
                }));

                // Auto-switch profile on AC/battery change
                let new_profile = PowerProfileManager::auto_select(&batteries);
                if new_profile != profiles.current() {
                    let _ = profiles.set(new_profile);
                    bus.publish("power.profile.changed", serde_json::json!({
                        "profile": format!("{:?}", new_profile),
                    }));
                }

                last_battery_status = Some(current);
            }

            // Low battery warning
            if bat.capacity_percent < 15 && bat.status == aura_power::BatteryStatus::Discharging {
                bus.publish("power.battery_low", serde_json::json!({
                    "capacity": bat.capacity_percent,
                }));
            }
        }

        // Thermal monitoring
        let thermal_zones = ThermalZone::enumerate();
        if let Some(zone) = thermal_zones.first() {
            let current = (zone.name.clone(), zone.status);
            if Some(&current) != last_thermal_status.as_ref() {
                if matches!(zone.status, aura_power::ThermalStatus::Hot | aura_power::ThermalStatus::Critical) {
                    log::warn!("Thermal alert: {} is {:?} ({}°C)", zone.name, zone.status, zone.temp_millicelsius / 1000);
                    bus.publish("power.thermal.alert", serde_json::json!({
                        "zone": zone.name,
                        "temp_c": zone.temp_millicelsius / 1000,
                        "status": format!("{:?}", zone.status),
                    }));
                }
                last_thermal_status = Some(current);
            }
        }

        // AC adapter monitoring
        let adapters = AcAdapter::enumerate();
        if let Some(adapter) = adapters.first() {
            let current = adapter.status;
            if Some(current) != last_ac_status {
                log::info!("AC adapter: {:?}", current);
                bus.publish("power.ac.changed", serde_json::json!({
                    "status": format!("{:?}", current),
                }));
                last_ac_status = Some(current);
            }
        }

        // Lid monitoring
        if let Some(ref mut l) = lid {
            l.refresh();
            let current = l.state;
            if Some(current) != last_lid_state {
                log::info!("Lid: {:?}", current);
                match current {
                    aura_power::LidState::Closed => {
                        bus.publish("power.lid.closed", serde_json::Value::Null);
                    }
                    aura_power::LidState::Open => {
                        bus.publish("power.lid.open", serde_json::Value::Null);
                    }
                    _ => {}
                }
                last_lid_state = Some(current);
            }
        }
    }
}
