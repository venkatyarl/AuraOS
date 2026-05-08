use chrono::{DateTime, Utc};
use std::net::{ToSocketAddrs, UdpSocket};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-time] Starting...");

    // Try NTP sync on startup
    match sync_ntp("pool.ntp.org:123") {
        Ok(dt) => log::info!("Time synchronized: {}", dt),
        Err(e) => log::warn!("NTP sync failed (expected in Docker/offline): {}", e),
    }

    // Periodic sync loop
    let mut countdown = 3600u64;
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-time] Shutting down");
            break;
        }
        thread::sleep(Duration::from_secs(1));
        countdown -= 1;
        if countdown == 0 {
            if let Ok(dt) = sync_ntp("pool.ntp.org:123") {
                log::info!("Periodic time sync: {}", dt);
            }
            countdown = 3600;
        }
    }
}

fn sync_ntp(server: &str) -> Result<DateTime<Utc>, Box<dyn std::error::Error>> {
    log::debug!("NTP sync starting for server: {}", server);
    let addr = server.to_socket_addrs()?.next().ok_or("No addresses")?;
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(Duration::from_secs(5)))?;

    // SNTP request packet (48 bytes)
    let mut req = [0u8; 48];
    req[0] = 0x1b; // LI=0, VN=3, Mode=3 (client)
    socket.send_to(&req, addr)?;
    log::debug!("NTP request sent to {}", addr);

    let mut resp = [0u8; 48];
    let (len, _) = socket.recv_from(&mut resp)?;
    if len < 48 {
        log::warn!("NTP short response: {} bytes", len);
        return Err("Short response".into());
    }

    // Extract transmit timestamp (bytes 40-47)
    let seconds = u32::from_be_bytes([resp[40], resp[41], resp[42], resp[43]]) as u64;
    let fraction = u32::from_be_bytes([resp[44], resp[45], resp[46], resp[47]]) as u64;

    // NTP epoch is 1900-01-01, Unix epoch is 1970-01-01
    // Difference: 2208988800 seconds
    let ntp_epoch_offset = 2208988800u64;
    let unix_seconds = seconds.saturating_sub(ntp_epoch_offset);
    let nanos = ((fraction * 1_000_000_000) >> 32) as u32;

    let dt = DateTime::from_timestamp(unix_seconds as i64, nanos).ok_or("Invalid timestamp")?;

    // Set system time (requires root)
    #[cfg(target_os = "linux")]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let new_time = UNIX_EPOCH + Duration::from_secs(unix_seconds) + Duration::from_nanos(nanos as u64);
        // Note: libc::clock_settime requires root; skip in Docker
        let _ = unsafe { libc::clock_settime(libc::CLOCK_REALTIME, &libc::timespec {
            tv_sec: unix_seconds as i64,
            tv_nsec: nanos as i64,
        }) };
    }

    log::debug!("NTP sync complete: {}", dt);
    Ok(dt)
}
