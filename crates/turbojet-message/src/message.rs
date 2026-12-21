//! The raw FIX message (an ordered tag/value list), typed access to its fields, and the
//! [`FixMessage`] trait implemented by the typed messages in `turbojet::admin` and the generated
//! `turbojet-fix` crate, e.g. `turbojet_fix::fix42`.

use std::fmt;
use std::marker::PhantomData;

use crate::codec::push_digits;
use crate::fields::{FieldRef, FromFix, MsgType, SessionRejectReason, ToFix, ValueError};

mod data;

pub use data::DataFields;

/// FIX field delimiter.
pub const SOH: u8 = 0x01;

/// Tag numbers of the fields this crate reads or writes itself. Each generated version crate
/// has a `tags` module for every field in its dictionary, e.g. `turbojet_fix::fix42::tags`.
pub mod tags {
    /// Account(1).
    pub const ACCOUNT: u32 = 1;
    /// AvgPx(6).
    pub const AVG_PX: u32 = 6;
    /// BeginSeqNo(7).
    pub const BEGIN_SEQ_NO: u32 = 7;
    /// BeginString(8).
    pub const BEGIN_STRING: u32 = 8;
    /// BodyLength(9).
    pub const BODY_LENGTH: u32 = 9;
    /// CheckSum(10).
    pub const CHECK_SUM: u32 = 10;
    /// ClOrdID(11).
    pub const CL_ORD_ID: u32 = 11;
    /// CumQty(14).
    pub const CUM_QTY: u32 = 14;
    /// EndSeqNo(16).
    pub const END_SEQ_NO: u32 = 16;
    /// ExecID(17).
    pub const EXEC_ID: u32 = 17;
    /// ExecTransType(20).
    pub const EXEC_TRANS_TYPE: u32 = 20;
    /// HandlInst(21).
    pub const HANDL_INST: u32 = 21;
    /// LastPx(31).
    pub const LAST_PX: u32 = 31;
    /// LastShares(32), LastQty from FIX 4.3 on.
    pub const LAST_SHARES: u32 = 32;
    /// MsgSeqNum(34).
    pub const MSG_SEQ_NUM: u32 = 34;
    /// MsgType(35).
    pub const MSG_TYPE: u32 = 35;
    /// NewSeqNo(36).
    pub const NEW_SEQ_NO: u32 = 36;
    /// OrderID(37).
    pub const ORDER_ID: u32 = 37;
    /// OrderQty(38).
    pub const ORDER_QTY: u32 = 38;
    /// OrdStatus(39).
    pub const ORD_STATUS: u32 = 39;
    /// OrdType(40).
    pub const ORD_TYPE: u32 = 40;
    /// OrigClOrdID(41).
    pub const ORIG_CL_ORD_ID: u32 = 41;
    /// PossDupFlag(43).
    pub const POSS_DUP_FLAG: u32 = 43;
    /// Price(44).
    pub const PRICE: u32 = 44;
    /// RefSeqNum(45).
    pub const REF_SEQ_NUM: u32 = 45;
    /// SenderCompID(49).
    pub const SENDER_COMP_ID: u32 = 49;
    /// SenderSubID(50).
    pub const SENDER_SUB_ID: u32 = 50;
    /// SendingTime(52).
    pub const SENDING_TIME: u32 = 52;
    /// Side(54).
    pub const SIDE: u32 = 54;
    /// Symbol(55).
    pub const SYMBOL: u32 = 55;
    /// TargetCompID(56).
    pub const TARGET_COMP_ID: u32 = 56;
    /// TargetSubID(57).
    pub const TARGET_SUB_ID: u32 = 57;
    /// Text(58).
    pub const TEXT: u32 = 58;
    /// TimeInForce(59).
    pub const TIME_IN_FORCE: u32 = 59;
    /// TransactTime(60).
    pub const TRANSACT_TIME: u32 = 60;
    /// NoAllocs(78).
    pub const NO_ALLOCS: u32 = 78;
    /// AllocAccount(79).
    pub const ALLOC_ACCOUNT: u32 = 79;
    /// AllocShares(80), AllocQty from FIX 4.3 on.
    pub const ALLOC_SHARES: u32 = 80;
    /// SecureDataLen(90).
    pub const SECURE_DATA_LEN: u32 = 90;
    /// SecureData(91).
    pub const SECURE_DATA: u32 = 91;
    /// RawDataLength(95).
    pub const RAW_DATA_LENGTH: u32 = 95;
    /// RawData(96).
    pub const RAW_DATA: u32 = 96;
    /// PossResend(97).
    pub const POSS_RESEND: u32 = 97;
    /// EncryptMethod(98).
    pub const ENCRYPT_METHOD: u32 = 98;
    /// CxlRejReason(102).
    pub const CXL_REJ_REASON: u32 = 102;
    /// OrdRejReason(103).
    pub const ORD_REJ_REASON: u32 = 103;
    /// HeartBtInt(108).
    pub const HEART_BT_INT: u32 = 108;
    /// TestReqID(112).
    pub const TEST_REQ_ID: u32 = 112;
    /// OnBehalfOfCompID(115).
    pub const ON_BEHALF_OF_COMP_ID: u32 = 115;
    /// OnBehalfOfSubID(116).
    pub const ON_BEHALF_OF_SUB_ID: u32 = 116;
    /// OrigSendingTime(122).
    pub const ORIG_SENDING_TIME: u32 = 122;
    /// GapFillFlag(123).
    pub const GAP_FILL_FLAG: u32 = 123;
    /// DeliverToCompID(128).
    pub const DELIVER_TO_COMP_ID: u32 = 128;
    /// DeliverToSubID(129).
    pub const DELIVER_TO_SUB_ID: u32 = 129;
    /// ResetSeqNumFlag(141).
    pub const RESET_SEQ_NUM_FLAG: u32 = 141;
    /// SenderLocationID(142).
    pub const SENDER_LOCATION_ID: u32 = 142;
    /// TargetLocationID(143).
    pub const TARGET_LOCATION_ID: u32 = 143;
    /// OnBehalfOfLocationID(144).
    pub const ON_BEHALF_OF_LOCATION_ID: u32 = 144;
    /// DeliverToLocationID(145).
    pub const DELIVER_TO_LOCATION_ID: u32 = 145;
    /// ExecType(150).
    pub const EXEC_TYPE: u32 = 150;
    /// LeavesQty(151).
    pub const LEAVES_QTY: u32 = 151;
    /// XmlDataLen(212).
    pub const XML_DATA_LEN: u32 = 212;
    /// XmlData(213).
    pub const XML_DATA: u32 = 213;
    /// TradingSessionID(336).
    pub const TRADING_SESSION_ID: u32 = 336;
    /// ContraTrader(337).
    pub const CONTRA_TRADER: u32 = 337;
    /// MessageEncoding(347).
    pub const MESSAGE_ENCODING: u32 = 347;
    /// LastMsgSeqNumProcessed(369).
    pub const LAST_MSG_SEQ_NUM_PROCESSED: u32 = 369;
    /// OnBehalfOfSendingTime(370).
    pub const ON_BEHALF_OF_SENDING_TIME: u32 = 370;
    /// RefTagID(371).
    pub const REF_TAG_ID: u32 = 371;
    /// RefMsgType(372).
    pub const REF_MSG_TYPE: u32 = 372;
    /// SessionRejectReason(373).
    pub const SESSION_REJECT_REASON: u32 = 373;
    /// ContraBroker(375).
    pub const CONTRA_BROKER: u32 = 375;
    /// BusinessRejectRefID(379).
    pub const BUSINESS_REJECT_REF_ID: u32 = 379;
    /// BusinessRejectReason(380).
    pub const BUSINESS_REJECT_REASON: u32 = 380;
    /// NoContraBrokers(382).
    pub const NO_CONTRA_BROKERS: u32 = 382;
    /// NoTradingSessions(386).
    pub const NO_TRADING_SESSIONS: u32 = 386;
    /// CxlRejResponseTo(434).
    pub const CXL_REJ_RESPONSE_TO: u32 = 434;
    /// ContraTradeQty(437).
    pub const CONTRA_TRADE_QTY: u32 = 437;
    /// ContraTradeTime(438).
    pub const CONTRA_TRADE_TIME: u32 = 438;
    /// Username(553).
    pub const USERNAME: u32 = 553;
    /// Password(554).
    pub const PASSWORD: u32 = 554;
    /// NoHops(627).
    pub const NO_HOPS: u32 = 627;
    /// HopCompID(628).
    pub const HOP_COMP_ID: u32 = 628;
    /// HopSendingTime(629).
    pub const HOP_SENDING_TIME: u32 = 629;
    /// HopRefID(630).
    pub const HOP_REF_ID: u32 = 630;
    /// NextExpectedMsgSeqNum(789).
    pub const NEXT_EXPECTED_MSG_SEQ_NUM: u32 = 789;
    /// NewPassword(925).
    pub const NEW_PASSWORD: u32 = 925;
    /// ApplVerID(1128).
    pub const APPL_VER_ID: u32 = 1128;
    /// CstmApplVerID(1129).
    pub const CSTM_APPL_VER_ID: u32 = 1129;
    /// RefApplVerID(1130).
    pub const REF_APPL_VER_ID: u32 = 1130;
    /// RefCstmApplVerID(1131).
    pub const REF_CSTM_APPL_VER_ID: u32 = 1131;
    /// DefaultApplVerID(1137).
    pub const DEFAULT_APPL_VER_ID: u32 = 1137;
    /// ApplExtID(1156).
    pub const APPL_EXT_ID: u32 = 1156;
    /// EncryptedPassword(1402).
    pub const ENCRYPTED_PASSWORD: u32 = 1402;
    /// EncryptedNewPassword(1404).
    pub const ENCRYPTED_NEW_PASSWORD: u32 = 1404;
    /// RefApplExtID(1406).
    pub const REF_APPL_EXT_ID: u32 = 1406;
}

/// Tags that belong to the standard header or trailer rather than the body, including FIXT.1.1's
/// application version fields: ApplVerID(1128), CstmApplVerID(1129) and ApplExtID(1156), and the
/// routing fields (OnBehalfOf and DeliverTo). This doesn't depend on the version, so all of them
/// count as header fields on every version. The signature fields of the trailer aren't included.
pub fn is_header_or_trailer(tag: u32) -> bool {
    use tags::*;
    matches!(
        tag,
        BEGIN_STRING
            | BODY_LENGTH
            | CHECK_SUM
            | MSG_SEQ_NUM
            | MSG_TYPE
            | POSS_DUP_FLAG
            | SENDER_COMP_ID
            | SENDING_TIME
            | TARGET_COMP_ID
            | POSS_RESEND
            | ORIG_SENDING_TIME
            | APPL_VER_ID
            | CSTM_APPL_VER_ID
            | APPL_EXT_ID
            // The rest of the standard header: routing, sub- and location IDs, and the like.
            | SENDER_SUB_ID
            | TARGET_SUB_ID
            | SENDER_LOCATION_ID
            | TARGET_LOCATION_ID
            | ON_BEHALF_OF_COMP_ID
            | ON_BEHALF_OF_SUB_ID
            | ON_BEHALF_OF_LOCATION_ID
            | DELIVER_TO_COMP_ID
            | DELIVER_TO_SUB_ID
            | DELIVER_TO_LOCATION_ID
            | ON_BEHALF_OF_SENDING_TIME
            | SECURE_DATA_LEN
            | SECURE_DATA
            | XML_DATA_LEN
            | XML_DATA
            | MESSAGE_ENCODING
            | LAST_MSG_SEQ_NUM_PROCESSED
            | NO_HOPS
            | HOP_COMP_ID
            | HOP_SENDING_TIME
            | HOP_REF_ID
    )
}

/// A FIX message: an ordered list of tag/value fields.
///
/// Fields are stored in wire form (`tag=value<SOH>`) back to back in a single buffer, with a
/// small index of offsets, so decoding, cloning and encoding cost a couple of allocations per
/// message rather than one per field.
///
/// A data field (see [`DataFields`]) may hold any bytes. One whose value isn't UTF-8 is kept
/// apart and only its bytes can be read ([`get_bytes`](Self::get_bytes),
/// [`fields_bytes`](Self::fields_bytes)): the text accessors, [`get`](Self::get) and
/// [`fields`](Self::fields), leave it out.
///
/// ```
/// use turbojet::message::tags;
/// use turbojet::{Message, MsgType};
///
/// // Build one field by field: the session adds the header when it's sent.
/// let news = Message::new(MsgType::from_code("B")).with(tags::TEXT, "Markets open");
/// assert_eq!(news.get(tags::TEXT), Some("Markets open"));
///
/// // Or parse one, with `|` or SOH between fields; it prints the same way.
/// let msg: Message = "8=FIX.4.2|35=D|49=CLIENT|56=VENUE|34=2|11=order-1|38=100".parse()?;
/// assert_eq!(msg.msg_type(), MsgType::NewOrderSingle);
/// let qty: u64 = msg.field(tags::ORDER_QTY)?;
/// assert_eq!(qty, 100);
/// println!("{msg}");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Default)]
pub struct Message {
    /// `tag=value<SOH>` segments. May contain stale segments left behind by [`Message::set`].
    buf: String,
    fields: Vec<Field>,
    /// Which tags `fields` may hold, so a lookup of one it doesn't hold needn't scan them all.
    tags: TagFilter,
    /// What few messages have, boxed to keep the rest small: they're moved around a lot.
    rare: Option<Box<Rare>>,
}

/// A bit for each tag modulo 128, set as a field with the tag is added and cleared only with the
/// message: a clear bit means no field has the tag, a set bit only that one may. The session
/// looks up header fields most messages lack, PossDupFlag(43) on every one received and
/// PossResend(97) and ApplVerID(1128) on every one sent, which otherwise scan every field.
/// Tags past 127 share bits with lower ones, but those that matter seldom collide with a tag
/// present: ApplVerID(1128) shares with IOIQualifier(104), PossDupFlag(43) with 171.
#[derive(Clone, Copy, Default)]
struct TagFilter([u64; 2]);

impl TagFilter {
    fn add(&mut self, tag: u32) {
        let (word, bit) = Self::place(tag);
        self.0[word] |= bit;
    }

    fn may_hold(&self, tag: u32) -> bool {
        let (word, bit) = Self::place(tag);
        self.0[word] & bit != 0
    }

    /// The word and bit for `tag`.
    fn place(tag: u32) -> (usize, u64) {
        (usize::from(tag & 64 != 0), 1 << (tag % 64))
    }
}

#[derive(Clone, Default)]
struct Rare {
    /// The values of data fields that aren't UTF-8, back to back: the fields whose `start` is
    /// [`BINARY`].
    bin: Vec<u8>,
    /// Set only by [`Message::read_frame`], for a message received with a malformed body field.
    defect: Option<Defect>,
}

/// A body field an inbound message couldn't carry, found while decoding it. The session answers
/// the message with a Reject instead of acting on it, or refuses it if it's a Logon.
#[derive(Debug, Clone, PartialEq, Eq)]
#[doc(hidden)]
pub struct Defect {
    /// RefTagID(371), when the field's tag is known.
    pub tag: Option<u32>,
    pub reason: SessionRejectReason,
    pub text: String,
}

/// Where one field lives in [`Message::buf`], or, for a binary value, in [`Message::bin`].
#[derive(Clone, Copy)]
struct Field {
    tag: u32,
    /// Start of the `tag=value<SOH>` segment, or [`BINARY`].
    start: u32,
    /// Start of the value.
    value: u32,
    /// End of the value: in `buf`, the index of its SOH.
    end: u32,
}

/// [`Field::start`] of a value that isn't UTF-8, whose `value..end` is in [`Message::bin`].
const BINARY: u32 = u32::MAX;

impl Field {
    /// A field in [`Message::buf`]: its segment starts at `start`, its value spans `value..end`.
    fn text(tag: u32, start: usize, value: usize, end: usize) -> Self {
        debug_assert!(start < value, "a segment starts with its tag");
        debug_assert!(value <= end);
        Field { tag, start: offset(start), value: offset(value), end: offset(end) }
    }

    /// A value that isn't UTF-8, spanning `value..end` in [`Message::bin`].
    fn binary(tag: u32, value: usize, end: usize) -> Self {
        debug_assert!(value <= end);
        Field { tag, start: BINARY, value: offset(value), end: offset(end) }
    }

    fn is_binary(&self) -> bool {
        self.start == BINARY
    }
}

/// `n` as a [`Field`] offset. Offsets are `u32` to keep the field index small, which limits a
/// message to 4 GiB, less the one value [`BINARY`] reserves; past that, panic rather than wrap.
fn offset(n: usize) -> u32 {
    match u32::try_from(n) {
        Ok(n) if n != BINARY => n,
        _ => panic!("a message is limited to 4 GiB"),
    }
}

impl Message {
    /// Creates a message containing only MsgType(35).
    pub fn new(msg_type: MsgType) -> Self {
        Self::with_capacity(msg_type, 0, 0)
    }

    /// Like [`Message::new`], reserving room for about `bytes` of encoded fields and `fields`
    /// fields, to avoid reallocating as fields are added.
    pub fn with_capacity(msg_type: MsgType, bytes: usize, fields: usize) -> Self {
        let mut msg = Self {
            buf: String::with_capacity(bytes),
            fields: Vec::with_capacity(fields),
            tags: TagFilter::default(),
            rare: None,
        };
        msg.push(tags::MSG_TYPE, msg_type);
        msg
    }

