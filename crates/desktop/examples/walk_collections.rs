//! The local API with many collections, for the sheet walk (ADR 0376 item 153).
//!
//! `studio-desktop` opens `--data-dir` as one collection (ADR 0149 item 4),
//! so the UI shows no collection control. The Tauri app gives the API a
//! `CollectionsPlace`, but a walk cannot drive its `WebKit` window. This
//! example starts the API as the Tauri app does, and the walk drives it in
//! Chromium.
//!
//! Options:
//!
//! - `--root PATH`: the default data folder. At the first start, Studio moves
//!   the data in this folder into the collection "main" (ADR 0149 items 1 to
//!   3). When the folder has one collection, the example adds a second
//!   collection.
//! - `--port N`: the port.
//! - `--musicindex URL`: the musicindex API.
//!
//! The walk build makes this example with
//! `cargo build --release -p studio-desktop --example walk_collections`.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

use studio_core::collections::Collections;
use studio_desktop::{CollectionsPlace, OnOpen, StartOptions, bind, prepare_default_folder, start};

/// The name of the collection that the example adds.
const SECOND: &str = "Second Collection";

#[tokio::main]
async fn main() -> Result<(), String> {
    let mut root = None;
    let mut port = None;
    let mut musicindex = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => root = Some(PathBuf::from(args.next().ok_or("--root needs a path")?)),
            "--port" => {
                port = Some(
                    args.next()
                        .and_then(|p| p.parse().ok())
                        .ok_or("--port needs a number from 0 to 65535")?,
                );
            }
            "--musicindex" => {
                musicindex = Some(args.next().ok_or("--musicindex needs an address")?);
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    let root = root.ok_or("give --root")?;
    let data_dir = prepare_default_folder(&root).map_err(|e| e.to_string())?;
    let collections = Collections::new(&root);
    if collections.list().map_err(|e| e.to_string())?.len() < 2 {
        collections.create(SECOND).map_err(|e| e.to_string())?;
    }
    let open = data_dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    // The Tauri app starts again in the selected collection. The walk only
    // opens the sheets, so the example writes the request and continues.
    let on_open: OnOpen = Arc::new(|folder| println!("Open the collection {folder}"));
    let listener = bind(port).await.map_err(|e| e.to_string())?;
    let mut options = StartOptions::new(&data_dir);
    options.musicindex = musicindex;
    options.app_folder = Some(root.clone());
    options.collections = Some(CollectionsPlace::new(&root, &open, on_open));
    let started = start(&options, listener, std::future::pending()).map_err(|e| e.to_string())?;
    println!("Data: {}", data_dir.display());
    println!("Open this address in your browser:");
    println!("{}", started.ui_url);
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    started.serve.await.map_err(|e| e.to_string())
}
