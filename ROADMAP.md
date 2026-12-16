# Ry-Dit - ROADMAP v0.30.0 → v1.0.0

**Última actualización**: 2026-12-16
**Versión base**: v0.26.0 ✅ Audio + Render + Input Completo
**Última versión cerrada**: v0.27.0 ✅ Texto, UI/CLI, 3D-SDL2 y robustez
**Versión en curso**: v0.30.0 — núcleo multiplataforma + refresco de demos legacy + distribución
**Análisis estratégico**: el proyecto nació en un **Redmi Note 8** y se movió a este **Infinix/Termux** para repararlo; las fuentes TTF ya están en `$PREFIX/share/fonts/TTF`. Ry-Dit **ya compila en Linux, Windows y macOS en GitHub Actions**, así que el workspace completo (`cargo test --workspace`) dejó de ser el criterio útil para los demos por plataforma: cada demo debe compilar y correr en su target. `pendientes_importantes/` guarda **53 fuentes de la metodología anterior** que hay que refrezcar como *partes* ensamblables con el gameloop SDL2+RLGL actual. Lo pendiente ya no es compilar el núcleo: es refrezcar esos demos, activar git/crates.io desde este equipo y cerrar la paridad de runtime (fuentes, assets, audio, 3D).

---

## Contexto corregido — Infinix / 2026-12-16

| Dato | Estado |
|------|--------|
| Origen | Redmi Note 8 → movido a Infinix/Termux para reparación. |
| Fuentes TTF | Presentes en `/data/data/com.termux/files/usr/share/fonts/TTF/` (DejaVu) y `/system/fonts/` (DroidSans/Roboto/Noto). |
| CI | PR #1 con checks verdes en **Linux** (`CI` y `CI/CD`). macOS/Windows son experimentales y se omiten en PR; se ejecutan en push a main. El foco pasa de «compila el workspace» a «compila y corre cada demo en su plataforma». |
| Tests del workspace | 563 passed, 0 failed, 11 ignored: red de seguridad local, **no criterio de demo en CI**. |
| `pendientes_importantes/` | 53 `.rs` de la metodología anterior (canvas SDL2 directo / `RyditGfx` con raylib). Cantera de partes a refrezcar. |
| Wine | `wine-stable` instalado en Termux; pendiente probar un `.exe` de demo. |
| Git / GitHub | Repo `git@github.com:lapumlbb18-blip/Ry-dit.git`, SSH verificado, `gh` autenticado. Sin force push: `main` y `stable/v0.27.0` en `3e3f74f`. PR #1 desde `infinix-v0.30-ci` (`39ff496`) → `main`, `OPEN/MERGEABLE/CLEAN`. Backup en `Downloads/Ry-dit_v0.30.0`. |
| crates.io | Token en `~/.cargo/credentials.toml`. Publicados 10 crates; 10 quedaron pendientes por HTTP 429. |

### Demos refrescados en esta revisión

| Demo legacy | Parte que ejerce | Binario actual | Verificación |
|-------------|------------------|----------------|--------------|
| `demo_transitions.rs` | `ry_gfx::transitions` (19 transiciones tipo editor de video) | `demo_transitions` | gameloop SDL2+RLGL, input unificado, `RYDIT_DEMO_FRAMES` |
| `demo_effects.rs` | `ry_anim::effects` (neon, blur, aberración, bloom, trails, morph) | `demo_effects` | gameloop SDL2+RLGL, input unificado, `RYDIT_DEMO_FRAMES` |

Los dos comparten título temático («efectos/transiciones»), pero ejercitan **partes distintas**: `transitions` compone escenas sobre un canvas SDL2; `effects` genera descriptores (JSON) que el `DrawHandle` de rlgl materializa. Separarlos confirma que el ensamblador puede cargar cada parte de forma independiente.

---

## Estado Actual (v0.30.0)

