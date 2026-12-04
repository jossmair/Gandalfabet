//! A generic, independent local text-analysis executable; never receives document internals.
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[derive(Clone, Debug, Deserialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: String,
    pub group: usize,
    pub word: usize,
    pub code: String,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Analysis {
    pub version: u32,
    pub engine: String,
    pub spans: Vec<Span>,
    pub unknown: usize,
}
#[derive(Serialize)]
struct Request<'a> {
    text: &'a str,
    oral: bool,
    group_doubles: bool,
}
pub fn executable() -> PathBuf {
    std::env::var_os("GANDALFABET_SYLLABLES")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.join("tools/Syllabes.exe")))
                .unwrap_or_default()
        })
}
pub fn analyse(texts: &[String], oral: bool, group_doubles: bool) -> Result<Vec<Analysis>, String> {
    let exe = executable();
    if !exe.is_file() {
        return Err(
            "Le moteur de syllabes local manque. Les réglages de présentation restent disponibles."
                .into(),
        );
    }
    let mut results = Vec::new();
    for text in texts {
        use sha2::{Digest, Sha256};
        use std::sync::{Mutex, OnceLock};
        static CACHE: OnceLock<Mutex<Vec<([u8; 32], Analysis)>>> = OnceLock::new();
        let mut hash = Sha256::new();
        hash.update(text.as_bytes());
        hash.update([oral as u8, group_doubles as u8]);
        let key: [u8; 32] = hash.finalize().into();
        if let Some(value) = CACHE
            .get_or_init(|| Mutex::new(Vec::new()))
            .lock()
            .ok()
            .and_then(|c| c.iter().find(|(k, _)| *k == key).map(|(_, a)| a.clone()))
        {
            results.push(value);
            continue;
        }
        if text.len() > 100_000 {
            return Err(
                "Ce paragraphe est trop long pour l’analyse des syllabes (100 000 octets).".into(),
            );
        }
        let mut cmd = Command::new(&exe);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd.spawn().map_err(|e| e.to_string())?;
        let data = serde_json::to_vec(&Request {
            text,
            oral,
            group_doubles,
        })
        .map_err(|e| e.to_string())?;
        if let Some(mut input) = child.stdin.take() {
            input.write_all(&data).map_err(|e| e.to_string())?;
        }
        // Drain output concurrently, so a long analysis never fills a pipe and deadlocks.
        let output = child.stdout.take().ok_or("Sortie du moteur indisponible")?;
        let error = child.stderr.take().ok_or("Sortie d’erreur indisponible")?;
        let reader = std::thread::spawn(move || {
            use std::io::Read;
            let mut data = Vec::new();
            output.take(12_000_001).read_to_end(&mut data).map(|_| data)
        });
        let errors = std::thread::spawn(move || {
            use std::io::Read;
            let mut data = Vec::new();
            error.take(16000).read_to_end(&mut data).map(|_| data)
        });
        let start = Instant::now();
        let status = loop {
            match child.try_wait().map_err(|e| e.to_string())? {
                Some(s) => break s,
                None => {
                    if start.elapsed() > Duration::from_secs(15) {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err("Analyse trop longue ; ton texte est conservé.".into());
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        };
        let data = reader
            .join()
            .map_err(|_| "Analyse interrompue")?
            .map_err(|e| e.to_string())?;
        let err = errors
            .join()
            .map_err(|_| "Analyse interrompue")?
            .map_err(|e| e.to_string())?;
        if !status.success() || data.len() > 12_000_000 {
            return Err(format!(
                "Analyse impossible : {}",
                String::from_utf8_lossy(&err)
            ));
        }
        let a: Analysis = serde_json::from_slice(&data)
            .map_err(|e| format!("Résultat de syllabation illisible : {e}"))?;
        if a.version != 1
            || a.spans.len() > 100_000
            || a.spans.iter().any(|s| {
                s.start > s.end
                    || s.end > text.len()
                    || !text.is_char_boundary(s.start)
                    || !text.is_char_boundary(s.end)
            })
        {
            return Err(
                "Le moteur a renvoyé des limites de syllabes invalides. Le texte est conservé."
                    .into(),
            );
        }
        if text.len() < 24_000 {
            if let Ok(mut c) = CACHE.get_or_init(|| Mutex::new(Vec::new())).lock() {
                if c.len() >= 64 {
                    c.remove(0);
                }
                c.push((key, a.clone()));
            }
        }
        results.push(a);
    }
    Ok(results)
}
