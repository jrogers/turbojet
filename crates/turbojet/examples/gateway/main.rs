//! A FIX 4.2 order-entry gateway: an [`Acceptor`] serving [`GatewayApp`], an
//! [`Application`](turbojet::Application) that validates, books and cancels orders. A
//! counterparty's orders are also cancelled when its session drops without a Logout and it doesn't
//! log back on within 5 seconds (`CANCEL_ON_DISCONNECT`); no ExecutionReports are sent for those,
//! and an OrderStatusRequest after it logs back on reports them Canceled.
//!
//! It handles NewOrderSingle (→ ExecutionReport New or Rejected), OrderCancelRequest (→ Canceled
//! or OrderCancelReject), OrderCancelReplaceRequest (quantity, price and time in force can change)
//! and OrderStatusRequest (found by any ClOrdID the order has had); other application messages get
//! a BusinessMessageReject. Market and Limit orders, Day and GTC. A malformed field, or an unknown
//! Side, OrdType or TimeInForce, gets a Reject(3); business rejections without a FIX 4.2 reason
//! code use "Broker option" with a Text. Orders live in memory, up to a million (past that new ones
//! are rejected until it restarts), and are acknowledged but not routed or matched.
//!
//! `cargo run --example gateway --all-features -- --help`

mod app;
mod orders;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use metrics_exporter_prometheus::PrometheusBuilder;
use tokio::net::TcpListener;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;
use turbojet::{
    Acceptor, AcceptorConfig, CancelOnDisconnect, CancelTrigger, CounterpartyMap, DiskStorage, FileLogOptions,
    FileMessageLog, HolidayCalendar, InboundLimit, MemoryStorage, MessageLog, RateLimit, SequenceError, SessionConfig,
    SessionId, SessionRegistry, SessionSchedule, SessionStorage, tls,
};
use turbojet_config::SessionsFile;

use app::GatewayApp;
use orders::OrderManager;

const USAGE: &str = "\
Usage: gateway [OPTIONS]

Options:
  --config FILE        Read the listen address, CompIDs, counterparties, stores, TLS and session
                       settings from a sessions file (see turbojet-config) instead of the options
                       below up to --over-limit. On Unix, SIGHUP reloads it: changed settings
                       apply from each counterparty's next logon, and counterparties no longer
                       listed are logged out
  --listen ADDR        Address to listen on (default 0.0.0.0:9876)
  --comp-id ID         Our SenderCompID (default GATEWAY)
  --allow ID[,ID...]   Accept logons only from these counterparty CompIDs (required, unless
                       --allow-any)
  --allow-any          Accept logons from any CompID. Each one gets its own stored state, so
                       only use this where the network, or mutual TLS, limits who can connect
  --store-dir DIR      Persist session state in DIR (default: in memory, lost on restart)
  --fsync              fsync every store write (survives power loss; slower)
  --tls-cert FILE      Serve TLS with this PEM certificate chain (requires --tls-key)
  --tls-key FILE       PEM private key for --tls-cert
  --tls-client-ca FILE Verify client certificates against these PEM CAs (mutual TLS)
  --tls-client-auth M  With --tls-client-ca: `required` (default) refuses clients without a
                       certificate; `optional` admits them, but still refuses invalid ones
  --tls-client-crl F   With --tls-client-ca: refuse client certificates these PEM CRLs revoke,
                       and those none of them covers (default: no revocation check)
  --tls-match-comp-id  With --tls-client-ca: a client certificate must name the SenderCompID
                       (as its subject CN or a DNS name) that logs on with it
                       On Unix, SIGHUP reloads the TLS certificate, key, client CAs and CRLs from their
                       files: new connections use them, and connected sessions carry on
  --schedule S         Only allow sessions in these hours, resetting sequence numbers each
                       period, e.g. \"daily 08:00-17:00 mon-fri America/New_York\" or
                       \"weekly sun 17:00-fri 17:00 America/New_York\" (default: always open)
  --holidays FILE      With --schedule: start no session on these dates, and close early on
                       others (one YYYY-MM-DD, or YYYY-MM-DD HH:MM for an early close, per
                       line in the schedule's time zone, # comments); read at startup
  --inbound-limit N/W  Accept at most N application messages per window W from each
                       counterparty, e.g. 100/1s
  --over-limit A       With --inbound-limit: `delay` (default) reads more slowly, so TCP
                       slows the sender; `reject` answers each message over it with a
                       BusinessMessageReject
  --metrics-listen A   Serve Prometheus metrics at http://A/metrics
  --latency-metrics    With --metrics-listen: also record latency summaries per session (time to
                       handle each message, to commit, and from reading input to its replies)
  --log-format F       `text` (default) or `json`
  --message-log DIR    Write every FIX message received and sent to daily files in DIR
  --message-log-days N With --message-log: delete files older than N days (default: keep)
  --message-log-gzip   With --message-log: compress each finished file with gzip
  -h, --help           Show this help

A counterparty whose session drops without a Logout has its open orders cancelled unless it logs
back on within 5 seconds (cancel on disconnect). With --config, set this in the sessions file:
  cancel_on_disconnect = \"disconnect\" and cancel_grace = \"5s\"

Logging is controlled by RUST_LOG (default `info`). To log every FIX message:
  RUST_LOG=info,turbojet::messages=debug

To inspect or change a disconnected session's stored sequence numbers, see
`gateway seqnums --help`. To turn a QuickFIX settings file into a sessions file for --config:
  gateway convert-cfg quickfix.cfg > sessions.toml";

const SEQNUMS_USAGE: &str = "\
Usage: gateway seqnums --store-dir DIR --session COMP_ID [OPTIONS]

Shows, and optionally changes, a session's stored sequence numbers. Works while the gateway is
running, for a session that isn't connected (a connected session's store is locked).

