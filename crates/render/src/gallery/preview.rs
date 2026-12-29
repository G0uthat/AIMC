use super::{art, render, Quality, Triangle};
use crate::theme;
use egui::{TextureHandle, TextureOptions, Ui};
use std::time::Duration;

const FRAME_COUNT: usize = 8;
const FRAME_SECONDS: f64 = 0.4;

#[derive(Default)]
struct Playback {
    playing: bool,
    frame: usize,
    next_at: f64,
}

impl Playback {
    fn start(&mut self, now: f64) {
        self.playing = true;
        self.next_at = now + FRAME_SECONDS;
    }

    fn pause(&mut self) {
        self.playing = false;
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn tick(&mut self, now: f64) {
        if self.playing && now >= self.next_at {
            self.frame = (self.frame + 1) % FRAME_COUNT;
            self.next_at = now + FRAME_SECONDS;
        }
    }
}

#[derive(Default)]
pub(super) struct Preview {
    playback: Playback,
    mesh: Option<Vec<Triangle>>,
    frames: [Option<TextureHandle>; FRAME_COUNT],
}

impl Preview {
    pub(super) fn pause(&mut self) {
        self.playback.pause();
    }

    pub(super) fn show(&mut self, ui: &mut Ui, reduced_motion: bool) {
        ui.separator();
        ui.heading("Vista previa de la escultura");
        ui.label(theme::secondary(
            "Secuencia local de ocho imágenes del arte original de AIMC.",
        ));
        if reduced_motion {
            self.playback.reset();
        }
        let now = ui.input(|input| input.time);
        ui.horizontal_wrapped(|ui| {
            let label = if self.playback.playing {
                "Pausar"
            } else {
                "Reproducir"
            };
            if ui
                .add_enabled(!reduced_motion, egui::Button::new(label))
                .clicked()
            {
                if self.playback.playing {
                    self.playback.pause();
                } else {
                    self.playback.start(now);
                }
            }
            if ui.button("Restablecer").clicked() {
                self.playback.reset();
            }
        });
        if reduced_motion {
            ui.label(theme::secondary(
                "Movimiento reducido activo: solo se muestra la imagen fija.",
            ));
        }
        self.playback.tick(now);
        let frame = self.playback.frame;
        if self.frames[frame].is_none() {
            if self.mesh.is_none() {
                match art::load() {
                    Ok(mesh) => self.mesh = Some(mesh),
                    Err(error) => {
                        self.playback.pause();
                        ui.colored_label(theme::ERROR, error);
                        return;
                    }
                }
            }
            if let Some(mesh) = &self.mesh {
                let image = render(
                    mesh,
                    frame as f32 * std::f32::consts::FRAC_PI_4,
                    Quality::Low,
                );
                self.frames[frame] = Some(ui.ctx().load_texture(
                    format!("sculpture-preview-{frame}"),
                    image,
                    TextureOptions::LINEAR,
                ));
            }
        }
        if let Some(texture) = &self.frames[frame] {
            let width = ui.available_width().clamp(1.0, 480.0);
            ui.image((texture.id(), egui::vec2(width, width * 0.625)));
        }
        ui.label(theme::secondary(&format!(
            "Imagen {} de {} · 320 × 200",
            frame + 1,
            FRAME_COUNT
        )));
        if self.playback.playing {
            ui.ctx().request_repaint_after(Duration::from_secs_f64(
                (self.playback.next_at - now).max(0.01),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_is_manual_and_wraps() {
        let mut player = Playback::default();
        player.tick(100.0);
        assert_eq!(player.frame, 0);
        player.start(100.0);
        player.tick(100.1);
        assert_eq!(player.frame, 0);
        for step in 1..=FRAME_COUNT {
            player.tick(100.0 + step as f64);
        }
        assert_eq!(player.frame, 0);
    }

    #[test]
    fn pause_preserves_frame_and_reset_clears_it() {
        let mut player = Playback::default();
        player.start(0.0);
        player.tick(1.0);
        assert_eq!(player.frame, 1);
        player.pause();
        player.tick(100.0);
        assert_eq!(player.frame, 1);
        player.start(100.0);
        player.tick(100.1);
        assert_eq!(player.frame, 1);
        player.reset();
        assert_eq!(player.frame, 0);
        assert!(!player.playing);
    }
}
