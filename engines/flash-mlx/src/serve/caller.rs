//! Keeps web pages in the user's browser away from the service.
//!
//! A page can reach a loopback port through a name of its own that resolves to 127.0.0.1, or
//! through a request it sends without reading the reply. Both show in the headers.

use tiny_http::{Header, Request};

/// Whether the headers are those of the app: the exact address of the service, and no origin,
/// which only browsers send.
fn is_app(headers: &[Header], port: u16) -> bool {
    let value = |name: &'static str| {
        let mut named = headers
            .iter()
            .filter(move |header| header.field.equiv(name));
        named.next().map(|header| header.value.as_str())
    };
    value("Host") == Some(format!("127.0.0.1:{port}").as_str()) && value("Origin").is_none()
}

pub fn is_allowed(request: &Request, port: u16) -> bool {
    is_app(request.headers(), port)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::serve::header;

    #[test]
    fn only_the_app_is_answered() {
        let host = |value| header("Host", value);
        assert!(is_app(&[host("127.0.0.1:4711")], 4711));
        assert!(!is_app(&[], 4711));
        assert!(!is_app(&[host("127.0.0.1:4712")], 4711));
        assert!(!is_app(&[host("attacker.example:4711")], 4711));
        let page = header("origin", "https://attacker.example");
        assert!(!is_app(&[host("127.0.0.1:4711"), page], 4711));
    }
}
