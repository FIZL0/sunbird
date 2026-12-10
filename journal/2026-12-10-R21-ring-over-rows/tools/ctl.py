#!/usr/bin/env python3
import socket, sys, os
s = socket.socket(socket.AF_UNIX)
s.connect(os.path.join(os.environ["R21_DIR"], "ctl.sock"))
s.sendall((" ".join(sys.argv[1:]) + "\n").encode())
print(s.makefile().readline().strip())
