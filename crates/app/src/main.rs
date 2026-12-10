#![windows_subsystem = "windows"]

#[cfg(windows)]
const BACKEND: &str = "dx12";
#[cfg(not(windows))]
const BACKEND: &str = "vulkan";

fn main() -> ui::Result<()> {
    // SAFETY: no other thread is running yet.
    #[allow(unsafe_code)]
    unsafe {
        std::env::set_var("WGPU_BACKEND", BACKEND);
    }
    ui::run()
}
