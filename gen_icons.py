import struct, zlib, os

def make_chunk(chunk_type, data):
    chunk = chunk_type + data
    crc = zlib.crc32(chunk) & 0xffffffff
    return struct.pack('>I', len(data)) + chunk + struct.pack('>I', crc)

def create_solid_png(width, height, r, g, b):
    signature = b'\x89PNG\r\n\x1a\n'
    ihdr = make_chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0))
    raw = b''
    for _ in range(height):
        raw += b'\x00' + bytes([r, g, b] * width)
    idat = make_chunk(b'IDAT', zlib.compress(raw))
    iend = make_chunk(b'IEND', b'')
    return signature + ihdr + idat + iend

base = 'C:/Users/dell/Desktop/CrossBridge/android/app/src/main/res'
sizes = {'mipmap-mdpi': 48, 'mipmap-hdpi': 72, 'mipmap-xhdpi': 96, 'mipmap-xxhdpi': 144, 'mipmap-xxxhdpi': 192}

for dir_name, size in sizes.items():
    path = os.path.join(base, dir_name, 'ic_launcher.png')
    with open(path, 'wb') as f:
        f.write(create_solid_png(size, size, 63, 81, 181))
    print(f'Created {path}')