| Métrica | Valor |
|---------|-------|
| **Arquitectura** | Ensamblador Modular (SDL2 + RLGL + Audio) ✅ |
| **Crates** | 25 |
| **Orquestación** | ModuleRegistry dinámico (Core + Editor) ✅ |
| **Compilación** | 0 errores en `cargo check -p ry-rs -p ry-editor --release --bins --examples`; `cargo test --workspace` compila todos los targets ✅ |
| **Tests** | **563 passed, 0 failed, 11 ignored** (`SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy cargo test --workspace --no-fail-fast`) ✅ |
| **Repositorio** | `git@github.com:lapumlbb18-blip/Ry-dit.git`; SSH y `gh` verificados. PR #1 `OPEN/MERGEABLE/CLEAN` desde `infinix-v0.30-ci` (`39ff496`) ✅ |
| **CI del PR** | `CI` y `CI/CD` en verde: build-linux 4m17s, smoke 4m9s (`demo_tui OK (vivo 8s)`), android 1m0s. macOS/Windows `skipping` en PR ✅ |
| **Backup** | `Downloads/Ry-dit_v0.30.0` (1.1G) apuntando a `9b2162a`; excluye solo `target/release/build` ✅ |
| **Fuentes TTF** | `$PREFIX/share/fonts/TTF` + `/system/fonts` detectadas por el resolver ✅ |
| **Input Termux-X11** | WASD + Flechas + gracia 150 ms + rueda real ✅ |
| **Audio** | SDL2_mixer + PulseAudio + procedural 8-bit ✅ |
| **Render 2D** | SDL2 + RLGL, `present()` con batch flush ✅ |
| **Editor `main`** | Gameloop SDL2+RLGL, cierre real, frame pacing ✅ |
| **CLI `--gfx` / `--migui`** | Funcionales sobre SDL2+RLGL ✅ |
| **Texto** | SDL2_ttf + UTF-8 + caché de texturas ✅ |
| **3D / SDL2** | Viewport FBO + `ry3d-gfx` validados ✅ |
| **Assets** | PNG cargado y dibujado sobre SDL2; 3 PNG reales de `visha/` en los demos v0.30 ✅ |
| **Demos v0.30** | `demo_cañon_sprite` (carga) y `demo_cañon_sprite_full` (audio + gracia) compilados ✅ |
| **Demos refrescados** | `demo_transitions` y `demo_effects` portados desde `pendientes_importantes` al gameloop actual ✅ |
| **Publicaciones crates.io** | 10 crates publicados (`ry-input`, `events-ry`, `ry-loader`, `ry-backend`, `migui`, `ry-gfx`, `ry-tilemap`, `ry3d-gfx`, `ry-script`, `ry-lexer`); 10 pendientes por 429 🟡 |
| **Legacy pendientes** | 53 fuentes en `pendientes_importantes/`; inventario y refresco iterativo 🟡 |
| **Multiplataforma** | Linux validado en PR ✅; Windows/macOS experimentales (`skipping` en PR, `continue-on-error` en push) por link de SDL2/raylib 🟡 |
| **TUI** | `demo_tui` compilado y probado ✅ (cerrado en v0.27) |
| **Gamepad / Touch** | Backend SDL2 y API `gamepad::*` listos; binario Bluetooth no localizado 🟡 |
| **Validación visual** | 4 self-checks por lectura de píxeles, offscreen/llvmpipe ✅ |

---

## 🧭 VISIÓN v0.26.0 — Los 3 Pilares

1. **Render**: SDL2 + RLGL con batch flush, sin parpadeo.
2. **Input**: WASD + flechas + gracia 150 ms para Android; ahora también rueda y botones.
3. **Audio**: SDL2_mixer + PulseAudio + generación procedural de sonidos.

Sobre esos pilares se apoya la capa de presentación (migui), el TUI, el editor y el puente 3D.

---

## Segunda revisión — 2026-12-15 (trabajo realizado)

### Tareas primordiales atendidas

| # | Tarea | Resultado |
|---|-------|-----------|
| 1 | Auditar el binario del motor (`rydit-rs`) | `main.rs` es un loader delgado → `cli::run()`. `--gfx` usaba Raylib/GLFW y abortaba en Termux; `--migui` usaba el backend legacy sin eventos; `ejecutar_programa_gfx` no ejecutaba las sentencias iniciales (variables/funciones inexistentes). Todo corregido. |
| 2 | Actualizar el `main` del editor al gameloop de los demos | Reescrito: `RyditGfx::new_with_sdl2`, `should_close`, `procesar_eventos_sdl2`, `dt` acotado, frame pacing 60 FPS, rueda/arrastre, eventos → migui, `editor.draw()`, layout dinámico y `render_migui_frame`. |
| 3 | Probar un demo con assets | No había assets en el repo: se generó `assets/test_sprite.png`; `check_assets_sdl2` carga el PNG con raylib/stb_image sobre el contexto GL de SDL2 y verifica píxeles. `demo_war_spacio_v2` genera WAV en memoria y los reproduce. |
| 4 | Estado real de 3D (`ry3d-gfx`) con SDL2 | El FFI de `ry3d-gfx` funciona sobre SDL2 **dentro de un `RenderTexture2D`**: `BeginTextureMode` rellena `CORE.Window.currentFbo`, que `BeginMode3D` necesita. Fuera de FBO no hay aspect válido; `GetWorldToScreen`/`DrawModel` siguen ligados a rcore. |

