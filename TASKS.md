# 🛡️ Ry-Dit - Tareas y Gestión de Proyecto

**Última actualización**: 2026-12-16
**Versión actual**: v0.30.0 ✅ Núcleo multiplataforma + demos de assets/audio/gracia
**Visión**: Motor ensamblador: cada crate es una parte sustituible y cada demo valida una parte.

---

## Contexto corregido (2026-12-16)

| Dato | Estado |
|------|--------|
| Origen del proyecto | Redmi Note 8. El árbol se movió a **Infinix / Termux** para repararlo y continuarlo. |
| `crates/ry-rs/pendientes_importantes/` | Contiene fuentes/binarios de la **metodología anterior** (canvas SDL2 directo, `RyditGfx::new` con raylib/GLFW). Son la cantera a refrescar, no código muerto. |
| CI / GitHub Actions | PR #1 con checks verdes en **Linux** (`CI` y `CI/CD`). macOS/Windows son experimentales y se omiten en PR; se ejecutan en push a main. El foco ya no es `cargo test` del workspace, sino que **cada demo compile y corra** en el target correspondiente. ✅ |
| Fuentes TTF | Disponibles en `/data/data/com.termux/files/usr/share/fonts/TTF/` (DejaVu) y `/system/fonts/` (DroidSans/Roboto/Noto). Resolver actualizado en `ry-gfx::backend_sdl2` (backend usado por los demos), `migui::font_native` y `ry-backend::sdl2_core`; verificado: `Fuente cargada: .../usr/share/fonts/TTF/DejaVuSans.ttf`. ✅ |
| Wine | `wine-stable` instalado en Termux; se probará un demo `.exe` después de la paridad SDL2. |
| Git en este árbol | `origin` en SSH (`git@github.com:lapumlbb18-blip/Ry-dit.git`), SSH y `gh` verificados. Ramas `infinix-v0.30` (`9b2162a`) e `infinix-v0.30-ci` (`39ff496`) pusheadas. PR #1 `OPEN/MERGEABLE/CLEAN`, sin force push: `main`/`stable/v0.27.0` en `3e3f74f`. Backup en `Downloads/Ry-dit_v0.30.0`. ✅ |
| crates.io | Token en `~/.cargo/credentials.toml`. 10 crates publicados; 10 pendientes por HTTP 429. 🟡 |
| 3D | `ry3d-gfx` funciona sobre SDL2 dentro de `RenderTexture2D`; fuera de FBO siguen ligados a `rcore` `GetWorldToScreen`/`DrawModel`. |

---

## ✅ LOGROS RECIENTES (v0.30.0)

| Hito | Estado | Detalle |
|------|--------|---------|
| Gameloop unificado | ✅ | `rydit-rs`, editor y demos usan SDL2 + RLGL + `actualizar_input_unificado`. |
| Assets reales | ✅ | 3 PNG de `visha/` cargados con `Assets::load_texture_from_path` y dibujados con `DrawTexturePro`. |
| Demos desde pendientes | ✅ | `demo_torreta_vs_sprites.rs` → `demo_cañon_sprite.rs` (carga) y `demo_cañon_sprite_full.rs` (jugable: audio + gracia 150 ms). |
| Demos refrescados | ✅ | `demo_transitions.rs` → `ry_gfx::transitions` sobre rlgl; `demo_effects.rs` → `ry_anim::effects` sobre rlgl. Ambos con input unificado y `RYDIT_DEMO_FRAMES`. |
| Audio + input | ✅ | `AudioMixer` con WAV procedurales, PulseAudio y gracia para teclado Android sin `KeyRepeat`. |
| Tests del workspace | ✅ | 563 passed, 0 failed, 11 ignored. Útiles como red de seguridad local, **no como criterio de demo en CI**. |
| Compilación desktop | ✅ | Núcleo compilable en Linux/Windows/macOS según CI de GitHub. |
| CI / PR #1 | ✅ | Linux en verde: `build-linux` 4m17s, smoke 4m9s (`demo_tui OK (vivo 8s)`), android 1m0s. PR `OPEN/MERGEABLE/CLEAN`. |
| Distribución | 🟡 | 10 crates publicados en crates.io; 10 pendientes tras HTTP 429. |

### Registro CI/PR — 2026-12-16

| Dato | Valor |
|------|-------|
| Commit | `39ff496` — corrige smoke Xvfb (`SDL_VIDEODRIVER=x11`), `RUSTFLAGS=-L native=$HOME/.local/lib`, PR solo Linux |
| Runs | `49778189431` (`CI`) y `49778188753` (`CI/CD`) |
| Fallos resueltos | OpenGL con driver `dummy`; `-lraylib` no encontrado; `LIB` de vcpkg; `UnloadModelAnimation` |
| Exclusión temporal | `demo_gamepad.rs` fuera del smoke y del build en esta primera prueba |
| Marcador / backup | `9b2162a`; `Downloads/Ry-dit_v0.30.0` (1.1G, sin `target/release/build`) |
| Local | `cargo check --workspace --release` 0 errores; tests 563 passed / 0 failed / 11 ignored |

