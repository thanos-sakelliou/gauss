//! Both native front ends restore the same per-device settings when their UI is absent.
use super::{build_akko_packet, LightingHid, LightingIndicator};
use serde::Deserialize;
use serde_json::Value;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{collections::HashMap, fs, path::PathBuf, sync::Mutex, thread, time::Duration};

pub(super) static RESTORE: Mutex<()> = Mutex::new(());
static FILE_IO: Mutex<()> = Mutex::new(());
// Gauss has one active keyboard. Cache the opt-in to avoid reading the settings file on every tick.
static WATCH_DEVICE: AtomicU32 = AtomicU32::new(0);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    device_id: u32,
    data: Option<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Store {
    enabled: bool,
    class_o8: bool,
    slots: HashMap<u8, Slot>,
}

#[derive(Deserialize, PartialEq)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Slot {
    wire: [u8; 7],
    side_wire: Option<[u8; 7]>,
    indicator_wire: [u8; 7],
    led_power_off: bool,
    per_key_rgb: HashMap<u8, Color>,
    indicator_base: Option<HashMap<u8, Color>>,
}

fn path(device_id: u32) -> Result<PathBuf, String> {
    let dir = std::env::var_os("APPDATA").ok_or("Missing APPDATA")?;
    Ok(PathBuf::from(dir)
        .join("Gauss")
        .join(format!("profile-lighting-{device_id}.json")))
}

pub fn access(request: Request) -> Result<Value, String> {
    let _guard = FILE_IO.lock().map_err(|e| e.to_string())?;
    let file = path(request.device_id)?;
    let writing = request.data.is_some();
    let data = if let Some(data) = request.data {
        let _: Store = serde_json::from_value(data.clone()).map_err(|e| e.to_string())?;
        fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
        let temp = file.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, data.to_string()).map_err(|e| e.to_string())?;
        fs::rename(temp, file).map_err(|e| e.to_string())?;
        data
    } else {
        match fs::read(file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string())?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Value::Null,
            Err(e) => return Err(e.to_string()),
        }
    };
    let enabled = data.get("enabled").and_then(Value::as_bool) == Some(true);
    WATCH_DEVICE.store(
        if enabled { request.device_id } else { 0 },
        Ordering::Relaxed,
    );
    Ok(if writing { Value::Null } else { data })
}

// When the editor is absent, only poll a connected, opted-in device.
// Slow down on sleep, contention or a missed reply. Never queue catch-up reads.
const IDLE: Duration = Duration::from_millis(500);
const USB: Duration = Duration::from_millis(100);
const RECEIVER: Duration = Duration::from_millis(250);

// Route notifications and fallback reads through one worker. A burst only
// needs one wakeup: the receiver will report the latest slot.
static WATCHER: std::sync::OnceLock<thread::Thread> = std::sync::OnceLock::new();
static LAST_NOTICE: Mutex<Option<std::time::Instant>> = Mutex::new(None);

fn receiver_period(id: u32, last_notice: Option<Duration>) -> Duration {
    if id == 4212 && last_notice.is_some_and(|age| age < Duration::from_secs(30)) {
        Duration::from_secs(1)
    } else {
        RECEIVER
    }
}

pub fn watch_background(check: impl Fn(u32, &mut Duration) + Send + 'static) {
    thread::spawn(move || {
        let _ = WATCHER.set(thread::current());
        loop {
            let tick = std::time::Instant::now();
            let id = WATCH_DEVICE.load(Ordering::Relaxed);
            let mut period = IDLE;
            if id != 0 {
                check(id, &mut period);
            }
            thread::park_timeout(period.checked_sub(tick.elapsed()).unwrap_or(period));
        }
    });
}

fn changed_slot(reply: &[u8], previous: u8) -> Option<u8> {
    match reply {
        [0x84, slot @ 0..=3, ..] if *slot != previous => Some(*slot),
        _ => None,
    }
}

// SET_LEDPARAM uses seven payload bytes and a checksum at byte 8, unlike profile commands.
fn rgb_packet(cmd: u8, args: &[u8; 7]) -> [u8; 64] {
    let mut packet = [0; 64];
    packet[0] = cmd;
    packet[1..8].copy_from_slice(args);
    packet[8] = packet[..8]
        .iter()
        .fold(255u8, |sum, b| sum.wrapping_sub(*b));
    packet
}

fn merge_picture(
    colors: &mut [[u8; 3]; 128],
    base: &HashMap<u8, Color>,
    indicator: Option<&LightingIndicator>,
    slot: usize,
) {
    for (&idx, c) in base {
        if let Some(key) = colors.get_mut(idx as usize) {
            *key = [c.r, c.g, c.b];
        }
    }
    if let Some(ind) = indicator {
        let key = if ind.target_mode == "singleKey" {
            ind.single_key_idx
        } else {
            ind.profile_keys[slot]
        };
        if let Some(led) = colors.get_mut(key as usize) {
            *led = ind.slot_colors[slot];
        }
    }
}

