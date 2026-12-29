use crate::theme;
use aimc_core::GalleryQuality as Quality;
use egui::{Color32, ColorImage, TextureHandle, TextureOptions, Ui};

mod art;
mod preview;

type Point = [f32; 3];

#[derive(Clone, Copy)]
struct Triangle {
    points: [Point; 3],
    color: Color32,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Exhibit {
    #[default]
    Gallery,
    Garden,
    Pavilion,
    Sculpture,
}

impl Exhibit {
    fn label(self) -> &'static str {
        match self {
            Self::Gallery => "Galería esmeralda",
            Self::Garden => "Jardín geométrico",
            Self::Pavilion => "Pabellón",
            Self::Sculpture => "Escultura OBJ",
        }
    }
}

#[derive(Default)]
pub struct Gallery {
    exhibit: Exhibit,
    angle: u8,
    quality: Quality,
    texture: Option<TextureHandle>,
    triangle_count: usize,
    preview: preview::Preview,
}

impl Gallery {
    pub fn pause_preview(&mut self) {
        self.preview.pause();
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        quality_preference: &mut Quality,
        reduced_motion: bool,
    ) -> bool {
        ui.heading("Galería 3D");
        ui.label(theme::secondary(
            "Visor de esculturas y arquitectura original, sin interacción de juego.",
        ));
        let previous = (self.exhibit, self.angle, self.quality);
        let original_quality = *quality_preference;
        self.quality = original_quality;
        ui.horizontal_wrapped(|ui| {
            for exhibit in [
                Exhibit::Gallery,
                Exhibit::Garden,
                Exhibit::Pavilion,
                Exhibit::Sculpture,
            ] {
                ui.selectable_value(&mut self.exhibit, exhibit, exhibit.label());
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Girar izquierda").clicked() {
                self.angle = (self.angle + 7) % 8;
            }
            if ui.button("Girar derecha").clicked() {
                self.angle = (self.angle + 1) % 8;
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Calidad gráfica");
            for quality in Quality::ALL {
                ui.selectable_value(&mut self.quality, quality, quality.label());
            }
        });
        *quality_preference = self.quality;
        let preference_changed = original_quality != self.quality;
        if self.texture.is_none() || previous != (self.exhibit, self.angle, self.quality) {
            let triangles = match geometry(self.exhibit) {
                Ok(mesh) => mesh,
                Err(error) => {
                    self.texture = None;
                    ui.colored_label(theme::ERROR, error);
                    return preference_changed;
                }
            };
            self.triangle_count = triangles.len();
            let image = render(
                &triangles,
                f32::from(self.angle) * std::f32::consts::FRAC_PI_4,
                self.quality,
            );
            if let Some(texture) = &mut self.texture {
                texture.set(image, TextureOptions::LINEAR);
            } else {
                self.texture = Some(ui.ctx().load_texture(
                    "gallery-render",
                    image,
                    TextureOptions::LINEAR,
                ));
            }
        }
        let [pixel_width, pixel_height] = self.quality.size();
        if let Some(texture) = &self.texture {
            let width = ui.available_width().clamp(1.0, 720.0);
            let height = width * pixel_height as f32 / pixel_width as f32;
            ui.image((texture.id(), egui::vec2(width, height)));
        }
        ui.label(theme::secondary(&format!(
            "{} triángulos · {} × {} · imagen en caché",
            self.triangle_count, pixel_width, pixel_height
        )));
        self.preview.show(ui, reduced_motion);
        preference_changed
    }
}

fn geometry(exhibit: Exhibit) -> Result<Vec<Triangle>, &'static str> {
    let mut mesh = Vec::new();
    let stone = Color32::from_rgb(105, 119, 110);
    let green = Color32::from_rgb(50, 175, 106);
    let base = Color32::from_rgb(64, 74, 68);
    cuboid(&mut mesh, [0.0, -0.3, 0.0], [5.6, 0.3, 5.6], base);
    match exhibit {
        Exhibit::Gallery => {
            cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.5, 0.9, 1.5], stone);
            sphere(&mut mesh, [0.0, 1.65, 0.0], 0.75, green);
        }
        Exhibit::Garden => {
            cuboid(&mut mesh, [0.0, 0.0, 0.0], [3.4, 0.2, 3.4], stone);
            for x in [-1.0, 1.0] {
                cuboid(&mut mesh, [x, 0.2, 0.0], [0.65, 0.7, 0.65], base);
                sphere(&mut mesh, [x, 1.35, 0.0], 0.45, green);
            }
        }
        Exhibit::Pavilion => {
            for x in [-1.9, 1.9] {
                for z in [-1.9, 1.9] {
                    cuboid(&mut mesh, [x, 0.0, z], [0.25, 2.3, 0.25], stone);
                }
            }
            cuboid(&mut mesh, [0.0, 2.3, 0.0], [4.2, 0.18, 4.2], base);
            cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.6, 1.0], stone);
            sphere(&mut mesh, [0.0, 1.1, 0.0], 0.5, green);
        }
        Exhibit::Sculpture => return art::load(),
    }
    Ok(mesh)
}

