//! demo_effects.rs — Refrezco de `pendientes_importantes/demo_effects.rs`.
//!
//! Parte ensamblada: `ry_anim::effects`. El demo legacy usaba `RyditGfx::new`
//! (raylib/GLFW creando ventana); aquí los descriptores JSON de la parte se
//! materializan con primitivas del `Sdl2Backend` (rlgl), con input unificado,
//! gracia de 150 ms y self-check por píxeles.
//!
//! Uso:
//!   SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release --bin demo_effects
//!   RYDIT_DEMO_FRAMES=120 SDL_VIDEODRIVER=offscreen ./target/release/demo_effects

use events_ry::{InputEvent, InputManager, Key};
use ry_anim::effects;
use ry_gfx::backend_sdl2::Sdl2Backend;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::{Duration, Instant};

const W: i32 = 800;
const H: i32 = 600;

const NAMES: [&str; 6] = [
    "Neon Glow",
    "Motion Blur",
    "Chromatic Aberration",
    "Bloom",
    "Particle Trails",
    "Morphing",
];

fn fill(backend: &mut Sdl2Backend, x: i32, y: i32, w: i32, h: i32, c: Color) {
    if w <= 0 || h <= 0 {
        return;
    }
    backend.set_draw_color(c);
    let _ = backend.fill_rect(Rect::new(x, y, w as u32, h as u32));
}

fn draw_neon(backend: &mut Sdl2Backend, t: f64) {
    let cx = 400.0 + 100.0 * (t * 0.7).sin();
    let cy = 300.0 + 80.0 * (t * 1.1).cos();
    for layer in effects::neon_glow(cx, cy, 15.0, 6, 2.2, 0.9, "#FF00FF", t) {
        let (Some(x), Some(y), Some(r)) = (
            layer.get("x").and_then(|v| v.as_f64()),
            layer.get("y").and_then(|v| v.as_f64()),
            layer.get("radius").and_then(|v| v.as_f64()),
        ) else {
            continue;
        };
        let core = layer.get("type").and_then(|v| v.as_str()) == Some("core");
        let (cr, cg, cb) = if core {
            (255, 255, 255)
        } else {
            (255, 0, 255)
        };
        backend.draw_circle(x as i32, y as i32, r as i32, cr, cg, cb);
    }
}

fn draw_blur(backend: &mut Sdl2Backend, t: f64) {
    let mut prev = Vec::new();
    for i in 1..=12 {
        let angle = t * 2.0 - i as f64 * 0.15;
        prev.push((400.0 + 150.0 * angle.cos(), 300.0 + 100.0 * angle.sin()));
    }
    let cx = 400.0 + 150.0 * (t * 2.0).cos();
    let cy = 300.0 + 100.0 * (t * 2.0).sin();
    for b in effects::motion_blur(&prev, (cx, cy), 0.8, 0.85) {
        let (Some(x), Some(y)) = (
            b.get("x").and_then(|v| v.as_f64()),
            b.get("y").and_then(|v| v.as_f64()),
        ) else {
            continue;
        };
        let r = if b.get("type").and_then(|v| v.as_str()) == Some("sharp") {
            12
        } else {
            14
        };
        backend.draw_circle(x as i32, y as i32, r, 0, 220, 255);
    }
}

fn draw_chromatic(backend: &mut Sdl2Backend, t: f64) {
    for ch in effects::chromatic_aberration(400.0, 300.0, 60.0, 15.0, t * 0.5, "circle") {
        let (Some(x), Some(y), Some(r)) = (
            ch.get("x").and_then(|v| v.as_f64()),
            ch.get("y").and_then(|v| v.as_f64()),
            ch.get("radius").and_then(|v| v.as_f64()),
        ) else {
            continue;
        };
        let (cr, cg, cb) = match ch.get("channel").and_then(|v| v.as_str()) {
            Some("red") => (255, 40, 40),
            Some("green") => (40, 255, 40),
            _ => (60, 90, 255),
        };
        backend.draw_circle(x as i32, y as i32, r as i32, cr, cg, cb);
    }
}

fn draw_bloom(backend: &mut Sdl2Backend, t: f64) {
    let sources: Vec<(f64, f64, f64, f64)> = (0..5)
        .map(|i| {
            let angle = t * 0.8 + i as f64 * 1.25;
            let x = 400.0 + 200.0 * angle.cos();
            let y = 300.0 + 150.0 * angle.sin();
            let intensity = 0.5 + 0.5 * (t * 2.0 + i as f64).sin().abs();
            (x, y, intensity, 8.0)
        })
        .collect();
    for b in effects::bloom_effect(&sources, 60.0, 0.7, t) {
        let (Some(x), Some(y), Some(r)) = (
            b.get("x").and_then(|v| v.as_f64()),
            b.get("y").and_then(|v| v.as_f64()),
            b.get("radius").and_then(|v| v.as_f64()),
        ) else {
            continue;
        };
        let halo = b.get("type").and_then(|v| v.as_str()) == Some("bloom_halo");
        let (cr, cg, cb) = if halo {
            (255, 220, 60)
        } else {
            (255, 255, 255)
        };
        backend.draw_circle(x as i32, y as i32, r as i32, cr, cg, cb);
    }
}

