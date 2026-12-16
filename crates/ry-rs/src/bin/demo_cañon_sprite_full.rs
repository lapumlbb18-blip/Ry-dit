//! demo_cañon_sprite_full.rs — Versión 2: cañón sprite jugable.
//!
//! Misma metodología que `demo_cañon_sprite.rs` (carga) pero con la
//! funcionalidad ya probada de `demo_war_spacio_v2` y `demo_input_gracia`:
//!   - 3 PNG de visha/ dibujados con `DrawTexturePro` sobre SDL2+RLGL.
//!   - Audio procedural con `AudioMixer` (disparo, impacto, ambiente).
//!   - `InputManager` con ventana de gracia de 150 ms para Termux-X11/Android.
//!
//! Controles:
//!   A/D o ←/→ = mover cañón | SPACE o toque = disparar
//!   P = pausa | R = reiniciar | M = música | ESC = salir
//!
//! Uso:
//!   SDL_VIDEODRIVER=offscreen RYDIT_DEMO_FRAMES=120 \
//!     cargo run -p ry-rs --release --bin demo_cañon_sprite_full

use events_ry::{InputEvent, InputManager, Key};
use raylib::ffi::{Color as FfiColor, DrawTexturePro, Rectangle, Vector2};
use ry_gfx::audio_mixer::AudioMixer;
use ry_gfx::backend_sdl2::Sdl2Backend;
use ry_gfx::Assets;
use sdl2::pixels::Color;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const W: i32 = 900;
const H: i32 = 600;
const GRACE_MS: u64 = 150;
const STEP: f32 = 280.0;
const BULLET_SPEED: f32 = 520.0;

const ASSETS: [(&str, &str); 3] = [
    ("torreta", "Vertical Cannon Turret.png"),
    ("proyectil", "Crate Projectile Sprite.png"),
    ("enemigo", "Picsart_25-10-25_13-59-16-500.png"),
];

struct Sprite {
    #[allow(dead_code)]
    id: &'static str,
    #[allow(dead_code)]
    path: String,
    tex: raylib::prelude::Texture2D,
}

struct Bullet {
    x: f32,
    y: f32,
    vx: f32,
    alive: bool,
}

struct Enemy {
    x: f32,
    y: f32,
    vx: f32,
    hp: u8,
}

fn visha_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("RYDIT_VISHA_DIR") {
        return PathBuf::from(dir);
    }
    for candidate in [
        "/storage/emulated/0/visha",
        "/sdcard/shared/visha",
        "/storage/shared/visha",
        "assets/visha",
    ] {
        let path = PathBuf::from(candidate);
        if path.is_dir() {
            return path;
        }
    }
    PathBuf::from("/storage/emulated/0/visha")
}

fn load_sprites() -> Result<Vec<Sprite>, String> {
    let dir = visha_dir();
    let mut sprites = Vec::with_capacity(ASSETS.len());
    for (id, file) in ASSETS {
        let path = dir.join(file);
        if !path.exists() {
            return Err(format!(
                "Asset '{}' no encontrado en '{}' (define RYDIT_VISHA_DIR)",
                file,
                dir.display()
            ));
        }
        let tex = Assets::load_texture_from_path(path.to_str().unwrap_or(file))
            .map_err(|e| format!("No se pudo cargar '{}': {}", path.display(), e))?;
        let raw = *tex.as_ref();
        println!(
            "[ASSETS] {:<10} id={} {}x{}",
            id, raw.id, raw.width, raw.height
        );
        sprites.push(Sprite {
            id,
            path: path.to_string_lossy().into_owned(),
            tex,
        });
    }
    Ok(sprites)
}

fn draw_sprite(sprite: &Sprite, x: f32, y: f32, w: f32, h: f32) {
    let raw = *sprite.tex.as_ref();
    unsafe {
        DrawTexturePro(
            raw,
            Rectangle {
                x: 0.0,
                y: 0.0,
                width: raw.width as f32,
                height: raw.height as f32,
            },
            Rectangle {
                x,
                y,
                width: w,
                height: h,
            },
            Vector2 { x: 0.0, y: 0.0 },
            0.0,
            FfiColor {
                r: 255,
                g: 255,
                b: 255,
                a: 255,
            },
        );
    }
}

