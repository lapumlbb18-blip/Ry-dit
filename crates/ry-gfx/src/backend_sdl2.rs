// crates/rydit-gfx/src/backend_sdl2.rs
// SDL2 Backend para RyDit - Ventana + OpenGL Context + Input
// ✅ v0.10.6: Backend completo para Android/Termux-X11

#![allow(clippy::too_many_arguments)]

use sdl2::event::Event;
use sdl2::image::InitFlag;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{Canvas, TextureCreator};
use sdl2::surface::Surface;
use sdl2::video::GLProfile;

use crate::input_sdl2::InputState;
use crate::sdl2_ffi::FontFFI;
use crate::ColorRydit;

// Importar migui para el backend
#[cfg(feature = "migui")]
use migui::{Color as MiguiColor, MiguiBackend, Rect as MiguiRect};

// ... (en la implementación de Sdl2Backend)

#[cfg(feature = "migui")]
impl MiguiBackend for Sdl2Backend {
    fn clear(&mut self, color: MiguiColor) {
        self.set_draw_color(sdl2::pixels::Color::RGBA(color.r, color.g, color.b, color.a));
        self.clear();
    }

    fn draw_rect(&mut self, rect: MiguiRect, color: MiguiColor) {
        self.set_draw_color(sdl2::pixels::Color::RGBA(color.r, color.g, color.b, color.a));
        let sdl_rect = Rect::new(rect.x as i32, rect.y as i32, rect.w as u32, rect.h as u32);
        self.fill_rect(sdl_rect);
    }

    fn draw_text(&mut self, text: &str, x: f32, y: f32, size: f32, color: MiguiColor) {
        self.draw_text_old(text, x as i32, y as i32, size as u16, color.r, color.g, color.b);
    }

    fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: MiguiColor, _thickness: f32) {
        self.set_draw_color(sdl2::pixels::Color::RGBA(color.r, color.g, color.b, color.a));
        // SDL2 nativo no tiene line_thickness directo en canvas básico, dibujamos línea simple
        self.draw_line(
            (x1 as i32, y1 as i32),
            (x2 as i32, y2 as i32)
        );
    }
}

/// Backend SDL2 completo para RyDit
pub struct Sdl2Backend {
    /// Contexto SDL2
    pub context: sdl2::Sdl,
    /// Subsistema de video
    pub video_subsystem: sdl2::VideoSubsystem,
    /// Event pump para input
    pub event_pump: sdl2::EventPump,
    /// Renderer basado en rlgl
    pub renderer: crate::renderer_impl::Sdl2Renderer,
    /// Color actual para el shim
    pub last_color: Option<sdl2::pixels::Color>,
    /// Ventana SDL2
    pub window: sdl2::video::Window,
    /// Estado del input
    pub input: InputState,
    /// Dimensiones de la ventana
    pub width: i32,
    pub height: i32,
    /// Título de la ventana
    pub title: String,
    /// Contexto OpenGL (para GPU Instancing)
    pub gl_context: Option<sdl2::video::GLContext>,
    /* COMENTADO: Requiere Canvas
    pub texture_creator: TextureCreator<sdl2::video::WindowContext>,
    */
    /// Fuente SDL2_ttf cargada por tamaño en px (opcional)
    pub fonts: std::collections::HashMap<i32, FontFFI>,
    /// Ruta de la fuente del sistema (para cargar tamaños bajo demanda)
    pub font_path: Option<String>,
    /// Cache de texturas de texto (texto, tamaño, color) -> textura GL
    pub text_cache: std::collections::HashMap<(String, u16, u8, u8, u8), raylib::ffi::Texture2D>,
    /// Bandera de cierre real (Quit o ESC)
    pub should_close: bool,
    /// Instante de creación (para animar escenas 3D del viewport)
    pub start_time: std::time::Instant,
}

