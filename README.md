# 🛡️ Ry-Dit: Motor de Desarrollo Híbrido (v0.26.0)

**Ry-Dit** es un motor de desarrollo universal diseñado para la máxima modularidad y portabilidad. Su arquitectura de **Ensamblador Maestro** permite orquestar subsistemas independientes (física, partículas, animación) bajo un núcleo híbrido que combina la gestión de sistema de **SDL2** con la potencia visual de **RLGL**.

## 🚀 Hito Alcanzado: Audio + Render + Input Completo (v0.26.0)
Esta versión consolida el audio procedural vía SDL2_mixer + PulseAudio, renderizado estable sin parpadeo, y input completo con ventana de gracia para Termux-X11.

### ✅ Logros Clave (Sesión 2026-08-31)
- **Audio Procedural 8-bit**: Sistema de audio procedural con tonosShoot, explosion, ambient loop. Generación de WAV en memoria para SFX.
- **PulseAudio Integrado**: `ensure_pulseaudio()` inicia PulseAudio al arrancar el demo (patrón Chrome/Firefox en Termux-X11). FFI crudo directo para SDL2_mixer.
- **Fix Parpadeo de Pantalla**: `rlDrawRenderBatchActive()` en `shim.rs::present()` antes de `gl_swap_window()`.
- **Fix WASD/Input**: `InputManager::is_key_down()` consulta `input_state` interno. Ventana de gracia 150ms para teclado Android.
- **Fix Mapeo Teclado Completo**: WASD + flechas + Shift/Ctrl/Alt + NumPad + teclas comunes.
- **Demo `demo_war_spacio_v2`**: Galaga con audio procedural, enemigos arriba, jugador abajo, ventana de gracia.
- **Demo `demo_input_gracia`**: Test de validación de input WASD con ventana de gracia.

### 🏗️ Arquitectura de Ensamblado
1.  **Núcleo (Ry-Core)**: Define el trait `RyditModule` y el registro de orquestación.
2.  **Módulos (Physics, Particles, Audio)**: Subsistemas independientes con ciclo de vida.
3.  **Ensambladores (Executor, Editor)**: Entidades que consumen el registro para dar vida a la aplicación.

## 📁 Estructura Principal
- `crates/ry-core`: Definición del sistema universal RY y el Ensamblador.
- `crates/ry-editor`: Entorno de diseño con orquestación de módulos en tiempo real.
- `crates/ry-gfx`: Backend gráfico híbrido (SDL2 + RLGL + Audio Mixer).
- `crates/ry-rs`: Módulos de implementación, demos y lógica de alto nivel.
- `crates/ry-input`: Input map configurable + ventana de gracia para Termux-X11.
- `crates/events-ry`: Input unificado (SDL2/raylib/mock) con tracking de estado.

## 🛠️ Próximos Pasos (v0.27.0)
- **Textos y Números**: Renderizado de texto TTF/ bitmap en pantalla con soporte UTF-8.
- **HUDs y UI**: Sistema de health bars, paneles, menús y elementos de interfaz.
- **Mandos y Joysticks**: Soporte completo de gamepad/joystick vía SDL2.
- **TUI en Línea de Comandos**: Widgets de terminal renderizados vía SDL video driver (estilo Go bubbletea).
- **Carga de Assets Reales**: Sprites PNG, texturas, fuentes TTF para creación de herramientas, toolkits, juegos y apps.

---
**Filosofía**: *Modularidad Extrema, Control Total.* Un motor para ensamblar el futuro del desarrollo híbrido.
