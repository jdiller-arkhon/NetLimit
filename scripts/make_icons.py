"""Generate placeholder app icons (book-spine motif) with no dependencies.
Replace with real artwork via `npx tauri icon <1024px.png>`."""
import struct, zlib, pathlib

def png(size):
    px = []
    for y in range(size):
        row = bytearray([0])
        for x in range(size):
            u, v = x / size, y / size
            r = 0.18  # rounded-square mask
            dx, dy = max(r - u, 0, u - (1 - r)), max(r - v, 0, v - (1 - r))
            inside = dx * dx + dy * dy <= r * r
            if not inside:
                row += bytes([0, 0, 0, 0]); continue
            col = (30, 41, 59, 255)  # slate
            for i, (x0, c) in enumerate([(0.22, (99, 102, 241)), (0.42, (16, 185, 129)), (0.62, (245, 158, 11))]):
                top = 0.25 + 0.06 * i
                if x0 <= u < x0 + 0.15 and top <= v < 0.78:
                    col = c + (255,)
            if 0.18 <= u < 0.82 and 0.78 <= v < 0.83:
                col = (226, 232, 240, 255)
            row += bytes(col)
        px.append(bytes(row))
    raw = b"".join(px)
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))

out = pathlib.Path(__file__).resolve().parent.parent / "src-tauri" / "icons"
out.mkdir(parents=True, exist_ok=True)
for name, s in [("32x32.png", 32), ("128x128.png", 128), ("icon.png", 512)]:
    (out / name).write_bytes(png(s))
sizes = [16, 32, 48, 256]
imgs = [png(s) for s in sizes]
ico = struct.pack("<HHH", 0, 1, len(sizes))
off = 6 + 16 * len(sizes)
for s, d in zip(sizes, imgs):
    ico += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(d), off); off += len(d)
(out / "icon.ico").write_bytes(ico + b"".join(imgs))
print("icons written to", out)