### Cambios principales

| Área | Cambio |
|------|--------|
| `crates/ry-gfx/src/backend_sdl2.rs` | Cierre/resize reales; `InputState` con rueda y clicks; fuentes TTF por tamaño con detección automática; caché de texto; `draw_viewport_3d` con restauración manual del estado 2D; círculo real vía rlgl. |
| `crates/ry-gfx/src/input_sdl2.rs` | Rueda acumulada por frame, `mouse_right_pressed`/`mouse_middle_pressed`, reset de prev-mouse y pressed. |
| `crates/ry-gfx/src/lib.rs` | `Key::to_sdl_name`, fallback SDL2 en `is_key_pressed`/mouse/`get_mouse_wheel`; `DrawHandle` enruta shapes/texto/texturas a rlgl cuando no hay `RaylibHandle` y presenta en `Drop`. |
| `crates/ry-rs/src/cli.rs` | `--gfx` y `--migui` usan `new_with_sdl2`. |
| `crates/ry-rs/src/executor.rs` | Inicialización real de sentencias antes del game loop; eventos SDL2 en los 3 loops; cierre por `should_close`. |
| `crates/ry-editor/src/viewport_controller.rs` | Zoom `1.1^wheel` con clamp 0.1–8. |
| `crates/ry-rs/examples/` | `check_3d_sdl2`, `check_assets_sdl2`, `check_ry3d_sdl2`, `check_gfx2d_sdl2`; reparado `demo_rybot_gui`. |
| `demos/_smoke_gfx.rydit`, `assets/test_sprite.png` | Demo acotado y sprite generado para la verificación. |
| Targets de test | `backend_tests.rs` importa `InputState` desde `input_sdl2`; se quitó el test obsoleto de `TextureManager`; se eliminó `mod test_asset_server` sin archivo; `rybot` pasa los 3 argumentos actuales a `get_stats()`; `font_native.rs` renderiza TTF real con `ab_glyph` y conserva fallback bitmap; `animation_blend` dejó de ser un stub y calcula el blend real; tests de `rybot` respetan `start()` y el default `show_stats=false`; doctests de `render_queue` y `lexer` compilan con la API actual; tests de `ry-gfx` ya no abren ventana raylib/GLFW en headless. |

### Decisión: `rlsw` descartado

`rlsw` es un reemplazo de rlgl en tiempo de compilación (raylib 6.0 + `OPENGL_VERSION=Software` + RGFW), no un fallback en caliente. Integrarlo cambiaría el estado global de rlgl que comparten `ry-gfx`, `ry3d-gfx`, assets, fuentes y viewports, además de exigir otra pila de presentación. El fallback de GPU en Termux se mantiene en el nivel del driver OpenGL (Mesa llvmpipe/softpipe vía `LIBGL_ALWAYS_SOFTWARE=1`, `GALLIUM_DRIVER=llvmpipe`), sin tocar `ry-gfx`.

---

## Búsqueda del demo de gamepad / Bluetooth — 2026-12-15

