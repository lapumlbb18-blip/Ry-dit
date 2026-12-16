# 🛡️ Ry-Dit (Shield Project)
## Proyección: Consolidación del Editor v0.22.0

**Estado actual (14 Mayo 2026)**:
- **Consolidación del Ensamblador Maestro (v0.24.0)**: El motor ahora orquesta módulos con ciclo de vida completo (`on_init`, `on_update`, `on_draw`).
- **Renderizado GPU Activo**: Integración exitosa de RLGL en el Renderer, permitiendo dibujo nativo en contexto SDL2.
- **Editor Orquestador**: El `ry-editor` ya ensambla físicamente los subsistemas de física y partículas.
- **Workspace Estable**: Compilación global verificada y limpia.

**Próximos Pasos**:
1. Implementación de demos gráficos de prueba para el nuevo patrón.
2. Primera versión funcional (Alpha) del editor visual.
3. Migración de assets a Texture2D de Raylib.

---

## Sesión 27 Agosto 2026 — v0.25.0 Estabilidad Total + Input Termux-X11

**Problemas resueltos**:
1. **Parpadeo de pantalla**: `shim.rs::present()` ahora llama `renderer.present()` (flush rlgl batch) antes de `window.gl_swap_window()`. Confirmado estable por el usuario.
2. **WASD no funcionaba**: `InputManager::is_key_down()` consultaba `MockBackend` (siempre `false`). Ahora consulta `input_state` interno via `input_state.is_key_pressed(key.name())`.
3. **Flechas no mapeadas**: `map_sdl_keycode_to_ry()` no incluía Up/Down/Left/Right. Expandido con flechas + teclas comunes (Tab, Shift, etc.).
4. **Teclado Android sin KeyRepeat**: `InputState` con `grace_ms: 150` mantiene teclas "activas" 150ms después de soltar. Resuelve el problema del teclado virtual de Termux-X11.

**Nuevo demo**: `demo_input_gracia` — Test de WASD/flechas con ventana de gracia.

**Archivos modificados**:
- `crates/ry-gfx/src/shim.rs` — Fix parpadeo
- `crates/events-ry/src/manager.rs` — Fix input queries
- `crates/ry-gfx/src/backend_sdl2.rs` — Fix mapeo flechas
- `crates/ry-input/src/lib.rs` — Ventana de gracia 150ms
- `crates/ry-rs/src/bin/demo_input_gracia.rs` — Nuevo demo

---

## Sesión 31 Agosto 2026 — v0.26.0 Audio + Render + Input Completo

**Problemas resueltos**:
1. **Audio no funcionaba en demos**: `AudioFFI::init()` usaba `sdl2::mixer::init()` que fallaba. Solución: FFI crudo directo (`Mix_OpenAudio`) como el test que sí funcionaba.
2. **PulseAudio no accesible**: SDL2 no encontraba el servidor PulseAudio. Solución: `ensure_pulseaudio()` al inicio del demo (patrón Chrome/Firefox en Termux-X11).
3. **Variables de entorno rompían audio**: `SDL_AUDIODRIVER=pulse` y `PULSE_SERVER` forzadas causaban "Could not connect to PulseAudio". Solución: NO forzar variables, dejar que SDL2 auto-detecte.
4. **Doble cleanup AudioMixer**: `AudioMixer::drop()` y `AudioFFI::drop()` ambos llamaban `Mix_CloseAudio/Mix_Quit`. Solución: limpiar solo en `AudioFFI::drop()`.

**Nuevo demo**: `demo_war_spacio_v2` — Galaga con audio procedural 8-bit + input completo + ventana de gracia.

**Archivos modificados**:
- `crates/ry-gfx/src/sdl2_ffi.rs` — Fix AudioFFI (FFI crudo + SDL_Init)
- `crates/ry-gfx/src/audio_mixer.rs` — Fix doble cleanup
- `crates/ry-rs/src/bin/demo_war_spacio_v2.rs` — Nuevo demo con audio

---

## Sesión 16 Diciembre 2026 — v0.30.0 CI/PR #1 (Linux verde)

**Objetivo**: integrar v0.30.0 en el mismo repo mediante PR, sin force push y conservando v0.27.0 como backup por rama.

