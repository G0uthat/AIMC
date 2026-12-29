use crate::{
    catalog::{paint_cover, thumbnail, Category, Exercise},
    gallery::Gallery,
    theme,
};
use aimc_core::{
    streak::Streak, GalleryQuality, Preferences, DEFAULT_PROMPT, DEFAULT_SPEED, MAX_PROMPT_CHARS,
    MAX_SPEED, MIN_SPEED,
};
use egui::{Align, Color32, Context, Layout, Margin, RichText, Ui};

const DEFAULT_DURATION: u32 = 40;

#[derive(Clone)]
struct QueueEntry {
    exercise: Exercise,
    seconds: u32,
    tint: Color32,
    preview_speed: f32,
    media_ref: String,
    expanded: bool,
}

impl QueueEntry {
    fn new(exercise: Exercise, seconds: u32) -> Self {
        Self {
            exercise,
            seconds,
            tint: theme::ACCENT,
            preview_speed: 1.0,
            media_ref: String::new(),
            expanded: false,
        }
    }
}

fn toggle_selection(queue: &mut Vec<QueueEntry>, exercise: Exercise, seconds: u32) {
    if let Some(index) = queue.iter().position(|entry| entry.exercise == exercise) {
        queue.remove(index);
    } else {
        queue.push(QueueEntry::new(exercise, seconds));
    }
}

fn total_seconds(queue: &[QueueEntry]) -> u32 {
    queue.iter().map(|entry| entry.seconds).sum()
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Page {
    #[default]
    Home,
    Exercises,
    History,
    Settings,
    Queue,
    Gallery,
}

impl Page {
    fn label(self) -> &'static str {
        match self {
            Self::Home => "Inicio",
            Self::Exercises => "Ejercicios",
            Self::History => "Historial",
            Self::Settings => "Ajustes",
            Self::Queue => "Selección",
            Self::Gallery => "Galería 3D",
        }
    }
}

pub struct Home {
    collapsed: bool,
    page: Page,
    queue: Vec<QueueEntry>,
    category: Option<Category>,
    query: String,
    global_duration: u32,
    gallery: Gallery,
    reduced_motion: bool,
}

