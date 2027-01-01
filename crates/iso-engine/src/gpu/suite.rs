use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::process::Command;
use std::task::Poll;

/// The drawing of a check, which may wait for frames.
type Drawing = Pin<Box<dyn Future<Output = ()>>>;

/// One check of a suite: its name and the code that draws and asserts.
pub type Check = (&'static str, fn() -> Drawing);

/// Boxes the future of a check, so that it fits in a list: `("it draws", || check(it_draws()))`.
pub fn check(drawing: impl Future<Output = ()> + 'static) -> Drawing {
    Box::pin(drawing)
}

/// Runs checks that need a GPU inside a test, in a window of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuSuite {
    /// Environment variable that marks the process that owns the window.
    pub child: &'static str,
    /// Environment variable that makes a missing display a failure instead of a skip; for CI.
    pub required: &'static str,
    /// Width and height of the window, in pixels.
    pub window: (i32, i32),
}

impl GpuSuite {
    /// A small window, and variables named after the engine.
    pub const DEFAULT: Self = Self {
        child: "ISO_ENGINE_GPU_SUITE",
        required: "ISO_ENGINE_GPU_REQUIRED",
        window: (320, 200),
    };

    /// Runs `checks`; `test_name` is the full name of the test that calls it, which runs itself again.
    pub fn run(&self, test_name: &str, checks: &[Check]) {
        if std::env::var_os(self.child).is_some() {
            self.run_in_window(checks);
            return;
        }
        if !self.can_run(has_display(), std::env::var_os(self.required).is_some()) {
            eprintln!("skipped {test_name}: no display (run it under xvfb-run)");
            return;
        }
        let exe = std::env::current_exe().expect("the path of the test binary");
        let output = Command::new(exe)
            .args(["--exact", test_name, "--nocapture", "--test-threads=1"])
            .env(self.child, "1")
            .output()
            .expect("the test binary runs again");
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.status.success(), "GPU checks failed:\n{log}");
        eprintln!("{log}");
    }

    /// Whether to open the window; panics when a display is `required` and there is none.
    fn can_run(&self, display: bool, required: bool) -> bool {
        assert!(
            display || !required,
            "{} is set but there is no display (run it under xvfb-run)",
            self.required
        );
        display
    }

    fn run_in_window(&self, checks: &[Check]) {
        let conf = macroquad::window::Conf {
            window_title: "gpu checks".to_owned(),
            window_width: self.window.0,
            window_height: self.window.1,
            ..Default::default()
        };
        let checks = checks.to_vec();
        macroquad::Window::from_config(conf, async move {
            let mut failed = 0;
            for (name, drawing) in checks {
                let passed = survives(drawing()).await;
                println!("gpu check {}: {name}", if passed { "ok" } else { "FAILED" });
                failed += i32::from(!passed);
            }
            std::process::exit(failed.min(1));
        });
    }
}

impl Default for GpuSuite {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Whether there is a screen to open a window on.
fn has_display() -> bool {
    !cfg!(target_os = "linux")
        || ["DISPLAY", "WAYLAND_DISPLAY"]
            .iter()
            .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

/// Waits for `drawing`; false when it panics.
async fn survives(mut drawing: Drawing) -> bool {
    std::future::poll_fn(move |context| {
        match catch_unwind(AssertUnwindSafe(|| drawing.as_mut().poll(context))) {
            Ok(Poll::Pending) => Poll::Pending,
            Ok(Poll::Ready(())) => Poll::Ready(true),
            Err(_) => Poll::Ready(false),
        }
    })
    .await
}

#[cfg(test)]
#[path = "suite.test.rs"]
mod tests;
