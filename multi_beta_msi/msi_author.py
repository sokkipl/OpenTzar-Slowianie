"""Standard per-user WiX MSI authoring from an independently security-approved payload.
No installation, download, signing, release, or executable invocation is performed here.
"""
import argparse, hashlib, json, pathlib, re, uuid, xml.etree.ElementTree as ET
W = "http://wixtoolset.org/schemas/v4/wxs"
U = "http://wixtoolset.org/schemas/v4/wxs/ui"
ET.register_namespace("", W); ET.register_namespace("ui", U)
NS = uuid.UUID("ccbc66b9-7ea4-48b0-87ca-24723438d594")
HEX = re.compile(r"[0-9a-f]{64}")
FORBIDDEN_NAMES = {"server.exe","verify13.exe","accounts11.json","smoke-accounts.json","known_hosts","ready.json","source13.txt"}
FORBIDDEN_EXT = {".pem",".key",".pfx",".p12",".snk",".wdt",".wdk",".cmd",".bat",".ps1",".vbs",".scr",".msi",".py"}
DEVICES = {"CON","PRN","AUX","NUL",*(f"COM{i}" for i in range(1,10)),*(f"LPT{i}" for i in range(1,10))}
def check_name(n):
    if not isinstance(n,str) or not n or len(n)>240: raise ValueError(f"Bad path {n!r}")
    parts=n.split("/")
    for p in parts:
        if not p or p in {".",".."} or p[-1] in ". " or any(ord(c)<32 or ord(c)>65535 or c in '\\:*?"<>|' for c in p):
            raise ValueError(f"Unsafe path {n!r}")
        if p.split(".")[0].upper() in DEVICES: raise ValueError(f"DOS device {n!r}")
    low=parts[-1].lower()
    if low in FORBIDDEN_NAMES or pathlib.PurePosixPath(low).suffix in FORBIDDEN_EXT or any(x.lower() in {"src","tests","local-test","local_tests","test","test-fixture"} for x in parts) or low.startswith(("start_vps","test_","smoke_","localtest","local-test")):
        raise ValueError(f"Disallowed production payload {n!r}")
def canonical(files):
    if not isinstance(files,dict) or not 1<=len(files)<=1600: raise ValueError("File count")
    seen=set()
    for n,h in files.items():
        check_name(n)
        if n.casefold() in seen or not isinstance(h,str) or not HEX.fullmatch(h): raise ValueError("Invalid manifest entry")
        seen.add(n.casefold())
    return "".join(h+" "+n+"\n" for n,h in sorted(files.items())).encode("utf-8")
def payload_id(files): return hashlib.sha256(canonical(files)).hexdigest()
def validate(root,files):
    canonical(files)
    actual={}
    for p in root.rglob("*"):
        if p.is_symlink(): raise ValueError(f"Symlink {p}")
        if not p.is_file(): continue
        rel=p.relative_to(root).as_posix()
        check_name(rel)
        h=hashlib.sha256()
        with p.open("rb") as f:
            tail=b""
            while b:=f.read(1024*1024):
                if re.search(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----",tail+b): raise ValueError(f"Private key marker in {rel}")
                h.update(b);tail=b[-128:]
        actual[rel]=h.hexdigest()
    if actual!=files: raise ValueError("Payload differs from verified manifest")
def elem(p,tag,**a):return ET.SubElement(p,f"{{{W}}}{tag}",a)
def ident(rel):return hashlib.sha256(rel.encode("utf-8")).hexdigest()[:24]
def guid(rel):return str(uuid.uuid5(NS,rel))
def author(root,files,output,version,fixture=False):
    validate(root,files)
    if not fixture and "OpenTzar-FINAL-RC1.exe" not in files: raise ValueError("Missing public client")
    if not re.fullmatch(r"[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,5}",version):raise ValueError("MSI version")
    a,b,c=map(int,version.split("."))
    if a>255 or b>255 or c>65535:raise ValueError("MSI version range")
    pid=payload_id(files)
    # Full content-id separates installed versions and installer families, retaining rollback.
    flavor="fixture" if fixture else "public"
    key=chr(92).join(("Software","OpenTzar","Installer",flavor,pid))
    wix=ET.Element(f"{{{W}}}Wix")
    pkg=elem(wix,"Package",Name="OpenTzar Multiplayer Fixture" if fixture else "OpenTzar Multiplayer Beta",Manufacturer="OpenTzar",Version=version,Scope="perUser",InstallerVersion="500",ProductCode=guid(flavor+":product:"+pid),UpgradeCode=guid(flavor+":upgrade:"+pid))
    elem(pkg,"MediaTemplate",EmbedCab="yes")
    ET.SubElement(pkg,f"{{{U}}}WixUI",{"Id":"WixUI_Minimal"})
    feature=elem(pkg,"Feature",Id="Main",Title="OpenTzar Multiplayer",Level="1")
    standard=elem(pkg,"StandardDirectory",Id="LocalAppDataFolder")
    base=standard
    parents=[]
    for i,part in enumerate(["OpenTzarInstallerFixture"] if fixture else ["OpenTzar","Player","MultiBeta"]):
        base=elem(base,"Directory",Id=f"Container{i}",Name=part);parents.append(base.attrib["Id"])
    install=elem(base,"Directory",Id="Payload",Name=pid)
    dirs={"":install}
    for rel in sorted(files):
        parent=""
        for part in pathlib.PurePosixPath(rel).parts[:-1]:
            full=parent+"/"+part if parent else part
            if full not in dirs:dirs[full]=elem(dirs[parent],"Directory",Id="D"+ident(full),Name=part)
            parent=full
        cid="C"+ident(rel)
        comp=elem(dirs[parent],"Component",Id=cid,Guid=guid(flavor+":"+pid+":"+rel))
        elem(comp,"File",Id="F"+ident(rel),Source=str((root/rel).resolve()))
        elem(comp,"RegistryValue",Root="HKCU",Key=key,Name=cid,Value=files[rel],Type="string",KeyPath="yes")
        elem(feature,"ComponentRef",Id=cid)
    for rel,dirnode in dirs.items():
        cid="R"+ident(rel)
        comp=elem(dirnode,"Component",Id=cid,Guid=guid(flavor+":"+pid+":dir:"+rel))
        elem(comp,"RegistryValue",Root="HKCU",Key=key,Name=cid,Value="1",Type="integer",KeyPath="yes")
        elem(comp,"RemoveFolder",Id="E"+ident(rel),On="uninstall")
        if rel=="":
            for i,container in enumerate(parents):
                elem(comp,"RemoveFolder",Id=f"EmptyContainer{i}",Directory=container,On="uninstall")
        elem(feature,"ComponentRef",Id=cid)
    ET.indent(wix)
    output.parent.mkdir(parents=True,exist_ok=True)
    ET.ElementTree(wix).write(output,encoding="utf-8",xml_declaration=True)
    return {"payloadId":pid,"productCode":guid(flavor+":product:"+pid),"files":files}
def main():
    p=argparse.ArgumentParser()
    p.add_argument("--payload",type=pathlib.Path,required=True)
    p.add_argument("--manifest",type=pathlib.Path,required=True)
    p.add_argument("--output",type=pathlib.Path,required=True)
    p.add_argument("--version",required=True)
    args=p.parse_args()
    m=json.loads(args.manifest.read_text(encoding="utf-8"))
    result=author(args.payload,m["files"],args.output,args.version)
    args.output.with_suffix(".payload.json").write_text(json.dumps(result,ensure_ascii=False,indent=2),encoding="utf-8")
if __name__=="__main__":main()
