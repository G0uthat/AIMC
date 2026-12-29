use crate::{
    catalog::{thumbnail, Category, Exercise},
    theme,
};
use aimc_core::{
    streak::Streak, Preferences, DEFAULT_PROMPT, DEFAULT_SPEED, MAX_PROMPT_CHARS, MAX_SPEED,
    MIN_SPEED,
};
use egui::{Align, Context, Layout, Margin, RichText, Ui, Vec2};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Page {
    #[default]
    Home,
    Exercises,
    History,
    Settings,
}

impl Page {
    fn label(self) -> &'static str {
        match self {
            Self::Home => "Inicio",
            Self::Exercises => "Ejercicios",
            Self::History => "Historial",
            Self::Settings => "Ajustes",
        }
    }
}

pub struct Home {
    collapsed: bool,
    page: Page,
    selected: Option<Exercise>,
    category: Option<Category>,
    query: String,
    duration: u32,
}

impl Default for Home {
    fn default() -> Self {
        Self {
            collapsed: false,
            page: Page::Home,
            selected: None,
            category: None,
            query: String::new(),
            duration: 60,
        }
    }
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
            .show(ctx, |ui| self.bottom(ui));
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
                        .add_enabled(
                            !compact,
                            egui::Button::new(if collapsed { ">" } else { "<" }),
                        )
                        .on_hover_text("Contraer o expandir")
                        .clicked()
                    {
                        self.collapsed = !self.collapsed;
                    }
                    if !collapsed {
                        ui.label(RichText::new("AIMC").strong().size(22.0));
                    }
                });
                ui.add_space(24.0);
                for page in [Page::Home, Page::Exercises, Page::History, Page::Settings] {
                    if navigation_button(ui, page, self.page == page, collapsed) {
                        self.page = page;
                    }
                }
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(Margin::same(24)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if let Some(notice) = notice {
                            ui.label(RichText::new(notice).color(theme::ERROR));
                        }
                        match self.page {
                            Page::Home => self.dashboard(ui, preferences, streak),
                            Page::Exercises => self.library(ui),
                            Page::History => self.history(ui),
                            Page::Settings => save = Self::settings(ui, preferences),
                        }
                    });
            });
        save
    }

    fn bottom(&mut self, ui: &mut Ui) {
        ui.horizontal_centered(|ui| {
            ui.vertical(|ui| {
                ui.label(theme::secondary("Ejercicio seleccionado"));
                ui.label(self.selected.map_or("Ninguno", Exercise::name));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.selected.is_some() {
                    ui.add_enabled(false, theme::primary("Jugar"))
                        .on_disabled_hover_text("El catálogo es una vista previa.");
                    ui.selectable_value(&mut self.duration, 60, "60 s");
                    ui.selectable_value(&mut self.duration, 30, "30 s");
                } else if ui.add(theme::primary("Explorar")).clicked() {
                    self.page = Page::Exercises;
                }
            });
        });
    }

    fn dashboard(&mut self, ui: &mut Ui, preferences: &Preferences, streak: Streak) {
        ui.label(RichText::new("Hola").size(32.0).strong());
        ui.label(theme::secondary("Tu espacio de coordinación visual"));
        ui.add_space(8.0);
        theme::panel().show(ui, |ui| {
            let exercise = self.selected.unwrap_or(Exercise::Gridshot);
            if ui.available_width() > 520.0 {
                ui.columns(2, |columns| {
                    self.hero_text(&mut columns[0], exercise);
                    thumbnail(&mut columns[1], exercise, 152.0);
                });
            } else {
                thumbnail(ui, exercise, 112.0);
                self.hero_text(ui, exercise);
            }
        });
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.heading("Explora los ejercicios");
            if ui.button("Ver todos").clicked() {
                self.page = Page::Exercises;
            }
        });
        self.cards(ui, &Exercise::ALL[..3]);
        ui.add_space(16.0);
        ui.heading("Ejercicios recientes");
        ui.label(theme::secondary("Todavía no hay sesiones completadas."));
        ui.separator();
        ui.heading("Progreso semanal");
        ui.label(theme::secondary("Sin actividad registrada esta semana."));
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().max(1.0), 42.0),
            egui::Sense::hover(),
        );
        let width = rect.width() / 7.0;
        for i in 0..7 {
            let left = rect.left() + i as f32 * width;
            let day = egui::Rect::from_min_max(
                egui::pos2(left + width * 0.12, rect.top() + 8.0),
                egui::pos2(left + width * 0.88, rect.bottom()),
            );
            ui.painter().rect_filled(day, 4, theme::ELEVATED);
        }
        ui.label(theme::secondary("7 días · sin datos todavía"));
        if preferences.show_streak {
            ui.add_space(16.0);
            theme::panel().show(ui, |ui| {
                ui.label(theme::secondary("Racha de actividad"));
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("{} días", streak.current))
                            .size(26.0)
                            .strong(),
                    );
                    ui.label(theme::secondary(&format!("Récord: {} días", streak.best)));
                });
                ui.label(theme::secondary(
                    "Descansar también forma parte del progreso.",
                ));
            });
        }
    }

    fn hero_text(&mut self, ui: &mut Ui, exercise: Exercise) {
        ui.label(theme::secondary("Continuar entrenando"));
        ui.label(RichText::new(exercise.name()).size(30.0).strong());
        ui.label(theme::secondary(exercise.description()));
        ui.label(theme::secondary("Mejor marca: sin datos"));
        ui.add_space(8.0);
        if ui.add(theme::primary("Explorar ejercicios")).clicked() {
            self.page = Page::Exercises;
        }
    }

    fn library(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Ejercicios").size(32.0).strong());
        ui.label(theme::secondary("Biblioteca de vistas previas"));
        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text("Buscar por nombre o categoría")
                .desired_width(320.0),
        );
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.category, None, "Todos");
            for category in [Category::Selection, Category::Movement, Category::Patterns] {
                ui.selectable_value(&mut self.category, Some(category), category.label());
            }
        });
        ui.add_space(8.0);
        let matching: Vec<_> = Exercise::ALL
            .into_iter()
            .filter(|exercise| exercise.matches(self.category, &self.query))
            .collect();
        if matching.is_empty() {
            ui.label("No se encontraron ejercicios.");
            if ui.button("Limpiar filtros").clicked() {
                self.query.clear();
                self.category = None;
            }
        } else {
            self.cards(ui, &matching);
        }
        ui.label(theme::secondary(
            "Los ejercicios todavía no están disponibles para jugar.",
        ));
    }

    fn cards(&mut self, ui: &mut Ui, exercises: &[Exercise]) {
        let columns = if ui.available_width() >= 700.0 {
            3
        } else if ui.available_width() >= 430.0 {
            2
        } else {
            1
        };
        for group in exercises.chunks(columns) {
            ui.columns(columns, |uis| {
                for (column, exercise) in uis.iter_mut().zip(group.iter().copied()) {
                    theme::panel().show(column, |ui| {
                        thumbnail(ui, exercise, 100.0);
                        ui.label(RichText::new(exercise.name()).strong().size(18.0));
                        ui.label(theme::secondary(exercise.category().label()));
                        ui.label(theme::secondary("Mejor marca: sin datos"));
                        if ui
                            .selectable_label(self.selected == Some(exercise), "Seleccionar")
                            .clicked()
                        {
                            self.selected = Some(exercise);
                        }
                    });
                }
            });
            ui.add_space(8.0);
        }
    }

    fn history(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Historial").size(32.0).strong());
        theme::panel().show(ui, |ui| {
            ui.heading("Sin sesiones");
            ui.label(theme::secondary(
                "Las sesiones completadas aparecerán aquí.",
            ));
            if ui.add(theme::primary("Explorar ejercicios")).clicked() {
                self.page = Page::Exercises;
            }
        });
    }

    fn settings(ui: &mut Ui, preferences: &mut Preferences) -> bool {
        ui.label(RichText::new("Ajustes").size(32.0).strong());
        ui.heading("Control");
        ui.label(theme::secondary(
            "Preferencia local; no modifica otros juegos.",
        ));
        ui.add(
            egui::Slider::new(&mut preferences.pointer_speed, MIN_SPEED..=MAX_SPEED)
                .fixed_decimals(2)
                .text("Multiplicador"),
        );
        if ui.button("Restablecer").clicked() {
            preferences.pointer_speed = DEFAULT_SPEED;
        }
        ui.separator();
        ui.heading("Actividad");
        ui.checkbox(&mut preferences.show_streak, "Mostrar racha en Inicio");
        ui.separator();
        ui.heading("Preferencias de ánimo");
        ui.label(theme::secondary(
            "Prompt local. No incluyas datos privados.",
        ));
        ui.add(
            egui::TextEdit::multiline(&mut preferences.encouragement_prompt)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .char_limit(MAX_PROMPT_CHARS),
        );
        ui.label(theme::secondary(&format!(
            "{} / {} caracteres",
            preferences.encouragement_prompt.chars().count(),
            MAX_PROMPT_CHARS
        )));
        if ui.button("Restablecer prompt").clicked() {
            preferences.encouragement_prompt = DEFAULT_PROMPT.into();
        }
        ui.label(theme::secondary(
            "La conexión con IA todavía no está habilitada.",
        ));
        ui.add_space(16.0);
        ui.add(theme::primary("Guardar preferencias")).clicked()
    }
}

