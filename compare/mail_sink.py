"""sink.py FOLDER: receives the mails of both shops (2525 PHP, 2526 the port) and keeps them; nothing is sent on."""
import socketserver, sys, threading, pathlib
OUT = pathlib.Path(sys.argv[1]); N = {2525: 0, 2526: 0}; NAMES = {2525: "php", 2526: "rust"}
class H(socketserver.StreamRequestHandler):
    def handle(s):
        port = s.server.server_address[1]
        s.wfile.write(b"220 sink\r\n"); env = []
        while line := s.rfile.readline():
            word = line.strip().upper()
            if word.startswith((b"EHLO", b"HELO")): s.wfile.write(b"250 sink\r\n")
            elif word.startswith(b"DATA"):
                s.wfile.write(b"354 go\r\n"); body = []
                while (l := s.rfile.readline()) not in (b".\r\n", b""): body.append(l)
                (OUT / f"{NAMES[port]}.{N[port]}.eml").write_bytes(b"".join(env) + b"\n" + b"".join(body)); N[port] += 1; env = []
                s.wfile.write(b"250 ok\r\n")
            elif word.startswith(b"QUIT"): s.wfile.write(b"221 bye\r\n"); return
            else: env.append(line); s.wfile.write(b"250 ok\r\n")
socketserver.ThreadingTCPServer.allow_reuse_address = True
S = [socketserver.ThreadingTCPServer(("127.0.0.1", p), H) for p in N]
for s in S[1:]: threading.Thread(target=s.serve_forever, daemon=True).start()
S[0].serve_forever()
