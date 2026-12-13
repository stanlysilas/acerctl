//! Opt-in, session-scoped software remapping for the built-in PS/2 keyboard.
//!
//! This is generic Linux input handling, not an Acer firmware FlexiKey interface.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, Device, EventType, InputEvent, KeyCode};

const TEST_WINDOW: Duration = Duration::from_secs(10);
const SESSION_LEASE: Duration = Duration::from_secs(5);
const LOOP_DELAY: Duration = Duration::from_millis(8);
const DEVICE_PATH_PREFIX: &str = "isa0060/serio0/";
const DEVICE_NAME: &str = "AT Translated Set 2 keyboard";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mapping {
    pub source: u16,
    pub targets: Vec<u16>,
}

enum Command {
    Test(Mapping, mpsc::SyncSender<Result<(), String>>),
    Activate(Mapping, mpsc::SyncSender<Result<(), String>>),
    Confirm(mpsc::SyncSender<Result<(), String>>),
    KeepAlive,
    Stop,
}

struct Worker {
    sender: mpsc::Sender<Command>,
    thread: Option<JoinHandle<()>>,
    alive: Arc<AtomicBool>,
}

pub struct KeyboardRemapManager {
    worker: Mutex<Option<Worker>>,
    status: Arc<Mutex<String>>,
}

impl Default for KeyboardRemapManager {
    fn default() -> Self {
        Self {
            worker: Mutex::new(None),
            status: Arc::new(Mutex::new("Key remapping is off".into())),
        }
    }
}

impl KeyboardRemapManager {
    pub fn status(&self) -> String {
        self.status
            .lock()
            .map(|status| status.clone())
            .unwrap_or_else(|_| "Key remapping status is unavailable".into())
    }

    pub fn test(&self, mapping: Mapping) -> Result<(), String> {
        validate_mapping(&mapping)?;
        let mut worker = self
            .worker
            .lock()
            .map_err(|_| "Key remapping is unavailable".to_owned())?;
        if worker
            .as_ref()
            .is_some_and(|worker| !worker.alive.load(Ordering::Acquire))
        {
            if let Some(mut stopped) = worker.take() {
                if let Some(join) = stopped.thread.take() {
                    let _ = join.join();
                }
            }
        }

        if let Some(worker) = worker.as_ref() {
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            worker
                .sender
                .send(Command::Test(mapping, reply_tx))
                .map_err(|_| "The keyboard remapping worker has stopped. Try again.".to_owned())?;
            return reply_rx.recv_timeout(Duration::from_secs(2)).map_err(|_| {
                "The keyboard remapping worker did not respond. Try again.".to_owned()
            })?;
        }

        self.spawn_worker(&mut worker, mapping, false)
    }

    pub fn activate(&self, mapping: Mapping) -> Result<(), String> {
        validate_mapping(&mapping)?;
        let mut worker = self
            .worker
            .lock()
            .map_err(|_| "Key remapping is unavailable".to_owned())?;
        if worker
            .as_ref()
            .is_some_and(|worker| !worker.alive.load(Ordering::Acquire))
        {
            if let Some(mut stopped) = worker.take() {
                if let Some(join) = stopped.thread.take() {
                    let _ = join.join();
                }
            }
        }

        if let Some(worker) = worker.as_ref() {
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            worker
                .sender
                .send(Command::Activate(mapping, reply_tx))
                .map_err(|_| "The keyboard remapping worker has stopped. Try again.".to_owned())?;
            return reply_rx.recv_timeout(Duration::from_secs(2)).map_err(|_| {
                "The keyboard remapping worker did not respond. Try again.".to_owned()
            })?;
        }

        self.spawn_worker(&mut worker, mapping, true)
    }