impl Default for Home {
    fn default() -> Self {
        Self {
            collapsed: false,
            page: Page::Home,
            queue: Vec::new(),
            category: None,
            query: String::new(),
            global_duration: DEFAULT_DURATION,
            gallery: Gallery::default(),
            reduced_motion: false,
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
        self.reduced_motion = preferences.reduced_motion;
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
                            Page::Queue => self.queue_page(ui),
                            Page::Gallery => save = self.gallery_page(ui, preferences),
                        }
                    });
            });
        if self.page != Page::Gallery {
            self.gallery.pause_preview();
        }
        save
    }

    fn bottom(&mut self, ui: &mut Ui) {
        ui.horizontal_centered(|ui| {
            ui.vertical(|ui| {
                ui.label(theme::secondary("Ejercicios seleccionados"));
                ui.label(format!(
                    "{} · {} s",
                    self.queue.len(),
                    total_seconds(&self.queue)
                ));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.queue.is_empty() {
                    if ui.add(theme::primary("Explorar")).clicked() {
                        self.page = Page::Exercises;
                    }
                } else if ui.add(theme::primary("Revisar selección")).clicked() {
                    self.page = Page::Queue;
                }
            });
        });
    }

    fn dashboard(&mut self, ui: &mut Ui, preferences: &Preferences, streak: Streak) {
        ui.label(RichText::new("Hola").size(32.0).strong());
        ui.label(theme::secondary("Tu espacio de coordinación visual"));
        if ui.button("Explorar galería 3D").clicked() {
            self.page = Page::Gallery;
        }
        ui.add_space(8.0);
        theme::panel().show(ui, |ui| {
            let exercise = self
                .queue
                .first()
                .map_or(Exercise::Gridshot, |entry| entry.exercise);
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
        ui.label(theme::secondary(
            "Haz clic en las tarjetas para añadirlas o quitarlas.",
        ));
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
                    let selected = self.queue.iter().any(|entry| entry.exercise == exercise);
                    if library_card(column, exercise, selected, self.reduced_motion) {
                        toggle_selection(&mut self.queue, exercise, self.global_duration);
                    }
                }
            });
            ui.add_space(8.0);
        }
    }

    fn queue_page(&mut self, ui: &mut Ui) {
        ui.label(
            RichText::new("Ejercicios seleccionados")
                .size(32.0)
                .strong(),
        );
        ui.label(theme::secondary(&format!(
            "{} elementos · {} s en total",
            self.queue.len(),
            total_seconds(&self.queue)
        )));
        ui.horizontal_wrapped(|ui| {
            if ui.button("Volver a la biblioteca").clicked() {
                self.page = Page::Exercises;
            }
            ui.label("Duración general");
            ui.add(
                egui::DragValue::new(&mut self.global_duration)
                    .range(1..=600)
                    .suffix(" s"),
            );
            if ui.button("Aplicar a todos").clicked() {
                for entry in &mut self.queue {
                    entry.seconds = self.global_duration;
                }
            }
            if ui.button("Vaciar").clicked() {
                self.queue.clear();
            }
        });
        if self.queue.is_empty() {
            ui.label(theme::secondary("Todavía no has seleccionado nada."));
            return;
        }
        let mut remove = None;
        let mut move_up = None;
        let reduced_motion = self.reduced_motion;
        for (index, entry) in self.queue.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                theme::panel().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(112.0, 72.0), egui::Sense::click());
                        let light = preview_light(
                            ui,
                            response.hovered() && !reduced_motion,
                            entry.preview_speed,
                        );
                        paint_cover(
                            &ui.painter_at(rect),
                            rect,
                            entry.exercise,
                            entry.tint,
                            light,
                        );
                        if response.on_hover_text("Ajustar vista previa").clicked() {
                            entry.expanded = !entry.expanded;
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(entry.exercise.name()).strong());
                            ui.label(theme::secondary(&format!("{} segundos", entry.seconds)));
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Ajustar").clicked() {
                                    entry.expanded = !entry.expanded;
                                }
                                if index > 0 && ui.button("Subir").clicked() {
                                    move_up = Some(index);
                                }
                                if ui.button("Quitar").clicked() {
                                    remove = Some(index);
                                }
                            });
                        });
                    });
                    if entry.expanded {
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Duración");
                            ui.add(
                                egui::DragValue::new(&mut entry.seconds)
                                    .range(1..=600)
                                    .suffix(" s"),
                            );
                            ui.label("Color de portada");
                            ui.color_edit_button_srgba(&mut entry.tint);
                        });
                        ui.add_enabled(
                            !reduced_motion,
                            egui::Slider::new(&mut entry.preview_speed, 0.25..=2.0)
                                .text("Velocidad de animación de portada"),
                        );
                        ui.label(theme::secondary("Referencia multimedia opcional"));
                        ui.add(
                            egui::TextEdit::singleline(&mut entry.media_ref)
                                .hint_text("Archivo o enlace de vista previa")
                                .char_limit(1024)
                                .desired_width(320.0),
                        );
                        ui.label(theme::secondary(
                            "Solo se conserva durante esta ejecución. No se descarga ni reproduce.",
                        ));
                    }
                });
            });
            ui.add_space(8.0);
        }
        if let Some(index) = remove {
            self.queue.remove(index);
        } else if let Some(index) = move_up {
            self.queue.swap(index, index - 1);
        }
        ui.add_enabled(false, theme::primary("Iniciar sesión"))
            .on_disabled_hover_text("La reproducción de sesiones aún no está disponible.");
    }

    fn gallery_page(&mut self, ui: &mut Ui, preferences: &mut Preferences) -> bool {
        if ui.button("Volver a Inicio").clicked() {
            self.page = Page::Home;
        }
        self.gallery.show(
            ui,
            &mut preferences.gallery_quality,
            preferences.reduced_motion,
        )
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
        ui.heading("Calidad gráfica");
        ui.horizontal_wrapped(|ui| {
            for quality in GalleryQuality::ALL {
                ui.selectable_value(&mut preferences.gallery_quality, quality, quality.label());
            }
        });
        let [width, height] = preferences.gallery_quality.size();
        ui.label(theme::secondary(&format!(
            "Resolución del visor: {width} × {height}"
        )));
        ui.separator();
        ui.heading("Accesibilidad");
        ui.checkbox(&mut preferences.reduced_motion, "Reducir movimiento");
        ui.label(theme::secondary(
            "Desactiva la iluminación animada y el brillo móvil de las portadas.",
        ));
        ui.separator();
        ui.heading("Actividad");
        ui.checkbox(&mut preferences.show_streak, "Mostrar racha en Inicio");
        ui.separator();
        egui::CollapsingHeader::new("Preferencias de ánimo · API")
            .default_open(false)
            .show(ui, |ui| {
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
                    "Previsto: mensaje opcional y breve al finalizar una actividad.",
                ));
                ui.label(theme::secondary(
                    "La conexión con IA todavía no está habilitada.",
                ));
            });
        ui.add_space(16.0);
        ui.add(theme::primary("Guardar preferencias")).clicked()
    }
}

