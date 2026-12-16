//! check_assets_sdl2.rs — Carga de assets (PNG) sobre el backend SDL2.
//!
//! Verifica que `Assets::load_texture_from_path` (raylib/stb_image) puede
//! cargar una textura usando el contexto OpenGL de SDL2 y dibujarla.
//!
//! Uso:
//!   SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release \
//!       --example check_assets_sdl2

use ry_gfx::backend_sdl2::Sdl2Backend;
use ry_gfx::Assets;

fn main() -> Result<(), String> {
    let path = std::env::var("RYDIT_TEST_PNG")
        .unwrap_or_else(|_| "assets/test_sprite.png".to_string());

    let mut backend = Sdl2Backend::new("Ry-Dit | Assets sobre SDL2", 640, 480)?;

    // Cargar la textura ya con el contexto GL de SDL2 activo
    let texture = Assets::load_texture_from_path(&path)
        .map_err(|e| format!("No se pudo cargar '{}': {}", path, e))?;

    let raw = *texture.as_ref();
    println!(
        "[ASSETS/SDL2] '{}' cargada: id={} {}x{}",
        path, raw.id, raw.width, raw.height
    );

    backend.begin_draw();
    unsafe {
        let source = raylib::ffi::Rectangle {
            x: 0.0,
            y: 0.0,
            width: raw.width as f32,
            height: raw.height as f32,
        };
        let dest = raylib::ffi::Rectangle {
            x: 160.0,
            y: 80.0,
            width: 320.0,
            height: 320.0,
        };
        let origin = raylib::ffi::Vector2 { x: 0.0, y: 0.0 };
        raylib::ffi::DrawTexturePro(
            raw,
            source,
            dest,
            origin,
            0.0,
            raylib::ffi::Color { r: 255, g: 255, b: 255, a: 255 },
        );
    }

    let (w, h) = (backend.width, backend.height);
    let (red, green, blue, white) = unsafe {
        raylib::ffi::rlDrawRenderBatchActive();
        let ptr = raylib::ffi::rlReadScreenPixels(w, h) as *mut u8;
        let (mut red, mut green, mut blue, mut white) = (0u32, 0u32, 0u32, 0u32);
        if !ptr.is_null() {
            for i in 0..(w * h) as usize {
                let r = *ptr.add(i * 4);
                let g = *ptr.add(i * 4 + 1);
                let b = *ptr.add(i * 4 + 2);
                if r > 180 && g < 80 && b < 80 {
                    red += 1;
                } else if g > 180 && r < 80 && b < 80 {
                    green += 1;
                } else if b > 180 && r < 80 && g < 80 {
                    blue += 1;
                } else if r > 200 && g > 200 && b > 200 {
                    white += 1;
                }
            }
            raylib::ffi::MemFree(ptr as *mut _);
        }
        (red, green, blue, white)
    };

    backend.present();

    println!(
        "[ASSETS/SDL2] rojo={} verde={} azul={} blanco={}",
        red, green, blue, white
    );

    if raw.id != 0 && raw.width == 64 && raw.height == 64 && red > 1000 && green > 1000 && blue > 1000
    {
        println!("SELF-CHECK: OK");
        Ok(())
    } else {
        Err("SELF-CHECK: FALLÓ (textura no cargada o no dibujada)".to_string())
    }
}
