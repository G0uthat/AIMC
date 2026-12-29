use super::{Point, Triangle};
use egui::Color32;
use std::collections::BTreeMap;

const OBJ: &str = include_str!("../../../../assets/art/gallery.obj");
const MTL: &str = include_str!("../../../../assets/art/gallery.mtl");
const MAX_VERTICES: usize = 1024;
const MAX_TRIANGLES: usize = 2048;

pub(super) fn load() -> Result<Vec<Triangle>, &'static str> {
    parse(OBJ, MTL)
}

fn components<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<Point, &'static str> {
    let mut values = [0.0_f32; 3];
    for value in &mut values {
        *value = words
            .next()
            .ok_or("Faltan coordenadas")?
            .parse()
            .map_err(|_| "Número no válido")?;
        if !value.is_finite() {
            return Err("Número no finito");
        }
    }
    if words.next().is_some() {
        return Err("Se esperaban tres componentes");
    }
    Ok(values)
}

fn materials(source: &str) -> Result<BTreeMap<&str, Color32>, &'static str> {
    let mut result = BTreeMap::new();
    let mut name = None;
    for line in source.lines() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("newmtl") => name = words.next(),
            Some("Kd") => {
                let values = components(words)?;
                if values.iter().any(|value| !(0.0..=1.0).contains(value)) {
                    return Err("Color fuera de rango");
                }
                let [r, g, b] = values.map(|value| (value * 255.0).round() as u8);
                result.insert(
                    name.ok_or("Material sin nombre")?,
                    Color32::from_rgb(r, g, b),
                );
            }
            _ => {}
        }
    }
    Ok(result)
}

// Supports only the bundled static artwork subset. No paths, external
// textures, animation, or general-purpose model import are evaluated.
fn parse(obj: &str, mtl: &str) -> Result<Vec<Triangle>, &'static str> {
    let palette = materials(mtl)?;
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    let mut color = None;
    for line in obj.lines() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("v") => {
                if vertices.len() >= MAX_VERTICES {
                    return Err("Demasiados vértices");
                }
                let p = components(words)?;
                if p.iter().any(|value| value.abs() > 10.0) {
                    return Err("Coordenada fuera de los límites de la galería");
                }
                vertices.push(p);
            }
            Some("usemtl") => {
                let name = words.next().ok_or("Falta el material")?;
                color = Some(*palette.get(name).ok_or("Material desconocido")?);
            }
            Some("f") => {
                let material = color.ok_or("Cara sin material")?;
                let mut points = Vec::with_capacity(4);
                for word in words {
                    if points.len() >= 4 {
                        return Err("Solo se admiten caras triangulares o cuadrangulares");
                    }
                    let index = word
                        .parse::<usize>()
                        .ok()
                        .and_then(|index| index.checked_sub(1))
                        .ok_or("Índice no válido")?;
                    points.push(*vertices.get(index).ok_or("Vértice inexistente")?);
                }
                if points.len() < 3 {
                    return Err("Cara incompleta");
                }
                for i in 1..points.len() - 1 {
                    if triangles.len() >= MAX_TRIANGLES {
                        return Err("Demasiados triángulos");
                    }
                    triangles.push(Triangle {
                        points: [points[0], points[i], points[i + 1]],
                        color: material,
                    });
                }
            }
            Some("o" | "mtllib") | None => {}
            Some(word) if word.starts_with('#') => {}
            _ => return Err("Formato de arte no admitido"),
        }
    }
    if triangles.is_empty() {
        return Err("Modelo vacío");
    }
    Ok(triangles)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MATERIAL: &str = "newmtl Test\nKd 0.1 0.5 0.7\n";
    const QUAD: &str = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nusemtl Test\n";

    #[test]
    fn bundled_art_has_expected_triangle_count() -> Result<(), &'static str> {
        assert_eq!(load()?.len(), 552);
        Ok(())
    }

    #[test]
    fn quad_becomes_two_triangles() -> Result<(), &'static str> {
        let mesh = parse(&format!("{QUAD}f 1 2 3 4\n"), MATERIAL)?;
        assert_eq!(mesh.len(), 2);
        assert_eq!(mesh[0].color, Color32::from_rgb(26, 128, 179));
        Ok(())
    }

    #[test]
    fn malformed_art_is_rejected() {
        for face in ["f 0 2 3", "f 1 2 99", "f 1 2", "f 1 2 3 4 1"] {
            assert!(parse(&format!("{QUAD}{face}\n"), MATERIAL).is_err());
        }
        assert!(parse("v NaN 0 0\n", MATERIAL).is_err());
        assert!(parse("v 100 0 0\n", MATERIAL).is_err());
    }
}