Options:
  --store-dir DIR          The gateway's --store-dir
  --session COMP_ID        The counterparty's CompID
  --comp-id ID             Our SenderCompID (default GATEWAY)
  --reset                  Reset both to 1 and clear the resend store
  --set-next-incoming N    The next MsgSeqNum to expect from the counterparty
  --set-next-outgoing N    The next MsgSeqNum to send (can only move forward)
  -h, --help               Show this help

Changes are applied in the order: reset, incoming, outgoing.";

struct Args {
    /// `--config`: the sessions file, in place of the session options.
    config_file: Option<PathBuf>,
    listen: String,
    config: SessionConfig,
    allowed: Option<HashSet<String>>,
    store_dir: Option<PathBuf>,
    fsync: bool,
    tls: Option<TlsArgs>,
    tls_match_comp_id: bool,
    metrics_listen: Option<SocketAddr>,
    json_logs: bool,
    /// The directory, retention, and whether to compress finished files.
    message_log: Option<(PathBuf, Option<Duration>, bool)>,
}

struct TlsArgs {
    cert: PathBuf,
    key: PathBuf,
    client_ca: Option<PathBuf>,
    client_crl: Option<PathBuf>,
    client_cert_required: bool,
}

/// Admits only the counterparties `allowed`, each with the gateway's own settings.
fn only(allowed: &HashSet<String>) -> CounterpartyMap {
    allowed.iter().fold(CounterpartyMap::new(), |map, comp_id| map.with(comp_id.clone(), |_| {})).refuse_unknown()
}

/// Cancel on disconnect, as venues offer it: a session that drops without a Logout has its orders
/// cancelled, unless the counterparty logs back on within the grace period. Five seconds covers a
/// client's prompt reconnect without leaving orders working long for one that has gone.
const CANCEL_ON_DISCONNECT: CancelOnDisconnect =
    CancelOnDisconnect::new(CancelTrigger::Disconnect, Duration::from_secs(5));

