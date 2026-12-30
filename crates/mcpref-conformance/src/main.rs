//! Serves the conformance suite on a free port of this computer, until standard input ends. The log says
//! which port that is.

use std::error::Error;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};

use mcpref_core::log;
use mcpref_http::{Http, Settings};
use tokio_util::sync::CancellationToken;
use tracing::level_filters::LevelFilter;

fn main() -> Result<(), Box<dyn Error>> {
    log::start(LevelFilter::INFO, io::stderr(), jiff::Timestamp::now)?;
    let result = serve();
    // Another thread writes the log.
    log::finish();
    result
}

fn serve() -> Result<(), Box<dyn Error>> {
    let stop = CancellationToken::new();
    // Ends with the script that started it, whatever becomes of that.
    std::thread::spawn({
        let stop = stop.clone();
        move || {
            let _ = io::copy(&mut io::stdin(), &mut io::sink());
            stop.cancel();
        }
    });
    let server = mcpref_conformance::server()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let settings = Settings::new(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)));
        Http::listen(settings).await?.serve(server, stop).await;
        Ok(())
    })
}
