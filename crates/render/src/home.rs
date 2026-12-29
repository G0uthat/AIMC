use crate::theme;
use aimc_core::{
    streak::Streak, Preferences, DEFAULT_PROMPT, DEFAULT_SPEED, MAX_PROMPT_CHARS, MAX_SPEED,
    MIN_SPEED,
};
use egui::{Align, Context, Layout, Margin, RichText, Vec2};

#[derive(Default)]
pub struct Home {
    collapsed: bool,
    message: Option<String>,
}

impl Home {
    pub fn show(
        &mut self,
        ctx: &Context,
        preferences: &mut Preferences,
        notice: Option<&str>,
        streak: Streak,
    ) -> bool {
        let compact = ctx.screen_rect().width() < theme::BREAKPOINT;
        let collapsed = compact || self.collapsed;
        let mut save = false;
        egui::TopBottomPanel::bottom("bottom")
            .exact_height(theme::BOTTOM)
            .frame(
                egui::Frame::new()
                    .fill(theme::SURFACE)
                    .inner_margin(Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.vertical(|ui| {
                        ui.label(theme::secondary("Último ejercicio"));
                        ui.label("Sin sesiones");
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_enabled(false, theme::primary("Jugar"));
                        ui.label(theme::secondary("60 s"));
                    });
                });
            });
        egui::SidePanel::left("navigation")
            .resizable(false)
            .exact_width(if collapsed {
                theme::SIDEBAR_COLLAPSED
            } else {
                theme::SIDEBAR
            })
            .frame(
                egui::Frame::new()
                    .fill(theme::SURFACE)
                    .inner_margin(Margin::same(8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .button(if collapsed { ">" } else { "<" })
                        .on_hover_text("Contraer o expandir")
                        .clicked()
                        && !compact
                    {
                        self.collapsed = !self.collapsed;
                    }
                    if !collapsed {
                        ui.label(RichText::new("AIMC").strong().size(20.0));
                    }
                });
                ui.add_space(16.0);
                for (name, short, active) in [
                    ("Inicio", "I", true),
                    ("Ejercicios", "E", false),
                    ("Historial", "H", false),
                    ("Ajustes", "A", false),
                ] {
                    let label = if collapsed { short } else { name };
                    let button = egui::Button::new(RichText::new(label).color(if active {
                        theme::ACCENT
                    } else {
                        theme::TEXT
                    }))
                    .fill(if active {
                        theme::ELEVATED
                    } else {
                        theme::SURFACE
                    })
                    .min_size(Vec2::new(ui.available_width(), 32.0));
                    if ui.add(button).on_hover_text(name).clicked() && !active {
                        self.message = Some(format!("{name}: disponible en una fase posterior."));
                    }
                }
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(Margin::same(16)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.heading("Hola");
                    ui.label(theme::secondary("Inicio"));
                    if let Some(notice) = notice { ui.label(RichText::new(notice).color(theme::ERROR)); }
                    if let Some(message) = &self.message { ui.label(theme::secondary(message)); }
                    ui.add_space(theme::GAP);
                    theme::panel().show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.heading("Continuar entrenando");
                        ui.label("Aún no tienes sesiones.");
                        if ui.add(theme::primary("Ir a Ejercicios")).clicked() {
                            self.message = Some("El catálogo se incorporará en su fase de desarrollo.".into());
                        }
                    });
                    ui.add_space(theme::GAP);
                    ui.heading("Ejercicios recientes");
                    ui.label(theme::secondary("No hay ejercicios recientes."));
                    ui.separator();
                    ui.heading("Progreso de la semana");
                    ui.label(theme::secondary("Aún no hay actividad esta semana."));
                    ui.separator();
                    if preferences.show_streak {
                        ui.heading("Racha de actividad");
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(format!("{} días", streak.current)).strong().size(24.0));
                            ui.label(theme::secondary(&format!("Mejor racha: {} días", streak.best)));
                        });
                        ui.label(theme::secondary("Un día cuenta una sola vez. Descansar también está bien."));
                        ui.separator();
                    }
                    ui.heading("Sensibilidad");
                    ui.label(theme::secondary("Preferencia local de velocidad de control. No modifica Windows ni otros juegos."));
                    ui.add(egui::Slider::new(&mut preferences.pointer_speed, MIN_SPEED..=MAX_SPEED).fixed_decimals(2).text("Multiplicador"));
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(theme::primary("Guardar")).clicked() { save = true; }
                        if ui.button("Restablecer").clicked() { preferences.pointer_speed = DEFAULT_SPEED; }
                    });
                    ui.label(theme::secondary("El valor se guarda; los ejercicios interactivos aún no están habilitados."));
                    ui.separator();
                    ui.heading("Preferencias de ánimo");
                    ui.checkbox(&mut preferences.show_streak, "Mostrar racha en Inicio");
                    ui.label(theme::secondary("Prompt personal: describe el tono que prefieres. No incluyas datos privados."));
                    ui.add(egui::TextEdit::multiline(&mut preferences.encouragement_prompt)
                        .desired_rows(3).desired_width(f32::INFINITY).char_limit(MAX_PROMPT_CHARS));
                    ui.label(theme::secondary(&format!("{} / {} caracteres", preferences.encouragement_prompt.chars().count(), MAX_PROMPT_CHARS)));
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(theme::primary("Guardar preferencias")).clicked() { save = true; }
                        if ui.button("Restablecer prompt").clicked() {
                            preferences.encouragement_prompt = DEFAULT_PROMPT.into();
                        }
                    });
                    ui.label(theme::secondary("El prompt solo se guarda localmente. La API y el historial de sesiones aún no están conectados."));
                });
            });
        save
    }
}
