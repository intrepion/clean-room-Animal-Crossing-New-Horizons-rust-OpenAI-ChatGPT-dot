//! Launch the optional local service on loopback only. No default secret or public bind.
use driftwillow_server::{
    Store,
    auth::{LocalApi, LocalToken},
    rpc,
};
use std::{
    net::{Ipv4Addr, SocketAddrV4},
    path::PathBuf,
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(
        args.next()
            .ok_or("Usage: driftwillow-server DATABASE PORT (set DRIFTWILLOW_LOCAL_TOKEN)")?,
    );
    let port = args
        .next()
        .and_then(|p| p.into_string().ok())
        .and_then(|p| p.parse::<u16>().ok())
        .ok_or("Port must be 0–65535")?;
    if args.next().is_some() {
        return Err("Unexpected argument".into());
    }
    let token = std::env::var("DRIFTWILLOW_LOCAL_TOKEN")
        .ok()
        .and_then(|v| LocalToken::from_hex(&v))
        .ok_or("Set DRIFTWILLOW_LOCAL_TOKEN to 64 lowercase random hexadecimal characters")?;
    let store = Store::open(path).map_err(|_| "Could not open local island database")?;
    let listener =
        tokio::net::TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)).await?;
    println!(
        "Driftwillow local service listening on {}",
        listener.local_addr()?
    );
    axum::serve(listener, rpc::router(LocalApi::new(store, token))).await?;
    Ok(())
}
