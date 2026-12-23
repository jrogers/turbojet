//! A FIXP client and server, in memory, on clocks the tests move: each test pumps what one writes
//! into the other and checks what the applications saw, flow by flow, against FIXP 1.0.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use jiff::{SignedDuration, Timestamp};

use super::*;
use crate::MemoryStorage;
use crate::fields::UtcTimestamp;
use crate::fixp::{ClientConfig, ServerConfig};
use crate::registry::{Receipt, SessionHandle};
use crate::schedule::Clock;
use crate::store::SessionStorage;

/// An application message of another schema: an order, with a body of one number.
struct Order(u64);

impl Encode for Order {
    const TEMPLATE_ID: u16 = 102;

    fn encode_into(&self, out: &mut Vec<u8>) -> Result<(), SbeError> {
        m::MessageHeader { block_length: 8, template_id: 102, schema_id: 1, version: 0 }
            .encode(crate::sbe::reserve(out, m::MessageHeader::SIZE));
        out.extend_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
}

fn order_number(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[8..16].try_into().unwrap())
}

#[derive(Default)]
struct Recorder {
    /// Each order: its number, sequence number and whether retransmitted.
    messages: Mutex<Vec<(u64, Option<u64>, bool)>>,
    established: AtomicUsize,
    not_applied: Mutex<Vec<(u64, u64)>>,
    ended: Mutex<Vec<Ended>>,
    /// The orders marked `maybe_redelivered`.
    redelivered: Mutex<Vec<u64>>,
    /// Answers each order with one of its number plus 1000.
    echo: bool,
    /// Refuses every client.
    refuse: bool,
    /// Panics in `verify`, and in `on_message` for this order once it has replied.
    panic_on: Option<u64>,
}

impl FixpApplication for Recorder {
    fn verify(&self, _client: &ClientLogin<'_>) -> Result<(), String> {
        assert!(self.panic_on != Some(0), "verify panicked");
        if self.refuse { Err("refused".into()) } else { Ok(()) }
    }
    fn on_established(&self, _session: &FixpHandle) {
        self.established.fetch_add(1, Ordering::Relaxed);
    }
    fn on_message(&self, ctx: &mut FixpContext<'_>, msg: Received<'_>) {
        let number = order_number(msg.bytes);
        self.messages.lock().unwrap().push((number, msg.seq, msg.retransmitted));
        if msg.maybe_redelivered {
            self.redelivered.lock().unwrap().push(number);
        }
        if self.echo {
            ctx.send(&Order(number + 1000)).unwrap();
        }
        assert!(self.panic_on != Some(number), "on_message panicked");
    }
    fn on_not_applied(&self, _session: &FixpHandle, from: u64, count: u64) {
        self.not_applied.lock().unwrap().push((from, count));
    }
    fn on_ended(&self, _session: &FixpHandle, how: Ended) {
        self.ended.lock().unwrap().push(how);
    }
}

impl Recorder {
    fn messages(&self) -> Vec<(u64, Option<u64>, bool)> {
        self.messages.lock().unwrap().clone()
    }
    fn ended(&self) -> Vec<Ended> {
        self.ended.lock().unwrap().clone()
    }
}

/// A wall clock the tests move.
#[derive(Clone)]
struct Wall(Arc<Mutex<Timestamp>>);

impl Wall {
    fn new() -> Self {
        Self(Arc::new(Mutex::new("2026-10-06T10:00:00Z".parse().unwrap())))
    }
    fn clock(&self) -> Clock {
        let wall = self.0.clone();
        Clock::from_fn(move || *wall.lock().unwrap())
    }
    fn advance(&self, by: Duration) {
        *self.0.lock().unwrap() += SignedDuration::try_from(by).unwrap();
    }
}

/// One end: what outlives a connection (its registry and store, its application) and the
/// connection's session.
struct End {
    registry: Arc<FixpRegistry>,
    app: Arc<Recorder>,
    config: FixpConfig,
    role: Role,
    session: Option<(FixpSession, CommandReceiver<SbeMessage>)>,
}

impl End {
    fn new(role: Role, wall: &Wall, app: Recorder) -> Self {
        let mut config = FixpConfig::new();
        config.clock = wall.clock();
        let registry = Arc::new(FixpRegistry::with_storage(Arc::new(MemoryStorage::new())));
        Self { registry, app: Arc::new(app), config, role, session: None }
    }

    fn connect(&mut self, now: Instant) {
        let (mut session, commands) =
            FixpSession::new(self.config.clone(), self.role.clone(), self.registry.clone(), self.app.clone(), now)
                .unwrap();
        session.on_connect(now);
        self.session = Some((session, commands));
    }

    fn session(&mut self) -> &mut FixpSession {
        &mut self.session.as_mut().unwrap().0
    }

    /// Hands queued commands to the session, as the driver does once it's established.
    fn take_commands(&mut self, now: Instant) {
        let (session, commands) = self.session.as_mut().unwrap();
        while !session.is_closed() {
            let command = match commands.try_control() {
                Some(command) => command,
                None if session.is_established() => match commands.try_send() {
                    Some(command) => command,
                    None => break,
                },
                None => break,
            };
            session.on_command(command, now);
        }
    }

    /// What it has written since last asked, committed (memory stores commit at once).
    fn written(&mut self) -> Vec<u8> {
        let session = self.session();
        assert!(session.take_commit().is_none(), "memory stores commit at once");
        let out = session.output().to_vec();
        session.clear_output();
        out
    }

    /// Feeds `bytes` in, committing (at once, in a memory store) whenever input waits for a
    /// window to hand messages over in, as the driver does.
    fn feed(&mut self, mut bytes: Vec<u8>, now: Instant) {
        while self.session().feed(&mut bytes, now) {
            assert!(self.session().take_commit().is_none(), "memory stores commit at once");
        }
        assert!(bytes.is_empty() || self.session().is_closed(), "every complete frame is handled");
    }