fn navigation_button(ui: &mut Ui, page: Page, active: bool, collapsed: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(1.0), 40.0),
        egui::Sense::click(),
    );
    let painter = ui.painter_at(rect);
    let fill = if active || response.hovered() {
        theme::ELEVATED
    } else {
        theme::SURFACE
    };
    painter.rect_filled(rect, theme::RADIUS, fill);
    let x = if collapsed {
        rect.center().x
    } else {
        rect.left() + 20.0
    };
    let color = if active { theme::ACCENT } else { theme::MUTED };
    draw_navigation_icon(&painter, page, egui::pos2(x, rect.center().y), color);
    if !collapsed {
        painter.text(
            egui::pos2(rect.left() + 38.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            page.label(),
            egui::FontId::proportional(14.0),
            if active { theme::ACCENT } else { theme::TEXT },
        );
    }
    if active {
        painter.line_segment(
            [
                egui::pos2(rect.left() + 3.0, rect.top() + 8.0),
                egui::pos2(rect.left() + 3.0, rect.bottom() - 8.0),
            ],
            egui::Stroke::new(2.0, theme::ACCENT),
        );
    }
    response.on_hover_text(page.label()).clicked()
}

fn preview_light(ui: &Ui, hovered: bool, speed: f32) -> f32 {
    if !hovered {
        return 0.0;
    }
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(32));
    (ui.input(|input| input.time) as f32 * speed * 1.5).sin()
}

fn library_card(ui: &mut Ui, exercise: Exercise, selected: bool, reduced_motion: bool) -> bool {
    let width = ui.available_width().max(1.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 190.0), egui::Sense::click());
    let painter = ui.painter_at(rect);
    let hover = if reduced_motion {
        0.0
    } else {
        ui.ctx()
            .animate_bool(response.id.with("hover"), response.hovered())
    };
    painter.rect_filled(rect, theme::RADIUS, theme::SURFACE);
    let cover = egui::Rect::from_min_max(
        rect.min + egui::vec2(10.0, 10.0),
        egui::pos2(rect.right() - 10.0, rect.top() + 114.0),
    );
    paint_cover(
        &ui.painter_at(cover),
        cover,
        exercise,
        theme::ACCENT,
        preview_light(ui, response.hovered() && !reduced_motion, 1.0),
    );
    if hover > 0.0 {
        let center = response.hover_pos().unwrap_or(rect.center());
        for i in (1..=8).rev() {
            let radius = i as f32 * 12.0;
            painter.circle_filled(
                center,
                radius,
                Color32::from_rgba_unmultiplied(47, 191, 113, (3.0 * hover) as u8),
            );
        }
    }
    let left = rect.left() + 12.0;
    painter.text(
        egui::pos2(left, rect.top() + 125.0),
        egui::Align2::LEFT_TOP,
        exercise.name(),
        egui::FontId::proportional(18.0),
        theme::TEXT,
    );
    painter.text(
        egui::pos2(left, rect.top() + 151.0),
        egui::Align2::LEFT_TOP,
        exercise.category().label(),
        egui::FontId::proportional(13.0),
        theme::MUTED,
    );
    if selected {
        let bar = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 8.0, rect.bottom() - 4.0),
            egui::pos2(rect.right() - 8.0, rect.bottom() - 2.0),
        );
        painter.rect_filled(bar, 1, theme::ACCENT);
    }
    painter.rect_stroke(
        rect,
        theme::RADIUS,
        egui::Stroke::new(
            1.0,
            if selected {
                theme::ACCENT
            } else if response.hovered() || response.has_focus() {
                theme::MUTED
            } else {
                theme::BORDER
            },
        ),
        egui::StrokeKind::Inside,
    );
    response
        .on_hover_text(if selected {
            "Quitar de la selección"
        } else {
            "Añadir a la selección"
        })
        .clicked()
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
        Page::Queue | Page::Settings | Page::Gallery => {
            for (y, x) in [(-5.0, -3.0), (0.0, 3.0), (5.0, -1.0)] {
                line((-8.0, y), (8.0, y));
                painter.circle_filled(point(x, y), 2.5, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_is_ordered_and_has_no_duplicates() {
        let mut queue = Vec::new();
        toggle_selection(&mut queue, Exercise::Mosaic, DEFAULT_DURATION);
        toggle_selection(&mut queue, Exercise::Orbit, DEFAULT_DURATION);
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0].exercise, Exercise::Mosaic);
        assert_eq!(total_seconds(&queue), 80);
        queue[0].seconds = 15;
        assert_eq!(total_seconds(&queue), 55);
        toggle_selection(&mut queue, Exercise::Mosaic, DEFAULT_DURATION);
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0].exercise, Exercise::Orbit);
    }
}
