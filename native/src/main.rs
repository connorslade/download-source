use std::{collections::HashMap, path::PathBuf};

use anyhow::Result;
use serde::Deserialize;

use crate::transport::Transport;

mod transport;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize, Debug)]
#[serde(tag = "type")]
enum Message {
    Start {
        id: u32,
        #[serde(flatten)]
        download: Download,
    },
    Finish {
        id: u32,
    },
}

#[derive(Deserialize, Debug)]
struct Download {
    site: String,
    download: String,
    path: PathBuf,
}

fn main() {
    let Some(mut transport) = Transport::connect() else {
        println!("This executable is not intended to be run manually.");
        println!("Please consult the documentation.");
        println!("\ndownload-source v{VERSION} by Connor Slade",);
        println!("https://github.com/connorslade/download-source");
        return;
    };

    let mut pending = HashMap::new();

    loop {
        if let Err(e) = handle(&mut transport, &mut pending) {
            let _ = transport.send(format!("Error: {e:?}"));
        }
    }
}

fn handle(transport: &mut Transport, pending: &mut HashMap<u32, Download>) -> Result<()> {
    let message = transport.receive()?;
    let message = serde_json::from_value::<Message>(message)?;

    match message {
        Message::Start { id, download } => {
            pending.insert(id, download);
        }
        Message::Finish { id } => {
            if let Some(download) = pending.remove(&id) {
                xattr::set(&download.path, "user.xdg.comment", download.site.as_bytes())?;
                xattr::set(
                    &download.path,
                    "user.xdg.origin.url",
                    download.download.as_bytes(),
                )?;
            }
        }
    }

    Ok(())
}
