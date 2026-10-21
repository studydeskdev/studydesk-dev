//! Sign-in with the installed-app flow: the browser opens Google's consent
//! page, which redirects to a loopback port this process listens on. PKCE
//! means no client secret is needed in the flow itself, and the refresh
//! token is kept in the system keyring rather than in a file.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::Rng;
use reqwest::Url;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{Result, fail};

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
/// Read and write the user's calendars, which covers creating a group
/// calendar and sharing it.
pub const SCOPE: &str = "https://www.googleapis.com/auth/calendar";
const SIGN_IN_WAIT: Duration = Duration::from_secs(5 * 60);
const KEYRING_SERVICE: &str = "studydesk";
const KEYRING_USER: &str = "google-refresh-token";

/// The OAuth client Google issued for the "Desktop app" type. Its secret is
/// not confidential for installed apps, but it is still kept out of git.
#[derive(Clone, Debug)]
pub struct Client {
    pub id: String,
    pub secret: String,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
}

/// A short-lived access token, and the refresh token when Google gave one.
pub struct Tokens {
    pub access: String,
    pub expires_at: Instant,
    pub refresh: Option<String>,
}

/// Opens the browser, waits for the redirect, and trades the code for tokens.
pub fn sign_in(client: &Client) -> Result<Tokens> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let redirect = format!(
        "http://127.0.0.1:{}/callback",
        listener.local_addr()?.port()
    );
    let verifier = random_token(48);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = random_token(16);

    let url = Url::parse_with_params(
        AUTH_URL,
        [
            ("client_id", client.id.as_str()),
            ("redirect_uri", redirect.as_str()),
            ("response_type", "code"),
            ("scope", SCOPE),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
            ("access_type", "offline"),
            ("prompt", "consent"),
            ("state", state.as_str()),
        ],
    )?;
    webbrowser::open(url.as_str())?;

    let code = wait_for_code(&listener, &state)?;
    let response = reqwest::blocking::Client::new()
        .post(TOKEN_URL)
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("code_verifier", verifier.as_str()),
            ("client_id", client.id.as_str()),
            ("client_secret", client.secret.as_str()),
            ("redirect_uri", redirect.as_str()),
        ])
        .send()?;
    token_from(response)
}

/// Gets a fresh access token from a stored refresh token.
pub fn refresh(client: &Client, refresh_token: &str) -> Result<Tokens> {
    let response = reqwest::blocking::Client::new()
        .post(TOKEN_URL)
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", client.id.as_str()),
            ("client_secret", client.secret.as_str()),
        ])
        .send()?;
    token_from(response)
}

fn token_from(response: reqwest::blocking::Response) -> Result<Tokens> {
    if !response.status().is_success() {
        let body = response.text().unwrap_or_default();
        return fail(format!("Google refused the sign-in: {body}"));
    }
    let parsed: TokenResponse = response.json()?;
    Ok(Tokens {
        access: parsed.access_token,
        expires_at: Instant::now() + Duration::from_secs(parsed.expires_in),
        refresh: parsed.refresh_token,
    })
}

/// Waits for the one redirect and checks that its state matches ours.
fn wait_for_code(listener: &TcpListener, expected_state: &str) -> Result<String> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + SIGN_IN_WAIT;
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() > deadline {
                    return fail("sign-in timed out");
                }
                thread::sleep(Duration::from_millis(100));
            }
            Err(error) => return Err(error.into()),
        }
    };
    stream.set_nonblocking(false)?;

    let mut request_line = String::new();
    BufReader::new(&stream).read_line(&mut request_line)?;
    let target = request_line.split_whitespace().nth(1).unwrap_or("/");
    let url = Url::parse(&format!("http://127.0.0.1{target}"))?;
    let param = |name: &str| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };

    let outcome = match (param("code"), param("state"), param("error")) {
        (_, _, Some(error)) => fail(format!("sign-in was cancelled: {error}")),
        (Some(code), Some(state), _) if state == expected_state => Ok(code),
        _ => fail("the sign-in response did not match this request"),
    };

    let page = if outcome.is_ok() {
        "<h2>Signed in</h2><p>You can close this tab and return to Studydesk.</p>"
    } else {
        "<h2>Sign-in failed</h2><p>Return to Studydesk and try again.</p>"
    };
    let body = format!(
        "<!doctype html><meta charset=utf-8><body style='font-family:sans-serif'>{page}</body>"
    );
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )?;
    outcome
}

fn random_token(bytes: usize) -> String {
    let mut buffer = vec![0u8; bytes];
    rand::rng().fill(&mut buffer[..]);
    URL_SAFE_NO_PAD.encode(buffer)
}

/// Keeps the refresh token in the system keyring: Secret Service on Linux,
/// Credential Manager on Windows.
pub fn store_refresh_token(token: &str) -> Result<()> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)?.set_password(token)?;
    Ok(())
}

pub fn load_refresh_token() -> Option<String> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .ok()?
        .get_password()
        .ok()
}

pub fn forget_refresh_token() -> Result<()> {
    if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER) {
        // A missing entry is already forgotten.
        let _ = entry.delete_credential();
    }
    Ok(())
}