    fn feed_message(&mut self, msg: &impl Encode, now: Instant) {
        let mut bytes = Vec::new();
        framing::push(&mut bytes, msg).unwrap();
        self.feed(bytes, now);
    }

    fn disconnect(&mut self, now: Instant) {
        if let Some((mut session, _)) = self.session.take() {
            session.on_disconnect(now);
        }
    }

    fn ended(&mut self) -> Option<Ended> {
        self.session().ended
    }
}

/// The names of the messages in `bytes`, for asserting on what was written.
fn written_messages(bytes: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = bytes;
    while let Framed::Message(len) = framing::frame(rest) {
        let message = match m::decode(&rest[framing::HEADER..len]) {
            Ok((message, _)) => format!("{message:?}"),
            Err(_) => "application".to_string(),
        };
        found.push(message.split(['(', ' ']).next().unwrap().to_string());
        rest = &rest[len..];
    }
    found
}

struct Net {
    wall: Wall,
    now: Instant,
    client: End,
    server: End,
}

impl Net {
    fn new() -> Self {
        Self::with(Recorder::default(), Recorder { echo: true, ..Recorder::default() }, |_| {})
    }

    /// A client and server with these applications, both configured by `configure`.
    fn with(client: Recorder, server: Recorder, configure: impl Fn(&mut FixpConfig)) -> Self {
        let wall = Wall::new();
        let mut client = End::new(Role::Client(ClientConfig::new("CLIENT", "SERVER")), &wall, client);
        let mut server = End::new(Role::Server(ServerConfig::new("SERVER")), &wall, server);
        configure(&mut client.config);
        configure(&mut server.config);
        Self { client, server, wall, now: Instant::now() }
    }

    fn connect(&mut self) {
        self.server.connect(self.now);
        self.client.connect(self.now);
        self.pump();
    }

    fn pump(&mut self) {
        self.pump_losing(false, false);
    }

    /// As `pump`, losing what the client (or the server) writes, as a connection that drops it.
    fn pump_losing(&mut self, client_lost: bool, server_lost: bool) {
        for _ in 0..100 {
            let now = self.now;
            self.client.take_commands(now);
            self.server.take_commands(now);
            let from_client = self.client.written();
            let from_server = self.server.written();
            if from_client.is_empty() && from_server.is_empty() {
                return;
            }
            if !client_lost && !from_client.is_empty() && !self.server.session().is_closed() {
                self.server.feed(from_client, now);
            }
            if !server_lost && !from_server.is_empty() && !self.client.session().is_closed() {
                self.client.feed(from_server, now);
            }
        }
        panic!("the ends kept talking");
    }

    fn tick(&mut self, by: Duration) {
        self.now += by;
        self.wall.advance(by);
        let now = self.now;
        self.client.session().on_timer(now);
        self.server.session().on_timer(now);
        self.pump();
    }

    fn reconnect(&mut self) {
        self.client.disconnect(self.now);
        self.server.disconnect(self.now);
        self.connect();
    }

    fn client_handle(&self) -> SessionHandle<SbeMessage> {
        self.client.registry.handle(SessionId::new("FIXP", "CLIENT", "SERVER"))
    }

    fn server_handle(&mut self) -> SessionHandle<SbeMessage> {
        let id = self.server.session().bound.as_ref().unwrap().id.clone();
        self.server.registry.handle(id)
    }

    fn send_order(&self, number: u64) -> Receipt {
        self.client_handle().send(SbeMessage::encode(&Order(number)).unwrap()).unwrap()
    }

    fn server_sends(&mut self, number: u64) {
        drop(self.server_handle().send(SbeMessage::encode(&Order(number)).unwrap()).unwrap());
    }
}

/// The receipt's sequence number.
fn seq_of(mut receipt: Receipt) -> u64 {
    receipt.try_outcome().expect("answered").expect("sent")
}

#[test]
fn a_new_client_negotiates_then_establishes() {
    let mut net = Net::new();
    net.connect();
    assert!(net.client.session().is_established());
    assert!(net.server.session().is_established());
    assert_eq!(net.client.app.established.load(Ordering::Relaxed), 1);
    assert_eq!(net.server.app.established.load(Ordering::Relaxed), 1);
    let id = net.client.session().uuid();
    assert_eq!(id[6] >> 4, 4, "a version 4 UUID");
    assert_eq!(id[8] >> 6, 0b10, "the RFC 4122 variant");
    assert_eq!(net.server.session().uuid(), id);
    assert_eq!(net.server.session().bound.as_ref().unwrap().id.target_comp_id, uuid_text(&id));
}

#[test]
fn each_sequenced_flow_starts_with_a_sequence() {
    let mut net = Net::new();
    net.server.connect(net.now);
    net.client.connect(net.now);
    let now = net.now;
    let negotiate = net.client.written();
    net.server.feed(negotiate, now);
    let response = net.server.written();
    net.client.feed(response, now);
    let establish = net.client.written();
    net.server.feed(establish, now);
    assert_eq!(written_messages(&net.server.written()), ["EstablishmentAck", "Sequence"]);
}

#[test]
fn application_messages_flow_both_ways_with_implicit_sequence_numbers() {
    let mut net = Net::new();
    net.connect();
    let receipts = [net.send_order(1), net.send_order(2)];
    net.pump();
    assert_eq!(receipts.map(seq_of), [1, 2]);
    assert_eq!(net.server.app.messages(), [(1, Some(1), false), (2, Some(2), false)]);
    assert_eq!(net.client.app.messages(), [(1001, Some(1), false), (1002, Some(2), false)]);
}