/// Parses the gateway's arguments (without the program name).
#[expect(clippy::too_many_lines, reason = "one match arm per option")]
fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut listen = "0.0.0.0:9876".to_string();
    let mut config = SessionConfig::new("FIX.4.2", "GATEWAY");
    config.cancel_on_disconnect = Some(CANCEL_ON_DISCONNECT);
    let mut allowed = None;
    let mut allow_any = false;
    let mut store_dir = None;
    let mut fsync = false;
    let (mut tls_cert, mut tls_key, mut tls_client_ca, mut tls_client_auth) = (None, None, None, None);
    let mut tls_client_crl = None;
    let mut tls_match_comp_id = false;
    let mut metrics_listen = None;
    let mut latency_metrics = false;
    let mut json_logs = false;
    let (mut message_log, mut message_log_days, mut message_log_gzip) = (None, None, false);
    let mut holidays = None;
    let (mut inbound_limit, mut over_limit) = (None, None);
    let mut config_file = None;
    // Options a sessions file replaces, as given.
    let mut session_options = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if SESSION_OPTIONS.contains(&arg.as_str()) {
            session_options.push(arg.clone());
        }
        let mut value = || args.next().ok_or(format!("{arg} requires a value"));
        match arg.as_str() {
            "--config" => config_file = Some(PathBuf::from(value()?)),
            "--listen" => listen = value()?,
            "--comp-id" => config.sender_comp_id = value()?,
            "--allow" => {
                let ids: HashSet<String> =
                    value()?.split(',').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect();
                allowed = Some(ids);
            }
            "--allow-any" => allow_any = true,
            "--store-dir" => store_dir = Some(PathBuf::from(value()?)),
            "--fsync" => fsync = true,
            "--tls-cert" => tls_cert = Some(PathBuf::from(value()?)),
            "--tls-key" => tls_key = Some(PathBuf::from(value()?)),
            "--tls-client-ca" => tls_client_ca = Some(PathBuf::from(value()?)),
            "--tls-client-crl" => tls_client_crl = Some(PathBuf::from(value()?)),
            "--tls-match-comp-id" => tls_match_comp_id = true,
            "--schedule" => {
                let text = value()?;
                config.schedule = Some(text.parse().map_err(|e| format!("invalid --schedule '{text}': {e}"))?);
            }
            "--holidays" => holidays = Some(PathBuf::from(value()?)),
            "--inbound-limit" => {
                let text = value()?;
                inbound_limit =
                    Some(text.parse::<RateLimit>().map_err(|e| format!("invalid --inbound-limit '{text}': {e}"))?);
            }
            "--over-limit" => {
                over_limit = Some(match value()?.as_str() {
                    "delay" => InboundLimit::Delay as fn(RateLimit) -> InboundLimit,
                    "reject" => InboundLimit::Reject,
                    other => return Err(format!("--over-limit must be 'delay' or 'reject', not '{other}'")),
                })
            }
            "--metrics-listen" => {
                let addr = value()?;
                metrics_listen = Some(addr.parse().map_err(|e| format!("invalid --metrics-listen '{addr}': {e}"))?);
            }
            "--latency-metrics" => latency_metrics = true,
            "--message-log" => message_log = Some(PathBuf::from(value()?)),
            "--message-log-days" => {
                let text = value()?;
                let days: u64 = text.parse().map_err(|e| format!("invalid --message-log-days '{text}': {e}"))?;
                message_log_days = Some(Duration::from_secs(days * 86_400));
            }
            "--message-log-gzip" => message_log_gzip = true,
            "--log-format" => {
                json_logs = match value()?.as_str() {
                    "text" => false,
                    "json" => true,
                    other => return Err(format!("--log-format must be 'text' or 'json', not '{other}'")),
                }
            }
            "--tls-client-auth" => {
                tls_client_auth = Some(match value()?.as_str() {
                    "required" => true,
                    "optional" => false,
                    other => return Err(format!("--tls-client-auth must be 'required' or 'optional', not '{other}'")),
                })
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument '{other}'")),
        }
    }
    if config_file.is_some() {
        if let Some(option) = session_options.first() {
            return Err(format!("--config replaces {option}: set it in the sessions file"));
        }
        if latency_metrics {
            return Err("--config replaces --latency-metrics: set latency_metrics in the sessions file".into());
        }
    }
    match (&allowed, allow_any) {
        _ if config_file.is_some() => {}
        (None, false) => {
            return Err("--allow is required: list the counterparty CompIDs that may log on (or pass \
                        --allow-any to accept any CompID)"
                .into());
        }
        (Some(_), true) => return Err("--allow and --allow-any are mutually exclusive".into()),
        _ => {}
    }
    if let Some(path) = holidays {
        let schedule = config.schedule.take().ok_or("--holidays requires --schedule")?;
        config.schedule = Some(schedule.with_holidays(read_holidays(&path)?));
    }
    config.inbound_limit = match (inbound_limit, over_limit) {
        (Some(limit), over_limit) => Some(over_limit.unwrap_or(InboundLimit::Delay)(limit)),
        (None, Some(_)) => return Err("--over-limit requires --inbound-limit".into()),
        (None, None) => None,
    };
    if message_log_days.is_some() && message_log.is_none() {
        return Err("--message-log-days requires --message-log".into());
    }
    if message_log_gzip && message_log.is_none() {
        return Err("--message-log-gzip requires --message-log".into());
    }
    let message_log = message_log.map(|dir| (dir, message_log_days, message_log_gzip));
    if latency_metrics && metrics_listen.is_none() {
        return Err("--latency-metrics requires --metrics-listen".into());
    }
    config.latency_metrics = latency_metrics;
    if fsync && store_dir.is_none() {
        return Err("--fsync requires --store-dir".into());
    }
    if tls_client_auth.is_some() && tls_client_ca.is_none() {
        return Err("--tls-client-auth requires --tls-client-ca".into());
    }
    if tls_client_crl.is_some() && tls_client_ca.is_none() {
        return Err("--tls-client-crl requires --tls-client-ca".into());
    }
    if tls_match_comp_id && tls_client_ca.is_none() && config_file.is_none() {
        return Err("--tls-match-comp-id requires --tls-client-ca".into());
    }
    let tls = match (tls_cert, tls_key) {
        (Some(cert), Some(key)) => Some(TlsArgs {
            cert,
            key,
            client_ca: tls_client_ca,
            client_crl: tls_client_crl,
            client_cert_required: tls_client_auth.unwrap_or(true),
        }),
        (None, None) if tls_client_ca.is_some() => return Err("--tls-client-ca requires --tls-cert".into()),
        (None, None) => None,
        _ => return Err("--tls-cert and --tls-key must be given together".into()),
    };
    Ok(Args {
        config_file,
        listen,
        config,
        allowed,
        store_dir,
        fsync,
        tls,
        tls_match_comp_id,
        metrics_listen,
        json_logs,
        message_log,
    })
}

