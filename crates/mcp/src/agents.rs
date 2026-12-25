//! Agents in the open window: GridCraft's side of the ArtCraft Launcher's switch.
//!
//! While the launcher's *Settings › AI agents* switch names GridCraft (behind the suite's `AI-MCP`
//! flag), the desktop app serves its control channel on loopback and publishes where in its
//! settings folder (`craft_automation::agents::AgentLink`). Plain `gridcraft-cli mcp` reads that
//! file on every tool call ([`LiveBackend`], over the shared `craft_control::agents::Live`), so an
//! MCP client's configuration holds no port and no token, and the app may start, quit or move to
//! another port while the client stays connected. Adding GridCraft to MCP clients is the
//! launcher's job (one entry for every Craft app); GridCraft writes no client configuration.
//!
//! What is GridCraft's here: its launcher id, its agent settings file ([`SETTINGS_FILE`]), its
//! window client ([`Window`], which authenticates the app before it proves it holds the token)
//! and its headless session ([`Headless`] with the agent folders as automation roots).

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use craft_automation::security::{self, ProofRole};
use craft_control::agents::{self as shared, AgentFolders, AgentSettings, Consent, HeadlessFolders, Route, WhenAppClosed};
use gridcraft_engine::file_access::AutomationRoots;
use serde_json::{Value, json};

use crate::backend::Backend;
use crate::headless::Headless;

/// The id the ArtCraft Launcher's app list names GridCraft by (its catalog id).
pub const LAUNCHER_APP_ID: &str = "gridcraft";
/// The app's name in messages and its default agent folder (`Documents/ArtCraft/Agents/GridCraft`).
pub const APP_NAME: &str = "GridCraft";
/// The desktop app's file name beside the CLI (without `.exe`).
pub const APP_EXE: &str = "gridcraft";
/// The agent settings in the settings folder: `{"controlPort", "readRoot", "writeRoot",
/// "whenAppClosed", "allowAgentControl"}` (`craft_control::agents::AgentSettings`). The app writes it
/// when they change, so `gridcraft-cli mcp` reads the current choice on every tool call.
pub const SETTINGS_FILE: &str = "agents.json";
/// The method the `agent_folders` tool calls: the folders this session's file commands may use.
pub const FOLDERS_METHOD: &str = "agent.folders";

/// The largest settings file read; the settings are a few short strings.
const MAX_SETTINGS_FILE: u64 = 64 * 1024;

/// GridCraft's settings folder for the platform `platform` (`std::env::consts::OS`), with
/// environment variables from `env`: `%APPDATA%\GridCraft`, `~/Library/Application Support/GridCraft`,
/// else `$XDG_CONFIG_HOME/gridcraft` (`~/.config/gridcraft`). The desktop app keeps `ui.json`,
/// `prefs.json` and its agent files there; `gridcraft-cli mcp` looks for the open window there.
pub fn settings_dir_for(platform: &str, env: &impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    match platform {
        "macos" => env("HOME").map(|h| PathBuf::from(h).join("Library/Application Support/kjsheet")),
        "windows" => env("APPDATA").map(|a| PathBuf::from(a).join("kjsheet")),
        _ => env("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| env("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|c| c.join("kjsheet")),
    }
}

/// The pre-0.25.0 settings folder (the app was called IlhamzarSheet until the rename to
/// kjsheet), beside [`settings_dir_for`]'s folder. Read once by the migration below; the
/// old folder itself is never modified or deleted.
pub fn legacy_settings_dir_for(platform: &str, env: &impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    let new = settings_dir_for(platform, env)?;
    let legacy_name = if platform == "windows" || platform == "macos" { "IlhamzarSheet" } else { "ilhamzarsheet" };
    Some(new.parent()?.join(legacy_name))
}

/// Marker written into the new folder after a successful legacy migration, so it runs once:
/// deleting a preference in kjsheet later never resurrects the old copy.
const MIGRATION_MARKER: &str = ".migrated-from-ilhamzarsheet";