**Estado de ramas y respaldo**:
- `main` y `stable/v0.27.0`: `3e3f74f` (intactos).
- Commit marcador: `9b2162a` — *antes del CI v0.30.0*.
- Trabajo: `infinix-v0.30` (`9b2162a`) → `infinix-v0.30-ci` (PR #1).
- Backup: `/data/data/com.termux/files/home/Downloads/Ry-dit_v0.30.0`, 1.1G, apuntando a `9b2162a`. Incluye `.git`, `crates/`, librerías, `.d`, binarios y `target/debug`; excluye solo `target/release/build`.
- PR: **https://github.com/lapumlbb18-blip/Ry-dit/pull/1** — `OPEN / MERGEABLE / CLEAN`.

**Fallos del primer CI**:
1. `Linux — build + tests headless + demos smoke`: `demo_tui` panicked en `demo_tui.rs:22` con `Backend init failed: OpenGL support is either not configured in SDL or not available in current SDL video driver (dummy)`. Causa: `SDL_VIDEODRIVER=dummy` global incluso bajo `xvfb-run -a`.
2. `build-linux`: `rust-lld: error: unable to find library -lraylib`; el workflow usaba `libraylib-dev` de apt y mezclaba versiones con `raylib-sys 5.5.1`.
3. `build-windows`: `LNK1181: cannot open input file 'SDL2.lib'` (vcpkg sin exportar `LIB` en `main.yaml`).
4. `Windows — build + tests headless (experimental)`: `LNK2019: unresolved external symbol UnloadModelAnimation` (raylib de vcpkg distinto a los bindings 5.5).
5. `build-macos`: `ld: library 'raylib' not found`. `macOS — build + tests headless (experimental)` quedó cancelado.

**Correcciones aplicadas (commit `39ff496`)**:
- `.github/workflows/ci.yml`: `RUSTFLAGS=-L native=$HOME/.local/lib`; smoke con `SDL_VIDEODRIVER=x11` bajo Xvfb; macOS/Windows experimentales se omiten en PR (`if: github.event_name != 'pull_request'`).
- `.github/workflows/main.yaml`: raylib 5.5 compilado desde fuente con rutas de link explícitas; Windows instala raylib en vcpkg y exporta `LIB`/`PATH` con `utf8NoBOM`; macOS exporta `PKG_CONFIG_PATH`/`LIBRARY_PATH`/`RUSTFLAGS`; `release` ya no depende de los builds experimentales.
- Se excluyó `crates/ry-rs/src/bin/demo_gamepad.rs` del smoke y del build **solo en esta prueba**, según instrucción del usuario; se reintegrará en la siguiente tarea.

**Verificación local**:
- `cargo check --workspace --release`: 0 errores.
- `SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy cargo test --workspace --no-fail-fast`: **563 passed, 0 failed, 11 ignored**.

**CI final del PR**:
- Runs: `49778189431` (CI) y `49778188753` (CI/CD).
- `Linux — build + tests headless + demos smoke`: **pass** (4m9s). `demo_tui OK (vivo 8s)`; sin panic de OpenGL.
- `build-linux`: **pass** (4m17s). `build-android-aarch64`: **pass** (1m0s).
- `build-macos`, `build-windows`, macOS/Windows experimentales: **skipping** en PR.
- `publish-crates` y `release`: **skipping** (solo corren en release).

**Distribución crates.io**:
- Publicados: `ry-input 0.1.0`, `events-ry 0.1.0`, `ry-loader 0.8.3`, `ry-backend 0.1.1`, `migui 0.4.2`, `ry-gfx 0.10.9`, `ry-tilemap 0.1.1`, `ry3d-gfx 0.1.1`, `ry-script 0.8.3`, `ry-lexer 0.1.1`.
- Pendientes por HTTP 429: `ry-parser 0.1.1`, `ry-vm 0.1.1`, `lizer 0.11.3`, `postfx-ry 0.1.1`, `ry-art 0.1.1`, `ry-windows 0.1.1`, `ry-system-ry 0.14.1`, `rybot 0.1.1`, `ry-editor 0.1.1`, `ry-rs 0.11.3`.

**Pendiente para la siguiente tarea**:
1. Restaurar `demo_gamepad.rs` y ampliar el smoke con `demo_cañon_sprite`, `demo_effects` y `demo_transitions`.
2. Refrescar 3D de `demo_3d_touch.rs` / `demo_3d_primitives.rs` desde `pendientes_importantes/`.
3. Reanudar publicaciones crates.io tras el rate limit.
4. Validación visual real en Termux-X11/VirPipe; hasta ahora solo offscreen con Mesa/llvmpipe.