    /// Empties the message down to MsgType(35) `msg_type`, as [`Message::new`] would make it, but
    /// keeps its allocations, so building another message in it needn't allocate.
    pub fn reset(&mut self, msg_type: MsgType) {
        self.reset_with_capacity(msg_type, 0, 0);
    }

    /// Like [`Message::reset`], making room for about `bytes` of encoded fields and `fields`
    /// fields, as [`Message::with_capacity`] does.
    pub fn reset_with_capacity(&mut self, msg_type: MsgType, bytes: usize, fields: usize) {
        self.clear();
        self.reserve(bytes, fields);
        self.push(tags::MSG_TYPE, msg_type);
    }

    /// Empties the message entirely, MsgType(35) included, keeping its allocations: for building
    /// a message field by field into one reused, MsgType among them. One without MsgType isn't
    /// sent; [`reset`](Self::reset) adds it, but takes a [`MsgType`] by value, which for one
    /// without a variant of its own means a copy of its code.
    #[inline]
    pub fn clear(&mut self) {
        self.buf.clear();
        self.fields.clear();
        self.tags = TagFilter::default();
        self.rare = None;
    }

    /// The bytes the message holds allocated, used or not.
    #[doc(hidden)]
    #[inline]
    pub fn capacity_bytes(&self) -> usize {
        let bin = self.rare.as_ref().map_or(0, |rare| rare.bin.capacity());
        self.buf.capacity() + self.fields.capacity() * size_of::<Field>() + bin
    }

    /// Creates a message from `(tag, value)` pairs, in order. Unlike [`Message::new`], MsgType(35)
    /// isn't added: include it among the fields.
    pub fn from_fields<V: ToFix>(fields: impl IntoIterator<Item = (u32, V)>) -> Self {
        let mut msg = Self::default();
        for (tag, value) in fields {
            msg.push(tag, value);
        }
        msg
    }

    /// Parses a complete, framed message (`8=...<SOH>` through `10=NNN<SOH>`) whose framing has
    /// already been checked by the codec: BeginString(8), BodyLength(9) and CheckSum(10) are
    /// known to be valid. A data field in `data` that directly follows its Length field takes
    /// exactly that many bytes, which may include SOH and needn't be UTF-8; if they aren't
    /// followed by SOH, the Length field is a defect and the data field ends at the first SOH.
    ///
    /// A malformed body field (no `=`, an invalid tag, a value that isn't UTF-8 outside a data
    /// field) doesn't fail the message: the first one is recorded as its defect, for the session
    /// to reject, and the field is dropped (or, for a non-UTF-8 value, kept lossily).
    /// Treating the message as garbled instead would stall the session, since every resend of it
    /// would be dropped too; empty values are kept for the same reason. Fails only when the header
    /// can't be trusted: a defect in MsgType, SenderCompID, TargetCompID, MsgSeqNum or SendingTime,
    /// or one of them missing from a message with a defect.
    ///
    /// Decodes into `self`, replacing what it held but keeping its allocations, so a message
    /// reused for each frame decodes without allocating once it has grown. After an error its
    /// contents are unspecified.
    pub(crate) fn read_frame(&mut self, frame: &[u8], data: &DataFields) -> Result<(), String> {
        self.clear();
        let body = frame.strip_suffix(&[SOH]).ok_or("message does not end with SOH")?;
        self.fields.reserve(body.len() / 8);
        // Normally the whole frame is UTF-8 and is used as it is, fields indexing into it.
        // Otherwise the text buffer is rebuilt field by field, with non-UTF-8 data values set
        // apart and other non-UTF-8 values kept lossily.
        let text = std::str::from_utf8(frame).ok();
        let mut defect = None;
        // The last field's tag and value, for a data field to find its length in.
        let mut previous: Option<(u32, &[u8])> = None;
        let mut delimiters = Delimiters { bytes: body, chunk: 0, mask: 0 };
        let mut tags = TagFilter::default();
        let mut start = 0;
        // One field per at least two bytes (a one-digit tag and `=`, then SOH unless it's last), so
        // the codec's MAX_BODY_LENGTH bounds the field index of an inbound message.
        while start <= body.len() {
            // Delimiters before `start` are inside the data value just passed.
            let first = delimiters.find(|&p| p >= start);
            let eq = first.filter(|&p| body[p] == b'=');
            let mut end = match first {
                Some(p) if eq.is_none() => p,
                Some(_) => delimiters.find(|&p| body[p] == SOH).unwrap_or(body.len()),
                None => body.len(),
            };
            let (tag, eq) = match parse_field(&body[start..end], eq.map(|p| p - start)) {
                Ok(field) => field,
                Err(text) => {
                    defect.get_or_insert_with(|| invalid_tag(&body[start..end], text));
                    previous = None;
                    start = end + 1;
                    continue;
                }
            };
            let value = start + eq + 1;
            if let Some((length_tag, length)) = previous {
                match data_end(data, tag, length_tag, length, body, value) {
                    Some(Ok(data_end)) => end = data_end,
                    Some(Err(())) => {
                        defect.get_or_insert_with(|| Defect {
                            tag: Some(length_tag),
                            reason: SessionRejectReason::IncorrectDataFormat,
                            text: format!("Tag {length_tag} does not give the length of data field {tag}"),
                        });
                    }
                    None => {}
                }
            }
            debug_assert!(value <= end && end <= body.len());
            let field = match text {
                Some(_) => Field::text(tag, start, value, end),
                None => match self.read_value(tag, &body[value..end], data, &mut defect) {
                    Ok(field) => field,
                    Err(e) => {
                        // Emptied, so the filter, not yet kept, agrees with the fields.
                        self.clear();
                        return Err(e);
                    }
                },
            };
            // Noted in a local, kept in a register, rather than in `self` as each field is pushed.
            tags.add(tag);
            self.fields.push(field);
            previous = Some((tag, &body[value..end]));
            start = end + 1;
        }
        if let Some(text) = text {
            self.buf.push_str(text);
        }
        self.tags = tags;
        self.finish_frame(defect)
    }

    /// A field's value from a frame that isn't all UTF-8, copied into the text buffer: a data
    /// field's bytes set apart, and another field's value kept lossily, recorded as `defect` if
    /// it's the first. Fails if it's a header field the session relies on.
    #[cold]
    fn read_value(
        &mut self,
        tag: u32,
        bytes: &[u8],
        data: &DataFields,
        defect: &mut Option<Defect>,
    ) -> Result<Field, String> {
        Ok(match std::str::from_utf8(bytes) {
            Ok(text) => self.write_segment(tag, text),
            Err(_) if data.is_data(tag) => self.write_data(tag, bytes),
            Err(_) => {
                if TRUSTED_HEADER.contains(&tag) {
                    return Err(format!("Tag {tag} value is not UTF-8"));
                }
                defect.get_or_insert_with(|| Defect {
                    tag: Some(tag),
                    reason: SessionRejectReason::IncorrectDataFormat,
                    text: format!("Tag {tag} value is not UTF-8"),
                });
                self.write_segment(tag, &*String::from_utf8_lossy(bytes))
            }
        })
    }

    /// Records the frame's `defect`, if any, and fails if it leaves the header untrustworthy: a
    /// defect in a header field the session relies on, or one of them missing.
    fn finish_frame(&mut self, defect: Option<Defect>) -> Result<(), String> {
        let Some(defect) = defect else { return Ok(()) };
        let untrusted = defect.tag.is_some_and(|tag| TRUSTED_HEADER.contains(&tag))
            || TRUSTED_HEADER.iter().any(|&tag| self.get(tag).is_none());
        let text = untrusted.then(|| defect.text.clone());
        self.rare.get_or_insert_default().defect = Some(defect);
        text.map_or(Ok(()), Err)
    }

    /// [`read_frame`](Self::read_frame) into a new message.
    pub(crate) fn from_frame(frame: &[u8], data: &DataFields) -> Result<Self, String> {
        let mut msg = Self::default();
        msg.read_frame(frame, data)?;
        Ok(msg)
    }

    /// The defect recorded by [`Message::read_frame`], if the message had a malformed body field.
    #[doc(hidden)]
    pub fn defect(&self) -> Option<&Defect> {
        self.rare.as_ref()?.defect.as_ref()
    }

    /// Whether decoding found a malformed body field, which the session rejects. Public for the
    /// fuzz targets, not part of the API.
    #[doc(hidden)]
    pub fn is_malformed(&self) -> bool {
        self.defect().is_some()
    }

    /// The fields in order, as `(tag, raw value)`, leaving out data fields that aren't UTF-8.
    pub fn fields(&self) -> impl Iterator<Item = (u32, &str)> + '_ {
        self.fields.iter().filter_map(|f| Some((f.tag, self.text(f)?)))
    }

    /// The fields [`fields`](Self::fields) gives, as `(tag, value length)`: for checks that need
    /// only that, without slicing each value out of the buffer.
    #[doc(hidden)]
    pub fn text_lens(&self) -> impl Iterator<Item = (u32, usize)> + '_ {
        self.fields.iter().filter(|f| !f.is_binary()).map(|f| (f.tag, (f.end - f.value) as usize))
    }

    /// The number of fields, including binary ones.
    #[doc(hidden)]
    pub fn field_count(&self) -> usize {
        self.fields.len()
    }

    /// Every field in order, as `(tag, value bytes)`, including data fields that aren't UTF-8.
    pub fn fields_bytes(&self) -> impl Iterator<Item = (u32, &[u8])> + '_ {
        self.fields.iter().map(|f| (f.tag, self.bytes(f)))
    }

    /// MsgType(35); `MsgType::Other("")` if absent.
    pub fn msg_type(&self) -> MsgType {
        MsgType::from_code(self.get(tags::MSG_TYPE).unwrap_or(""))
    }

    /// The raw value of the first occurrence of `tag`; `None` if it's a data field whose value
    /// isn't UTF-8 (see [`get_bytes`](Self::get_bytes)).
    pub fn get(&self, tag: u32) -> Option<&str> {
        self.find(tag).and_then(|f| self.text(f))
    }

    /// The value of the first occurrence of `tag`, as bytes: the way to read a data field, such as
    /// RawData(96), whose value may not be UTF-8.
    pub fn get_bytes(&self, tag: u32) -> Option<&[u8]> {
        self.find(tag).map(|f| self.bytes(f))
    }

    /// The first field with `tag`.
    fn find(&self, tag: u32) -> Option<&Field> {
        if !self.tags.may_hold(tag) {
            debug_assert!(self.fields.iter().all(|f| f.tag != tag), "tag {tag} is held, but filtered out");
            return None;
        }
        self.fields.iter().find(|f| f.tag == tag)
    }

    /// Appends `field`, noting its tag.
    fn add_field(&mut self, field: Field) {
        self.tags.add(field.tag);
        self.fields.push(field);
    }

    /// A required field, converted to its type.
    ///
    /// # Errors
    ///
    /// [`FieldErrorKind::Missing`] if the field is absent, or
    /// [`IncorrectFormat`](FieldErrorKind::IncorrectFormat) or
    /// [`IncorrectValue`](FieldErrorKind::IncorrectValue) if its value doesn't convert.
    pub fn field<T: FromFix>(&self, tag: u32) -> Result<T, FieldError> {
        self.opt_field(tag)?.ok_or(FieldError { tag, kind: FieldErrorKind::Missing })
    }

    /// An optional field, converted to its type if present.
    ///
    /// # Errors
    ///
    /// [`IncorrectFormat`](FieldErrorKind::IncorrectFormat) or
    /// [`IncorrectValue`](FieldErrorKind::IncorrectValue) if the field is present and its value
    /// doesn't convert.
    pub fn opt_field<T: FromFix>(&self, tag: u32) -> Result<Option<T>, FieldError> {
        convert(tag, self.get(tag))
    }

    /// All the message's fields, header and trailer included, as a view that repeating groups can
    /// be parsed from.
    pub fn view(&self) -> FieldView<'_> {
        FieldView { msg: self, start: 0, end: self.fields.len(), excluded: Vec::new() }
    }

    /// The entries of the repeating group introduced by NumInGroup field `count_tag`, as defined
    /// by `spec`. Empty if `count_tag` is absent. See [`FieldView::group`].
    ///
    /// # Errors
    ///
    /// [`IncorrectNumInGroup`](FieldErrorKind::IncorrectNumInGroup) if the count differs from the
    /// entries found, [`RepeatingGroupOutOfOrder`](FieldErrorKind::RepeatingGroupOutOfOrder) if an
    /// entry doesn't start with the delimiter or repeats a member, or
    /// [`IncorrectFormat`](FieldErrorKind::IncorrectFormat) if the count isn't a number.
    pub fn group(&self, count_tag: u32, spec: &GroupSpec) -> Result<Vec<FieldView<'_>>, FieldError> {
        self.view().group(count_tag, spec)
    }

    /// True if a boolean field is present and set to `Y`. Anything else, including a value that
    /// isn't a boolean, is false: for a check that tells those apart, use
    /// [`opt_field::<bool>`](Self::opt_field).
    pub fn flag(&self, tag: u32) -> bool {
        self.get(tag) == Some("Y")
    }

    /// Parses the message as `T`, which must match its MsgType: a typed message, or its borrowed
    /// form (`NameRef`), whose strings borrow from the message.
    ///
    /// # Errors
    ///
    /// [`IncorrectValue`](FieldErrorKind::IncorrectValue) on MsgType(35) if the message isn't a
    /// `T`; otherwise the first problem found in the body: a required field missing, a value that
    /// doesn't convert, or a repeating group that doesn't match its count or order.
    pub fn parse<'a, T: FromMessage<'a>>(&'a self) -> Result<T, FieldError> {
        if self.msg_type() != T::PARSED_MSG_TYPE {
            return Err(FieldError {
                tag: tags::MSG_TYPE,
                kind: FieldErrorKind::IncorrectValue(self.msg_type().to_fix()),
            });
        }
        T::parse_from(self)
    }

    /// Like [`parse`](Self::parse), but a body tag `T` doesn't define is an error
    /// ([`FieldErrorKind::NotDefined`], rejected with SessionRejectReason 2) rather than ignored,
    /// if the message is otherwise valid. Header fields are never the body's. Use it where a
    /// counterparty's extra fields should be refused; the `validation` feature checks messages
    /// against a whole dictionary instead.
    ///
    /// # Errors
    ///
    /// As [`parse`](Self::parse), and [`NotDefined`](FieldErrorKind::NotDefined) for the first body
    /// tag `T` doesn't define.
    pub fn parse_strict<'a, T: FromMessage<'a>>(&'a self) -> Result<T, FieldError> {
        if self.msg_type() != T::PARSED_MSG_TYPE {
            return Err(FieldError {
                tag: tags::MSG_TYPE,
                kind: FieldErrorKind::IncorrectValue(self.msg_type().to_fix()),
            });
        }
        T::parse_strict_from(self)
    }

    /// Appends a field, even if the tag is already present.
    pub fn push(&mut self, tag: u32, value: impl ToFix) {
        let field = self.write_segment(tag, value);
        self.add_field(field);
    }

    /// The same message routed back to where `received` came from: OnBehalfOfCompID(115),
    /// OnBehalfOfSubID(116) and OnBehalfOfLocationID(144) become DeliverToCompID(128),
    /// DeliverToSubID(129) and DeliverToLocationID(145), and the other way round. Empty ones
    /// aren't copied, and neither are location IDs from a FIX 4.0 message, which has no such tags.
    /// The session does this for its own Rejects; do it for replies that must go back through a
    /// hub.
    #[must_use]
    pub fn with_reverse_route(mut self, received: &Message) -> Self {
        use tags::*;
        const PAIRS: [(u32, u32); 6] = [
            (ON_BEHALF_OF_COMP_ID, DELIVER_TO_COMP_ID),
            (ON_BEHALF_OF_SUB_ID, DELIVER_TO_SUB_ID),
            (ON_BEHALF_OF_LOCATION_ID, DELIVER_TO_LOCATION_ID),
            (DELIVER_TO_COMP_ID, ON_BEHALF_OF_COMP_ID),
            (DELIVER_TO_SUB_ID, ON_BEHALF_OF_SUB_ID),
            (DELIVER_TO_LOCATION_ID, ON_BEHALF_OF_LOCATION_ID),
        ];
        let fix40 = received.get(BEGIN_STRING) == Some("FIX.4.0");
        for (from, to) in PAIRS {
            if fix40 && matches!(from, ON_BEHALF_OF_LOCATION_ID | DELIVER_TO_LOCATION_ID) {
                continue;
            }
            if let Some(value) = received.get(from).filter(|v| !v.is_empty()) {
                self.set(to, value);
            }
        }
        self
    }

    /// Replaces the first value for `tag`, or appends it. A replaced value's old bytes stay in
    /// the buffer, unused, until the message is dropped. A repeating group's entries repeat their
    /// tags, so build them with [`push`](Self::push): setting a member's tag again replaces the
    /// first entry's.
    pub fn set(&mut self, tag: u32, value: impl ToFix) {
        let held = if self.tags.may_hold(tag) { self.fields.iter().position(|f| f.tag == tag) } else { None };
        match held {
            Some(index) => self.fields[index] = self.write_segment(tag, value),
            None => self.push(tag, value),
        }
    }

    /// [`set`](Self::set), returning the message for chaining. It replaces rather than appends,
    /// so repeating-group entries are built with [`push`](Self::push).
    #[must_use]
    pub fn with(mut self, tag: u32, value: impl ToFix) -> Self {
        self.set(tag, value);
        self
    }

    /// Appends data field `data_tag`, preceded by its Length field `length_tag` giving the number
    /// of bytes. The value may contain SOH and bytes that aren't UTF-8.
    pub fn push_data(&mut self, length_tag: u32, data_tag: u32, value: &[u8]) {
        self.push(length_tag, value.len() as u64);
        let field = self.write_data(data_tag, value);
        self.add_field(field);
    }

    /// Replaces data field `data_tag` and its Length field `length_tag` where they're found
    /// together, or appends them with [`push_data`](Self::push_data).
    pub fn set_data(&mut self, length_tag: u32, data_tag: u32, value: &[u8]) {
        let pair = self.fields.windows(2).position(|w| w[0].tag == length_tag && w[1].tag == data_tag);
        match pair {
            Some(index) => {
                self.fields[index] = self.write_segment(length_tag, value.len() as u64);
                self.fields[index + 1] = self.write_data(data_tag, value);
            }
            None => self.push_data(length_tag, data_tag, value),
        }
    }

    /// [`set_data`](Self::set_data), returning the message for chaining.
    #[must_use]
    pub fn with_data(mut self, length_tag: u32, data_tag: u32, value: &[u8]) -> Self {
        self.set_data(length_tag, data_tag, value);
        self
    }

    /// [`with`](Self::with) if `value` is `Some`; otherwise returns the message unchanged.
    #[must_use]
    pub fn with_opt(self, tag: u32, value: Option<impl ToFix>) -> Self {
        match value {
            Some(v) => self.with(tag, v),
            None => self,
        }
    }

    /// Reserves room for at least `bytes` more of encoded fields and `fields` more fields, so
    /// that adding them doesn't reallocate.
    pub fn reserve(&mut self, bytes: usize, fields: usize) {
        self.buf.reserve(bytes);
        self.fields.reserve(fields);
    }

    /// Appends `other`'s fields for which `keep` is true, copying their encoded form verbatim.
    #[doc(hidden)]
    pub fn extend_from(&mut self, other: &Message, keep: impl Fn(u32) -> bool) {
        for f in other.fields.iter().filter(|f| keep(f.tag)) {
            if f.is_binary() {
                let field = self.write_data(f.tag, other.bytes(f));
                self.add_field(field);
                continue;
            }
            let start = self.buf.len();
            self.buf.push_str(&other.buf[f.start as usize..=f.end as usize]);
            let (value, end) = ((f.value - f.start) as usize, (f.end - f.start) as usize);
            self.add_field(Field::text(f.tag, start, start + value, start + end));
        }
    }

    /// Appends the wire encoding of the fields for which `keep` is true, returning the number of
    /// bytes written.
    #[doc(hidden)]
    pub fn write_segments(&self, out: &mut Vec<u8>, keep: impl Fn(u32) -> bool) -> usize {
        let before = out.len();
        let keep = &keep;
        let buf = self.buf.as_bytes();
        // Text segments that lie back to back in the buffer, as they do when a message is built or
        // decoded in order, are copied in one go: a copy per field of a few bytes costs mostly
        // the call.
        let mut run = 0..0;
        for f in self.fields.iter().filter(|f| keep(f.tag)) {
            if f.is_binary() {
                out.extend_from_slice(&buf[run]);
                run = 0..0;
                push_digits(out, f.tag as usize);
                out.push(b'=');
                out.extend_from_slice(self.bytes(f));
                out.push(SOH);
            } else {
                let start = f.start as usize;
                if start != run.end {
                    out.extend_from_slice(&buf[run]);
                    run = start..start;
                }
                run.end = f.end as usize + 1;
            }
        }
        out.extend_from_slice(&buf[run]);
        let written = out.len() - before;
        // Paired with the length computed before writing, which goes in BodyLength(9).
        debug_assert_eq!(written, self.segments_len(keep), "the fields are as long as computed");
        written
    }

    /// The first field that would be misread on the wire: a data field in `data` that doesn't
    /// directly follow its Length field, or whose length that field misstates, or another field
    /// whose value contains SOH, which would end it early.
    #[doc(hidden)]
    pub fn invalid_data_field(&self, data: &DataFields) -> Option<u32> {
        let mut soh_in_data = 0;
        for (i, f) in self.fields.iter().enumerate() {
            if !data.is_data(f.tag) {
                continue;
            }
            let length = i
                .checked_sub(1)
                .map(|before| &self.fields[before])
                .filter(|before| Some(before.tag) == data.length_tag(f.tag))
                .and_then(|before| parse_length(self.bytes(before)));
            if length != Some(self.bytes(f).len()) {
                return Some(f.tag);
            }
            if !f.is_binary() {
                soh_in_data += self.bytes(f).iter().filter(|&&b| b == SOH).count();
            }
        }
        let binary = if self.rare.is_some() { self.fields.iter().filter(|f| f.is_binary()).count() } else { 0 };
        let text_fields = self.fields.len() - binary;
        // Every text segment, live or stale, ends with one SOH. With no stale segments and no SOH
        // in any other value, the buffer holds exactly one per field plus those inside data
        // fields: a single fast count settles the common case. Summed as bytes, 255 at a time so
        // the sum can't overflow, which vectorises well.
        let count: usize = self
            .buf
            .as_bytes()
            .chunks(255)
            .map(|chunk| chunk.iter().map(|&b| u8::from(b == SOH)).sum::<u8>() as usize)
            .sum();
        if count == text_fields + soh_in_data {
            return None;
        }
        self.fields.iter().filter(|f| !data.is_data(f.tag)).find(|f| self.bytes(f).contains(&SOH)).map(|f| f.tag)
    }

    /// The encoded length of the fields for which `keep` is true.
    #[doc(hidden)]
    pub fn segments_len(&self, keep: impl Fn(u32) -> bool) -> usize {
        self.fields.iter().filter(|f| keep(f.tag)).map(|f| self.segment_len(f)).sum()
    }

    /// The encoded length of `tag=value<SOH>`.
    #[inline]
    fn segment_len(&self, f: &Field) -> usize {
        if f.is_binary() { digits(f.tag) + (f.end - f.value) as usize + 2 } else { (f.end - f.start + 1) as usize }
    }

    /// The field's value, unless it's binary.
    fn text(&self, field: &Field) -> Option<&str> {
        debug_assert!(field.is_binary() || field.end as usize <= self.buf.len(), "a field lies within the buffer");
        (!field.is_binary()).then(|| &self.buf[field.value as usize..field.end as usize])
    }

    /// The field's value as bytes.
    #[inline]
    fn bytes(&self, field: &Field) -> &[u8] {
        let range = field.value as usize..field.end as usize;
        match &self.rare {
            Some(rare) if field.is_binary() => &rare.bin[range],
            _ => &self.buf.as_bytes()[range],
        }
    }

    /// Writes data field `tag`: into the buffer if `value` is UTF-8, else into [`Message::bin`].
    fn write_data(&mut self, tag: u32, value: &[u8]) -> Field {
        match std::str::from_utf8(value) {
            Ok(text) => self.write_segment(tag, text),
            Err(_) => {
                let bin = &mut self.rare.get_or_insert_default().bin;
                let start = bin.len();
                bin.extend_from_slice(value);
                Field::binary(tag, start, bin.len())
            }
        }
    }

    /// Writes `tag=value<SOH>` at the end of the buffer.
    fn write_segment(&mut self, tag: u32, value: impl ToFix) -> Field {
        let start = self.buf.len();
        tag.write_fix(&mut self.buf);
        self.buf.push('=');
        let value_start = self.buf.len();
        value.write_fix(&mut self.buf);
        let end = self.buf.len();
        self.buf.push('\x01');
        Field::text(tag, start, value_start, end)
    }
}