/// Copy the user's saved state from the legacy IlhamzarSheet folder into the kjsheet folder:
/// `ui.json` (Recent + pins, language/theme, saved signature, update URL),
/// `prefs.json`, `agents.json` and anything else saved there, recursively. Files already in
/// the new folder are never overwritten, the legacy folder is left untouched, and `logs/`
/// plus agent token files are not carried over (they describe the old process, not the
/// user). Returns whether a migration ran.
pub fn migrate_legacy_prefs(new_dir: &Path, legacy_dir: &Path) -> io::Result<bool> {
    if !legacy_dir.is_dir() || new_dir.join(MIGRATION_MARKER).exists() {
        return Ok(false);
    }
    copy_missing(legacy_dir, new_dir)?;
    std::fs::write(new_dir.join(MIGRATION_MARKER), "Preferences copied from the IlhamzarSheet folder; that folder was left untouched.\n")?;
    Ok(true)
}

fn copy_missing(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            if name != "logs" {
                copy_missing(&entry.path(), &to.join(&name))?;
            }
        } else if kind.is_file() && !name.to_string_lossy().to_lowercase().contains("token") {
            let dest = to.join(&name);
            if !dest.exists() {
                copy_preference(&entry.path(), &dest, &name.to_string_lossy())?;
            }
        }
        // Symlinks and special files are not preferences; skip them.
    }
    Ok(())
}

/// Copies one preference file, dropping what the removed local-profile Sign in
/// (0.24.0–0.26.0, removed 0.27.0 at the user's direction) left behind: the
/// `localProfile` in `ui.json` and the profile name it synced into
/// `prefs.json`'s `userName` (the comment/workbook author returns to the app
/// default). Everything else — Recent + pins, language/theme, the signature
/// library, the update URL — is carried over; a file that does not parse as a
/// JSON object is copied verbatim rather than lost.
fn copy_preference(from: &Path, to: &Path, name: &str) -> io::Result<()> {
    let drop_keys: &[&str] = match name {
        "ui.json" => &["localProfile", "profile"],
        "prefs.json" => &["userName"],
        _ => &[],
    };
    if !drop_keys.is_empty()
        && let Ok(text) = std::fs::read_to_string(from)
        && let Ok(Value::Object(mut saved)) = serde_json::from_str::<Value>(&text)
        && drop_keys.iter().any(|k| saved.contains_key(*k))
    {
        for key in drop_keys {
            saved.remove(*key);
        }
        return std::fs::write(to, serde_json::to_string_pretty(&Value::Object(saved)).unwrap_or(text));
    }
    std::fs::copy(from, to).map(|_| ())
}

/// [`settings_dir_for`] this system, migrating the legacy IlhamzarSheet preferences into
/// the kjsheet folder first (once; see [`migrate_legacy_prefs`]). A migration failure never
/// blocks startup: the app then simply starts with whatever the new folder already holds.
pub fn settings_dir() -> Option<PathBuf> {
    let env = |key: &str| std::env::var_os(key);
    let dir = settings_dir_for(std::env::consts::OS, &env)?;
    if let Some(legacy) = legacy_settings_dir_for(std::env::consts::OS, &env) {
        let _ = migrate_legacy_prefs(&dir, &legacy);
    }
    Some(dir)
}

/// The agent settings saved in `dir`; the defaults when nothing is saved or the file can't be
/// read, so neither the app nor the CLI fails over them. One bad value resets only itself.
pub fn read_settings(dir: &Path) -> AgentSettings {
    let Ok(file) = std::fs::File::open(dir.join(SETTINGS_FILE)) else { return AgentSettings::default() };
    let mut text = String::new();
    if file.take(MAX_SETTINGS_FILE + 1).read_to_string(&mut text).is_err() || text.len() as u64 > MAX_SETTINGS_FILE {
        return AgentSettings::default();
    }
    let Ok(Value::Object(saved)) = serde_json::from_str::<Value>(&text) else { return AgentSettings::default() };
    let mut settings = AgentSettings::default();
    for (key, value) in saved {
        let mut one = serde_json::to_value(&settings).unwrap_or_default();
        if let Some(o) = one.as_object_mut()
            && o.contains_key(&key)
        {
            o.insert(key, value);
            if let Ok(next) = serde_json::from_value(one) {
                settings = next;
            }
        }
    }
    settings
}