#[test]
fn a_panic_in_on_message_drops_its_replies_and_the_session_carries_on() {
    let server = Recorder { echo: true, panic_on: Some(2), ..Recorder::default() };
    let mut net = Net::with(Recorder::default(), server, |_| {});
    net.connect();
    let receipts = [net.send_order(1), net.send_order(2), net.send_order(3)];
    net.pump();
    assert_eq!(receipts.map(seq_of), [1, 2, 3]);
    assert!(net.server.session().is_established());
    assert_eq!(net.client.app.messages(), [(1001, Some(1), false), (1003, Some(2), false)]);
}

#[test]
fn a_panic_in_verify_refuses_the_client() {
    let server = Recorder { panic_on: Some(0), ..Recorder::default() };
    let mut net = Net::with(Recorder::default(), server, |_| {});
    net.connect();
    assert!(!net.client.session().is_established());
    assert_eq!(net.server.app.established.load(Ordering::Relaxed), 0);
}

#[test]
fn a_reconnect_establishes_the_same_session_and_carries_on_numbering() {
    let mut net = Net::new();
    net.connect();
    let id = net.client.session().uuid();
    drop(net.send_order(1));
    net.pump();
    net.wall.advance(Duration::from_secs(60));
    net.reconnect();
    assert!(net.client.session().is_established());
    assert_eq!(net.client.session().uuid(), id, "re-established, not renegotiated");
    let receipt = net.send_order(2);
    net.pump();
    assert_eq!(seq_of(receipt), 2);
    assert_eq!(net.server.app.messages().last(), Some(&(2, Some(2), false)));
    assert_eq!(net.client.app.messages().last(), Some(&(1002, Some(2), false)));
}

#[test]
fn what_the_client_missed_is_retransmitted_on_reestablishing() {
    let mut net = Net::new();
    net.connect();
    net.server_sends(7);
    net.pump();
    net.server_sends(8);
    net.server_sends(9);
    net.pump_losing(false, true);
    net.reconnect();
    assert_eq!(net.client.app.messages(), [(7, Some(1), false), (8, Some(2), true), (9, Some(3), true)]);
    net.server_sends(10);
    net.pump();
    assert_eq!(net.client.app.messages().last(), Some(&(10, Some(4), false)));
    assert_eq!(net.client.session().log().next_incoming(), 5);
}

#[test]
fn what_the_server_missed_on_a_recoverable_client_flow_is_retransmitted() {
    let mut net = Net::new();
    net.connect();
    drop(net.send_order(1));
    net.pump();
    drop(net.send_order(2));
    drop(net.send_order(3));
    net.pump_losing(true, false);
    net.reconnect();
    let orders: Vec<_> = net.server.app.messages();
    assert_eq!(orders, [(1, Some(1), false), (2, Some(2), true), (3, Some(3), true)]);
}

#[test]
fn what_the_server_missed_on_an_idempotent_client_flow_is_reported_not_applied() {
    let mut net = Net::with(Recorder::default(), Recorder::default(), |c| c.client_flow = FlowType::Idempotent);
    net.connect();
    drop(net.send_order(1));
    net.pump();
    drop(net.send_order(2));
    drop(net.send_order(3));
    net.pump_losing(true, false);
    net.reconnect();
    assert_eq!(net.client.app.not_applied.lock().unwrap().clone(), [(2, 2)]);
    // NotApplied is an application message: it took the server's first sequence number.
    assert_eq!(net.server.session().log().next_outgoing(), 2);
    drop(net.send_order(4));
    net.pump();
    assert_eq!(net.server.app.messages().last(), Some(&(4, Some(4), false)));
}

#[test]
fn a_large_gap_is_asked_for_in_parts() {
    let mut net = Net::with(Recorder::default(), Recorder::default(), |c| c.max_retransmit = 2);
    net.connect();
    for number in 1..=5 {
        net.server_sends(number);
    }
    net.pump_losing(false, true);
    net.reconnect();
    let seqs: Vec<_> = net.client.app.messages().into_iter().map(|(_, seq, re)| (seq, re)).collect();
    assert_eq!(seqs, (1..=5).map(|s| (Some(s), true)).collect::<Vec<_>>());
    assert_eq!(net.client.session().log().next_incoming(), 6);
}

#[test]
fn unsequenced_flows_carry_no_numbers_and_heartbeat_without_them() {
    let mut net = Net::with(Recorder::default(), Recorder { echo: true, ..Recorder::default() }, |c| {
        c.client_flow = FlowType::Unsequenced;
        c.server_flow = FlowType::Unsequenced;
    });
    net.connect();
    let receipt = net.send_order(1);
    net.pump();
    assert_eq!(seq_of(receipt), 0);
    assert_eq!(net.server.app.messages(), [(1, None, false)]);
    assert_eq!(net.client.app.messages(), [(1001, None, false)]);
    net.now += Duration::from_secs(1);
    let now = net.now;
    net.client.session().on_timer(now);
    assert_eq!(written_messages(&net.client.written()), ["UnsequencedHeartbeat"]);
}

#[test]
fn a_none_flow_carries_no_application_messages() {
    let mut net = Net::with(Recorder::default(), Recorder::default(), |c| c.client_flow = FlowType::None);
    net.connect();
    let mut receipt = net.send_order(1);
    net.pump();
    assert!(matches!(receipt.try_outcome(), Some(Err(Dropped::Rejected(_)))));
    // A client that sends one anyway breaks the protocol.
    let now = net.now;
    net.server.feed_message(&Order(1), now);
    assert_eq!(net.server.ended(), Some(Ended::Error));
}