/// The number of decimal digits in `n`.
#[inline]
pub(crate) fn digits(n: u32) -> usize {
    n.checked_ilog10().map_or(1, |log| log as usize + 1)
}

/// Converts an optional raw value to `T`, reporting failures against `tag`.
fn convert<T: FromFix>(tag: u32, raw: Option<&str>) -> Result<Option<T>, FieldError> {
    let Some(raw) = raw else { return Ok(None) };
    T::from_fix(raw).map(Some).map_err(|e| conversion_error(tag, raw, e))
}

/// The error for `raw`, the value of `tag`, failing to convert.
fn conversion_error(tag: u32, raw: &str, error: ValueError) -> FieldError {
    let kind = match error {
        ValueError::Incorrect => FieldErrorKind::IncorrectValue(raw.to_string()),
        ValueError::Format => FieldErrorKind::IncorrectFormat(raw.to_string()),
    };
    FieldError { tag, kind }
}

/// What `fix_message!`, `fix_group!` and the generated code call: not for use otherwise.
#[doc(hidden)]
pub mod __private {
    use super::*;

    /// A required field: `Missing` if absent.
    #[inline(always)]
    pub fn required<T>(tag: u32, value: Option<T>) -> Result<T, FieldError> {
        value.ok_or(FieldError { tag, kind: FieldErrorKind::Missing })
    }

    /// Notes that the value of `tag`, the field declared at its position in `tags`, failed to convert,
    /// unless a field declared earlier has already failed.
    #[cold]
    #[inline(never)]
    pub fn conversion_failed(failed: &mut Option<FieldError>, tags: &[u32], tag: u32, raw: &str, error: ValueError) {
        // Strictly earlier: a repeat of the same tag keeps the first occurrence's error.
        if failed.as_ref().is_none_or(|earlier| declared_at(tags, tag) < declared_at(tags, earlier.tag)) {
            *failed = Some(conversion_error(tag, raw, error));
        }
    }

    // The helpers below do the per-field work of typed parsing and writing. They're generic over the
    // field's type and kept out of line, so each type has one copy however many fields use it:
    // inlined into every field of every generated message, they made large dictionaries slow to
    // compile (FIX 4.4's messages took 75 s in release, against 16 s) for a few percent of speed.

    /// Converts a field's first occurrence into its slot, borrowed from the message; a failure,
    /// including a binary value (`None`) in a field that isn't declared as data, is noted in `failed`
    /// (see [`conversion_failed`]). Later occurrences are ignored.
    #[inline(never)]
    pub fn take_value_ref<'a, T: FieldRef<'a>>(
        slot: &mut Option<T::Ref>,
        failed: &mut Option<FieldError>,
        tags: &[u32],
        tag: u32,
        raw: Option<&'a str>,
    ) {
        // After a failed conversion the slot stays empty and a repeat is converted too, but the parse
        // fails anyway, with the first occurrence's error.
        if slot.is_none() {
            match raw.map(T::parse_ref) {
                Some(Ok(value)) => *slot = Some(value),
                Some(Err(error)) => conversion_failed(failed, tags, tag, raw.unwrap_or_default(), error),
                None => conversion_failed(failed, tags, tag, "", ValueError::Format),
            }
        }
    }

    /// [`take_value_ref`], keeping the value owned: converted as the borrowed form's is, so it fails
    /// alike, and then made owned.
    #[inline(never)]
    pub fn take_value<'a, T: FieldRef<'a>>(
        slot: &mut Option<T>,
        failed: &mut Option<FieldError>,
        tags: &[u32],
        tag: u32,
        raw: Option<&'a str>,
    ) {
        // Its own copy of take_value_ref's body rather than a call to it: one call per field, not two.
        if slot.is_none() {
            match raw.map(T::parse_ref) {
                Some(Ok(value)) => *slot = Some(T::into_owned(value)),
                Some(Err(error)) => conversion_failed(failed, tags, tag, raw.unwrap_or_default(), error),
                None => conversion_failed(failed, tags, tag, "", ValueError::Format),
            }
        }
    }

    /// [`take_group_ref`], parsing each entry straight into its owned form, once: the group is
    /// checked whole first, so a structural error anywhere in it wins over an earlier entry's
    /// conversion error, as it does borrowed.
    #[inline(never)]
    pub fn take_group<G: FixGroup>(
        slot: &mut Option<Vec<G>>,
        fields: &FieldView<'_>,
        index: usize,
        tag: u32,
    ) -> Result<usize, FieldError> {
        // Within the view, as `FieldView::group` scans.
        let (count, end) = check_group(fields.msg, index, fields.end, tag, &G::SPEC)?;
        if slot.is_some() {
            return Ok(end);
        }
        let group: Group<'_, G::Ref<'_>> = Group::new(fields.msg, index + 1, end, count);
        // At most one entry per field checked, so the message's size bounds it.
        let mut entries = Vec::with_capacity(group.len());
        for entry in group.entries() {
            entries.push(G::from_fields(entry)?);
        }
        debug_assert_eq!(entries.len(), group.len());
        *slot = Some(entries);
        Ok(end)
    }

    /// Checks the repeating group whose NumInGroup field is at `index` and stores it in its slot,
    /// borrowed, returning the index after it. A second occurrence is skipped, like any repeated
    /// field, but whole: its entries aren't read as the message's own fields, and if it's malformed,
    /// so that its end can't be found, it fails the parse. An entry that fails to parse fails the
    /// parse.
    #[inline(never)]
    pub fn take_group_ref<'a, G: FixGroupRef<'a>>(
        slot: &mut Option<Group<'a, G>>,
        fields: &FieldView<'a>,
        index: usize,
        tag: u32,
    ) -> Result<usize, FieldError> {
        let spec = &<G::Owned as FixGroup>::SPEC;
        // Within the view, as `FieldView::group` scans.
        let (count, end) = check_group(fields.msg, index, fields.end, tag, spec)?;
        if slot.is_some() {
            return Ok(end);
        }
        let group = Group::new(fields.msg, index + 1, end, count);
        // Each entry is parsed now, in order, so a bad one fails the parse; the entries are parsed
        // again as the group is iterated. Not inside the walk above: the group is checked whole before
        // any entry is converted, so a structural error anywhere in it wins over an earlier entry's
        // conversion error.
        let mut parsed = 0usize;
        for entry in group.entries() {
            G::from_fields(entry)?;
            parsed += 1;
        }
        debug_assert_eq!(parsed, group.len());
        *slot = Some(group);
        Ok(end)
    }

    /// Appends a field.
    #[inline(never)]
    pub fn write_value<T: ToFix>(msg: &mut Message, tag: u32, value: &T) {
        msg.push(tag, value);
    }