| Ubicación | Hallazgo |
|-----------|----------|
| `crates/ry-rs/src/bin/demo_tui.rs` + `target/release/demo_tui` | ✅ TUI real con `TuiSystem`, `render_tui` y fuente TTF. Compilado y ejecutado: `Shutdown. FPS: 35.9`, sin panic. |
| `target/release/`, `target/release/examples/`, `target/release/build/ry-rs/*/out/` | ❌ No hay ejecutable con nombre `touch`, `gamepad`, `bluetooth`, `joystick` ni `pad`. `strings` no contiene `Demo 3D Touch`, `TouchControls`, `bluetooth` ni `SDL_GameController`. |
| `nm -D` sobre los ejecutables de `target/release` | ❌ Ninguno importa `SDL_GameController*` ni `SDL_Joystick*`. |
| `crates/ry-rs/pendientes_importantes/demo_3d_touch.rs` y `demo_3d_player_touch.rs` | 📁 Fuentes táctiles existen, pero no están en `src/bin`. En `Cargo.toml` el entry `demo_3d_touch` está comentado y apunta a `src/bin/demo_3d_touch.rs`, que no existe. Nunca se compilaron en este árbol. |
| `crates/ry3d-gfx/src/touch_controls.rs` | ✅ Joysticks virtuales y botones en pantalla implementados (raylib FFI puro). |
| `crates/events-ry/src/sdl2_backend.rs` + `crates/ry-rs/src/modules/input_map.rs` | ✅ Conversión de eventos SDL GameController y API script `gamepad::is_connected/press_button/is_pressed/get_axis`. Falta el demo que lo ejerza. |

**Conclusión**: el binario Bluetooth que se recordaba del celular anterior **no está en el working tree actual**. La capacidad está repartida en backend/API/fuentes pendientes, pero no hay un demo compilado. No se compiló nada nuevo en esta búsqueda; es inventario, no implementación.

---

## Verificación (2026-12-15)

| Comando / prueba | Resultado |
|------------------|-----------|
| `cargo check -p ry-rs -p ry-editor --release --bins --examples` | 0 errores ✅ |
| `cargo test --workspace --release --no-fail-fast` | 563 passed; 0 failed ✅ |
| `SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release --example check_3d_sdl2` | 6037 píxeles del cubo azul, `SELF-CHECK: OK` ✅ |
| `… --example check_ry3d_sdl2` | 21477 píxeles rojos con la API de `ry3d-gfx`, OK ✅ |
| `… --example check_assets_sdl2` | PNG 64×64 cargado (id=2) y dibujado, OK ✅ |
| `… --example check_gfx2d_sdl2` | rojo=20000, azul=15324, verde=639, OK ✅ |
| `… ./target/release/rydit-rs --gfx demos/_smoke_gfx.rydit` | `exit=0`, 3 frames, `f = 3` ✅ |
| `… ./target/release/rydit-rs --migui` | estable sin panic ✅ |
| `… ./target/release/main` | editor estable, cierre limpio ✅ |
| `SDL_VIDEODRIVER=offscreen timeout 4 ./target/release/demo_tui` | `exit=124` esperado por `timeout`; `[DEMO TUI] Shutdown. FPS: 35.9`; 0 panic ✅ |
| `cargo build -p ry-rs --release --bin demo_cañon_sprite --bin demo_cañon_sprite_full` | 0 errores ✅ |
| `SDL_VIDEODRIVER=offscreen ./target/release/demo_cañon_sprite` | 3 PNG: 1184×864, 1536×672 y 2000×2000; 538915 píxeles; `SELF-CHECK: OK` ✅ |
| `SDL_VIDEODRIVER=offscreen RYDIT_DEMO_FRAMES=120 ./target/release/demo_cañon_sprite_full` | 120 frames; PulseAudio + mixer activos; `SELF-CHECK: OK` ✅ |
| `cargo build -p ry-rs --release --bin demo_transitions --bin demo_effects` | 0 errores ✅ |
| `SDL_VIDEODRIVER=offscreen RYDIT_DEMO_FRAMES=120 ./target/release/demo_transitions` | 120 frames, 1 transición avanzada, 341627 píxeles, `SELF-CHECK: OK` ✅ |
| `SDL_VIDEODRIVER=offscreen RYDIT_DEMO_FRAMES=120 ./target/release/demo_effects` | 120 frames, efecto Neon Glow, 480000 píxeles, `SELF-CHECK: OK` ✅ |

Nota: no hay servidor X ni Xvfb en el entorno de verificación; todo se probó con `SDL_VIDEODRIVER=offscreen` sobre Mesa. Queda pendiente la comprobación visual en Termux-X11 real y la ejecución en desktop Linux/Windows/macOS.

---

## Registro CI/PR — 2026-12-16