impl Sdl2Backend {
    /// Crear nuevo backend SDL2
    pub fn new(title: &str, width: i32, height: i32) -> Result<Self, String> {
        // Inicializar SDL2
        let context = sdl2::init().map_err(|e| e.to_string())?;
        let video_subsystem = context.video().map_err(|e| e.to_string())?;

        // Configurar OpenGL 3.3 con perfil Compatibility (ideal para Raylib / rlgl en Zink)
        let gl_attr = video_subsystem.gl_attr();
        gl_attr.set_context_profile(GLProfile::Compatibility);
        gl_attr.set_context_version(3, 3);
        gl_attr.set_double_buffer(true);
        gl_attr.set_depth_size(24);
        gl_attr.set_stencil_size(8);
        gl_attr.set_multisample_samples(0); // Sin MSAA en default framebuffer para evitar fallos de resolve en Zink/Adreno

        // Crear ventana OpenGL
        let window = video_subsystem
            .window(title, width as u32, height as u32)
            .position_centered()
            .opengl()
            .resizable()
            .build()
            .map_err(|e| e.to_string())?;

        // Crear contexto OpenGL
        let gl_context = window.gl_create_context().map_err(|e| e.to_string())?;

        window
            .gl_make_current(&gl_context)
            .map_err(|e| e.to_string())?;

        // Activar VSync
        let _ = video_subsystem.gl_set_swap_interval(sdl2::video::SwapInterval::VSync);

        println!("[SDL2-BACKEND]: Cargando extensiones OpenGL...");
        // Cargar extensiones OpenGL (usamos video_subsystem)
        gl::load_with(|name| video_subsystem.gl_get_proc_address(name) as *const _);

        println!("[SDL2-BACKEND]: Consultando información del driver...");
        // --- ANÁLISIS DE DRIVER ---
        unsafe {
            let vendor_ptr = gl::GetString(gl::VENDOR) as *const std::os::raw::c_char;
            if !vendor_ptr.is_null() {
                let vendor = std::ffi::CStr::from_ptr(vendor_ptr).to_string_lossy();
                println!("[OPENGL-INFO]: Vendor: {}", vendor);
            }
            
            let renderer_ptr = gl::GetString(gl::RENDERER) as *const std::os::raw::c_char;
            if !renderer_ptr.is_null() {
                let renderer = std::ffi::CStr::from_ptr(renderer_ptr).to_string_lossy();
                println!("[OPENGL-INFO]: Renderer: {}", renderer);
            }

            let version_ptr = gl::GetString(gl::VERSION) as *const std::os::raw::c_char;
            if !version_ptr.is_null() {
                let version = std::ffi::CStr::from_ptr(version_ptr).to_string_lossy();
                println!("[OPENGL-INFO]: Version: {}", version);
            }
        }
        // -------------------------

        // Inicializar SDL2_image (PNG, JPG) - GIF no disponible en esta versión
        let _image_context =
            sdl2::image::init(InitFlag::PNG | InitFlag::JPG).map_err(|e| e.to_string())?;

        // Crear canvas para render 2D (ELIMINADO para permitir rlgl)
        // let canvas = window
        //    .into_canvas()
        //    .present_vsync() // VSync activado
        //    .build()
        //    .map_err(|e| e.to_string())?;

        // Obtener event pump
        let event_pump = context.event_pump().map_err(|e| e.to_string())?;

        /* COMENTADO: Requiere Canvas
        let texture_creator = window.texture_creator();
        */

        // Inicializar SDL2_ttf y autodetectar una fuente del sistema.
        // Sin fuente, el HUD del editor cae en rectángulos placeholder.
        let mut fonts: std::collections::HashMap<i32, FontFFI> =
            std::collections::HashMap::new();
        let mut font_path: Option<String> = None;

        match FontFFI::init() {
            Ok(_) => {
                println!("[SDL2-BACKEND]: SDL2_ttf inicializado");

                const FONT_CANDIDATES: &[&str] = &[
                    // Termux/Infinix primero: TTF reales en $PREFIX.
                    "/data/data/com.termux/files/usr/share/fonts/TTF/DejaVuSans.ttf",
                    "/data/data/com.termux/files/usr/share/fonts/TTF/DejaVuSansMono.ttf",
                    // Android (Redmi Note 8).
                    "/system/fonts/Roboto-Regular.ttf",
                    "/system/fonts/DroidSans.ttf",
                    "/system/fonts/NotoSans-Regular.ttf",
                    // Desktop Linux / Windows / macOS.
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                    "/usr/share/fonts/TTF/DejaVuSans.ttf",
                    "C:/Windows/Fonts/arial.ttf",
                    "/Library/Fonts/Arial.ttf",
                ];

                for path in FONT_CANDIDATES {
                    if !std::path::Path::new(path).exists() {
                        continue;
                    }
                    match FontFFI::load(path, 16) {
                        Ok(f) => {
                            fonts.insert(16, f);
                            font_path = Some((*path).to_string());
                            println!("[SDL2-BACKEND]: Fuente cargada: {}", path);
                            break;
                        }
                        Err(e) => println!("[SDL2-BACKEND]: Fuente no cargada {}: {}", path, e),
                    }
                }

                if font_path.is_none() {
                    println!("[SDL2-BACKEND]: Sin fuente TTF del sistema (texto en placeholder)");
                }
            }
            Err(e) => {
                println!("[SDL2-BACKEND]: SDL2_ttf no disponible: {}", e);
            }
        }

        println!("[SDL2-BACKEND]: Ventana creada {}x{}", width, height);
        println!("[SDL2-BACKEND]: OpenGL contexto 3.3 Compatibility");
        println!("[SDL2-BACKEND]: VSync activado");
        println!("[SDL2-BACKEND]: SDL2_image inicializado (PNG, JPG)");

        let backend = Self {
            context,
            video_subsystem,
            event_pump,
            renderer: crate::renderer_impl::Sdl2Renderer,
            last_color: None,
            window,
            input: InputState::new(),
            width,
            height,
            title: title.to_string(),
            gl_context: Some(gl_context),
            // texture_creator,
            fonts,
            font_path,
            text_cache: std::collections::HashMap::new(),
            should_close: false,
            start_time: std::time::Instant::now(),
        };

        // INICIALIZACIÓN CRÍTICA OPENGL + RLGL
        unsafe {
            gl::Viewport(0, 0, width as i32, height as i32);
            raylib::ffi::rlLoadExtensions(sdl2::sys::SDL_GL_GetProcAddress as *mut _);
            raylib::ffi::rlglInit(width as i32, height as i32);
            raylib::ffi::rlViewport(0, 0, width as i32, height as i32);
            raylib::ffi::rlMatrixMode(raylib::ffi::RL_PROJECTION as i32);
            raylib::ffi::rlLoadIdentity();
            raylib::ffi::rlOrtho(0.0, width as f64, height as f64, 0.0, -1.0, 1.0);
            raylib::ffi::rlMatrixMode(raylib::ffi::RL_MODELVIEW as i32);
            raylib::ffi::rlLoadIdentity();
            raylib::ffi::rlClearColor(0, 0, 0, 255);
        }

        Ok(backend)
    }

