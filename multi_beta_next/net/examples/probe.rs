fn main()->std::io::Result<()> {
    let path=std::env::args_os().nth(1).ok_or_else(||std::io::Error::other("Public certificate path required"))?;
    let cert=std::fs::read(path)?;
    let _authenticated=opentzar_direct_transport::connect_public(&cert)?;
    println!("Direct TLS 1.3, pinned root and IP validation: OK. No application request sent.");
    Ok(())
}