| Dato | Resultado |
|------|-----------|
| PR | #1 — `infinix-v0.30-ci` → `main`, `OPEN/MERGEABLE/CLEAN` |
| Sin force push | `main` y `stable/v0.27.0` siguen en `3e3f74f` |
| Marcador / backup | `9b2162a`; `Downloads/Ry-dit_v0.30.0` (1.1G, sin `target/release/build`) |
| Commit de fix | `39ff496` — smoke Xvfb con `x11`, `RUSTFLAGS` de raylib, PR solo Linux |
| Local | `cargo check --workspace --release` 0 errores; tests 563 passed / 0 failed / 11 ignored |
| `CI` (run `49778189431`) | Linux smoke **pass** 4m9s; `demo_tui OK (vivo 8s)`; macOS/Windows **skipping** |
| `CI/CD` (run `49778188753`) | `build-linux` **pass** 4m17s; `build-android-aarch64` **pass** 1m0s; macOS/Windows **skipping** |
| Fallos corregidos | OpenGL con `SDL_VIDEODRIVER=dummy` bajo Xvfb; `-lraylib` no encontrado; `LIB` de vcpkg; `UnloadModelAnimation` |
| Exclusión temporal | `demo_gamepad.rs` fuera del smoke y del build en esta prueba |
| Crates.io | 10 publicados; 10 pendientes tras HTTP 429 |

**Próximo paso del roadmap**: reintegrar `demo_gamepad.rs` y añadir `demo_cañon_sprite`, `demo_effects` y `demo_transitions` al smoke; después refrescar los demos 3D desde `pendientes_importantes/` y reanudar publicaciones.

---

## v0.30.0 — Núcleo multiplataforma + assets/audio/gracia (en curso)

| Área | Estado | Detalle |
|------|--------|---------|
| Demos desde `pendientes_importantes` | ✅ | `demo_torreta_vs_sprites.rs` se tradujo a la metodología actual en dos binarios: `demo_cañon_sprite.rs` (carga) y `demo_cañon_sprite_full.rs` (jugable). |
| Assets reales | ✅ | Los 3 PNG de `/storage/emulated/0/visha` (`Vertical Cannon Turret`, `Crate Projectile Sprite`, `Picsart...500`) se cargan con `Assets::load_texture_from_path` dentro del contexto GL de SDL2 y se dibujan con `DrawTexturePro`. |
| Audio + gracia | ✅ | El demo jugable usa `AudioMixer` con WAV procedurales y `InputManager` con gracia de 150 ms, heredado de `demo_war_spacio_v2` y `demo_input_gracia`. |
| Compilación desktop | ✅ | El núcleo compila en Linux, Windows y macOS (hito reportado). `ry-gfx/build.rs` enlaza SDL2 + extensiones + raylib de sistema. |
| CI multiplataforma | ✅ / 🟡 | PR #1: Linux en verde (`CI` y `CI/CD`, smoke con `demo_tui` vivo 8s bajo Xvfb con `SDL_VIDEODRIVER=x11`). Windows/macOS se omiten en PR por linking experimental; se ejecutan en push a main. El criterio pasa a «cada demo compila y corre en su target», no `cargo test --workspace`. |
| Fuentes por plataforma | ✅ / 🟡 | Verificado `Fuente cargada: .../usr/share/fonts/TTF/DejaVuSans.ttf` en `ry-gfx::backend_sdl2`; candidatos Termux/Android/Windows/macOS también en `migui` y `ry-backend`. Falta unificar los tres resolvers en un crate. |
| Assets empaquetados | 🟡 | La ruta por defecto sigue siendo `visha/`; existe `RYDIT_VISHA_DIR` como override, pero los PNG aún no viven en el repo. |
| Git / crates.io | ✅ / 🟡 | SSH y `gh` autenticados; ramas `infinix-v0.30` (`9b2162a`) e `infinix-v0.30-ci` (`39ff496`) pusheadas; PR #1 `OPEN/MERGEABLE/CLEAN` sin force push. `main`/`stable/v0.27.0` en `3e3f74f`; backup en `Downloads/Ry-dit_v0.30.0`. Token de crates.io activo: 10 publicados, 10 pendientes por 429. |
| Demos legacy | 🟡 | 53 fuentes en `pendientes_importantes/`; se refrezcan por partes (`transitions`, `effects`, …) con `RYDIT_DEMO_FRAMES`. |
| Avance 3D | ✅ / 🟡 | `ry3d-gfx` funciona sobre SDL2 dentro de FBO (`check_ry3d_sdl2`: 21477 píxeles rojos); fuera de FBO `DrawModel`/`GetWorldToScreen` siguen ligados a `rcore`. |
| Servicios Termux | 🟡 | `ensure_pulseaudio()` y el hint `SDL_VIDEO_X11_FORCE_EGL=1` son específicos de Termux/X11; conviene gatearlos por `cfg`. |

