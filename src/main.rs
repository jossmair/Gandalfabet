#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod school_icons;
mod learning_icons;
mod ui;
fn main() -> eframe::Result {
    gandalfabet::diagnostics::init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--verify-dys") {
        let path = args
            .get(i + 1)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "test-output/dys-acceptance".into());
        if let Err(error) = gandalfabet::dys::verification::run(&path) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--verify") {
        let path = args
            .get(i + 1)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "test-output".into());
        match gandalfabet::verification::run(&path) {
            Ok(()) => return Ok(()),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
    let path = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(std::path::PathBuf::from);
    let screenshot = std::env::var_os("GANDALFABET_QA_SCREENSHOT").map(std::path::PathBuf::from);
    let qa_size=screenshot.as_ref().and_then(|_|std::env::var("GANDALFABET_QA_SIZE").ok()).and_then(|s|{let (w,h)=s.split_once('x')?;let (w,h)=(w.parse::<f32>().ok()?,h.parse::<f32>().ok()?);(w.is_finite()&&h.is_finite()&&w>=800.&&h>=580.).then_some([w,h])});
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_maximized(qa_size.is_none())
            .with_inner_size(qa_size.unwrap_or([1448., 1000.]))
            .with_min_inner_size([800., 580.])
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/gandalfabet.png"))
                    .unwrap_or_default(),
            ),
        ..Default::default()
    };
    eframe::run_native(
        gandalfabet::APP_TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(&cc.egui_ctx, path, screenshot)))),
    )
}
