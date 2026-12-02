#!/usr/bin/env python3
"""A minimal fake greetd for the Xvfb tests.

Listens on a Unix socket (the path is the first argument) and speaks the
greetd IPC framing: a native-endian u32 length, then JSON. The password
"right" signs in; anything else is an auth error. Every request is logged
to the second argument, one JSON line each, with the response replaced by
its length so no password lands in a log.
"""
import json
import os
import socket
import struct
import sys

path, log = sys.argv[1], sys.argv[2]
try:
    os.unlink(path)
except FileNotFoundError:
    pass
server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
server.bind(path)
server.listen(4)


def recv(conn):
    head = conn.recv(4, socket.MSG_WAITALL)
    if len(head) < 4:
        return None
    (n,) = struct.unpack("=I", head)
    return json.loads(conn.recv(n, socket.MSG_WAITALL))


def send(conn, value):
    data = json.dumps(value).encode()
    conn.sendall(struct.pack("=I", len(data)) + data)


def note(entry):
    with open(log, "a") as f:
        f.write(json.dumps(entry) + "\n")


while True:
    conn, _ = server.accept()
    note({"type": "connect"})
    password_ok = False
    while True:
        req = recv(conn)
        if req is None:
            break
        shown = dict(req)
        if "response" in shown:
            password_ok = shown["response"] == "right"
            shown["response"] = len(shown["response"] or "")
        note(shown)
        kind = req.get("type")
        if kind == "create_session":
            send(conn, {"type": "auth_message", "auth_message_type": "secret",
                        "auth_message": "Password: "})
        elif kind == "post_auth_message_response":
            if password_ok:
                send(conn, {"type": "success"})
            else:
                send(conn, {"type": "error", "error_type": "auth_error",
                            "description": "Authentication failed"})
        elif kind in ("start_session", "cancel_session"):
            send(conn, {"type": "success"})
    conn.close()