---

## 🔴 TAREAS PRÓXIMAS — PRIORIDAD ALTA

### Refrescar `pendientes_importantes`
- [x] Revisar y portar `demo_transitions.rs` y `demo_effects.rs` (títulos parecidos): separarlos en **partes ensamblables** (`Part`) con el gameloop actual. → `src/bin/demo_transitions.rs` y `src/bin/demo_effects.rs`.
- [ ] Inventariar los 53 demos legacy y marcar cuáles ya tienen equivalente en `src/bin` y cuáles requieren `canvas` viejo.
- [ ] Revivir `demo_3d_touch.rs` / `demo_3d_player_touch.rs` y el binario de gamepad/Bluetooth (API ya lista en `events-ry` y `gamepad::*`).
- [x] Verificar demos refrescados en offscreen con `RYDIT_DEMO_FRAMES` (transiciones=1/341498 px; efectos Neon Glow=480000 px). Queda Termux-X11.

### Distribución y repositorio
- [x] Git configurado con `origin` en SSH, llave registrada y `gh` autenticado. Ramas `infinix-v0.30` (`9b2162a`) e `infinix-v0.30-ci` (`39ff496`) pusheadas sin force push; `main`/`stable/v0.27.0` siguen en `3e3f74f`.
- [x] PR #1 abierto de `infinix-v0.30-ci` → `main` con CI Linux en verde (`OPEN/MERGEABLE/CLEAN`). Backup previo en `Downloads/Ry-dit_v0.30.0`.
- [ ] Publicación en **crates.io**: 10 crates ya publicados (`ry-input`, `events-ry`, `ry-loader`, `ry-backend`, `migui`, `ry-gfx`, `ry-tilemap`, `ry3d-gfx`, `ry-script`, `ry-lexer`). Reanudar los 10 pendientes por HTTP 429: `ry-parser`, `ry-vm`, `lizer`, `postfx-ry`, `ry-art`, `ry-windows`, `ry-system-ry`, `rybot`, `ry-editor`, `ry-rs`.
- [ ] Reintegrar `demo_gamepad.rs` y ampliar el smoke con `demo_cañon_sprite`, `demo_effects` y `demo_transitions` (excluidos solo en esta primera prueba).
- [ ] Ejecutar un demo `.exe` con `wine-stable` y documentar diferencias de SDL2/audio.

### Fuentes y assets
- [x] Ampliar los resolvers de fuentes con candidatos Termux (`usr/share/fonts/TTF`), Android (`/system/fonts`) y desktop (`/usr/share/fonts`, Windows Fonts, macOS Fonts). Falta unificarlos en un solo crate.
- [ ] Empaquetar los 3 PNG de `visha/` en `assets/` con override `RYDIT_VISHA_DIR`, para que el demo no dependa del celular anterior.
- [ ] Gatear `ensure_pulseaudio()` y `SDL_VIDEO_X11_FORCE_EGL=1` por plataforma.

### 3D y editor
- [ ] Seguir con el viewport 3D sobre FBO y reducir la dependencia de `rcore` en `GetWorldToScreen`/`DrawModel`.
- [ ] Validar multi-ventana real (`ry-windows` ya declara presets, el editor sigue en una sola ventana).

---

## 🟡 TAREAS FUTURO (Hacia v1.0.0)

- [ ] SAZ (Shield Archive): empaquetado de proyectos ensamblados.
- [ ] LAZOS Bridge: scripts externos (Python/C) como módulos del ensamblador.
- [ ] Inspector de módulos en el editor (activar/desactivar `Part` en caliente).
- [ ] Hot Reload de módulos (`on_reload`).

---

## 💡 NOTA PARA DESARROLLADORES

El motor es un **ensamblador**: `ry-rs` es el armazón, `rybot` la orquestación, `ry-gfx` el pincel, `events-ry` el input, `ry-anim`/`postfx-ry` los efectos y `ry3d-gfx` la profundidad. Los demos de `pendientes_importantes` no son ejemplos obsoletos: son el plano de las partes que todavía faltan por ensamblar con la metodología actual.

---

<div align="center">

**Ry-Dit v0.30.0 — Tareas Actualizadas (2026-12-16)**

*25 crates · ensamblador modular · Termux-first, desktop-ready · PR #1 con CI Linux verde*

</div>
