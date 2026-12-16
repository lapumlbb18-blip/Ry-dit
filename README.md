# 🛡️ Ry-Dit: Motor de Desarrollo Híbrido (v0.30.0)

**Ry-Dit** es un motor de desarrollo universal diseñado para la máxima modularidad y portabilidad. Su arquitectura de **Ensamblador Maestro** permite orquestar subsistemas independientes (física, partículas, animación) bajo un núcleo híbrido que combina la gestión de sistema de **SDL2** con la potencia visual de **RLGL**.

## 🚀 Estado actual: v0.30.0 (núcleo multiplataforma)

- **Compila en Linux, Windows y macOS** (CI GitHub Actions).
- **Gameloop unificado**: `rydit-rs`, editor y demos sobre `SDL2 + RLGL + events-ry`.
- **Audio procedural**: `SDL2_mixer` + WAV en memoria + `ensure_pulseaudio()` en Termux.
- **Input robusto**: ventana de gracia 150 ms para teclado Android sin `KeyRepeat`.
- **Assets reales**: carga PNG con `Assets::load_texture_from_path` y dibujo con `DrawTexturePro`.
- **3D funcional**: `ry3d-gfx` sobre SDL2 dentro de `RenderTexture2D`/FBO (validado en binario/editor).

### ✅ Demos refrescados (metodología actual)
- `demo_cañon_sprite` — carga de 3 PNG reales (`visha/`) + self-check.
- `demo_cañon_sprite_full` — jugable: sprites + audio procedural + gracia 150 ms.
- `demo_transitions` — parte `ry_gfx::transitions` (19 transiciones) sobre rlgl.
- `demo_effects` — parte `ry_anim::effects` (neon/blur/bloom/trails/morph) sobre rlgl.

## 🏗️ Arquitectura de Ensamblado
1. **Núcleo (`ry-core`)**: trait `RyditModule` y registro de orquestación.
2. **Módulos**: física, partículas, animación, audio, input como piezas independientes.
3. **Ensambladores (`ry-rs`/`ry-editor`)**: consumen el registro y montan la app.

## 📁 Estructura Principal
- `crates/ry-core`: sistema universal RY y ensamblador.
- `crates/ry-editor`: editor con orquestación de módulos.
- `crates/ry-gfx`: backend gráfico SDL2 + RLGL + audio mixer + transiciones.
- `crates/ry-rs`: módulos, demos y lógica de alto nivel.
- `crates/events-ry`: input unificado (SDL2/raylib/mock).
- `crates/ry-input`: input map configurable + gracia.
- `crates/ry-anim`: efectos/animación.
- `crates/ry3d-gfx`: primitivas 3D sobre rlgl.

## 🛠️ Ejecutar (Termux / Linux)
```bash
# Carga de assets (smoke)
SDL_VIDEODRIVER=offscreen RYDIT_DEMO_FRAMES=3 cargo run -p ry-rs --release --bin demo_cañon_sprite

# Jugable (audio + gracia)
cargo run -p ry-rs --release --bin demo_cañon_sprite_full

# Efectos / transiciones
cargo run -p ry-rs --release --bin demo_effects
cargo run -p ry-rs --release --bin demo_transitions
```

Variables útiles: `RYDIT_DEMO_FRAMES`, `RYDIT_NO_AUDIO=1`, `RYDIT_VISHA_DIR`, `SDL_VIDEODRIVER=offscreen`.

## 🗺️ Próximos pasos
- Refrezcar demos legacy de `pendientes_importantes/` (touch/gamepad/3D) al gameloop actual.
- Empaquetar assets en `assets/` y unificar resolvers de fuentes por plataforma.
- Publicar crates en orden (`ry-config` → `ry-input` → `events-ry` → `ry-gfx` → ...).
- Paridad de runtime desktop (fuentes, audio, empaquetado).

---
**Filosofía**: *Modularidad Extrema, Control Total.*
