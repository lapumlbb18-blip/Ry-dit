// test_audio_min.rs — Test mínimo de audio en Termux
// cargo run --bin test_audio_min --release

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};

#[link(name = "SDL2")]
extern "C" {
    fn SDL_Init(flags: u32) -> c_int;
    fn SDL_GetError() -> *const c_char;
    fn SDL_Quit();
}

#[link(name = "SDL2_mixer")]
extern "C" {
    fn Mix_Init(flags: c_int) -> c_int;
    fn Mix_OpenAudio(frequency: c_int, format: u16, channels: c_int, chunksize: c_int) -> c_int;
    fn Mix_CloseAudio();
    fn Mix_Quit();
    fn Mix_LoadWAV(file: *const c_char) -> *mut c_void;
    fn Mix_PlayChannel(channel: c_int, chunk: *mut c_void, loops: c_int) -> c_int;
    fn Mix_Volume(channel: c_int, volume: c_int) -> c_int;
    fn Mix_HaltChannel(channel: c_int);
}

const SDL_INIT_AUDIO: u32 = 0x00000010;

fn main() {
    println!("=== Test Audio Mínimo ===");

    // 1. SDL_Init
    println!("\n[1] SDL_Init(SDL_INIT_AUDIO)...");
    let r = unsafe { SDL_Init(SDL_INIT_AUDIO) };
    if r != 0 {
        let err = unsafe { std::ffi::CStr::from_ptr(SDL_GetError()) };
        println!("  ❌ FAIL: {} (code: {})", err.to_string_lossy(), r);
    } else {
        println!("  ✅ OK");
    }

    // 2. Mix_Init
    println!("\n[2] Mix_Init(0)...");
    let r = unsafe { Mix_Init(0) };
    println!("  result: {} (0 = sin codecs, OK para WAV)", r);

    // 3. Mix_OpenAudio
    println!("\n[3] Mix_OpenAudio(44100, S16, 2, 1024)...");
    let r = unsafe { Mix_OpenAudio(44100, 0x8010, 2, 1024) };
    if r != 0 {
        let err = unsafe { std::ffi::CStr::from_ptr(SDL_GetError()) };
        println!("  ❌ FAIL: {} (code: {})", err.to_string_lossy(), r);

        // 4. Probar otros formatos
        println!("\n[4] Probando otros formatos...");
        let formats: [(u32, &str); 4] = [
            (0x8010, "S16LSB"),
            (0x8020, "S32LSB"),
            (0x0008, "U8"),
            (0x8010, "S16SYS"),
        ];
        for (fmt, name) in formats {
            unsafe { Mix_CloseAudio(); }
            let r = unsafe { Mix_OpenAudio(22050, fmt as u16, 1, 512) };
            if r == 0 {
                println!("  ✅ {} funciona (22050, mono, 512)", name);
                unsafe { Mix_CloseAudio(); }
                break;
            } else {
                let err = unsafe { std::ffi::CStr::from_ptr(SDL_GetError()) };
                println!("  ❌ {} falló: {}", name, err.to_string_lossy());
            }
        }
    } else {
        println!("  ✅ OK");
    }

    // 5. Generar y reproducir WAV de prueba
    println!("\n[5] Generando WAV de prueba (440Hz, 2s)...");
    let wav_path = "/data/data/com.termux/files/usr/tmp/test_beep.wav";
    {
        use std::io::Write;
        let sr = 22050u32;
        let dur = 2.0f32;
        let ns = (sr as f32 * dur) as usize;
        let mut data = Vec::with_capacity(ns * 2);
        for i in 0..ns {
            let t = i as f32 / sr as f32;
            let env = if t < 0.05 { t / 0.05 } else if t > dur - 0.05 { (dur - t) / 0.05 } else { 1.0 };
            let s = (440.0 * t * 2.0 * std::f32::consts::PI).sin() * env * 0.5;
            let s16 = (s * 32767.0) as i16;
            data.extend_from_slice(&s16.to_le_bytes());
        }
        let ds = data.len() as u32;
        let fs = 36 + ds;
        if let Ok(mut f) = std::fs::File::create(wav_path) {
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
            println!("  ✅ WAV creado: {}", wav_path);
        }
    }

    // 6. Cargar y reproducir
    println!("\n[6] Mix_LoadWAV...");
    let c_path = CString::new(wav_path).unwrap();
    let chunk = unsafe { Mix_LoadWAV(c_path.as_ptr()) };
    if chunk.is_null() {
        let err = unsafe { std::ffi::CStr::from_ptr(SDL_GetError()) };
        println!("  ❌ FAIL: {}", err.to_string_lossy());
    } else {
        println!("  ✅ WAV cargado");
        unsafe { Mix_Volume(0, 128); }
        let ch = unsafe { Mix_PlayChannel(0, chunk, 0) };
        println!("  🎵 Reproduciendo en canal {}...", ch);
        println!("  ⏳ Esperando 3 segundos...");
        std::thread::sleep(std::time::Duration::from_secs(3));
        unsafe { Mix_HaltChannel(0); }
        println!("  ✅ Listo");
    }

    // Cleanup
    unsafe {
        Mix_CloseAudio();
        Mix_Quit();
        SDL_Quit();
    }
    println!("\n=== Test completado ===");
}
