use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::Duration,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/jossmair/Gandalfabet/releases/latest";
const RELEASES: &str = "https://github.com/jossmair/Gandalfabet/releases";
type Fallible<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Edition {
    Portable,
    Installed,
    Store,
}
fn edition(root: &Path) -> Edition {
    if root
        .components()
        .any(|c| c.as_os_str().eq_ignore_ascii_case("WindowsApps"))
    {
        Edition::Store
    } else if root.join("portable.flag").is_file() {
        Edition::Portable
    } else {
        Edition::Installed
    }
}
fn root() -> Fallible<PathBuf> {
    std::env::current_exe()
        .map_err(err)?
        .parent()
        .map(Path::to_owned)
        .ok_or("Dossier du programme introuvable.".into())
}
fn version(s: &str) -> Fallible<[u32; 3]> {
    let invalid = "Numéro de version invalide.";
    let mut v = [0; 3];
    let mut parts = s.split('.');
    for n in &mut v {
        let p = parts.next().ok_or(invalid)?;
        *n = p.parse().map_err(|_| invalid)?;
        if n.to_string() != p {
            return Err(invalid.into());
        }
    }
    if parts.next().is_some() {
        return Err(invalid.into());
    }
    Ok(v)
}
#[derive(Clone, Debug)]
struct Package {
    version: String,
    name: String,
    size: u64,
    hash: String,
    edition: Edition,
}
fn release(bytes: &[u8], current: &str, edition: Edition) -> Fallible<Option<Package>> {
    let r: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "Réponse GitHub illisible.")?;
    if r["draft"] != false || r["prerelease"] != false {
        return Err("Publication non stable.".into());
    }
    let v = r["tag_name"]
        .as_str()
        .and_then(|s| s.strip_prefix('v'))
        .ok_or("Version introuvable.")?;
    if version(v)? <= version(current)? {
        return Ok(None);
    }
    let suffix = match edition {
        Edition::Portable => "portable-windows-x64.zip",
        Edition::Installed => "Setup.exe",
        Edition::Store => return Err("Utilise le Microsoft Store.".into()),
    };
    let name = format!("Gandalfabet-{v}-{suffix}");
    let a = r["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"] == name))
        .ok_or("Fichier Windows indisponible pour cette version.")?;
    let size = a["size"]
        .as_u64()
        .filter(|n| (1..=4_000_000_000).contains(n))
        .ok_or("Taille de fichier invalide.")?;
    let hash = a["digest"]
        .as_str()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Empreinte SHA-256 absente ou invalide.")?;
    Ok(Some(Package {
        version: v.into(),
        name,
        size,
        hash: hash.to_lowercase(),
        edition,
    }))
}
#[derive(Default)]
struct Progress {
    bytes: AtomicU64,
    cancel: AtomicBool,
}
impl Progress {
    fn check(&self) -> Fallible<()> {
        if self.cancel.load(Ordering::Relaxed) {
            Err("Opération annulée.".into())
        } else {
            Ok(())
        }
    }
}
fn fetch(url: &str, dest: &Path, limit: u64, progress: &Progress) -> Fallible<()> {
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut cmd = Command::new(
            PathBuf::from(std::env::var_os("SystemRoot").ok_or("Windows introuvable.")?)
                .join("System32/curl.exe"),
        );
        cmd.creation_flags(0x08000000);
        cmd
    };
    #[cfg(not(windows))]
    let mut cmd = Command::new("curl");
    let mut child = cmd
        .args([
            "-q",
            "--fail",
            "--silent",
            "--location",
            "--max-redirs",
            "5",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "10",
            "--max-time",
            if url == API { "25" } else { "3600" },
            "--speed-limit",
            "1024",
            "--speed-time",
            "45",
            "--user-agent",
            concat!("Gandalfabet/", env!("CARGO_PKG_VERSION")),
            "--max-filesize",
            &limit.to_string(),
            "--output",
        ])
        .arg(dest)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Le client HTTPS de Windows est indisponible. Utilise la page GitHub.")?;
    loop {
        let size = dest.metadata().map_or(0, |m| m.len());
        progress.bytes.store(size, Ordering::Relaxed);
        if size > limit || progress.check().is_err() {
            let _ = child.kill();
            let _ = child.wait();
            progress.check()?;
            return Err("Taille inattendue.".into());
        }
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => {
                return Err(match status.code() {
                    Some(23) => "Écriture impossible. Vérifie l’espace libre.",
                    Some(22) => "GitHub a refusé la demande. Réessaie plus tard.",
                    _ => "Connexion interrompue. Vérifie Internet puis réessaie.",
                }
                .into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(150)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(err(e));
            }
        }
    }
}
fn verify(file: &mut fs::File, p: &Package, progress: &Progress) -> Fallible<()> {
    if file.metadata().map_err(err)?.len() != p.size {
        return Err("Téléchargement incomplet.".into());
    }
    let mut sha = Sha256::new();
    let mut buf = vec![0; 256 * 1024];
    loop {
        progress.check()?;
        let n = file.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    if sha
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
        != p.hash
    {
        return Err("Empreinte SHA-256 incorrecte. Installation bloquée.".into());
    }
    Ok(())
}
fn extract(file: fs::File, dest: &Path, progress: &Progress) -> Fallible<()> {
    let mut zip = zip::ZipArchive::new(file).map_err(err)?;
    if zip.len() > 50000 {
        return Err("Archive trop volumineuse.".into());
    }
    let mut budget = 8_000_000_000u64;
    for i in 0..zip.len() {
        progress.check()?;
        let mut entry = zip.by_index(i).map_err(err)?;
        let invalid = "Chemin interdit dans le paquet portable.";
        let name = entry.name().strip_prefix("Gandalfabet/").ok_or(invalid)?;
        if entry.is_symlink()
            || name.contains(['\\', ':'])
            || name
                .split('/')
                .any(|p| p.is_empty() || p == "." || p.ends_with(['.', ' ']))
            || name
                .split('/')
                .next()
                .is_some_and(|p| p.eq_ignore_ascii_case("data"))
        {
            return Err(invalid.into());
        }
        let path = dest.join(name);
        budget = budget
            .checked_sub(entry.size())
            .ok_or("Archive trop volumineuse.")?;
        fs::create_dir_all(path.parent().ok_or(invalid)?).map_err(err)?;
        let mut out = fs::File::create_new(path).map_err(err)?;
        let size = entry.size();
        if std::io::copy(&mut entry.by_ref().take(size + 1), &mut out).map_err(err)? != size {
            return Err("Archive incomplète.".into());
        }
    }
    for name in [
        "Gandalfabet.exe",
        "portable.flag",
        "tools/Syllabes.exe",
        "package-manifest.json",
    ] {
        if !dest.join(name).is_file() {
            return Err(format!("Paquet incomplet · {name}"));
        }
    }
    Ok(())
}
fn copy_data(from: &Path, to: &Path) -> Fallible<()> {
    let meta = fs::symlink_metadata(from).map_err(err)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err("Lien détecté dans les données. Copie interrompue.".into());
        }
    }
    if meta.is_dir() {
        fs::create_dir(to).map_err(err)?;
        for item in fs::read_dir(from).map_err(err)? {
            let item = item.map_err(err)?;
            copy_data(&item.path(), &to.join(item.file_name()))?
        }
    } else if meta.is_file() {
        fs::copy(from, to).map_err(err)?;
    } else {
        return Err("Type de fichier non pris en charge.".into());
    }
    Ok(())
}
struct Ready {
    package: Package,
    file: fs::File,
    dir: tempfile::TempDir,
}
fn download(p: Package, progress: &Progress) -> Fallible<Ready> {
    let temp = tempfile::tempdir().map_err(err)?;
    let path = temp.path().join(&p.name);
    fetch(
        &format!("{RELEASES}/download/v{}/{}", p.version, p.name),
        &path,
        p.size,
        progress,
    )?;
    let mut opts = fs::OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.share_mode(1);
    }
    let mut file = opts.open(&path).map_err(err)?;
    verify(&mut file, &p, progress)?;
    Ok(Ready {
        package: p,
        dir: temp,
        file,
    })
}