    /// Procesar eventos SDL2 (debe llamarse en cada frame).
    ///
    /// Devuelve `true` cuando la ventana debe cerrarse (Quit o ESC).
    /// Todos los eventos (teclado, mouse, rueda) pasan por `InputState`.
    pub fn procesar_eventos(&mut self) -> bool {
        // Limpiar eventos del frame anterior
        self.input.limpiar_frame();

        let mut close_requested = false;

        // Procesar eventos
        for event in self.event_pump.poll_iter() {
            match &event {
                Event::Quit { .. } => {
                    close_requested = true;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    repeat: false,
                    ..
                } => {
                    // ESC cierra la ventana (comportamiento de todos los demos)
                    close_requested = true;
                }
                Event::Window {
                    win_event: sdl2::event::WindowEvent::Resized(w, h),
                    ..
                } => {
                    self.width = *w;
                    self.height = *h;
                    // Actualizar viewport y framebuffer interno de rlgl
                    unsafe {
                        raylib::ffi::rlViewport(0, 0, *w, *h);
                        raylib::ffi::rlSetFramebufferWidth(*w as i32);
                        raylib::ffi::rlSetFramebufferHeight(*h as i32);
                    }
                }
                _ => {}
            }

            // Estado de input unificado (teclas, mouse y rueda)
            self.input.procesar_evento(&event);
        }

        if close_requested {
            self.should_close = true;
        }

        self.should_close
    }