/// WAV procedural (mismo patrón que demo_war_spacio_v2, sin assets de audio).
fn gen_wav(path: &str, freq: f32, dur: f32, kind: &str) {
    use std::io::Write;
    let sr = 22_050u32;
    let ns = (sr as f32 * dur) as usize;
    let mut data = Vec::with_capacity(ns * 2);
    for i in 0..ns {
        let t = i as f32 / sr as f32;
        let noise = ((i as u32 * 1_103_515_245) >> 16) as f32 / 2048.0 - 1.0;
        let sample = match kind {
            "shoot" => {
                let env = (-t * 24.0).exp();
                (freq * t * std::f32::consts::TAU).sin() * env * 0.45
            }
            "hit" => {
                let env = (-t * 8.0).exp();
                (noise * 0.7 + (freq * t * std::f32::consts::TAU).sin() * 0.3) * env * 0.5
            }
            _ => {
                let fade = if t < 0.1 {
                    t / 0.1
                } else if t > dur - 0.1 {
                    (dur - t) / 0.1
                } else {
                    1.0
                };
                ((freq * t * std::f32::consts::TAU).sin() * 0.12
                    + (freq * 1.5 * t * std::f32::consts::TAU).sin() * 0.08)
                    * fade
            }
        };
        let s16 = (sample * 32_767.0).clamp(-32_768.0, 32_767.0) as i16;
        data.extend_from_slice(&s16.to_le_bytes());
    }
    if let Ok(mut f) = std::fs::File::create(path) {
        let ds = data.len() as u32;
        let fs = 36 + ds;
        let _ = f.write_all(b"RIFF");
        let _ = f.write_all(&fs.to_le_bytes());
        let _ = f.write_all(b"WAVEfmt ");
        let _ = f.write_all(&16u32.to_le_bytes());
        let _ = f.write_all(&1u16.to_le_bytes());
        let _ = f.write_all(&1u16.to_le_bytes());
        let _ = f.write_all(&sr.to_le_bytes());
        let _ = f.write_all(&(sr * 2).to_le_bytes());
        let _ = f.write_all(&2u16.to_le_bytes());
        let _ = f.write_all(&16u16.to_le_bytes());
        let _ = f.write_all(b"data");
        let _ = f.write_all(&ds.to_le_bytes());
        let _ = f.write_all(&data);
    }
}

fn ensure_pulseaudio() {
    use std::process::Command;
    if let Ok(status) = Command::new("pulseaudio").arg("--check").status() {
        if status.success() {
            return;
        }
    }
    let _ = Command::new("pulseaudio")
        .args(["--start", "--exit-idle-time=-1", "--daemonize=yes"])
        .status();
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(100));
        if let Ok(status) = Command::new("pulseaudio").arg("--check").status() {
            if status.success() {
                println!("[AUDIO] PulseAudio listo");
                return;
            }
        }
    }
    eprintln!("[AUDIO] PulseAudio no inició; el juego sigue sin sonido");
}

fn spawn_enemies(seed: &mut u64) -> Vec<Enemy> {
    let mut enemies = Vec::with_capacity(6);
    for i in 0..6 {
        *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let x = 80.0 + i as f32 * 130.0 + ((*seed >> 32) % 60) as f32;
        enemies.push(Enemy {
            x,
            y: 90.0 + (i % 2) as f32 * 70.0,
            vx: 55.0 + (i % 3) as f32 * 15.0,
            hp: 2,
        });
    }
    enemies
}

fn reset_bullets() -> Vec<Bullet> {
    Vec::new()
}