    pub fn confirm(&self) -> Result<(), String> {
        let worker = self
            .worker
            .lock()
            .map_err(|_| "Key remapping is unavailable".to_owned())?;
        let worker = worker
            .as_ref()
            .ok_or_else(|| "There is no mapping test to confirm".to_owned())?;
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        worker
            .sender
            .send(Command::Confirm(reply_tx))
            .map_err(|_| "The keyboard remapping worker has stopped. Try again.".to_owned())?;
        reply_rx
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| "The keyboard remapping worker did not respond. Try again.".to_owned())?
    }

    pub fn keep_alive(&self) {
        if let Ok(worker) = self.worker.lock() {
            if let Some(worker) = worker.as_ref() {
                let _ = worker.sender.send(Command::KeepAlive);
            }
        }
    }

    pub fn stop(&self) {
        if let Ok(mut worker) = self.worker.lock() {
            if let Some(mut worker) = worker.take() {
                let _ = worker.sender.send(Command::Stop);
                if let Some(join) = worker.thread.take() {
                    let _ = join.join();
                }
            }
        }
        set_status(&self.status, "Key remapping is off");
    }

    fn spawn_worker(
        &self,
        slot: &mut Option<Worker>,
        mapping: Mapping,
        active: bool,
    ) -> Result<(), String> {
        let (sender, receiver) = mpsc::channel();
        let status = Arc::clone(&self.status);
        let alive = Arc::new(AtomicBool::new(true));
        let thread_alive = Arc::clone(&alive);
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let thread = thread::Builder::new()
            .name("acerctl-key-remap".into())
            .spawn(move || run_worker(mapping, active, receiver, status, thread_alive, ready_tx))
            .map_err(|error| format!("Could not start the key remapping worker: {error}"))?;
        *slot = Some(Worker {
            sender,
            thread: Some(thread),
            alive,
        });

        match ready_rx.recv_timeout(Duration::from_secs(4)) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) => {
                if let Some(mut worker) = slot.take() {
                    if let Some(join) = worker.thread.take() {
                        let _ = join.join();
                    }
                }
                Err(error)
            }
            Err(_) => {
                if let Some(mut worker) = slot.take() {
                    let _ = worker.sender.send(Command::Stop);
                    if let Some(join) = worker.thread.take() {
                        let _ = join.join();
                    }
                }
                Err("The keyboard remapping worker did not become ready".into())
            }
        }
    }
}

impl Drop for KeyboardRemapManager {
    fn drop(&mut self) {
        if let Ok(slot) = self.worker.get_mut() {
            if let Some(worker) = slot.take() {
                let _ = worker.sender.send(Command::Stop);
            }
        }
    }
}

pub fn internal_keyboard_status() -> String {
    match find_internal_keyboard() {
        Ok((_, name)) => format!("Built-in keyboard available: {name}"),
        Err(error) => error,
    }
}

fn find_internal_keyboard() -> Result<(Device, String), String> {
    let entries = fs::read_dir("/sys/class/input")
        .map_err(|error| format!("Could not inspect input devices: {error}"))?;
    for entry in entries.flatten() {
        let event_name = entry.file_name().to_string_lossy().into_owned();
        if !event_name.starts_with("event") {
            continue;
        }
        let device_path = entry.path().join("device");
        let physical_path = fs::read_to_string(device_path.join("phys")).unwrap_or_default();
        let device_name = fs::read_to_string(device_path.join("name")).unwrap_or_default();
        if !physical_path.trim().starts_with(DEVICE_PATH_PREFIX)
            || device_name.trim() != DEVICE_NAME
        {
            continue;
        }
        let path = Path::new("/dev/input").join(event_name);
        let device = Device::open(&path)
            .map_err(|error| format!("Could not read the built-in keyboard: {error}"))?;
        let has_keyboard_keys = device
            .supported_keys()
            .is_some_and(|keys| keys.contains(KeyCode::KEY_A) && keys.contains(KeyCode::KEY_ENTER));
        if has_keyboard_keys {
            return Ok((device, DEVICE_NAME.to_owned()));
        }
    }
    Err(
        "No supported built-in PS/2 keyboard was found. External keyboards are not captured."
            .into(),
    )
}

