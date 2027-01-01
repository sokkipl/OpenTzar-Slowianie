"""Read only the public certificate, verify exact existing SHA256 pin.
No login, application request, private key, or trust-store modification."""
import ssl,socket,hashlib,pathlib
pin="b5c168d22ac428ff15c743b963511242d7872935a66f9b61945e27b2337bf800"
# This unauthenticated handshake is only for obtaining public certificate bytes.
# They are never used unless their externally established exact pin matches.
ctx=ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
ctx.check_hostname=False
ctx.verify_mode=ssl.CERT_NONE
ctx.minimum_version=ssl.TLSVersion.TLSv1_3
with socket.create_connection(("89.25.136.208",18762),timeout=8) as tcp:
    with ctx.wrap_socket(tcp,server_hostname="89.25.136.208") as s:
        cert=s.getpeercert(binary_form=True)
        assert s.version()=="TLSv1.3"
        assert hashlib.sha256(cert).hexdigest()==pin
        pathlib.Path("public-cert.der").write_bytes(cert)
print("Pinned TLS 1.3 public certificate verified")