/// Saves `settings` in `dir` (created when missing), replacing the file in one step so a
/// `gridcraft-cli mcp` reading it at the same time sees the old or the new settings, never half.
pub fn write_settings(dir: &Path, settings: &AgentSettings) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let text = serde_json::to_vec_pretty(settings).map_err(std::io::Error::other)?;
    let partial = dir.join(format!("{SETTINGS_FILE}.{}.tmp", std::process::id()));
    std::fs::write(&partial, text)?;
    std::fs::rename(&partial, dir.join(SETTINGS_FILE)).inspect_err(|_| {
        let _ = std::fs::remove_file(&partial);
    })
}

/// Whether the person lets agents use GridCraft now: with the suite's `AI-MCP` flag, the
/// launcher's switch. GridCraft had no agent consent of its own before the switch, so without the
/// flag agents get a headless session, as `mcp` always gave them.
pub fn allowed_now() -> bool {
    shared::agents_allowed(shared::mcp_flag(), shared::launcher_allows(LAUNCHER_APP_ID), false)
}

/// The automation roots for `folders`: what a session with these folders may open and save. A
/// direction without a folder is refused, and so is everything when there is no folder at all.
pub fn roots_for(folders: &AgentFolders) -> Result<Arc<AutomationRoots>, String> {
    Ok(AutomationRoots::new(folders.read.as_deref(), folders.write.as_deref())?.unwrap_or_else(AutomationRoots::none))
}

/// The `agent_folders` answer for these roots.
pub fn folders_answer(roots: Option<&AutomationRoots>) -> Value {
    match roots {
        Some(roots) => {
            let mut folders = AgentFolders::default();
            folders.read = roots.read_root().map(Path::to_path_buf);
            folders.write = roots.write_root().map(Path::to_path_buf);
            shared::folders_answer(&folders)
        }
        // A session started with no automation roots (`--headless` without them, or with the
        // agents switch off) isn't confined: say so rather than claim it has no folders.
        None => json!({
            "read_folder": null,
            "write_folder": null,
            "unrestricted": true,
            "note": "This session was started without automation roots: its file commands open and save wherever the user can.",
        }),
    }
}

// ---- The open window ---------------------------------------------------------------------------

/// How long connecting to the window may take: it is on loopback.
const CONNECT_TIMEOUT: Duration = Duration::from_millis(800);
/// How long a reply may take: the app's own deadline (60 s) plus a margin, so its timeout error
/// arrives first.
const CALL_TIMEOUT: Duration = Duration::from_secs(65);
/// Longest reply line read from the app.
const MAX_REPLY: u64 = 256 * 1024 * 1024;

/// A client that opens a fresh authenticated connection for each request to the open window. The app proves it holds the token first
/// (`auth.challenge`), then the client answers with its own proof: the token never crosses the
/// wire, and a program that took a stale port learns nothing derived from it.
pub struct Window {
    addr: SocketAddr,
    token: String,
    next_id: u64,
}

impl Window {
    /// A client for the window on `127.0.0.1:port` with `token`. It only stores them: each call
    /// opens and authenticates its own connection.
    pub fn new(port: u16, token: String) -> Self {
        Self { addr: SocketAddr::from(([127, 0, 0, 1], port)), token, next_id: 1 }
    }

    /// Checks reachability and the challenge handshake without keeping a socket idle.
    pub fn connect(&self) -> Result<(), String> {
        self.open_connection().map(drop).map_err(AttemptError::message)
    }

