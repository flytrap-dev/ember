use serde::de::DeserializeOwned;
use std::io::Read;
use std::sync::LazyLock;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::Agent;

const USER_AGENT: &str = "ember-launcher";
const IMAGE_LIMIT: u64 = 25 * 1024 * 1024;

static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::config_builder()
        .user_agent(USER_AGENT)
        .https_only(true)
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(20)))
        .build()
        .into()
});

pub fn get_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    AGENT
        .get(url)
        .call()
        .and_then(|mut response| {
            response.body_mut().with_config().limit(IMAGE_LIMIT).read_json()
        })
        .map_err(|error| error.to_string())
}

pub fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    AGENT
        .get(url)
        .call()
        .and_then(|mut response| response.body_mut().with_config().limit(IMAGE_LIMIT).read_to_vec())
        .map_err(|error| error.to_string())
}

pub fn stream(url: &str, limit: u64) -> Result<impl Read, String> {
    let response = AGENT.get(url).call().map_err(|error| error.to_string())?;
    Ok(response.into_body().into_with_config().limit(limit).reader())
}

pub fn encode_component(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
