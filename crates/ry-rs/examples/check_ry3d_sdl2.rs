//! check_ry3d_sdl2.rs — ¿Funciona `ry3d-gfx` sobre el backend SDL2?
//!
//! `ry3d-gfx` llama directamente a la FFI de raylib (`BeginMode3D`, `DrawCube`,
//! ...). `BeginMode3D` calcula el aspect ratio con `CORE.Window.currentFbo`,
//! global que **solo** se rellena dentro de `BeginTextureMode`.
//!
//! Este ejemplo demuestra que, si se dibuja dentro de un `RenderTexture2D`
//! (como hace el viewport del editor), las primitivas de `ry3d-gfx` SÍ
//! funcionan con SDL2 + RLGL.
//!
//! Uso:
//!   SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release \
//!       --example check_ry3d_sdl2

use ry3d_gfx::{Camera3D, DrawHandle3D, Vector3};
use ry_gfx::backend_sdl2::Sdl2Backend;
use ry_gfx::ColorRydit;

fn main() -> Result<(), String> {
    let _backend = Sdl2Backend::new("Ry-Dit | ry3d-gfx sobre SDL2", 640, 480)?;

    let width = 480;
    let height = 320;

    // 1. Crear el render target (mismo patrón que el viewport del editor)
    let target = unsafe { raylib::ffi::LoadRenderTexture(width, height) };
    if target.id == 0 {
        return Err("No se pudo crear el RenderTexture2D".to_string());
    }

    let camera = Camera3D::perspective(
        Vector3::new(4.0, 4.0, 4.0),
        Vector3::zero(),
        Vector3::new(0.0, 1.0, 0.0),
        45.0,
    );

    // 2. Renderizar con la API de ry3d-gfx dentro del FBO
    unsafe {
        raylib::ffi::BeginTextureMode(target);
        raylib::ffi::ClearBackground(raylib::ffi::Color { r: 0, g: 0, b: 0, a: 255 });
        {
            let mut h3d = DrawHandle3D::new(&camera);
            h3d.draw_grid_3d(10, 1.0);
            h3d.draw_cube_3d((0.0, 0.0, 0.0), (2.0, 2.0, 2.0), ColorRydit::Rojo);
        } // Drop -> EndMode3D()
        raylib::ffi::EndTextureMode();
    }

    // 3. Leer los píxeles del render target y contar el cubo rojo
    let red = unsafe {
        let ptr = raylib::ffi::rlReadTexturePixels(
            target.texture.id,
            width,
            height,
            raylib::ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
        ) as *mut u8;
        let mut red = 0u32;
        if !ptr.is_null() {
            for i in 0..(width * height) as usize {
                let r = *ptr.add(i * 4);
                let g = *ptr.add(i * 4 + 1);
                let b = *ptr.add(i * 4 + 2);
                if r > 150 && r > g.saturating_add(50) && r > b.saturating_add(50) {
                    red += 1;
                }
            }
            raylib::ffi::MemFree(ptr as *mut _);
        }
        red
    };

    unsafe { raylib::ffi::UnloadRenderTexture(target) };

    println!("[RY3D/SDL2] píxeles rojos del cubo: {}", red);

    if red > 200 {
        println!("SELF-CHECK: OK (ry3d-gfx renderiza sobre SDL2 dentro de un FBO)");
        Ok(())
    } else {
        Err(format!("SELF-CHECK: FALLÓ (rojo={})", red))
    }
}
