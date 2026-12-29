use crate::theme;
use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui};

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
            Self::Gridshot => "Galería de esferas verdes con iluminación mate.",
            Self::Flick => "Escultura esférica en una sala de exposición.",
            Self::Tracking => "Composición de formas abstractas en profundidad.",
            Self::Mosaic => "Colección de formas y materiales geométricos.",
            Self::Sequence => "Serie de esculturas en distintos planos.",
            Self::Orbit => "Instalación escultórica de esferas.",
        }
    }

    pub fn matches(self, category: Option<Category>, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        category.is_none_or(|category| self.category() == category)
            && (self.name().to_lowercase().contains(&query)
                || self.category().label().to_lowercase().contains(&query))
    }
}

/// Static illustration for the library. No gameplay or input handling.
pub fn thumbnail(ui: &mut Ui, exercise: Exercise, height: f32) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width().max(1.0), height), Sense::hover());
    paint_cover(&ui.painter_at(rect), rect, exercise, theme::ACCENT, 0.0);
}

/// Decorative cover illustration, not an interactive scene.
pub fn paint_cover(painter: &Painter, rect: Rect, exercise: Exercise, tint: Color32, light: f32) {
    painter.rect_filled(rect, theme::RADIUS, theme::ELEVATED);
    let height = rect.height();
    let point = |x: f32, y: f32| pos2(rect.left() + rect.width() * x, rect.top() + height * y);
    let wall = Color32::from_rgb(28, 35, 30);
    let floor = Color32::from_rgb(38, 46, 40);
    let edge = Stroke::new(0.8, Color32::from_rgb(54, 64, 57));
    painter.add(Shape::convex_polygon(
        vec![
            point(0.0, 0.0),
            point(0.68, 0.0),
            point(0.68, 0.60),
            point(0.0, 0.82),
        ],
        wall,
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        vec![
            point(0.68, 0.0),
            point(1.0, 0.16),
            point(1.0, 0.82),
            point(0.68, 0.60),
        ],
        Color32::from_rgb(21, 27, 23),
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        vec![
            point(0.0, 0.82),
            point(0.68, 0.60),
            point(1.0, 0.82),
            point(1.0, 1.0),
            point(0.0, 1.0),
        ],
        floor,
        Stroke::NONE,
    ));
    for i in 1..5 {
        let x = i as f32 / 5.0;
        painter.line_segment([point(x, 1.0), point(0.68, 0.60)], edge);
    }

    // Hand-authored compositions for decorative cover art only.
    let objects: &[(f32, f32, f32)] = match exercise {
        Exercise::Gridshot => &[(0.70, 0.32, 0.12), (0.28, 0.47, 0.17), (0.53, 0.65, 0.20)],
        Exercise::Flick => &[(0.54, 0.48, 0.28)],
        Exercise::Tracking => &[(0.76, 0.30, 0.09), (0.55, 0.43, 0.13), (0.30, 0.59, 0.19)],
        Exercise::Mosaic => &[(0.72, 0.42, 0.14), (0.32, 0.42, 0.14), (0.52, 0.68, 0.18)],
        Exercise::Sequence => &[(0.72, 0.33, 0.11), (0.49, 0.47, 0.15), (0.24, 0.65, 0.19)],
        Exercise::Orbit => &[(0.68, 0.29, 0.10), (0.48, 0.49, 0.23), (0.78, 0.69, 0.09)],
    };
    let scale = height.min(rect.width());
    for &(x, y, size) in objects {
        let center = point(x, y);
        let radius = scale * size;
        let shadow = pos2(center.x + radius * 0.20, center.y + radius * 0.90);
        painter.add(Shape::ellipse_filled(
            shadow,
            vec2(radius * 0.85, radius * 0.20),
            Color32::from_black_alpha(85),
        ));
        matte_sphere(painter, center, radius, tint, light);
    }
}

/// Layered illustration of a matte sphere; the highlights are static.
fn matte_sphere(painter: &Painter, center: Pos2, radius: f32, tint: Color32, light: f32) {
    painter.circle_filled(center, radius, tint.gamma_multiply(0.28));
    for i in 0..16 {
        let t = i as f32 / 16.0;
        let offset = vec2(-0.27 + light * 0.16, -0.30) * radius * t;
        let shade = tint.gamma_multiply(0.38 + 0.48 * t);
        painter.circle_filled(center + offset, radius * (0.96 - 0.60 * t), shade);
    }
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(0.7, tint.gamma_multiply(0.55)),
    );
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
