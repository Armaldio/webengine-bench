"""Minimal PNG writer + raw-pixel helpers (stdlib only)."""
import struct, zlib, sys

def write_png(path, w, h, rgba):
    raw = b''.join(b'\x00' + bytes(rgba[y * w * 4:(y + 1) * w * 4]) for y in range(h))
    def chunk(t, d): return struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    with open(path, 'wb') as f:
        f.write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 6, 0, 0, 0)) +
                chunk(b'IDAT', zlib.compress(raw, 9)) + chunk(b'IEND', b''))

def bgra_to_rgba(buf):
    b = bytearray(buf); b[0::4], b[2::4] = buf[2::4], buf[0::4]
    for i in range(3, len(b), 4): b[i] = 255
    return b

def blankness(w, h, rgba):
    """Return (distinct_colours, fraction_not_dominant). A black/empty image has ~1 colour."""
    from collections import Counter
    px = Counter(bytes(rgba[i:i + 3]) for i in range(0, len(rgba), 4 * 7))  # sample every 7th pixel
    total = sum(px.values()); dom = px.most_common(1)[0][1]
    return len(px), 1 - dom / total

if __name__ == '__main__':  # raw BGRA -> PNG : pngutil.py in.bgra W H out.png
    src, w, h, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
    write_png(out, w, h, bgra_to_rgba(open(src, 'rb').read()))
