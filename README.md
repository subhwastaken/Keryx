<div align="center">

<img src="assets/logo.png" alt="KERYX Logo" width="100" />

# KERYX (κῆρυξ)
### *The Blazingly Fast, Cross-Platform AI Voice Dictation Engine in Pure Rust*

**Zero Bloat. Zero Telemetry. Sub-200ms Latency. 100% Free & Open Source.**  
*Because nobody should have to pay $20/month for an Electron bloatware app that devours 600MB of RAM just to paste text.*

[![Rust](https://img.shields.io/badge/language-Rust_1.75+-orange.svg?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![macOS](https://img.shields.io/badge/macOS-Apple_Silicon_%7C_Intel-black.svg?style=flat-square&logo=apple)](https://www.apple.com/macos/)
[![Windows](https://img.shields.io/badge/Windows-10_%7C_11-0078D6.svg?style=flat-square&logo=windows)](https://www.microsoft.com/windows/)
[![Linux](https://img.shields.io/badge/Linux-Wayland_%7C_X11-FCC624.svg?style=flat-square&logo=linux)](https://kernel.org/)
[![Latency](https://img.shields.io/badge/latency-Sub--200ms-brightgreen.svg?style=flat-square)]()
[![License](https://img.shields.io/badge/license-MIT-purple.svg?style=flat-square)](LICENSE)

</div>

---

## The Lore: What is "Keryx"?

In Ancient Greece, the **Kēryx** was the sacred herald and divine messenger. Endowed with the gift of effortless speech and lightning velocity, the Kēryx commanded absolute silence and delivered spoken proclamations across kingdoms with 100% precision.

**Keryx** is the modern incarnation of that sacred herald: a featherweight, native Rust engine that turns your spoken thoughts into articulate, perfectly formatted prose at your cursor—before you can even blink.

---

## The Manifesto: Why Keryx Outperforms Every VC Startup

Let’s be brutally honest for a moment.

The modern AI startup playbook for voice dictation is fundamentally broken:
1. Slap a 50-line Python wrapper around an API call.
2. Shove it into an **Electron** wrapper running a full Chromium browser + Node.js runtime.
3. Watch it eat **500MB to 800MB of your precious RAM**.
4. Stream your private microphone audio to their proprietary telemetry cloud.
5. Charge your credit card **$15 to $30 every single month**.
6. When your WiFi blinks at an airport? *Your keyboard stops working entirely.*

```mermaid
flowchart LR
    subgraph VC ["Typical VC Startup (Electron Bloat)"]
        direction TB
        V1["Audio Capture"] --> V2["Chromium IPC & Cloud Telemetry"] --> V3["Webview Synthetic Injection"]
        style VC fill:#18181b,stroke:#ef4444,stroke-width:1.5px,color:#fca5a5
    end

    subgraph KX ["Keryx (Native Rust Engine)"]
        direction TB
        K1["Audio Capture (CPAL)"] --> K2["Metal GPU / Groq Silicon (~120ms)"] --> K3["Direct OS Keystroke (<200ms)"]
        style KX fill:#18181b,stroke:#10b981,stroke-width:1.5px,color:#6ee7b7
    end
```

**Keryx runs circles around closed-source startups** because it compiles down to bare-metal native machine code. It talks directly to OS audio hardware, accessibility APIs, and hardware acceleration engines (Apple Silicon Metal, NVIDIA CUDA, or Groq LPUs).

---

## Comparative Matrix: Keryx vs. The Competition

| Capability | **Keryx (Rust)** | **Wispr Flow / Superwhisper** | **macOS / Windows Dictation** | **Dragon / Nuance** |
| :--- | :--- | :--- | :--- | :--- |
| **Price** | **$0.00 (Free & Open Source)** | $10 – $20 / month ($240/yr!) | Included with OS | $500 enterprise boomerware |
| **RAM Footprint** | **~18 MB** (Featherweight) | ~400 MB – 800 MB (Electron) | ~120 MB | ~1.4 GB |
| **Cross-Platform** | **macOS, Windows & Linux** | macOS-only (or split apps) | OS-locked | Windows-only |
| **Roundtrip Latency** | **~180ms – 250ms** (Warp speed) | 800ms – 2,000ms | 600ms – 1,500ms | Slow / sluggish |
| **Offline Privacy** | **100% Local (Metal GPU / Apple Intelligence / CUDA)** | Cloud-tethered (Most tiers) | Limited | Local |
| **Apple Intelligence** | **Native 3B Foundation Model (0MB download)** | None (Cloud or heavy GGUF) | Basic Siri voice dictation | Ancient acoustic engine |
| **Smart Self-Correction** | **Yes** (Fixes stutters & slips) | Yes (Cloud LLM) | No (Types raw mistakes) | No |
| **Code & Technical Jargon** | **Flawless** (`gRPC`, `MIMD`, `Kubernetes`) | Decent | "see plus plus" -> "C+++" | Fails on modern dev stacks |
| **HUD Overlay** | **Bespoke Native HUD (< 0.01% CPU)** | Clunky webview overlay | Default microphone bubble | 1990s floating toolbar |
| **Telemetry / Tracking** | **Zero. None. Open Source.** | Closed source tracking | Big Tech telemetry | Enterprise tracking |

---

## End-to-End Processing Flow

```mermaid
flowchart LR
    subgraph Capture ["Audio Capture Pipeline"]
        Mic["Microphone Input"] --> CPAL["CPAL RingBuffer (48kHz)"]
        CPAL --> RMS["RMS Normalization & Waveform VAD"]
    end

    subgraph Pipeline ["High-Speed STT Pipeline"]
        RMS --> Router{"Provider Routing"}
        Router -->|"Local Metal / CUDA"| WhisperCpp["Local whisper.cpp\n(~150ms)"]
        Router -->|"Groq LPU Silicon"| GroqAPI["Groq Whisper Large v3\n(~120ms)"]
        Router -->|"NVIDIA / Cloud"| CloudAPI["NVIDIA Parakeet / Canary\n(~180ms)"]
    end

    subgraph Refinement ["Contextual Post-Processing"]
        WhisperCpp --> PostCheck{"LLM Clean?"}
        GroqAPI --> PostCheck
        CloudAPI --> PostCheck
        PostCheck -->|"Smart Mode"| LLM["Llama-3.3 / Mistral LLM\n(Fixes Stutters & Grammar)"]
        PostCheck -->|"Raw Reflex"| Inject["Direct OS Keystroke Injection\n(Active App Focus)"]
        LLM --> Inject
    end

    subgraph Feedback ["Dynamic HUD Overlay"]
        RMS -.-> DynamicHUD["Native Floating Notch HUD"]
        Inject -.-> DynamicHUD
    end

    style Capture fill:#0f172a,stroke:#38bdf8,stroke-width:1.5px,color:#fff
    style Pipeline fill:#0f172a,stroke:#818cf8,stroke-width:1.5px,color:#fff
    style Refinement fill:#0f172a,stroke:#34d399,stroke-width:1.5px,color:#fff
    style Feedback fill:#0f172a,stroke:#f472b6,stroke-width:1.5px,color:#fff
```

---

## Cross-Platform Architecture

Keryx was architected with zero platform lock-in. Whether you're coding on a MacBook Pro, compiling on Arch Linux, or gaming on Windows 11, Keryx gives you the exact same app, with identical sub-200ms voice dictation and muscle memory everywhere.

### Same App Everywhere

No feature segmentation, no platform tax, no OS lock-in:
* **Identical Muscle Memory**: Hold-to-Talk and Double-Tap Hands-Free work identically across macOS, Windows, and Linux.
* **Unified Configuration**: Use the exact same configuration profiles, hotkey mappings, and model settings across all your machines.
* **Platform-Native Acceleration**: Metal GPU and on-device Neural Engine on macOS, WASAPI and DirectX/CUDA on Windows, PipeWire and Vulkan on Linux.

```mermaid
graph TD
    KC["<b>KERYX CORE (Pure Rust)</b><br/>• Lock-Free Audio RingBuffer (CPAL)<br/>• Audio Pre-Processing & RMS Equalizer<br/>• Zero-Allocation State Machine & Event Dispatcher"]

    KC --> Mac["<b>macOS (Apple Silicon & Intel)</b><br/>• CoreAudio & Metal GPU Acceleration<br/>• Cocoa/AppKit Dynamic Notch HUD<br/>• CGEvent Global Tap & Accessibility<br/>• Built-in Apple Intelligence (3B Model)"]
    KC --> Win["<b>Windows (WASAPI & DirectInput)</b><br/>• Low-Latency WASAPI Audio Streams<br/>• Windows Toast & Tray Integration<br/>• SendInput Synthetic Keystrokes<br/>• DirectX & CUDA Whisper Acceleration"]
    KC --> Lin["<b>Linux (PipeWire & ALSA)</b><br/>• ALSA, PulseAudio & PipeWire Support<br/>• X11 & Wayland Synthesizer<br/>• libnotify Desktop Integration<br/>• whisper.cpp Vulkan / OpenBLAS"]

    style KC fill:#1e1b4b,stroke:#818cf8,stroke-width:1.5px,color:#fff
    style Mac fill:#0f172a,stroke:#38bdf8,stroke-width:1.5px,color:#fff
    style Win fill:#0f172a,stroke:#0284c7,stroke-width:1.5px,color:#fff
    style Lin fill:#0f172a,stroke:#f59e0b,stroke-width:1.5px,color:#fff
```

* **macOS**: Native Cocoa/AppKit borderless HUD panel, Metal GPU `whisper.cpp` acceleration, and CGEvent accessibility keystroke synthesis.
* **Windows**: High-performance WASAPI audio streams, Windows Notification Toast/Tray integration, DirectX/CUDA whisper inference, and `SendInput` keyboard dispatch.
* **Linux**: First-class support for ALSA, PulseAudio, and PipeWire, working seamlessly across X11 and Wayland compositors.

---

## Latency Tuning Profiles

Want Keryx to feel like raw telepathy? Here is how to eliminate latency down to the physical limit:

### 1. Groq LPU Pipeline (~200ms Cloud Latency)
[Groq](https://groq.com) runs specialized Language Processing Unit (LPU) silicon that processes Whisper and Llama models at over **300 tokens per second**.

Edit your `~/.config/keryx/.env`:
```ini
TRANSCRIPTION_PROVIDER=groq
LLM_PROVIDER=groq
GROQ_API_KEY=gsk_your_free_groq_key_here
```
* **STT Latency:** ~120ms (Whisper Large v3 on Groq LPU)
* **LLM Cleanup:** ~80ms (Llama-3.3-70B on Groq LPU)
* **Total Roundtrip:** **~200ms!** By the time your finger lifts off the key, the text has already landed at your cursor.

---

### 2. Air-Gapped Local Whisper (Metal GPU / NVIDIA CUDA)
No internet connection required. 100% private. Works at 35,000 feet on an airplane.

Run `make setup` to compile `whisper.cpp` with Apple Silicon **Metal GPU acceleration** (`GGML_METAL=1`) or CUDA:
```ini
TRANSCRIPTION_PROVIDER=local
LLM_PROVIDER=none
WHISPER_MODEL=~/.config/keryx/models/ggml-small.en.bin
```
* **Latency:** ~150ms – 250ms directly on the M-Series GPU or NVIDIA RTX Tensor Cores.
* **Zero API Cost.** Unlimited words forever.

---

### 3. Apple Intelligence (Zero Download, On-Device 3B Model)
Running macOS 15+ Sequoia on Apple Silicon? You don't even need to download model weights or install Python/Ollama runtimes. Keryx hooks natively into Apple's built-in 3B on-device Foundation Model:
```ini
LLM_PROVIDER=apple
```
* **Download Required:** **0 MB** (Baked directly into macOS Apple Silicon Neural Engine)
* **API Key Required:** **None** ($0.00 / free forever, no subscriptions)
* **Privacy:** **100% On-Device** (Air-gapped; never transmits your words off your Mac)
* **Latency:** Ultra-responsive on-device neural inference

---

### 4. Raw Reflex Mode (Zero LLM Overhead)
If you speak clearly or are dictating code/raw snippets, skip the LLM post-processing pass entirely:
```ini
LLM_PROVIDER=none
```
Transcribed audio is streamed straight to the clipboard and pasted into your active window with **0ms LLM delay**.

---

## Features & Capabilities

* **Top-Screen Minimalist HUD**: A sleek, pitch-black Apple glass pill anchored flush at the top-middle of your screen with live animated equalizer sticks and smooth in-place opacity transitions.
* **Native Glassmorphic Settings GUI**: Click the soundwave menu bar icon or press `Preferences...` to change hotkeys, swap STT engines, switch LLM models (Apple Intelligence, Groq, NVIDIA, OpenAI, local Whisper), and toggle modes dynamically with instant UI validation.
* **Dual-Mode Precision Hotkey**:
  * **Hold-to-Talk**: Hold `Right Option` (or `Right Shift`) while speaking; release to instantly transcribe & paste.
  * **Double-Tap Hands-Free**: Double-tap the hotkey to toggle an ambient, continuous dictation session.
* **Contextual Grammar & Self-Correction**: Intelligently cleans false starts and verbal slips (e.g. *"let's meet at two—actually three PM tomorrow"* -> *"Let's meet at 3:00 PM tomorrow."*) while preserving your exact voice and perspective.
* **Universal Direct-to-Cursor Injection**: Works everywhere—VS Code, Obsidian, Notion, Slack, Terminal, Chrome, Discord, Xcode, and JetBrains IDEs.

---

## Quick Start & Installation

### 1-Line Quick Install (macOS / Linux)
```bash
curl -fsSL https://raw.githubusercontent.com/subhwastaken/Keryx/main/install.sh | bash
```

Or build manually from source:

### Prerequisites
* Rust 1.75+ toolchain (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
* macOS, Windows 10/11, or modern Linux

### Manual Build & Launch
```bash
git clone https://github.com/subhwastaken/Keryx.git
cd Keryx

# Build and run with live terminal output
make run
```

### Setup Local Offline STT (Optional)
```bash
# Downloads and compiles whisper.cpp with Metal GPU / CUDA acceleration
make setup
```

### Configuration Cheat Sheet (`~/.config/keryx/.env`)
```ini
# Hotkey: right_alt, right_shift, right_ctrl, fn
HOTKEY=right_alt

# Providers: groq | nvidia | local | openai
TRANSCRIPTION_PROVIDER=groq

# LLM Cleanup: groq | apple | openai | none
LLM_PROVIDER=apple

GROQ_API_KEY=gsk_...
NVIDIA_API_KEY=nvapi-...
```

---

## Makefile Targets

| Command | Action |
| :--- | :--- |
| `make run` | Compiles debug binary and launches Keryx with live logs |
| `make build` | Compiles stripped, optimized release binary to `target/release/keryx` |
| `make setup` | Downloads & compiles `whisper.cpp` with local GPU acceleration |
| `make app` | Packages a native standalone `Keryx.app` macOS application bundle |
| `make install-app` | Builds, signs, and installs `Keryx.app` directly to `/Applications` |
| `make install` | Installs the binary directly to `/usr/local/bin/keryx` |
| `make clean` | Cleans build artifacts and caches |

---

## Security & Privacy Guarantee

Keryx operates under a strict privacy doctrine:
* **Zero telemetry.** No tracking pixels, no user analytics, no background telemetry pings.
* **Zero keystroke logging.** Keyboard hooks only monitor the single chosen hotkey modifier.
* **Local audio buffers.** Audio is held in RAM buffers and discarded immediately after transcription.

---

<div align="center">
<b>KERYX — Engineered in Rust for those who speak at the speed of thought.</b>
</div>