fn receiver_ready(status: &[u8]) -> bool {
    // F7 reports online state, send availability, pairing mask and RF boot mode.
    status.len() >= 9
        && status[3] == 0
        && status[5] == 1
        && matches!(status[6], 1 | 3)
        && status[8] != 1
}

impl LightingHid {
    pub fn wake_receiver_watcher(&self) -> bool {
        let Some(worker) = WATCHER.get() else { return false };
        if WATCH_DEVICE.load(Ordering::Relaxed) != 4212
            || self.lighting_device() != (4212, false)
            || self.connection_type() != "24g"
        {
            return false;
        }
        if let Ok(mut last) = LAST_NOTICE.lock() {
            *last = Some(std::time::Instant::now());
        }
        worker.unpark();
        true
    }

    pub fn background_profile_change(
        &self,
        id: u32,
        previous: u8,
        period: &mut Duration,
    ) -> Option<u8> {
        if self.lighting_device() != (id, false) || WATCH_DEVICE.load(Ordering::Relaxed) != id {
            return None;
        }
        let link = self.connection_type();
        let _restore = RESTORE.try_lock().ok()?;
        let guard = self.config_dev.try_lock().ok()?;
        let device = guard.as_ref()?;
        let packet = build_akko_packet(0x84, &[]);
        let reply = match link.as_str() {
            "usb" => super::transact_one(device, 0, &packet, 6, None).ok()?,
            "24g" if !self.dongle_legacy_fb.load(Ordering::Relaxed) => {
                *period = Duration::from_secs(1);
                let mut status = [0; 64];
                status[0] = 0xf7;
                if !receiver_ready(&super::transact_one(device, 0, &status, 10, None).ok()?) {
                    return None;
                }
                // The normal receiver transport takes the config lock itself.
                drop(guard);
                self.transact_framed_cmd(&packet, 16, Some(0x84)).ok()?
            }
            _ => return None,
        };
        if self.lighting_device() != (id, false) || WATCH_DEVICE.load(Ordering::Relaxed) != id {
            return None;
        }
        if matches!(reply.as_slice(), [0x84, 0..=3, ..]) {
            *period = if link == "usb" {
                USB
            } else {
                let age = LAST_NOTICE.lock().ok().and_then(|t| t.map(|time| time.elapsed()));
                receiver_period(id, age)
            };
        }
        changed_slot(&reply, previous)
    }

