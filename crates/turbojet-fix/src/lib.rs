// The readme's example uses FIX 4.4, so it's the crate docs only when that version is built.
#![cfg_attr(feature = "fix44", doc = include_str!("../README.md"))]
// The generated messages and groups parse and encode one field per line.
#![allow(clippy::too_many_lines)]

// The generated code names `turbojet::…`, as code generated for an application's own dictionary
// does; here it's the message crate alone, so changes to the engine don't rebuild this one.
extern crate turbojet_message as turbojet;

/// FIX 4.0 (feature `fix40`), with the FIX Unified Repository's names: NewOrderSingle(D) is
/// `OrderSingle` and NewOrderList(E) `OrderList`, as the specification called them, and
/// quantities such as OrderQty(38) are whole numbers (`i64`), as its `int` type was.
///
/// ```
/// use turbojet::FixMessage;
/// use turbojet_fix::fix40::{HandlInst, OrdType, OrderSingle, OrderSingleRequired, Side};
///
/// let order = OrderSingle::new(OrderSingleRequired {
///     cl_ord_id: "ORD1".into(),
///     handl_inst: HandlInst::AutomatedExecutionNoIntervention.into(),
///     symbol: "AAPL".into(),
///     side: Side::Buy.into(),
///     order_qty: 100,
///     ord_type: OrdType::Market.into(),
/// });
/// assert_eq!(order.to_message().parse::<OrderSingle>().unwrap(), order);
/// ```
#[cfg(feature = "fix40")]
pub mod fix40;

/// FIX 4.1 (feature `fix41`), with the FIX Unified Repository's names, as for
/// FIX 4.0: `OrderSingle`, `OrderList`, and whole-number quantities.
///
/// ```
/// use turbojet::FixMessage;
/// use turbojet_fix::fix41::{HandlInst, OrdType, OrderSingle, OrderSingleRequired, Side};
///
/// let mut order = OrderSingle::new(OrderSingleRequired {
///     cl_ord_id: "ORD1".into(),
///     handl_inst: HandlInst::AutomatedExecutionNoIntervention.into(),
///     symbol: "AAPL".into(),
///     side: Side::Buy.into(),
///     ord_type: OrdType::Market.into(),
/// });
/// order.order_qty = Some(100);
/// assert_eq!(order.to_message().parse::<OrderSingle>().unwrap(), order);
/// ```
#[cfg(feature = "fix41")]
pub mod fix41;

/// FIX 4.2 (feature `fix42`), from the official Orchestra file (Extension Pack 310); see
/// [Orchimate](https://orchimate.org/fixtrading/fix-4.2) for the specification's descriptions.
///
/// It corrects one mistake in the file, with `turbojet-codegen --optional`: QuoteCancel's
/// NoQuoteEntries is optional here, though the file marks it required, because a cancel-all
/// request (QuoteCancelType 4) has no entries. FIX 4.4 made the same correction.
///
/// ```
/// use turbojet::FixMessage;
/// use turbojet::fields::{FromFix, UtcTimestamp};
/// use turbojet_fix::fix42::{HandlInst, NewOrderSingle, NewOrderSingleRequired, OrdType, Side};
///
/// let now = UtcTimestamp::from_fix("20260928-12:00:00.000").unwrap();
/// let order = NewOrderSingle::new(NewOrderSingleRequired {
///     cl_ord_id: "ORD1".into(),
///     handl_inst: HandlInst::AutomatedExecutionNoIntervention.into(),
///     symbol: "AAPL".into(),
///     side: Side::Buy.into(),
///     transact_time: now,
///     ord_type: OrdType::Market.into(),
/// });
/// assert_eq!(order.to_message().parse::<NewOrderSingle>().unwrap(), order);
/// ```
#[cfg(feature = "fix42")]
pub mod fix42;

/// FIX 4.3 (feature `fix43`), converted from the FIX Unified Repository. The four groups FIX 4.3
/// declares inline in components have their FIX 4.4 names.
///
/// ```
/// use turbojet::FixMessage;
/// use turbojet::fields::{FromFix, UtcTimestamp};
/// use turbojet_fix::fix43::{HandlInst, NewOrderSingle, NewOrderSingleRequired, OrdType, Parties, Side};
///
/// let now = UtcTimestamp::from_fix("20260928-12:00:00.000").unwrap();
/// let mut order = NewOrderSingle::new(NewOrderSingleRequired {
///     cl_ord_id: "ORD1".into(),
///     handl_inst: HandlInst::AutomatedExecutionNoIntervention.into(),
///     side: Side::Buy.into(),
///     transact_time: now,
///     ord_type: OrdType::Market.into(),
/// });
/// order.symbol = Some("AAPL".into());
/// order.party_ids.push(Parties::new("FIRM"));
/// assert_eq!(order.to_message().parse::<NewOrderSingle>().unwrap(), order);
/// ```
#[cfg(feature = "fix43")]
pub mod fix43;

