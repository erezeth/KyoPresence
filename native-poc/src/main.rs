slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let start = std::time::Instant::now();

    let ui = AppWindow::new()?;
    let tray = Tray::new()?;

    let weak = ui.as_weak();
    tray.on_show_window(move || {
        if let Some(ui) = weak.upgrade() {
            let _ = ui.show();
        }
    });
    tray.on_quit(|| {
        let _ = slint::quit_event_loop();
    });

    ui.show()?;
    println!("READY {}ms", start.elapsed().as_millis());
    use std::io::Write as _;
    let _ = std::io::stdout().flush();

    ui.run()?;
    drop(tray);
    Ok(())
}
