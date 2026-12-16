//! check_3d_sdl2.rs — Prueba de 3D (rlgl) sobre el backend SDL2.
//!
//! Demuestra que las primitivas 3D de raylib (`DrawCube`, `DrawGrid`,
//! `DrawSphere`) funcionan sobre el contexto OpenGL creado por SDL2, sin
//! `InitWindow`, renderizando a un `RenderTexture2D` y componiéndolo en el
//! framebuffer principal.
//!
//! Uso:
//!   SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release \
//!       --example check_3d_sdl2
//!
//! Sale con código 0 e imprime `SELF-CHECK: OK` si detecta píxeles del cubo.

use ry_gfx::backend_sdl2::Sdl2Backend;
use ry_gfx::viewports::ViewportManager;
use sdl2::rect::Rect;

fn main() -> Result<(), String> {
    let mut backend = Sdl2Backend::new("Ry-Dit | 3D sobre SDL2 + RLGL", 640, 480)?;
    let mut viewports = ViewportManager::new();
    viewports.add_viewport("demo3d", 480, 320);

    let viewport_rect = Rect::new(80, 60, 480, 320);
    let target = viewports
        .viewports
        .get("demo3d")
        .expect("viewport demo3d")
        .target;

    backend.begin_draw();
    backend.draw_viewport_3d(&target, viewport_rect, 0.0, 0.0, 1.0, true);

    // Leer el framebuffer principal (back buffer) antes del swap.
    let (w, h) = (backend.width, backend.height);
    let (colored, bluish) = unsafe {
        raylib::ffi::rlDrawRenderBatchActive();
        let ptr = raylib::ffi::rlReadScreenPixels(w, h) as *mut u8;
        let mut colored = 0u32;
        let mut bluish = 0u32;
        if !ptr.is_null() {
            let total = (w * h) as usize;
            for i in 0..total {
                let r = *ptr.add(i * 4);
                let g = *ptr.add(i * 4 + 1);
                let b = *ptr.add(i * 4 + 2);
                if r > 20 || g > 20 || b > 20 {
                    colored += 1;
                }
                // El cubo es azul (r≈90, g≈160, b≈255)
                if b > 120 && b > r.saturating_add(30) {
                    bluish += 1;
                }
            }
            raylib::ffi::MemFree(ptr as *mut _);
        }
        (colored, bluish)
    };

    backend.present();

    println!("[3D/SDL2] píxeles con contenido: {}", colored);
    println!("[3D/SDL2] píxeles del cubo azul: {}", bluish);

    if colored > 1000 && bluish > 100 {
        println!("SELF-CHECK: OK");
        Ok(())
    } else {
        Err(format!(
            "SELF-CHECK: FALLÓ (colored={}, bluish={})",
            colored, bluish
        ))
    }
}
