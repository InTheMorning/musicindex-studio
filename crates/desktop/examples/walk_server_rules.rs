//! The local API with the rules of a server, for a walk of the temporary
//! area (ADR 0122 item 9, ADR 0360).
//!
//! `studio-desktop` has no temporary area, and `studio-server` needs a
//! sign-in that a walk cannot do. This example starts the local API with
//! server rules, and the walk drives it in Chromium with the access token.
//! The network policy stays open, and the reader of the feed check has no
//! policy. Thus a site server on a loopback address can be the final public
//! address.
//!
//! Options:
//!
//! - `--data-dir PATH`: the user folder. The area is its folder `temporary`.
//! - `--port N`: the port.
//! - `--hold-assets on|off`: the default is `off`, as on a server.
//!
//! The walk build makes this example with
//! `cargo build -p studio-desktop --example walk_server_rules`.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use studio_api::{Access, ServerRules, Workspace, local_router, serve};
use studio_core::feed_reads::WebFileReads;
use studio_core::web::Web;
use studio_desktop::bind;

/// The storage limit of the walk: 1 GiB.
const STORAGE_LIMIT: u64 = 1 << 30;

#[tokio::main]
async fn main() -> Result<(), String> {
    let mut data_dir = None;
    let mut port = None;
    let mut hold_assets = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data-dir" => {
                data_dir = Some(PathBuf::from(args.next().ok_or("--data-dir needs a path")?));
            }
            "--port" => {
                port = Some(
                    args.next()
                        .and_then(|p| p.parse().ok())
                        .ok_or("--port needs a number from 0 to 65535")?,
                );
            }
            "--hold-assets" => {
                hold_assets = match args.next().as_deref() {
                    Some("on") => true,
                    Some("off") => false,
                    _ => return Err("--hold-assets needs on or off".into()),
                };
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    let data_dir = data_dir.ok_or("give --data-dir")?;
    std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let data_dir = data_dir.canonicalize().map_err(|e| e.to_string())?;
    let workspace = Workspace::open(&data_dir)
        .map_err(|e| format!("{e:?}"))?
        .with_server_rules(ServerRules {
            storage_limit: STORAGE_LIMIT,
            folder: data_dir.clone(),
            library_root: data_dir.join("library"),
            hold_assets,
            vault_idle: Duration::from_secs(600),
            vault_idle_max: Duration::from_secs(3600),
        })
        .map_err(|e| format!("{e:?}"))?
        .with_file_reads(Arc::new(WebFileReads::with_web(Web::new())));
    let listener = bind(port).await.map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let access = Access::new(port).map_err(|e| format!("{e:?}"))?;
    println!("Data: {}", data_dir.display());
    println!("Open this address in your browser:");
    println!("{}", access.ui_url());
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    serve(
        listener,
        local_router(workspace, access),
        std::future::pending(),
    )
    .await
    .map_err(|e| e.to_string())
}
