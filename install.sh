#!/bin/bash

# claudeenv installation script
# https://github.com/HudsonGraeme/claudeenv

set -e

REPO="HudsonGraeme/claudeenv"
INSTALL_DIR="$HOME/.local/bin"

# Determine OS
OS="$(uname -s)"
case "$OS" in
    Linux*)     OS="linux" ;;
    Darwin*)    OS="darwin" ;;
    *)          echo "Unsupported OS: $OS" && exit 1 ;;
esac

# Determine Architecture
ARCH="$(uname -m)"
case "$ARCH" in
    x86_64)   ARCH="x86_64" ;;
    arm64)    ARCH="aarch64" ;;
    aarch64)  ARCH="aarch64" ;;
    *)        echo "Unsupported architecture: $ARCH" && exit 1 ;;
esac

# Map to Rust target triples
if [ "$OS" = "linux" ]; then
    TARGET="${ARCH}-unknown-linux-gnu"
elif [ "$OS" = "darwin" ]; then
    TARGET="${ARCH}-apple-darwin"
fi

echo "Detected OS: $OS (${ARCH})"
echo "Target: $TARGET"

# Get latest release from GitHub API
echo "Fetching latest release information..."
LATEST_RELEASE_JSON=$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest")
DOWNLOAD_URL=$(echo "$LATEST_RELEASE_JSON" | grep -o 'https://github.com/HudsonGraeme/claudeenv/releases/download/[^"]*' | grep "claudeenv-${TARGET}.tar.gz" | head -n 1)

if [ -z "$DOWNLOAD_URL" ]; then
    echo "Error: Could not find a binary for target ${TARGET} in the latest release."
    echo ""
    echo "API Response for debugging:"
    echo "$LATEST_RELEASE_JSON" | grep -o '"browser_download_url": "[^"]*"'
    exit 1
fi

echo "Downloading $DOWNLOAD_URL..."

# Create temp directory
TMP_DIR=$(mktemp -d "/tmp/claudeenv-install.XXXXXX")
cd "$TMP_DIR"

# Download and extract
curl -fsSL -o "claudeenv.tar.gz" "$DOWNLOAD_URL"
tar -xzf "claudeenv.tar.gz"

# Install binary
mkdir -p "$INSTALL_DIR"
cp "claudeenv-${TARGET}/claudeenv" "$INSTALL_DIR/"
chmod +x "$INSTALL_DIR/claudeenv"

# Cleanup
rm -rf "$TMP_DIR"

echo ""
echo "================================================="
echo "claudeenv was installed successfully to $INSTALL_DIR/claudeenv"

if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    echo "================================================="
    echo "Adding $INSTALL_DIR to your PATH..."

    CURRENT_SHELL=$(basename "$SHELL")

    if [ "$CURRENT_SHELL" = "bash" ]; then
        if [ -f "$HOME/.bashrc" ]; then
            echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$HOME/.bashrc"
            echo "Added to ~/.bashrc"
        else
            echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$HOME/.bash_profile"
            echo "Added to ~/.bash_profile"
        fi
        echo "Please restart your terminal or run: source ~/.bashrc"
    elif [ "$CURRENT_SHELL" = "zsh" ]; then
        echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$HOME/.zshrc"
        echo "Added to ~/.zshrc"
        echo "Please restart your terminal or run: source ~/.zshrc"
    elif [ "$CURRENT_SHELL" = "fish" ]; then
        mkdir -p "$HOME/.config/fish"
        echo 'set -gx PATH "$HOME/.local/bin" $PATH' >> "$HOME/.config/fish/config.fish"
        echo "Added to ~/.config/fish/config.fish"
        echo "Please restart your terminal or run: source ~/.config/fish/config.fish"
    else
        echo "WARNING: Could not automatically detect your shell configuration file ($CURRENT_SHELL)."
        echo "Please manually add the following line to your shell profile:"
        echo "export PATH=\"\$HOME/.local/bin:\$PATH\""
    fi
    echo "================================================="
else
    echo "You can now run 'claudeenv help' indicating success!"
    echo "================================================="
fi