fn validate_mapping(mapping: &Mapping) -> Result<(), String> {
    if !safe_source_key(mapping.source) {
        return Err("Choose a non-critical source key. Escape, modifiers, Enter, Tab, and Backspace are protected.".into());
    }
    if mapping.targets.len() > 4 {
        return Err("A mapping can contain at most four target keys".into());
    }
    let mut seen = std::collections::HashSet::new();
    if mapping
        .targets
        .iter()
        .any(|target| !allowed_target_key(*target) || !seen.insert(*target))
    {
        return Err("The target combination contains an unsupported or repeated key".into());
    }
    if !mapping.targets.is_empty() && mapping.targets.iter().all(|target| is_modifier(*target)) {
        return Err("Add a non-modifier key to the target combination".into());
    }
    if dangerous_system_chord(&mapping.targets) {
        return Err("Ctrl+Alt+Backspace, Ctrl+Alt+Delete, and Ctrl+Alt+F-key shortcuts are reserved for system safety".into());
    }
    Ok(())
}

fn safe_source_key(code: u16) -> bool {
    allowed_target_key(code)
        && !matches!(
            code,
            1 | 14
                | 15
                | 28
                | 29
                | 42
                | 54
                | 56
                | 96
                | 97
                | 99
                | 100
                | 125
                | 126
                | 116
                | 142
                | 143
                | 150
                | 152
                | 153
                | 154
                | 155
                | 156
                | 157
                | 158
                | 159
        )
}

fn is_modifier(code: u16) -> bool {
    matches!(code, 29 | 42 | 54 | 56 | 97 | 100 | 125 | 126)
}

fn allowed_target_key(code: u16) -> bool {
    matches!(code, 1 | 14 | 15 | 28)
        || (2..=13).contains(&code)
        || (16..=27).contains(&code)
        || (30..=41).contains(&code)
        || (43..=53).contains(&code)
        || (55..=58).contains(&code)
        || (59..=68).contains(&code)
        || (71..=83).contains(&code)
        || (87..=88).contains(&code)
        || (96..=111).contains(&code)
        || ((113..=119).contains(&code) && code != 116)
        || (125..=126).contains(&code)
        || (183..=194).contains(&code)
}

fn dangerous_system_chord(targets: &[u16]) -> bool {
    let control = targets.iter().any(|code| matches!(*code, 29 | 97));
    let alt = targets.iter().any(|code| matches!(*code, 56 | 100));
    let terminal_key = targets
        .iter()
        .any(|code| matches!(*code, 59..=68 | 87 | 88));
    control && alt && (targets.contains(&14) || targets.contains(&111) || terminal_key)
}

fn run_worker(
    initial: Mapping,
    initially_active: bool,
    receiver: mpsc::Receiver<Command>,
    status: Arc<Mutex<String>>,
    alive: Arc<AtomicBool>,
    ready: mpsc::SyncSender<Result<(), String>>,
) {
    let result = run_worker_inner(initial, initially_active, receiver, &status, ready);
    if let Err(error) = result {
        set_status(&status, &format!("Key remapping stopped: {error}"));
    }
    alive.store(false, Ordering::Release);
}

