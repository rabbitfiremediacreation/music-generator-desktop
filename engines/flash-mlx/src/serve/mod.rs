//! The engine as a service that stays between songs: the routes of the publisher's local
//! service that the app uses, answered on the loopback interface only.

mod caller;
mod routes;
mod session;
mod store;
mod worker;

use anyhow::{bail, Context, Result};
use routes::{Reply, Service};
use std::{
    io::Read,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
};
use tiny_http::{Header, Method, Response, Server};

/// Largest request body: a song's texts are far smaller.
const BODY_LIMIT: u64 = 4 * 1024 * 1024;

pub struct Arguments {
    /// Folder of the official model files.
    pub models: PathBuf,
    /// Folder for the songs of this service.
    pub out: PathBuf,
    pub port: u16,
    pub bits: i32,
    /// LoRA file for the language model and its strength.
    pub lora: Option<(PathBuf, f32)>,
}

impl Arguments {
    pub fn parse(mut values: impl Iterator<Item = String>) -> Result<Self> {
        let (mut models, mut out, mut port, mut bits) = (None, None, None, None);
        let (mut lora, mut scale) = (None, 1.0);
        while let Some(name) = values.next() {
            let value = values
                .next()
                .with_context(|| format!("{name} needs a value"))?;
            match name.as_str() {
                "--models" => models = Some(value),
                "--out" => out = Some(value),
                "--port" => port = Some(value.parse().context("--port needs a number")?),
                "--bits" => bits = Some(value.parse().context("--bits needs a number")?),
                "--lora" => lora = Some(PathBuf::from(value)),
                "--lora-scale" => scale = value.parse().context("--lora-scale needs a number")?,
                _ => bail!("Unknown option {name}"),
            }
        }
        Ok(Self {
            models: models.context("--models is missing")?.into(),
            out: out.context("--out is missing")?.into(),
            port: port.context("--port is missing")?,
            bits: bits.context("--bits is missing")?,
            lora: lora.map(|file| (file, scale)),
        })
    }
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("a valid header")
}

/// Answer requests until the app asks the service to end.
pub fn run(arguments: &Arguments) -> Result<()> {
    let service = Service::open(arguments)?;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, arguments.port));
    let server = Server::http(address).map_err(|error| anyhow::anyhow!("{error}"))?;
    for mut request in server.incoming_requests() {
        if !caller::is_allowed(&request, arguments.port) {
            let _ = request.respond(Response::empty(403));
            continue;
        }
        let mut body = Vec::new();
        let read = request.as_reader().take(BODY_LIMIT).read_to_end(&mut body);
        let get = *request.method() == Method::Get;
        let reply = match read {
            Ok(_) => service.answer(get, request.url(), &body),
            Err(_) => Reply::refusal(400, "The request could not be read"),
        };
        let (status, kind, bytes) = match reply {
            Reply::Json(status, value) => (status, "application/json", value.to_string().into()),
            Reply::Bytes(bytes) => (200, "application/octet-stream", bytes),
        };
        let response = Response::from_data(bytes)
            .with_status_code(status)
            .with_header(header("Content-Type", kind));
        let _ = request.respond(response);
        if service.is_closing() {
            break;
        }
    }
    service.close();
    Ok(())
}