#[test]
fn a_retransmit_request_on_a_flow_that_isnt_recoverable_ends_the_session() {
    let mut net = Net::with(Recorder::default(), Recorder::default(), |c| c.server_flow = FlowType::Idempotent);
    net.connect();
    let session_id = net.client.session().uuid();
    let request = m::RetransmitRequest { session_id, timestamp: 1, from_seq_no: 1, count: 1 };
    let now = net.now;
    net.server.feed_message(&request, now);
    assert_eq!(net.server.ended(), Some(Ended::Error));
}

#[test]
fn retransmit_requests_are_checked() {
    let mut net = Net::new();
    net.connect();
    for number in 1..=3 {
        net.server_sends(number);
    }
    net.pump();
    let id = net.client.session().uuid();
    let now = net.now;
    let ask = |from_seq_no, count, session_id| m::RetransmitRequest { session_id, timestamp: 1, from_seq_no, count };
    net.server.feed_message(&ask(1, 1001, id), now);
    net.server.feed_message(&ask(1, 1, [9; 16]), now);
    assert_eq!(written_messages(&net.server.written()), ["RestransmitReject", "RestransmitReject"]);
    // Asking for what was never sent is out of bounds, which ends the connection.
    net.server.feed_message(&ask(3, 2, id), now);
    assert_eq!(written_messages(&net.server.written()), ["Terminate"]);
    assert!(!net.server.session().is_established());
}

/// A next sequence number too near the last a `u64` holds ends the connection, on either flow and
/// from a FinishedSending too, with nothing recorded: an idempotent flow would record it, and
/// overflow the in-flight window. The session goes on when reconnected.
#[test]
fn a_sequence_past_the_limit_ends_the_connection() {
    let cases = [(FlowType::Idempotent, true), (FlowType::Recoverable, true), (FlowType::Recoverable, false)];
    for next in [u64::MAX, u64::MAX - DELIVERIES_PER_COMMIT, MAX_NEXT_SEQ_NUM + 1] {
        for ((client_flow, to_server), finished) in cases.into_iter().flat_map(|case| [(case, false), (case, true)]) {
            let mut net = Net::with(Recorder::default(), Recorder::default(), |c| c.client_flow = client_flow);
            net.connect();
            let now = net.now;
            let end = if to_server { &mut net.server } else { &mut net.client };
            let session_id = end.session().uuid();
            if finished {
                end.feed_message(&m::FinishedSending { session_id, last_seq_no: Some(next - 1) }, now);
            } else {
                end.feed_message(&m::Sequence { next_seq_no: next }, now);
            }
            let written = written_messages(&end.written());
            assert_eq!(written, ["Terminate"], "{next}, {client_flow:?}, to server: {to_server}");
            assert_eq!(end.session().log().next_incoming(), 1);
            net.reconnect();
            let receipt = net.send_order(7);
            net.pump();
            assert_eq!(seq_of(receipt), 1);
            assert_eq!(net.server.app.messages(), [(7, Some(1), false)]);
        }
    }
}

/// The highest next sequence number allowed is taken, and messages count on from it.
#[test]
fn a_sequence_at_the_limit_is_taken() {
    let mut net = Net::with(Recorder::default(), Recorder::default(), |c| c.client_flow = FlowType::Idempotent);
    net.connect();
    let now = net.now;
    net.server.feed_message(&m::Sequence { next_seq_no: MAX_NEXT_SEQ_NUM }, now);
    for number in [1, 2] {
        net.server.feed_message(&Order(number), now);
    }
    let expected = [(1, Some(MAX_NEXT_SEQ_NUM), false), (2, Some(MAX_NEXT_SEQ_NUM + 1), false)];
    assert_eq!(net.server.app.messages(), expected);
}

#[test]
fn a_retransmission_no_one_asked_for_ends_the_session() {
    let mut net = Net::new();
    net.connect();
    let id = net.client.session().uuid();
    let now = net.now;
    let retransmission = m::Retransmission { session_id: id, request_timestamp: 1, next_seq_no: 1, count: 0 };
    net.client.feed_message(&retransmission, now);
    assert_eq!(net.client.ended(), Some(Ended::Error));
}

#[test]
fn idle_ends_send_sequences_and_silence_ends_the_connection() {
    let mut net = Net::new();
    net.connect();
    for _ in 0..10 {
        net.tick(Duration::from_secs(1));
    }
    assert!(net.client.session().is_established(), "keepalives kept it up");
    for _ in 0..3 {
        net.now += Duration::from_secs(1);
        let now = net.now;
        net.client.session().on_timer(now);
        let _ = net.client.written();
    }
    assert!(net.client.session().is_closed());
    let code = m::TerminationCode::UnspecifiedError;
    assert_eq!(net.client.app.ended(), [Ended::TerminatedByUs(code)]);
}

#[test]
fn a_terminate_is_answered_and_both_ends_close() {
    let mut net = Net::new();
    net.connect();
    net.client_handle().logout(None).unwrap();
    net.pump();
    assert!(net.client.session().is_closed());
    assert!(net.server.session().is_closed());
    let finished = m::TerminationCode::Finished;
    assert_eq!(net.client.app.ended(), [Ended::TerminatedByUs(finished)]);
    assert_eq!(net.server.app.ended(), [Ended::TerminatedByCounterparty(finished)]);
}

#[test]
fn negotiation_is_refused_for_credentials_clock_or_flow() {
    let mut net = Net::with(Recorder::default(), Recorder { refuse: true, ..Recorder::default() }, |_| {});
    net.connect();
    assert_eq!(net.client.ended(), Some(Ended::NegotiationRejected(m::NegotiationRejectCode::Credentials)));
    assert_eq!(net.client.app.established.load(Ordering::Relaxed), 0);

    let mut net = Net::new();
    let skewed = Wall::new();
    skewed.advance(Duration::from_secs(600));
    net.client.config.clock = skewed.clock();
    net.connect();
    assert_eq!(net.client.ended(), Some(Ended::NegotiationRejected(m::NegotiationRejectCode::Unspecified)));

    let mut net = Net::new();
    net.client.config.client_flow = FlowType::Idempotent;
    net.connect();
    let code = m::NegotiationRejectCode::FlowTypeNotSupported;
    assert_eq!(net.client.ended(), Some(Ended::NegotiationRejected(code)));
}

