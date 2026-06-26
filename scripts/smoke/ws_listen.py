#!/usr/bin/env python3
"""Stdlib WebSocket client — send optional command, wait for audit_report_ready."""

from __future__ import annotations

import base64
import json
import os
import select
import socket
import struct
import sys
import time

HOST = os.environ.get("WS_HOST", "127.0.0.1")
PORT = int(os.environ.get("WS_PORT", "8765"))
TIMEOUT = float(os.environ.get("WS_TIMEOUT", "60"))
EVENT = os.environ.get("WS_EVENT", "audit_report_ready")
SEND = os.environ.get("WS_SEND", "")


def ws_handshake(sock: socket.socket, host: str, port: int) -> None:
    key = base64.b64encode(os.urandom(16)).decode()
    req = (
        f"GET / HTTP/1.1\r\n"
        f"Host: {host}:{port}\r\n"
        f"Upgrade: websocket\r\n"
        f"Connection: Upgrade\r\n"
        f"Sec-WebSocket-Key: {key}\r\n"
        f"Sec-WebSocket-Version: 13\r\n"
        f"\r\n"
    )
    sock.sendall(req.encode())
    resp = sock.recv(4096)
    if b"101" not in resp:
        raise RuntimeError(f"WS handshake failed: {resp[:200]!r}")


def send_text(sock: socket.socket, text: str) -> None:
    payload = text.encode("utf-8")
    mask = os.urandom(4)
    masked = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
    header = bytearray()
    header.append(0x81)
    length = len(payload)
    if length < 126:
        header.append(0x80 | length)
    elif length < 65536:
        header.append(0x80 | 126)
        header.extend(struct.pack(">H", length))
    else:
        header.append(0x80 | 127)
        header.extend(struct.pack(">Q", length))
    header.extend(mask)
    sock.sendall(bytes(header) + masked)


def recv_frame(sock: socket.socket) -> str | None:
    hdr = sock.recv(2)
    if len(hdr) < 2:
        return None
    b1, b2 = hdr[0], hdr[1]
    masked = bool(b2 & 0x80)
    length = b2 & 0x7F
    if length == 126:
        length = struct.unpack(">H", sock.recv(2))[0]
    elif length == 127:
        length = struct.unpack(">Q", sock.recv(8))[0]
    mask = sock.recv(4) if masked else b""
    payload = b""
    while len(payload) < length:
        chunk = sock.recv(length - len(payload))
        if not chunk:
            break
        payload += chunk
    if masked:
        payload = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
    if b1 & 0x0F == 0x8:
        return None
    return payload.decode("utf-8", errors="replace")


def main() -> int:
    deadline = time.time() + TIMEOUT
    sock = socket.create_connection((HOST, PORT), timeout=10)
    try:
        ws_handshake(sock, HOST, PORT)
    except Exception as exc:
        print(f"handshake error: {exc}", file=sys.stderr)
        return 2

    if SEND:
        try:
            json.loads(SEND)
        except json.JSONDecodeError as exc:
            print(f"WS_SEND invalid JSON: {exc}", file=sys.stderr)
            return 2
        send_text(sock, SEND)
        time.sleep(0.5)

    sock.setblocking(False)

    while time.time() < deadline:
        wait = max(0.0, deadline - time.time())
        r, _, _ = select.select([sock], [], [], wait)
        if not r:
            break
        try:
            msg = recv_frame(sock)
        except (BlockingIOError, InterruptedError):
            continue
        except OSError as exc:
            print(f"recv error: {exc}", file=sys.stderr)
            return 2
        if not msg:
            continue
        if EVENT in msg:
            print(msg[:500])
            return 0

    print(f"timeout: no {EVENT} within {TIMEOUT}s", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
