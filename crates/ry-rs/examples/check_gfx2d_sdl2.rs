//! check_gfx2d_sdl2.rs — Prueba del camino 2D del modo `--gfx` sobre SDL2.
//!
//! Usa las mismas primitivas que `DrawHandle` enruta al backend SDL2
//! (`draw_circle`, `draw_rect_color`, `draw_text_old`, `DrawLine` de rlgl)
//! y verifica leyendo el framebuffer que los píxeles se escribieron.
//!
//! Uso:
//!   SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release \
//!       --example check_gfx2d_sdl2

use ry_gfx::backend_sdl2::Sdl2Backend;
use ry_gfx::ColorRydit;

fn main() -> Result<(), String> {
    let mut backend = Sdl2Backend::new("Ry-Dit | 2D gfx sobre SDL2", 640, 480)?;
    backend.begin_draw();

    // Rectángulo rojo
    backend.draw_rect_color(100, 100, 200, 100, ColorRydit::Rojo);
    // Círculo azul
    backend.draw_circle(420, 240, 70, 40, 90, 255);
    // Línea verde (misma ruta rlgl que usa DrawHandle)
    unsafe {
        raylib::ffi::DrawLine(
            0,
            470,
            639,
            470,
            raylib::ffi::Color {
                r: 0,
                g: 255,
                b: 0,
                a: 255,
            },
        );
    }
    // Texto vía SDL2_ttf -> textura -> renderer
    backend.draw_text_old("gfx 2D OK", 20, 20, 24, 255, 255, 255);

    let (w, h) = (backend.width, backend.height);
    let (red, blue, green) = unsafe {
        raylib::ffi::rlDrawRenderBatchActive();
        let ptr = raylib::ffi::rlReadScreenPixels(w, h) as *mut u8;
        let (mut red, mut blue, mut green) = (0u32, 0u32, 0u32);
        if !ptr.is_null() {
            for i in 0..(w * h) as usize {
                let r = *ptr.add(i * 4);
                let g = *ptr.add(i * 4 + 1);
                let b = *ptr.add(i * 4 + 2);
                if r > 180 && g < 90 && b < 90 {
                    red += 1;
                } else if b > 180 && r < 90 {
                    blue += 1;
                } else if g > 180 && r < 90 && b < 90 {
                    green += 1;
                }
            }
            raylib::ffi::MemFree(ptr as *mut _);
        }
        (red, blue, green)
    };

    backend.end_draw();

    println!("[GFX2D/SDL2] rojo={} azul={} verde={}", red, blue, green);

    if red > 2000 && blue > 2000 && green > 100 {
        println!("SELF-CHECK: OK");
        Ok(())
    } else {
        Err("SELF-CHECK: FALLÓ (no se pintaron las primitivas 2D)".to_string())
    }
}