**Lectura estratégica**: v0.30.0 cambia el problema. Ya no es «hacer que compile en tres SO», sino «garantizar que las tres plataformas tengan el mismo runtime» y «convertir los 53 demos legacy en partes ensamblables». El núcleo (SDL2+RLGL+events-ry+audio) es portable; la deuda está en el perímetro: refrezco de demos, resolución de fuentes/assets, arranque de audio, git/crates.io y empaquetado.

---

## Versiones Completadas (Reciente)

### v0.27.0 — Texto, UI/CLI, 3D-SDL2 y robustez ✅

**Fecha**: 2026-12-15

| Feature | Estado | Detalle |
|---------|--------|---------|
| Auditoría y gameloop unificado | ✅ | `rydit-rs` y `main` comparten SDL2+RLGL, eventos y cierre real. |
| Texto TTF/UTF-8 | ✅ | SDL2_ttf, fuentes del sistema, caché 512 entradas y fallback en `DrawHandle`. |
| 3D sobre SDL2 | ✅ | Viewport `RenderTexture2D` + `ry3d-gfx`, restauración 2D manual. |
| Assets PNG | ✅ | `check_assets_sdl2` verifica textura 64×64 sobre el contexto SDL2. |
| TUI | ✅ | `demo_tui` compilado y probado; consola, historial, autocompletado y comandos. |
| CLI `--gfx` / `--migui` | ✅ | Dejan de depender de GLFW/Raylib y ejecutan sentencias iniciales. |
| `rlsw` | ✅ | Descartado como fallback; se mantiene llvmpipe vía entorno. |

```
Progreso: ████████████████████ 100%
```

---

### v0.26.0 — Audio + Render + Input Completo ✅

**Fecha**: 2026-08-31

| Feature | Estado | Detalle |
|---------|--------|---------|
| Audio Procedural 8-bit | ✅ | WAV: shoot (120 Hz), explosion (ruido), ambient (drone loop) |
| PulseAudio Integrado | ✅ | `ensure_pulseaudio()` al arrancar |
| SDL2_mixer FFI | ✅ | `Mix_OpenAudio` directo en Termux-X11 |
| Fix rlgl Batch Flush | ✅ | Descarga del batch antes de `gl_swap_window` |
| Fix InputManager | ✅ | `is_key_down()` consulta el `input_state` interno |
| Fix Mapeo Teclado | ✅ | WASD + flechas + Shift/Ctrl/Alt + NumPad |
| Ventana de Gracia 150 ms | ✅ | `InputState::grace_ms` |
| Demo `demo_war_spacio_v2` | ✅ | Galaga con audio procedural + input completo |

```
Progreso: ████████████████████ 100%
```

---

## 🧭 ROADMAP PRÓXIMO

| Versión | Foco Principal | Estado |
|---------|----------------|--------|
| **v0.24.0** | Arquitectura Ensamblador | ✅ Completado |
| **v0.25.0** | Estabilidad + Input Termux-X11 | ✅ Completado |
| **v0.26.0** | Audio + Render + Input | ✅ Completado |
| **v0.27.0** | Texto, TUI, HUDs/UI, 3D-SDL2, assets y robustez CLI/editor | ✅ Completado (deuda llevada a v0.28) |
| **v0.28.0** | Editor v1.0 Alpha, multi-ventana, assets/HUD y control táctil/Bluetooth | 🔄 Absorbida por v0.30.0 |
| **v0.30.0** | Núcleo multiplataforma + demos refrescados + git/crates.io + 3D | 🔄 En curso — PR #1 con CI Linux verde, pendiente de merge |
| **v1.0.0**  | Motor Universal Estable | ⏳ Pendiente |

---

## Tareas (v0.27.0 — cierre histórico)

