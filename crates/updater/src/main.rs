#![forbid(unsafe_code)]

use aimc_render::theme;
use eframe::egui;
use semver::Version;
use serde::Deserialize;
use std::{io::Read, sync::mpsc, time::Duration};

const API: &str = "https://api.github.com/repos/G0uthat/AIMC/releases/latest";
const RELEASES: &str = "https://github.com/G0uthat/AIMC/releases";
const MAX_RESPONSE: u64 = 1_048_576;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

fn stable_version(tag: &str) -> Result<Version, String> {
    let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag))
        .map_err(|_| "La etiqueta no es una versión semántica válida.".to_owned())?;
    if !version.pre.is_empty() || !version.build.is_empty() {
        return Err("Solo se admiten versiones estables sin metadatos.".into());
    }
    Ok(version)
}

fn check_latest() -> Result<Version, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout(Duration::from_secs(12))
        .redirects(0)
        .build();
    let response = match agent
        .get(API)
        .set("User-Agent", "AIMC-Version-Checker")
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::Status(404, _)) => {
            return Err(
                "No hay una release pública disponible o el repositorio no es accesible.".into(),
            )
        }
        Err(ureq::Error::Status(403 | 429, _)) => {
            return Err("GitHub ha limitado o rechazado la consulta. Intenta más tarde.".into())
        }
        Err(error) => return Err(format!("No se pudo consultar GitHub: {error}")),
    };
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(MAX_RESPONSE + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Error al leer la respuesta: {error}"))?;
    if bytes.len() as u64 > MAX_RESPONSE {
        return Err("La respuesta excede el límite permitido.".into());
    }
    let release: Release =
        serde_json::from_slice(&bytes).map_err(|error| format!("Respuesta no válida: {error}"))?;
    if release.draft || release.prerelease {
        return Err("La publicación no es una versión estable.".into());
    }
    stable_version(&release.tag_name)
}

fn installed_version() -> Result<Version, String> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--installed-version") {
        let version = args
            .next()
            .ok_or_else(|| "Falta la versión de AIMC.".to_owned())?;
        return stable_version(&version);
    }
    let path = std::env::current_exe()
        .map_err(|error| error.to_string())?
        .with_file_name("version.txt");
    let version = std::fs::read_to_string(path).map_err(|_| {
        "No se encontró version.txt. Abre el verificador desde AIMC o extrae el paquete completo.".to_owned()
    })?;
    stable_version(version.trim())
}

fn comparison(installed: &Version, latest: &Version) -> &'static str {
    use std::cmp::Ordering;
    match installed.cmp(latest) {
        Ordering::Less => "Nueva versión disponible",
        Ordering::Equal => "Tienes la última versión publicada",
        Ordering::Greater => "Tu versión es posterior a la publicación estable",
    }
}

struct Checker {
    installed: Result<Version, String>,
    latest: Option<Result<Version, String>>,
    pending: Option<mpsc::Receiver<Result<Version, String>>>,
}

impl Checker {
    fn new(ctx: &egui::Context) -> Self {
        theme::apply(ctx, None);
        Self {
            installed: installed_version(),
            latest: None,
            pending: None,
        }
    }

    fn request(&mut self, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        match std::thread::Builder::new()
            .name("release-check".into())
            .spawn(move || {
                let _ = tx.send(check_latest());
                ctx.request_repaint();
            }) {
            Ok(_) => {
                self.latest = None;
                self.pending = Some(rx);
            }
            Err(error) => self.latest = Some(Err(error.to_string())),
        }
    }
}

impl eframe::App for Checker {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(receiver) = &self.pending {
            match receiver.try_recv() {
                Ok(result) => {
                    self.latest = Some(result);
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.latest = Some(Err("La consulta terminó sin respuesta.".into()));
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(150))
                }
            }
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Actualizaciones de AIMC");
            ui.label("Consulta opcional de publicaciones estables de GitHub.");
            ui.separator();
            match &self.installed {
                Ok(version) => { ui.label(format!("Versión del paquete local: {version}")); }
                Err(error) => { ui.label(egui::RichText::new(error).color(theme::ERROR)); }
            }
            if ui.add_enabled(self.pending.is_none(), theme::primary("Buscar actualizaciones")).clicked() {
                self.request(ctx);
            }
            if self.pending.is_some() { ui.spinner(); ui.label("Consultando GitHub…"); }
            match &self.latest {
                Some(Ok(latest)) => {
                    ui.label(format!("Última versión publicada: {latest}"));
                    if let Ok(installed) = &self.installed { ui.label(comparison(installed, latest)); }
                }
                Some(Err(error)) => { ui.label(egui::RichText::new(error).color(theme::ERROR)); }
                None => {}
            }
            ui.separator();
            ui.hyperlink_to("Abrir publicaciones oficiales", RELEASES);
            ui.label(theme::secondary("No se descargan ni ejecutan archivos automáticamente. Cierra AIMC antes de sustituir el paquete."));
        });
    }
}

fn main() -> eframe::Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 340.0]),
        ..Default::default()
    };
    eframe::run_native(
        "AIMC Updater",
        options,
        Box::new(|cc| Ok(Box::new(Checker::new(&cc.egui_ctx)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semantic_order() -> Result<(), String> {
        assert_eq!(
            comparison(&stable_version("v0.1.9")?, &stable_version("v0.1.10")?),
            "Nueva versión disponible"
        );
        assert_eq!(
            comparison(&stable_version("0.2.0")?, &stable_version("v0.2.0")?),
            "Tienes la última versión publicada"
        );
        assert_eq!(
            comparison(&stable_version("0.3.0")?, &stable_version("v0.2.0")?),
            "Tu versión es posterior a la publicación estable"
        );
        Ok(())
    }
    #[test]
    fn rejects_nonstable() {
        for tag in ["latest", "v1.0.0-beta.1", "v1.0.0+build", "v1.0"] {
            assert!(stable_version(tag).is_err());
        }
    }
}