    /// Takes a data field's first occurrence into its slot, borrowed from the message; its Length
    /// field, which comes first and which decoding has already checked, is skipped.
    #[inline(never)]
    pub fn take_data_ref<'a>(
        slot: &mut Option<&'a [u8]>,
        fields: &FieldView<'a>,
        index: usize,
        tag: u32,
        data_tag: u32,
    ) -> usize {
        if tag == data_tag && slot.is_none() {
            *slot = Some(fields.bytes_at(index));
        }
        index + 1
    }

    /// Appends a data field after its Length field.
    #[inline(never)]
    pub fn write_data(msg: &mut Message, length_tag: u32, data_tag: u32, value: &[u8]) {
        msg.push_data(length_tag, data_tag, value);
    }

    /// Appends a repeating group, NumInGroup first, unless it has no entries.
    #[inline(never)]
    pub fn write_group<G: FixGroup>(msg: &mut Message, tag: u32, entries: &[G]) {
        if !entries.is_empty() {
            msg.push(tag, entries.len() as u64);
            for entry in entries {
                entry.write(msg);
            }
        }
    }

    /// `tag`'s position in `tags`.
    #[inline]
    pub fn declared_at(tags: &[u32], tag: u32) -> usize {
        tags.iter().position(|&t| t == tag).unwrap_or(usize::MAX)
    }

    /// A required group: `Missing` if absent or empty.
    #[inline(never)]
    pub fn required_group_ref<G>(tag: u32, group: Option<Group<'_, G>>) -> Result<Group<'_, G>, FieldError> {
        group.filter(|group| !group.is_empty()).ok_or(FieldError { tag, kind: FieldErrorKind::Missing })
    }

    /// [`required_group_ref`] for a group parsed owned.
    pub fn required_group<G>(tag: u32, entries: Option<Vec<G>>) -> Result<Vec<G>, FieldError> {
        entries.filter(|entries| !entries.is_empty()).ok_or(FieldError { tag, kind: FieldErrorKind::Missing })
    }

    // ---- Views (`NameView`): parsing records where each field is, reading converts it ----

    /// A view's mark for a field the message doesn't have.
    pub const ABSENT: u32 = u32::MAX;

    /// Notes `index` as a field's position in a view, unless an earlier occurrence was noted.
    #[inline(always)]
    pub fn mark(at: &mut u32, index: usize) {
        if *at == ABSENT {
            // Field offsets are `u32`s, so a message has fewer fields than that.
            *at = u32::try_from(index).expect("a field's index fits in u32");
        }
    }

    /// Checks the group whose NumInGroup field is at `index`, marking it, and returns the index after
    /// it, so its entries' tags aren't taken for the message's own. A second occurrence is skipped
    /// whole, as when parsing `NameRef`.
    #[inline(never)]
    pub fn mark_group<G: FixGroup>(
        at: &mut u32,
        fields: &FieldView<'_>,
        index: usize,
        tag: u32,
    ) -> Result<usize, FieldError> {
        let (_, end) = check_group(fields.msg, index, fields.end, tag, &G::SPEC)?;
        mark(at, index);
        Ok(end)
    }

    /// Whether a required group is missing: absent, or with no entries.
    pub fn group_missing(msg: &Message, at: u32) -> bool {
        at == ABSENT || msg.text(&msg.fields[index_of(at)]).and_then(|count| count.parse::<u32>().ok()) == Some(0)
    }

    /// Converts the field marked at `at`, if any.
    #[inline(never)]
    pub fn read<'a, T: FieldRef<'a>>(msg: &'a Message, at: u32, tag: u32) -> Result<Option<T::Ref>, FieldError> {
        if at == ABSENT {
            return Ok(None);
        }
        match msg.text(&msg.fields[index_of(at)]) {
            Some(raw) => T::parse_ref(raw).map(Some).map_err(|error| conversion_error(tag, raw, error)),
            None => Err(conversion_error(tag, "", ValueError::Format)),
        }
    }

    /// Converts a required field, which parsing checked is marked.
    #[inline(always)]
    pub fn read_required<'a, T: FieldRef<'a>>(msg: &'a Message, at: u32, tag: u32) -> Result<T::Ref, FieldError> {
        debug_assert_ne!(at, ABSENT, "a required field is checked present when parsed");
        read::<T>(msg, at, tag)?.ok_or(FieldError { tag, kind: FieldErrorKind::Missing })
    }

    /// The data field marked at `at`, if any.
    #[inline(always)]
    pub fn read_data(msg: &Message, at: u32) -> Option<&[u8]> {
        (at != ABSENT).then(|| msg.bytes(&msg.fields[index_of(at)]))
    }

    /// The group marked at `at`, its entries each parsed so that a bad one fails here; empty if
    /// absent.
    #[inline(never)]
    pub fn read_group<'a, G: FixGroupRef<'a>>(msg: &'a Message, at: u32, tag: u32) -> Result<Group<'a, G>, FieldError> {
        let mut group = None;
        if at != ABSENT {
            take_group_ref::<G>(&mut group, &msg.view(), index_of(at), tag)?;
        }
        Ok(group.unwrap_or_else(Group::empty))
    }

    fn index_of(at: u32) -> usize {
        usize::try_from(at).expect("a u32 fits in usize")
    }
}

/// Defines a repeating group: its fields in order, the first being the *delimiter* that starts
/// every entry. A field that is itself a group (a nested NumInGroup field) carries that group's
/// spec.
///
/// ```
/// use turbojet::Message;
/// use turbojet::message::GroupSpec;
///
/// // The ContraBrokers group: ContraBroker(375) starts each entry, then ContraTrader(337) and
/// // ContraTradeQty(437).
/// const CONTRA_BROKERS: GroupSpec = GroupSpec::new(&[(375, None), (337, None), (437, None)], &[0; 3]);
///
/// let msg: Message = "8=FIX.4.2|35=8|382=2|375=BROKER1|437=100|375=BROKER2|337=T7|437=200".parse()?;
/// let contras = msg.group(382, &CONTRA_BROKERS)?;
/// assert_eq!(contras[1].get(375), Some("BROKER2"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct GroupSpec {
    /// Each field's tag, with the spec of the group it introduces if it's a NumInGroup field.
    fields: &'static [(u32, Option<&'static GroupSpec>)],
    /// For each of `fields`, the tag of the Length field before it if it's a data field, else 0.
    lengths: &'static [u32],
}

impl GroupSpec {
    /// A group of `fields` in order, the delimiter first, each with the spec of the group it
    /// introduces if it's a NumInGroup field; `lengths` gives, for each, the tag of the Length
    /// field before it if it's a data field, else 0.
    ///
    /// # Panics
    ///
    /// If `fields` is empty, or `lengths` isn't as long: at compile time, in a `const`.
    pub const fn new(fields: &'static [(u32, Option<&'static GroupSpec>)], lengths: &'static [u32]) -> Self {
        assert!(!fields.is_empty(), "a group has at least its delimiter");
        assert!(lengths.len() == fields.len(), "a Length tag, or 0, for each field");
        Self { fields, lengths }
    }

    /// The tag that starts each entry.
    pub const fn delimiter(&self) -> u32 {
        self.fields[0].0
    }

    /// The member `tag`'s position in the group, and its nested spec if it is a group. A data
    /// member's Length field is a member too, placed after all the others so that it has a
    /// position of its own.
    fn member(&self, tag: u32) -> Option<(usize, Option<&'static GroupSpec>)> {
        match self.fields.iter().position(|(t, _)| *t == tag) {
            Some(i) => Some((i, self.fields[i].1)),
            None if tag == 0 => None,
            None => self.lengths.iter().position(|&length| length == tag).map(|i| (self.fields.len() + i, None)),
        }
    }
}

/// A view of a message's fields, or of one repeating-group entry's, borrowing the message.
///
/// Parsing a group out of a view with [`FieldView::group`] hides the group's entries from the view's
/// own lookups, so a tag used both inside a group and outside it is found in the right place.
#[derive(Debug, Clone)]
pub struct FieldView<'a> {
    msg: &'a Message,
    start: usize,
    end: usize,
    /// Index ranges of group entries already parsed out of this view: one per group the caller
    /// takes, so the caller's message spec bounds it, not the message.
    excluded: Vec<(usize, usize)>,
}

impl<'a> FieldView<'a> {
    /// The raw value of the first occurrence of `tag` in this view.
    pub fn get(&self, tag: u32) -> Option<&'a str> {
        self.position(tag).and_then(|i| self.msg.text(&self.msg.fields[i]))
    }

    /// The value of the first occurrence of `tag` in this view, as bytes; see
    /// [`Message::get_bytes`].
    pub fn get_bytes(&self, tag: u32) -> Option<&'a [u8]> {
        self.position(tag).map(|i| self.msg.bytes(&self.msg.fields[i]))
    }

    /// A required field, converted to its type.
    ///
    /// # Errors
    ///
    /// [`FieldErrorKind::Missing`] if the field is absent, or
    /// [`IncorrectFormat`](FieldErrorKind::IncorrectFormat) or
    /// [`IncorrectValue`](FieldErrorKind::IncorrectValue) if its value doesn't convert.
    pub fn field<T: FromFix>(&self, tag: u32) -> Result<T, FieldError> {
        self.opt_field(tag)?.ok_or(FieldError { tag, kind: FieldErrorKind::Missing })
    }

    /// An optional field, converted to its type if present.
    ///
    /// # Errors
    ///
    /// [`IncorrectFormat`](FieldErrorKind::IncorrectFormat) or
    /// [`IncorrectValue`](FieldErrorKind::IncorrectValue) if the field is present and its value
    /// doesn't convert.
    pub fn opt_field<T: FromFix>(&self, tag: u32) -> Result<Option<T>, FieldError> {
        convert(tag, self.get(tag))
    }

    /// The fields in this view, in order, as `(tag, raw value)`, leaving out data fields that
    /// aren't UTF-8.
    pub fn iter(&self) -> impl Iterator<Item = (u32, &'a str)> + '_ {
        self.visible().filter_map(|i| {
            let field = &self.msg.fields[i];
            Some((field.tag, self.msg.text(field)?))
        })
    }

    /// Parses the repeating group introduced by NumInGroup field `count_tag`, returning one view
    /// per entry (empty if `count_tag` is absent). The entries are then hidden from this view.
    ///
    /// Each entry starts with the spec's delimiter and runs until the next delimiter or a tag that
    /// isn't a member. Fails if the number of entries differs from the count, if an entry
    /// doesn't start with the delimiter or repeats a member, or if the count isn't a number.
    ///
    /// # Errors
    ///
    /// [`IncorrectNumInGroup`](FieldErrorKind::IncorrectNumInGroup) if the count differs from the
    /// entries found, [`RepeatingGroupOutOfOrder`](FieldErrorKind::RepeatingGroupOutOfOrder) if an
    /// entry doesn't start with the delimiter or repeats a member, or
    /// [`IncorrectFormat`](FieldErrorKind::IncorrectFormat) if the count isn't a number.
    pub fn group(&mut self, count_tag: u32, spec: &GroupSpec) -> Result<Vec<FieldView<'a>>, FieldError> {
        let Some(position) = self.position(count_tag) else {
            return Ok(Vec::new());
        };
        let (entries, end) = scan_group(self.msg, position, self.end, count_tag, spec)?;
        if end > position + 1 {
            self.excluded.push((position + 1, end));
        }
        let msg = self.msg;
        Ok(entries.into_iter().map(|(start, end)| FieldView { msg, start, end, excluded: Vec::new() }).collect())
    }

    // ---- Single-pass typed parsing: public for the exported macros, not part of the API ----

    /// The index range of this view's fields.
    #[doc(hidden)]
    pub fn bounds(&self) -> (usize, usize) {
        (self.start, self.end)
    }

    /// `index` if it is visible, else the end of the hidden range containing it.
    #[doc(hidden)]
    #[inline]
    pub fn skip_hidden(&self, index: usize) -> usize {
        self.excluded.iter().find(|(start, end)| (*start..*end).contains(&index)).map_or(index, |(_, end)| *end)
    }

    /// The tag and raw value at `index`; `None` for a binary value.
    #[doc(hidden)]
    pub fn at(&self, index: usize) -> (u32, Option<&'a str>) {
        debug_assert!((self.start..self.end).contains(&index), "field {index} outside the view");
        let field = &self.msg.fields[index];
        (field.tag, self.msg.text(field))
    }

    /// The value at `index` as bytes.
    #[doc(hidden)]
    pub fn bytes_at(&self, index: usize) -> &'a [u8] {
        debug_assert!((self.start..self.end).contains(&index), "field {index} outside the view");
        self.msg.bytes(&self.msg.fields[index])
    }

    /// The index of the first visible occurrence of `tag`.
    fn position(&self, tag: u32) -> Option<usize> {
        let fields = &self.msg.fields[self.start..self.end];
        if self.excluded.is_empty() {
            // The common case: nothing hidden, so search the slice directly.
            return fields.iter().position(|f| f.tag == tag).map(|i| self.start + i);
        }
        self.visible().find(|&i| self.msg.fields[i].tag == tag)
    }

    fn visible(&self) -> impl Iterator<Item = usize> + '_ {
        (self.start..self.end).filter(|i| !self.excluded.iter().any(|(start, end)| (start..end).contains(&i)))
    }
}

/// Scans the group whose NumInGroup field is at `position`, within fields before `limit`.
/// Returns each entry's index range and the index just past the group.
fn scan_group(
    msg: &Message,
    position: usize,
    limit: usize,
    count_tag: u32,
    spec: &GroupSpec,
) -> Result<(Vec<(usize, usize)>, usize), FieldError> {
    let mut entries = Vec::new();
    let (count, end) = walk_group(msg, position, limit, count_tag, spec, |start, end| entries.push((start, end)))?;
    debug_assert_eq!(usize::try_from(count).ok(), Some(entries.len()));
    Ok((entries, end))
}

/// Checks the group whose NumInGroup field is at `position`, within fields before `limit`, as
/// [`scan_group`] does but without collecting its entries. Returns the count and the index just
/// past the group.
#[inline(never)]
pub(crate) fn check_group(
    msg: &Message,
    position: usize,
    limit: usize,
    count_tag: u32,
    spec: &GroupSpec,
) -> Result<(u32, usize), FieldError> {
    walk_group(msg, position, limit, count_tag, spec, |_, _| {})
}

/// Walks the group whose NumInGroup field is at `position`, calling `on_entry` with each entry's
/// index range, and checks that the count matches. Returns the count and the index just past the
/// group. The one walk behind [`scan_group`] and [`check_group`].
fn walk_group(
    msg: &Message,
    position: usize,
    limit: usize,
    count_tag: u32,
    spec: &GroupSpec,
    mut on_entry: impl FnMut(usize, usize),
) -> Result<(u32, usize), FieldError> {
    let fields = &msg.fields;
    debug_assert!(limit <= fields.len());
    debug_assert!(position < limit);
    debug_assert_eq!(fields[position].tag, count_tag);
    let count: u32 =
        convert(count_tag, Some(msg.text(&fields[position]).unwrap_or_default()))?.expect("value is present");
    let delimiter = spec.delimiter();
    let mut found = 0usize;
    let mut i = position + 1;
    // Bounded by `limit`: each entry takes at least its delimiter.
    while i < limit && fields[i].tag == delimiter {
        let end = entry_end(msg, i, limit, spec)?;
        on_entry(i, end);
        found += 1;
        i = end;
    }
    debug_assert!(i <= limit);
    let declared = usize::try_from(count).expect("a u32 fits in usize");
    if found != declared {
        // A member where the delimiter should be means the entry is out of order.
        if found < declared && i < limit && spec.member(fields[i].tag).is_some() {
            return Err(FieldError { tag: fields[i].tag, kind: FieldErrorKind::RepeatingGroupOutOfOrder });
        }
        return Err(FieldError {
            tag: count_tag,
            kind: FieldErrorKind::IncorrectNumInGroup { declared: count, found },
        });
    }
    Ok((count, i))
}

/// The index just past the entry whose delimiter is at `start`, within fields before `limit`.
/// The entry runs until the next delimiter or a tag that isn't a member; nested groups are
/// checked, not collected.
fn entry_end(msg: &Message, start: usize, limit: usize, spec: &GroupSpec) -> Result<usize, FieldError> {
    let fields = &msg.fields;
    let delimiter = spec.delimiter();
    debug_assert!(start < limit);
    debug_assert_eq!(fields[start].tag, delimiter);
    let mut seen = 1u64; // the delimiter, member 0
    // A delimiter can itself be a nested group's NumInGroup (FIX Latest has groups whose entries
    // start with one), which takes its entries with it.
    let mut i = match spec.fields[0].1 {
        Some(nested) => check_group(msg, start, limit, delimiter, nested)?.1,
        None => start + 1,
    };
    while i < limit {
        let tag = fields[i].tag;
        if tag == delimiter {
            break;
        }
        let Some((index, nested)) = spec.member(tag) else { break };
        if index < 64 {
            if seen & (1 << index) != 0 {
                return Err(FieldError { tag, kind: FieldErrorKind::RepeatingGroupOutOfOrder });
            }
            seen |= 1 << index;
        }
        i = match nested {
            Some(nested) => check_group(msg, i, limit, tag, nested)?.1,
            None => i + 1,
        };
    }
    debug_assert!(i > start);
    debug_assert!(i <= limit);
    Ok(i)
}

/// Header fields a message can't be trusted without: [`Message::from_frame`] fails when one of
/// them is malformed, or missing from a message with a defect.
const TRUSTED_HEADER: [u32; 5] =
    [tags::MSG_TYPE, tags::SENDER_COMP_ID, tags::TARGET_COMP_ID, tags::MSG_SEQ_NUM, tags::SENDING_TIME];

/// The defect for a field whose tag is invalid, `segment` being the field. A tag of 0 is well
/// formed, if invalid, so the Reject can name it.
#[cold]
fn invalid_tag(segment: &[u8], text: String) -> Defect {
    let zero =
        segment.iter().position(|&b| b == b'=').is_some_and(|eq| eq > 0 && segment[..eq].iter().all(|&b| b == b'0'));
    Defect { tag: zero.then_some(0), reason: SessionRejectReason::InvalidTagNumber, text }
}

/// Where data field `tag`'s value ends, if it is one, given the field before it (`length_tag`
/// and its value `length`) and where its value starts in `body`: `Ok` with the end, or `Err` if
/// the length doesn't end it at a field boundary. `None` if `tag` isn't a data field, or the
/// field before isn't its Length field, or holds no number.
fn data_end(
    data: &DataFields,
    tag: u32,
    length_tag: u32,
    length: &[u8],
    body: &[u8],
    value: usize,
) -> Option<Result<usize, ()>> {
    if !data.is_data(tag) || data.length_tag(tag) != Some(length_tag) {
        return None;
    }
    let n = parse_length(length)?;
    let end = value.checked_add(n).filter(|&e| e == body.len() || e < body.len() && body[e] == SOH);
    Some(end.ok_or(()))
}

/// The positions of every `=` and SOH in `bytes`, in order. Each 64-byte chunk is compared whole
/// into a bit mask, a loop without an early exit that the compiler vectorises, rather than
/// searched byte by byte.
struct Delimiters<'a> {
    bytes: &'a [u8],
    /// Where the next chunk starts.
    chunk: usize,
    /// The delimiters not yet returned in the chunk before `chunk`, bit `i` for its byte `i`.
    mask: u64,
}

impl Iterator for Delimiters<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        while self.mask == 0 {
            let rest = self.bytes.get(self.chunk..).filter(|rest| !rest.is_empty())?;
            self.mask = match rest.first_chunk::<64>() {
                Some(chunk) => delimiter_mask(chunk),
                None => delimiter_mask(rest),
            };
            self.chunk += 64;
        }
        let bit = self.mask.trailing_zeros() as usize;
        self.mask &= self.mask - 1;
        Some(self.chunk - 64 + bit)
    }
}

