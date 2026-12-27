//! Optional first-party usage counts; independent of exported app settings.
use std::{fs, sync::{OnceLock, atomic::{AtomicU8, Ordering}}, time::{Duration, Instant}};
use serde::{Deserialize, Serialize};
const API: &str = "https://biltube-admin-bil.tbil-game01.chatgpt.site/api/v1/heartbeat";
const PERIOD: Duration = Duration::from_secs(300);
fn state() -> &'static AtomicU8 {
    static CONSENT: OnceLock<AtomicU8> = OnceLock::new();
    CONSENT.get_or_init(|| AtomicU8::new(match fs::read_to_string(crate::store::data_dir().join("usage-consent.txt")).as_deref() {
        Ok("yes") => 1, Ok("no") => 2, _ => 0,
    }))
}
pub fn enabled() -> bool { state().load(Ordering::Acquire) == 1 }
pub fn set_consent(agree: bool) -> bool {
    // Never send after opting out, even if storage failed.
    if !agree { state().store(2, Ordering::Release); }
    if fs::write(crate::store::data_dir().join("usage-consent.txt"), if agree { "yes" } else { "no" }).is_err() { return false; }
    state().store(if agree {1} else {2}, Ordering::Release);
    true
}
#[derive(Serialize, Deserialize)]
struct Credentials { id: String, secret: String }
fn random_hex<const N: usize>() -> String {
    use rand::RngCore;
    let mut bytes = [0u8; N];
    rand::rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn credentials() -> Option<Credentials> {
    let path = crate::store::data_dir().join("usage-id.json");
    if let Ok(bytes) = fs::read(&path) {
        if let Ok(c) = serde_json::from_slice::<Credentials>(&bytes) {
            if c.id.len()==32 && c.secret.len()==64 && c.id.bytes().all(|b| b.is_ascii_hexdigit()) && c.secret.bytes().all(|b| b.is_ascii_hexdigit()) { return Some(c); }
        }
    }
    let c = Credentials { id: random_hex::<16>(), secret: random_hex::<32>() };
    fs::write(path, serde_json::to_vec(&c).ok()?).ok()?;
    Some(c)
}
pub fn start() {
    let _ = std::thread::Builder::new().name("biltube-opt-in-usage".into()).spawn(|| {
        let mut session: Option<String> = None;
        let mut last: Option<Instant> = None;
        let mut creds: Option<Credentials> = None;
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(8))).max_redirects(0).build().into();
        loop {
            if enabled() && !crate::incognito::active() {
                if last.is_none_or(|t| t.elapsed() >= PERIOD) {
                    if creds.is_none() { creds = credentials(); }
                    if let Some(c) = &creds {
                        let sid = session.get_or_insert_with(random_hex::<16>);
                        if enabled() && !crate::incognito::active() {
                            let _ = agent.post(API).header("Authorization", format!("Bearer {}", c.secret))
                                .send_json(serde_json::json!({"id": c.id, "session": sid, "version": env!("CARGO_PKG_VERSION")}));
                        }
                    }
                    last = Some(Instant::now());
                }
            } else {
                last = None;
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    });
}
