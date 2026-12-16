# 🛡️ Ry-Dit - Guía del Usuario

**Versión**: v0.30.0
**Última actualización**: 2026-12-16
**Plataforma de desarrollo actual**: Infinix (Termux) — proyecto originado en Redmi Note 8

---

## ¿Qué es Ry-Dit?

Ry-Dit es un **motor de desarrollo híbrido y modular** (ensamblador) escrito en Rust. Combina **SDL2** (ventana/contexto/input/audio) con **RLGL** (render) para correr en Termux/Android y también compilar en Linux, Windows y macOS.

### Estado v0.30.0
- Núcleo compilable en **Linux / Windows / macOS** (CI GitHub Actions).
- Gameloop unificado: `SDL2 + RLGL + events-ry`.
- Input con **ventana de gracia de 150 ms** para teclados Android sin `KeyRepeat`.
- Audio procedural (WAV en memoria) con `SDL2_mixer`; en Termux usa `ensure_pulseaudio()`.
- 3D funcional sobre SDL2 dentro de `RenderTexture2D/FBO` (validado también en el binario `main` del editor).
- Fuentes TTF reales detectadas en Termux: `$PREFIX/share/fonts/TTF/DejaVuSans.ttf`.

---

## Requisitos rápidos

### Termux (Android)
```bash
pkg update
pkg install rust pkg-config sdl2 sdl2-ttf sdl2-image sdl2-mixer pulseaudio mesa
```

### Linux (Debian/Ubuntu)
```bash
sudo apt install build-essential pkg-config libsdl2-dev libsdl2-ttf-dev libsdl2-image-dev libsdl2-mixer-dev
```

---

## Compilar

```bash
# Demos/bins de ry-rs
cargo build -p ry-rs --release

# Binarios concretos
cargo build -p ry-rs --release --bin demo_cañon_sprite --bin demo_cañon_sprite_full --bin demo_effects --bin demo_transitions
```

> Nota: en CI la meta es que **cada demo compile/corra en su plataforma**. `cargo test --workspace` es útil como red de seguridad local, no como criterio de demos por plataforma.

---

## Demos (metodología actual SDL2+RLGL)

### Assets + audio + gracia
```bash
# Carga de 3 PNG reales (visha/)
SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release --bin demo_cañon_sprite

# Jugable (audio + gracia 150ms)
cargo run -p ry-rs --release --bin demo_cañon_sprite_full
```

Controles `demo_cañon_sprite_full`: `A/D` o `←/→` mover, `SPACE`/tocar disparar, `P` pausa, `R` reiniciar, `M` música, `ESC` salir.

### Partes ensamblables refrescadas desde `pendientes_importantes/`
```bash
# Transiciones (ry_gfx::transitions)
SDL_VIDEODRIVER=offscreen RYDIT_DEMO_FRAMES=120 cargo run -p ry-rs --release --bin demo_transitions

# Efectos (ry_anim::effects)
SDL_VIDEODRIVER=offscreen RYDIT_DEMO_FRAMES=120 cargo run -p ry-rs --release --bin demo_effects
```

Controles transiciones: `SPACE/→` siguiente, `←` anterior, `+/-` duración, `A` auto, `ESC`.
Controles efectos: `1-6` cambiar efecto, `ESC`.

---

## Variables de entorno útiles

| Variable | Efecto |
|---|---|
| `RYDIT_DEMO_FRAMES=N` | Cierra el demo tras N frames (smoke/CI). |
| `RYDIT_NO_AUDIO=1` | Desactiva audio/PulseAudio. |
| `RYDIT_VISHA_DIR=/ruta` | Carpeta de assets (por defecto busca `visha/` en rutas Termux). |
| `SDL_VIDEODRIVER=offscreen` | Render headless (sin ventana). |

---

## 3D

El 3D es funcional en el binario/editor (`main`, `target/release`) y en los checks SDL2. El pipeline 3D usa rlgl sobre el contexto OpenGL de SDL2; para composición segura se valida dentro de `RenderTexture2D/FBO`.

```bash
SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release --example check_ry3d_sdl2
SDL_VIDEODRIVER=offscreen cargo run -p ry-rs --release --example check_3d_sdl2
```

---

## Estructura mental del motor

- `ry-core`: trait/registro de módulos.
- `ry-gfx`: backend SDL2+RLGL, texto, audio, transiciones.
- `events-ry` / `ry-input`: input unificado y gracia.
- `ry-anim`: efectos.
- `ry3d-gfx`: primitivas 3D.
- `ry-rs`: ensamblador de demos/binarios.
- `crates/ry-rs/pendientes_importantes/`: demos legacy (metodología anterior) a refrezcar.

---

## Troubleshooting

- **No se ve texto / cuadros negros**: verificar que existe una TTF; en Termux instalar `fontconfig`/fuentes DejaVu (`$PREFIX/share/fonts/TTF`).
- **Sin audio en Termux**: iniciar PulseAudio o dejar que el demo lo intente; usar `RYDIT_NO_AUDIO=1` para aislar.
- **No abre ventana en CI/SSH**: usar `SDL_VIDEODRIVER=offscreen`.
- **Assets no encontrados**: definir `RYDIT_VISHA_DIR` o colocar PNG en `assets/visha/`.

---
*Ry-Dit: Modularidad Extrema, Control Total.*