/// Bit `i` set where `bytes[i]` is `=` or SOH, for up to 64 bytes.
#[inline(always)]
fn delimiter_mask(bytes: &[u8]) -> u64 {
    debug_assert!(bytes.len() <= 64);
    bytes.iter().enumerate().fold(0, |mask, (i, &b)| mask | u64::from(b == b'=' || b == SOH) << i)
}

/// Splits a `tag=value` segment at its first `=`, `eq`, returning the tag and `eq`, or the text of
/// the defect that makes it unusable.
fn parse_field(segment: &[u8], eq: Option<usize>) -> Result<(u32, usize), String> {
    let eq = eq.ok_or_else(|| "Field without '='".to_string())?;
    debug_assert!(segment[eq] == b'=' && !segment[..eq].contains(&b'='), "{eq} is the first '='");
    let tag = &segment[..eq];
    parse_tag(tag).map(|parsed| (parsed, eq)).ok_or_else(|| {
        // Echo a garbage run only in part: the text goes back to the counterparty in a Reject.
        let tag = String::from_utf8_lossy(tag);
        match tag.char_indices().nth(16) {
            Some((cut, _)) => format!("Invalid tag '{}…'", &tag[..cut]),
            None => format!("Invalid tag '{tag}'"),
        }
    })
}

/// A tag: 1 to 9 ASCII digits, not zero.
fn parse_tag(tag: &[u8]) -> Option<u32> {
    parse_digits(tag).filter(|&t| t > 0)
}

/// A data field's length: 1 to 9 ASCII digits.
fn parse_length(length: &[u8]) -> Option<usize> {
    parse_digits(length).and_then(|n| usize::try_from(n).ok())
}

/// 1 to 9 ASCII digits, which always fit a `u32`. Checked and summed in one pass without a branch
/// per byte: a non-digit only flags the sum, which wraps harmlessly until it's thrown away.
fn parse_digits(digits: &[u8]) -> Option<u32> {
    if digits.is_empty() || digits.len() > 9 {
        return None;
    }
    let (n, bad) = digits.iter().fold((0u32, false), |(n, bad), &d| {
        let digit = d.wrapping_sub(b'0');
        (n.wrapping_mul(10).wrapping_add(u32::from(digit)), bad | (digit > 9))
    });
    (!bad).then_some(n)
}

/// Messages are equal when they have the same fields in the same order.
impl PartialEq for Message {
    fn eq(&self, other: &Self) -> bool {
        self.fields_bytes().eq(other.fields_bytes())
    }
}

impl Eq for Message {}

impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Message({self})")
    }
}

/// Renders the message with `|` in place of SOH, for logging.
/// A binary value is shown as its length, e.g. `96=<16 bytes>`.
impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for field in &self.fields {
            match self.text(field) {
                Some(value) => write!(f, "{}={value}|", field.tag)?,
                None => write!(f, "{}=<{} bytes>|", field.tag, field.end - field.value)?,
            }
        }
        Ok(())
    }
}

impl Message {
    /// Displays like the message itself, but with passwords (Password(554), NewPassword(925),
    /// and the data fields that may carry credentials) shown as `***`: for logging.
    pub fn redacted(&self) -> Redacted<'_> {
        Redacted(self)
    }
}

/// A message displayed with its passwords masked; see [`Message::redacted`].
#[derive(Clone, Copy)]
pub struct Redacted<'a>(&'a Message);

impl fmt::Debug for Redacted<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for Redacted<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = self.0;
        for field in &msg.fields {
            match msg.text(field) {
                _ if is_secret(field.tag) => write!(f, "{}=***|", field.tag)?,
                Some(value) => write!(f, "{}={value}|", field.tag)?,
                None => write!(f, "{}=<{} bytes>|", field.tag, field.end - field.value)?,
            }
        }
        Ok(())
    }
}

/// Tags whose values are never shown: Password(554), NewPassword(925), and the data fields that
/// carry credentials: SecureData(91), RawData(96), EncryptedPassword(1402) and
/// EncryptedNewPassword(1404).
fn is_secret(tag: u32) -> bool {
    use tags::*;
    matches!(tag, PASSWORD | NEW_PASSWORD | SECURE_DATA | RAW_DATA | ENCRYPTED_PASSWORD | ENCRYPTED_NEW_PASSWORD)
}

/// Overwrites with `*` the values of the secret fields in the FIX message `frame` (those
/// [`Message::redacted`] hides), so its length and layout stay as they were, if it's a Logon or a
/// UserRequest: the messages that carry passwords. Others are left as they are, so a News's
/// RawData(96) isn't hidden, and scanning them stops at MsgType. A data field ends where its
/// Length field, just before it, says, as `data` defines them, so a value with SOH in it doesn't
/// hide what follows. Scanning stops at the first bytes that aren't a field; a value with no SOH
/// after it runs to the end.
#[doc(hidden)]
pub fn mask_secrets(frame: &mut [u8], data: &DataFields) {
    let mut at = 0;
    // The field just read, with its value if that's a length.
    let mut previous: Option<(u32, Option<usize>)> = None;
    while at < frame.len() {
        let Some(equals) = frame[at..].iter().position(|&b| b == b'=') else { return };
        let Some(tag) = parse_tag(&frame[at..at + equals]) else { return };
        let value = at + equals + 1;
        let declared = match previous {
            Some((length_tag, Some(length))) if data.length_tag(tag) == Some(length_tag) => Some(length),
            _ => None,
        };
        let end = match declared {
            Some(length) if frame.get(value + length) == Some(&SOH) => value + length,
            // Without an SOH, to the end: a frame cut short still has its secrets masked.
            _ => frame[value..].iter().position(|&b| b == SOH).map_or(frame.len(), |length| value + length),
        };
        if tag == tags::MSG_TYPE && !matches!(&frame[value..end], b"A" | b"BE") {
            return;
        }
        previous = Some((tag, parse_length(&frame[value..end])));
        if is_secret(tag) {
            frame[value..end].fill(b'*');
        }
        at = end + 1;
    }
}

/// A typed repeating-group entry. Implemented by the structs generated with `fix_group!`.
pub trait FixGroup: Sized {
    /// The group's fields, delimiter first.
    const SPEC: GroupSpec;

    /// The entry's borrowed form, which parses it.
    type Ref<'a>: FixGroupRef<'a, Owned = Self>;

    /// Reads one entry from its fields.
    ///
    /// # Errors
    ///
    /// The first problem found in the entry: a required field missing, or a value that doesn't
    /// convert.
    fn from_fields(entry: FieldView<'_>) -> Result<Self, FieldError>;

    /// Appends this entry's fields, delimiter first.
    fn write(&self, msg: &mut Message);

    /// Reads every entry of this group, introduced by `count_tag`, out of `fields`.
    ///
    /// # Errors
    ///
    /// As [`FieldView::group`], and the first problem found in an entry.
    fn read(fields: &mut FieldView<'_>, count_tag: u32) -> Result<Vec<Self>, FieldError> {
        fields.group(count_tag, &Self::SPEC)?.into_iter().map(Self::from_fields).collect()
    }
}

/// A repeating-group entry's borrowed form, generated by `fix_group!` as `NameRef<'a>`: its
/// string, data, list and nested group fields borrow from the message.
pub trait FixGroupRef<'a>: Copy + Sized {
    /// The owned entry.
    type Owned: FixGroup;

    /// Reads one entry from its fields.
    ///
    /// Must be a deterministic, pure function of the entry: a [`Group`] parses each entry once
    /// when it's checked and again as it's iterated, and expects the same result.
    ///
    /// # Errors
    ///
    /// The first problem found in the entry: a required field missing, or a value that doesn't
    /// convert.
    fn from_fields(entry: FieldView<'a>) -> Result<Self, FieldError>;

    /// The owned entry.
    fn into_owned(self) -> Self::Owned;
}

/// A repeating group parsed without allocating: its entries were checked when the message was
/// parsed, and are read again as they're iterated.
///
/// A nested group is walked again at each level, both when checked and when iterated; for the
/// depths FIX uses, the cost stays linear in the group's size.
pub struct Group<'a, G> {
    /// The message, or `None` for an absent group.
    msg: Option<&'a Message>,
    /// The index range of the entries: after the NumInGroup field, to the end of the group.
    start: usize,
    end: usize,
    /// The number of entries.
    count: u32,
    _entry: PhantomData<fn() -> G>,
}

impl<'a, G> Group<'a, G> {
    /// An absent group, with no entries.
    pub fn empty() -> Self {
        Group { msg: None, start: 0, end: 0, count: 0, _entry: PhantomData }
    }

    /// The group whose `count` entries, already checked, span `start..end` of `msg`'s fields.
    pub(crate) fn new(msg: &'a Message, start: usize, end: usize, count: u32) -> Self {
        check_range(msg.fields.len(), start, end, count);
        Group { msg: Some(msg), start, end, count, _entry: PhantomData }
    }

    /// How many entries there are.
    pub fn len(&self) -> usize {
        usize::try_from(self.count).expect("a u32 fits in usize")
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
}

impl<'a, G: FixGroupRef<'a>> Group<'a, G> {
    /// The entries, in order.
    pub fn iter(&self) -> GroupIter<'a, G> {
        GroupIter { entries: self.entries(), _entry: PhantomData }
    }

    /// The owned entries.
    pub fn into_owned(self) -> Vec<G::Owned> {
        self.iter().map(G::into_owned).collect()
    }

    /// Each entry's fields, in order.
    fn entries(&self) -> Entries<'a> {
        let spec: &'static GroupSpec = &<G::Owned as FixGroup>::SPEC;
        Entries { msg: self.msg, next: self.start, end: self.end, remaining: self.len(), spec }
    }
}

/// Asserts that `count` entries can span `start..end` of a message's `len` fields: each entry
/// takes at least one. Debug only, as it runs for every group parsed: the parser has already
/// checked the range, and a bad one still panics as the group is iterated.
fn check_range(len: usize, start: usize, end: usize, count: u32) {
    debug_assert!(start <= end, "entries {start}..{end} run backwards");
    debug_assert!(end <= len, "entries {start}..{end} out of bounds of {len} fields");
    debug_assert_eq!(count == 0, start == end, "entries {start}..{end} for a count of {count}");
}

impl<G> Default for Group<'_, G> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<G> Clone for Group<'_, G> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<G> Copy for Group<'_, G> {}

impl<'a, G: FixGroupRef<'a> + fmt::Debug> fmt::Debug for Group<'a, G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// Compares entries, not where they are in the message.
impl<'a, G: FixGroupRef<'a> + PartialEq> PartialEq for Group<'a, G> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl<'a, G: FixGroupRef<'a> + Eq> Eq for Group<'a, G> {}

impl<'a, G: FixGroupRef<'a>> IntoIterator for Group<'a, G> {
    type Item = G;
    type IntoIter = GroupIter<'a, G>;

    fn into_iter(self) -> GroupIter<'a, G> {
        self.iter()
    }
}

impl<'a, G: FixGroupRef<'a>> IntoIterator for &Group<'a, G> {
    type Item = G;
    type IntoIter = GroupIter<'a, G>;

    fn into_iter(self) -> GroupIter<'a, G> {
        self.iter()
    }
}

/// The entries of a [`Group`], in order.
pub struct GroupIter<'a, G> {
    entries: Entries<'a>,
    _entry: PhantomData<fn() -> G>,
}

impl<G> fmt::Debug for GroupIter<'_, G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GroupIter").finish_non_exhaustive()
    }
}

impl<'a, G: FixGroupRef<'a>> Iterator for GroupIter<'a, G> {
    type Item = G;

    fn next(&mut self) -> Option<G> {
        self.entries.next().map(|entry| G::from_fields(entry).expect("checked when parsed"))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.entries.size_hint()
    }
}

impl<'a, G: FixGroupRef<'a>> ExactSizeIterator for GroupIter<'a, G> {}

impl<'a, G: FixGroupRef<'a>> std::iter::FusedIterator for GroupIter<'a, G> {}

/// The fields of each entry of a checked group, found again by walking it. Not generic over the
/// entry type, so one walk serves every group.
struct Entries<'a> {
    msg: Option<&'a Message>,
    next: usize,
    end: usize,
    remaining: usize,
    spec: &'static GroupSpec,
}

impl<'a> Iterator for Entries<'a> {
    type Item = FieldView<'a>;

    #[inline(never)]
    fn next(&mut self) -> Option<FieldView<'a>> {
        if self.remaining == 0 {
            debug_assert_eq!(self.next, self.end, "the count covers the group");
            return None;
        }
        let msg = self.msg.expect("a group with entries has its message");
        let start = self.next;
        let end = entry_end(msg, start, self.end, self.spec).expect("checked when parsed");
        self.next = end;
        self.remaining -= 1;
        Some(FieldView { msg, start, end, excluded: Vec::new() })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

/// A typed message body. Implemented by the structs generated with `fix_message!`.
///
/// ```
/// use turbojet::fields::{Decimal, UtcTimestamp};
/// use turbojet::{FixMessage, Message};
/// use turbojet_fix::fix42::{HandlInst, NewOrderSingle, NewOrderSingleRequired, OrdType, Side};
///
/// let mut order = NewOrderSingle::new(NewOrderSingleRequired {
///     cl_ord_id: "order-1".into(),
///     handl_inst: HandlInst::AutomatedExecutionNoIntervention.into(),
///     symbol: "ACME".into(),
///     side: Side::Buy.into(),
///     transact_time: UtcTimestamp::now(),
///     ord_type: OrdType::Market.into(),
/// });
/// order.order_qty = Some(Decimal::from(100));
/// let msg: Message = order.into(); // what SessionHandle::send takes
/// let back = NewOrderSingle::from_message(&msg)?; // or msg.parse::<NewOrderSingle>()
/// assert_eq!(back.cl_ord_id, "order-1");
/// # Ok::<(), turbojet::FieldError>(())
/// ```
pub trait FixMessage: Sized + Into<Message> {
    /// The message's MsgType(35).
    const MSG_TYPE: MsgType;

    /// The message's borrowed form, which parses it.
    type Ref<'a>: FixMessageRef<'a, Owned = Self>;

    /// Reads the body fields; header fields, and body fields the message doesn't define, are
    /// ignored. Doesn't check the MsgType, so a message of another type may parse: use
    /// [`Message::parse`], which does.
    ///
    /// # Errors
    ///
    /// The first problem found in the body: a required field missing, a value that doesn't convert,
    /// or a repeating group that doesn't match its count or order.
    fn from_message(msg: &Message) -> Result<Self, FieldError>;

    /// [`from_message`](Self::from_message), failing with [`FieldErrorKind::NotDefined`] on the
    /// first body tag the message doesn't define, if it's otherwise valid.
    ///
    /// # Errors
    ///
    /// As [`from_message`](Self::from_message), and [`NotDefined`](FieldErrorKind::NotDefined) for
    /// the first body tag the message doesn't define.
    fn from_message_strict(msg: &Message) -> Result<Self, FieldError>;

    /// The message body, starting with MsgType(35). The session adds the standard header.
    fn to_message(&self) -> Message;

    /// Replaces what `msg` holds with [`to_message`](Self::to_message)'s body. `fix_message!`
    /// writes it in place, keeping `msg`'s allocations, so a message reused for each one is built
    /// without allocating once it has grown; this default allocates a new one.
    fn write_into(&self, msg: &mut Message) {
        *msg = self.to_message();
    }
}

/// What an application sends from a session's callbacks (`turbojet::Context::send`): a
/// [`Message`], or any typed [`FixMessage`].
pub trait Reply: sealed::Sealed {
    /// The message to send: this one, or a typed message written into `spare`'s, a message the
    /// session reuses.
    #[doc(hidden)]
    fn __into_message(self, spare: impl FnOnce() -> Message) -> Message;
}

impl Reply for Message {
    fn __into_message(self, _spare: impl FnOnce() -> Message) -> Message {
        self
    }
}

impl<T: FixMessage> Reply for T {
    fn __into_message(self, spare: impl FnOnce() -> Message) -> Message {
        let mut msg = spare();
        self.write_into(&mut msg);
        msg
    }
}

mod sealed {
    pub trait Sealed {}

    impl Sealed for super::Message {}
    impl<T: super::FixMessage> Sealed for T {}
}

/// A typed message's borrowed form, generated by `fix_message!` as `NameRef<'a>`: parsing finds
/// where the fields are, without allocating, and each field's method converts it when called,
/// borrowing strings, data and groups from the message.
///
/// Parsing checks the structure: that the required fields are there and each group matches its
/// count. A value that doesn't convert fails when it's read, or when the message is made owned.
///
/// ```
/// use turbojet::{FixMessageRef, Message};
/// use turbojet_fix::fix42::{NewOrderSingle, NewOrderSingleRef};
///
/// let msg: Message = "8=FIX.4.2|35=D|11=order-1|21=1|55=ACME|54=1|60=20261025-12:00:00|40=1".parse().unwrap();
/// let order: NewOrderSingleRef = msg.parse()?; // borrows from msg
/// assert_eq!(order.cl_ord_id()?, "order-1");
/// let kept: NewOrderSingle = order.into_owned()?; // to keep it past msg
/// # Ok::<(), turbojet::FieldError>(())
/// ```
pub trait FixMessageRef<'a>: Copy + Sized {
    /// The message's MsgType(35): the owned message's.
    const MSG_TYPE: MsgType = <Self::Owned as FixMessage>::MSG_TYPE;