fn run_worker_inner(
    initial: Mapping,
    initially_active: bool,
    receiver: mpsc::Receiver<Command>,
    status: &Arc<Mutex<String>>,
    ready: mpsc::SyncSender<Result<(), String>>,
) -> Result<(), String> {
    let (mut device, name) = match find_internal_keyboard() {
        Ok(found) => found,
        Err(error) => {
            let _ = ready.send(Err(error.clone()));
            return Err(error);
        }
    };
    let supported = match device.supported_keys() {
        Some(supported) => supported,
        None => {
            let error = "The built-in keyboard does not report supported keys".to_owned();
            let _ = ready.send(Err(error.clone()));
            return Err(error);
        }
    };
    let supported_codes = supported
        .iter()
        .map(|key| key.0)
        .collect::<std::collections::HashSet<_>>();
    let mut virtual_keys = AttributeSet::<KeyCode>::new();
    for key in supported.iter() {
        virtual_keys.insert(key);
    }
    for code in 1..=194 {
        if allowed_target_key(code) {
            virtual_keys.insert(KeyCode::new(code));
        }
    }
    let builder = match VirtualDevice::builder() {
        Ok(builder) => builder,
        Err(error) => {
            let error = format!("Could not open /dev/uinput: {error}");
            let _ = ready.send(Err(error.clone()));
            return Err(error);
        }
    };
    let builder = match builder
        .name("AcerCtl Software Key Remapping")
        .with_keys(&virtual_keys)
    {
        Ok(builder) => builder,
        Err(error) => {
            let error = format!("Could not configure the virtual keyboard: {error}");
            let _ = ready.send(Err(error.clone()));
            return Err(error);
        }
    };
    let mut virtual_device = match builder.build() {
        Ok(device) => device,
        Err(error) => {
            let error = format!("Could not create the virtual keyboard: {error}");
            let _ = ready.send(Err(error.clone()));
            return Err(error);
        }
    };

    let device_supports_source = device
        .supported_keys()
        .is_some_and(|keys| keys.contains(KeyCode::new(initial.source)));
    if !device_supports_source {
        let error = "The selected source key is not supported by the built-in keyboard".to_owned();
        let _ = ready.send(Err(error.clone()));
        return Err(error);
    }

    device.set_nonblocking(true).map_err(|error| {
        let error = format!("Could not read the built-in keyboard: {error}");
        let _ = ready.send(Err(error.clone()));
        error
    })?;
    device.grab().map_err(|error| {
        let error = format!("Could not safely grab the built-in keyboard: {error}");
        let _ = ready.send(Err(error.clone()));
        error
    })?;
    let _ = ready.send(Ok(()));

    let mut current = initially_active.then_some(initial.clone());
    let mut pending = (!initially_active).then_some((initial, Instant::now() + TEST_WINDOW));
    let mut last_keepalive = Instant::now();
    let mut physical_outputs: HashMap<u16, Vec<u16>> = HashMap::new();
    let mut virtual_holds: HashMap<u16, u32> = HashMap::new();
    let mut pressed = std::collections::HashSet::<u16>::new();

    if pending.is_some() {
        set_status(
            status,
            &format!("Testing on {name}. Confirm within 10 seconds; otherwise it will turn off."),
        );
    } else {
        set_status(status, &format!("Software remapping is active on {name}"));
    }

    let mut stop_reason = "Key remapping is off".to_owned();
    'worker: loop {
        match receiver.recv_timeout(LOOP_DELAY) {
            Ok(Command::KeepAlive) => last_keepalive = Instant::now(),
            Ok(Command::Test(mapping, reply)) => {
                if !supported_codes.contains(&mapping.source) {
                    let _ = reply.send(Err(
                        "The selected source key is not supported by the built-in keyboard".into(),
                    ));
                    continue;
                }
                pending = Some((mapping, Instant::now() + TEST_WINDOW));
                let _ = reply.send(Ok(()));
                set_status(
                    status,
                    &format!(
                        "Testing on {name}. Confirm within 10 seconds; otherwise it will restore the previous mapping."
                    ),
                );
            }
            Ok(Command::Activate(mapping, reply)) => {
                if !supported_codes.contains(&mapping.source) {
                    let _ = reply.send(Err(
                        "The selected source key is not supported by the built-in keyboard".into(),
                    ));
                    continue;
                }
                current = Some(mapping);
                pending = None;
                let _ = reply.send(Ok(()));
                set_status(status, &format!("Software remapping is active on {name}"));
            }
            Ok(Command::Confirm(reply)) => {
                if let Some((mapping, _)) = pending.take() {
                    current = Some(mapping);
                    set_status(status, &format!("Software remapping is active on {name}"));
                    let _ = reply.send(Ok(()));
                } else {
                    let _ = reply.send(Err("There is no mapping test to confirm".into()));
                }
            }
            Ok(Command::Stop) => break,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                stop_reason =
                    "The desktop service disconnected; keyboard remapping was released".into();
                break;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }

        if last_keepalive.elapsed() >= SESSION_LEASE {
            stop_reason =
                "The desktop service heartbeat expired; keyboard remapping was released".into();
            break;
        }
        if pending
            .as_ref()
            .is_some_and(|(_, deadline)| Instant::now() >= *deadline)
        {
            pending = None;
            if current.is_none() {
                stop_reason = "The test timed out; keyboard remapping was released".into();
                break;
            }
            set_status(
                status,
                &format!("The test timed out; previous mapping restored on {name}"),
            );
        }

        match device.fetch_events() {
            Ok(events) => {
                for event in events {
                    if event.event_type() != EventType::KEY {
                        continue;
                    }
                    let code = event.code();
                    match event.value() {
                        1 => {
                            pressed.insert(code);
                        }
                        0 => {
                            pressed.remove(&code);
                        }
                        _ => {}
                    }
                    if emergency_chord(&pressed) {
                        stop_reason =
                            "Emergency shortcut pressed; keyboard remapping was released".into();
                        break 'worker;
                    }
                    let held_for_key = match event.value() {
                        1 => {
                            if physical_outputs.contains_key(&code) {
                                physical_outputs.get(&code).cloned().unwrap_or_default()
                            } else {
                                let outputs = pending
                                    .as_ref()
                                    .map(|(mapping, _)| mapping)
                                    .or(current.as_ref())
                                    .filter(|mapping| mapping.source == code)
                                    .map(|mapping| mapping.targets.clone())
                                    .unwrap_or_else(|| vec![code]);
                                physical_outputs.insert(code, outputs.clone());
                                update_holds(
                                    &mut virtual_holds,
                                    &outputs,
                                    true,
                                    &mut virtual_device,
                                )?;
                                Vec::new()
                            }
                        }
                        0 => {
                            let outputs =
                                physical_outputs.remove(&code).unwrap_or_else(|| vec![code]);
                            update_holds(&mut virtual_holds, &outputs, false, &mut virtual_device)?;
                            Vec::new()
                        }
                        2 => physical_outputs
                            .get(&code)
                            .cloned()
                            .unwrap_or_else(|| vec![code]),
                        _ => Vec::new(),
                    };
                    if event.value() == 2 {
                        emit_repeats(&held_for_key, &mut virtual_device)?;
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => {
                stop_reason = format!("Could not read the built-in keyboard: {error}");
                break;
            }
        }
    }

    release_all(&mut virtual_holds, &mut virtual_device);
    let _ = device.ungrab();
    set_status(status, &stop_reason);
    Ok(())
}

fn update_holds(
    holds: &mut HashMap<u16, u32>,
    outputs: &[u16],
    pressed: bool,
    virtual_device: &mut VirtualDevice,
) -> Result<(), String> {
    let mut events = Vec::new();
    if pressed {
        for code in outputs {
            let count = holds.entry(*code).or_insert(0);
            if *count == 0 {
                events.push(InputEvent::new(EventType::KEY.0, *code, 1));
            }
            *count += 1;
        }
    } else {
        for code in outputs.iter().rev() {
            if let Some(count) = holds.get_mut(code) {
                if *count <= 1 {
                    events.push(InputEvent::new(EventType::KEY.0, *code, 0));
                    holds.remove(code);
                } else {
                    *count -= 1;
                }
            } else {
                events.push(InputEvent::new(EventType::KEY.0, *code, 0));
            }
        }
    }
    if !events.is_empty() {
        virtual_device
            .emit(&events)
            .map_err(|error| format!("Could not send a remapped key event: {error}"))?;
    }
    Ok(())
}

fn emit_repeats(outputs: &[u16], virtual_device: &mut VirtualDevice) -> Result<(), String> {
    let Some(code) = outputs.last() else {
        return Ok(());
    };
    virtual_device
        .emit(&[InputEvent::new(EventType::KEY.0, *code, 2)])
        .map_err(|error| format!("Could not send a repeated key event: {error}"))
}

fn release_all(holds: &mut HashMap<u16, u32>, virtual_device: &mut VirtualDevice) {
    let events = holds
        .drain()
        .map(|(code, _)| InputEvent::new(EventType::KEY.0, code, 0))
        .collect::<Vec<_>>();
    if !events.is_empty() {
        let _ = virtual_device.emit(&events);
    }
}

fn emergency_chord(pressed: &std::collections::HashSet<u16>) -> bool {
    let control = pressed.contains(&29) || pressed.contains(&97);
    let alt = pressed.contains(&56) || pressed.contains(&100);
    control && alt && pressed.contains(&14)
}

fn set_status(status: &Arc<Mutex<String>>, value: &str) {
    if let Ok(mut status) = status.lock() {
        *status = value.to_owned();
    }
}
