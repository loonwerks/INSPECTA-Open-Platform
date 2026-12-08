#!/usr/bin/env python3
"""Run QEMU with a UDP relay between its guest and the host ground station."""

import argparse
import selectors
import socket
import subprocess
from pathlib import Path

MAVLINK_PORT = 14550


def default_gateways():
    """Read IPv4 default gateways in the Linux container's network namespace."""
    for line in Path("/proc/net/route").read_text().splitlines()[1:]:
        _, destination, gateway, flags, *_ = line.split()
        if destination == "00000000" and int(flags, 16) & 3 == 3:
            yield socket.inet_ntoa(bytes.fromhex(gateway)[::-1])


def relay(qemu, guest_socket, host_socket, host_peer, reply_peers):
    guest_peer = None
    with selectors.DefaultSelector() as selector:
        selector.register(guest_socket, selectors.EVENT_READ)
        selector.register(host_socket, selectors.EVENT_READ)
        while qemu.poll() is None:
            for key, _ in selector.select(timeout=0.25):
                try:
                    if key.fileobj is guest_socket:
                        payload, guest_peer = guest_socket.recvfrom(65535)
                        host_socket.sendto(payload, host_peer)
                    else:
                        payload, sender = host_socket.recvfrom(65535)
                        if guest_peer is not None and sender in reply_peers:
                            guest_socket.sendto(payload, guest_peer)
                except ConnectionRefusedError:
                    # The ground station may start after QEMU.
                    continue


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("host", help="Host running the ground station")
    parser.add_argument("qemu", nargs=argparse.REMAINDER, help="QEMU command and arguments")
    args = parser.parse_args()
    if not args.qemu:
        parser.error("missing QEMU command")

    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as guest_socket, \
            socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as host_socket:
        try:
            guest_socket.bind(("127.0.0.1", MAVLINK_PORT))
            host_peer = (socket.gethostbyname(args.host), MAVLINK_PORT)
            host_socket.bind(("0.0.0.0", 0))
            reply_peers = {host_peer}
            if args.host == "host.docker.internal":
                # A wildcard host listener may reply from the Compose bridge
                # gateway rather than the address that received telemetry.
                reply_peers.update((ip, MAVLINK_PORT) for ip in default_gateways())
        except OSError as error:
            parser.exit(1, f"MAVLink relay setup failed: {error}\n")
        print(f"MAVLink relay forwarding to {args.host}:{MAVLINK_PORT}", flush=True)
        with subprocess.Popen(args.qemu) as qemu:
            try:
                relay(qemu, guest_socket, host_socket, host_peer, reply_peers)
                return qemu.returncode
            finally:
                if qemu.poll() is None:
                    qemu.terminate()


if __name__ == "__main__":
    raise SystemExit(main())
