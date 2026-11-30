import struct
import unittest
from wmp_audit import members, inspect, compare


def fixture(files):
    pages = [bytearray(512), bytearray(512)]
    def member(data, inode):
        ids = []
        for at in range(0, len(data), 512):
            ids.append(len(pages))
            pages.append(bytearray(data[at:at+512].ljust(512, b'\0')))
        struct.pack_into('<II', pages[inode], 0, len(data), 0)
        for i, pointer in enumerate(ids):
            struct.pack_into('<I', pages[inode], 8+i*4, pointer)
    directory = bytearray()
    for name, data in files.items():
        inode = len(pages)
        pages.append(bytearray(512))
        member(data, inode)
        name = name.encode('ascii')
        directory.extend(struct.pack('<IHH', inode, 0, len(name))+name)
    member(directory, 1)
    struct.pack_into('<4sII', pages[0], 0, b'HPFS', 512, len(pages))
    return b''.join(pages)


def record(cls, nation, ident):
    body = bytearray(56)
    struct.pack_into('<HH', body, 0, 56, cls)
    body[12:14] = bytes([1, nation])
    struct.pack_into('<H', body, 14, ident)
    return struct.pack('<BII', 1, (6<<16)|(cls-74) if cls >= 74 else (3<<16)|(cls-3), len(body))+body


def make_files():
    h = bytearray(24)
    struct.pack_into('<I', h, 8, 1)
    k = bytearray(8*152)
    k[88] = 1
    return {'a.header': bytes(h), 'a.objects': record(3, 1, 1), 'a.kingdominfo': bytes(k), 'a.terrain': b'abc', 'a.rules': b'xyz'}


class TestAudit(unittest.TestCase):
    def test_inspect(self):
        raw = fixture(make_files())
        p, records, nations = inspect(members(raw))
        self.assertEqual((p, records[0]['cls'], nations[0]), ('a', 3, 1))

    def test_append(self):
        old = make_files()
        new = dict(old)
        new['a.objects'] += record(149, 4, 2)+record(148, 4, 3)
        h = bytearray(new['a.header']); struct.pack_into('<I', h, 8, 3); new['a.header'] = bytes(h)
        k = bytearray(new['a.kingdominfo']); k[88] = 4; new['a.kingdominfo'] = bytes(k)
        self.assertEqual(compare(members(fixture(old)), members(fixture(new)), {1:4}), 2)
        with self.assertRaises(ValueError):
            compare(old, new, {})
        new['a.terrain'] = b'changed'
        with self.assertRaises(ValueError):
            compare(old, new, {1:4})

    def test_reject_corruption(self):
        raw = fixture(make_files())
        with self.assertRaises(ValueError):
            members(raw[:-512])
        new = make_files(); new['a.objects'] = new['a.objects'][:-1]
        with self.assertRaises(ValueError):
            inspect(new)
        new = make_files(); new['a.objects'] = record(3, 1, 2)
        with self.assertRaises(ValueError):
            compare(make_files(), new, {})

    def test_duplicate_new_id(self):
        old = make_files(); new = dict(old)
        new['a.objects'] += record(149, 4, 1)
        h = bytearray(new['a.header']); struct.pack_into('<I', h, 8, 2); new['a.header'] = bytes(h)
        with self.assertRaises(ValueError):
            compare(old, new, {})


if __name__ == '__main__':
    unittest.main()