    /// Checks only that something accepts connections on the window's port, without the
    /// handshake: the first call authenticates anyway.
    fn reachable(&self) -> Result<(), String> {
        self.tcp_connect().map(drop).map_err(AttemptError::message)
    }

    fn tcp_connect(&self) -> Result<TcpStream, AttemptError> {
        TcpStream::connect_timeout(&self.addr, CONNECT_TIMEOUT)
            .map_err(|e| AttemptError::Unsent(format!("could not connect to the kjsheet window ({e})")))
    }

    fn open_connection(&self) -> Result<(BufReader<TcpStream>, TcpStream), AttemptError> {
        let stream = self.tcp_connect()?;
        stream.set_nodelay(true).ok();
        let setup_error = |e: io::Error| AttemptError::Unsent(e.to_string());
        stream.set_read_timeout(Some(CALL_TIMEOUT)).map_err(setup_error)?;
        stream.set_write_timeout(Some(CALL_TIMEOUT)).map_err(setup_error)?;
        let mut conn = (BufReader::new(stream.try_clone().map_err(setup_error)?), stream);
        self.authenticate(&mut conn)
            .map_err(|e| AttemptError::Handshake(format!("the kjsheet window handshake failed ({e}); the command was not sent")))?;
        Ok(conn)
    }

    fn authenticate(&self, conn: &mut (BufReader<TcpStream>, TcpStream)) -> Result<(), String> {
        let client_nonce = security::generate_nonce().map_err(|e| e.to_string())?;
        let challenge = round_trip(conn, 0, &request_line(0, security::CHALLENGE_METHOD, json!({"clientNonce": client_nonce})))
            .map_err(AttemptError::message)?
            .map_err(|e| format!("{} refused challenge authentication ({e}); the control token was not used", self.addr))?;
        let field = |key: &str| challenge.get(key).and_then(Value::as_str).filter(|v| security::is_hex256(v)).map(str::to_owned);
        let (Some(server_nonce), Some(server_proof)) = (field("serverNonce"), field("serverProof")) else {
            return Err(format!("{} answered the challenge without a proof; the control token was not used", self.addr));
        };
        if !security::proof_matches(&self.token, ProofRole::Server, &client_nonce, &server_nonce, &server_proof) {
            return Err(format!("{} could not prove it holds kjsheet's agent token; nothing was sent to it", self.addr));
        }
        let proof = security::handshake_proof(&self.token, ProofRole::Client, &client_nonce, &server_nonce).map_err(|e| e.to_string())?;
        round_trip(conn, 0, &request_line(0, security::AUTH_METHOD, json!({"proof": proof})))
            .map_err(AttemptError::message)?
            .map_err(|e| format!("kjsheet refused the agent token: {e}"))?;
        Ok(())
    }
}

enum AttemptError {
    Unsent(String),
    Handshake(String),
    OutcomeUnknown(String),
}

impl AttemptError {
    fn message(self) -> String {
        match self {
            Self::Unsent(message) | Self::Handshake(message) | Self::OutcomeUnknown(message) => message,
        }
    }

    fn unknown_io(error: io::Error) -> Self {
        Self::OutcomeUnknown(error.to_string())
    }
}

fn retry_unsent<T>(mut attempt: impl FnMut() -> Result<T, AttemptError>) -> Result<T, AttemptError> {
    match attempt() {
        Err(AttemptError::Unsent(_)) => attempt(),
        result => result,
    }
}

fn request_line(id: u64, method: &str, params: Value) -> String {
    json!({"id": id, "method": method, "params": params}).to_string()
}

