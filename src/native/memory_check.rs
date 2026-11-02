#[cfg(target_os = "macos")]
pub(crate) fn run() -> Result<(), String> {
    use sdl3::video::WindowFlags;
    let sdl = sdl3::init().map_err(|e| e.to_string())?;
    let video = sdl.video().map_err(|e| e.to_string())?;
    let flags = WindowFlags::BORDERLESS | WindowFlags::ALWAYS_ON_TOP | WindowFlags::UTILITY;
    let upper = video
        .window("Cinnamoroll · Memory check pet", 64, 64)
        .set_flags(flags)
        .position(20, 80)
        .build()
        .map_err(|e| e.to_string())?;
    let lower = video
        .window("Cinnamoroll · Memory check bed", 64, 64)
        .set_flags(flags)
        .position(40, 100)
        .build()
        .map_err(|e| e.to_string())?;
    let mut events = sdl.event_pump().map_err(|e| e.to_string())?;
    events.pump_events();
    for _ in 0..128 {
        super::stacking::below(&lower, &upper)?;
    }
    let baseline = rss_kib()?;
    println!("Memory check baseline: {baseline} KiB");
    for batch in 1..=8 {
        for iteration in 0..1024 {
            if iteration % 32 == 0 {
                let temporary = video
                    .window("Cinnamoroll · Temporary toy", 32, 32)
                    .set_flags(flags)
                    .position(80, 100)
                    .build()
                    .map_err(|e| e.to_string())?;
                super::stacking::below(&lower, &upper)?;
                drop(temporary);
            }
            events.pump_events();
            super::stacking::below(&lower, &upper)?;
        }
        let current = rss_kib()?;
        let growth = current.saturating_sub(baseline);
        println!(
            "{} stacking checks: {current} KiB RSS, +{growth} KiB",
            batch * 1024
        );
        if growth > 128 * 1024 {
            return Err("Native stacking allocations grew by over 128 MiB".into());
        }
    }
    let growth = rss_kib()?.saturating_sub(baseline);
    if growth > 16 * 1024 {
        return Err(format!(
            "Native stacking memory grew by {growth} KiB; limit is 16384 KiB"
        ));
    }
    println!("Native memory growth check passed");
    Ok(())
}

#[cfg(target_os = "macos")]
fn rss_kib() -> Result<u64, String> {
    let output = std::process::Command::new("/bin/ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("Cannot measure memory-check process".into());
    }
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .map_err(|e| format!("Invalid RSS: {e}"))
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn run() -> Result<(), String> {
    Err("This native allocation regression check requires macOS".into())
}
