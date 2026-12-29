use crate::theme;
use egui::{pos2, vec2, Color32, Rect, Sense, Stroke, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Selection,
    Movement,
    Patterns,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Self::Selection => "Selección",
            Self::Movement => "Movimiento",
            Self::Patterns => "Patrones",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exercise {
    Gridshot,
    Flick,
    Tracking,
    Mosaic,
    Sequence,
    Orbit,
}

impl Exercise {
    pub const ALL: [Self; 6] = [
        Self::Gridshot,
        Self::Flick,
        Self::Tracking,
        Self::Mosaic,
        Self::Sequence,
        Self::Orbit,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Gridshot => "Gridshot",
            Self::Flick => "Flick",
            Self::Tracking => "Tracking",
            Self::Mosaic => "Mosaico",
            Self::Sequence => "Secuencias",
            Self::Orbit => "Órbita",
        }
    }

    pub fn category(self) -> Category {
        match self {
            Self::Gridshot | Self::Flick => Category::Selection,
            Self::Tracking | Self::Orbit => Category::Movement,
            Self::Mosaic | Self::Sequence => Category::Patterns,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Gridshot => "Composición de círculos sobre una cuadrícula.",
            Self::Flick => "Diseño visual de un único círculo.",
            Self::Tracking => "Formas abstractas y una trayectoria.",
            Self::Mosaic => "Patrones de colores y formas geométricas.",
            Self::Sequence => "Una secuencia de elementos visuales.",
            Self::Orbit => "Formas dispuestas en una órbita.",
        }
    }

    pub fn matches(self, category: Option<Category>, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        category.is_none_or(|category| self.category() == category)
            && (self.name().to_lowercase().contains(&query)
                || self.category().label().to_lowercase().contains(&query))
    }
}

pub fn thumbnail(ui: &mut Ui, exercise: Exercise, height: f32) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width().max(1.0), height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, theme::RADIUS, theme::ELEVATED);
    let point = |x: f32, y: f32| pos2(rect.left() + rect.width() * x, rect.top() + height * y);
    let ink = Color32::from_rgb(91, 145, 110);
    let radius = (height * 0.11).min(rect.width() * 0.08);
    let stroke = Stroke::new(1.0, theme::BORDER);
    for i in 1..8 {
        let x = i as f32 / 8.0;
        painter.line_segment([point(x, 0.12), point(x, 0.88)], stroke);
    }
    for i in 1..5 {
        let y = i as f32 / 5.0;
        painter.line_segment([point(0.08, y), point(0.92, y)], stroke);
    }
    match exercise {
        Exercise::Gridshot => {
            for (x, y) in [(0.28, 0.38), (0.50, 0.65), (0.72, 0.32)] {
                painter.circle_filled(point(x, y), radius, ink);
            }
        }
        Exercise::Flick => {
            painter.circle_filled(point(0.62, 0.42), radius * 1.2, ink);
            painter.circle_stroke(point(0.62, 0.42), radius * 1.7, Stroke::new(1.0, ink));
        }
        Exercise::Tracking | Exercise::Orbit => {
            let points = [
                point(0.15, 0.70),
                point(0.32, 0.30),
                point(0.52, 0.55),
                point(0.72, 0.26),
                point(0.86, 0.57),
            ];
            for segment in points.windows(2) {
                painter.line_segment([segment[0], segment[1]], Stroke::new(2.0, ink));
            }
            painter.circle_filled(point(0.72, 0.26), radius, ink);
        }
        Exercise::Mosaic | Exercise::Sequence => {
            for (i, color) in [ink, theme::MUTED, theme::BORDER, ink]
                .into_iter()
                .enumerate()
            {
                let center = point(0.23 + i as f32 * 0.18, 0.5);
                painter.rect_filled(
                    Rect::from_center_size(center, vec2(radius * 1.8, radius * 1.8)),
                    4,
                    color,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_by_category_and_name() {
        assert!(Exercise::Gridshot.matches(Some(Category::Selection), " GRID "));
        assert!(!Exercise::Gridshot.matches(Some(Category::Movement), ""));
        assert!(Exercise::Mosaic.matches(None, "mosaico"));
        assert!(!Exercise::Orbit.matches(None, "grid"));
    }
}