/// Sends one request and distinguishes a transport failure from an error reply from the app.
fn round_trip(conn: &mut (impl BufRead, impl Write), id: u64, line: &str) -> Result<Result<Value, String>, AttemptError> {
    let (reader, writer) = conn;
    let bytes = line.as_bytes();
    // Only the initial write can prove that no request bytes were accepted.
    let written = loop {
        match writer.write(bytes) {
            Ok(0) => return Err(AttemptError::Unsent(io::Error::from(io::ErrorKind::WriteZero).to_string())),
            Ok(n) => break n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(AttemptError::Unsent(e.to_string())),
        }
    };
    writer.write_all(&bytes[written..]).and_then(|()| writer.write_all(b"\n")).and_then(|()| writer.flush()).map_err(AttemptError::unknown_io)?;

    let mut reply = String::new();
    let n = reader.by_ref().take(MAX_REPLY).read_line(&mut reply).map_err(AttemptError::unknown_io)?;
    if n == 0 || !reply.ends_with('\n') {
        return Err(AttemptError::OutcomeUnknown("the window closed the connection".into()));
    }
    let v: Value = serde_json::from_str(reply.trim()).map_err(|e| AttemptError::OutcomeUnknown(format!("bad reply from the window: {e}")))?;
    if v.get("id").and_then(Value::as_u64) != Some(id) {
        return Err(AttemptError::OutcomeUnknown("the window answered another request".into()));
    }
    Ok(if v.get("ok").and_then(Value::as_bool) == Some(true) {
        Ok(v.get("result").cloned().unwrap_or(Value::Null))
    } else {
        Err(v.get("error").and_then(Value::as_str).unwrap_or("unknown error").to_owned())
    })
}

impl Backend for Window {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let line = request_line(id, method, params);
        match retry_unsent(|| {
            let mut conn = self.open_connection()?;
            round_trip(&mut conn, id, &line)
        }) {
            Ok(answer) => answer,
            Err(AttemptError::Unsent(e)) => Err(format!("could not send the request to the kjsheet window ({e})")),
            Err(AttemptError::Handshake(e)) => Err(e),
            Err(AttemptError::OutcomeUnknown(e)) => {
                Err(format!("lost the reply from the kjsheet window ({e}); the command may have run. Check the workbook before retrying."))
            }
        }
    }

    fn has_ui(&self) -> bool {
        true
    }

    fn describe(&self) -> String {
        format!("the open kjsheet window ({})", self.addr)
    }
}

/// The environment variable a client takes the control token from instead of the settings folder.
pub const TOKEN_ENV: &str = "GRIDCRAFT_CONTROL_TOKEN";

/// The client for a `gridcraft --control` window at `addr` (`7979`, `127.0.0.1:7979` or
/// `localhost:7979`; loopback only, as the server is), with the token from [`TOKEN_ENV`] or the
/// window's `agent-control.token` in the settings folder. The window authenticates first (the
/// challenge handshake), so nothing derived from the token goes to another program on that port.
pub fn control_window(addr: &str) -> Result<Window, String> {
    let port = match addr.rsplit_once(':') {
        None => addr.trim().parse::<u16>().ok(),
        Some(("127.0.0.1" | "localhost", port)) => port.trim().parse::<u16>().ok(),
        Some(_) => return Err(format!("{addr} is not a loopback address: kjsheet's control server listens on 127.0.0.1 only")),
    }
    .ok_or_else(|| format!("expected a port, 0-65535 (or 127.0.0.1:<port>), not `{addr}`"))?;
    let supplied = std::env::var(TOKEN_ENV).ok().filter(|t| !t.trim().is_empty());
    let file = settings_dir().map(|d| d.join(shared::TOKEN_FILE));
    let names = craft_automation::args::EnvNames::for_app("GRIDCRAFT");
    let token = match supplied {
        Some(t) => security::client_token(Some(t.trim()), None, &craft_automation::args::FlagNames::default(), &names),
        None => security::client_token(None, file.as_deref(), &craft_automation::args::FlagNames::default(), &names),
    }
    .map_err(|e| format!("no control token: {e} (start kjsheet with --control on this machine and user, or set {TOKEN_ENV})"))?;
    let window = Window::new(port, token);
    window
        .reachable()
        .map_err(|e| format!("cannot reach the kjsheet app on 127.0.0.1:{port}: {e} (start it with `gridcraft --control {port}`)"))?;
    Ok(window)
}