fn draw_trails(backend: &mut Sdl2Backend, particles: &[(f64, f64, f64, f64)]) {
    for pt in effects::particle_trails(particles, 15, 0.88, "#FF6600") {
        let (Some(x), Some(y), Some(s)) = (
            pt.get("x").and_then(|v| v.as_f64()),
            pt.get("y").and_then(|v| v.as_f64()),
            pt.get("size").and_then(|v| v.as_f64()),
        ) else {
            continue;
        };
        let core = pt.get("type").and_then(|v| v.as_str()) == Some("particle");
        let (cr, cg, cb) = if core {
            (255, 255, 255)
        } else {
            (255, 110, 30)
        };
        backend.draw_circle(x as i32, y as i32, s as i32, cr, cg, cb);
    }
}

fn draw_morph(backend: &mut Sdl2Backend, t: f64) {
    let triangle = [(0.0, -80.0), (70.0, 60.0), (-70.0, 60.0)];
    let square = [(-60.0, -60.0), (60.0, -60.0), (60.0, 60.0), (-60.0, 60.0)];
    let morph_t = (t * 0.5).sin() * 0.5 + 0.5;
    let points = effects::morph_shapes(&triangle, &square, morph_t, "ease_in_out");
    backend.set_draw_color(Color::RGB(60, 255, 120));
    for i in 0..points.len() {
        let j = (i + 1) % points.len();
        let (Some(x1), Some(x2)) = (
            points[i].get("x").and_then(|v| v.as_f64()),
            points[j].get("x").and_then(|v| v.as_f64()),
        ) else {
            continue;
        };
        let y1 = points[i].get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let y2 = points[j].get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
        backend.draw_line((400 + x1 as i32, 300 + y1 as i32), (400 + x2 as i32, 300 + y2 as i32));
    }
    backend.draw_text_old(
        &format!("Morph: {:.0}%", morph_t * 100.0),
        350,
        500,
        14,
        255,
        255,
        255,
    );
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
    println!("=== Ry-Dit | Efectos (parte ry_anim::effects) ===");
    println!("Backend: SDL2 + RLGL | 1-6 cambiar efecto | ESC salir");

    let mut backend = Sdl2Backend::new("Ry-Dit | Efectos SDL2+RLGL", W, H)?;
    let mut input = InputManager::new();
    input.input_state_mut().set_grace_ms(150);

    let max_frames: u64 = std::env::var("RYDIT_DEMO_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let mut particles: Vec<(f64, f64, f64, f64)> = Vec::new();
    for i in 0..5 {
        let angle = i as f64 * 1.2;
        particles.push((400.0, 300.0, angle.cos() * 3.0, angle.sin() * 3.0));
    }

    let mut current = 0usize;
    let mut t = 0.0f64;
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
                InputEvent::KeyPressed { key: Key::Num1 } => current = 0,
                InputEvent::KeyPressed { key: Key::Num2 } => current = 1,
                InputEvent::KeyPressed { key: Key::Num3 } => current = 2,
                InputEvent::KeyPressed { key: Key::Num4 } => current = 3,
                InputEvent::KeyPressed { key: Key::Num5 } => current = 4,
                InputEvent::KeyPressed { key: Key::Num6 } => current = 5,
                _ => {}
            }
        }
        if !running {
            break;
        }

        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.05) as f64;
        last = now;
        t += dt;

        for p in &mut particles {
            p.0 += p.2;
            p.1 += p.3;
            if p.0 < 50.0 || p.0 > 750.0 {
                p.2 *= -1.0;
            }
            if p.1 < 50.0 || p.1 > 550.0 {
                p.3 *= -1.0;
            }
        }

        fill(&mut backend, 0, 0, W, H, Color::RGB(8, 10, 18));
        match current {
            0 => draw_neon(&mut backend, t),
            1 => draw_blur(&mut backend, t),
            2 => draw_chromatic(&mut backend, t),
            3 => draw_bloom(&mut backend, t),
            4 => draw_trails(&mut backend, &particles),
            _ => draw_morph(&mut backend, t),
        }
        backend.draw_text_old(
            &format!("{} (t={:.1})", NAMES[current], t),
            10,
            15,
            16,
            235,
            235,
            235,
        );
        backend.draw_text_old("1-6 cambiar | ESC salir", 10, H - 26, 12, 150, 150, 150);

        if max_frames > 0 && frame >= max_frames {
            painted = count_painted();
        }
        backend.present();
        std::thread::sleep(Duration::from_millis(16));

        if max_frames > 0 && frame >= max_frames {
            break;
        }
    }

    let ok = painted > 5_000;
    println!(
        "SELF-CHECK: {} | frames={} efecto={} painted={}",
        if ok { "OK" } else { "FALLÓ" },
        frame,
        NAMES[current],
        painted
    );
    if ok {
        Ok(())
    } else {
        Err("demo_effects: self-check falló".to_string())
    }
}
