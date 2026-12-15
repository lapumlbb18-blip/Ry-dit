//! demo_transitions.rs — Refrezco de `pendientes_importantes/demo_transitions.rs`.
//!
//! Parte ensamblada: `ry_gfx::transitions` (máquina de estados de 19 transiciones).
//! El demo legacy dibujaba con un `SDL_Canvas` directo; el backend actual ya no
//! expone canvas (renderiza con rlgl), así que la parte se porta a `Sdl2Backend`:
//! mismos tipos `TransitionType`/`Transition`, cobertura geométrica con rlgl,
//! input unificado y `present()` al final del frame.
//!
//! Uso:
//!   SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release --bin demo_transitions
//!   RYDIT_DEMO_FRAMES=120 SDL_VIDEODRIVER=offscreen ./target/release/demo_transitions

use events_ry::{InputEvent, InputManager, Key};
use ry_gfx::backend_sdl2::Sdl2Backend;
use ry_gfx::transitions::{Transition, TransitionType};
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::{Duration, Instant};

const W: i32 = 800;
const H: i32 = 500;
const DURATION: f32 = 1.5;

fn all_transitions() -> Vec<(TransitionType, &'static str)> {
    vec![
        (TransitionType::FadeIn, "Fade In"),
        (TransitionType::FadeOut, "Fade Out"),
        (TransitionType::CrossFade, "Cross Fade"),
        (TransitionType::SlideLeft, "Slide Left"),
        (TransitionType::SlideRight, "Slide Right"),
        (TransitionType::SlideUp, "Slide Up"),
        (TransitionType::SlideDown, "Slide Down"),
        (TransitionType::WipeRight, "Wipe Right"),
        (TransitionType::WipeDown, "Wipe Down"),
        (TransitionType::ZoomIn, "Zoom In"),
        (TransitionType::ZoomOut, "Zoom Out"),
        (TransitionType::CircleOpen, "Circle Open"),
        (TransitionType::CircleClose, "Circle Close"),
        (TransitionType::BlindsHorizontal, "Blinds Horizontal"),
        (TransitionType::BlindsVertical, "Blinds Vertical"),
        (TransitionType::Dissolve, "Dissolve"),
        (TransitionType::Spiral, "Spiral"),
        (TransitionType::Checkerboard, "Checkerboard"),
        (TransitionType::Pixelate, "Pixelate"),
    ]
}

fn fill(backend: &mut Sdl2Backend, x: i32, y: i32, w: i32, h: i32, c: Color) {
    if w <= 0 || h <= 0 {
        return;
    }
    backend.set_draw_color(c);
    let _ = backend.fill_rect(Rect::new(x, y, w as u32, h as u32));
}