#[test]
fn a_client_refuses_a_server_flow_it_didnt_agree() {
    let mut net = Net::new();
    net.client.config.server_flow = FlowType::Idempotent;
    net.connect();
    assert_eq!(net.client.ended(), Some(Ended::Error));
}

#[test]
fn a_session_id_is_negotiated_once() {
    let mut net = Net::new();
    net.connect();
    // The client lost its state but its clock didn't move: the same ID again.
    net.client.disconnect(net.now);
    net.server.disconnect(net.now);
    net.client.registry = Arc::new(FixpRegistry::with_storage(Arc::new(MemoryStorage::new())));
    net.connect();
    let code = m::NegotiationRejectCode::DuplicateId;
    assert_eq!(net.client.ended(), Some(Ended::NegotiationRejected(code)));
    // The spent ID is dropped: the next connection negotiates another.
    net.wall.advance(Duration::from_secs(1));
    net.reconnect();
    assert!(net.client.session().is_established());
}

#[test]
fn a_session_the_server_doesnt_know_is_negotiated_again() {
    let mut net = Net::new();
    net.connect();
    let first = net.client.session().uuid();
    net.client.disconnect(net.now);
    net.server.disconnect(net.now);
    net.server.registry = Arc::new(FixpRegistry::with_storage(Arc::new(MemoryStorage::new())));
    net.connect();
    let code = m::EstablishmentRejectCode::Unnegotiated;
    assert_eq!(net.client.ended(), Some(Ended::EstablishmentRejected(code)));
    net.wall.advance(Duration::from_secs(5));
    net.reconnect();
    assert!(net.client.session().is_established());
    assert_ne!(net.client.session().uuid(), first, "a new session");
}

#[test]
fn a_client_on_disk_establishes_the_session_it_negotiated() {
    // The session ID comes from the log's creation time to the nanosecond, which DiskStorage
    // writes as text: it must keep every digit, or the next connection derives another ID.
    let dir = tempfile::tempdir().unwrap();
    let mut net = Net::new();
    net.wall.advance(Duration::from_nanos(123_456_789));
    let disk = crate::DiskStorage::new(dir.path()).unwrap().with_fsync(false);
    net.client.registry = Arc::new(FixpRegistry::with_storage(Arc::new(disk)));
    net.connect();
    let first = net.client.session().uuid();
    net.reconnect();
    assert!(net.client.session().is_established(), "{:?}", net.client.ended());
    assert_eq!(net.client.session().uuid(), first);
}

/// The server sent 1 and 2, which the client lost with the connection; on the next, the client
/// learns of the gap, and 3 arrives live before the retransmission it asks for.
fn a_gap_with_a_live_message_behind_it(net: &mut Net) {
    net.connect();
    net.server_sends(1);
    net.server_sends(2);
    net.pump_losing(false, true);
    net.client.disconnect(net.now);
    net.server.disconnect(net.now);
    let now = net.now;
    net.server.connect(now);
    net.client.connect(now);
    let establish = net.client.written();
    net.server.feed(establish, now);
    net.server_sends(3);
    net.server.take_commands(now);
    let ack_and_order = net.server.written();
    net.client.feed(ack_and_order, now);
}

#[test]
fn live_messages_behind_a_gap_are_delivered_in_order_once_it_fills() {
    let mut net = Net::new();
    a_gap_with_a_live_message_behind_it(&mut net);
    assert!(net.client.app.messages().is_empty(), "3 waits for 1 and 2");
    net.pump();
    assert_eq!(net.client.app.messages(), [(1, Some(1), true), (2, Some(2), true), (3, Some(3), false)]);
}

#[test]
fn live_messages_behind_a_gap_arent_delivered_twice_after_a_reconnect() {
    // Held, not delivered, when the connection drops: asked for again on the next, once.
    let mut net = Net::new();
    a_gap_with_a_live_message_behind_it(&mut net);
    net.reconnect();
    assert_eq!(net.client.app.messages(), [(1, Some(1), true), (2, Some(2), true), (3, Some(3), true)]);
}

/// A store (memory, by default) whose logs fail `record_outgoing`, or `set_next_incoming`, while
/// told to, with `applies` after making the change, as a write that reached the store before it
/// failed.
#[derive(Clone)]
struct Flaky {
    inner: Arc<dyn SessionStorage>,
    fail_records: Arc<AtomicBool>,
    fail_incoming: Arc<AtomicBool>,
    applies: Arc<AtomicBool>,
}

impl Default for Flaky {
    fn default() -> Self {
        Self::over(Arc::new(MemoryStorage::new()))
    }
}

impl Flaky {
    fn over(inner: Arc<dyn SessionStorage>) -> Self {
        Self { inner, fail_records: Arc::default(), fail_incoming: Arc::default(), applies: Arc::default() }
    }
}

struct FlakyLog {
    inner: Box<dyn StoredSession>,
    store: Flaky,
}

impl SessionStorage for Flaky {
    fn open(&self, id: &SessionId) -> io::Result<Box<dyn StoredSession>> {
        Ok(Box::new(FlakyLog { inner: self.inner.open(id)?, store: self.clone() }))
    }
    fn is_durable(&self) -> bool {
        false
    }
}