/// The options a sessions file (`--config`) replaces.
const SESSION_OPTIONS: &[&str] = &[
    "--listen",
    "--comp-id",
    "--allow",
    "--allow-any",
    "--store-dir",
    "--fsync",
    "--tls-cert",
    "--tls-key",
    "--tls-client-ca",
    "--tls-client-auth",
    "--tls-client-crl",
    "--schedule",
    "--holidays",
    "--inbound-limit",
    "--over-limit",
];

/// Opens `--message-log DIR`, deleting files older than `retention` and compressing finished
/// ones if `compress`.
fn open_message_log(dir: &Path, retention: Option<Duration>, compress: bool) -> Result<Arc<dyn MessageLog>, String> {
    let mut options = FileLogOptions::default();
    options.retention = retention;
    options.compress = compress;
    let log =
        FileMessageLog::open(dir, options).map_err(|e| format!("cannot open message log {}: {e}", dir.display()))?;
    info!(dir = %dir.display(), retention_days = retention.map(|r| r.as_secs() / 86_400), compress, "logging messages to files");
    Ok(Arc::new(log))
}

/// Reads `--holidays FILE`, naming the file in any error.
fn read_holidays(path: &Path) -> Result<HolidayCalendar, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("cannot read --holidays '{}': {e}", path.display()))?;
    text.parse().map_err(|e| format!("invalid --holidays '{}': {e}", path.display()))
}

