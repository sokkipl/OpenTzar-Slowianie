"""Generate disposable loopback-only certificate material; never a production key."""
import pathlib, shutil, subprocess
p=pathlib.Path(__file__).parent / "fixtures"
p.mkdir(exist_ok=True)
openssl=shutil.which("openssl")
if not openssl:
    candidate=pathlib.Path(r"C:\Program Files\Git\usr\bin\openssl.exe")
    if candidate.is_file(): openssl=str(candidate)
assert openssl, "OpenSSL required for ephemeral test fixtures"
def run(*a): subprocess.run([openssl,*a],cwd=p,check=True)
run("req","-x509","-newkey","rsa:2048","-nodes","-days","2","-subj","/CN=OpenTzar synthetic TLS fixture","-addext","subjectAltName=IP:127.0.0.1","-addext","basicConstraints=critical,CA:FALSE","-addext","keyUsage=critical,digitalSignature,keyEncipherment","-keyout","key.pem","-out","cert.pem")
run("x509","-in","cert.pem","-outform","DER","-out","cert.der")
run("pkcs8","-topk8","-nocrypt","-in","key.pem","-outform","DER","-out","key.der")
(p/"key.pem").unlink();(p/"cert.pem").unlink()