    /// The owned message.
    type Owned: FixMessage;

    /// Finds the body fields; header fields, and body fields the message doesn't define, are
    /// ignored. Doesn't check the MsgType, so a message of another type may parse: use
    /// [`Message::parse`], which does.
    ///
    /// # Errors
    ///
    /// The first problem found in the body's structure: a required field missing, or a repeating
    /// group that doesn't match its count or order.
    fn from_message(msg: &'a Message) -> Result<Self, FieldError>;

    /// [`from_message`](Self::from_message), failing with [`FieldErrorKind::NotDefined`] on the
    /// first body tag the message doesn't define, if it's otherwise valid.
    ///
    /// # Errors
    ///
    /// As [`from_message`](Self::from_message), and [`NotDefined`](FieldErrorKind::NotDefined) for
    /// the first body tag the message doesn't define.
    fn from_message_strict(msg: &'a Message) -> Result<Self, FieldError>;

    /// The owned message, every field converted.
    ///
    /// # Errors
    ///
    /// As the owned message's [`from_message`](FixMessage::from_message): the first field, in
    /// declaration order, whose value doesn't convert, or a group entry that doesn't parse.
    fn into_owned(self) -> Result<Self::Owned, FieldError>;
}

/// What [`Message::parse`] can parse into: a typed message, owned or borrowed.
///
/// Implemented for every [`FixMessage`], and by `fix_message!` for each borrowed form. A
/// [`FixMessageRef`] written by hand needs its own impl to be parsed with [`Message::parse`].
///
/// Its items are named apart from those of [`FixMessage`] and [`FixMessageRef`], so `Name::MSG_TYPE`
/// and `Name::from_message` stay unambiguous with all three traits in scope.
pub trait FromMessage<'a>: Sized {
    /// The message's MsgType(35), which [`Message::parse`] checks.
    const PARSED_MSG_TYPE: MsgType;

    /// Reads the body fields; header fields, and body fields the message doesn't define, are
    /// ignored. Doesn't check the MsgType.
    ///
    /// # Errors
    ///
    /// The first problem found in the body: a required field missing, a value that doesn't convert,
    /// or a repeating group that doesn't match its count or order.
    fn parse_from(msg: &'a Message) -> Result<Self, FieldError>;

    /// [`parse_from`](Self::parse_from), failing with [`FieldErrorKind::NotDefined`] on the
    /// first body tag the message doesn't define, if it's otherwise valid.
    ///
    /// # Errors
    ///
    /// As [`parse_from`](Self::parse_from), and [`NotDefined`](FieldErrorKind::NotDefined) for the
    /// first body tag the message doesn't define.
    fn parse_strict_from(msg: &'a Message) -> Result<Self, FieldError>;
}

impl<'a, T: FixMessage> FromMessage<'a> for T {
    const PARSED_MSG_TYPE: MsgType = <T as FixMessage>::MSG_TYPE;

    fn parse_from(msg: &'a Message) -> Result<Self, FieldError> {
        <T as FixMessage>::from_message(msg)
    }

    fn parse_strict_from(msg: &'a Message) -> Result<Self, FieldError> {
        <T as FixMessage>::from_message_strict(msg)
    }
}

/// A field that is missing or cannot be converted to its type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    /// The field's tag.
    pub tag: u32,
    /// What is wrong with it.
    pub kind: FieldErrorKind,
}

/// Why a field was rejected; see [`FieldError`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldErrorKind {
    /// A required field is absent.
    Missing,
    /// Well-formed but not a permitted value; holds the raw value.
    IncorrectValue(String),
    /// Not in the field's data format; holds the raw value.
    IncorrectFormat(String),
    /// A repeating group's NumInGroup field disagrees with its number of entries.
    IncorrectNumInGroup {
        /// The count the NumInGroup field gives.
        declared: u32,
        /// The number of entries found.
        found: usize,
    },
    /// A repeating-group entry doesn't start with its delimiter, or repeats a member.
    RepeatingGroupOutOfOrder,
    /// A body tag the message doesn't define, found by [`Message::parse_strict`].
    NotDefined,
}

impl FieldError {
    /// The SessionRejectReason(373) for rejecting a message with this error.
    pub fn reject_reason(&self) -> SessionRejectReason {
        match self.kind {
            FieldErrorKind::Missing => SessionRejectReason::RequiredTagMissing,
            FieldErrorKind::IncorrectValue(_) => SessionRejectReason::ValueIsIncorrect,
            FieldErrorKind::IncorrectFormat(_) => SessionRejectReason::IncorrectDataFormat,
            // Reasons 15 and 16 were added in FIX 4.3; FIX 4.2 has no specific code.
            FieldErrorKind::IncorrectNumInGroup { .. } => SessionRejectReason::IncorrectNumInGroupCount,
            FieldErrorKind::RepeatingGroupOutOfOrder => SessionRejectReason::RepeatingGroupFieldsOutOfOrder,
            FieldErrorKind::NotDefined => SessionRejectReason::TagNotDefinedForMessageType,
        }
    }
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = self.tag;
        match &self.kind {
            FieldErrorKind::Missing => write!(f, "Required tag {tag} missing"),
            FieldErrorKind::IncorrectValue(v) => write!(f, "Value '{v}' is incorrect for tag {tag}"),
            FieldErrorKind::IncorrectFormat(v) => write!(f, "Tag {tag} has incorrect data format: '{v}'"),
            FieldErrorKind::IncorrectNumInGroup { declared, found } => {
                write!(f, "NumInGroup tag {tag} declares {declared} entries but {found} were found")
            }
            FieldErrorKind::NotDefined => write!(f, "Tag {tag} not defined for this message type"),
            FieldErrorKind::RepeatingGroupOutOfOrder => write!(f, "Repeating group field {tag} is out of order"),
        }
    }
}

impl std::error::Error for FieldError {}

#[cfg(test)]
mod tests {
    use super::__private::*;
    use super::*;
    use crate::codec::{Decoded, decode, encode};

    fn from_frame(frame: &[u8]) -> Result<Message, String> {
        Message::from_frame(frame, &DataFields::standard())
    }

    #[test]
    fn delimiters_are_every_equals_and_soh_across_chunks() {
        let bytes: Vec<u8> = (0..200u8).map(|i| [b'=', SOH, b'a', b'1', b'\xff'][usize::from(i % 7 % 5)]).collect();
        for len in [0, 1, 63, 64, 65, 127, 128, 129, 200] {
            let expected: Vec<usize> = (0..len).filter(|&i| bytes[i] == b'=' || bytes[i] == SOH).collect();
            let found: Vec<usize> = Delimiters { bytes: &bytes[..len], chunk: 0, mask: 0 }.collect();
            assert_eq!(found, expected, "{len} bytes");
        }
    }

    #[test]
    fn fixt_application_version_fields_are_header_fields() {
        for tag in [tags::APPL_VER_ID, tags::CSTM_APPL_VER_ID, tags::APPL_EXT_ID] {
            assert!(is_header_or_trailer(tag), "{tag}");
        }
        assert!(!is_header_or_trailer(tags::DEFAULT_APPL_VER_ID), "1137 is a Logon body field");
    }

    #[test]
    fn routing_fields_are_header_fields() {
        for tag in [50, 57, 115, 116, 128, 129, 142, 143, 144, 145, 370, 627, 628] {
            assert!(is_header_or_trailer(tag), "{tag}");
        }
    }

    #[test]
    fn reverse_route_swaps_on_behalf_of_and_deliver_to() {
        let received = Message::new(MsgType::NewOrderSingle)
            .with(tags::ON_BEHALF_OF_COMP_ID, "JCD")
            .with(tags::ON_BEHALF_OF_SUB_ID, "CS")
            .with(tags::ON_BEHALF_OF_LOCATION_ID, "")
            .with(tags::DELIVER_TO_COMP_ID, "HUB");
        let reply = Message::new(MsgType::ExecutionReport).with_reverse_route(&received);
        assert_eq!(reply.get(tags::DELIVER_TO_COMP_ID), Some("JCD"));
        assert_eq!(reply.get(tags::DELIVER_TO_SUB_ID), Some("CS"));
        assert_eq!(reply.get(tags::DELIVER_TO_LOCATION_ID), None, "an empty one isn't copied");
        assert_eq!(reply.get(tags::ON_BEHALF_OF_COMP_ID), Some("HUB"));
        assert_eq!(reply.get(tags::ON_BEHALF_OF_SUB_ID), None);
    }

    #[test]
    fn reverse_route_skips_location_ids_fix40_lacks() {
        let received = Message::new(MsgType::NewOrderSingle)
            .with(tags::BEGIN_STRING, "FIX.4.0")
            .with(tags::ON_BEHALF_OF_COMP_ID, "JCD")
            .with(tags::ON_BEHALF_OF_LOCATION_ID, "CHI");
        let reply = Message::new(MsgType::ExecutionReport).with_reverse_route(&received);
        assert_eq!(reply.get(tags::DELIVER_TO_COMP_ID), Some("JCD"));
        assert_eq!(reply.get(tags::DELIVER_TO_LOCATION_ID), None);
    }

    #[test]
    fn secrets_are_masked_in_place_data_fields_by_their_length() {
        // RawData(96) holds an SOH and what looks like a Password; the real one comes after.
        let mut frame = b"8=FIX.4.4\x019=0\x0135=A\x01553=trader\x0195=9\x0196=a\x01554=b\x01c\x01554=secret\x01925=newer\x0110=000\x01".to_vec();
        let length = frame.len();
        mask_secrets(&mut frame, &DataFields::standard());
        assert_eq!(frame.len(), length);
        assert_eq!(
            String::from_utf8(frame).unwrap().replace('\x01', "|"),
            "8=FIX.4.4|9=0|35=A|553=trader|95=9|96=*********|554=******|925=*****|10=000|"
        );
    }

    #[test]
    fn masking_stops_where_fields_do_without_panicking() {
        let frame = b"8=FIX.4.4\x0135=A\x0195=4\x0196=ab\x01d\x01554=secret\x01".to_vec();
        for end in 0..=frame.len() {
            let mut cut = frame[..end].to_vec();
            mask_secrets(&mut cut, &DataFields::standard());
            assert!(!String::from_utf8_lossy(&cut).contains("secret"), "{end}");
        }
        let mut news = b"8=FIX.4.4\x0135=B\x0195=3\x0196=abc\x01".to_vec();
        mask_secrets(&mut news, &DataFields::standard());
        assert_eq!(news, b"8=FIX.4.4\x0135=B\x0195=3\x0196=abc\x01", "only Logons and UserRequests");
        let mut garbage = b"=\x01x=1\x01554".to_vec();
        mask_secrets(&mut garbage, &DataFields::standard());
        assert_eq!(garbage, b"=\x01x=1\x01554");
    }

    #[test]
    fn redacted_messages_mask_passwords() {
        let msg = Message::new(MsgType::Logon)
            .with(tags::USERNAME, "trader")
            .with(tags::PASSWORD, "secret")
            .with(tags::NEW_PASSWORD, "newer");
        assert_eq!(msg.redacted().to_string(), "35=A|553=trader|554=***|925=***|");
        assert!(msg.to_string().contains("554=secret"), "the message itself is unchanged");
    }

    fn sample() -> Message {
        Message::new(MsgType::NewOrderSingle)
            .with(tags::CL_ORD_ID, "ORD1")
            .with(tags::SYMBOL, "AAPL")
            .with(tags::ORDER_QTY, 100u64)
    }

    #[test]
    fn set_replaces_values_of_any_length_without_leaking_old_bytes() {
        let mut msg = sample();
        msg.set(tags::SYMBOL, "MSFT.OQ"); // longer
        msg.set(tags::CL_ORD_ID, "X"); // shorter
        assert_eq!(msg.get(tags::SYMBOL), Some("MSFT.OQ"));
        assert_eq!(msg.to_string(), "35=D|11=X|55=MSFT.OQ|38=100|", "order and values after replacement");
        // Stale bytes are neither encoded nor compared.
        let wire = String::from_utf8(encode(&msg.clone().with(tags::BEGIN_STRING, "FIX.4.2")).unwrap()).unwrap();
        assert!(!wire.contains("AAPL") && !wire.contains("ORD1"), "{wire}");
        let rebuilt = Message::new(MsgType::NewOrderSingle)
            .with(tags::CL_ORD_ID, "X")
            .with(tags::SYMBOL, "MSFT.OQ")
            .with(tags::ORDER_QTY, 100u64);
        assert_eq!(msg, rebuilt);
    }

    #[test]
    fn push_keeps_duplicate_tags_and_get_returns_the_first() {
        let mut msg = sample();
        msg.push(tags::TEXT, "first");
        msg.push(tags::TEXT, "second");
        assert_eq!(msg.get(tags::TEXT), Some("first"));
        let texts: Vec<_> = msg.fields().filter(|(t, _)| *t == tags::TEXT).map(|(_, v)| v).collect();
        assert_eq!(texts, ["first", "second"]);
    }

    #[test]
    fn multibyte_values_are_sliced_and_counted_in_bytes() {
        let msg =
            Message::new(MsgType::NewOrderSingle).with(tags::BEGIN_STRING, "FIX.4.2").with(tags::TEXT, "prix €5 – ok");
        assert_eq!(msg.get(tags::TEXT), Some("prix €5 – ok"));
        let wire = encode(&msg).unwrap();
        let Decoded::Message(decoded, len) = decode(&wire) else { panic!("did not decode") };
        assert_eq!(len, wire.len(), "BodyLength counts bytes, not chars");
        assert_eq!(decoded.get(tags::TEXT), Some("prix €5 – ok"));
    }

    #[test]
    fn decode_then_encode_reproduces_the_frame_exactly() {
        let frame = b"8=FIX.4.2\x019=65\x0135=D\x0149=C\x0156=G\x0134=2\x0111=ORD1\x0121=1\x0155=AAPL\x0154=1\x0138=100\x0140=1\x0110=063\x01";
        let fixed = {
            // Build the frame with a correct BodyLength and CheckSum.
            let msg = from_frame(frame).unwrap();
            encode(&msg).unwrap()
        };
        let Decoded::Message(msg, _) = decode(&fixed) else { panic!("did not decode") };
        assert_eq!(encode(&msg).unwrap(), fixed);
    }

    #[test]
    fn body_field_defects_are_recorded_and_the_rest_kept() {
        let cases: [(&[u8], Option<u32>, SessionRejectReason, &str); 7] = [
            (b"58", None, SessionRejectReason::InvalidTagNumber, "Field without '='"),
            (b"", None, SessionRejectReason::InvalidTagNumber, "Field without '='"),
            (b"x5=A", None, SessionRejectReason::InvalidTagNumber, "Invalid tag 'x5'"),
            // Zero is named, so the Reject can say RefTagID(371)=0.
            (b"0=A", Some(0), SessionRejectReason::InvalidTagNumber, "Invalid tag '0'"),
            (b"-1=A", None, SessionRejectReason::InvalidTagNumber, "Invalid tag '-1'"),
            (b"1234567890=A", None, SessionRejectReason::InvalidTagNumber, "Invalid tag '1234567890'"),
            (b"58=\xff", Some(58), SessionRejectReason::IncorrectDataFormat, "UTF-8"),
        ];
        for (raw, tag, reason, text) in cases {
            let frame = header_frame(raw);
            let msg = from_frame(&frame).unwrap_or_else(|e| panic!("{raw:?}: {e}"));
            let defect = msg.defect().unwrap_or_else(|| panic!("no defect for {raw:?}"));
            assert_eq!((defect.tag, defect.reason), (tag, reason), "{raw:?}");
            assert!(defect.text.contains(text), "{} (expected {text})", defect.text);
            assert_eq!(msg.get(tags::CL_ORD_ID), Some("A"), "other fields kept");
        }
    }

    #[test]
    fn only_the_first_defect_is_recorded() {
        let msg = from_frame(&header_frame(b"x5=A\x0158=\xff")).unwrap();
        let defect = msg.defect().unwrap();
        assert_eq!((defect.tag, defect.reason), (None, SessionRejectReason::InvalidTagNumber));
    }

    #[test]
    fn long_invalid_tags_are_echoed_in_part() {
        let msg = from_frame(&header_frame(b"abcdefghijklmnopqrstuvwxyz=A")).unwrap();
        assert_eq!(msg.defect().unwrap().text, "Invalid tag 'abcdefghijklmnop…'");
    }

    #[test]
    fn a_non_utf8_value_is_kept_lossily() {
        let msg = from_frame(&header_frame(b"58=caf\xe9")).unwrap();
        assert_eq!(msg.get(tags::TEXT), Some("caf\u{fffd}"));
    }

