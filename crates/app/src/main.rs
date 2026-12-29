#![forbid(unsafe_code)]

use aimc_core::{streak::Streak, Preferences};
use aimc_platform::{diagnostics::StartupLog, Storage};
use aimc_render::{home::Home, theme};
use eframe::egui;

struct App {
    home: Home,
    preferences: Preferences,
    storage: Option<Storage>,
    notice: Option<String>,
}

impl App {
    fn new(ctx: &egui::Context) -> Self {
        let font = std::env::var_os("WINDIR").and_then(|dir| {
            std::fs::read(
                std::path::PathBuf::from(dir)
                    .join("Fonts")
                    .join("segoeui.ttf"),
            )
            .ok()
        });
        theme::apply(ctx, font);
        match Storage::windows() {
            Ok(storage) => match storage.load() {
                Ok(loaded) => Self {
                    home: Home::default(),
                    preferences: loaded.preferences,
                    storage: Some(storage),
                    notice: loaded.notice,
                },
                Err(error) => Self {
                    home: Home::default(),
                    preferences: Preferences::default(),
                    storage: None,
                    notice: Some(error.to_string()),
                },
            },
            Err(error) => Self {
                home: Home::default(),
                preferences: Preferences::default(),
                storage: None,
                notice: Some(error.to_string()),
            },
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("version_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("AIMC {}", env!("CARGO_PKG_VERSION")));
                if ui.button("Buscar actualizaciones").clicked() {
                    if let Err(error) = launch_updater() {
                        self.notice = Some(format!("No se pudo abrir el verificador: {error}"));
                    }
                }
            });
        });
        if self.home.show(
            ctx,
            &mut self.preferences,
            self.notice.as_deref(),
            Streak::default(),
        ) {
            match &self.storage {
                Some(storage) => match storage.save(&self.preferences) {
                    Ok(()) => self.notice = None,
                    Err(error) => self.notice = Some(error.to_string()),
                },
                None => self.notice = Some("El almacenamiento local no está disponible.".into()),
            }
        }
    }
}

fn launch_updater() -> std::io::Result<()> {
    let updater = std::env::current_exe()?.with_file_name("aimc-updater.exe");
    std::process::Command::new(updater)
        .arg("--installed-version")
        .arg(env!("CARGO_PKG_VERSION"))
        .spawn()?;
    Ok(())
}

fn diagnostics() -> std::io::Result<()> {
    let mut log = StartupLog::open_default()?;
    log.record("Comprobación de diagnóstico sin ventana")?;
    println!("AIMC {}", env!("CARGO_PKG_VERSION"));
    println!("Arquitectura: {}", std::env::consts::ARCH);
    println!("Registro: {}", log.path().display());
    println!("Escritura del registro: correcta");
    println!("GPU: no comprobada en este modo");
    Ok(())
}

fn main() -> eframe::Result<()> {
    let argument = std::env::args_os().nth(1);
    match argument.as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--version") => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some("--diagnostics") => {
            if let Err(error) = diagnostics() {
                eprintln!("Error de diagnóstico: {error}");
                std::process::exit(1);
            }
            return Ok(());
        }
        _ => {}
    }
    let mut log = match StartupLog::open_default() {
        Ok(log) => Some(log),
        Err(error) => {
            eprintln!("No se pudo abrir el registro de inicio: {error}");
            None
        }
    };
    if let Some(log) = &mut log {
        if let Err(error) = log.record(concat!(
            "Inicio de AIMC ",
            env!("CARGO_PKG_VERSION"),
            " con wgpu"
        )) {
            eprintln!("No se pudo escribir el registro: {error}");
        }
    }
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([640.0, 420.0]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "AIMC",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    );
    match &result {
        Ok(()) => {
            if let Some(log) = &mut log {
                if let Err(error) = log.record("Cierre normal") {
                    eprintln!("No se pudo escribir el registro: {error}");
                }
            }
        }
        Err(error) => {
            eprintln!("AIMC no pudo iniciar o mantener la ventana. Comprueba los controladores gráficos. Error: {error}");
            if let Some(log) = &mut log {
                if let Err(write_error) =
                    log.record(&format!("Error de ventana o gráficos: {error}"))
                {
                    eprintln!("No se pudo escribir el registro: {write_error}");
                }
                eprintln!("Registro: {}", log.path().display());
            }
        }
    }
    result
}
