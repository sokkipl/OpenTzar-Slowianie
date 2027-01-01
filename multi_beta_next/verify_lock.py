import tomllib,sys
def packages(p):
    data=tomllib.loads(open(p,'rb').read().decode())
    return {(r['name'],r['version'],r.get('source'),r.get('checksum')) for r in data['package']}
before,after=map(packages,sys.argv[1:3])
old=before-after
assert not old, f'Existing dependency identities changed: {old}'
print('Original dependency versions and checksums preserved; new transport dependencies:',sorted(set((n,v) for n,v,*_ in after-before)))
