use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    run(&args)
}

use age::x25519::{Identity, Recipient};
use std::{
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    time::Duration,
};
const MAX: u64 = 16 * 1024 * 1024;
fn bounded(r: impl Read, max: u64) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    r.take(max + 1).read_to_end(&mut buf)?;
    ensure!(buf.len() as u64 <= max, "file too large");
    Ok(buf)
}
fn run(a: &[String]) -> Result<()> {
    ensure!(a.len() >= 3, "see --help");
    let addr: SocketAddr = a[1].parse()?;
    let timeout = Duration::from_secs(45);
    match a[0].as_str() {
        "receive" if a.len() == 3 => {
            let l = TcpListener::bind(addr)?;
            let key = Identity::generate();
            println!("Recipient   {}", key.to_public());
            let (s, peer) = l.accept()?;
            s.set_read_timeout(Some(timeout))?;
            let data = age::decrypt(&key, &bounded(s, MAX + 65536)?)?;
            ensure!(data.len() as u64 <= MAX, "file too large");
            let dest = std::path::Path::new(&a[2]);
            let mut out = tempfile::NamedTempFile::new_in(
                dest.parent().unwrap_or(std::path::Path::new(".")),
            )?;
            out.write_all(&data)?;
            out.as_file().sync_all()?;
            out.persist_noclobber(dest)?;
            println!("Saved {} bytes from {peer}", data.len())
        }
        "send" if a.len() == 4 => {
            let key = a[3]
                .parse::<Recipient>()
                .map_err(|_| anyhow::anyhow!("invalid recipient"))?;
            let buf = age::encrypt(&key, &bounded(fs::File::open(&a[2])?, MAX)?)?;
            let mut s = TcpStream::connect_timeout(&addr, timeout)?;
            s.set_write_timeout(Some(timeout))?;
            s.write_all(&buf)?;
            println!("Sent. Check receipt on the destination.")
        }
        _ => anyhow::bail!("see --help"),
    };
    Ok(())
}
#[test]
fn roundtrip() {
    let k = Identity::generate();
    let c = age::encrypt(&k.to_public(), b"notes").unwrap();
    assert_eq!(age::decrypt(&k, &c).unwrap(), b"notes");
    assert!(bounded(&b"abc"[..], 2).is_err())
}