/// FIX 4.4 (feature `fix44`), from the official Orchestra file (Extension Pack 311); see
/// [Orchimate](https://orchimate.org/fixtrading/fix-4.4) for the specification's descriptions.
#[cfg(feature = "fix44")]
pub mod fix44;

/// FIX 5.0 (feature `fix50`), converted from the FIX Unified Repository. It runs over the FIXT
/// 1.1 session protocol: give the session BeginString `FIXT.1.1` and `ApplVerID::Fix50`.
///
/// ```
/// use turbojet::FixMessage;
/// use turbojet::fields::{FromFix, UtcTimestamp};
/// use turbojet_fix::fix50::{NewOrderSingle, NewOrderSingleRequired, OrdType, Side};
///
/// let now = UtcTimestamp::from_fix("20260928-12:00:00.000").unwrap();
/// let order = NewOrderSingle::new(NewOrderSingleRequired {
///     cl_ord_id: "ORD1".into(),
///     side: Side::Buy.into(),
///     transact_time: now,
///     ord_type: OrdType::Market.into(),
/// });
/// assert_eq!(order.to_message().parse::<NewOrderSingle>().unwrap(), order);
/// ```
#[cfg(feature = "fix50")]
pub mod fix50;

/// FIX 5.0 SP1 (feature `fix50sp1`), converted from the FIX Unified Repository. It runs over the
/// FIXT 1.1 session protocol: give the session BeginString `FIXT.1.1` and `ApplVerID::Fix50Sp1`.
///
/// ```
/// use turbojet::FixMessage;
/// use turbojet::fields::{FromFix, UtcTimestamp};
/// use turbojet_fix::fix50sp1::{NewOrderSingle, NewOrderSingleRequired, OrdType, Side};
///
/// let now = UtcTimestamp::from_fix("20260928-12:00:00.000").unwrap();
/// let order = NewOrderSingle::new(NewOrderSingleRequired {
///     cl_ord_id: "ORD1".into(),
///     side: Side::Buy.into(),
///     transact_time: now,
///     ord_type: OrdType::Market.into(),
/// });
/// assert_eq!(order.to_message().parse::<NewOrderSingle>().unwrap(), order);
/// ```
#[cfg(feature = "fix50sp1")]
pub mod fix50sp1;

/// FIX 5.0 SP2 (feature `fix50sp2`), converted from the FIX Unified Repository: the base SP2
/// specification, as extension packs after it are in FIX Latest. It runs over the FIXT 1.1
/// session protocol, whose official Orchestra file gives the header and trailer; give the session
/// BeginString `FIXT.1.1` and `ApplVerID::Fix50Sp2`. Generate your own with a venue's dictionary
/// with `turbojet-codegen OrchestraFIX50SP2.xml --transport FIXTSession.xml --merge venue.xml`.
///
/// ```
/// use turbojet::FixMessage;
/// use turbojet::fields::{FromFix, UtcTimestamp};
/// use turbojet_fix::fix50sp2::{NewOrderSingle, NewOrderSingleRequired, OrdType, Parties, Side};
///
/// let now = UtcTimestamp::from_fix("20260928-12:00:00.000").unwrap();
/// let mut order = NewOrderSingle::new(NewOrderSingleRequired {
///     cl_ord_id: "ORD1".into(),
///     side: Side::Buy.into(),
///     transact_time: now,
///     ord_type: OrdType::Market.into(),
/// });
/// order.symbol = Some("AAPL".into());
/// order.party_ids.push(Parties::new("FIRM"));
/// assert_eq!(order.to_message().parse::<NewOrderSingle>().unwrap(), order);
/// ```
#[cfg(feature = "fix50sp2")]
pub mod fix50sp2;

/// FIX Latest (feature `fixlatest`), from the official Orchestra file (Extension Pack 312): FIX
/// 5.0 SP2 with every extension pack since. Its file has its own session messages, header and
/// trailer, FIXT 1.1's with the extension packs' fields; give the session BeginString `FIXT.1.1`
/// and `ApplVerID::FixLatest`. It's about four times FIX 5.0 SP2's size and builds about as much
/// slower, so an application that needs a few of its messages can generate just those with
/// `turbojet-codegen OrchestraFIXLatest.xml --message NewOrderSingle`.
///
/// ```
/// use turbojet::FixMessage;
/// use turbojet::fields::{FromFix, UtcTimestamp};
/// use turbojet_fix::fixlatest::{NewOrderSingle, NewOrderSingleRequired, OrdType, Parties, Side};
///
/// let now = UtcTimestamp::from_fix("20260928-12:00:00.000").unwrap();
/// let mut order = NewOrderSingle::new(NewOrderSingleRequired {
///     cl_ord_id: "ORD1".into(),
///     side: Side::Buy.into(),
///     transact_time: now,
///     ord_type: OrdType::Market.into(),
/// });
/// order.symbol = Some("AAPL".into());
/// order.party_ids.push(Parties::new("FIRM"));
/// assert_eq!(order.to_message().parse::<NewOrderSingle>().unwrap(), order);
/// ```
#[cfg(feature = "fixlatest")]
pub mod fixlatest;