// ---- The live backend --------------------------------------------------------------------------

type SharedWindow = Arc<Mutex<Window>>;
type SharedHeadless = Arc<Mutex<Headless>>;

/// Prepares a fresh headless session (the CLI's `--in` / `--sample`).
pub type PrepareFn = Box<dyn Fn(&mut Headless) -> Result<(), String> + Send + Sync>;

/// What plain `gridcraft-cli mcp` needs to find the window.
pub struct LiveConfig {
    /// The app's settings folder: connection file, token file and agent settings.
    pub config_dir: PathBuf,
    /// Overrides the app's closed-app choice (`--when-closed`).
    pub when_closed: Option<WhenAppClosed>,
    /// The command's folders (`--automation-read-root`, `--automation-write-root`).
    pub read_root: Option<PathBuf>,
    pub write_root: Option<PathBuf>,
    /// Starts the app; `None` when this install can't.
    pub launch: Option<shared::LaunchFn>,
    pub launch_timeout: Duration,
    /// Whether agents may use the app now ([`allowed_now`]); tests replace it.
    pub allowed: fn() -> bool,
    /// The default agent folder for an empty folder setting; tests replace it.
    pub default_folder: Option<PathBuf>,
    /// Prepares each new headless session.
    pub prepare: Option<PrepareFn>,
}

impl LiveConfig {
    /// The settings in `config_dir`, the launcher's switch, the default agent folder.
    pub fn new(config_dir: PathBuf) -> Self {
        Self {
            config_dir,
            when_closed: None,
            read_root: None,
            write_root: None,
            launch: None,
            launch_timeout: shared::LAUNCH_TIMEOUT,
            allowed: allowed_now,
            default_folder: shared::default_folder(APP_NAME),
            prepare: None,
        }
    }
}

/// Plain `gridcraft-cli mcp`: every call goes to the open window while the person lets agents use
/// it, otherwise to a headless session; a closed app follows the closed-app choice. The lookup is
/// the shared `craft_control::agents::Live`; a session that went headless stays headless.
pub struct LiveBackend {
    live: shared::Live<SharedWindow, SharedHeadless>,
}

impl LiveBackend {
    pub fn new(cfg: LiveConfig) -> Self {
        let LiveConfig { config_dir, when_closed, read_root, write_root, launch, launch_timeout, allowed, default_folder, prepare } = cfg;
        let consent = move |dir: &Path| Consent::new(allowed(), read_settings(dir));
        let connect = |w: &shared::Window| -> Result<SharedWindow, String> {
            let window = Window::new(w.port, w.token.clone());
            window.connect()?;
            Ok(Arc::new(Mutex::new(window)))
        };
        let headless = move |folders: &HeadlessFolders| -> Result<SharedHeadless, String> {
            // Each folder grants its direction and a missing one denies it, as in every Craft
            // app: with no folder at all (none given, or an agent folder that couldn't be made)
            // nothing may be opened or saved.
            let roots = if folders.read.is_empty() && folders.write.is_none() {
                Some(AutomationRoots::none())
            } else {
                let mut wanted = AgentFolders::default();
                wanted.read = folders.read.first().cloned();
                wanted.write = folders.write.clone();
                Some(roots_for(&wanted)?)
            };
            let mut session = Headless::new().with_automation_roots(roots);
            if let Some(prepare) = &prepare {
                prepare(&mut session)?;
            }
            Ok(Arc::new(Mutex::new(session)))
        };
        let mut shared_cfg = shared::LiveConfig::new(APP_NAME, config_dir.clone(), consent, connect, headless);
        shared_cfg.when_closed = when_closed;
        shared_cfg.read_roots = read_root.into_iter().collect();
        shared_cfg.write_root = write_root;
        shared_cfg.launch = launch;
        shared_cfg.launch_timeout = launch_timeout;
        shared_cfg.default_folder = default_folder;
        Self { live: shared::Live::new(shared_cfg) }
    }
}