fn install(ready: Ready) -> Fallible<()> {
    let Ready { package, dir, file } = ready;
    let base = root()?;
    if edition(&base) != package.edition {
        return Err("Le type d’installation a changé.".into());
    }
    if package.edition == Edition::Installed {
        let mut setup = Command::new(dir.path().join(&package.name));
        setup.current_dir(dir.path());
        if base.join("unins000.exe").is_file() {
            let mut arg = std::ffi::OsString::from("/DIR=");
            arg.push(&base);
            setup.arg(arg);
        }
        setup.spawn().map_err(err)?;
        // Inno Setup still needs its executable while the wizard runs.
        let _ = dir.keep();
    } else {
        let target = base
            .parent()
            .ok_or("Dossier parent absent.")?
            .join(format!("Gandalfabet-{}", package.version));
        if target.try_exists().map_err(err)? {
            return Err(format!(
                "Le dossier {} existe déjà. Aucun fichier remplacé.",
                target.display()
            ));
        }
        let dir = tempfile::Builder::new()
            .prefix(".gandalfabet-")
            .tempdir_in(base.parent().ok_or("Dossier parent absent.")?)
            .map_err(err)?;
        extract(file, dir.path(), &Progress::default())?;
        for item in ["data", "BanqueCollege/data/catalogue.sqlite"] {
            let source = base.join(item);
            if source.try_exists().map_err(err)? {
                copy_data(&source, &dir.path().join(item))?
            }
        }
        fs::rename(dir.path(), &target).map_err(err)?;
        Command::new(target.join("Gandalfabet.exe"))
            .current_dir(&target)
            .spawn()
            .map_err(|e| format!("Ouvre {} manuellement. {e}", target.display()))?;
    }
    Ok(())
}

