"""Generate fixture-only WiX v4+ MSI authoring. Never accepts project payload."""
import hashlib, json, pathlib, sys, uuid, xml.etree.ElementTree as ET
W = "http://wixtoolset.org/schemas/v4/wxs"
U = "http://wixtoolset.org/schemas/v4/wxs/ui"
ET.register_namespace("", W); ET.register_namespace("ui", U)
NS = uuid.UUID("ccbc66b9-7ea4-48b0-87ca-24723438d594")
def elem(p,tag,**a):
    return ET.SubElement(p, f'{{{W}}}{tag}', a)
def ident(rel): return hashlib.sha256(rel.encode("utf-8")).hexdigest()[:24]
def guid(rel): return str(uuid.uuid5(NS,rel))
def generate(out):
    out.mkdir(parents=True,exist_ok=False)
    payload=out/"fixture"
    # No release files, PE files, network components or production game installation.
    contents={"README.txt":b"Fixture; no executable code.\n","Game/Data/marker.txt":b"Nested fixture data.\n"}
    for n,b in contents.items():
        p=payload/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(b)
    files={n:hashlib.sha256(b).hexdigest() for n,b in contents.items()}
    manifest_bytes=json.dumps(files,sort_keys=True,separators=(",",":"),ensure_ascii=True).encode("ascii")
    payload_id=hashlib.sha256(manifest_bytes).hexdigest()
    root=ET.Element(f'{{{W}}}Wix')
    pkg=elem(root,"Package",Name="OpenTzar Installer Fixture",Manufacturer="OpenTzar",
        Version="0.0.1",Scope="perUser",InstallerVersion="500",
        ProductCode=guid("product:"+payload_id),UpgradeCode=guid("upgrade:"+payload_id))
    elem(pkg,"MediaTemplate",EmbedCab="yes")
    ET.SubElement(pkg,f'{{{U}}}WixUI',{"Id":"WixUI_Minimal"})
    feature=elem(pkg,"Feature",Id="Main",Title="Fixture",Level="1")
    appdata=elem(pkg,"StandardDirectory",Id="LocalAppDataFolder")
    base=elem(appdata,"Directory",Id="FixtureBase",Name="OpenTzarInstallerFixture")
    d=elem(base,"Directory",Id="Payload",Name=payload_id[:16])
    dirs={"":d}
    for rel in sorted(contents):
        parent=""
        for part in pathlib.PurePosixPath(rel).parts[:-1]:
            full=parent+"/"+part if parent else part
            if full not in dirs:dirs[full]=elem(dirs[parent],"Directory",Id="D"+ident(full),Name=part)
            parent=full
        comp_id="C"+ident(rel)
        comp=elem(dirs[parent],"Component",Id=comp_id,Guid=guid(payload_id+":"+rel))
        elem(comp,"File",Id="F"+ident(rel),Source=str((payload/rel).resolve()))
        elem(comp,"RegistryValue",Root="HKCU",Key=chr(92).join(("Software","OpenTzarInstallerFixture",payload_id)),
             Name=comp_id,Value=files[rel],Type="string",KeyPath="yes")
        elem(feature,"ComponentRef",Id=comp_id)
    # Remove only empty, author-created fixture directories.
    for rel,dirnode in dirs.items():
        comp_id="R"+ident(rel)
        comp=elem(dirnode,"Component",Id=comp_id,Guid=guid(payload_id+":dir:"+rel))
        elem(comp,"RegistryValue",Root="HKCU",Key=chr(92).join(("Software","OpenTzarInstallerFixture",payload_id)),
             Name=comp_id,Value="1",Type="integer",KeyPath="yes")
        elem(comp,"RemoveFolder",Id="E"+ident(rel),On="uninstall")
        if rel=="":elem(comp,"RemoveFolder",Id="FixtureBaseEmpty",Directory="FixtureBase",On="uninstall")
        elem(feature,"ComponentRef",Id=comp_id)
    ET.indent(root)
    ET.ElementTree(root).write(out/"Fixture.wxs",encoding="utf-8",xml_declaration=True)
    (out/"fixture_manifest.json").write_text(json.dumps({"payloadId":payload_id,"productCode":guid("product:"+payload_id),"files":files},indent=2),encoding="utf-8")
if __name__=="__main__":
    generate(pathlib.Path(sys.argv[1]))
