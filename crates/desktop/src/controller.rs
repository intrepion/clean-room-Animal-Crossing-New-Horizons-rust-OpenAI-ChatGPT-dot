//! Optional platform controller bridge for the native app. The worker blocks on
//! controller events and sends only changed, bounded snapshots to its own window.
use driftwillow_desktop::pad::{self, Snapshot};
use gilrs::{Axis, Button, EventType, Gilrs};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use winit::event_loop::EventLoopProxy;

#[derive(Debug)]
pub enum PadEvent {
    Snapshot(Option<Snapshot>),
}
fn snapshot(gilrs: &Gilrs) -> Option<Snapshot> {
    let (id, pad) = gilrs.gamepads().min_by_key(|(id, _)| usize::from(*id))?;
    let mut buttons = 0;
    for (btn, mask) in [
        (Button::South, pad::SOUTH),
        (Button::East, pad::EAST),
        (Button::West, pad::WEST),
        (Button::North, pad::NORTH),
        (Button::Start, pad::START),
        (Button::Select, pad::SELECT),
        (Button::RightThumb, pad::RIGHT_THUMB),
        (Button::DPadUp, pad::UP),
        (Button::DPadDown, pad::DOWN),
        (Button::DPadLeft, pad::LEFT),
        (Button::DPadRight, pad::RIGHT),
        (Button::LeftTrigger, pad::LB),
        (Button::RightTrigger, pad::RB),
        (Button::LeftTrigger2, pad::OTHER),
        (Button::RightTrigger2, pad::OTHER),
        (Button::LeftThumb, pad::LEFT_THUMB),
        (Button::Mode, pad::OTHER),
        (Button::C, pad::OTHER),
        (Button::Z, pad::OTHER),
    ] {
        if pad.is_pressed(btn) {
            buttons |= mask;
        }
    }
    Some(Snapshot::new(
        usize::from(id),
        [
            pad.value(Axis::LeftStickX),
            -pad.value(Axis::LeftStickY),
            pad.value(Axis::RightStickX),
            -pad.value(Axis::RightStickY),
        ],
        buttons,
    ))
}
pub struct Controller {
    stop: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Controller {
    pub fn spawn(proxy: EventLoopProxy<PadEvent>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let worker = thread::spawn(move || {
            let mut gilrs = match Gilrs::new() {
                Ok(g) => g,
                Err(e) => {
                    eprintln!("Controller input unavailable: {e}");
                    return;
                }
            };
            let mut previous = snapshot(&gilrs);
            if proxy.send_event(PadEvent::Snapshot(previous)).is_err() {
                return;
            }
            while !flag.load(Ordering::Relaxed) {
                let event = gilrs.next_event_blocking(Some(Duration::from_millis(250)));
                if let Some(event) = event
                    && matches!(event.event, EventType::Disconnected)
                    && previous.is_some_and(|p| p.id == usize::from(event.id))
                {
                    previous = None;
                    if proxy.send_event(PadEvent::Snapshot(None)).is_err() {
                        return;
                    }
                }
                let next = snapshot(&gilrs);
                if previous != next {
                    previous = next;
                    if proxy.send_event(PadEvent::Snapshot(next)).is_err() {
                        return;
                    }
                }
            }
        });
        Self {
            stop,
            worker: Some(worker),
        }
    }
}
impl Drop for Controller {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
pub fn probe() -> Result<usize, String> {
    Gilrs::new()
        .map(|g| g.gamepads().count())
        .map_err(|e| e.to_string())
}
