#!/usr/bin/env bash
set -eo pipefail

# -----------------------------------------------------------------------------
# KERYX (κῆρυξ) — Automated Installer & Updater
# https://github.com/subhwastaken/Keryx
# -----------------------------------------------------------------------------

export PATH="/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"

echo "========================================================"
echo "  KERYX (keryx) — High-Speed AI Voice Dictation Engine"
echo "  Zero Bloat · Zero Telemetry · Sub-200ms Latency"
echo "========================================================"
echo ""

OS="$(uname -s)"
ARCH="$(uname -m)"

echo "[1/4] Detecting environment: $OS ($ARCH)..."

# 1. Dependency: Git
if ! command -v git >/dev/null 2>&1; then
    echo "Error: git is required to install Keryx. Please install git and try again." >&2
    exit 1
fi

# 2. Dependency: macOS Command Line Tools
if [ "$OS" = "Darwin" ]; then
    if ! xcode-select -p >/dev/null 2>&1; then
        echo "Xcode Command Line Tools not detected. Launching installer..."
        xcode-select --install || true
        echo ""
        echo "Please complete the Apple dialog prompt, then re-run this command."
        exit 1
    fi
fi

# 3. Dependency: Rust & Cargo
if ! command -v cargo >/dev/null 2>&1; then
    echo "[2/4] Rust toolchain not found. Installing via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y </dev/null
    if [ -f "$HOME/.cargo/env" ]; then
        # shellcheck source=/dev/null
        source "$HOME/.cargo/env"
    fi
    export PATH="$HOME/.cargo/bin:$PATH"
else
    echo "[2/4] Rust toolchain verified: $(cargo --version | cut -d' ' -f1,2)"
fi

# 4. Clone or update repository
INSTALL_DIR="$HOME/.keryx-repo"
echo "[3/4] Preparing source tree in $INSTALL_DIR..."

if [ -d "$INSTALL_DIR/.git" ]; then
    echo "      Updating existing repository..."
    git -C "$INSTALL_DIR" fetch --depth 1 origin main
    git -C "$INSTALL_DIR" reset --hard origin/main
else
    rm -rf "$INSTALL_DIR"
    echo "      Cloning latest Keryx repository..."
    git clone --depth 1 https://github.com/subhwastaken/Keryx.git "$INSTALL_DIR"
fi

cd "$INSTALL_DIR"

# 5. Initialize config directory if not present
CONFIG_DIR="$HOME/.config/keryx"
mkdir -p "$CONFIG_DIR"
if [ ! -f "$CONFIG_DIR/.env" ] && [ -f "config/.env.example" ]; then
    cp "config/.env.example" "$CONFIG_DIR/.env"
    echo "      Initialized default configuration at $CONFIG_DIR/.env"
fi

# 6. Build and install based on platform
echo "[4/4] Compiling optimized release binary..."

if [ "$OS" = "Darwin" ]; then
    make install-app
    echo ""
    echo "========================================================"
    echo "  [✓] Keryx successfully installed and launched!"
    echo "      Location: /Applications/Keryx.app"
    echo ""
    echo "  Quick Start:"
    echo "  1. Look for the soundwave icon in your macOS menu bar."
    echo "  2. Grant Accessibility permissions when prompted by macOS."
    echo "  3. Hold [Right Option] to speak, release to paste."
    echo "  4. Click the menu bar icon -> Preferences... for settings."
    echo "========================================================"
else
    make build
    TARGET_DIR="$HOME/.local/bin"
    mkdir -p "$TARGET_DIR"
    cp target/release/keryx "$TARGET_DIR/keryx"
    chmod +x "$TARGET_DIR/keryx"
    echo ""
    echo "========================================================"
    echo "  [✓] Keryx successfully compiled and installed!"
    echo "      Binary: $TARGET_DIR/keryx"
    echo ""
    echo "  Quick Start:"
    echo "  1. Ensure $TARGET_DIR is in your PATH."
    echo "  2. Launch Keryx by running: keryx"
    echo "  3. Hold [Right Alt] to speak, release to paste."
    echo "========================================================"
fi