    /// Iniciar frame de renderizado
    pub fn begin_draw(&mut self) {
        // Limpiar pantalla (negro por defecto)
        self.set_draw_color(Color::RGB(0, 0, 0));
        self.clear();
    }

    /// Limpiar fondo con color
    pub fn clear_background(&mut self, color: ColorRydit) {
        let (r, g, b) = color.to_rgb();
        self.set_draw_color(Color::RGB(r, g, b));
        self.clear();
    }

    /// Finalizar frame de renderizado
    pub fn end_draw(&mut self) {
        self.present();
    }

    /// Verificar si la ventana debe cerrarse
    pub fn should_close(&self) -> bool {
        self.should_close
    }

    /// Obtener estado de una tecla (por nombre RyDit)
    pub fn is_key_pressed(&self, nombre: &str) -> bool {
        self.input.is_key_pressed(nombre)
    }

    /// Obtener estado de una tecla (este frame)
    pub fn is_key_just_pressed(&self, nombre: &str) -> bool {
        self.input.is_key_just_pressed(nombre)
    }

    /// Dibujar rectángulo (ahora redirige al shim)
    pub fn draw_rect_old(&mut self, x: i32, y: i32, w: i32, h: i32, r: u8, g: u8, b: u8) {
        self.set_draw_color(Color::RGB(r, g, b));
        let rect = sdl2::rect::Rect::new(x, y, w as u32, h as u32);
        self.fill_rect(rect);
    }

    /// Dibujar rectángulo con ColorRydit
    pub fn draw_rect_color(&mut self, x: i32, y: i32, w: i32, h: i32, color: ColorRydit) {
        let (r, g, b) = color.to_rgb();
        self.draw_rect_old(x, y, w, h, r, g, b);
    }

    /// Dibujar círculo (rlgl/rshapes sobre el contexto SDL2)
    pub fn draw_circle(&mut self, cx: i32, cy: i32, radius: i32, r: u8, g: u8, b: u8) {
        unsafe {
            raylib::ffi::DrawCircle(
                cx,
                cy,
                radius as f32,
                raylib::ffi::Color { r, g, b, a: 255 },
            );
        }
    }

    /// Cargar fuente SDL2_ttf
    pub fn load_font(&mut self, path: &str, size: i32) -> Result<(), String> {
        let font = FontFFI::load(path, size)?;
        self.fonts.insert(size, font);
        self.font_path = Some(path.to_string());
        println!("[SDL2-BACKEND]: Fuente cargada: {} ({}px)", path, size);
        Ok(())
    }

    /// Obtener (o cargar bajo demanda) la fuente para un tamaño dado
    fn font_for_size(&mut self, size: i32) -> Option<&FontFFI> {
        let size = size.max(6);
        if !self.fonts.contains_key(&size) {
            let path = self.font_path.clone()?;
            match FontFFI::load(&path, size) {
                Ok(f) => {
                    self.fonts.insert(size, f);
                }
                Err(e) => {
                    eprintln!("[SDL2-BACKEND]: No se pudo cargar fuente {}px: {}", size, e);
                    return None;
                }
            }
        }
        self.fonts.get(&size)
    }