enum Phase {
    Idle,
    Checking,
    Current,
    Available(Package),
    Downloading(Package),
    Ready(Ready),
    Starting,
    Started,
    Error(String),
}
struct Task {
    worker: Option<std::thread::JoinHandle<()>>,
    rx: mpsc::Receiver<Fallible<Phase>>,
    progress: Arc<Progress>,
}
impl Drop for Task {
    fn drop(&mut self) {
        self.progress.cancel.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
#[derive(Default, serde::Deserialize, serde::Serialize)]
struct Preferences {
    automatic: bool,
    last: u64,
    #[serde(default)]
    available: Option<String>,
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn prefs_path() -> PathBuf {
    storage::data_dir().join("updates.json")
}
pub(super) struct Updater {
    phase: Phase,
    task: Option<Task>,
    prefs: Preferences,
    mode: Edition,
    checked: bool,
    notice: bool,
    warning: String,
}
impl Default for Updater {
    fn default() -> Self {
        let prefs: Preferences = fs::read(prefs_path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self {
            phase: Phase::Idle,
            notice: prefs.automatic
                && prefs
                    .available
                    .as_ref()
                    .is_some_and(|v| version(v).is_ok_and(|n| Some(n) > version(VERSION).ok())),
            task: None,
            prefs,
            mode: root().map_or(Edition::Store, |p| edition(&p)),
            checked: false,

            warning: String::new(),
        }
    }
}
impl Updater {
    fn save(&mut self) {
        let path = prefs_path();
        self.warning = fs::create_dir_all(storage::data_dir())
            .map_err(err)
            .and_then(|_| {
                storage::atomic_write(&path, &serde_json::to_vec(&self.prefs).map_err(err)?)
            })
            .err()
            .map(|_| "Impossible de mémoriser ce réglage.".to_string())
            .unwrap_or_default();
    }
    fn run(
        &mut self,
        phase: Phase,
        ctx: &egui::Context,
        job: impl FnOnce(&Progress) -> Fallible<Phase> + Send + 'static,
    ) {
        if self.task.is_some() {
            return;
        }
        self.phase = phase;
        let (tx, rx) = mpsc::channel();
        let progress = Arc::new(Progress::default());
        let worker_progress = progress.clone();
        let worker = std::thread::spawn(move || {
            let _ = tx.send(job(&worker_progress));
        });
        self.task = Some(Task {
            rx,
            progress,
            worker: Some(worker),
        });
        ctx.request_repaint_after(Duration::from_millis(150));
    }
    fn check(&mut self, ctx: &egui::Context) {
        let mode = self.mode;
        self.run(Phase::Checking, ctx, move |progress| {
            let temp = tempfile::tempdir().map_err(err)?;
            let path = temp.path().join("latest.json");
            fetch(API, &path, 2_000_000, progress)?;
            Ok(release(&fs::read(path).map_err(err)?, VERSION, mode)?
                .map_or(Phase::Current, Phase::Available))
        });
    }
    pub(super) fn starting(&self) -> bool {
        matches!(self.phase, Phase::Starting)
    }
    pub(super) fn notice(&self) -> bool {
        self.notice
    }
}
impl App {
    pub(super) fn poll_updates(&mut self, ctx: &egui::Context) {
        let u = &mut self.updates;
        if !u.checked {
            u.checked = true;
            if !cfg!(test)
                && self.qa.is_none()
                && u.mode != Edition::Store
                && u.prefs.automatic
                && now().saturating_sub(u.prefs.last) >= 86400
            {
                u.prefs.last = now();
                u.save();
                u.check(ctx);
            }
        }
        let Some(task) = &u.task else { return };
        let result = match task.rx.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err("La préparation a été interrompue.".into()),
        };
        u.task = None;
        u.phase = result.unwrap_or_else(Phase::Error);
        if matches!(u.phase, Phase::Available(_) | Phase::Current) {
            u.prefs.last = now();
            u.prefs.available = match &u.phase {
                Phase::Available(p) => Some(p.version.clone()),
                _ => None,
            };
            u.save();
        }
        u.notice = matches!(u.phase, Phase::Available(_) | Phase::Ready(_));
        if matches!(u.phase, Phase::Started) {
            self.request(Action::Close, ctx);
        }
    }
    fn update_blocked(&self) -> bool {
        self.busy
            || self.dys.working()
            || self.closing_all
            || self.word.session.dirty
            || self.file_job.is_some()
            || self
                .inactive
                .iter()
                .any(|d| d.busy || d.word.session.dirty || d.file_job.is_some())
    }

    pub(super) fn update_window(&mut self, ctx: &egui::Context) -> bool {
        let blocked = self.update_blocked();
        let u = &mut self.updates;
        u.notice = false;
        let mut close = false;
        let mut start = false;
        let content = |ui: &mut egui::Ui| {
            ui.set_width((ctx.content_rect().width() - 90.).clamp(265., 460.));
            ui.spacing_mut().item_spacing.y = 10.;
            ui.heading("Mises à jour de Gandalfabet");
            let kind = match u.mode {
                Edition::Portable => "Portable",
                Edition::Store => "Microsoft Store",
                Edition::Installed => "Windows",
            };
            ui.label(
                RichText::new(format!("Version actuelle  {VERSION}    ·    {kind}"))
                    .color(ribbon::MUTED),
            );
            ui.separator();
            if u.mode == Edition::Store {
                ui.label(
                    "Ouvre la bibliothèque du Microsoft Store pour mettre Gandalfabet à jour.",
                );
            } else {
                match &u.phase {
                    Phase::Idle | Phase::Current | Phase::Error(_) => {
                        match &u.phase {
                            Phase::Error(reason) => {
                                ui.colored_label(Color32::from_rgb(150, 44, 55), reason);
                            }
                            Phase::Current => {
                                ui.strong("Gandalfabet est à jour.");
                            }
                            _ => {
                                if let Some(v) = u.prefs.available.as_ref().filter(|v| {
                                    version(v).is_ok_and(|n| Some(n) > version(VERSION).ok())
                                }) {
                                    ui.strong(format!(
                                        "Version {v} repérée lors de la dernière vérification."
                                    ));
                                } else {
                                    ui.label("Seules les versions stables pour Windows 64 bits sont proposées.");
                                }
                            }
                        }
                        if ribbon::primary(ui, "Rechercher une mise à jour", true).clicked() {
                            u.check(ctx);
                        }
                    }
                    Phase::Available(p) => {
                        ui.strong(format!("Version {} disponible", p.version));
                        ui.label(format!("{}   ·   {:.0} Mo", p.name, p.size as f64 / 1e6));
                        ui.label(if p.edition == Edition::Portable {
                            "Préparation dans un dossier voisin. L’ancienne version sera conservée."
                        } else {
                            "L’assistant d’installation s’ouvrira après ta confirmation."
                        });
                        if ribbon::primary(ui, "Télécharger et vérifier", true).clicked() {
                            let p = p.clone();
                            u.run(Phase::Downloading(p.clone()), ctx, move |progress| {
                                download(p, progress).map(Phase::Ready)
                            });
                        }
                    }
                    Phase::Checking | Phase::Downloading(_) => {
                        if let Some(task) = &u.task {
                            if let Phase::Downloading(p) = &u.phase {
                                let n = task.progress.bytes.load(Ordering::Relaxed);
                                ui.label(if n >= p.size {
                                    "Vérification et préparation…".to_string()
                                } else {
                                    format!(
                                        "{:.1} Mo sur {:.1} Mo",
                                        n as f64 / 1e6,
                                        p.size as f64 / 1e6
                                    )
                                });
                                ui.add(
                                    egui::ProgressBar::new(n as f32 / p.size as f32)
                                        .show_percentage(),
                                );
                                ctx.request_repaint_after(Duration::from_millis(200));
                            } else {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label("Recherche sur GitHub…");
                                });
                            }
                            if ui.button("Annuler").clicked() {
                                task.progress.cancel.store(true, Ordering::Relaxed);
                            }
                        }
                    }
                    Phase::Ready(r) => {
                        ui.strong(format!("Version {} vérifiée · SHA-256", r.package.version));
                        if blocked {
                            ui.label("Enregistre tous les onglets et attends la fin des opérations avant de continuer.");
                        }
                        let portable = r.package.edition == Edition::Portable;
                        if portable {
                            ui.label("Les données du dossier data et le catalogue seront copiés dans la nouvelle version. Garde tes autres fichiers dans le dossier d’origine.");
                        } else {
                            ui.label("L’assistant Windows te guidera. Gandalfabet va se fermer.");
                        }
                        start = ribbon::primary(
                            ui,
                            if portable {
                                "Copier les données et redémarrer"
                            } else {
                                "Fermer et lancer l’installation"
                            },
                            !blocked,
                        )
                        .clicked();
                    }
                    Phase::Starting | Phase::Started => {
                        ui.spinner();
                        ui.label("Préparation du changement de version…");
                    }
                }
                ui.separator();
                if !u.starting() {
                    if ui
                        .checkbox(
                            &mut u.prefs.automatic,
                            "Vérifier au démarrage une fois par jour",
                        )
                        .changed()
                    {
                        u.save();
                    }
                    ui.label(RichText::new("La vérification contacte GitHub sans envoyer tes documents. Le téléchargement reste manuel.").size(12.).color(ribbon::MUTED));
                    if !u.warning.is_empty() {
                        ui.label(&u.warning);
                    }
                    ui.hyperlink_to("Notes de version sur GitHub", RELEASES);
                }
            }
            if !u.starting() {
                close = ui.button("Fermer").clicked();
            }
        };
        let modal = egui::Modal::new(egui::Id::new("app-update"))
            .backdrop_color(Color32::from_rgba_unmultiplied(30, 49, 73, 28))
            .frame(super::dialog_frame().inner_margin(22.).corner_radius(17.))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height((ctx.content_rect().height() - 88.).max(180.))
                    .show(ui, content)
            });
        if start && !blocked {
            if let Phase::Ready(r) = std::mem::replace(&mut u.phase, Phase::Idle) {
                u.run(Phase::Starting, ctx, move |_| {
                    install(r)?;
                    Ok(Phase::Started)
                });
            }
        }
        !u.starting() && (close || modal.should_close())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> serde_json::Value {
        serde_json::json!({"tag_name":"v1.10.0","draft":false,"prerelease":false,
        "assets":(["Setup.exe","portable-windows-x64.zip"].map(|suffix|serde_json::json!({
        "name":format!("Gandalfabet-1.10.0-{suffix}"),"size":3,"digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        })))})
    }
    #[test]
    fn stable_numeric_versions_only() {
        let mut f = fixture();
        let read = |r: &serde_json::Value, version: &str| {
            release(r.to_string().as_bytes(), version, Edition::Portable)
        };
        assert!(read(&f, "1.9.9").unwrap().unwrap().name.ends_with(".zip"));
        assert!(read(&f, "1.10.0").unwrap().is_none());
        assert!(read(&f, "2.0.0").unwrap().is_none());
        f["prerelease"] = true.into();
        assert!(read(&f, "1.0.0").is_err());
        f["prerelease"] = false.into();
        f["assets"][1]["digest"] = serde_json::Value::Null;
        assert!(read(&f, "1.0.0").is_err());
        for v in ["0.0", "-1.0.0", "1.1.1-rc1", "1.2.3/../abc", "00.1.0"] {
            assert!(version(v).is_err())
        }
    }
    #[test]
    fn corrupted_and_cancelled_packages_are_rejected() {
        let p = release(
            fixture().to_string().as_bytes(),
            "1.0.0",
            Edition::Installed,
        )
        .unwrap()
        .unwrap();
        assert!(p.name.ends_with("Setup.exe"));
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("payload");
        let progress = Progress::default();
        let check = |bytes: &[u8]| {
            fs::write(&file, bytes).unwrap();
            verify(&mut fs::File::open(&file).unwrap(), &p, &progress)
        };
        assert!(check(b"abc").is_ok());
        assert!(check(b"ab").is_err());
        assert!(check(b"abd").is_err());
        progress.cancel.store(true, Ordering::Relaxed);
        assert!(check(b"abc").is_err());
    }
    #[test]
    fn portable_archive_is_confined_and_data_stays_separate() {
        use std::io::Write;
        for extra in [
            "Gandalfabet/example.txt",
            "Gandalfabet/../outside",
            "Gandalfabet/Data/settings.json",
            "Gandalfabet/dir\\escape",
            "Gandalfabet/a:b",
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("new");
            fs::create_dir(&dest).unwrap();
            let file = tempfile::tempfile().unwrap();
            let mut writer = zip::ZipWriter::new(file);
            for name in [
                "Gandalfabet/Gandalfabet.exe",
                "Gandalfabet/portable.flag",
                "Gandalfabet/tools/Syllabes.exe",
                "Gandalfabet/package-manifest.json",
                extra,
            ] {
                writer
                    .start_file(name, zip::write::SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(b"example").unwrap();
            }
            let result = extract(writer.finish().unwrap(), &dest, &Progress::default());
            assert_eq!(result.is_ok(), extra.ends_with(".txt"), "{extra}");
            assert!(!tmp.path().join("outside").exists());
            if result.is_ok() {
                assert_eq!(edition(&dest), Edition::Portable);
                let old = tmp.path().join("old");
                fs::create_dir(&old).unwrap();
                fs::write(old.join("notes"), b"abc").unwrap();
                copy_data(&old, &dest.join("data")).unwrap();
                assert_eq!(fs::read(dest.join("data/notes")).unwrap(), b"abc");
                assert_eq!(fs::read(old.join("notes")).unwrap(), b"abc");
            }
        }
    }
    #[test]
    fn unsaved_background_tab_and_active_writes_block_installation() {
        let (mut app, ctx) = super::super::tests::app();
        assert!(!app.update_blocked());
        app.command("text.insert", serde_json::json!({"text":"À conserver"}));
        assert!(app.update_blocked());
        app.new_tab(School::default()).unwrap();
        assert!(!app.word.session.dirty);
        assert!(app.update_blocked());
        app.dialog = Some(dialogs::Dialog::Updates);
        super::super::tests::frame(&mut app, &ctx, vec![], [800., 580.]);
        assert!(app.update_blocked());
        assert!(!app.closing);
        app.inactive[0].word.session.dirty = false;
        assert!(!app.update_blocked());
        app.inactive[0].busy = true;
        assert!(app.update_blocked());
    }

    #[test]
    fn local_package_selection_and_opt_in() {
        let temp = tempfile::tempdir().unwrap();
        assert_eq!(edition(temp.path()), Edition::Installed);
        fs::write(temp.path().join("portable.flag"), b"").unwrap();
        assert_eq!(edition(temp.path()), Edition::Portable);
        assert_eq!(
            edition(&temp.path().join("WindowsApps/app")),
            Edition::Store
        );
        assert!(!Preferences::default().automatic);
    }
    #[test]
    #[ignore = "GitHub live check"]
    fn live_check_both_windows_editions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("release.json");
        fetch(API, &path, 2_000_000, &Progress::default()).unwrap();
        let bytes = fs::read(path).unwrap();
        for mode in [Edition::Portable, Edition::Installed] {
            let p = release(&bytes, "0.0.0", mode).unwrap().unwrap();
            println!("{} {}", p.name, p.size);
            assert!(release(&bytes, &p.version, mode).unwrap().is_none());
        }
    }
}
