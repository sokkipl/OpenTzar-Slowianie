"""Reproduce the WMP-1.7.5 inputs from the checked-in archives, then apply V13."""
from pathlib import Path
import hashlib, shutil, struct, subprocess, sys, tempfile, zipfile

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
PRIOR = '90f67fd976922e6d7b9d868c7b67540dafffd799be6d8c22ca93331f4ef322ac'


def verified(path, digest):
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise ValueError(f'Unexpected file {path}')
    return path


def sources(dest):
    dest.mkdir(parents=True, exist_ok=False)
    with zipfile.ZipFile(verified(REPO/'OpenTzar_TEST19_CMD_ZRODLA.zip',
            '69b01cb5d79ad50bf8c9a3cef0c2cc578ff696963e7e4796ea1d260c0136af97')) as z:
        for n in z.namelist():
            if not n.startswith('src/') or n.endswith('/'):
                continue
            if n.split('/')[1] not in ('.cargo','vendor','languages','tools','rust-toolchain.toml',
                                        'README.md','tests','examples','art','LICENSE'):
                continue
            out = dest/n[4:]
            if not out.resolve().is_relative_to(dest.resolve()):
                raise ValueError(n)
            out.parent.mkdir(exist_ok=True, parents=True)
            out.write_bytes(z.read(n))
    with zipfile.ZipFile(verified(REPO/'fixes/test20-update.zip',
            'db4881adfb0d82b767f8179f28b25cd1863e2188bd8524752be4e5be3739f319')) as z:
        for f in ('art/army/javelin.png','art/army/slinger.png'):
            (dest/f).write_bytes(z.read('src/'+f))
    with zipfile.ZipFile(verified(REPO/'scripts/slavic14.zip',
            '39162f0ad100b3bde0cfe04fd65c313ec90a1585e91f50587cf31ce1c6ccaad6')) as z:
        for n in z.namelist():
            if n.startswith('art/chram/motion/') and Path(n).name.startswith(('leszy_', 'priest_cast')):
                out = dest/'art/chram/motion'/Path(n).name
                out.parent.mkdir(exist_ok=True, parents=True)
                out.write_bytes(z.read(n))
    shutil.copytree(REPO/'editor/test-mods', dest/'tests/survey-profile/Mods')
    # Preserve the exact renderer sources used for 1.7.5 without running legacy installers.
    patch = (HERE/'vendor175.patch').read_bytes().replace(b'\r\n',b'\n')
    if hashlib.sha256(patch).hexdigest() != '75d9335b635ab0186fb8e261aea768d335432c07ed0f98299e88944c2466f717':
        raise ValueError('Renderer source mismatch')
    with tempfile.TemporaryDirectory() as d:
        shutil.move(dest/'vendor', Path(d)/'vendor')
        subprocess.run(['git','-c','core.autocrlf=false','apply','--whitespace=error','-'],
                       input=patch,cwd=d,check=True)
        shutil.move(Path(d)/'vendor', dest/'vendor')
    subprocess.run([sys.executable, str(HERE/'install.py'), str(dest)],check=True)


def tree_hash(root):
    h = hashlib.sha256()
    for n in sorted(p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()):
        data = (root/n).read_bytes()
        if n.endswith(('.rs','.json','.toml','.lock','.txt','.md','.cpp','.mm')):
            data = data.replace(b'\r\n', b'\n')
        h.update(n.encode()+b'\0'+hashlib.sha256(data).digest())
    return h.hexdigest()


def editor_icons(data):
    # Reuse the shipped 32 opaque 72x72 tiles with alternating panel backgrounds.
    a,b = bytes.fromhex('f7f8faff'),bytes.fromhex('dcecffff')
    size = 72*72*4
    marker = a*12+b*12
    results = []
    pos = data.find(marker)
    while pos >= 0:
        start = pos+12*4-size
        if start >= 0 and all(data.startswith(marker if i%2 else b*12+a*12, start+i*size-12*4)
                              for i in range(1,32)):
            tiles = data[start:start+size*32]
            if len(tiles)==size*32 and tiles[3::4]==b'\xff'*(size*8):
                results.append(tiles)
        pos = data.find(marker, pos+1)
    if len(results)!=1:
        raise ValueError('Expected the original 1.7.5 editor icon atlas')
    return results[0]


def inter_regular(data):
    # Match the complete SFNT, including the TrueType checksum, in the verified prior package.
    magic = bytes.fromhex('00010000')
    pos = data.find(magic)
    while pos >= 0 and pos+12 <= len(data):
        count,search,selector,shift = struct.unpack_from('>4H',data,pos+4)
        if (8 <= count <= 64 and selector == count.bit_length()-1 and
                search == 16 << selector and shift == count*16-search and pos+12+count*16<=len(data)):
            tables = {tag:(start,length) for tag,_,start,length in
                      struct.iter_unpack('>4sIII',data[pos+12:pos+12+count*16])}
            if {b'name',b'head',b'glyf',b'cmap',b'hhea',b'maxp'} <= tables.keys():
                end = max(start+length for start,length in tables.values())
                if end < 4000000:
                    font = data[pos:pos+end]
                    start,length = tables[b'name']
                    names = font[start:start+length]
                    if 'Inter'.encode('utf-16be') in names and 'Regular'.encode('utf-16be') in names:
                        padded = font + bytes((-len(font))%4)
                        if sum(v[0] for v in struct.iter_unpack('>I',padded)) % 2**32 == 0xB1B0AFBA:
                            return padded
        pos = data.find(magic,pos+1)
    raise ValueError('Inter Regular not found in prior game')


if __name__ == '__main__':
    dest = Path('build-editor/src').resolve()
    verified(Path('previous.zip'), PRIOR)
    with zipfile.ZipFile('previous.zip') as z:
        game = z.read('OpenTzar.exe')
    sources(dest)
    if tree_hash(dest) != '98c17353ec8abd7c71f231fd3325ecf25c018fde3897105f1ac8ca7979d58017':
        raise ValueError('Unexpected source tree')
    assets = dest/'src/frontend/editor'
    (assets/'fluent-icons.rgba').write_bytes(editor_icons(game))
    (assets/'Inter-Regular.ttf').write_bytes(inter_regular(game))
    print('Verified V13 sources, reused editor assets from WMP-1.7.5')