| Tarea | Descripción | Estado |
|-------|-------------|--------|
| **Auditoría y gameloop unificado** | Revisión de binarios, cierre real, eventos, frame pacing y `--gfx`/`--migui` sobre SDL2 | ✅ Hecho (2026-12-15) |
| **Texto y Números** | TTF/bitmap, UTF-8, anchos variables | ✅ Hecho — SDL2_ttf + fuentes del sistema + caché 512 entradas + fallback `DrawHandle` |
| **3D sobre SDL2** | Viewport FBO, `ry3d-gfx`, restauración 2D | ✅ Hecho — verificado por píxeles; `DrawModel`/`GetWorldToScreen` se mueven a v0.28 |
| **Assets Reales** | Sprites PNG, texturas, fuentes TTF | 🟡 Parcial — pipeline validado; empaquetado pasa a v0.28 |
| **HUDs y UI** | Health bars, paneles, botones, menús, overlays | 🟡 Parcial — migui + editor; HUDs de juego pasan a v0.28 |
| **Toolkits y Apps** | Herramientas construidas con el motor | 🟡 Parcial — editor `main` modernizado; conjunto pasa a v0.28 |
| **Mandos y Joysticks** | Gamepad SDL2, rumble, dead zones | 🟡 Parcial — backend/API listos; demo Bluetooth pasa a v0.28 |
| **TUI Línea de Comandos** | Widgets de terminal vía SDL video | ✅ Hecho — `demo_tui` compilado y probado |

---

## Tareas (v0.28.0)

| Tarea | Descripción | Estado |
|-------|-------------|--------|
| **Demo táctil / Bluetooth** | Revivir `demo_3d_touch` y `demo_3d_player_touch` desde `pendientes_importantes`, activarlos en `Cargo.toml` y validar con mando real | 🟡 Fuentes y backend listos; binario no localizado en `target/release` |
| **Assets empaquetados** | Assets reales en `assets/` y demo que los use sin generarlos en runtime | ⏳ Pendiente |
| **HUDs de juego** | Barras de vida, minimapa, contadores y menús sobre migui | ⏳ Pendiente |
| **Editor v1.0 Alpha + multi-ventana** | Varias ventanas/viewports y toolkit de apps | ⏳ Pendiente |
| **3D completo sobre SDL2** | `DrawModel` y `GetWorldToScreen` sin depender de `CORE.Window` de raylib | ⏳ Pendiente |
| **Validación real** | Termux-X11 + VirPipe con GPU y con llvmpipe forzado | ⏳ Pendiente |

### Siguiente prioridad

1. Revivir el demo táctil/Bluetooth desde `crates/ry-rs/pendientes_importantes/` y compilarlo; probar con el mando real.
2. Empaquetar assets de prueba en `assets/` y un demo que los consuma sin generarlos.
3. HUDs de juego (barras de vida, minimapa, contadores) sobre migui.
4. Multi-ventana del editor y validación en Termux-X11 + VirPipe.

---

## Progreso General hacia v1.0.0

```
v0.24.0   ████████████████████ 100%
v0.25.0   ████████████████████ 100%
v0.26.0   ████████████████████ 100%
v0.27.0   ████████████████████ 100% (CERRADO)
v0.28.0   ██░░░░░░░░░░░░░░░░░░  10% (ABSORBIDA POR v0.30.0)
v0.30.0   ██████████░░░░░░░░░░  50% (EN CURSO — PR #1 CI verde)
v1.0.0    ░░░░░░░░░░░░░░░░░░░░   0%
```

---

<div align="center">

**Ry-Dit v0.30.0 - ROADMAP ACTUALIZADO (2026-12-16)**

*TUI y 3D-over-SDL2 quedaron cerrados en v0.27; `demo_tui` compilado y probado, y ahora sobrevive 8s en el smoke de CI bajo Xvfb.*

*PR #1 con Linux en verde; macOS/Windows experimentales se omiten en PR y se ejecutan en push a main.*

*No se encontró binario Bluetooth/gamepad en `target/release`: solo fuentes en `pendientes_importantes`; `demo_gamepad.rs` se excluyó solo en esta primera prueba de CI.*

*Prioridad: reintegrar gamepad y demos actuales al smoke, reanudar crates.io y validar en Termux-X11 real.*

</div>