    #[test]
    fn defects_in_the_header_still_fail() {
        let frames: [&[u8]; 5] = [
            b"8=FIX.4.2\x019=5\x0135=D\x0149=\xff\x0156=US\x0134=2\x0152=20260928-12:00:00\x0110=000\x01",
            b"8=FIX.4.2\x019=5\x0135=D\x0149=THEM\x0156=US\x01x4=2\x0152=20260928-12:00:00\x0110=000\x01",
            b"8=FIX.4.2\x019=5\x0149=THEM\x0156=US\x0134=2\x0152=20260928-12:00:00\x0158\x0110=000\x01",
            // A malformed header value after an earlier body defect.
            b"8=FIX.4.2\x019=5\x0135=D\x0158=\xff\x0149=\xff\x0156=US\x0134=2\x0152=20260928-12:00:00\x0110=000\x01",
            b"8=FIX.4.2\x019=5\x0135=D\x01x5=A\x0149=\xff\x0156=US\x0134=2\x0152=20260928-12:00:00\x0110=000\x01",
        ];
        for frame in frames {
            assert!(from_frame(frame).is_err(), "{:?}", String::from_utf8_lossy(frame));
        }
    }

    #[test]
    fn well_formed_frames_have_no_defect() {
        assert!(from_frame(&header_frame(b"58=ok")).unwrap().defect().is_none());
        assert!(Message::new(MsgType::NewOrderSingle).defect().is_none());
    }

    /// A frame with a full header, ClOrdID=A, then `raw` as the last body field. `from_frame`
    /// doesn't check BodyLength or CheckSum, so they're placeholders.
    fn header_frame(raw: &[u8]) -> Vec<u8> {
        let mut frame =
            b"8=FIX.4.2\x019=5\x0135=D\x0149=THEM\x0156=US\x0134=2\x0152=20260928-12:00:00\x0111=A\x01".to_vec();
        frame.extend_from_slice(raw);
        frame.extend_from_slice(b"\x0110=000\x01");
        frame
    }

    /// Decodes `frames` one after another into one message, checking each against a fresh decode:
    /// same fields (as text and as bytes) and same defect, whatever the previous message left.
    fn read_frames_into_one(frames: &[Vec<u8>]) {
        let data = DataFields::standard();
        let mut scratch = Message::default();
        for (i, frame) in frames.iter().enumerate() {
            let fresh = Message::from_frame(frame, &data);
            let reused = scratch.read_frame(frame, &data).map(|()| &scratch);
            match (fresh, reused) {
                (Ok(fresh), Ok(reused)) => {
                    assert_eq!(&fresh, reused, "frame {i}");
                    assert!(fresh.fields().eq(reused.fields()), "frame {i}: text fields");
                    assert_eq!(fresh.defect(), reused.defect(), "frame {i}: defect");
                }
                (Err(fresh), Err(reused)) => assert_eq!(fresh, reused, "frame {i}"),
                (fresh, reused) => panic!("frame {i}: fresh {fresh:?}, reused {reused:?}"),
            }
        }
    }

    #[test]
    fn a_reused_message_keeps_nothing_from_the_last() {
        let data = encode(
            &Message::new(MsgType::NewOrderSingle)
                .with(tags::BEGIN_STRING, "FIX.4.2")
                .with(tags::SENDER_COMP_ID, "THEM")
                .with(tags::TARGET_COMP_ID, "US")
                .with(tags::MSG_SEQ_NUM, 3u64)
                .with(tags::SENDING_TIME, "20260928-12:00:00")
                .with_data(tags::RAW_DATA_LENGTH, tags::RAW_DATA, b"\xff\x01\xfe"),
        )
        .unwrap();
        assert!(from_frame(&data).unwrap().get(tags::RAW_DATA).is_none(), "the data field is binary");
        let clean = header_frame(b"38=100");
        let long = header_frame(&b"58=x\x01".repeat(40)[..199]);
        read_frames_into_one(&[
            header_frame(b"x5=A"),       // a defect...
            clean.clone(),               // ...gone from the next message
            data,                        // a binary data field...
            clean.clone(),               // ...gone too
            long,                        // a long message...
            clean.clone(),               // ...leaves no fields past the short one's end
            header_frame(b"58=caf\xe9"), // not UTF-8: the buffer is rebuilt field by field
            clean,
        ]);
    }

    #[test]
    fn a_reused_message_survives_a_frame_it_refuses() {
        // MsgSeqNum isn't UTF-8: the frame is refused partway through, the message half filled.
        let refused =
            b"8=FIX.4.2\x019=5\x0135=D\x0149=THEM\x0156=US\x0134=x\xff\x0152=20260928-12:00:00\x0110=000\x01".to_vec();
        assert!(from_frame(&refused).is_err());
        read_frames_into_one(&[header_frame(b"38=100"), refused, header_frame(b"38=200")]);
    }

    /// The tag filter only ever skips a scan for a tag no field has: tags that share a bit (43
    /// and 171, 1128 and 104) are still found, a tag added by `set`, `push_data` or `extend_from`
    /// or decoded is found, and `clear` forgets them all.
    #[test]
    fn lookups_find_every_tag_held_and_none_other() {
        let mut msg = Message::new(MsgType::NewOrderSingle);
        assert_eq!(msg.get(tags::POSS_DUP_FLAG), None);
        msg.push(171, "20261220");
        assert_eq!(msg.get(tags::POSS_DUP_FLAG), None, "171 shares 43's bit, but isn't 43");
        msg.set(tags::POSS_DUP_FLAG, "Y");
        assert!(msg.flag(tags::POSS_DUP_FLAG));
        msg.set(tags::POSS_DUP_FLAG, "N");
        assert_eq!(msg.get(tags::POSS_DUP_FLAG), Some("N"), "set replaced it rather than appending");
        assert_eq!(msg.field_count(), 3);
        msg.push(104, "A");
        assert_eq!(msg.get(1128), None);
        msg.push_data(tags::RAW_DATA_LENGTH, tags::RAW_DATA, b"\xff");
        assert_eq!(msg.get_bytes(tags::RAW_DATA), Some(&b"\xff"[..]));

        let mut copy = Message::default();
        copy.extend_from(&msg, |tag| tag != 104);
        assert_eq!(copy.get(tags::POSS_DUP_FLAG), Some("N"));
        assert_eq!(copy.get(104), None);
        let decoded = decode(&encode(&msg.clone().with(8, "FIX.4.2")).unwrap());
        let Decoded::Message(decoded, _) = decoded else { panic!("{decoded:?}") };
        assert_eq!(decoded.get(tags::POSS_DUP_FLAG), Some("N"));

        msg.clear();
        assert_eq!(msg.get(tags::MSG_TYPE), None);
        assert_eq!(msg.get(tags::POSS_DUP_FLAG), None);
    }

    #[test]
    fn from_frame_keeps_empty_values_for_the_session_to_reject() {
        let msg = from_frame(b"8=FIX.4.2\x0135=D\x0158=\x0111=A\x01").unwrap();
        assert_eq!(msg.get(tags::TEXT), Some(""));
        assert_eq!(msg.get(tags::CL_ORD_ID), Some("A"));
    }

    #[test]
    fn extend_from_copies_kept_fields_with_correct_offsets() {
        let mut source = sample().with(tags::TEXT, "prix €5");
        source.set(tags::SYMBOL, "MSFT.OQ"); // leaves stale "AAPL" bytes in the source buffer
        source.push(tags::SENDER_COMP_ID, "CLIENT");

        let mut target = Message::default().with(tags::BEGIN_STRING, "FIX.4.2");
        target.reserve(source.segments_len(|_| true), source.fields().count());
        target.extend_from(&source, |tag| tag != tags::SENDER_COMP_ID);

        let expected = Message::default()
            .with(tags::BEGIN_STRING, "FIX.4.2")
            .with(tags::MSG_TYPE, "D")
            .with(tags::CL_ORD_ID, "ORD1")
            .with(tags::SYMBOL, "MSFT.OQ")
            .with(tags::ORDER_QTY, 100u64)
            .with(tags::TEXT, "prix €5");
        assert_eq!(target, expected);
        assert_eq!(target.get(tags::TEXT), Some("prix €5"));
        assert_eq!(encode(&target).unwrap(), encode(&expected).unwrap(), "identical on the wire");
        assert!(!String::from_utf8(encode(&target).unwrap()).unwrap().contains("AAPL"), "stale bytes not copied");

        // The copy is a normal message: it can be extended and modified further.
        target.set(tags::SYMBOL, "IBM");
        target.push(tags::ACCOUNT, "A1");
        assert_eq!(target.get(tags::SYMBOL), Some("IBM"));
        assert_eq!(target.get(tags::ACCOUNT), Some("A1"));
    }

    // A Parties-style group with a nested sub-ID group (tags as in FIX 4.4):
    // NoPartyIDs(453) { PartyID(448), PartyIDSource(447), PartyRole(452),
    //                   NoPartySubIDs(802) { PartySubID(523), PartySubIDType(803) } }
    const SUB_IDS: GroupSpec = GroupSpec::new(&[(523, None), (803, None)], &[0, 0]);
    const PARTIES: GroupSpec =
        GroupSpec::new(&[(448, None), (447, None), (452, None), (802, Some(&SUB_IDS))], &[0, 0, 0, 0]);

    /// A spec whose arrays don't match is refused when it's made, not misread later.
    #[test]
    #[should_panic(expected = "a Length tag, or 0, for each field")]
    fn group_specs_need_a_length_entry_per_field() {
        let _ = GroupSpec::new(&[(448, None), (447, None)], &[0]);
    }

    fn raw(text: &str) -> Message {
        Message::from_fields(text.split('|').filter(|f| !f.is_empty()).map(|f| {
            let (tag, value) = f.split_once('=').unwrap();
            (tag.parse::<u32>().unwrap(), value)
        }))
    }

    const WITH_PARTIES: &str =
        "35=D|11=ORD1|453=2|448=A|447=D|452=1|802=2|523=a1|803=1|523=a2|803=2|448=B|452=3|55=AAPL|";

    #[test]
    fn group_entries_and_nested_groups_are_parsed() {
        let msg = raw(WITH_PARTIES);
        let entries = msg.group(453, &PARTIES).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!((entries[0].get(448), entries[0].get(447), entries[0].get(452)), (Some("A"), Some("D"), Some("1")));
        assert_eq!(entries[1].iter().collect::<Vec<_>>(), [(448, "B"), (452, "3")]);

        let mut first = entries[0].clone();
        let subs = first.group(802, &SUB_IDS).unwrap();
        let subs: Vec<_> = subs.iter().map(|e| (e.get(523).unwrap(), e.get(803).unwrap())).collect();
        assert_eq!(subs, [("a1", "1"), ("a2", "2")]);
        assert_eq!(first.get(523), None, "nested entries are hidden once parsed");
    }

    #[test]
    fn parsed_groups_are_hidden_from_top_level_lookups() {
        let msg = raw(WITH_PARTIES);
        let mut body = msg.view();
        assert_eq!(body.get(448), Some("A"), "before parsing, a raw lookup sees the first entry");
        body.group(453, &PARTIES).unwrap();
        assert_eq!(body.get(448), None);
        assert_eq!(body.get(453), Some("2"), "the count field stays visible");
        assert_eq!(body.get(55), Some("AAPL"), "the group ends at the first non-member tag");
        assert_eq!(msg.get(448), Some("A"), "the message itself is unchanged");
    }

    #[test]
    fn absent_and_empty_groups() {
        assert!(raw("35=D|55=AAPL|").group(453, &PARTIES).unwrap().is_empty());
        assert!(raw("35=D|453=0|55=AAPL|").group(453, &PARTIES).unwrap().is_empty());
    }

    #[test]
    fn malformed_groups_are_rejected_with_the_right_reason() {
        use crate::fields::SessionRejectReason::*;
        let cases = [
            // Fewer entries than declared.
            ("35=D|453=3|448=A|448=B|55=X|", 453, IncorrectNumInGroupCount),
            // More entries than declared.
            ("35=D|453=1|448=A|448=B|55=X|", 453, IncorrectNumInGroupCount),
            // The first entry doesn't start with the delimiter.
            ("35=D|453=1|452=1|448=A|55=X|", 452, RepeatingGroupFieldsOutOfOrder),
            // A member repeated within one entry.
            ("35=D|453=1|448=A|452=1|452=2|55=X|", 452, RepeatingGroupFieldsOutOfOrder),
            // Nested groups are checked too.
            ("35=D|453=1|448=A|802=2|523=a1|55=X|", 802, IncorrectNumInGroupCount),
            // The count isn't a number.
            ("35=D|453=x|448=A|", 453, IncorrectDataFormat),
        ];
        for (text, tag, reason) in cases {
            let err = raw(text).group(453, &PARTIES).unwrap_err();
            assert_eq!((err.tag, err.reject_reason()), (tag, reason), "{text}: {err}");
        }
        let err = raw("35=D|453=3|448=A|448=B|").group(453, &PARTIES).unwrap_err();
        assert_eq!(err.to_string(), "NumInGroup tag 453 declares 3 entries but 2 were found");
    }

    // A group whose delimiter is itself a nested NumInGroup, as some FIX Latest groups are:
    // NoOuter(900) { NoPartySubIDs(802) { PartySubID(523), PartySubIDType(803) }, Symbol(55) }
    const LED_BY_GROUP: GroupSpec = GroupSpec::new(&[(802, Some(&SUB_IDS)), (55, None)], &[0, 0]);

    /// `check_group` on the group `count_tag` introduces in `text`, after checking that it agrees
    /// with `scan_group`: the same count and end, or the same error.
    fn check_agrees_with_scan(text: &str, count_tag: u32, spec: &GroupSpec) -> Result<(u32, usize), FieldError> {
        let msg = raw(text);
        let position = msg.fields.iter().position(|f| f.tag == count_tag).unwrap();
        let limit = msg.fields.len();
        let checked = check_group(&msg, position, limit, count_tag, spec);
        let scanned = scan_group(&msg, position, limit, count_tag, spec)
            .map(|(entries, end)| (u32::try_from(entries.len()).unwrap(), end));
        assert_eq!(checked, scanned, "{text}");
        checked
    }

    #[test]
    fn check_group_counts_entries_and_finds_the_end_without_collecting() {
        let cases: [(&str, u32, &GroupSpec, (u32, usize)); 6] = [
            // Flat, three entries, followed by a non-member field.
            ("35=D|453=3|448=A|447=D|448=B|448=C|452=1|55=X|", 453, &PARTIES, (3, 7)),
            // Nested groups inside entries.
            (WITH_PARTIES, 453, &PARTIES, (2, 13)),
            // The delimiter is a nested NumInGroup, which takes its entries with it.
            ("35=X|900=2|802=1|523=a|803=1|55=A|802=2|523=b|523=c|55=B|58=end|", 900, &LED_BY_GROUP, (2, 10)),
            // No entries.
            ("35=D|453=0|55=AAPL|", 453, &PARTIES, (0, 2)),
            // The group runs to the end of the message.
            ("35=D|453=2|448=A|452=1|448=B|", 453, &PARTIES, (2, 5)),
            // A nested group runs to the end of the message.
            ("35=D|453=1|448=A|802=2|523=a1|523=a2|", 453, &PARTIES, (1, 6)),
        ];
        for (text, count_tag, spec, expected) in cases {
            assert_eq!(check_agrees_with_scan(text, count_tag, spec), Ok(expected), "{text}");
        }
    }

    #[test]
    fn check_group_rejects_malformed_groups_as_scan_group_does() {
        let out_of_order = FieldErrorKind::RepeatingGroupOutOfOrder;
        let cases: [(&str, u32, &GroupSpec, u32, FieldErrorKind); 8] = [
            (
                "35=D|453=3|448=A|448=B|55=X|",
                453,
                &PARTIES,
                453,
                FieldErrorKind::IncorrectNumInGroup { declared: 3, found: 2 },
            ),
            (
                "35=D|453=1|448=A|448=B|55=X|",
                453,
                &PARTIES,
                453,
                FieldErrorKind::IncorrectNumInGroup { declared: 1, found: 2 },
            ),
            // A member where the delimiter should be.
            ("35=D|453=2|447=D|448=A|", 453, &PARTIES, 447, out_of_order.clone()),
            ("35=D|453=1|452=1|448=A|55=X|", 453, &PARTIES, 452, out_of_order.clone()),
            // A member repeated within an entry.
            ("35=D|453=1|448=A|452=1|452=2|55=X|", 453, &PARTIES, 452, out_of_order.clone()),
            // A nested group's count is wrong.
            (
                "35=D|453=1|448=A|802=2|523=a1|55=X|",
                453,
                &PARTIES,
                802,
                FieldErrorKind::IncorrectNumInGroup { declared: 2, found: 1 },
            ),
            // A delimiting nested group's count is wrong.
            (
                "35=X|900=1|802=2|523=a|55=A|",
                900,
                &LED_BY_GROUP,
                802,
                FieldErrorKind::IncorrectNumInGroup { declared: 2, found: 1 },
            ),
            ("35=D|453=x|448=A|", 453, &PARTIES, 453, FieldErrorKind::IncorrectFormat("x".into())),
        ];
        for (text, count_tag, spec, tag, kind) in cases {
            assert_eq!(check_agrees_with_scan(text, count_tag, spec), Err(FieldError { tag, kind }), "{text}");
        }
    }

    // ---- Groups parsed without allocating ----