/// The schedule's holidays for the startup log: how many, and the last, so that a calendar
/// that has run out (and so silently does nothing) shows.
fn describe_holidays(schedule: Option<&SessionSchedule>) -> String {
    match schedule.map(SessionSchedule::holidays).and_then(|h| Some((h.len(), h.last()?))) {
        Some((count, last)) => format!("{count} (last {last})"),
        None => "none".to_string(),
    }
}

/// The inbound limit for the startup log, e.g. `100/1s delay`.
fn describe_inbound_limit(limit: Option<&InboundLimit>) -> String {
    match limit {
        Some(InboundLimit::Delay(limit)) => format!("{limit} delay"),
        Some(InboundLimit::Reject(limit)) => format!("{limit} reject"),
        Some(other) => format!("{other:?}"),
        None => "none".to_string(),
    }
}

impl TlsArgs {
    /// The certificate, key and client CAs, read from their files now.
    fn load(&self) -> std::io::Result<(tls::Identity, tls::ClientTrust)> {
        let identity = tls::Identity::from_pem_files(&self.cert, &self.key)?;
        let Some(ca) = &self.client_ca else { return Ok((identity, tls::ClientTrust::None)) };
        let mut trust = tls::Trust::from_pem_files(ca)?;
        if let Some(crl) = &self.client_crl {
            trust = trust.with_crls_pem_files(crl)?;
        }
        let client_trust = match self.client_cert_required {
            true => tls::ClientTrust::Required(trust),
            false => tls::ClientTrust::Optional(trust),
        };
        Ok((identity, client_trust))
    }

    /// Reloads the certificate, key and client CAs into `server`, or keeps those in use if any
    /// fails to load.
    fn reload(&self, server: &tls::ServerTls) {
        let reloaded = self.load().and_then(|(identity, client_trust)| {
            server.set_client_trust(client_trust)?;
            server.set_identity(identity);
            Ok(())
        });
        match reloaded {
            Ok(()) => info!(cert = %self.cert.display(), "reloaded the TLS certificates"),
            Err(e) => warn!("keeping the TLS certificates in use: {e}"),
        }
    }

    fn describe(&self) -> &'static str {
        match (&self.client_ca, self.client_cert_required) {
            (None, _) => "server-only",
            (Some(_), false) => "client certificates optional",
            (Some(_), true) => "client certificates required",
        }
    }
}

