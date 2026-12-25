//! Requests to the internet: model downloads and Contribute.
//!
//! They trust the certificates this computer trusts as well as the bundled ones, so they work
//! behind a web filter that checks traffic with a certificate of its own.
use anyhow::Result;
use reqwest::{Client, StatusCode, blocking, redirect::Policy};
use std::time::Duration;

const CONNECT: Duration = Duration::from_secs(15);
/// The longest a blocking request may go without receiving anything (reqwest counts it for
/// each read, so a big download that keeps moving is never cut off).
const STALLED: Duration = Duration::from_secs(60);

/// For downloads. An https address is never followed to one that is not.
pub(crate) fn downloads() -> Result<blocking::Client> {
    let make = || {
        blocking::Client::builder()
            .user_agent(concat!("3yiddish/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT)
            .timeout(STALLED)
            .redirect(Policy::custom(|next| {
                let from_https = next.previous().iter().any(|u| u.scheme() == "https");
                if next.previous().len() > 10 {
                    next.error("too many redirects")
                } else if from_https && next.url().scheme() != "https" {
                    next.error("refused a redirect to an address that is not https")
                } else {
                    next.follow()
                }
            }))
    };
    // A computer whose own certificates cannot be read still has the bundled ones.
    Ok(make()
        .build()
        .or_else(|_| make().tls_built_in_native_certs(false).build())?)
}

/// For sending contributions.
pub fn uploads() -> Result<Client> {
    let make = || Client::builder().timeout(Duration::from_secs(300));
    Ok(make()
        .build()
        .or_else(|_| make().tls_built_in_native_certs(false).build())?)
}

/// Why a request failed, in one plain line, when it is something a person can act on.
pub fn explain(error: &anyhow::Error) -> Option<&'static str> {
    // First: a refused certificate also counts as "could not connect".
    if let Some(text) = error
        .chain()
        .map(|cause| cause.to_string())
        .find(|text| text.contains("invalid peer certificate"))
    {
        return Some(if text.contains("UnknownIssuer") {
            "A web filter or security program is blocking the secure connection."
        } else if text.contains("NotValidForName") || text.contains("not valid for name") {
            "The secure connection could not be verified."
        } else {
            "The secure connection could not be verified. Check this computer's date and time."
        });
    }
    let failed = |test: fn(&reqwest::Error) -> bool| {
        error
            .chain()
            .filter_map(|cause| cause.downcast_ref::<reqwest::Error>())
            .any(test)
    };
    if failed(|e| e.status() == Some(StatusCode::TOO_MANY_REQUESTS)) {
        Some("Too many downloads from this network right now. Try again in an hour.")
    } else if failed(|e| e.is_connect() || e.is_timeout()) {
        Some("No internet connection; try again later.")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_certificate_is_not_called_offline() {
        let said = |text: &str| explain(&anyhow::anyhow!(text.to_owned()).context("sending"));
        let filter = said("invalid peer certificate: UnknownIssuer").unwrap();
        assert!(filter.contains("web filter"));
        let expired = said("invalid peer certificate: Expired").unwrap();
        assert!(expired.contains("date and time"));
        assert!(said("disk full").is_none());
    }

    #[test]
    fn no_connection_is_said_plainly() {
        let error = downloads()
            .unwrap()
            .get("http://127.0.0.1:9")
            .send()
            .unwrap_err();
        assert!(explain(&error.into()).unwrap().contains("No internet"));
    }
}
