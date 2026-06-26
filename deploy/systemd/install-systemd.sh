#!/bin/bash
set -e

BINARY_PATH="${1:-./target/release/biotekengine}"
USER_NAME="biotekengine"
DATA_DIR="/var/lib/biotekengine"
CONFIG_DIR="/etc/biotekengine"
LOG_DIR="/var/lib/biotekengine/logs"

if [ "$EUID" -ne 0 ]; then
    echo "Please run as root: sudo $0"
    exit 1
fi

echo "=== BIOTEKENGINE Systemd Installation ==="

if ! id "$USER_NAME" &>/dev/null; then
    useradd -r -s /bin/false -d "$DATA_DIR" -M "$USER_NAME"
fi

mkdir -p "$DATA_DIR"/{data,vault,cortex,search,backups,snapshots,logs}
mkdir -p "$CONFIG_DIR"
mkdir -p /usr/local/bin
mkdir -p /usr/share/biotekengine/gui

cp "$BINARY_PATH" /usr/local/bin/biotekengine
chmod 755 /usr/local/bin/biotekengine
chown root:root /usr/local/bin/biotekengine

if [ -f config/biotekengine.toml ]; then
    cp config/biotekengine.toml "$CONFIG_DIR/"
    chmod 644 "$CONFIG_DIR/biotekengine.toml"
fi

if [ -d gui ]; then
    cp -r gui/* /usr/share/biotekengine/gui/
    chown -R "$USER_NAME:$USER_NAME" /usr/share/biotekengine/gui
fi

chown -R "$USER_NAME:$USER_NAME" "$DATA_DIR"
chmod 700 "$DATA_DIR"/{vault,cortex,search,backups,snapshots}
chmod 755 "$DATA_DIR"/data "$DATA_DIR"/logs

cp deploy/systemd/biotekengine.service /etc/systemd/system/
chmod 644 /etc/systemd/system/biotekengine.service

cp deploy/systemd/logrotate.conf /etc/logrotate.d/biotekengine
chmod 644 /etc/logrotate.d/biotekengine

systemctl daemon-reload

echo ""
echo "=== Installation Complete ==="
echo "Start:   sudo systemctl start biotekengine"
echo "Enable:  sudo systemctl enable biotekengine"
echo "Status:  sudo systemctl status biotekengine"
echo "Logs:    sudo journalctl -u biotekengine -f"
echo ""
echo "GUI:     Open gui/aethermind.html in browser"
echo "Metrics: curl http://localhost:9090/metrics"
echo "Health:  curl http://localhost:9090/health"
