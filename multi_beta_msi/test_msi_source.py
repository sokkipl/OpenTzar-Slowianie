import hashlib,json,pathlib,tempfile,xml.etree.ElementTree as ET
import msi_author as m
with tempfile.TemporaryDirectory() as d:
 p=pathlib.Path(d); root=p/'fixture';root.mkdir()
 data=root/'Game'/'Data';data.mkdir(parents=True)
 (root/'README.txt').write_text('Synthetic fixture')
 (data/'marker.txt').write_text('Nested fixture')
 files={x.relative_to(root).as_posix():hashlib.sha256(x.read_bytes()).hexdigest() for x in root.rglob('*') if x.is_file()}
 out=p/'Package.wxs'; manifest=m.author(root,files,out,'0.0.1',fixture=True)
 tree=ET.parse(out);n={'w':m.W}
 pkg=tree.find('w:Package',n)
 assert pkg.attrib['Scope']=='perUser' and pkg.attrib['ProductCode']==manifest['productCode']
 assert tree.find(".//w:Directory[@Id='Payload']",n).attrib['Name']==manifest['payloadId']
 assert not tree.findall('.//w:CustomAction',n)
 assert len(tree.findall('.//w:File',n))==2
 assert all(c.find('w:RegistryValue',n).attrib['Root']=='HKCU' and c.find('w:RegistryValue',n).attrib['KeyPath']=='yes' for c in tree.findall('.//w:Component',n))
 assert manifest['payloadId']==m.payload_id(dict(reversed(list(files.items()))))
 for bad in ['Game/server.exe','Game/verify13.exe','Game/LOCAL-TEST/asset.txt','src/client.cs','Game/key.pfx','../../a','NUL','x:b','a.',r'Game\server.exe','start_vps.cmd','smoke_accounts.json']:
  try:m.canonical({bad:'a'*64});raise AssertionError(bad)
  except ValueError:pass
 extra=root/'extra.txt';extra.write_text('unlisted')
 try:m.validate(root,files);raise AssertionError('unlisted accepted')
 except ValueError:pass
 extra.unlink()
 (root/'README.txt').write_text('-----BEGIN PRIVATE KEY-----')
 files['README.txt']=hashlib.sha256((root/'README.txt').read_bytes()).hexdigest()
 try:m.validate(root,files);raise AssertionError('private key accepted')
 except ValueError:pass
 print('MSI fixture source tests PASS; no actual binaries were included.')
