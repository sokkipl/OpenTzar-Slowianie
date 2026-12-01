"""Read-only WMP audit for OpenTzar development; never changes a map."""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import struct

PAGE = 512
BASE = (0, 0, 1, 3, 39, 44, 74)
PARENT = {68: 67, 81: 79, 103: 79, 104: 79, 106: 79, 107: 82, 108: 82}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def u16(data, at):
    return struct.unpack_from('<H', data, at)[0]


def u32(data, at):
    return struct.unpack_from('<I', data, at)[0]


def digest(data):
    return hashlib.sha256(data).hexdigest()


def members(raw):
    require(1024 <= len(raw) <= 512 * 1024**2 and raw[:4] == b'HPFS', 'invalid HPFS')
    require(u32(raw, 4) == PAGE and u32(raw, 8) == (len(raw)+511)//512, 'invalid page count')
    used, files, names = set(), {}, set()

    def block(index):
        require(0 < index < (len(raw)+511)//512 and index not in used, 'invalid/shared page')
        used.add(index)
        return raw[index*PAGE:(index+1)*PAGE]

    def member(index):
        node = block(index)
        require(len(node) >= 8, 'short inode')
        size, depth = u32(node, 0), u32(node, 4)
        require(size <= len(raw) and depth <= 3, 'invalid inode')
        result = bytearray()

        def walk(pointers, level):
            for off in range(0, len(pointers)-3, 4):
                if len(result) == size:
                    return
                child = block(u32(pointers, off))
                if level:
                    walk(child, level-1)
                else:
                    take = min(PAGE, size-len(result))
                    require(len(child) >= take, 'short data page')
                    result.extend(child[:take])

        walk(node[8:], depth)
        require(len(result) == size, 'incomplete member')
        return bytes(result)

    def directory(index, prefix='', depth=0):
        require(depth <= 32, 'directory too deep')
        data = member(index)
        at = 0
        while at < len(data):
            require(len(data)-at >= 8, 'truncated directory entry')
            inode, kind, n = struct.unpack_from('<IHH', data, at)
            at += 8
            require(0 < n <= len(data)-at, 'invalid name length')
            part = data[at:at+n].lower()
            require(part not in (b'.', b'..') and not any(c in part for c in (b'/', b'\\', b'\0')), 'invalid name')
            name = prefix + part.decode('latin1')
            require(name not in names, 'duplicate path')
            names.add(name)
            at += n
            if kind == 1:
                directory(inode, name+'/', depth+1)
            else:
                require(kind == 0, 'unknown directory type')
                files[name] = member(inode)

    directory(1)
    return files


def inspect(files):
    prefixes = [k[:-8] for k in files if k.endswith('.objects')]
    require(len(prefixes) == 1, 'expected exactly one mission')
    p = prefixes[0]
    header, data = files[p+'.header'], files[p+'.objects']
    require(len(header) >= 12, 'short mission header')
    records, at = [], 0
    while at < len(data):
        require(len(data)-at >= 9, 'short object header')
        code, size = struct.unpack_from('<II', data, at+1)
        require(56 <= size <= 65536 and size <= len(data)-at-9, 'invalid object length')
        body = data[at+9:at+9+size]
        group = code >> 16
        require(group < len(BASE), 'unknown object group')
        cls = BASE[group] + (code & 65535)
        require(cls < 158 and u16(body, 2) == PARENT.get(cls, cls) and u16(body, 0) <= size, 'class/size mismatch against TEST20.4')
        records.append(dict(id=u16(body, 14), cls=cls, nation=body[13], owner=body[12], x=u16(body, 8), y=u16(body, 10)))
        at += 9+size
    require(len(records) == u32(header, 8), 'object count mismatch')
    kingdom = files.get(p+'.kingdominfo')
    require(kingdom is None or len(kingdom) == 8*152, 'invalid kingdom records')
    return p, records, [] if kingdom is None else [kingdom[i*152+88] for i in range(8)]


def compare(before, after, nations):
    p, old, _ = inspect(before)
    q, new, _ = inspect(after)
    require(p == q and before.keys() == after.keys(), 'mission or member names changed')
    allowed = {p+'.objects', p+'.header', p+'.kingdominfo'}
    for key in before.keys()-allowed:
        require(before[key] == after[key], 'unexpected member change: '+key)
    require(after[p+'.objects'].startswith(before[p+'.objects']), 'existing object records changed')
    h, k = before[p+'.header'], after[p+'.header']
    require(h[:8]+h[12:] == k[:8]+k[12:], 'unrelated header bytes changed')
    if p+'.kingdominfo' in before:
        expected = bytearray(before[p+'.kingdominfo'])
        for player, nation in nations.items():
            require(1 <= player <= 8 and 1 <= nation <= 254, 'invalid nation change')
            expected[(player-1)*152+88] = nation
        require(expected == after[p+'.kingdominfo'], 'unexpected kingdom changes')
    else:
        require(not nations, 'missing kingdominfo')
    ids = {r['id'] for r in old}
    for r in new[len(old):]:
        require(r['id'] != 0 and r['id'] not in ids, 'new object ID conflict')
        ids.add(r['id'])
    return len(new)-len(old)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('map', type=Path)
    parser.add_argument('--candidate', type=Path)
    parser.add_argument('--nation', action='append', default=[], metavar='PLAYER:ID')
    args = parser.parse_args()
    try:
        raw = args.map.read_bytes()
        original = members(raw)
        prefix, records, nations = inspect(original)
        report = dict(sha256=digest(raw), mission=prefix, objects=len(records), nations=nations,
                      classes=dict(collections.Counter(str(r['cls']) for r in records)),
                      members={k: digest(v) for k,v in sorted(original.items())})
        if args.candidate:
            changes = dict(tuple(map(int, v.split(':'))) for v in args.nation)
            report['appended_objects'] = compare(original, members(args.candidate.read_bytes()), changes)
        else:
            require(not args.nation, '--nation requires --candidate')
        print(json.dumps(report, indent=2, sort_keys=True))
    except (ValueError, KeyError, OSError, struct.error) as error:
        parser.exit(1, 'Audit failed: '+str(error)+'\n')


if __name__ == '__main__':
    main()
