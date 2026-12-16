//! Ry-Dit Editor — binario `main`
//!
//! Gameloop moderno sobre el backend SDL2 + RLGL (el mismo que usan los demos
//! estables de `ry-rs`): eventos reales, cierre con ESC/Quit, frame pacing,
//! entrada de rueda y viewport 3D compuesto desde un `RenderTexture2D`.

use std::time::{Duration, Instant};

use migui::{Rect, WidgetId};
use ry_editor::EditorState;
use ry_gfx::RyditGfx;

const EDITOR_TITLE: &str = "🛡️ Ry-Dit Editor v0.26.0 (SDL2 + RLGL)";
const TARGET_FPS: u32 = 60;

fn main() {
    // 1. RyditGfx con SDL2 como líder (ventana + contexto GL + rlgl)
    let mut gfx = RyditGfx::new_with_sdl2(EDITOR_TITLE, 1200, 800)
        .expect("Error al inicializar el backend SDL2");

    // 2. Estado del editor y viewport 3D principal
    let mut editor = EditorState::new();
    editor.viewports.add_viewport("viewport_3d_main", 800, 560);
    editor.engine.start();

    // 3. Frame pacing (evita quemar CPU/batería en Termux)
    let frame_budget = Duration::from_secs_f64(1.0 / TARGET_FPS as f64);
    let mut last_time = Instant::now();

    while !gfx.should_close() {
        let frame_start = Instant::now();

        // Delta time acotado para evitar saltos tras pausas del sistema
        let now = Instant::now();
        let dt = now.duration_since(last_time).as_secs_f32().min(0.1);
        last_time = now;

        // --- INPUT (se sincroniza solo en modo SDL2) ---
        // procesar_eventos_sdl2 actualiza `should_close` con Quit/ESC y el tamaño
        // de la ventana si cambia.
        gfx.procesar_eventos_sdl2();

        let mouse_x = gfx.input_sdl2.mouse_x as f32;
        let mouse_y = gfx.input_sdl2.mouse_y as f32;

        // Sincronizar coordenadas con migui
        use migui::Event as MiguiEvent;
        editor.gui.handle_event(MiguiEvent::MouseMove {
            x: mouse_x,
            y: mouse_y,
        });

        if gfx.input_sdl2.mouse_left_pressed {
            editor.gui.handle_event(MiguiEvent::MouseDown {
                button: migui::MouseButton::Left,
                x: mouse_x,
                y: mouse_y,
            });
        }
        if gfx.input_sdl2.mouse_left_released {
            editor.gui.handle_event(MiguiEvent::MouseUp {
                button: migui::MouseButton::Left,
                x: mouse_x,
                y: mouse_y,
            });
        }

        // --- Navegación del viewport (zoom con rueda, paneo con arrastre) ---
        let dx = gfx.input_sdl2.mouse_x - gfx.input_sdl2.prev_mouse_x;
        let dy = gfx.input_sdl2.mouse_y - gfx.input_sdl2.prev_mouse_y;
        let is_interacting = gfx.input_sdl2.mouse_left || gfx.input_sdl2.mouse_right;
        let wheel = gfx.input_sdl2.mouse_wheel;

        editor.viewport_ctrl.handle_input(wheel, is_interacting, dx, dy);

        // Atajos de teclado (paneles del editor)
        if gfx.is_key_pressed_sdl2("1") {
            editor.rybot_gui.show_animation = !editor.rybot_gui.show_animation;
        }
        if gfx.is_key_pressed_sdl2("2") {
            editor.rybot_gui.show_tilemap = !editor.rybot_gui.show_tilemap;
        }
        if gfx.is_key_pressed_sdl2("3") {
            editor.rybot_gui.show_inspector = !editor.rybot_gui.show_inspector;
        }
        if gfx.is_key_pressed_sdl2("4") {
            editor.rybot_gui.show_scene_tree = !editor.rybot_gui.show_scene_tree;
        }

        // --- Layout dependiente del tamaño real de la ventana ---
        let win_w = gfx.width() as f32;
        let win_h = gfx.height() as f32;
        let viewport_rect = Rect::new(
            60.0,
            36.0,
            (win_w - 60.0 - 30.0).max(160.0),
            (win_h - 36.0 - 30.0).max(120.0),
        );

        // Sincronizar el controlador con el viewport real
        if let Some(vp) = editor.viewports.viewports.get_mut("viewport_3d_main") {
            vp.pan_x = editor.viewport_ctrl.pan_x;
            vp.pan_y = editor.viewport_ctrl.pan_y;
            vp.zoom = editor.viewport_ctrl.zoom;
            vp.grid_enabled = editor.viewport_ctrl.show_grid;
        }

        // --- Update del editor ---
        editor.update(&mut gfx, dt);
        editor.draw();

        // --- Construcción de la UI con migui ---
        editor.gui.begin_frame();

        let stats = editor.engine.get_stats(
            editor.viewport_ctrl.pan_x,
            editor.viewport_ctrl.pan_y,
            editor.viewport_ctrl.zoom,
        );
        let scene = editor.engine.scene();
        editor.rybot_gui.draw(&mut editor.gui, &stats, scene);

        // Viewport 3D principal (render 3D real + composición en SDL2)
        editor
            .gui
            .viewport_3d(WidgetId::new("viewport_3d_main"), viewport_rect);

        editor
            .viewport_ctrl
            .draw_controls(&mut editor.gui, viewport_rect);

        editor.gui.end_frame();

        // --- Render del frame (SDL2 o Raylib según backend) ---
        gfx.render_migui_frame(editor.gui.draw_commands(), &mut editor.viewports);

        // --- Frame pacing ---
        let elapsed = frame_start.elapsed();
        if elapsed < frame_budget {
            std::thread::sleep(frame_budget - elapsed);
        } else {
            // Ceder CPU aunque el frame se haya pasado del presupuesto
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    println!("🛡️ Ry-Dit Editor cerrado correctamente.");
}