/// Cobertura de la escena B sobre la A, parametrizada por el tipo de transición.
/// Es la «parte» portable: solo usa primitivas del backend rlgl.
fn render_cover(backend: &mut Sdl2Backend, kind: &TransitionType, p: f32, b: Color) {
    let p = p.clamp(0.0, 1.0);
    let (w, h) = (W, H);
    let pw = (p * w as f32) as i32;
    let ph = (p * h as f32) as i32;

    match kind {
        TransitionType::FadeIn => fill(backend, 0, 0, pw, h, b),
        TransitionType::FadeOut => fill(backend, w - pw, 0, pw, h, b),
        TransitionType::CrossFade => {
            for y in (0..h).step_by(8) {
                if (y as f32 / h as f32) < p {
                    fill(backend, 0, y, w, 8, b);
                }
            }
        }
        TransitionType::SlideLeft => fill(backend, w - pw, 0, pw, h, b),
        TransitionType::SlideRight => fill(backend, 0, 0, pw, h, b),
        TransitionType::SlideUp => fill(backend, 0, h - ph, w, ph, b),
        TransitionType::SlideDown => fill(backend, 0, 0, w, ph, b),
        TransitionType::WipeLeft => fill(backend, w - pw, 0, pw, h, b),
        TransitionType::WipeRight => fill(backend, 0, 0, pw, h, b),
        TransitionType::WipeUp => fill(backend, 0, h - ph, w, ph, b),
        TransitionType::WipeDown => fill(backend, 0, 0, w, ph, b),
        TransitionType::ZoomIn | TransitionType::CircleOpen => {
            let s = ((p * w.min(h) as f32) as i32).max(1);
            fill(backend, (w - s) / 2, (h - s) / 2, s, s, b);
        }
        TransitionType::ZoomOut | TransitionType::CircleClose => {
            let s = (((1.0 - p) * w.min(h) as f32) as i32).max(1);
            fill(backend, (w - s) / 2, (h - s) / 2, s, s, b);
        }
        TransitionType::BlindsHorizontal => {
            for y in (0..h).step_by(20) {
                let band = y / 20;
                if (band % 2 == 0) || p > 0.5 {
                    fill(backend, 0, y, w, 10, b);
                }
            }
        }
        TransitionType::BlindsVertical => {
            for x in (0..w).step_by(20) {
                let band = x / 20;
                if (band % 2 == 0) || p > 0.5 {
                    fill(backend, x, 0, 10, h, b);
                }
            }
        }
        TransitionType::Dissolve => {
            for y in (0..h).step_by(25) {
                for x in (0..w).step_by(25) {
                    let seed = ((x * 73 + y * 151) % 1000) as f32 / 1000.0;
                    if seed < p {
                        fill(backend, x, y, 25, 25, b);
                    }
                }
            }
        }
        TransitionType::Spiral => {
            for y in (0..h).step_by(16) {
                for x in (0..w).step_by(16) {
                    let dx = (x - w / 2) as f32;
                    let dy = (y - h / 2) as f32;
                    let angle = (dy.atan2(dx) + std::f32::consts::PI) / std::f32::consts::TAU;
                    let radius = (dx * dx + dy * dy).sqrt() / (w as f32 / 2.0);
                    if (angle * 0.6 + radius * 0.4) < p {
                        fill(backend, x, y, 16, 16, b);
                    }
                }
            }
        }
        TransitionType::Checkerboard => {
            for y in (0..h).step_by(40) {
                for x in (0..w).step_by(40) {
                    let phase = (((x / 40) + (y / 40)) % 4) as f32 / 4.0;
                    if p >= phase {
                        fill(backend, x, y, 40, 40, b);
                    }
                }
            }
        }
        TransitionType::Pixelate => {
            let bs: usize = 64;
            let cols = (w as usize / bs) + 1;
            let rows = (h as usize / bs) + 1;
            for gy in 0..rows {
                for gx in 0..cols {
                    let order = (gx + gy * cols) as f32 / (cols * rows) as f32;
                    if order < p {
                        fill(
                            backend,
                            (gx * bs) as i32,
                            (gy * bs) as i32,
                            bs as i32,
                            bs as i32,
                            b,
                        );
                    }
                }
            }
        }
    }
}

fn count_painted() -> u32 {
    unsafe {
        raylib::ffi::rlDrawRenderBatchActive();
        let ptr = raylib::ffi::rlReadScreenPixels(W, H) as *const u8;
        if ptr.is_null() {
            return 0;
        }
        let mut painted = 0u32;
        for i in 0..(W * H) as usize {
            let r = *ptr.add(i * 4) as u32;
            let g = *ptr.add(i * 4 + 1) as u32;
            let b = *ptr.add(i * 4 + 2) as u32;
            if r + g + b > 45 {
                painted += 1;
            }
        }
        raylib::ffi::MemFree(ptr as *mut _);
        painted
    }
}

