//! A plain window holding Korg's own editor, for `snap` mode. Typing a label and Enter in
//! the console takes a snapshot; a line starting with ':' is a command (see `Snapper::command`);
//! `q` (or closing the window) quits.

use crate::host::Frame;
use crate::snapshot::Snapper;
use crate::{check, Result};
use std::ffi::c_void;
use std::time::{Duration, Instant};
use vst3::Steinberg::*;
use vst3::{ComPtr, ComWrapper};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Window, WindowId};

/// How often edits reported by the panel are written to the log.
const EDIT_POLL: Duration = Duration::from_millis(150);

pub enum UserEvent {
    Command(String),
    Resize(i32, i32),
}

struct App {
    snapper: Snapper,
    proxy: EventLoopProxy<UserEvent>,
    window: Option<Window>,
    view: Option<ComPtr<IPlugView>>,
    frame: Option<ComWrapper<Frame>>,
}

/// The native handle of `window` and the VST3 platform type that goes with it.
fn native_parent(window: &Window) -> Result<(*mut c_void, FIDString)> {
    Ok(match window.window_handle()?.as_raw() {
        RawWindowHandle::Win32(h) => (h.hwnd.get() as *mut c_void, kPlatformTypeHWND),
        RawWindowHandle::Xlib(h) => (h.window as *mut c_void, kPlatformTypeX11EmbedWindowID),
        RawWindowHandle::AppKit(h) => (h.ns_view.as_ptr(), kPlatformTypeNSView),
        other => return Err(format!("unsupported window type {other:?}").into()),
    })
}

fn rect(width: i32, height: i32) -> ViewRect {
    ViewRect { left: 0, top: 0, right: width, bottom: height }
}

impl App {
    fn open_editor(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let view = self.snapper.plugin.create_editor().ok_or("the plugin has no editor view")?;
        let mut size = rect(1200, 800);
        unsafe { view.getSize(&mut size) };
        let attributes = Window::default_attributes()
            .with_title(format!("multipoly-probe — {}", self.snapper.plugin.class_name))
            .with_inner_size(PhysicalSize::new((size.right - size.left) as u32, (size.bottom - size.top) as u32))
            .with_resizable(unsafe { view.canResize() } == kResultTrue);
        let window = event_loop.create_window(attributes)?;

        let (parent, platform) = native_parent(&window)?;
        if unsafe { view.isPlatformTypeSupported(platform) } != kResultTrue {
            return Err("the editor doesn't support this platform's windows".into());
        }
        let proxy = self.proxy.clone();
        let frame = ComWrapper::new(Frame::new(move |w, h| {
            let _ = proxy.send_event(UserEvent::Resize(w, h));
        }));
        unsafe {
            view.setFrame(frame.to_com_ptr::<IPlugFrame>().expect("Frame implements IPlugFrame").as_ptr());
            check(view.attached(parent, platform), "editor attached")?;
        }
        self.window = Some(window);
        self.view = Some(view);
        self.frame = Some(frame);
        Ok(())
    }

    fn close_editor(&mut self) {
        if let Some(view) = self.view.take() {
            unsafe {
                view.removed();
                view.setFrame(std::ptr::null_mut());
            }
        }
        self.frame.take();
        self.window.take();
    }

    fn snap(&mut self, label: &str) {
        if let Err(e) = self.snapper.snap(label) {
            self.snapper.report().line(format!("Snapshot failed: {e}"));
        }
        println!("\nLabel + Enter for the next snapshot, :routings / :poke N INTENSITY / :load FILE, q to quit:");
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        match self.open_editor(event_loop) {
            Ok(()) => self.snap("start"),
            Err(e) => {
                self.snapper.report().line(format!("Couldn't open Korg's editor: {e}"));
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(view) = &self.view {
                    let mut r = rect(size.width as i32, size.height as i32);
                    unsafe { view.onSize(&mut r) };
                }
            }
            _ => {}
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Command(line) if line.trim().eq_ignore_ascii_case("q") => event_loop.exit(),
            UserEvent::Command(line) if line.trim_start().starts_with(':') => {
                if let Err(e) = self.snapper.command(&line) {
                    self.snapper.report().line(format!("Command failed: {e}"));
                }
            }
            UserEvent::Command(line) => self.snap(&line),
            UserEvent::Resize(width, height) => {
                if let Some(window) = &self.window {
                    let _ = window.request_inner_size(PhysicalSize::new(width as u32, height as u32));
                }
                if let Some(view) = &self.view {
                    let mut r = rect(width, height);
                    unsafe { view.onSize(&mut r) };
                }
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.snapper.drain_edits();
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + EDIT_POLL));
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.close_editor();
        self.snapper.drain_edits();
    }
}

/// Runs the editor window until the user quits, feeding console lines in as commands.
pub fn run(snapper: Snapper) -> Result<()> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    let console = proxy.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(|l| l.ok()) {
            if console.send_event(UserEvent::Command(line)).is_err() {
                break;
            }
        }
    });
    let mut app = App { snapper, proxy, window: None, view: None, frame: None };
    event_loop.run_app(&mut app)?;
    Ok(())
}