impl StoredSession for FlakyLog {
    fn next_outgoing(&self) -> u64 {
        self.inner.next_outgoing()
    }
    fn next_incoming(&self) -> u64 {
        self.inner.next_incoming()
    }
    fn set_next_incoming(&mut self, seq: u64) -> io::Result<()> {
        if self.store.fail_incoming.load(Ordering::Relaxed) {
            if self.store.applies.load(Ordering::Relaxed) {
                self.inner.set_next_incoming(seq)?;
            }
            return Err(io::Error::other("disk full"));
        }
        self.inner.set_next_incoming(seq)
    }
    fn commit(&mut self) -> io::Result<Option<Commit>> {
        self.inner.commit()
    }
    fn record_outgoing(&mut self, seq: u64, msg: Option<&[u8]>) -> io::Result<()> {
        if self.store.fail_records.load(Ordering::Relaxed) {
            return Err(io::Error::other("disk full"));
        }
        self.inner.record_outgoing(seq, msg)
    }
    fn sent_messages(&mut self, begin: u64, end: u64) -> io::Result<SentMessages> {
        self.inner.sent_messages(begin, end)
    }
    fn reset(&mut self) -> io::Result<()> {
        self.inner.reset()
    }
    fn created_at(&self) -> Option<UtcTimestamp> {
        self.inner.created_at()
    }
    fn set_created_at(&mut self, at: UtcTimestamp) -> io::Result<()> {
        self.inner.set_created_at(at)
    }
    fn in_flight(&self) -> Option<u64> {
        self.inner.in_flight()
    }
    fn set_in_flight(&mut self, seq: u64) -> io::Result<()> {
        self.inner.set_in_flight(seq)
    }
}

#[test]
fn an_idempotent_gap_is_reported_even_if_the_first_report_fails_to_store() {
    // The server can't store its NotApplied, so it ends the connection: it must not have moved
    // past the gap, or the next connection never reports it.
    let mut net = Net::new();
    net.client.config.client_flow = FlowType::Idempotent;
    net.server.config.client_flow = FlowType::Idempotent;
    let flaky = Flaky::default();
    net.server.registry = Arc::new(FixpRegistry::with_storage(Arc::new(flaky.clone())));
    net.connect();
    drop(net.send_order(1));
    net.pump_losing(true, false);
    net.client.disconnect(net.now);
    net.server.disconnect(net.now);
    flaky.fail_records.store(true, Ordering::Relaxed);
    net.connect();
    assert_eq!(net.server.ended(), Some(Ended::Error));
    flaky.fail_records.store(false, Ordering::Relaxed);
    net.reconnect();
    assert_eq!(*net.client.app.not_applied.lock().unwrap(), [(1, 1)]);
}

#[test]
fn a_message_whose_number_fails_to_store_comes_again_marked() {
    // Handed over, then not recorded: retransmitted on the next connection, marked.
    let mut net = Net::new();
    let flaky = Flaky::default();
    net.client.registry = Arc::new(FixpRegistry::with_storage(Arc::new(flaky.clone())));
    net.connect();
    flaky.fail_incoming.store(true, Ordering::Relaxed);
    net.server_sends(1);
    net.pump();
    assert_eq!(net.client.ended(), Some(Ended::Error));
    flaky.fail_incoming.store(false, Ordering::Relaxed);
    net.reconnect();
    assert_eq!(net.client.app.messages(), [(1, Some(1), false), (1, Some(1), true)]);
    assert_eq!(*net.client.app.redelivered.lock().unwrap(), [1]);
}

#[test]
fn a_message_handed_over_but_not_recorded_comes_again_marked() {
    // DiskStorage keeps changes until they're committed: losing the connection after handing 2
    // over, before the commit, loses the record of it, but not the window marked in flight.
    let dir = tempfile::tempdir().unwrap();
    let mut net = Net::new();
    let disk = crate::DiskStorage::new(dir.path()).unwrap().with_fsync(false);
    net.client.registry = Arc::new(FixpRegistry::with_storage(Arc::new(disk)));
    net.connect();
    net.server_sends(1);
    net.pump();
    net.server_sends(2);
    let now = net.now;
    net.server.take_commands(now);
    let order = net.server.written();
    net.client.feed(order, now);
    net.reconnect();
    let messages = net.client.app.messages();
    assert_eq!(messages, [(1, Some(1), false), (2, Some(2), false), (2, Some(2), true)]);
    assert_eq!(*net.client.app.redelivered.lock().unwrap(), [2]);
    // Recorded this time, and the marker cleared or moved on: nothing more comes again.
    net.reconnect();
    assert_eq!(net.client.app.messages().len(), 3);
}

#[test]
fn a_clean_close_keeps_a_recovered_window_still_to_come() {
    // 2 was handed over but not recorded; the next connection ends cleanly before it comes
    // again, so the marker must survive for the one after.
    let dir = tempfile::tempdir().unwrap();
    let mut net = Net::new();
    let disk = crate::DiskStorage::new(dir.path()).unwrap().with_fsync(false);
    net.client.registry = Arc::new(FixpRegistry::with_storage(Arc::new(disk)));
    net.connect();
    net.server_sends(1);
    net.pump();
    net.server_sends(2);
    let now = net.now;
    net.server.take_commands(now);
    let order = net.server.written();
    net.client.feed(order, now);
    net.client.disconnect(net.now);
    net.server.disconnect(net.now);
    // Established, its request for 2 lost, then terminated cleanly.
    net.server.connect(now);
    net.client.connect(now);
    net.pump_losing(true, false);
    let handle = net.client_handle();
    handle.logout(None).unwrap();
    net.pump_losing(false, true);
    net.client.take_commands(now);
    let id = net.client.session().uuid();
    net.client.feed_message(&m::Terminate { session_id: id, code: m::TerminationCode::Finished, reason: b"" }, now);
    assert!(net.client.session().is_closed());
    net.client.written();
    net.reconnect();
    assert_eq!(*net.client.app.redelivered.lock().unwrap(), [2]);
}