fn main() -> Result<(), String> {
    println!("=== Ry-Dit | Transiciones (parte ry_gfx::transitions) ===");
    println!("Backend: SDL2 + RLGL | SPACE/←/→ navegar | +/- duración | A auto | ESC salir");

    let mut backend = Sdl2Backend::new("Ry-Dit | Transiciones SDL2+RLGL", W, H)?;
    let mut input = InputManager::new();
    input.input_state_mut().set_grace_ms(150);

    let all = all_transitions();
    let max_frames: u64 = std::env::var("RYDIT_DEMO_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let mut idx = 0usize;
    let mut duration = DURATION;
    let mut auto = true;
    let mut transition = Transition::new(all[0].0.clone(), duration);
    let mut advanced = 0u32;
    let mut frame = 0u64;
    let mut painted = 0u32;
    let mut last = Instant::now();

    loop {
        frame += 1;
        backend.actualizar_input_unificado(&mut input);
        let mut running = true;
        for event in input.poll_events() {
            match event {
                InputEvent::WindowCloseRequested | InputEvent::KeyPressed { key: Key::Escape } => {
                    running = false
                }
                InputEvent::KeyPressed { key: Key::Space } | InputEvent::KeyPressed { key: Key::Right } => {
                    idx = (idx + 1) % all.len();
                    transition = Transition::new(all[idx].0.clone(), duration);
                }
                InputEvent::KeyPressed { key: Key::Left } => {
                    idx = if idx == 0 { all.len() - 1 } else { idx - 1 };
                    transition = Transition::new(all[idx].0.clone(), duration);
                }
                InputEvent::KeyPressed { key: Key::Equal } => {
                    duration = (duration + 0.25).min(5.0);
                    transition.duration = duration;
                }
                InputEvent::KeyPressed { key: Key::Minus } => {
                    duration = (duration - 0.25).max(0.25);
                    transition.duration = duration;
                }
                InputEvent::KeyPressed { key: Key::A } => auto = !auto,
                _ => {}
            }
        }
        if !running {
            break;
        }

        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.05);
        last = now;

        transition.update(dt);
        if transition.done {
            advanced += 1;
            if auto {
                idx = (idx + 1) % all.len();
                transition = Transition::new(all[idx].0.clone(), duration);
            }
        }

        // Escena A y cobertura de escena B según la transición activa.
        fill(&mut backend, 0, 0, W, H, Color::RGB(40, 20, 60));
        backend.draw_text_old("ESCENA A", 40, 60, 20, 255, 140, 140);
        render_cover(
            &mut backend,
            &all[idx].0,
            transition.eased_progress(),
            Color::RGB(20, 40, 60),
        );
        backend.draw_text_old("ESCENA B", W - 150, H - 70, 20, 140, 160, 255);

        // HUD
        fill(&mut backend, 0, 0, W, 34, Color::RGB(8, 10, 18));
        fill(&mut backend, 0, H - 44, W, 44, Color::RGB(8, 10, 18));
        backend.draw_text_old(
            &format!("{}/{}  {}  {:.1}s  auto={}", idx + 1, all.len(), all[idx].1, duration, auto),
            10,
            8,
            16,
            235,
            235,
            120,
        );
        let bar_w = 200;
        fill(&mut backend, 300, H - 16, bar_w, 8, Color::RGB(60, 60, 80));
        fill(
            &mut backend,
            300,
            H - 16,
            (transition.progress() * bar_w as f32) as i32,
            8,
            Color::RGB(100, 200, 255),
        );
        backend.draw_text_old("SPACE/→ next | ← prev | +/- dur | A auto | ESC exit", 10, H - 36, 13, 160, 160, 160);

        if max_frames > 0 && frame >= max_frames {
            painted = count_painted();
        }
        backend.present();
        std::thread::sleep(Duration::from_millis(16));

        if max_frames > 0 && frame >= max_frames {
            break;
        }
    }

    // `advanced` es informativo: con RYDIT_DEMO_FRAMES corto no se completa
    // ninguna transición de 1.5 s; el smoke test valida render + present.
    let ok = painted > 5_000;
    println!(
        "SELF-CHECK: {} | frames={} transiciones={} painted={}",
        if ok { "OK" } else { "FALLÓ" },
        frame,
        advanced,
        painted
    );
    if ok {
        Ok(())
    } else {
        Err("demo_transitions: self-check falló".to_string())
    }
}