impl Backend for LiveBackend {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        match self.live.resolve()? {
            Route::Window(w) => w.lock().unwrap_or_else(PoisonError::into_inner).call(method, params),
            Route::Headless(h) => h.lock().unwrap_or_else(PoisonError::into_inner).call(method, params),
        }
    }

    fn has_ui(&self) -> bool {
        matches!(self.live.resolve(), Ok(Route::Window(_)))
    }

    fn describe(&self) -> String {
        "the open kjsheet window while AI agents may use it (Settings › AI agents), otherwise a session without a window".into()
    }
}

#[cfg(test)]
mod transport_tests {
    use super::{AttemptError, request_line, retry_unsent, round_trip};
    use serde_json::{Value, json};
    use std::io::{self, BufReader, Cursor, Read, Write};

    struct LimitedWriter(usize);

    impl Write for LimitedWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.0 == 0 {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            let written = self.0.min(bytes.len());
            self.0 -= written;
            Ok(written)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct TimedOut;

    impl Read for TimedOut {
        fn read(&mut self, _bytes: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::TimedOut.into())
        }
    }

    #[test]
    fn retries_once_after_an_unsent_request() {
        let line = request_line(7, "engine.execute", Value::Null);
        let mut attempts = 0;
        let mut request = Vec::new();
        let result = retry_unsent(|| {
            attempts += 1;
            if attempts == 1 {
                round_trip(&mut (Cursor::new(b""), LimitedWriter(0)), 7, &line)
            } else {
                round_trip(&mut (Cursor::new(b"{\"id\":7,\"ok\":true,\"result\":42}\n"), &mut request), 7, &line)
            }
        });
        assert!(matches!(result, Ok(Ok(reply)) if reply == json!(42)));
        assert_eq!(request.as_slice(), format!("{line}\n").as_bytes());
        assert_eq!(attempts, 2);
    }

    #[test]
    fn does_not_retry_after_a_partial_write_or_incomplete_reply() {
        let line = request_line(7, "engine.execute", Value::Null);
        for capacity in [2, line.len(), line.len() + 1] {
            let mut attempts = 0;
            let mut conn = (Cursor::new(b"{\"id\":7,\"ok\":true}"), LimitedWriter(capacity));
            let result = retry_unsent(|| {
                attempts += 1;
                round_trip(&mut conn, 7, &line)
            });
            assert!(matches!(result, Err(AttemptError::OutcomeUnknown(_))));
            assert_eq!(attempts, 1);
        }
    }

    #[test]
    fn never_writes_the_request_again_after_a_reply_timeout() {
        let line = request_line(7, "engine.execute", Value::Null);
        let mut conn = (BufReader::new(TimedOut), Vec::new());
        let result = retry_unsent(|| round_trip(&mut conn, 7, &line));
        assert!(matches!(result, Err(AttemptError::OutcomeUnknown(_))));
        assert_eq!(conn.1.as_slice(), format!("{line}\n").as_bytes());
    }
}

#[cfg(test)]
mod migration_tests {
    use super::{legacy_settings_dir_for, migrate_legacy_prefs, settings_dir_for};
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kjsheet-migration-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn legacy_folder_sits_beside_the_kjsheet_folder_on_each_platform() {
        let env = |key: &str| match key {
            "APPDATA" => Some(OsString::from(r"C:\Users\u\AppData\Roaming")),
            "HOME" => Some(OsString::from("/home/u")),
            _ => None,
        };
        assert_eq!(settings_dir_for("windows", &env).unwrap().file_name().unwrap(), "kjsheet");
        assert_eq!(legacy_settings_dir_for("windows", &env).unwrap().file_name().unwrap(), "IlhamzarSheet");
        assert_eq!(legacy_settings_dir_for("macos", &env).unwrap().file_name().unwrap(), "IlhamzarSheet");
        assert_eq!(settings_dir_for("linux", &env), Some(PathBuf::from("/home/u/.config/kjsheet")));
        assert_eq!(legacy_settings_dir_for("linux", &env), Some(PathBuf::from("/home/u/.config/ilhamzarsheet")));
    }

