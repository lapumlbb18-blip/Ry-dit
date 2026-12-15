//! demo_cañon_sprite.rs — Versión 1: carga y verificación de assets.
//!
//! Nueva metodología del motor: SDL2 + RLGL (sin raylib/GLFW creando ventana),
//! `backend.actualizar_input_unificado()` + `InputManager` con ventana de gracia,
//! `present()` al final de cada frame.
//!
//! Carga los 3 PNG de `/storage/emulated/0/visha` (alias `storage/shared/visha`)
//! con `Assets::load_texture_from_path` y los dibuja sobre el contexto GL de SDL2
//! mediante `DrawTexturePro`. Al terminar hace un self-check de píxeles.
//!
//! Uso:
//!   SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release --bin demo_cañon_sprite
//!   RYDIT_VISHA_DIR=/ruta/alternativa cargo run -p ry-rs --release --bin demo_cañon_sprite

use events_ry::{InputEvent, InputManager, Key};
use raylib::ffi::{Color as FfiColor, DrawTexturePro, Rectangle, Vector2};
use ry_gfx::backend_sdl2::Sdl2Backend;
use ry_gfx::Assets;
use sdl2::pixels::Color;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const W: i32 = 900;
const H: i32 = 600;

/// (id lógico, archivo dentro de visha/)
const ASSETS: [(&str, &str); 3] = [
    ("torreta", "Vertical Cannon Turret.png"),
    ("proyectil", "Crate Projectile Sprite.png"),
    ("enemigo", "Picsart_25-10-25_13-59-16-500.png"),
];

struct Sprite {
    #[allow(dead_code)]
    id: &'static str,
    #[allow(dead_code)]
    path: String,
    /// Se conserva el wrapper: su `Drop` llama a `UnloadTexture`.
    tex: raylib::prelude::Texture2D,
}

fn visha_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("RYDIT_VISHA_DIR") {
        return PathBuf::from(dir);
    }
    // Termux: /sdcard/shared apunta a /storage/emulated/0
    for candidate in [
        "/storage/emulated/0/visha",
        "/sdcard/shared/visha",
        "/storage/shared/visha",
        "assets/visha",
    ] {
        let path = PathBuf::from(candidate);
        if path.is_dir() {
            return path;
        }
    }
    PathBuf::from("/storage/emulated/0/visha")
}

fn load_sprites() -> Result<Vec<Sprite>, String> {
    let dir = visha_dir();
    let mut sprites = Vec::with_capacity(ASSETS.len());

    for (id, file) in ASSETS {
        let path = dir.join(file);
        if !path.exists() {
            return Err(format!(
                "Asset '{}' no encontrado en '{}' (define RYDIT_VISHA_DIR)",
                file,
                dir.display()
            ));
        }

        // El contexto GL de SDL2 ya está activo cuando se llama aquí.
        let tex = Assets::load_texture_from_path(path.to_str().unwrap_or(file))
            .map_err(|e| format!("No se pudo cargar '{}': {}", path.display(), e))?;
        let raw = *tex.as_ref();
        println!(
            "[ASSETS] {:<10} id={} {}x{}  <- {}",
            id, raw.id, raw.width, raw.height, path.display()
        );

        sprites.push(Sprite {
            id,
            path: path.to_string_lossy().into_owned(),
            tex,
        });
    }

    Ok(sprites)
}

fn draw_sprite(sprite: &Sprite, x: f32, y: f32, w: f32, h: f32) {
    let raw = *sprite.tex.as_ref();
    unsafe {
        DrawTexturePro(
            raw,
            Rectangle {
                x: 0.0,
                y: 0.0,
                width: raw.width as f32,
                height: raw.height as f32,
            },
            Rectangle {
                x,
                y,
                width: w,
                height: h,
            },
            Vector2 { x: 0.0, y: 0.0 },
            0.0,
            FfiColor {
                r: 255,
                g: 255,
                b: 255,
                a: 255,
            },
        );
    }
}

fn count_non_black_pixels() -> u32 {
    unsafe {
        raylib::ffi::rlDrawRenderBatchActive();
        let ptr = raylib::ffi::rlReadScreenPixels(W, H) as *mut u8;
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
    println!("=== Ry-Dit | Cañón Sprite (carga de assets) ===");
    println!("Backend: SDL2 + RLGL | Assets: {}", visha_dir().display());
    println!("ESC = salir\n");

    let mut backend = Sdl2Backend::new("Ry-Dit | Cañón Sprite - Assets", W, H)?;
    let sprites = load_sprites()?;

    let mut input = InputManager::new();
    input.input_state_mut().set_grace_ms(150);

    let mut last = Instant::now();
    let mut painted = 0u32;

    // Tres frames: suficiente para validar carga + gameloop + present.
    for frame in 1..=3u32 {
        backend.actualizar_input_unificado(&mut input);
        for event in input.poll_events() {
            if matches!(
                event,
                InputEvent::WindowCloseRequested | InputEvent::KeyPressed { key: Key::Escape }
            ) {
                println!("[ASSETS] Salida anticipada en frame {}", frame);
                return Ok(());
            }
        }

        let now = Instant::now();
        let _dt = now.duration_since(last).as_secs_f32().min(0.05);
        last = now;

        backend.set_draw_color(Color::RGB(12, 14, 24));
        backend.clear();

        // Marco de cada asset cargado desde visha/
        backend.set_draw_color(Color::RGB(35, 40, 62));
        let _ = backend.fill_rect(sdl2::rect::Rect::new(40, 70, 250, 210));
        let _ = backend.fill_rect(sdl2::rect::Rect::new(325, 70, 250, 210));
        let _ = backend.fill_rect(sdl2::rect::Rect::new(610, 70, 250, 210));

        draw_sprite(&sprites[0], 48.0, 78.0, 234.0, 194.0);
        draw_sprite(&sprites[1], 333.0, 92.0, 234.0, 166.0);
        draw_sprite(&sprites[2], 618.0, 78.0, 234.0, 194.0);

        backend.set_draw_color(Color::RGB(235, 238, 245));
        backend.draw_text_old("Vertical Cannon Turret", 48, 290, 18, 235, 238, 245);
        backend.draw_text_old("Crate Projectile Sprite", 333, 290, 18, 235, 238, 245);
        backend.draw_text_old("Picsart ... 500.png", 618, 290, 18, 235, 238, 245);

        backend.set_draw_color(Color::RGB(120, 200, 255));
        backend.draw_text_old(
            "Ry-Dit SDL2+RLGL | 3 PNG cargados con Assets::load_texture_from_path",
            40,
            330,
            16,
            120,
            200,
            255,
        );

        if frame == 3 {
            painted = count_non_black_pixels();
        }

        backend.present();
        std::thread::sleep(Duration::from_millis(16));
    }

    let ids_ok = sprites.iter().all(|s| s.tex.as_ref().id != 0);
    println!("[ASSETS] píxeles dibujados: {}", painted);

    if sprites.len() == 3 && ids_ok && painted > 5_000 {
        println!("SELF-CHECK: OK");
        Ok(())
    } else {
        Err(format!(
            "SELF-CHECK: FALLÓ (sprites={}, ids_ok={}, painted={})",
            sprites.len(),
            ids_ok,
            painted
        ))
    }
}