fn main() -> Result<(), String> {
    println!("=== Ry-Dit | Cañón Sprite (jugable: audio + gracia) ===");
    println!("A/D o ←/→ mover | SPACE/tocar disparar | P pausa | R reiniciar | M música | ESC salir");
    println!("Gracia de input: {} ms\n", GRACE_MS);

    if std::env::var("RYDIT_NO_AUDIO").is_err() {
        ensure_pulseaudio();
    }

    let mut backend = Sdl2Backend::new("Ry-Dit | Cañón Sprite", W, H)?;
    let sprites = load_sprites()?;

    let mut input = InputManager::new();
    input.input_state_mut().set_grace_ms(GRACE_MS);

    // Audio (opcional: si no hay dispositivo, el juego continúa).
    let audio_dir = std::env::temp_dir().join("rydit_canon_audio");
    let _ = std::fs::create_dir_all(&audio_dir);
    let shoot_wav = audio_dir.join("shoot.wav");
    let hit_wav = audio_dir.join("hit.wav");
    let ambient_wav = audio_dir.join("ambient.wav");
    let mut mixer = if std::env::var("RYDIT_NO_AUDIO").is_ok() {
        println!("[AUDIO] Desactivado por RYDIT_NO_AUDIO");
        None
    } else {
        gen_wav(shoot_wav.to_str().unwrap(), 180.0, 0.12, "shoot");
        gen_wav(hit_wav.to_str().unwrap(), 90.0, 0.20, "hit");
        gen_wav(ambient_wav.to_str().unwrap(), 65.0, 4.0, "ambient");
        match AudioMixer::new() {
            Ok(mut m) => {
                let _ = m.load_sound("shoot", shoot_wav.to_str().unwrap());
                let _ = m.load_sound("hit", hit_wav.to_str().unwrap());
                let _ = m.load_music(ambient_wav.to_str().unwrap());
                m.play_music(-1);
                println!("[AUDIO] Mixer listo (shoot + hit + ambiente)");
                Some(m)
            }
            Err(e) => {
                eprintln!("[AUDIO] No disponible: {} — modo sin sonido", e);
                None
            }
        }
    };

    let max_frames: u64 = std::env::var("RYDIT_DEMO_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut px = W as f32 / 2.0 - 38.0;
    let mut bullets = reset_bullets();
    let mut seed = 0x1234_5678u64;
    let mut enemies = spawn_enemies(&mut seed);
    let mut score = 0u32;
    let mut hits = 0u32;
    let mut shots = 0u32;
    let mut cooldown = 0u32;
    let mut paused = false;
    let mut touch_x: Option<f32> = None;
    let mut last_fire = Instant::now();
    let mut last = Instant::now();
    let mut frame = 0u64;
    let mut fps = 60.0f32;
    let mut fps_mark = Instant::now();
    let mut fps_frames = 0u32;

    'game: loop {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.05);
        last = now;
        frame += 1;
        fps_frames += 1;
        if now.duration_since(fps_mark) >= Duration::from_millis(500) {
            fps = fps_frames as f32 / now.duration_since(fps_mark).as_secs_f32();
            fps_frames = 0;
            fps_mark = now;
        }

        // === Input unificado (SDL2 -> events-ry, con gracia) ===
        backend.actualizar_input_unificado(&mut input);
        for event in input.poll_events() {
            match event {
                InputEvent::WindowCloseRequested | InputEvent::KeyPressed { key: Key::Escape } => {
                    break 'game;
                }
                InputEvent::KeyPressed { key: Key::P } => paused = !paused,
                InputEvent::KeyPressed { key: Key::R } => {
                    px = W as f32 / 2.0 - 38.0;
                    bullets = reset_bullets();
                    enemies = spawn_enemies(&mut seed);
                    score = 0;
                    hits = 0;
                    shots = 0;
                    paused = false;
                }
                InputEvent::KeyPressed { key: Key::M } => {
                    if let Some(ref mut m) = mixer {
                        if m.is_music_playing() {
                            m.stop_music();
                        } else {
                            m.play_music(-1);
                        }
                    }
                }
                InputEvent::KeyPressed { key: Key::Space } => {
                    if !paused && cooldown == 0 && last_fire.elapsed() >= Duration::from_millis(120) {
                        bullets.push(Bullet {
                            x: px + 38.0,
                            y: H as f32 - 90.0,
                            vx: 0.0,
                            alive: true,
                        });
                        shots += 1;
                        cooldown = 8;
                        last_fire = Instant::now();
                        if let Some(ref m) = mixer {
                            m.play_sound("shoot");
                        }
                    }
                }
                InputEvent::MousePressed { x, .. } | InputEvent::TouchDown { x, .. } => {
                    touch_x = Some(x as f32);
                    if !paused && cooldown == 0 {
                        bullets.push(Bullet {
                            x: px + 38.0,
                            y: H as f32 - 90.0,
                            vx: ((x as f32) - (px + 38.0)) * 0.6,
                            alive: true,
                        });
                        shots += 1;
                        cooldown = 8;
                        if let Some(ref m) = mixer {
                            m.play_sound("shoot");
                        }
                    }
                }
                InputEvent::TouchMotion { x, .. } => touch_x = Some(x as f32),
                InputEvent::TouchUp { .. } => touch_x = None,
                _ => {}
            }
        }
        if cooldown > 0 {
            cooldown -= 1;
        }

        if !paused {
            // Movimiento con gracia de 150 ms (teclado Android sin KeyRepeat).
            let step = STEP * dt;
            let left = input.is_key_down(Key::A) || input.is_key_down(Key::Left);
            let right = input.is_key_down(Key::D) || input.is_key_down(Key::Right);
            if left {
                px -= step;
            }
            if right {
                px += step;
            }
            if let Some(tx) = touch_x {
                px += (tx - 38.0 - px) * 8.0 * dt;
            }
            px = px.clamp(20.0, (W - 108) as f32);

            for b in bullets.iter_mut() {
                if b.alive {
                    b.y -= BULLET_SPEED * dt;
                    b.x += b.vx * dt;
                    if b.y < 40.0 || b.x < 10.0 || b.x > (W - 10) as f32 {
                        b.alive = false;
                    }
                }
            }

            for e in enemies.iter_mut() {
                e.x += e.vx * dt;
                if e.x < 30.0 || e.x > (W - 94) as f32 {
                    e.vx = -e.vx;
                    e.x = e.x.clamp(30.0, (W - 94) as f32);
                }
            }

            // Colisión bala / sprite enemigo
            for b in bullets.iter_mut() {
                if !b.alive {
                    continue;
                }
                for e in enemies.iter_mut() {
                    if b.x + 14.0 > e.x && b.x < e.x + 64.0 && b.y < e.y + 64.0 && b.y + 16.0 > e.y {
                        b.alive = false;
                        e.hp -= 1;
                        if e.hp == 0 {
                            score += 10;
                            hits += 1;
                            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                            e.x = 40.0 + ((seed >> 32) % (W as u64 - 120)) as f32;
                            e.hp = 2;
                            if let Some(ref m) = mixer {
                                m.play_sound("hit");
                            }
                        }
                        break;
                    }
                }
            }
            bullets.retain(|b| b.alive);
        }

        // === Render ===
        backend.set_draw_color(Color::RGB(10, 12, 22));
        backend.clear();

        backend.set_draw_color(Color::RGBA(255, 255, 255, 12));
        for x in (0..W).step_by(60) {
            backend.draw_line((x, 0), (x, H));
        }
        for y in (0..H).step_by(60) {
            backend.draw_line((0, y), (W, y));
        }

        for e in &enemies {
            draw_sprite(&sprites[2], e.x, e.y, 64.0, 64.0);
        }
        for b in &bullets {
            draw_sprite(&sprites[1], b.x - 14.0, b.y, 28.0, 16.0);
        }
        draw_sprite(&sprites[0], px, H as f32 - 96.0, 76.0, 60.0);

        backend.set_draw_color(Color::RGBA(8, 10, 18, 210));
        let _ = backend.fill_rect(sdl2::rect::Rect::new(12, 12, 430, 96));
        backend.set_draw_color(Color::RGB(120, 200, 255));
        backend.draw_text_old(
            &format!(
                "Cañón Sprite | score {} | hits {} | shots {}",
                score, hits, shots
            ),
            22,
            22,
            18,
            120,
            200,
            255,
        );
        backend.draw_text_old(
            &format!(
                "FPS {:.0} | A/D gracia {}ms | {} | audio {}",
                fps,
                GRACE_MS,
                if paused { "PAUSA" } else { "JUGANDO" },
                if mixer.is_some() { "ON" } else { "OFF" }
            ),
            22,
            50,
            16,
            190,
            220,
            235,
        );
        backend.draw_text_old("SPACE/tocar=disparar  P=pausa  R=reiniciar  ESC=salir", 22, 76, 15, 150, 165, 185);

        backend.present();
        std::thread::sleep(Duration::from_millis(1));

        if max_frames > 0 && frame >= max_frames {
            println!(
                "SELF-CHECK: OK | frames={} score={} hits={} shots={}",
                frame, score, hits, shots
            );
            break;
        }
    }

    println!("Demo finalizado. Frames: {} | Score: {}", frame, score);
    Ok(())
}
