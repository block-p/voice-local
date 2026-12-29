"""Serve the public app on one Wi-Fi address with precompressed assets."""
import argparse
import ipaddress
import ssl
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

root = Path(__file__).resolve().parent
public = root / "public"
encoded = root / "target" / "encoded"


class Handler(SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(public), **kwargs)

    def send_head(self):
        source = Path(self.translate_path(self.path)).resolve()
        if source == public:
            source /= "index.html"
        if not source.is_relative_to(public) or not source.is_file():
            return self.send_error(404)
        rel = source.relative_to(public)
        accept = set()
        for part in self.headers.get("Accept-Encoding", "").lower().split(","):
            name, _, weight = part.replace(" ", "").partition(";q=")
            try:
                if float(weight or "1") > 0:
                    accept.add(name)
            except ValueError:
                continue
        body, coding = source, None
        for name, ext in (("br", ".br"), ("gzip", ".gz")):
            candidate = encoded / (str(rel) + ext)
            if name in accept and candidate.is_file() and candidate.stat().st_mtime_ns >= source.stat().st_mtime_ns:
                body, coding = candidate, name
                break
        stat = body.stat()
        etag = f'"{stat.st_mtime_ns:x}-{stat.st_size:x}"'
        unchanged = self.headers.get("If-None-Match") == etag
        self.send_response(304 if unchanged else 200)
        self.send_header("Vary", "Accept-Encoding")
        self.send_header("ETag", etag)
        cache = "no-cache" if rel.name in ("index.html", "sw.js") else "private, max-age=86400"
        self.send_header("Cache-Control", cache)
        if unchanged:
            self.end_headers()
            return None
        self.send_header("Content-Type", self.guess_type(str(source)))
        self.send_header("Content-Length", str(stat.st_size))
        if coding:
            self.send_header("Content-Encoding", coding)
        self.end_headers()
        return body.open("rb")


class Server(ThreadingHTTPServer):
    allow_reuse_address = True

    def verify_request(self, request, addr):
        return ipaddress.ip_address(addr[0]) in network

    def get_request(self):
        sock, addr = super().get_request()
        sock.settimeout(30)
        return context.wrap_socket(sock, server_side=True, do_handshake_on_connect=False), addr


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("interface", help="Wi-Fi IPv4 address with prefix length")
    parser.add_argument("cert")
    parser.add_argument("key")
    parser.add_argument("--port", type=int, default=18764)
    args = parser.parse_args()
    interface = ipaddress.IPv4Interface(args.interface)
    network = interface.network
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(args.cert, args.key)
    with Server((str(interface.ip), args.port), Handler) as server:
        server.serve_forever()