    /// Crear/cachear la textura GL de un texto TTF.
    ///
    /// SDL2_ttf rasteriza a una superficie RGBA; la subimos a GPU con
    /// `LoadTextureFromImage` (rlgl) y se dibuja con el pipeline 2D actual.
    fn text_texture(
        &mut self,
        text: &str,
        size: u16,
        r: u8,
        g: u8,
        b: u8,
    ) -> Option<raylib::ffi::Texture2D> {
        let key = (text.to_string(), size, r, g, b);
        if let Some(tex) = self.text_cache.get(&key) {
            return Some(*tex);
        }

        let font = self.font_for_size(size as i32)?;
        let surface_ptr = match font.render_text_blended(text, r, g, b) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("[SDL2-BACKEND]: Error renderizando texto: {}", e);
                return None;
            }
        };

        let texture = unsafe {
            // La superficie original de TTF se libera al dropear este wrapper
            let surface = Surface::from_ll(surface_ptr as *mut sdl2::sys::SDL_Surface);

            // Normalizar a RGBA8888 (raylib espera R8G8B8A8 en memoria)
            let converted = sdl2::sys::SDL_ConvertSurfaceFormat(
                surface.raw(),
                sdl2::pixels::PixelFormatEnum::ABGR8888 as u32,
                0,
            );
            if converted.is_null() {
                return None;
            }
            let converted = Surface::from_ll(converted);
            let raw = converted.raw();
            let (w, h, pitch) = ((*raw).w, (*raw).h, (*raw).pitch);
            let row_bytes = (w * 4) as usize;

            let mut image = raylib::ffi::Image {
                data: std::ptr::null_mut(),
                width: w,
                height: h,
                mipmaps: 1,
                format: raylib::ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
            };

            if pitch as usize == row_bytes {
                image.data = (*raw).pixels;
                raylib::ffi::LoadTextureFromImage(image)
            } else {
                // Repack de filas si SDL añade padding
                let mut packed = vec![0u8; row_bytes * h as usize];
                for row in 0..h as usize {
                    let src = ((*raw).pixels as *const u8).add(row * pitch as usize);
                    let dst = packed.as_mut_ptr().add(row * row_bytes);
                    std::ptr::copy_nonoverlapping(src, dst, row_bytes);
                }
                image.data = packed.as_mut_ptr() as *mut _;
                raylib::ffi::LoadTextureFromImage(image)
            }
        };

        if texture.id == 0 {
            return None;
        }

        // Límite de cache: al llegar al tope, libera texturas antiguas
        if self.text_cache.len() >= 512 {
            for (_, old) in self.text_cache.drain() {
                unsafe { raylib::ffi::UnloadTexture(old) };
            }
        }

        self.text_cache.insert(key, texture);
        Some(texture)
    }

    /// Dibujar texto con SDL2_ttf + rlgl (sin Canvas)
    pub fn draw_text_old(&mut self, text: &str, x: i32, y: i32, size: u16, r: u8, g: u8, b: u8) {
        if text.is_empty() {
            return;
        }

        if let Some(texture) = self.text_texture(text, size, r, g, b) {
            unsafe {
                raylib::ffi::DrawTexture(
                    texture,
                    x,
                    y,
                    raylib::ffi::Color {
                        r: 255,
                        g: 255,
                        b: 255,
                        a: 255,
                    },
                );
            }
            return;
        }

        // Fallback: bloque sólido del ancho aproximado del texto
        let width = text.chars().count() as i32 * (size as i32 / 2).max(4);
        self.draw_rect_old(x, y, width, (size as i32).max(8), r, g, b);
    }

    /// Renderiza una escena 3D dentro de un `RenderTexture2D` y la compone sobre
    /// el framebuffer principal.
    ///
    /// Esto demuestra que el pipeline 3D de raylib (rlgl) funciona sobre el
    /// contexto OpenGL creado por SDL2, **sin** `InitWindow`:
    /// - `BeginTextureMode` actualiza `CORE.Window.currentFbo`, que es lo que
    ///   `BeginMode3D` usa para calcular el aspect ratio.
    /// - `EndTextureMode` intenta restaurar el viewport usando
    ///   `CORE.Window.render` (0 sin `InitWindow`), así que restauramos a mano
    ///   el estado 2D (viewport + matrices) antes de componer la textura.
    pub fn draw_viewport_3d(
        &mut self,
        target: &raylib::ffi::RenderTexture2D,
        rect: Rect,
        pan_x: f32,
        pan_y: f32,
        zoom: f32,
        grid_enabled: bool,
    ) {
        let zoom = zoom.clamp(0.1, 8.0);
        let elapsed = self.start_time.elapsed().as_secs_f32();
        let angle = elapsed * 40.0;

        unsafe {
            // ---------- 1. Render 3D -> textura ----------
            raylib::ffi::BeginTextureMode(*target);
            raylib::ffi::ClearBackground(raylib::ffi::Color { r: 24, g: 26, b: 32, a: 255 });

            // Cámara orbital simple controlada por el paneo del viewport
            let orbit = pan_x * 0.01;
            let distance = 6.0 / zoom;
            let camera = raylib::ffi::Camera3D {
                position: raylib::ffi::Vector3 {
                    x: orbit.sin() * distance,
                    y: 3.0 / zoom + pan_y * 0.01,
                    z: orbit.cos() * distance,
                },
                target: raylib::ffi::Vector3 { x: 0.0, y: 0.0, z: 0.0 },
                up: raylib::ffi::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
                fovy: 50.0,
                projection: raylib::ffi::CameraProjection::CAMERA_PERSPECTIVE as i32,
            };

            raylib::ffi::BeginMode3D(camera);

            if grid_enabled {
                raylib::ffi::DrawGrid(20, 1.0);
            }

            // Cubo giratorio (primitiva pura de rlgl: no requiere rcore)
            raylib::ffi::rlPushMatrix();
            raylib::ffi::rlTranslatef(0.0, 0.8, 0.0);
            raylib::ffi::rlRotatef(angle, 0.0, 1.0, 0.0);
            raylib::ffi::DrawCube(
                raylib::ffi::Vector3 { x: 0.0, y: 0.0, z: 0.0 },
                1.2,
                1.2,
                1.2,
                raylib::ffi::Color { r: 90, g: 160, b: 255, a: 255 },
            );
            raylib::ffi::DrawCubeWires(
                raylib::ffi::Vector3 { x: 0.0, y: 0.0, z: 0.0 },
                1.2,
                1.2,
                1.2,
                raylib::ffi::Color { r: 210, g: 225, b: 255, a: 255 },
            );
            raylib::ffi::rlPopMatrix();

            // Esfera de referencia al lado
            raylib::ffi::DrawSphere(
                raylib::ffi::Vector3 { x: 2.0, y: 0.6, z: 0.0 },
                0.6,
                raylib::ffi::Color { r: 255, g: 120, b: 90, a: 255 },
            );

            raylib::ffi::EndMode3D();
            raylib::ffi::EndTextureMode();

            // ---------- 2. Restaurar estado 2D del framebuffer principal ----------
            raylib::ffi::rlViewport(0, 0, self.width, self.height);
            raylib::ffi::rlSetFramebufferWidth(self.width);
            raylib::ffi::rlSetFramebufferHeight(self.height);
            raylib::ffi::rlMatrixMode(raylib::ffi::RL_PROJECTION as i32);
            raylib::ffi::rlLoadIdentity();
            raylib::ffi::rlOrtho(0.0, self.width as f64, self.height as f64, 0.0, 0.0, 1.0);
            raylib::ffi::rlMatrixMode(raylib::ffi::RL_MODELVIEW as i32);
            raylib::ffi::rlLoadIdentity();

            // ---------- 3. Componer la textura (flip vertical) ----------
            let source = raylib::ffi::Rectangle {
                x: 0.0,
                y: 0.0,
                width: target.texture.width as f32,
                height: -(target.texture.height as f32),
            };
            let dest = raylib::ffi::Rectangle {
                x: rect.x as f32,
                y: rect.y as f32,
                width: rect.w as f32,
                height: rect.h as f32,
            };
            let origin = raylib::ffi::Vector2 { x: 0.0, y: 0.0 };
            raylib::ffi::DrawTexturePro(
                target.texture,
                source,
                dest,
                origin,
                0.0,
                raylib::ffi::Color { r: 255, g: 255, b: 255, a: 255 },
            );
        }
    }

    /// Renderizar comandos de migui usando el backend de SDL2
    #[cfg(feature = "migui")]
    pub fn render_migui_commands(
        &mut self, 
        commands: &[migui::DrawCommand], 
        viewports: &mut crate::viewports::ViewportManager
    ) {
        for cmd in commands {
            match cmd {
                migui::DrawCommand::Clear { color } => {
                    self.set_draw_color(Color::RGBA(color.r, color.g, color.b, color.a));
                    self.clear();
                }
                migui::DrawCommand::DrawRect { rect, color } => {
                    self.set_draw_color(Color::RGBA(color.r, color.g, color.b, color.a));
                    let r = Rect::new(rect.x as i32, rect.y as i32, rect.w as u32, rect.h as u32);
                    let _ = self.fill_rect(r);
                }
                migui::DrawCommand::DrawText { text, x, y, size, color } => {
                    self.draw_text_old(text, *x as i32, *y as i32, *size as u16, color.r, color.g, color.b);
                }
                migui::DrawCommand::DrawLine { x1, y1, x2, y2, color, thickness: _ } => {
                    self.set_draw_color(sdl2::pixels::Color::RGBA(color.r, color.g, color.b, color.a));
                    self.draw_line(
                        (*x1 as i32, *y1 as i32),
                        (*x2 as i32, *y2 as i32)
                    );
                }
                migui::DrawCommand::DrawViewport3D { id, rect } => {
                    if let Some(vp) = viewports.viewports.get_mut(id) {
                        // Render 3D real (primitivas rlgl) + composición de la textura
                        let (pan_x, pan_y, zoom, grid) =
                            (vp.pan_x, vp.pan_y, vp.zoom, vp.grid_enabled);
                        let target = vp.target;
                        let srect = Rect::new(
                            rect.x as i32,
                            rect.y as i32,
                            rect.w as u32,
                            rect.h as u32,
                        );
                        self.draw_viewport_3d(&target, srect, pan_x, pan_y, zoom, grid);

                        // Borde del viewport
                        self.set_draw_color(sdl2::pixels::Color::RGB(100, 100, 255));
                        self.draw_rect(srect);
                    }
                }
            }
        }
    }

    /// Sincroniza eventos de SDL2 directamente con el InputManager de events-ry
    pub fn actualizar_input_unificado(&mut self, manager: &mut events_ry::InputManager) {
        manager.begin_frame(); // Marcar inicio de frame para just_pressed tracking
        for event in self.event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => {
                    manager.inject_event(events_ry::InputEvent::WindowCloseRequested);
                }
                Event::KeyDown { keycode: Some(k), .. } => {
                    // Mapeo simple de Keycode -> Key (mejorar con tabla completa)
                    if let Some(ry_key) = map_sdl_keycode_to_ry(k) {
                        manager.inject_event(events_ry::InputEvent::KeyPressed { key: ry_key });
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    if let Some(ry_key) = map_sdl_keycode_to_ry(k) {
                        manager.inject_event(events_ry::InputEvent::KeyReleased { key: ry_key });
                    }
                }
                Event::MouseButtonDown { mouse_btn, x, y, .. } => {
                    let btn = match mouse_btn {
                        sdl2::mouse::MouseButton::Left => events_ry::MouseButton::Left,
                        sdl2::mouse::MouseButton::Right => events_ry::MouseButton::Right,
                        _ => events_ry::MouseButton::Middle,
                    };
                    manager.inject_event(events_ry::InputEvent::MousePressed { x, y, button: btn });
                }
                Event::MouseButtonUp { mouse_btn, x, y, .. } => {
                    let btn = match mouse_btn {
                        sdl2::mouse::MouseButton::Left => events_ry::MouseButton::Left,
                        sdl2::mouse::MouseButton::Right => events_ry::MouseButton::Right,
                        _ => events_ry::MouseButton::Middle,
                    };
                    manager.inject_event(events_ry::InputEvent::MouseReleased { x, y, button: btn });
                }
                Event::MouseMotion { x, y, .. } => {
                    manager.inject_event(events_ry::InputEvent::MouseMoved { x, y });
                }
                _ => {}
            }
        }
    }
}