fn cuboid(mesh: &mut Vec<Triangle>, origin: Point, size: Point, color: Color32) {
    let [x, y, z] = origin;
    let [w, h, d] = size;
    let a = x - w * 0.5;
    let b = x + w * 0.5;
    let c = z - d * 0.5;
    let e = z + d * 0.5;
    let vertices = [
        [a, y, c],
        [b, y, c],
        [b, y + h, c],
        [a, y + h, c],
        [a, y, e],
        [b, y, e],
        [b, y + h, e],
        [a, y + h, e],
    ];
    for [i, j, k, l] in [
        [0, 1, 2, 3],
        [4, 7, 6, 5],
        [0, 4, 5, 1],
        [3, 2, 6, 7],
        [0, 3, 7, 4],
        [1, 5, 6, 2],
    ] {
        mesh.push(Triangle {
            points: [vertices[i], vertices[j], vertices[k]],
            color,
        });
        mesh.push(Triangle {
            points: [vertices[i], vertices[k], vertices[l]],
            color,
        });
    }
}

fn sphere(mesh: &mut Vec<Triangle>, origin: Point, radius: f32, color: Color32) {
    let point = |i: usize, j: usize| {
        let p = i as f32 * std::f32::consts::PI / 10.0;
        let a = j as f32 * std::f32::consts::TAU / 20.0;
        [
            origin[0] + radius * p.sin() * a.cos(),
            origin[1] + radius * p.cos(),
            origin[2] + radius * p.sin() * a.sin(),
        ]
    };
    for i in 0..10 {
        for j in 0..20 {
            let a = point(i, j);
            let b = point(i + 1, j);
            let c = point(i + 1, j + 1);
            let d = point(i, j + 1);
            if i < 9 {
                mesh.push(Triangle {
                    points: [a, b, c],
                    color,
                });
            }
            if i > 0 {
                mesh.push(Triangle {
                    points: [a, c, d],
                    color,
                });
            }
        }
    }
}

fn subtract(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn shade(triangle: &Triangle) -> Color32 {
    let [a, b, c] = triangle.points;
    let u = subtract(b, a);
    let v = subtract(c, a);
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = n.iter().map(|x| x * x).sum::<f32>().sqrt().max(0.00001);
    let light = ((n[0] * 0.3 + n[1] * 0.8 + n[2] * 0.5) / length).abs();
    triangle.color.gamma_multiply(0.45 + 0.55 * light)
}

fn project(p: Point, angle: f32, [width, height]: [usize; 2]) -> Point {
    let [x, y, z] = p;
    let (sin, cos) = angle.sin_cos();
    let horizontal = x * cos - z * sin;
    let forward = x * sin + z * cos;
    let scale = height as f32 * (37.0 / 300.0);
    [
        width as f32 * 0.5 + horizontal * scale,
        height as f32 * 0.62 + (forward * 0.55 - y * 0.835) * scale,
        forward * 0.835 + y * 0.55,
    ]
}

fn edge(a: Point, b: Point, x: f32, y: f32) -> f32 {
    (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
}

fn render(mesh: &[Triangle], angle: f32, quality: Quality) -> ColorImage {
    let [width, height] = quality.size();
    let mut image = ColorImage::new([width, height], theme::BG);
    let mut depth = vec![f32::NEG_INFINITY; width * height];
    for triangle in mesh {
        let [a, b, c] = triangle.points.map(|p| project(p, angle, [width, height]));
        let area = edge(a, b, c[0], c[1]);
        if area.abs() < 0.0001 {
            continue;
        }
        let x0 = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
        let x1 = a[0].max(b[0]).max(c[0]).ceil().min(width as f32) as usize;
        let y0 = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
        let y1 = a[1].max(b[1]).max(c[1]).ceil().min(height as f32) as usize;
        let color = shade(triangle);
        for y in y0..y1 {
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let w0 = edge(b, c, px, py) / area;
                let w1 = edge(c, a, px, py) / area;
                let w2 = edge(a, b, px, py) / area;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                let index = y * width + x;
                if z > depth[index] {
                    depth[index] = z;
                    image.pixels[index] = color;
                }
            }
        }
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_are_compact_and_produce_visible_images() -> Result<(), &'static str> {
        for exhibit in [
            Exhibit::Gallery,
            Exhibit::Garden,
            Exhibit::Pavilion,
            Exhibit::Sculpture,
        ] {
            let mesh = geometry(exhibit)?;
            assert!(!mesh.is_empty());
            assert!(mesh.len() < 1000);
            for quality in [Quality::Low, Quality::Medium, Quality::High] {
                let image = render(&mesh, 0.5, quality);
                assert_eq!(image.size, quality.size());
                assert!(image.pixels.iter().any(|pixel| *pixel != theme::BG));
            }
        }
        Ok(())
    }
}
