//! Waiting without a window. JUCE plugins do some of their work, such as applying a loaded
//! state, on the host's message thread, so a test that only sleeps never sees that work
//! happen. This waits by dispatching the thread's window messages instead, as a DAW's UI
//! loop would.

use crate::Result;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::platform::pump_events::EventLoopExtPumpEvents;
use winit::window::WindowId;

/// The longest single pump, so a wait ends close to its deadline.
const SLICE: Duration = Duration::from_millis(5);

struct Idle;

impl ApplicationHandler for Idle {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}
    fn window_event(&mut self, _event_loop: &ActiveEventLoop, _id: WindowId, _event: WindowEvent) {}
}

pub struct MessagePump(EventLoop<()>);

impl MessagePump {
    /// Create this before the plugin, on the thread that will use it.
    pub fn new() -> Result<Self> {
        Ok(Self(EventLoop::new()?))
    }

    /// Dispatches messages for `duration`.
    pub fn wait(&mut self, duration: Duration) {
        let deadline = Instant::now() + duration;
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            self.0.pump_app_events(Some(left.min(SLICE)), &mut Idle);
        }
    }

    /// Dispatches messages until `done` answers true or `limit` passes; answers how long it took.
    pub fn wait_until(&mut self, limit: Duration, mut done: impl FnMut() -> bool) -> Option<Duration> {
        let started = Instant::now();
        while started.elapsed() < limit {
            if done() {
                return Some(started.elapsed());
            }
            self.wait(SLICE);
        }
        None
    }
}