/// `gateway seqnums ...`: operator control of a disconnected session's sequence numbers.
/// `gateway convert-cfg FILE`: prints the sessions file a QuickFIX settings file converts to, or
/// every reason it can't.
fn convert_cfg(args: &[String]) -> ExitCode {
    let [path] = args else {
        eprintln!(
            "Usage: gateway convert-cfg FILE\n\nPrints a sessions file (for --config) converted from a QuickFIX settings file."
        );
        return ExitCode::FAILURE;
    };
    let converted = std::fs::read_to_string(path)
        .map_err(|e| format!("{path}: {e}"))
        .and_then(|cfg| turbojet_config::quickfix::convert(&cfg).map_err(|e| e.to_string()));
    match converted {
        Ok(toml) => {
            print!("{toml}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn seqnums(args: &[String]) -> ExitCode {
    match run_seqnums(args).await {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Runs `gateway seqnums`, returning what to print.
async fn run_seqnums(args: &[String]) -> Result<String, String> {
    let (mut store_dir, mut target, mut comp_id) = (None, None, "GATEWAY".to_string());
    let (mut reset, mut incoming, mut outgoing) = (false, None, None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().cloned().ok_or(format!("{arg} requires a value"));
        let number = |text: String| text.parse::<u64>().map_err(|_| format!("{arg} needs a number, not '{text}'"));
        match arg.as_str() {
            "--store-dir" => store_dir = Some(PathBuf::from(value()?)),
            "--session" => target = Some(value()?),
            "--comp-id" => comp_id = value()?,
            "--reset" => reset = true,
            "--set-next-incoming" => incoming = Some(number(value()?)?),
            "--set-next-outgoing" => outgoing = Some(number(value()?)?),
            "-h" | "--help" => return Ok(SEQNUMS_USAGE.to_string()),
            other => return Err(format!("unknown argument '{other}'\n\n{SEQNUMS_USAGE}")),
        }
    }
    let store_dir = store_dir.ok_or(format!("--store-dir is required\n\n{SEQNUMS_USAGE}"))?;
    let target = target.ok_or(format!("--session is required\n\n{SEQNUMS_USAGE}"))?;
    if !store_dir.is_dir() {
        return Err(format!("store directory {} does not exist", store_dir.display()));
    }
    // Operator edits are rare and should survive a crash: fsync them.
    let storage = DiskStorage::new(&store_dir).map_err(|e| e.to_string())?;
    let id = SessionId::new("FIX.4.2", comp_id, target);
    if !storage.contains(&id) {
        return Err(format!("no stored session {id} in {}", store_dir.display()));
    }
    let session = Arc::new(SessionRegistry::new(Arc::new(storage))).handle(id.clone());
    let explain = |e: SequenceError| match e {
        SequenceError::Storage(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
            format!("{id} is connected (its store is locked); disconnect it first")
        }
        other => other.to_string(),
    };

    let mut report = String::new();
    if reset {
        session.reset_sequence_numbers().await.map_err(explain)?;
        report += &format!("reset {id}\n");
    }
    if let Some(seq) = incoming {
        session.set_next_incoming(seq).await.map_err(explain)?;
    }
    if let Some(seq) = outgoing {
        session.set_next_outgoing(seq).await.map_err(explain)?;
    }
    let numbers = session.sequence_numbers().await.map_err(explain)?;
    report += &format!("{id}: next incoming {}, next outgoing {}", numbers.next_incoming, numbers.next_outgoing);
    Ok(report)
}

#[tokio::main]
#[expect(clippy::too_many_lines, reason = "an example's setup, read top to bottom")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("seqnums") {
        return seqnums(&args[2..]).await;
    }
    if args.get(1).map(String::as_str) == Some("convert-cfg") {
        return convert_cfg(&args[2..]);
    }

    let Args {
        config_file,
        listen,
        config,
        allowed,
        store_dir,
        fsync,
        tls,
        tls_match_comp_id,
        metrics_listen,
        json_logs,
        message_log,
    } = match parse_args(args[1..].iter().cloned()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    if json_logs {
        tracing_subscriber::fmt().json().with_env_filter(filter).init();
    } else {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    }

    // Install the metrics recorder before anything creates metric handles.
    if let Some(addr) = metrics_listen {
        if let Err(e) = PrometheusBuilder::new().with_http_listener(addr).install() {
            error!("cannot start metrics endpoint on {addr}: {e}");
            return ExitCode::FAILURE;
        }
        turbojet::describe_metrics();
        app::describe_metrics();
        info!(%addr, "serving Prometheus metrics at /metrics");
    }
    let message_log =
        match message_log.map(|(dir, retention, compress)| open_message_log(&dir, retention, compress)).transpose() {
            Ok(log) => log,
            Err(e) => {
                error!("{e}");
                return ExitCode::FAILURE;
            }
        };
    let app =
        Arc::new(GatewayApp::new(Arc::new(OrderManager::new())).with_certificate_comp_id_match(tls_match_comp_id));
    if let Some(path) = config_file {
        return serve_file(&path, app, message_log).await;
    }
    let mut config = config;
    config.message_log = message_log;
    let storage: Arc<dyn SessionStorage> = match &store_dir {
        Some(dir) => match DiskStorage::new(dir) {
            Ok(storage) => {
                let storage = storage.with_fsync(fsync);
                info!(dir = %dir.display(), fsync, "persisting sessions to disk");
                Arc::new(storage)
            }
            Err(e) => {
                error!("cannot use store directory {}: {e}", dir.display());
                return ExitCode::FAILURE;
            }
        },
        None => {
            info!("session state is in memory and will be lost on restart; use --store-dir to persist it");
            Arc::new(MemoryStorage::new())
        }
    };
    let tls_mode = tls.as_ref().map_or("off", TlsArgs::describe);
    let tls = match tls {
        Some(args) => {
            match args.load().and_then(|(identity, client_trust)| tls::ServerTls::new(identity, client_trust)) {
                Ok(server) => {
                    reload_on_hangup(args, server.clone());
                    Some(server.acceptor())
                }
                Err(e) => {
                    error!("cannot load TLS configuration: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        None => None,
    };
    let listener = match TcpListener::bind(&listen).await {
        Ok(l) => l,
        Err(e) => {
            error!("failed to bind {listen}: {e}");
            return ExitCode::FAILURE;
        }
    };
    info!(
        addr = %listener.local_addr().map(|a| a.to_string()).unwrap_or(listen),
        comp_id = %config.sender_comp_id,
        begin_string = %config.begin_string,
        tls = tls_mode,
        schedule = %config.schedule.as_ref().map_or("always open".to_string(), |s| s.to_string()),
        holidays = %describe_holidays(config.schedule.as_ref()),
        inbound_limit = %describe_inbound_limit(config.inbound_limit.as_ref()),
        cancel_on_disconnect = ?config.cancel_on_disconnect,
        tls_match_comp_id,
        "FIX gateway listening"
    );

    let mut config = AcceptorConfig::new(config);
    if let Some(allowed) = &allowed {
        config.counterparties = Some(Arc::new(only(allowed)));
    }
    let acceptor = match Acceptor::new(config, storage, app) {
        Ok(acceptor) => acceptor,
        Err(e) => {
            error!("invalid configuration: {e}");
            return ExitCode::FAILURE;
        }
    };
    run(acceptor, vec![listener], tls).await
}

/// Serves `acceptor` on each of `listeners` (with TLS, if given) until a shutdown signal, then
/// logs its sessions out. One acceptor on several listeners shares its sessions and connection
/// limits across them.
async fn run(acceptor: Acceptor, listeners: Vec<TcpListener>, tls: Option<tls::TlsAcceptor>) -> ExitCode {
    let mut serving = tokio::task::JoinSet::new();
    for listener in listeners {
        let (acceptor, tls) = (acceptor.clone(), tls.clone());
        serving.spawn(async move {
            match tls {
                Some(tls) => acceptor.serve_tls(listener, tls).await,
                None => acceptor.serve(listener).await,
            }
        });
    }
    tokio::select! {
        Some(result) = serving.join_next() => {
            let failed = match result {
                Ok(served) => served.err().map(|e| e.to_string()),
                Err(e) => Some(e.to_string()),
            };
            if let Some(e) = failed {
                error!("accept failed: {e}");
                return ExitCode::FAILURE;
            }
        }
        () = shutdown_signal() => {}
    }
    info!("shutting down: logging sessions out (signal again to exit at once)");
    tokio::select! {
        () = acceptor.shutdown(Some("gateway shutting down")) => info!("all sessions closed"),
        () = shutdown_signal() => warn!("exiting without waiting for sessions to log out"),
    }
    ExitCode::SUCCESS
}

/// Serves the acceptor the sessions file at `path` describes, reloading the file on SIGHUP.
async fn serve_file(path: &Path, app: Arc<GatewayApp>, message_log: Option<Arc<dyn MessageLog>>) -> ExitCode {
    let builder = SessionsFile::builder(path);
    let builder = match message_log {
        Some(log) => builder.with_message_log(log),
        None => builder,
    };
    let sessions = match builder.load() {
        Ok(sessions) => sessions,
        Err(e) => {
            error!("cannot use the sessions file: {e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(base) = sessions.base() else {
        error!("{} has no [acceptor]: the gateway runs an acceptor", path.display());
        return ExitCode::FAILURE;
    };
    if !sessions.initiator_names().is_empty() {
        error!("{} has [initiator] sections: the gateway runs only an acceptor", path.display());
        return ExitCode::FAILURE;
    }
    // The application parses FIX 4.2 messages.
    if base.begin_string != "FIX.4.2" {
        error!("the gateway speaks FIX.4.2, but {} has begin_string {}", path.display(), base.begin_string);
        return ExitCode::FAILURE;
    }
    let tls = match sessions.server_tls() {
        Ok(server) => server.map(|server| server.acceptor()),
        Err(e) => {
            error!("cannot load TLS configuration: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut listeners = Vec::new();
    for listen in sessions.listen_addresses() {
        match TcpListener::bind(&listen).await {
            Ok(listener) => listeners.push(listener),
            Err(e) => {
                error!("failed to bind {listen}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let addrs: Vec<String> = listeners.iter().filter_map(|l| l.local_addr().ok()).map(|a| a.to_string()).collect();
    info!(
        ?addrs,
        comp_id = %base.sender_comp_id,
        file = %path.display(),
        counterparties = ?sessions.counterparties(),
        unknown = ?sessions.unknown(),
        tls = tls.is_some(),
        "FIX gateway listening"
    );
    let acceptor = sessions.acceptor(app).expect("the file has [acceptor]");
    reload_file_on_hangup(Arc::new(sessions), acceptor.clone());
    run(acceptor, listeners, tls).await
}

/// On Unix, reloads the sessions file on each SIGHUP, keeping the one in use if it doesn't load.
fn reload_file_on_hangup(sessions: Arc<SessionsFile>, acceptor: Acceptor) {
    #[cfg(unix)]
    tokio::spawn(async move {
        use tokio::signal::unix::{SignalKind, signal};
        let Ok(mut hangup) = signal(SignalKind::hangup()) else {
            warn!("cannot listen for SIGHUP; the sessions file won't be reloaded");
            return;
        };
        while hangup.recv().await.is_some() {
            match sessions.reload(Some(&acceptor), None) {
                Ok(changes) => info!(
                    added = ?changes.added,
                    changed = ?changes.changed,
                    removed = ?changes.removed,
                    logged_out = ?changes.logged_out,
                    "reloaded the sessions file"
                ),
                Err(e) => warn!("keeping the sessions file in use: {e}"),
            }
        }
    });
    #[cfg(not(unix))]
    let _ = (sessions, acceptor);
}

/// On Unix, reloads the TLS certificates from their files on each SIGHUP, the usual signal for
/// it (certbot and cert-manager hooks can send it).
fn reload_on_hangup(args: TlsArgs, server: tls::ServerTls) {
    #[cfg(unix)]
    tokio::spawn(async move {
        use tokio::signal::unix::{SignalKind, signal};
        let Ok(mut hangup) = signal(SignalKind::hangup()) else {
            warn!("cannot listen for SIGHUP; TLS certificates won't be reloaded");
            return;
        };
        while hangup.recv().await.is_some() {
            args.reload(&server);
        }
    });
    #[cfg(not(unix))]
    let _ = (args, server);
}

/// Completes on Ctrl-C (SIGINT) or, on Unix, SIGTERM, which service managers and `docker stop`
/// send.
async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate()).expect("cannot listen for SIGTERM");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}