    const PARTY_ID: u32 = 448;
    const PARTY_ID_SOURCE: u32 = 447;
    const PARTY_ROLE: u32 = 452;
    const NO_PARTY_SUB_IDS: u32 = 802;
    const PARTY_SUB_ID: u32 = 523;
    const PARTY_SUB_ID_TYPE: u32 = 803;
    const NO_PARTY_IDS: u32 = 453;

    crate::fix_group! {
        /// A party's sub-ID, as `SUB_IDS`.
        SubId / SubIdRef {
            id: req String = PARTY_SUB_ID,
            kind: opt u32 = PARTY_SUB_ID_TYPE,
        }
    }

    crate::fix_group! {
        /// A party, as `PARTIES`.
        Party / PartyRef {
            id: req String = PARTY_ID,
            source: opt String = PARTY_ID_SOURCE,
            role: opt u32 = PARTY_ROLE,
            sub_ids: group SubId = NO_PARTY_SUB_IDS,
        }
    }

    /// A group taken borrowed, and owned, and the index after it.
    type TakenBothWays<'a, G> = (Group<'a, G>, Vec<<G as FixGroupRef<'a>>::Owned>, usize);

    /// Takes the group `count_tag` introduces in `msg` both ways, checking they agree on the end
    /// index or the error, and returns the borrowed group and the owned entries.
    fn take_both<'a, G: FixGroupRef<'a>>(msg: &'a Message, count_tag: u32) -> Result<TakenBothWays<'a, G>, FieldError> {
        let body = msg.view();
        let index = msg.fields.iter().position(|f| f.tag == count_tag).unwrap();
        let mut owned = None;
        let owned_end = take_group::<G::Owned>(&mut owned, &body, index, count_tag);
        let mut borrowed = None;
        let borrowed_end = take_group_ref::<G>(&mut borrowed, &body, index, count_tag);
        assert_eq!(borrowed_end, owned_end, "{msg}");
        let end = borrowed_end?;
        Ok((borrowed.unwrap(), owned.unwrap(), end))
    }

    #[test]
    fn a_borrowed_group_reads_the_entries_the_owned_one_does() {
        let msg = raw("35=D|453=3|448=A|447=D|452=1|448=B|448=C|452=3|55=X|");
        let (group, owned, end) = take_both::<PartyRef<'_>>(&msg, NO_PARTY_IDS).unwrap();
        assert_eq!(end, 8, "at Symbol");
        assert_eq!((group.len(), group.is_empty()), (3, false));
        assert_eq!(group.iter().len(), 3);
        let mut iter = group.iter();
        iter.next();
        assert_eq!(iter.len(), 2, "counts down");
        let first = group.iter().next().unwrap();
        assert_eq!((first.id, first.source, first.role), ("A", Some("D"), Some(1)));
        assert_eq!(group.iter().map(PartyRef::into_owned).collect::<Vec<_>>(), owned);
        assert_eq!(group.into_owned(), owned);
        assert_eq!(owned.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["A", "B", "C"]);
        assert_eq!(group, group.clone());
        assert!(format!("{group:?}").starts_with("[PartyRef { id: \"A\", source: Some(\"D\")"), "{group:?}");
    }

    #[test]
    fn a_borrowed_group_nests() {
        let msg = raw(WITH_PARTIES);
        let (group, owned, end) = take_both::<PartyRef<'_>>(&msg, NO_PARTY_IDS).unwrap();
        assert_eq!(end, 13);
        assert_eq!(group.into_owned(), owned);
        let first = group.iter().next().unwrap();
        assert_eq!(first.sub_ids.len(), 2);
        let subs: Vec<_> = first.sub_ids.iter().map(|s| (s.id, s.kind)).collect();
        assert_eq!(subs, [("a1", Some(1)), ("a2", Some(2))]);
        assert!(group.iter().nth(1).unwrap().sub_ids.is_empty());
        assert_eq!(owned[0].sub_ids.len(), 2);
    }

    #[test]
    fn a_borrowed_group_fails_as_the_owned_one_does() {
        let count = |declared, found| FieldErrorKind::IncorrectNumInGroup { declared, found };
        let format = |raw: &str| FieldErrorKind::IncorrectFormat(raw.into());
        let out_of_order = FieldErrorKind::RepeatingGroupOutOfOrder;
        let cases = [
            // Malformed: the count is wrong, an entry is out of order, the count isn't a number.
            ("35=D|453=3|448=A|448=B|55=X|", 453, count(3, 2)),
            ("35=D|453=2|447=D|448=A|", 447, out_of_order),
            ("35=D|453=x|448=A|", 453, format("x")),
            // A nested group is malformed.
            ("35=D|453=1|448=A|802=2|523=a1|55=X|", 802, count(2, 1)),
            // An entry fails to convert, the second of three, and the first failure wins; and in a
            // nested group.
            ("35=D|453=3|448=A|448=B|452=x|448=C|452=y|", 452, format("x")),
            ("35=D|453=1|448=A|802=1|523=a1|803=z|", 803, format("z")),
            // A structural error wins over an earlier entry's conversion error.
            ("35=D|453=2|448=A|452=x|448=B|448=C|", 453, count(2, 3)),
            ("35=D|453=2|448=A|802=1|523=a|803=z|448=B|448=C|", 453, count(2, 3)),
            ("35=D|453=2|448=A|802=1|523=a|803=z|448=B|802=2|523=b|", 802, count(2, 1)),
        ];
        for (text, tag, kind) in cases {
            let msg = raw(text);
            let error = take_both::<PartyRef<'_>>(&msg, NO_PARTY_IDS).unwrap_err();
            assert_eq!(error, FieldError { tag, kind }, "{text}");
        }
    }

    #[test]
    fn a_borrowed_group_is_taken_once() {
        let msg = raw("35=D|453=1|448=A|55=X|453=2|448=B|452=1|448=C|58=end|");
        let body = msg.view();
        let mut slot = None;
        assert_eq!(take_group_ref::<PartyRef<'_>>(&mut slot, &body, 1, NO_PARTY_IDS), Ok(3));
        assert_eq!(take_group_ref::<PartyRef<'_>>(&mut slot, &body, 4, NO_PARTY_IDS), Ok(8), "skipped whole");
        let ids: Vec<_> = slot.unwrap().iter().map(|p| p.id).collect();
        assert_eq!(ids, ["A"]);
        let mut owned = None;
        assert_eq!(take_group::<Party>(&mut owned, &body, 1, NO_PARTY_IDS), Ok(3));
        assert_eq!(take_group::<Party>(&mut owned, &body, 4, NO_PARTY_IDS), Ok(8), "skipped whole");
    }

    #[test]
    fn a_malformed_repeated_group_fails_the_parse() {
        // Its end can't be found, so it can't be skipped.
        let msg = raw("35=D|453=1|448=A|453=2|448=B|");
        let body = msg.view();
        let error =
            FieldError { tag: NO_PARTY_IDS, kind: FieldErrorKind::IncorrectNumInGroup { declared: 2, found: 1 } };
        let mut slot = None;
        assert_eq!(take_group_ref::<PartyRef<'_>>(&mut slot, &body, 1, NO_PARTY_IDS), Ok(3));
        assert_eq!(take_group_ref::<PartyRef<'_>>(&mut slot, &body, 3, NO_PARTY_IDS), Err(error.clone()));
        let mut owned = None;
        assert_eq!(take_group::<Party>(&mut owned, &body, 1, NO_PARTY_IDS), Ok(3));
        assert_eq!(take_group::<Party>(&mut owned, &body, 3, NO_PARTY_IDS), Err(error));
    }

    #[test]
    fn a_borrowed_group_with_no_entries() {
        let msg = raw("35=D|453=0|55=X|");
        let (group, owned, end) = take_both::<PartyRef<'_>>(&msg, NO_PARTY_IDS).unwrap();
        assert_eq!((group.len(), group.iter().count(), owned.len(), end), (0, 0, 0, 2));
    }

    #[test]
    fn an_empty_borrowed_group() {
        let group = Group::<PartyRef<'_>>::empty();
        assert_eq!((group.len(), group.is_empty()), (0, true));
        assert_eq!(group.iter().len(), 0);
        assert_eq!(group.iter().next(), None);
        assert_eq!(format!("{group:?}"), "[]");
        assert!(group.into_owned().is_empty());
        assert_eq!(group, Group::empty());
        assert_eq!(group, Group::default());
    }

    #[test]
    fn clones_are_independent() {
        let original = sample();
        let mut copy = original.clone();
        copy.set(tags::SYMBOL, "MSFT");
        assert_eq!(original.get(tags::SYMBOL), Some("AAPL"));
        assert_eq!(copy.get(tags::SYMBOL), Some("MSFT"));
    }

    // ---- Data fields ----

    const BINARY: &[u8] = b"\x00\x01\xff\xfe";

    fn with_raw_data(bytes: &[u8]) -> Message {
        Message::new(MsgType::Logon).with(tags::HEART_BT_INT, 30u64).with_data(
            tags::RAW_DATA_LENGTH,
            tags::RAW_DATA,
            bytes,
        )
    }

    #[test]
    fn data_is_written_after_its_length() {
        let msg = with_raw_data(b"a\x01b");
        let fields: Vec<_> = msg.fields_bytes().collect();
        assert_eq!(
            fields,
            [(35, &b"A"[..]), (108, &b"30"[..]), (tags::RAW_DATA_LENGTH, &b"3"[..]), (tags::RAW_DATA, &b"a\x01b"[..])]
        );
        assert_eq!(msg.get(tags::RAW_DATA), Some("a\x01b"), "UTF-8 data is text too");
    }

    #[test]
    fn binary_data_is_bytes_only() {
        let msg = with_raw_data(BINARY);
        assert_eq!(msg.get_bytes(tags::RAW_DATA), Some(BINARY));
        assert_eq!(msg.get(tags::RAW_DATA), None);
        assert_eq!(msg.get(tags::RAW_DATA_LENGTH), Some("4"));
        assert!(msg.fields().all(|(tag, _)| tag != tags::RAW_DATA), "text fields skip it");
        assert!(msg.view().iter().all(|(tag, _)| tag != tags::RAW_DATA));
        assert_eq!(msg.view().get(tags::RAW_DATA), None);
        assert_eq!(msg.view().get_bytes(tags::RAW_DATA), Some(BINARY));
        assert_eq!(msg.get_bytes(tags::HEART_BT_INT), Some(&b"30"[..]), "text is bytes too");
    }

    #[test]
    fn binary_data_is_encoded_verbatim() {
        let msg = with_raw_data(BINARY).with(tags::BEGIN_STRING, "FIX.4.4").with(tags::TEXT, "after");
        let wire = encode(&msg).unwrap();
        let body = b"35=A\x01108=30\x0195=4\x0196=\x00\x01\xff\xfe\x0158=after\x01";
        let expected = [&format!("8=FIX.4.4\x019={}\x01", body.len()).into_bytes()[..], body].concat();
        assert_eq!(wire[..wire.len() - 7], expected[..]);
    }

    #[test]
    fn set_data_replaces_a_pair_in_place() {
        let mut msg = with_raw_data(BINARY).with(tags::TEXT, "after");
        msg.set_data(tags::RAW_DATA_LENGTH, tags::RAW_DATA, b"xyz");
        let tags_in_order: Vec<u32> = msg.fields_bytes().map(|(tag, _)| tag).collect();
        assert_eq!(tags_in_order, [35, 108, 95, 96, 58]);
        assert_eq!(msg.get(tags::RAW_DATA_LENGTH), Some("3"));
        assert_eq!(msg.get(tags::RAW_DATA), Some("xyz"));
        msg.set_data(tags::RAW_DATA_LENGTH, tags::RAW_DATA, BINARY);
        assert_eq!(msg.get_bytes(tags::RAW_DATA), Some(BINARY));
    }

    #[test]
    fn messages_with_binary_data_compare_by_bytes() {
        assert_eq!(with_raw_data(BINARY), with_raw_data(BINARY));
        assert_ne!(with_raw_data(BINARY), with_raw_data(b"\xff\xff\xfe\xfe"));
        assert_ne!(with_raw_data(BINARY), with_raw_data(b""));
    }

    #[test]
    fn binary_data_is_copied_with_other_fields() {
        let source = with_raw_data(BINARY);
        let mut copy = Message::new(MsgType::Logon);
        copy.extend_from(&source, |tag| tag != tags::MSG_TYPE);
        assert_eq!(copy, source);
    }

    #[test]
    fn display_shows_binary_data_by_length_and_hides_secret_data() {
        let msg = with_raw_data(BINARY).with_data(tags::XML_DATA_LEN, tags::XML_DATA, BINARY);
        assert_eq!(msg.to_string(), "35=A|108=30|95=4|96=<4 bytes>|212=4|213=<4 bytes>|");
        let msg = with_raw_data(b"token").with_data(tags::XML_DATA_LEN, tags::XML_DATA, b"<x/>");
        assert_eq!(msg.redacted().to_string(), "35=A|108=30|95=5|96=***|212=4|213=<x/>|");
    }

    #[test]
    fn a_data_field_may_contain_soh() {
        let msg = from_frame(&header_frame(b"95=5\x0196=a\x01b=c\x0158=after")).unwrap();
        assert!(msg.defect().is_none(), "{:?}", msg.defect());
        assert_eq!(msg.get(tags::RAW_DATA), Some("a\x01b=c"));
        assert_eq!(msg.get(tags::TEXT), Some("after"));
    }

    #[test]
    fn a_data_field_may_hold_bytes_that_are_not_utf8() {
        let msg = from_frame(&header_frame(b"212=4\x01213=\xff\x01\x00\xfe\x0158=after")).unwrap();
        assert!(msg.defect().is_none(), "{:?}", msg.defect());
        assert_eq!(msg.get_bytes(tags::XML_DATA), Some(&b"\xff\x01\x00\xfe"[..]));
        assert_eq!(msg.get(tags::XML_DATA), None);
        assert_eq!(msg.get(tags::TEXT), Some("after"));
        assert_eq!(msg.get(tags::CL_ORD_ID), Some("A"));
    }

    #[test]
    fn a_data_field_at_the_end_of_the_body_takes_its_length() {
        let mut frame = b"8=FIX.4.2\x0135=A\x0195=1\x0196=\x01\x01".to_vec();
        let msg = from_frame(&frame).unwrap();
        assert_eq!(msg.get(tags::RAW_DATA), Some("\x01"));
        frame.extend_from_slice(b"10=000\x01");
        assert_eq!(from_frame(&frame).unwrap().get(tags::CHECK_SUM), Some("000"));
    }

    #[test]
    fn a_wrong_data_length_is_a_defect_on_the_length_field() {
        for raw in [&b"95=2\x0196=abc"[..], b"95=4\x0196=abc", b"95=900\x0196=abc"] {
            let msg = from_frame(&header_frame(raw)).unwrap();
            let defect = msg.defect().unwrap_or_else(|| panic!("{:?}", String::from_utf8_lossy(raw)));
            assert_eq!(defect.tag, Some(tags::RAW_DATA_LENGTH));
            assert_eq!(defect.reason, SessionRejectReason::IncorrectDataFormat);
            assert_eq!(msg.get(tags::RAW_DATA), Some("abc"), "split at SOH as before");
        }
    }

    #[test]
    fn a_data_field_away_from_its_length_ends_at_soh() {
        let msg = from_frame(&header_frame(b"96=a\x01b\x0195=3")).unwrap();
        assert_eq!(msg.get(tags::RAW_DATA), Some("a"));
        assert_eq!(msg.defect().map(|d| d.reason), Some(SessionRejectReason::InvalidTagNumber));
        let msg = from_frame(&header_frame(b"95=3\x0158=x\x0196=abc")).unwrap();
        assert!(msg.defect().is_none());
        assert_eq!(msg.get(tags::RAW_DATA), Some("abc"));
    }

    #[test]
    fn non_utf8_outside_data_fields_is_still_a_defect() {
        let msg = from_frame(&header_frame(b"95=3\x0196=\xff\x01\xfe\x0158=\xff")).unwrap();
        let defect = msg.defect().unwrap();
        assert_eq!(defect.tag, Some(tags::TEXT));
        assert_eq!(msg.get_bytes(tags::RAW_DATA), Some(&b"\xff\x01\xfe"[..]));
    }

    #[test]
    fn venue_data_fields_are_decoded_only_when_known() {
        let frame = header_frame(b"5000=3\x015001=a\x01b");
        let msg = Message::from_frame(&frame, &DataFields::standard().with(5000, 5001)).unwrap();
        assert_eq!(msg.get(5001), Some("a\x01b"));
        let msg = from_frame(&frame).unwrap();
        assert_eq!(msg.get(5001), Some("a"));
        assert!(msg.defect().is_some(), "`b` is a field without '='");
    }

    #[test]
    fn a_decoded_binary_field_encodes_back_to_the_same_bytes() {
        let body = b"95=4\x0196=\x00\x01\xff\xfe\x0158=after";
        let msg = from_frame(&header_frame(body)).unwrap();
        let mut out = Vec::new();
        msg.write_segments(&mut out, |tag| tag == tags::RAW_DATA_LENGTH || tag == tags::RAW_DATA || tag == tags::TEXT);
        assert_eq!(out, [&body[..], b"\x01"].concat());
    }
}