    #[test]
    fn migration_copies_saved_state_once_and_leaves_the_old_folder_alone() {
        let root = scratch("copy");
        let legacy = root.join("ilhamzarsheet");
        let new = root.join("kjsheet");
        // Fictitious saved state: a removed local profile, Recent + pin,
        // language/theme, signature, update URL; prefs carry the profile name
        // the old Sign in synced into the author name.
        let ui = r#"{"localProfile":{"displayName":"Pengguna Contoh","email":"contoh@example.invalid"},"recent":["/tmp/contoh.xlsx"],"pinned":["/tmp/contoh.xlsx"],"language":"id","dark":true,"signatures":[{"label":"Tanda Tangan Saya"}],"updateDownloadUrl":"https://example.invalid/unduhan"}"#;
        write(&legacy.join("ui.json"), ui);
        write(&legacy.join("prefs.json"), r#"{"region":"id-ID","userName":"Pengguna Contoh"}"#);
        write(&legacy.join("agents.json"), r#"{"allowAgentControl":false}"#);
        write(&legacy.join("logs/app.log"), "old log");
        write(&legacy.join("control-token.txt"), "secret");

        assert!(migrate_legacy_prefs(&new, &legacy).unwrap());
        // The profile does not migrate; everything else does.
        let migrated: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(new.join("ui.json")).unwrap()).unwrap();
        assert!(migrated.get("localProfile").is_none(), "profile left behind: {migrated}");
        assert_eq!(migrated["recent"], serde_json::json!(["/tmp/contoh.xlsx"]));
        assert_eq!(migrated["pinned"], serde_json::json!(["/tmp/contoh.xlsx"]));
        assert_eq!(migrated["language"], "id");
        assert_eq!(migrated["dark"], true);
        assert_eq!(migrated["signatures"][0]["label"], "Tanda Tangan Saya");
        assert_eq!(migrated["updateDownloadUrl"], "https://example.invalid/unduhan");
        let migrated_prefs: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(new.join("prefs.json")).unwrap()).unwrap();
        assert!(migrated_prefs.get("userName").is_none(), "profile author name left behind: {migrated_prefs}");
        assert_eq!(migrated_prefs["region"], "id-ID");
        assert!(new.join("prefs.json").exists() && new.join("agents.json").exists());
        assert!(!new.join("logs").exists(), "logs describe the old process, not the user");
        assert!(!new.join("control-token.txt").exists(), "agent tokens are not carried over");
        assert_eq!(std::fs::read_to_string(legacy.join("ui.json")).unwrap(), ui, "old folder untouched");

        // Once only: a preference deleted in kjsheet is not resurrected from the old folder.
        std::fs::remove_file(new.join("ui.json")).unwrap();
        assert!(!migrate_legacy_prefs(&new, &legacy).unwrap());
        assert!(!new.join("ui.json").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn migration_never_overwrites_kjsheet_preferences_and_no_legacy_is_fine() {
        let root = scratch("keep");
        let legacy = root.join("IlhamzarSheet");
        let new = root.join("kjsheet");
        write(&legacy.join("ui.json"), "old");
        write(&new.join("ui.json"), "new");
        assert!(migrate_legacy_prefs(&new, &legacy).unwrap());
        assert_eq!(std::fs::read_to_string(new.join("ui.json")).unwrap(), "new");

        let fresh = root.join("fresh");
        assert!(!migrate_legacy_prefs(&fresh, &root.join("tidak-ada")).unwrap());
        assert!(!fresh.exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