#[test]
fn nothing_is_committed_once_the_store_has_failed() {
    // 2 and 3 were handed over but never recorded. Handing 2 over again, recording it reaches the
    // store but fails, clearing the marker: committing that would leave 3 to come unmarked.
    // The client answers each order, so the batch that fails has its reply to commit too.
    let dir = tempfile::tempdir().unwrap();
    let echo = Recorder { echo: true, ..Recorder::default() };
    let mut net = Net::with(echo, Recorder::default(), |_| {});
    let flaky = Flaky::over(Arc::new(crate::DiskStorage::new(dir.path()).unwrap().with_fsync(false)));
    net.client.registry = Arc::new(FixpRegistry::with_storage(Arc::new(flaky.clone())));
    net.connect();
    net.server_sends(1);
    net.pump();
    net.server_sends(2);
    net.server_sends(3);
    let now = net.now;
    net.server.take_commands(now);
    let orders = net.server.written();
    net.client.feed(orders, now);
    net.client.disconnect(net.now);
    net.server.disconnect(net.now);
    flaky.applies.store(true, Ordering::Relaxed);
    flaky.fail_incoming.store(true, Ordering::Relaxed);
    net.connect();
    assert_eq!(net.client.ended(), Some(Ended::Error));
    flaky.fail_incoming.store(false, Ordering::Relaxed);
    net.reconnect();
    assert_eq!(*net.client.app.redelivered.lock().unwrap(), [2, 2, 3]);
}

#[test]
fn finishing_sends_finished_sending_and_finalizes_once_received() {
    let mut net = Net::new();
    net.connect();
    let first = net.client.session().uuid();
    let receipt = net.send_order(1);
    net.client_handle().finish().unwrap();
    net.pump();
    assert_eq!(seq_of(receipt), 1, "sent before finishing");
    assert_eq!(net.server.app.messages(), [(1, Some(1), false)]);
    assert_eq!(net.client.ended(), Some(Ended::Finalized));
    assert_eq!(net.server.ended(), Some(Ended::Finalized));
    // Finalized: the next connection negotiates a new session.
    net.wall.advance(Duration::from_secs(1));
    net.reconnect();
    assert!(net.client.session().is_established());
    assert_ne!(net.client.session().uuid(), first);
}

#[test]
fn a_finishing_session_refuses_sends_and_repeats_finished_sending_as_its_keepalive() {
    let mut net = Net::new();
    net.connect();
    net.client_handle().finish().unwrap();
    let now = net.now;
    net.client.take_commands(now);
    assert_eq!(written_messages(&net.client.written()), ["FinishedSending"]);
    let mut late = net.send_order(2);
    net.client.take_commands(now);
    assert_eq!(late.try_outcome(), Some(Err(Dropped::LoggingOut)));
    let later = now + net.client.config.keepalive;
    net.client.session().on_timer(later);
    assert_eq!(written_messages(&net.client.written()), ["FinishedSending"]);
}

#[test]
fn having_answered_finished_receiving_a_session_sends_nothing_more() {
    // The session ends with this connection: a message sent now would be lost with it.
    let mut net = Net::new();
    net.connect();
    let id = net.client.session().uuid();
    let now = net.now;
    net.client.feed_message(&m::FinishedSending { session_id: id, last_seq_no: Some(0) }, now);
    assert_eq!(written_messages(&net.client.written()), ["FinishedReceiving"]);
    let mut late = net.send_order(1);
    net.client.take_commands(now);
    assert_eq!(late.try_outcome(), Some(Err(Dropped::LoggingOut)));
    assert!(net.client.written().is_empty());
}

#[test]
fn a_finishing_session_that_logs_out_still_takes_what_comes_before_finished_receiving() {
    // The client finishes, then logs out before the answer. The server answers FinishedReceiving
    // and takes the client's Terminate as the end of finalization, so what it sent before must
    // be handled, or it's lost with the session.
    let mut net = Net::new();
    net.connect();
    let now = net.now;
    net.client_handle().finish().unwrap();
    net.client.take_commands(now);
    let finished = net.client.written();
    net.client_handle().logout(None).unwrap();
    net.client.take_commands(now);
    let terminate = net.client.written();
    net.server_sends(1);
    net.server.take_commands(now);
    let order = net.server.written();
    net.client.feed(order, now);
    net.server.feed([finished, terminate].concat(), now);
    let answers = net.server.written();
    net.client.feed(answers, now);
    assert_eq!(net.client.app.messages(), [(1, Some(1), false)]);
    assert_eq!(net.server.ended(), Some(Ended::Finalized));
    assert_eq!(net.client.ended(), Some(Ended::Finalized));
}

#[test]
fn finished_sending_is_answered_once_everything_has_arrived_and_ends_the_session() {
    let mut net = Net::new();
    net.connect();
    net.server_sends(1);
    net.server_sends(2);
    net.pump_losing(false, true);
    let id = net.client.session().uuid();
    let now = net.now;
    // The server finishes after message 2, which the client never got: it asks, then answers.
    net.client.feed_message(&m::FinishedSending { session_id: id, last_seq_no: Some(2) }, now);
    assert_eq!(written_messages(&net.client.written()), ["RetransmitRequest"]);
    let retransmission = m::Retransmission { session_id: id, request_timestamp: 1, next_seq_no: 1, count: 2 };
    net.client.feed_message(&retransmission, now);
    net.client.feed_message(&Order(1), now);
    net.client.feed_message(&Order(2), now);
    assert_eq!(written_messages(&net.client.written()), ["FinishedReceiving"]);
    net.client.feed_message(&m::Terminate { session_id: id, code: m::TerminationCode::Finished, reason: b"" }, now);
    assert_eq!(net.client.ended(), Some(Ended::Finalized));
    // Finalized: the next connection negotiates a new session.
    net.wall.advance(Duration::from_secs(1));
    net.client.disconnect(net.now);
    net.server.disconnect(net.now);
    net.connect();
    assert_ne!(net.client.session().uuid(), id);
}

