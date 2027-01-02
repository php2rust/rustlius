//! The answers of the shop to requests: `page DIRECTORY PATH...` writes the
//! status, the headers and the content of each path to `DIRECTORY`, for the
//! comparison with the answers of PHP.
//!
//! Upstream: none

#![expect(clippy::print_stdout, reason = "a program of the command line")]

use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs, process};

use shop_kernel::start::{read_templates, start};
use symfony_dotenv::Globals;
use symfony_http_foundation::request::Request;
use symfony_http_foundation::request_stack::RequestHandle;
use symfony_http_kernel::http_kernel::HttpKernelInterface;

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    let directory = PathBuf::from(arguments.next().ok_or("The directory is missing.")?);
    let path = |name: &str| {
        env::var_os(name)
            .map(PathBuf::from)
            .ok_or_else(|| format!("The environment variable {name} is missing."))
    };
    let root = path("SHOP_ROOT")?.display().to_string();
    let host = env::var("SHOP_HOST").unwrap_or_else(|_| "127.0.0.1:8060".to_owned());
    let kernel = start(&root, &path("SHOP_RECORD")?, Globals::from_process(true))?;
    read_templates(&kernel)?;
    for (index, path) in arguments.enumerate() {
        let request = Request::create(format!("http://{host}{path}"))?;
        let request = RequestHandle::new(request);
        let response = match kernel.handle(
            &request,
            <dyn HttpKernelInterface>::MAIN_REQUEST,
            env::var_os("SHOP_CATCH").is_some(),
        ) {
            Ok(response) => response,
            Err(error) => {
                println!("{path}: {error}");
                let mut previous = error.source();
                while let Some(cause) = previous {
                    println!("  because of: {cause}");
                    previous = cause.source();
                }
                continue;
            }
        };
        let (status, headers, content) = response.with_mut(|response| {
            (
                response.get_status_code(),
                response.headers().to_string(),
                response.get_content().cloned().unwrap_or_default(),
            )
        });
        println!("{path}: {status}");
        fs::write(directory.join(format!("{index}.headers")), headers)?;
        fs::write(directory.join(format!("{index}.html")), content.as_bytes())?;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run() {
        Ok(()) => process::exit(0),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
