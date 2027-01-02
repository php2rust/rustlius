//! The web server of the shop: `serve ADDRESS`. The files of `public/` go
//! out as they are, and the kernel answers all other requests, one at a
//! time, as a worker of `FrankenPHP` does.
//!
//! Upstream: none

#![expect(clippy::print_stdout, reason = "a program of the command line")]

use std::error::Error;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::{env, fs};

use axum::Router;
use php2rs_compatibility_tools::value::request_objects;
use shop_kernel::start::start;
use symfony_dotenv::Globals;
use symfony_http_foundation::sapi::Ini;
use symfony_runtime::error_handler::SymfonyErrorHandler;
use symfony_runtime::http_kernel_runner::RunnableKernel;
use symfony_runtime::server::{FrontController, ServerConfig};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

/// The largest request that the server accepts.
const LARGEST_BODY: u64 = 64 * 1024 * 1024;

async fn run() -> Result<(), Box<dyn Error>> {
    let address: SocketAddr = env::args()
        .nth(1)
        .ok_or("The address is missing.")?
        .parse()?;
    let path = |name: &str| {
        env::var_os(name)
            .map(PathBuf::from)
            .ok_or_else(|| format!("The environment variable {name} is missing."))
    };
    let root = fs::canonicalize(path("SHOP_ROOT")?)?;
    let public = root.join("public");
    let kernel = start(
        &root.display().to_string(),
        &path("SHOP_RECORD")?,
        Globals::from_process(true),
    )?;
    let config = ServerConfig {
        server_addr: address,
        server_name: address.ip().to_string().into(),
        document_root: public.display().to_string().into(),
        server_software: "shop".into(),
        client_max_body_size: usize::try_from(LARGEST_BODY)?,
        max_children: 1,
        ..ServerConfig::default()
    };
    let ini = Ini {
        upload_max_filesize: LARGEST_BODY,
        post_max_size: LARGEST_BODY,
        ..Ini::default()
    };
    let kernel: Arc<dyn RunnableKernel> = kernel;
    let after = Arc::clone(&kernel);
    let front = FrontController::new(config, ini, Arc::new(move || Ok(Arc::clone(&kernel))))
        .with_bootstrap(Arc::new(|| {
            request_objects::start();
            SymfonyErrorHandler::register(false);
        }))
        // Each request gets its own services, as with PHP-FPM: many of them
        // keep the cart, the channel or the customer of a visitor.
        .with_shutdown(Arc::new(move || {
            if let Err(error) = after.shutdown_kernel() {
                eprintln!("{error:?}");
            }
            request_objects::free();
        }));
    let files = ServeDir::new(public)
        .append_index_html_on_directories(false)
        .call_fallback_on_method_not_allowed(true)
        .fallback(Arc::new(front).router());
    let listener = TcpListener::bind(address).await?;
    println!("http://{}/", listener.local_addr()?);
    let service = Router::new()
        .fallback_service(files)
        .into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, service).await?;
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