#[test]
fn application_messages_after_our_terminate_are_ignored() {
    // The counterparty sent them before our Terminate reached it: not a protocol error.
    let mut net = Net::new();
    net.connect();
    let now = net.now;
    net.server.session().on_shutdown(now);
    net.server.feed_message(&Order(1), now);
    assert!(!net.server.session().is_closed(), "{:?}", net.server.ended());
    assert!(net.server.app.messages().is_empty());
    let id = net.server.session().uuid();
    net.server.feed_message(&m::Terminate { session_id: id, code: m::TerminationCode::Finished, reason: b"" }, now);
    assert_eq!(net.server.ended(), Some(Ended::TerminatedByUs(m::TerminationCode::Finished)));
}

#[test]
fn garbled_framing_ends_the_connection() {
    let mut net = Net::new();
    net.connect();
    let now = net.now;
    net.server.feed(vec![0, 0, 0, 20, 0xCA, 0xFE, 0, 0], now);
    assert_eq!(net.server.ended(), Some(Ended::Error));
    assert_eq!(net.server.app.ended(), [Ended::Error]);
}

/// Every message a [`MessageLog`] saw: inbound or not, the session it named, the frame.
#[derive(Debug, Default)]
struct Logged(Mutex<Vec<Entry>>);

type Entry = (bool, Option<String>, Vec<u8>);

impl MessageLog for Logged {
    fn inbound(&self, session: Option<&SessionId>, frame: &[u8]) {
        self.0.lock().unwrap().push((true, session.map(ToString::to_string), frame.to_vec()));
    }
    fn outbound(&self, session: Option<&SessionId>, frame: &[u8]) {
        self.0.lock().unwrap().push((false, session.map(ToString::to_string), frame.to_vec()));
    }
}

impl Logged {
    /// Each message's direction and name, in the order seen, but for `Sequence`s, which each end
    /// sends once established, in either order; each entry checked to be one whole frame, header
    /// and all.
    fn messages(&self) -> Vec<(bool, String)> {
        let entries = self.0.lock().unwrap();
        for (_, _, frame) in entries.iter() {
            assert!(matches!(framing::frame(frame), Framed::Message(len) if len == frame.len()), "{frame:?}");
        }
        let named = entries.iter().map(|(inbound, _, frame)| (*inbound, written_messages(frame).remove(0)));
        named.filter(|(_, name)| name != "Sequence").collect()
    }

    /// The frames that went one way, end to end.
    fn bytes(&self, inbound: bool) -> Vec<u8> {
        let entries = self.0.lock().unwrap();
        entries.iter().filter(|(i, ..)| *i == inbound).flat_map(|(_, _, frame)| frame.clone()).collect()
    }
}

/// Waits, up to 5 s, until `done`.
async fn until(done: impl Fn() -> bool) {
    tokio::time::timeout(Duration::from_secs(5), async {
        while !done() {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .expect("in time");
}

/// Over the driver, each end's log sees what it reads and writes, in the order they cross the
/// wire, as the exact bytes the other end's log saw go out; the server's names no session until
/// the client's `Negotiate` binds it.
#[tokio::test]
async fn the_message_log_sees_both_directions_on_the_wire() {
    let (client_stream, server_stream) = tokio::io::duplex(64 * 1024);
    let net = Net::new();
    let (client_log, server_log) = (Arc::new(Logged::default()), Arc::new(Logged::default()));
    let start = |end: &End, stream, log: &Arc<Logged>| {
        let mut config = end.config.clone();
        config.message_log = Some(log.clone());
        let (session, commands) =
            FixpSession::new(config, end.role.clone(), end.registry.clone(), end.app.clone(), Instant::now()).unwrap();
        tokio::spawn(super::super::run(stream, session, commands))
    };
    let server_task = start(&net.server, server_stream, &server_log);
    let client_task = start(&net.client, client_stream, &client_log);
    until(|| net.client.app.established.load(Ordering::Relaxed) == 1).await;
    drop(net.send_order(7));
    until(|| !net.client.app.messages().is_empty()).await;
    net.client_handle().logout(None).unwrap();
    client_task.await.unwrap().unwrap();
    server_task.await.unwrap().unwrap();

    let expected = [
        (true, "Negotiate"),
        (false, "NegotiationResponse"),
        (true, "Establish"),
        (false, "EstablishmentAck"),
        (true, "application"),
        (false, "application"),
        (true, "Terminate"),
        (false, "Terminate"),
    ];
    let expected: Vec<_> = expected.into_iter().map(|(inbound, name)| (inbound, name.to_string())).collect();
    assert_eq!(server_log.messages(), expected);
    let mirrored: Vec<_> = expected.into_iter().map(|(inbound, name)| (!inbound, name)).collect();
    assert_eq!(client_log.messages(), mirrored);
    assert_eq!(client_log.bytes(false), server_log.bytes(true));
    assert_eq!(server_log.bytes(false), client_log.bytes(true));
    let server_sessions: Vec<_> = server_log.0.lock().unwrap().iter().map(|(_, id, _)| id.clone()).collect();
    // The Negotiate that binds it too, logged once it has.
    assert!(server_sessions.iter().all(|id| id.as_deref().is_some_and(|id| id.starts_with("FIXP:SERVER->"))));
    let client_sessions: Vec<_> = client_log.0.lock().unwrap().iter().map(|(_, id, _)| id.clone()).collect();
    assert!(client_sessions.iter().all(|id| id.as_deref() == Some("FIXP:CLIENT->SERVER")), "{client_sessions:?}");
}
