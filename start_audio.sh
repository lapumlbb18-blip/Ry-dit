#!/bin/bash
# start_audio.sh — Iniciar PulseAudio + test audio para Ry-Dit

echo "=== Configurando audio para Ry-Dit ==="

# Matar PulseAudio anterior si existe
pulseaudio --kill 2>/dev/null
sleep 0.5

# Iniciar PulseAudio
pulseaudio --start --exit-idle-time=-1
sleep 1

# Verificar
if pulseaudio --check; then
    echo "✅ PulseAudio corriendo"
    pactl info 2>/dev/null | grep "Server Name"
    pactl list sinks short 2>/dev/null
else
    echo "❌ PulseAudio no inició"
fi

echo ""
echo "Variables de entorno:"
echo "  SDL_AUDIODRIVER=$SDL_AUDIODRIVER"
echo ""

# Test rápido
echo "=== Test de audio ==="
cd ~/Ry-dit
./target/release/test_audio_min

echo ""
echo "=== Listo para jugar ==="
echo "Ejecuta: ./target/release/demo_war_spacio_v2"