    // False means the existing standalone indicator should handle this switch.
    pub fn restore_profile_lighting(
        &self,
        profile: u8,
        indicator: Option<&LightingIndicator>,
    ) -> Result<bool, String> {
        let _guard = RESTORE.lock().map_err(|e| e.to_string())?;
        let (id, yc) = self.lighting_device();
        let data = access(Request {
            device_id: id,
            data: None,
        })?;
        if data.is_null() {
            return Ok(false);
        }
        let store: Store = serde_json::from_value(data).map_err(|e| e.to_string())?;
        if !store.enabled || profile > 3 {
            return Ok(false);
        }
        let Some(slot) = store.slots.get(&profile) else {
            return Ok(false);
        };
        // These modes require a host stream and cannot be restored as a static slot.
        if matches!(slot.wire[0], 21 | 22) {
            return Ok(false);
        }
        let wireless = self.connection_type() == "24g";
        let read = |cmd, args: &[u8]| {
            let packet = build_akko_packet(cmd, args);
            let request = || self.transact_framed_cmd(&packet, 16, Some(cmd));
            // An RF reply can arrive after the initial timeout. Only retry reads.
            match request() {
                Err(_) if wireless && self.lighting_device().0 == id => {
                    thread::sleep(Duration::from_millis(100));
                    request()
                }
                result => result,
            }
        };
        // A newer tray, hardware or foreground-app switch can overtake a pending restore.
        let active = || -> Result<bool, String> {
            if self.lighting_device().0 != id {
                return Ok(false);
            }
            let p = read(if yc { 0x85 } else { 0x84 }, &[])?[1];
            Ok(p == if yc { profile * 4 } else { profile })
        };
        // Each write below checks the slot immediately before committing.
        // Avoid an extra round trip before the read-only preparation.
        let indicator = indicator
            .filter(|i| i.enabled && (slot.wire[0] == 13 || slot.indicator_base.is_some()));
        let wire = if indicator.is_some() {
            slot.indicator_wire
        } else {
            slot.wire
        };
        let off = slot.led_power_off && indicator.is_none();
        let power = if yc {
            let options = read(0x86, &[profile])?;
            let flags = (options[2] & !16) | ((off as u8) << 4);
            (flags != options[2])
                .then(|| build_akko_packet(0x06, &[profile, flags, options[3], options[4]]))
        } else {
            let current = read(0x85, &[])?;
            let win_lock = current[2] & 1;
            let led = off as u8;
            if store.class_o8 {
                (current[3] != led).then(|| build_akko_packet(0x05, &[0, win_lock, led]))
            } else {
                (current[1] != led).then(|| build_akko_packet(0x05, &[led, win_lock]))
            }
        };
        if let Some(packet) = power {
            if !active()? {
                return Ok(true);
            }
            self.send_framed_cmd(&packet)?;
        }
        let restore_effect = |cmd, args: [u8; 7]| -> Result<(), String> {
            if read(cmd | 0x80, &[])?[1..8] != args && active()? {
                self.send_framed_cmd(&rgb_packet(cmd, &args))?;
            }
            Ok(())
        };
        // If every slot shares the same picture, switch back to it before the
        // six-page read. Still verify and repair external changes afterwards.
        let mode_first = wireless && id == 4212 && indicator.is_none()
            && wire[0] == 13 && wire[3] >> 4 == 0 && !slot.per_key_rgb.is_empty()
            && store.slots.values().all(|other| other.per_key_rgb == slot.per_key_rgb);
        if mode_first {
            restore_effect(0x07, wire)?;
        }
        if wire[0] == 13 && wire[3] >> 4 == 0 {
            let mut colors = [[0; 3]; 128];
            let mut bytes = [0u8; 384];
            for chunk in 0..6u8 {
                let args = if yc {
                    vec![0, chunk]
                } else {
                    vec![0, 0xff, chunk]
                };
                let pkt = build_akko_packet(0x8c, &args);
                let data = self.transact_framed_cmd(&pkt, 16, None)?;
                let start = chunk as usize * 64;
                bytes[start..start + 64].copy_from_slice(&data[..64]);
            }
            for (key, rgb) in colors.iter_mut().zip(bytes.chunks_exact(3)) {
                key.copy_from_slice(rgb);
            }
            let before = colors;
            let base = indicator
                .and(slot.indicator_base.as_ref())
                .unwrap_or(&slot.per_key_rgb);
            merge_picture(&mut colors, base, indicator, profile as usize);
            if colors != before && active()? {
                self.write_per_key_rgb(&colors)?;
            }
        }
        if !mode_first {
            restore_effect(0x07, wire)?;
        }
        if let Some(side) = slot.side_wire {
            restore_effect(0x08, side)?;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_only_an_awake_ready_keyboard_receiver() {
        let ready = [0, 80, 0, 0, 0, 1, 1, 0, 0];
        assert!(receiver_ready(&ready));
        assert!(!receiver_ready(&ready[..8]));
        for (index, value) in [(3, 1), (5, 0), (6, 0), (6, 2), (8, 1)] {
            let mut status = ready;
            status[index] = value;
            assert!(!receiver_ready(&status));
        }
    }

    #[test]
    fn fallback_only_slows_for_recent_m1_notices() {
        assert_eq!(receiver_period(4212, Some(Duration::ZERO)), Duration::from_secs(1));
        assert_eq!(receiver_period(4212, Some(Duration::from_secs(30))), RECEIVER);
        assert_eq!(receiver_period(4212, None), RECEIVER);
        assert_eq!(receiver_period(3429, Some(Duration::ZERO)), RECEIVER);
    }

    #[test]
    fn background_profile_only_accepts_changed_slot_replies() {
        assert_eq!(changed_slot(&[0x84, 0, 0], 1), Some(0));
        assert_eq!(changed_slot(&[0x84, 3], 0), Some(3));
        for reply in [&[0x84, 1][..], &[0x84], &[0x87, 0], &[0x84, 4], &[]] {
            assert_eq!(changed_slot(reply, 1), None);
        }
    }

    #[test]
    fn rgb_packets_preserve_blue_and_include_it_in_the_checksum() {
        let args = [1, 2, 4, 8, 255, 17, 211];
        for cmd in [0x07, 0x08] {
            let packet = rgb_packet(cmd, &args);
            assert_eq!(packet[0], cmd);
            assert_eq!(&packet[1..8], &args);
            assert_eq!(packet[..9].iter().copied().fold(0u8, u8::wrapping_add), 255);
            assert!(packet[9..].iter().all(|&b| b == 0));
        }
    }

    #[test]
    fn restore_only_replaces_mapped_keys() {
        let mut picture = [[24, 21, 17]; 128];
        let saved = HashMap::from([
            (12, Color { r: 0, g: 33, b: 55 }),
            (200, Color { r: 1, g: 2, b: 3 }),
        ]);
        merge_picture(&mut picture, &saved, None, 0);
        assert_eq!(picture[12], [0, 33, 55]);
        assert_eq!(picture.iter().filter(|&&c| c == [24, 21, 17]).count(), 127);
    }
}
