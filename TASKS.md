# 🛡️ Ry-Dit - Tareas y Gestión de Proyecto

**Última actualización**: 2026-12-15
**Versión actual**: v0.30.0 ✅ Núcleo multiplataforma + demos de assets/audio/gracia
**Visión**: Motor ensamblador: cada crate es una parte sustituible y cada demo valida una parte.

---

## Contexto corregido (2026-12-15)

| Dato | Estado |
|------|--------|
| Origen del proyecto | Redmi Note 8. El árbol se movió a **Infinix / Termux** para repararlo y continuarlo. |
| `crates/ry-rs/pendientes_importantes/` | Contiene fuentes/binarios de la **metodología anterior** (canvas SDL2 directo, `RyditGfx::new` con raylib/GLFW). Son la cantera a refrescar, no código muerto. |
| CI / GitHub Actions | Ry-Dit **ya compila en Linux, Windows y macOS**. El foco ya no es `cargo test` del workspace (eso fue contraproducente para compilar demos por plataforma), sino que **cada demo compile y corra** en el target correspondiente. |
| Fuentes TTF | Disponibles en `/data/data/com.termux/files/usr/share/fonts/TTF/` (DejaVu) y `/system/fonts/` (DroidSans/Roboto/Noto). Resolver actualizado en `ry-gfx::backend_sdl2` (backend usado por los demos), `migui::font_native` y `ry-backend::sdl2_core`; verificado: `Fuente cargada: .../usr/share/fonts/TTF/DejaVuSans.ttf`. ✅ |
| Wine | `wine-stable` instalado en Termux; se probará un demo `.exe` después de la paridad SDL2. |
| Git en este árbol | Inicializado localmente con `origin` apuntando a `github.com/lapumlbb18-blip/Ry-dit`. `push` requiere autenticación (gh/cargo token no configurados) y decidir qué hacer con el historial remoto ya existente. 🟡 |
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
| Tests del workspace | ✅ | 563 passed, 0 failed. Útiles como red de seguridad local, **no como criterio de demo en CI**. |
| Compilación desktop | ✅ | Núcleo compilable en Linux/Windows/macOS según CI de GitHub. |

---

## 🔴 TAREAS PRÓXIMAS — PRIORIDAD ALTA

### Refrescar `pendientes_importantes`
- [x] Revisar y portar `demo_transitions.rs` y `demo_effects.rs` (títulos parecidos): separarlos en **partes ensamblables** (`Part`) con el gameloop actual. → `src/bin/demo_transitions.rs` y `src/bin/demo_effects.rs`.
- [ ] Inventariar los 53 demos legacy y marcar cuáles ya tienen equivalente en `src/bin` y cuáles requieren `canvas` viejo.
- [ ] Revivir `demo_3d_touch.rs` / `demo_3d_player_touch.rs` y el binario de gamepad/Bluetooth (API ya lista en `events-ry` y `gamepad::*`).
- [x] Verificar demos refrescados en offscreen con `RYDIT_DEMO_FRAMES` (transiciones=1/341498 px; efectos Neon Glow=480000 px). Queda Termux-X11.

### Distribución y repositorio
- [x] Inicializar git en este árbol (Infinix), configurar `origin` y hacer `git commit`. `git push origin main` bloqueado: sin credenciales (`gh auth status` → not logged in) y el remoto ya tiene historial (`3e3f74f`), por lo que hace falta decidir autorización y estrategia (branch/merge vs force).
- [ ] Preparar publicación en **crates.io**. `cargo publish --dry-run` ya pasa para `ry-config@0.1.0` y `ry-input@0.1.0`; `events-ry@0.1.0` y `ry-gfx@0.10.8` esperan a que esas dependencias estén publicadas (agregados `version` a los path-deps). Falta `cargo login` y publicar en orden: ry-config → ry-input → events-ry → ry-gfx → ry-rs.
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

**Ry-Dit v0.30.0 — Tareas Actualizadas**

*25 crates · ensamblador modular · Termux-first, desktop-ready*

</div>