fn navigation_button(ui: &mut Ui, page: Page, active: bool, collapsed: bool) -> bool {
    let label = if collapsed { "" } else { page.label() };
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
    .min_size(Vec2::new(ui.available_width(), 40.0));
    let response = ui.add(button).on_hover_text(page.label());
    let rect = response.rect;
    let x = if collapsed {
        rect.center().x
    } else {
        rect.left() + 20.0
    };
    let center = egui::pos2(x, rect.center().y);
    let color = if active {
        theme::ACCENT
    } else {
        theme::MUTED
    };
    draw_navigation_icon(ui.painter(), page, center, color);
    if active {
        ui.painter().line_segment(
            [
                egui::pos2(rect.left() + 3.0, rect.top() + 8.0),
                egui::pos2(rect.left() + 3.0, rect.bottom() - 8.0),
            ],
            egui::Stroke::new(2.0, theme::ACCENT),
        );
    }
    response.clicked()
}

fn draw_navigation_icon(
    painter: &egui::Painter,
    page: Page,
    center: egui::Pos2,
    color: egui::Color32,
) {
    let point = |x: f32, y: f32| center + egui::vec2(x, y);
    let stroke = egui::Stroke::new(1.5, color);
    let line = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment([point(a.0, a.1), point(b.0, b.1)], stroke);
    };
    match page {
        Page::Home => {
            line((-8.0, -1.0), (0.0, -8.0));
            line((0.0, -8.0), (8.0, -1.0));
            line((-6.0, -2.0), (-6.0, 7.0));
            line((6.0, -2.0), (6.0, 7.0));
            line((-6.0, 7.0), (6.0, 7.0));
        }
        Page::Exercises => {
            for x in [-6.0, 2.0] {
                for y in [-6.0, 2.0] {
                    line((x, y), (x + 4.0, y));
                    line((x + 4.0, y), (x + 4.0, y + 4.0));
                    line((x + 4.0, y + 4.0), (x, y + 4.0));
                    line((x, y + 4.0), (x, y));
                }
            }
        }
        Page::History => {
            painter.circle_stroke(center, 7.0, stroke);
            line((0.0, 0.0), (0.0, -4.0));
            line((0.0, 0.0), (3.0, 2.0));
        }
        Page::Settings => {
            for (y, x) in [(-5.0, -3.0), (0.0, 3.0), (5.0, -1.0)] {
                line((-8.0, y), (8.0, y));
                painter.circle_filled(point(x, y), 2.5, color);
            }
        }
    }
}