/// Helper interno para mapear Keycodes de SDL2 a los unificados de RyDit
fn map_sdl_keycode_to_ry(k: sdl2::keyboard::Keycode) -> Option<events_ry::Key> {
    use sdl2::keyboard::Keycode as S;
    use events_ry::Key as R;
    match k {
        S::A => Some(R::A), S::B => Some(R::B), S::C => Some(R::C), S::D => Some(R::D),
        S::E => Some(R::E), S::F => Some(R::F), S::G => Some(R::G), S::H => Some(R::H),
        S::I => Some(R::I), S::J => Some(R::J), S::K => Some(R::K), S::L => Some(R::L),
        S::M => Some(R::M), S::N => Some(R::N), S::O => Some(R::O), S::P => Some(R::P),
        S::Q => Some(R::Q), S::R => Some(R::R), S::S => Some(R::S), S::T => Some(R::T),
        S::U => Some(R::U), S::V => Some(R::V), S::W => Some(R::W), S::X => Some(R::X),
        S::Y => Some(R::Y), S::Z => Some(R::Z),
        S::Escape => Some(R::Escape),
        S::Space => Some(R::Space),
        S::Return => Some(R::Enter),
        S::Return2 => Some(R::Enter),
        S::Up => Some(R::Up),
        S::Down => Some(R::Down),
        S::Left => Some(R::Left),
        S::Right => Some(R::Right),
        S::Tab => Some(R::Tab),
        S::Backspace => Some(R::Backspace),
        S::Delete => Some(R::Delete),
        S::Insert => Some(R::Insert),
        S::Home => Some(R::Home),
        S::End => Some(R::End),
        S::PageUp => Some(R::PageUp),
        S::PageDown => Some(R::PageDown),
        S::LShift => Some(R::LeftShift),
        S::RShift => Some(R::RightShift),
        S::LCtrl => Some(R::LeftCtrl),
        S::RCtrl => Some(R::RightCtrl),
        S::LAlt => Some(R::LeftAlt),
        S::RAlt => Some(R::RightAlt),
        S::Num1 => Some(R::Num1), S::Num2 => Some(R::Num2),
        S::Num3 => Some(R::Num3), S::Num4 => Some(R::Num4),
        S::Num5 => Some(R::Num5), S::Num6 => Some(R::Num6),
        S::Num7 => Some(R::Num7), S::Num8 => Some(R::Num8),
        S::Num9 => Some(R::Num9), S::Num0 => Some(R::Num0),
        _ => None,
    }
}

// ============================================================================
// ASSET PROVIDER (SDL2)
// ============================================================================

use ry_loader::AssetProvider;

/// Adaptador para usar SDL2 como proveedor de assets
pub struct Sdl2AssetProvider;

impl AssetProvider for Sdl2AssetProvider {
    fn load_texture(&self, path: &str) -> Result<Vec<u8>, String> {
        // Carga de bytes crudos desde el sistema de archivos
        std::fs::read(path).map_err(|e| format!("Error leyendo textura {}: {}", path, e))
    }

    fn load_audio(&self, path: &str) -> Result<Vec<u8>, String> {
        // Carga de bytes crudos para audio (wav, ogg, mp3)
        std::fs::read(path).map_err(|e| format!("Error leyendo audio {}: {}", path, e))
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_state() {
        let input = InputState::new();
        assert!(!input.alguna_tecla_presionada());
    }
}
