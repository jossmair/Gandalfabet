//! Development-only local label detection. No images leave the machine.
use std::{fs, io::Write, path::Path};
fn labels(bytes: &[u8]) -> Result<String, String> {
    use windows::{
        Globalization::Language,
        Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap},
        Media::Ocr::OcrEngine,
        Storage::Streams::DataWriter,
    };
    let image = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let image = if image.width() > 1400 || image.height() > 1400 {
        image.resize(1400, 1400, image::imageops::FilterType::Triangle)
    } else {
        image
    };
    let (w, h) = (image.width(), image.height());
    let mut pixels = image.to_rgba8().into_raw();
    for p in pixels.chunks_exact_mut(4) {
        let alpha = p[3] as u32;
        for c in &mut p[..3] {
            *c = (((*c as u32) * alpha + 255 * (255 - alpha)) / 255) as u8;
        }
        p.swap(0, 2);
        p[3] = 255;
    }
    let run = || -> windows::core::Result<String> {
        let english = Language::CreateLanguage(&"en-US".into())?;
        let language = if OcrEngine::IsLanguageSupported(&english)? {
            english
        } else {
            Language::CreateLanguage(&"fr-FR".into())?
        };
        let engine = OcrEngine::TryCreateFromLanguage(&language)?;
        let writer = DataWriter::new()?;
        writer.WriteBytes(&pixels)?;
        let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Bgra8,
            w as i32,
            h as i32,
            BitmapAlphaMode::Ignore,
        )?;
        Ok(engine.RecognizeAsync(&bitmap)?.join()?.Text()?.to_string())
    };
    run().map_err(|e| e.to_string())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let input = Path::new(args.get(1).ok_or("Input JSON missing")?);
    let output = Path::new(args.get(2).ok_or("Output NDJSON missing")?);
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&fs::read(input)?)?;
    let previous = fs::read_to_string(output).unwrap_or_default();
    let mut done = std::collections::HashSet::new();
    for line in previous.lines() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
            if let Some(id) = v["id"].as_str() {
                done.insert(id.to_owned());
            }
        }
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(output)?;
    for (i, row) in rows.iter().enumerate() {
        let id = row["id"].as_str().ok_or("ID missing")?;
        if done.contains(id) {
            continue;
        }
        let bytes = fs::read(row["path"].as_str().ok_or("Path missing")?)?;
        let result = match labels(&bytes) {
            Ok(text) => serde_json::json!({"id":id,"text":text}),
            Err(e) => serde_json::json!({"id":id,"error":e}),
        };
        writeln!(file, "{}", serde_json::to_string(&result)?)?;
        file.flush()?;
        if i % 20 == 0 {
            println!("Reviewed labels {}/{}", i + 1, rows.len());
        }
    }
    Ok(())
}
