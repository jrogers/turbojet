//! Tag numbers, one per dictionary field.

/// Account(1).
pub const ACCOUNT: u32 = 1;
/// AdvId(2).
pub const ADV_ID: u32 = 2;
/// AdvRefID(3).
pub const ADV_REF_ID: u32 = 3;
/// AdvSide(4).
pub const ADV_SIDE: u32 = 4;
/// AdvTransType(5).
pub const ADV_TRANS_TYPE: u32 = 5;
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
/// Commission(12).
pub const COMMISSION: u32 = 12;
/// CommType(13).
pub const COMM_TYPE: u32 = 13;
/// CumQty(14).
pub const CUM_QTY: u32 = 14;
/// Currency(15).
pub const CURRENCY: u32 = 15;
/// EndSeqNo(16).
pub const END_SEQ_NO: u32 = 16;
/// ExecID(17).
pub const EXEC_ID: u32 = 17;
/// ExecInst(18).
pub const EXEC_INST: u32 = 18;
/// ExecRefID(19).
pub const EXEC_REF_ID: u32 = 19;
/// HandlInst(21).
pub const HANDL_INST: u32 = 21;
/// SecurityIDSource(22).
pub const SECURITY_ID_SOURCE: u32 = 22;
/// IOIID(23).
pub const IOI_ID: u32 = 23;
/// IOIQltyInd(25).
pub const IOI_QLTY_IND: u32 = 25;
/// IOIRefID(26).
pub const IOI_REF_ID: u32 = 26;
/// IOIQty(27).
pub const IOI_QTY: u32 = 27;
/// IOITransType(28).
pub const IOI_TRANS_TYPE: u32 = 28;
/// LastCapacity(29).
pub const LAST_CAPACITY: u32 = 29;
/// LastMkt(30).
pub const LAST_MKT: u32 = 30;
/// LastPx(31).
pub const LAST_PX: u32 = 31;
/// LastQty(32).
pub const LAST_QTY: u32 = 32;
/// NoLinesOfText(33).
pub const NO_LINES_OF_TEXT: u32 = 33;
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
/// OrigTime(42).
pub const ORIG_TIME: u32 = 42;
/// PossDupFlag(43).
pub const POSS_DUP_FLAG: u32 = 43;
/// Price(44).
pub const PRICE: u32 = 44;
/// RefSeqNum(45).
pub const REF_SEQ_NUM: u32 = 45;
/// SecurityID(48).
pub const SECURITY_ID: u32 = 48;
/// SenderCompID(49).
pub const SENDER_COMP_ID: u32 = 49;
/// SenderSubID(50).
pub const SENDER_SUB_ID: u32 = 50;
/// SendingTime(52).
pub const SENDING_TIME: u32 = 52;
/// Quantity(53).
pub const QUANTITY: u32 = 53;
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
/// Urgency(61).
pub const URGENCY: u32 = 61;
/// ValidUntilTime(62).
pub const VALID_UNTIL_TIME: u32 = 62;
/// SettlType(63).
pub const SETTL_TYPE: u32 = 63;
/// SettlDate(64).
pub const SETTL_DATE: u32 = 64;
/// SymbolSfx(65).
pub const SYMBOL_SFX: u32 = 65;
/// ListID(66).
pub const LIST_ID: u32 = 66;
/// ListSeqNo(67).
pub const LIST_SEQ_NO: u32 = 67;
/// TotNoOrders(68).
pub const TOT_NO_ORDERS: u32 = 68;
/// ListExecInst(69).
pub const LIST_EXEC_INST: u32 = 69;
/// AllocID(70).
pub const ALLOC_ID: u32 = 70;
/// AllocTransType(71).
pub const ALLOC_TRANS_TYPE: u32 = 71;
/// RefAllocID(72).
pub const REF_ALLOC_ID: u32 = 72;
/// NoOrders(73).
pub const NO_ORDERS: u32 = 73;
/// AvgPxPrecision(74).
pub const AVG_PX_PRECISION: u32 = 74;
/// TradeDate(75).
pub const TRADE_DATE: u32 = 75;
/// PositionEffect(77).
pub const POSITION_EFFECT: u32 = 77;
/// NoAllocs(78).
pub const NO_ALLOCS: u32 = 78;
/// AllocAccount(79).
pub const ALLOC_ACCOUNT: u32 = 79;
/// AllocQty(80).
pub const ALLOC_QTY: u32 = 80;
/// ProcessCode(81).
pub const PROCESS_CODE: u32 = 81;
/// NoRpts(82).
pub const NO_RPTS: u32 = 82;
/// RptSeq(83).
pub const RPT_SEQ: u32 = 83;
/// CxlQty(84).
pub const CXL_QTY: u32 = 84;
/// NoDlvyInst(85).
pub const NO_DLVY_INST: u32 = 85;
/// AllocStatus(87).
pub const ALLOC_STATUS: u32 = 87;
/// AllocRejCode(88).
pub const ALLOC_REJ_CODE: u32 = 88;
/// Signature(89).
pub const SIGNATURE: u32 = 89;
/// SecureDataLen(90).
pub const SECURE_DATA_LEN: u32 = 90;
/// SecureData(91).
pub const SECURE_DATA: u32 = 91;
/// SignatureLength(93).
pub const SIGNATURE_LENGTH: u32 = 93;
/// EmailType(94).
pub const EMAIL_TYPE: u32 = 94;
/// RawDataLength(95).
pub const RAW_DATA_LENGTH: u32 = 95;
/// RawData(96).
pub const RAW_DATA: u32 = 96;
/// PossResend(97).
pub const POSS_RESEND: u32 = 97;
/// EncryptMethod(98).
pub const ENCRYPT_METHOD: u32 = 98;
/// StopPx(99).
pub const STOP_PX: u32 = 99;
/// ExDestination(100).
pub const EX_DESTINATION: u32 = 100;
/// CxlRejReason(102).
pub const CXL_REJ_REASON: u32 = 102;
/// OrdRejReason(103).
pub const ORD_REJ_REASON: u32 = 103;
/// IOIQualifier(104).
pub const IOI_QUALIFIER: u32 = 104;
/// Issuer(106).
pub const ISSUER: u32 = 106;
/// SecurityDesc(107).
pub const SECURITY_DESC: u32 = 107;
/// HeartBtInt(108).
pub const HEART_BT_INT: u32 = 108;
/// MinQty(110).
pub const MIN_QTY: u32 = 110;
/// MaxFloor(111).
pub const MAX_FLOOR: u32 = 111;
/// TestReqID(112).
pub const TEST_REQ_ID: u32 = 112;
/// ReportToExch(113).
pub const REPORT_TO_EXCH: u32 = 113;
/// LocateReqd(114).
pub const LOCATE_REQD: u32 = 114;
/// OnBehalfOfCompID(115).
pub const ON_BEHALF_OF_COMP_ID: u32 = 115;
/// OnBehalfOfSubID(116).
pub const ON_BEHALF_OF_SUB_ID: u32 = 116;
/// QuoteID(117).
pub const QUOTE_ID: u32 = 117;
/// NetMoney(118).
pub const NET_MONEY: u32 = 118;
/// SettlCurrAmt(119).
pub const SETTL_CURR_AMT: u32 = 119;
/// SettlCurrency(120).
pub const SETTL_CURRENCY: u32 = 120;
/// ForexReq(121).
pub const FOREX_REQ: u32 = 121;
/// OrigSendingTime(122).
pub const ORIG_SENDING_TIME: u32 = 122;
/// GapFillFlag(123).
pub const GAP_FILL_FLAG: u32 = 123;
/// NoExecs(124).
pub const NO_EXECS: u32 = 124;
/// ExpireTime(126).
pub const EXPIRE_TIME: u32 = 126;
/// DKReason(127).
pub const DK_REASON: u32 = 127;
/// DeliverToCompID(128).
pub const DELIVER_TO_COMP_ID: u32 = 128;
/// DeliverToSubID(129).
pub const DELIVER_TO_SUB_ID: u32 = 129;
/// IOINaturalFlag(130).
pub const IOI_NATURAL_FLAG: u32 = 130;
/// QuoteReqID(131).
pub const QUOTE_REQ_ID: u32 = 131;
/// BidPx(132).
pub const BID_PX: u32 = 132;
/// OfferPx(133).
pub const OFFER_PX: u32 = 133;
/// BidSize(134).
pub const BID_SIZE: u32 = 134;
/// OfferSize(135).
pub const OFFER_SIZE: u32 = 135;
/// NoMiscFees(136).
pub const NO_MISC_FEES: u32 = 136;
/// MiscFeeAmt(137).
pub const MISC_FEE_AMT: u32 = 137;
/// MiscFeeCurr(138).
pub const MISC_FEE_CURR: u32 = 138;
/// MiscFeeType(139).
pub const MISC_FEE_TYPE: u32 = 139;
/// PrevClosePx(140).
pub const PREV_CLOSE_PX: u32 = 140;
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
/// NoRelatedSym(146).
pub const NO_RELATED_SYM: u32 = 146;
/// Subject(147).
pub const SUBJECT: u32 = 147;
/// Headline(148).
pub const HEADLINE: u32 = 148;
/// URLLink(149).
pub const URL_LINK: u32 = 149;
/// ExecType(150).
pub const EXEC_TYPE: u32 = 150;
/// LeavesQty(151).
pub const LEAVES_QTY: u32 = 151;
/// CashOrderQty(152).
pub const CASH_ORDER_QTY: u32 = 152;
/// AllocAvgPx(153).
pub const ALLOC_AVG_PX: u32 = 153;
/// AllocNetMoney(154).
pub const ALLOC_NET_MONEY: u32 = 154;
/// SettlCurrFxRate(155).
pub const SETTL_CURR_FX_RATE: u32 = 155;
/// SettlCurrFxRateCalc(156).
pub const SETTL_CURR_FX_RATE_CALC: u32 = 156;
/// NumDaysInterest(157).
pub const NUM_DAYS_INTEREST: u32 = 157;
/// AccruedInterestRate(158).
pub const ACCRUED_INTEREST_RATE: u32 = 158;
/// AccruedInterestAmt(159).
pub const ACCRUED_INTEREST_AMT: u32 = 159;
/// SettlInstMode(160).
pub const SETTL_INST_MODE: u32 = 160;
/// AllocText(161).
pub const ALLOC_TEXT: u32 = 161;
/// SettlInstID(162).
pub const SETTL_INST_ID: u32 = 162;
/// SettlInstTransType(163).
pub const SETTL_INST_TRANS_TYPE: u32 = 163;
/// EmailThreadID(164).
pub const EMAIL_THREAD_ID: u32 = 164;
/// SettlInstSource(165).
pub const SETTL_INST_SOURCE: u32 = 165;
/// SecurityType(167).
pub const SECURITY_TYPE: u32 = 167;
/// EffectiveTime(168).
pub const EFFECTIVE_TIME: u32 = 168;
/// StandInstDbType(169).
pub const STAND_INST_DB_TYPE: u32 = 169;
/// StandInstDbName(170).
pub const STAND_INST_DB_NAME: u32 = 170;
/// StandInstDbID(171).
pub const STAND_INST_DB_ID: u32 = 171;
/// SettlDeliveryType(172).
pub const SETTL_DELIVERY_TYPE: u32 = 172;
/// BidSpotRate(188).
pub const BID_SPOT_RATE: u32 = 188;
/// BidForwardPoints(189).
pub const BID_FORWARD_POINTS: u32 = 189;
/// OfferSpotRate(190).
pub const OFFER_SPOT_RATE: u32 = 190;
/// OfferForwardPoints(191).
pub const OFFER_FORWARD_POINTS: u32 = 191;
/// OrderQty2(192).
pub const ORDER_QTY2: u32 = 192;
/// SettlDate2(193).
pub const SETTL_DATE2: u32 = 193;
/// LastSpotRate(194).
pub const LAST_SPOT_RATE: u32 = 194;
/// LastForwardPoints(195).
pub const LAST_FORWARD_POINTS: u32 = 195;
/// AllocLinkID(196).
pub const ALLOC_LINK_ID: u32 = 196;
/// AllocLinkType(197).
pub const ALLOC_LINK_TYPE: u32 = 197;
/// SecondaryOrderID(198).
pub const SECONDARY_ORDER_ID: u32 = 198;
/// NoIOIQualifiers(199).
pub const NO_IOI_QUALIFIERS: u32 = 199;
/// MaturityMonthYear(200).
pub const MATURITY_MONTH_YEAR: u32 = 200;
/// PutOrCall(201).
pub const PUT_OR_CALL: u32 = 201;
/// StrikePrice(202).
pub const STRIKE_PRICE: u32 = 202;
/// CoveredOrUncovered(203).
pub const COVERED_OR_UNCOVERED: u32 = 203;
/// OptAttribute(206).
pub const OPT_ATTRIBUTE: u32 = 206;
/// SecurityExchange(207).
pub const SECURITY_EXCHANGE: u32 = 207;
/// NotifyBrokerOfCredit(208).
pub const NOTIFY_BROKER_OF_CREDIT: u32 = 208;
/// AllocHandlInst(209).
pub const ALLOC_HANDL_INST: u32 = 209;
/// MaxShow(210).
pub const MAX_SHOW: u32 = 210;
/// PegOffsetValue(211).
pub const PEG_OFFSET_VALUE: u32 = 211;
/// XmlDataLen(212).
pub const XML_DATA_LEN: u32 = 212;
/// XmlData(213).
pub const XML_DATA: u32 = 213;
/// SettlInstRefID(214).
pub const SETTL_INST_REF_ID: u32 = 214;
/// NoRoutingIDs(215).
pub const NO_ROUTING_IDS: u32 = 215;
/// RoutingType(216).
pub const ROUTING_TYPE: u32 = 216;
/// RoutingID(217).
pub const ROUTING_ID: u32 = 217;
/// Spread(218).
pub const SPREAD: u32 = 218;
/// BenchmarkCurveCurrency(220).
pub const BENCHMARK_CURVE_CURRENCY: u32 = 220;
/// BenchmarkCurveName(221).
pub const BENCHMARK_CURVE_NAME: u32 = 221;
/// BenchmarkCurvePoint(222).
pub const BENCHMARK_CURVE_POINT: u32 = 222;
/// CouponRate(223).
pub const COUPON_RATE: u32 = 223;
/// CouponPaymentDate(224).
pub const COUPON_PAYMENT_DATE: u32 = 224;
/// IssueDate(225).
pub const ISSUE_DATE: u32 = 225;
/// RepurchaseTerm(226).
pub const REPURCHASE_TERM: u32 = 226;
/// RepurchaseRate(227).
pub const REPURCHASE_RATE: u32 = 227;
/// Factor(228).
pub const FACTOR: u32 = 228;
/// TradeOriginationDate(229).
pub const TRADE_ORIGINATION_DATE: u32 = 229;
/// ExDate(230).
pub const EX_DATE: u32 = 230;
/// ContractMultiplier(231).
pub const CONTRACT_MULTIPLIER: u32 = 231;
/// NoStipulations(232).
pub const NO_STIPULATIONS: u32 = 232;
/// StipulationType(233).
pub const STIPULATION_TYPE: u32 = 233;
/// StipulationValue(234).
pub const STIPULATION_VALUE: u32 = 234;
/// YieldType(235).
pub const YIELD_TYPE: u32 = 235;
/// Yield(236).
pub const YIELD: u32 = 236;
/// TotalTakedown(237).
pub const TOTAL_TAKEDOWN: u32 = 237;
/// Concession(238).
pub const CONCESSION: u32 = 238;
/// RepoCollateralSecurityType(239).
pub const REPO_COLLATERAL_SECURITY_TYPE: u32 = 239;
/// RedemptionDate(240).
pub const REDEMPTION_DATE: u32 = 240;
/// UnderlyingCouponPaymentDate(241).
pub const UNDERLYING_COUPON_PAYMENT_DATE: u32 = 241;
/// UnderlyingIssueDate(242).
pub const UNDERLYING_ISSUE_DATE: u32 = 242;
/// UnderlyingRepoCollateralSecurityType(243).
pub const UNDERLYING_REPO_COLLATERAL_SECURITY_TYPE: u32 = 243;
/// UnderlyingRepurchaseTerm(244).
pub const UNDERLYING_REPURCHASE_TERM: u32 = 244;
/// UnderlyingRepurchaseRate(245).
pub const UNDERLYING_REPURCHASE_RATE: u32 = 245;
/// UnderlyingFactor(246).
pub const UNDERLYING_FACTOR: u32 = 246;
/// UnderlyingRedemptionDate(247).
pub const UNDERLYING_REDEMPTION_DATE: u32 = 247;
/// LegCouponPaymentDate(248).
pub const LEG_COUPON_PAYMENT_DATE: u32 = 248;
/// LegIssueDate(249).
pub const LEG_ISSUE_DATE: u32 = 249;
/// LegRepoCollateralSecurityType(250).
pub const LEG_REPO_COLLATERAL_SECURITY_TYPE: u32 = 250;
/// LegRepurchaseTerm(251).
pub const LEG_REPURCHASE_TERM: u32 = 251;
/// LegRepurchaseRate(252).
pub const LEG_REPURCHASE_RATE: u32 = 252;
/// LegFactor(253).
pub const LEG_FACTOR: u32 = 253;
/// LegRedemptionDate(254).
pub const LEG_REDEMPTION_DATE: u32 = 254;
/// CreditRating(255).
pub const CREDIT_RATING: u32 = 255;
/// UnderlyingCreditRating(256).
pub const UNDERLYING_CREDIT_RATING: u32 = 256;
/// LegCreditRating(257).
pub const LEG_CREDIT_RATING: u32 = 257;
/// TradedFlatSwitch(258).
pub const TRADED_FLAT_SWITCH: u32 = 258;
/// BasisFeatureDate(259).
pub const BASIS_FEATURE_DATE: u32 = 259;
/// BasisFeaturePrice(260).
pub const BASIS_FEATURE_PRICE: u32 = 260;
/// MDReqID(262).
pub const MD_REQ_ID: u32 = 262;
/// SubscriptionRequestType(263).
pub const SUBSCRIPTION_REQUEST_TYPE: u32 = 263;
/// MarketDepth(264).
pub const MARKET_DEPTH: u32 = 264;
/// MDUpdateType(265).
pub const MD_UPDATE_TYPE: u32 = 265;
/// AggregatedBook(266).
pub const AGGREGATED_BOOK: u32 = 266;
/// NoMDEntryTypes(267).
pub const NO_MD_ENTRY_TYPES: u32 = 267;
/// NoMDEntries(268).
pub const NO_MD_ENTRIES: u32 = 268;
/// MDEntryType(269).
pub const MD_ENTRY_TYPE: u32 = 269;
/// MDEntryPx(270).
pub const MD_ENTRY_PX: u32 = 270;
/// MDEntrySize(271).
pub const MD_ENTRY_SIZE: u32 = 271;
/// MDEntryDate(272).
pub const MD_ENTRY_DATE: u32 = 272;
/// MDEntryTime(273).
pub const MD_ENTRY_TIME: u32 = 273;
/// TickDirection(274).
pub const TICK_DIRECTION: u32 = 274;
/// MDMkt(275).
pub const MD_MKT: u32 = 275;
/// QuoteCondition(276).
pub const QUOTE_CONDITION: u32 = 276;
/// TradeCondition(277).
pub const TRADE_CONDITION: u32 = 277;
/// MDEntryID(278).
pub const MD_ENTRY_ID: u32 = 278;
/// MDUpdateAction(279).
pub const MD_UPDATE_ACTION: u32 = 279;
/// MDEntryRefID(280).
pub const MD_ENTRY_REF_ID: u32 = 280;
/// MDReqRejReason(281).
pub const MD_REQ_REJ_REASON: u32 = 281;
/// MDEntryOriginator(282).
pub const MD_ENTRY_ORIGINATOR: u32 = 282;
/// LocationID(283).
pub const LOCATION_ID: u32 = 283;
/// DeskID(284).
pub const DESK_ID: u32 = 284;
/// DeleteReason(285).
pub const DELETE_REASON: u32 = 285;
/// OpenCloseSettlFlag(286).
pub const OPEN_CLOSE_SETTL_FLAG: u32 = 286;
/// SellerDays(287).
pub const SELLER_DAYS: u32 = 287;
/// MDEntryBuyer(288).
pub const MD_ENTRY_BUYER: u32 = 288;
/// MDEntrySeller(289).
pub const MD_ENTRY_SELLER: u32 = 289;
/// MDEntryPositionNo(290).
pub const MD_ENTRY_POSITION_NO: u32 = 290;
/// FinancialStatus(291).
pub const FINANCIAL_STATUS: u32 = 291;
/// CorporateAction(292).
pub const CORPORATE_ACTION: u32 = 292;
/// DefBidSize(293).
pub const DEF_BID_SIZE: u32 = 293;
/// DefOfferSize(294).
pub const DEF_OFFER_SIZE: u32 = 294;
/// NoQuoteEntries(295).
pub const NO_QUOTE_ENTRIES: u32 = 295;
/// NoQuoteSets(296).
pub const NO_QUOTE_SETS: u32 = 296;
/// QuoteStatus(297).
pub const QUOTE_STATUS: u32 = 297;
/// QuoteCancelType(298).
pub const QUOTE_CANCEL_TYPE: u32 = 298;
/// QuoteEntryID(299).
pub const QUOTE_ENTRY_ID: u32 = 299;
/// QuoteRejectReason(300).
pub const QUOTE_REJECT_REASON: u32 = 300;
/// QuoteResponseLevel(301).
pub const QUOTE_RESPONSE_LEVEL: u32 = 301;
/// QuoteSetID(302).
pub const QUOTE_SET_ID: u32 = 302;
/// QuoteRequestType(303).
pub const QUOTE_REQUEST_TYPE: u32 = 303;
/// TotNoQuoteEntries(304).
pub const TOT_NO_QUOTE_ENTRIES: u32 = 304;
/// UnderlyingSecurityIDSource(305).
pub const UNDERLYING_SECURITY_ID_SOURCE: u32 = 305;
/// UnderlyingIssuer(306).
pub const UNDERLYING_ISSUER: u32 = 306;
/// UnderlyingSecurityDesc(307).
pub const UNDERLYING_SECURITY_DESC: u32 = 307;
/// UnderlyingSecurityExchange(308).
pub const UNDERLYING_SECURITY_EXCHANGE: u32 = 308;
/// UnderlyingSecurityID(309).
pub const UNDERLYING_SECURITY_ID: u32 = 309;
/// UnderlyingSecurityType(310).
pub const UNDERLYING_SECURITY_TYPE: u32 = 310;
/// UnderlyingSymbol(311).
pub const UNDERLYING_SYMBOL: u32 = 311;
/// UnderlyingSymbolSfx(312).
pub const UNDERLYING_SYMBOL_SFX: u32 = 312;
/// UnderlyingMaturityMonthYear(313).
pub const UNDERLYING_MATURITY_MONTH_YEAR: u32 = 313;
/// UnderlyingPutOrCall(315).
pub const UNDERLYING_PUT_OR_CALL: u32 = 315;
/// UnderlyingStrikePrice(316).
pub const UNDERLYING_STRIKE_PRICE: u32 = 316;
/// UnderlyingOptAttribute(317).
pub const UNDERLYING_OPT_ATTRIBUTE: u32 = 317;
/// UnderlyingCurrency(318).
pub const UNDERLYING_CURRENCY: u32 = 318;
/// SecurityReqID(320).
pub const SECURITY_REQ_ID: u32 = 320;
/// SecurityRequestType(321).
pub const SECURITY_REQUEST_TYPE: u32 = 321;
/// SecurityResponseID(322).
pub const SECURITY_RESPONSE_ID: u32 = 322;
/// SecurityResponseType(323).
pub const SECURITY_RESPONSE_TYPE: u32 = 323;
/// SecurityStatusReqID(324).
pub const SECURITY_STATUS_REQ_ID: u32 = 324;
/// UnsolicitedIndicator(325).
pub const UNSOLICITED_INDICATOR: u32 = 325;
/// SecurityTradingStatus(326).
pub const SECURITY_TRADING_STATUS: u32 = 326;
/// HaltReason(327).
pub const HALT_REASON: u32 = 327;
/// InViewOfCommon(328).
pub const IN_VIEW_OF_COMMON: u32 = 328;
/// DueToRelated(329).
pub const DUE_TO_RELATED: u32 = 329;
/// BuyVolume(330).
pub const BUY_VOLUME: u32 = 330;
/// SellVolume(331).
pub const SELL_VOLUME: u32 = 331;
/// HighPx(332).
pub const HIGH_PX: u32 = 332;
/// LowPx(333).
pub const LOW_PX: u32 = 333;
/// Adjustment(334).
pub const ADJUSTMENT: u32 = 334;
/// TradSesReqID(335).
pub const TRAD_SES_REQ_ID: u32 = 335;
/// TradingSessionID(336).
pub const TRADING_SESSION_ID: u32 = 336;
/// ContraTrader(337).
pub const CONTRA_TRADER: u32 = 337;
/// TradSesMethod(338).
pub const TRAD_SES_METHOD: u32 = 338;
/// TradSesMode(339).
pub const TRAD_SES_MODE: u32 = 339;
/// TradSesStatus(340).
pub const TRAD_SES_STATUS: u32 = 340;
/// TradSesStartTime(341).
pub const TRAD_SES_START_TIME: u32 = 341;
/// TradSesOpenTime(342).
pub const TRAD_SES_OPEN_TIME: u32 = 342;
/// TradSesPreCloseTime(343).
pub const TRAD_SES_PRE_CLOSE_TIME: u32 = 343;
/// TradSesCloseTime(344).
pub const TRAD_SES_CLOSE_TIME: u32 = 344;
/// TradSesEndTime(345).
pub const TRAD_SES_END_TIME: u32 = 345;
/// NumberOfOrders(346).
pub const NUMBER_OF_ORDERS: u32 = 346;
/// MessageEncoding(347).
pub const MESSAGE_ENCODING: u32 = 347;
/// EncodedIssuerLen(348).
pub const ENCODED_ISSUER_LEN: u32 = 348;
/// EncodedIssuer(349).
pub const ENCODED_ISSUER: u32 = 349;
/// EncodedSecurityDescLen(350).
pub const ENCODED_SECURITY_DESC_LEN: u32 = 350;
/// EncodedSecurityDesc(351).
pub const ENCODED_SECURITY_DESC: u32 = 351;
/// EncodedListExecInstLen(352).
pub const ENCODED_LIST_EXEC_INST_LEN: u32 = 352;
/// EncodedListExecInst(353).
pub const ENCODED_LIST_EXEC_INST: u32 = 353;
/// EncodedTextLen(354).
pub const ENCODED_TEXT_LEN: u32 = 354;
/// EncodedText(355).
pub const ENCODED_TEXT: u32 = 355;
/// EncodedSubjectLen(356).
pub const ENCODED_SUBJECT_LEN: u32 = 356;
/// EncodedSubject(357).
pub const ENCODED_SUBJECT: u32 = 357;
/// EncodedHeadlineLen(358).
pub const ENCODED_HEADLINE_LEN: u32 = 358;
/// EncodedHeadline(359).
pub const ENCODED_HEADLINE: u32 = 359;
/// EncodedAllocTextLen(360).
pub const ENCODED_ALLOC_TEXT_LEN: u32 = 360;
/// EncodedAllocText(361).
pub const ENCODED_ALLOC_TEXT: u32 = 361;
/// EncodedUnderlyingIssuerLen(362).
pub const ENCODED_UNDERLYING_ISSUER_LEN: u32 = 362;
/// EncodedUnderlyingIssuer(363).
pub const ENCODED_UNDERLYING_ISSUER: u32 = 363;
/// EncodedUnderlyingSecurityDescLen(364).
pub const ENCODED_UNDERLYING_SECURITY_DESC_LEN: u32 = 364;
/// EncodedUnderlyingSecurityDesc(365).
pub const ENCODED_UNDERLYING_SECURITY_DESC: u32 = 365;
/// AllocPrice(366).
pub const ALLOC_PRICE: u32 = 366;
/// QuoteSetValidUntilTime(367).
pub const QUOTE_SET_VALID_UNTIL_TIME: u32 = 367;
/// QuoteEntryRejectReason(368).
pub const QUOTE_ENTRY_REJECT_REASON: u32 = 368;
/// LastMsgSeqNumProcessed(369).
pub const LAST_MSG_SEQ_NUM_PROCESSED: u32 = 369;
/// RefTagID(371).
pub const REF_TAG_ID: u32 = 371;
/// RefMsgType(372).
pub const REF_MSG_TYPE: u32 = 372;
/// SessionRejectReason(373).
pub const SESSION_REJECT_REASON: u32 = 373;
/// BidRequestTransType(374).
pub const BID_REQUEST_TRANS_TYPE: u32 = 374;
/// ContraBroker(375).
pub const CONTRA_BROKER: u32 = 375;
/// ComplianceID(376).
pub const COMPLIANCE_ID: u32 = 376;
/// SolicitedFlag(377).
pub const SOLICITED_FLAG: u32 = 377;
/// ExecRestatementReason(378).
pub const EXEC_RESTATEMENT_REASON: u32 = 378;
/// BusinessRejectRefID(379).
pub const BUSINESS_REJECT_REF_ID: u32 = 379;
/// BusinessRejectReason(380).
pub const BUSINESS_REJECT_REASON: u32 = 380;
/// GrossTradeAmt(381).
pub const GROSS_TRADE_AMT: u32 = 381;
/// NoContraBrokers(382).
pub const NO_CONTRA_BROKERS: u32 = 382;
/// MaxMessageSize(383).
pub const MAX_MESSAGE_SIZE: u32 = 383;
/// NoMsgTypes(384).
pub const NO_MSG_TYPES: u32 = 384;
/// MsgDirection(385).
pub const MSG_DIRECTION: u32 = 385;
/// NoTradingSessions(386).
pub const NO_TRADING_SESSIONS: u32 = 386;
/// TotalVolumeTraded(387).
pub const TOTAL_VOLUME_TRADED: u32 = 387;
/// DiscretionInst(388).
pub const DISCRETION_INST: u32 = 388;
/// DiscretionOffsetValue(389).
pub const DISCRETION_OFFSET_VALUE: u32 = 389;
/// BidID(390).
pub const BID_ID: u32 = 390;
/// ClientBidID(391).
pub const CLIENT_BID_ID: u32 = 391;
/// ListName(392).
pub const LIST_NAME: u32 = 392;
/// TotNoRelatedSym(393).
pub const TOT_NO_RELATED_SYM: u32 = 393;
/// BidType(394).
pub const BID_TYPE: u32 = 394;
/// NumTickets(395).
pub const NUM_TICKETS: u32 = 395;
/// SideValue1(396).
pub const SIDE_VALUE1: u32 = 396;
/// SideValue2(397).
pub const SIDE_VALUE2: u32 = 397;
/// NoBidDescriptors(398).
pub const NO_BID_DESCRIPTORS: u32 = 398;
/// BidDescriptorType(399).
pub const BID_DESCRIPTOR_TYPE: u32 = 399;
/// BidDescriptor(400).
pub const BID_DESCRIPTOR: u32 = 400;
/// SideValueInd(401).
pub const SIDE_VALUE_IND: u32 = 401;
/// LiquidityPctLow(402).
pub const LIQUIDITY_PCT_LOW: u32 = 402;
/// LiquidityPctHigh(403).
pub const LIQUIDITY_PCT_HIGH: u32 = 403;
/// LiquidityValue(404).
pub const LIQUIDITY_VALUE: u32 = 404;
/// EFPTrackingError(405).
pub const EFP_TRACKING_ERROR: u32 = 405;
/// FairValue(406).
pub const FAIR_VALUE: u32 = 406;
/// OutsideIndexPct(407).
pub const OUTSIDE_INDEX_PCT: u32 = 407;
/// ValueOfFutures(408).
pub const VALUE_OF_FUTURES: u32 = 408;
/// LiquidityIndType(409).
pub const LIQUIDITY_IND_TYPE: u32 = 409;
/// WtAverageLiquidity(410).
pub const WT_AVERAGE_LIQUIDITY: u32 = 410;
/// ExchangeForPhysical(411).
pub const EXCHANGE_FOR_PHYSICAL: u32 = 411;
/// OutMainCntryUIndex(412).
pub const OUT_MAIN_CNTRY_U_INDEX: u32 = 412;
/// CrossPercent(413).
pub const CROSS_PERCENT: u32 = 413;
/// ProgRptReqs(414).
pub const PROG_RPT_REQS: u32 = 414;
/// ProgPeriodInterval(415).
pub const PROG_PERIOD_INTERVAL: u32 = 415;
/// IncTaxInd(416).
pub const INC_TAX_IND: u32 = 416;
/// NumBidders(417).
pub const NUM_BIDDERS: u32 = 417;
/// BidTradeType(418).
pub const BID_TRADE_TYPE: u32 = 418;
/// BasisPxType(419).
pub const BASIS_PX_TYPE: u32 = 419;
/// NoBidComponents(420).
pub const NO_BID_COMPONENTS: u32 = 420;
/// Country(421).
pub const COUNTRY: u32 = 421;
/// TotNoStrikes(422).
pub const TOT_NO_STRIKES: u32 = 422;
/// PriceType(423).
pub const PRICE_TYPE: u32 = 423;
/// DayOrderQty(424).
pub const DAY_ORDER_QTY: u32 = 424;
/// DayCumQty(425).
pub const DAY_CUM_QTY: u32 = 425;
/// DayAvgPx(426).
pub const DAY_AVG_PX: u32 = 426;
/// GTBookingInst(427).
pub const GT_BOOKING_INST: u32 = 427;
/// NoStrikes(428).
pub const NO_STRIKES: u32 = 428;
/// ListStatusType(429).
pub const LIST_STATUS_TYPE: u32 = 429;
/// NetGrossInd(430).
pub const NET_GROSS_IND: u32 = 430;
/// ListOrderStatus(431).
pub const LIST_ORDER_STATUS: u32 = 431;
/// ExpireDate(432).
pub const EXPIRE_DATE: u32 = 432;
/// ListExecInstType(433).
pub const LIST_EXEC_INST_TYPE: u32 = 433;
/// CxlRejResponseTo(434).
pub const CXL_REJ_RESPONSE_TO: u32 = 434;
/// UnderlyingCouponRate(435).
pub const UNDERLYING_COUPON_RATE: u32 = 435;
/// UnderlyingContractMultiplier(436).
pub const UNDERLYING_CONTRACT_MULTIPLIER: u32 = 436;
/// ContraTradeQty(437).
pub const CONTRA_TRADE_QTY: u32 = 437;
/// ContraTradeTime(438).
pub const CONTRA_TRADE_TIME: u32 = 438;
/// LiquidityNumSecurities(441).
pub const LIQUIDITY_NUM_SECURITIES: u32 = 441;
/// MultiLegReportingType(442).
pub const MULTI_LEG_REPORTING_TYPE: u32 = 442;
/// StrikeTime(443).
pub const STRIKE_TIME: u32 = 443;
/// ListStatusText(444).
pub const LIST_STATUS_TEXT: u32 = 444;
/// EncodedListStatusTextLen(445).
pub const ENCODED_LIST_STATUS_TEXT_LEN: u32 = 445;
/// EncodedListStatusText(446).
pub const ENCODED_LIST_STATUS_TEXT: u32 = 446;
/// PartyIDSource(447).
pub const PARTY_ID_SOURCE: u32 = 447;
/// PartyID(448).
pub const PARTY_ID: u32 = 448;
/// NetChgPrevDay(451).
pub const NET_CHG_PREV_DAY: u32 = 451;
/// PartyRole(452).
pub const PARTY_ROLE: u32 = 452;
/// NoPartyIDs(453).
pub const NO_PARTY_IDS: u32 = 453;
/// NoSecurityAltID(454).
pub const NO_SECURITY_ALT_ID: u32 = 454;
/// SecurityAltID(455).
pub const SECURITY_ALT_ID: u32 = 455;
/// SecurityAltIDSource(456).
pub const SECURITY_ALT_ID_SOURCE: u32 = 456;
/// NoUnderlyingSecurityAltID(457).
pub const NO_UNDERLYING_SECURITY_ALT_ID: u32 = 457;
/// UnderlyingSecurityAltID(458).
pub const UNDERLYING_SECURITY_ALT_ID: u32 = 458;
/// UnderlyingSecurityAltIDSource(459).
pub const UNDERLYING_SECURITY_ALT_ID_SOURCE: u32 = 459;
/// Product(460).
pub const PRODUCT: u32 = 460;
/// CFICode(461).
pub const CFI_CODE: u32 = 461;
/// UnderlyingProduct(462).
pub const UNDERLYING_PRODUCT: u32 = 462;
/// UnderlyingCFICode(463).
pub const UNDERLYING_CFI_CODE: u32 = 463;
/// TestMessageIndicator(464).
pub const TEST_MESSAGE_INDICATOR: u32 = 464;
/// BookingRefID(466).
pub const BOOKING_REF_ID: u32 = 466;
/// IndividualAllocID(467).
pub const INDIVIDUAL_ALLOC_ID: u32 = 467;
/// RoundingDirection(468).
pub const ROUNDING_DIRECTION: u32 = 468;
/// RoundingModulus(469).
pub const ROUNDING_MODULUS: u32 = 469;
/// CountryOfIssue(470).
pub const COUNTRY_OF_ISSUE: u32 = 470;
/// StateOrProvinceOfIssue(471).
pub const STATE_OR_PROVINCE_OF_ISSUE: u32 = 471;
/// LocaleOfIssue(472).
pub const LOCALE_OF_ISSUE: u32 = 472;
/// NoRegistDtls(473).
pub const NO_REGIST_DTLS: u32 = 473;
/// MailingDtls(474).
pub const MAILING_DTLS: u32 = 474;
/// InvestorCountryOfResidence(475).
pub const INVESTOR_COUNTRY_OF_RESIDENCE: u32 = 475;
/// PaymentRef(476).
pub const PAYMENT_REF: u32 = 476;
/// DistribPaymentMethod(477).
pub const DISTRIB_PAYMENT_METHOD: u32 = 477;
/// CashDistribCurr(478).
pub const CASH_DISTRIB_CURR: u32 = 478;
/// CommCurrency(479).
pub const COMM_CURRENCY: u32 = 479;
/// CancellationRights(480).
pub const CANCELLATION_RIGHTS: u32 = 480;
/// MoneyLaunderingStatus(481).
pub const MONEY_LAUNDERING_STATUS: u32 = 481;
/// MailingInst(482).
pub const MAILING_INST: u32 = 482;
/// TransBkdTime(483).
pub const TRANS_BKD_TIME: u32 = 483;
/// ExecPriceType(484).
pub const EXEC_PRICE_TYPE: u32 = 484;
/// ExecPriceAdjustment(485).
pub const EXEC_PRICE_ADJUSTMENT: u32 = 485;
/// DateOfBirth(486).
pub const DATE_OF_BIRTH: u32 = 486;
/// TradeReportTransType(487).
pub const TRADE_REPORT_TRANS_TYPE: u32 = 487;
/// CardHolderName(488).
pub const CARD_HOLDER_NAME: u32 = 488;
/// CardNumber(489).
pub const CARD_NUMBER: u32 = 489;
/// CardExpDate(490).
pub const CARD_EXP_DATE: u32 = 490;
/// CardIssNum(491).
pub const CARD_ISS_NUM: u32 = 491;
/// PaymentMethod(492).
pub const PAYMENT_METHOD: u32 = 492;
/// RegistAcctType(493).
pub const REGIST_ACCT_TYPE: u32 = 493;
/// Designation(494).
pub const DESIGNATION: u32 = 494;
/// TaxAdvantageType(495).
pub const TAX_ADVANTAGE_TYPE: u32 = 495;
/// RegistRejReasonText(496).
pub const REGIST_REJ_REASON_TEXT: u32 = 496;
/// FundRenewWaiv(497).
pub const FUND_RENEW_WAIV: u32 = 497;
/// CashDistribAgentName(498).
pub const CASH_DISTRIB_AGENT_NAME: u32 = 498;
/// CashDistribAgentCode(499).
pub const CASH_DISTRIB_AGENT_CODE: u32 = 499;
/// CashDistribAgentAcctNumber(500).
pub const CASH_DISTRIB_AGENT_ACCT_NUMBER: u32 = 500;
/// CashDistribPayRef(501).
pub const CASH_DISTRIB_PAY_REF: u32 = 501;
/// CashDistribAgentAcctName(502).
pub const CASH_DISTRIB_AGENT_ACCT_NAME: u32 = 502;
/// CardStartDate(503).
pub const CARD_START_DATE: u32 = 503;
/// PaymentDate(504).
pub const PAYMENT_DATE: u32 = 504;
/// PaymentRemitterID(505).
pub const PAYMENT_REMITTER_ID: u32 = 505;
/// RegistStatus(506).
pub const REGIST_STATUS: u32 = 506;
/// RegistRejReasonCode(507).
pub const REGIST_REJ_REASON_CODE: u32 = 507;
/// RegistRefID(508).
pub const REGIST_REF_ID: u32 = 508;
/// RegistDtls(509).
pub const REGIST_DTLS: u32 = 509;
/// NoDistribInsts(510).
pub const NO_DISTRIB_INSTS: u32 = 510;
/// RegistEmail(511).
pub const REGIST_EMAIL: u32 = 511;
/// DistribPercentage(512).
pub const DISTRIB_PERCENTAGE: u32 = 512;
/// RegistID(513).
pub const REGIST_ID: u32 = 513;
/// RegistTransType(514).
pub const REGIST_TRANS_TYPE: u32 = 514;
/// ExecValuationPoint(515).
pub const EXEC_VALUATION_POINT: u32 = 515;
/// OrderPercent(516).
pub const ORDER_PERCENT: u32 = 516;
/// OwnershipType(517).
pub const OWNERSHIP_TYPE: u32 = 517;
/// NoContAmts(518).
pub const NO_CONT_AMTS: u32 = 518;
/// ContAmtType(519).
pub const CONT_AMT_TYPE: u32 = 519;
/// ContAmtValue(520).
pub const CONT_AMT_VALUE: u32 = 520;
/// ContAmtCurr(521).
pub const CONT_AMT_CURR: u32 = 521;
/// OwnerType(522).
pub const OWNER_TYPE: u32 = 522;
/// PartySubID(523).
pub const PARTY_SUB_ID: u32 = 523;
/// NestedPartyID(524).
pub const NESTED_PARTY_ID: u32 = 524;
/// NestedPartyIDSource(525).
pub const NESTED_PARTY_ID_SOURCE: u32 = 525;
/// SecondaryClOrdID(526).
pub const SECONDARY_CL_ORD_ID: u32 = 526;
/// SecondaryExecID(527).
pub const SECONDARY_EXEC_ID: u32 = 527;
/// OrderCapacity(528).
pub const ORDER_CAPACITY: u32 = 528;
/// OrderRestrictions(529).
pub const ORDER_RESTRICTIONS: u32 = 529;
/// MassCancelRequestType(530).
pub const MASS_CANCEL_REQUEST_TYPE: u32 = 530;
/// MassCancelResponse(531).
pub const MASS_CANCEL_RESPONSE: u32 = 531;
/// MassCancelRejectReason(532).
pub const MASS_CANCEL_REJECT_REASON: u32 = 532;
/// TotalAffectedOrders(533).
pub const TOTAL_AFFECTED_ORDERS: u32 = 533;
/// NoAffectedOrders(534).
pub const NO_AFFECTED_ORDERS: u32 = 534;
/// AffectedOrderID(535).
pub const AFFECTED_ORDER_ID: u32 = 535;
/// AffectedSecondaryOrderID(536).
pub const AFFECTED_SECONDARY_ORDER_ID: u32 = 536;
/// QuoteType(537).
pub const QUOTE_TYPE: u32 = 537;
/// NestedPartyRole(538).
pub const NESTED_PARTY_ROLE: u32 = 538;
/// NoNestedPartyIDs(539).
pub const NO_NESTED_PARTY_IDS: u32 = 539;
/// TotalAccruedInterestAmt(540).
pub const TOTAL_ACCRUED_INTEREST_AMT: u32 = 540;
/// MaturityDate(541).
pub const MATURITY_DATE: u32 = 541;
/// UnderlyingMaturityDate(542).
pub const UNDERLYING_MATURITY_DATE: u32 = 542;
/// InstrRegistry(543).
pub const INSTR_REGISTRY: u32 = 543;
/// CashMargin(544).
pub const CASH_MARGIN: u32 = 544;
/// NestedPartySubID(545).
pub const NESTED_PARTY_SUB_ID: u32 = 545;
/// Scope(546).
pub const SCOPE: u32 = 546;
/// MDImplicitDelete(547).
pub const MD_IMPLICIT_DELETE: u32 = 547;
/// CrossID(548).
pub const CROSS_ID: u32 = 548;
/// CrossType(549).
pub const CROSS_TYPE: u32 = 549;
/// CrossPrioritization(550).
pub const CROSS_PRIORITIZATION: u32 = 550;
/// OrigCrossID(551).
pub const ORIG_CROSS_ID: u32 = 551;
/// NoSides(552).
pub const NO_SIDES: u32 = 552;
/// Username(553).
pub const USERNAME: u32 = 553;
/// Password(554).
pub const PASSWORD: u32 = 554;
/// NoLegs(555).
pub const NO_LEGS: u32 = 555;
/// LegCurrency(556).
pub const LEG_CURRENCY: u32 = 556;
/// TotNoSecurityTypes(557).
pub const TOT_NO_SECURITY_TYPES: u32 = 557;
/// NoSecurityTypes(558).
pub const NO_SECURITY_TYPES: u32 = 558;
/// SecurityListRequestType(559).
pub const SECURITY_LIST_REQUEST_TYPE: u32 = 559;
/// SecurityRequestResult(560).
pub const SECURITY_REQUEST_RESULT: u32 = 560;
/// RoundLot(561).
pub const ROUND_LOT: u32 = 561;
/// MinTradeVol(562).
pub const MIN_TRADE_VOL: u32 = 562;
/// MultiLegRptTypeReq(563).
pub const MULTI_LEG_RPT_TYPE_REQ: u32 = 563;
/// LegPositionEffect(564).
pub const LEG_POSITION_EFFECT: u32 = 564;
/// LegCoveredOrUncovered(565).
pub const LEG_COVERED_OR_UNCOVERED: u32 = 565;
/// LegPrice(566).
pub const LEG_PRICE: u32 = 566;
/// TradSesStatusRejReason(567).
pub const TRAD_SES_STATUS_REJ_REASON: u32 = 567;
/// TradeRequestID(568).
pub const TRADE_REQUEST_ID: u32 = 568;
/// TradeRequestType(569).
pub const TRADE_REQUEST_TYPE: u32 = 569;
/// PreviouslyReported(570).
pub const PREVIOUSLY_REPORTED: u32 = 570;
/// TradeReportID(571).
pub const TRADE_REPORT_ID: u32 = 571;
/// TradeReportRefID(572).
pub const TRADE_REPORT_REF_ID: u32 = 572;
/// MatchStatus(573).
pub const MATCH_STATUS: u32 = 573;
/// MatchType(574).
pub const MATCH_TYPE: u32 = 574;
/// OddLot(575).
pub const ODD_LOT: u32 = 575;
/// NoClearingInstructions(576).
pub const NO_CLEARING_INSTRUCTIONS: u32 = 576;
/// ClearingInstruction(577).
pub const CLEARING_INSTRUCTION: u32 = 577;
/// TradeInputSource(578).
pub const TRADE_INPUT_SOURCE: u32 = 578;
/// TradeInputDevice(579).
pub const TRADE_INPUT_DEVICE: u32 = 579;
/// NoDates(580).
pub const NO_DATES: u32 = 580;
/// AccountType(581).
pub const ACCOUNT_TYPE: u32 = 581;
/// CustOrderCapacity(582).
pub const CUST_ORDER_CAPACITY: u32 = 582;
/// ClOrdLinkID(583).
pub const CL_ORD_LINK_ID: u32 = 583;
/// MassStatusReqID(584).
pub const MASS_STATUS_REQ_ID: u32 = 584;
/// MassStatusReqType(585).
pub const MASS_STATUS_REQ_TYPE: u32 = 585;
/// OrigOrdModTime(586).
pub const ORIG_ORD_MOD_TIME: u32 = 586;
/// LegSettlType(587).
pub const LEG_SETTL_TYPE: u32 = 587;
/// LegSettlDate(588).
pub const LEG_SETTL_DATE: u32 = 588;
/// DayBookingInst(589).
pub const DAY_BOOKING_INST: u32 = 589;
/// BookingUnit(590).
pub const BOOKING_UNIT: u32 = 590;
/// PreallocMethod(591).
pub const PREALLOC_METHOD: u32 = 591;
/// UnderlyingCountryOfIssue(592).
pub const UNDERLYING_COUNTRY_OF_ISSUE: u32 = 592;
/// UnderlyingStateOrProvinceOfIssue(593).
pub const UNDERLYING_STATE_OR_PROVINCE_OF_ISSUE: u32 = 593;
/// UnderlyingLocaleOfIssue(594).
pub const UNDERLYING_LOCALE_OF_ISSUE: u32 = 594;
/// UnderlyingInstrRegistry(595).
pub const UNDERLYING_INSTR_REGISTRY: u32 = 595;
/// LegCountryOfIssue(596).
pub const LEG_COUNTRY_OF_ISSUE: u32 = 596;
/// LegStateOrProvinceOfIssue(597).
pub const LEG_STATE_OR_PROVINCE_OF_ISSUE: u32 = 597;
/// LegLocaleOfIssue(598).
pub const LEG_LOCALE_OF_ISSUE: u32 = 598;
/// LegInstrRegistry(599).
pub const LEG_INSTR_REGISTRY: u32 = 599;
/// LegSymbol(600).
pub const LEG_SYMBOL: u32 = 600;
/// LegSymbolSfx(601).
pub const LEG_SYMBOL_SFX: u32 = 601;
/// LegSecurityID(602).
pub const LEG_SECURITY_ID: u32 = 602;
/// LegSecurityIDSource(603).
pub const LEG_SECURITY_ID_SOURCE: u32 = 603;
/// NoLegSecurityAltID(604).
pub const NO_LEG_SECURITY_ALT_ID: u32 = 604;
/// LegSecurityAltID(605).
pub const LEG_SECURITY_ALT_ID: u32 = 605;
/// LegSecurityAltIDSource(606).
pub const LEG_SECURITY_ALT_ID_SOURCE: u32 = 606;
/// LegProduct(607).
pub const LEG_PRODUCT: u32 = 607;
/// LegCFICode(608).
pub const LEG_CFI_CODE: u32 = 608;
/// LegSecurityType(609).
pub const LEG_SECURITY_TYPE: u32 = 609;
/// LegMaturityMonthYear(610).
pub const LEG_MATURITY_MONTH_YEAR: u32 = 610;
/// LegMaturityDate(611).
pub const LEG_MATURITY_DATE: u32 = 611;
/// LegStrikePrice(612).
pub const LEG_STRIKE_PRICE: u32 = 612;
/// LegOptAttribute(613).
pub const LEG_OPT_ATTRIBUTE: u32 = 613;
/// LegContractMultiplier(614).
pub const LEG_CONTRACT_MULTIPLIER: u32 = 614;
/// LegCouponRate(615).
pub const LEG_COUPON_RATE: u32 = 615;
/// LegSecurityExchange(616).
pub const LEG_SECURITY_EXCHANGE: u32 = 616;
/// LegIssuer(617).
pub const LEG_ISSUER: u32 = 617;
/// EncodedLegIssuerLen(618).
pub const ENCODED_LEG_ISSUER_LEN: u32 = 618;
/// EncodedLegIssuer(619).
pub const ENCODED_LEG_ISSUER: u32 = 619;
/// LegSecurityDesc(620).
pub const LEG_SECURITY_DESC: u32 = 620;
/// EncodedLegSecurityDescLen(621).
pub const ENCODED_LEG_SECURITY_DESC_LEN: u32 = 621;
/// EncodedLegSecurityDesc(622).
pub const ENCODED_LEG_SECURITY_DESC: u32 = 622;
/// LegRatioQty(623).
pub const LEG_RATIO_QTY: u32 = 623;
/// LegSide(624).
pub const LEG_SIDE: u32 = 624;
/// TradingSessionSubID(625).
pub const TRADING_SESSION_SUB_ID: u32 = 625;
/// AllocType(626).
pub const ALLOC_TYPE: u32 = 626;
/// NoHops(627).
pub const NO_HOPS: u32 = 627;
/// HopCompID(628).
pub const HOP_COMP_ID: u32 = 628;
/// HopSendingTime(629).
pub const HOP_SENDING_TIME: u32 = 629;
/// HopRefID(630).
pub const HOP_REF_ID: u32 = 630;
/// MidPx(631).
pub const MID_PX: u32 = 631;
/// BidYield(632).
pub const BID_YIELD: u32 = 632;
/// MidYield(633).
pub const MID_YIELD: u32 = 633;
/// OfferYield(634).
pub const OFFER_YIELD: u32 = 634;
/// ClearingFeeIndicator(635).
pub const CLEARING_FEE_INDICATOR: u32 = 635;
/// WorkingIndicator(636).
pub const WORKING_INDICATOR: u32 = 636;
/// LegLastPx(637).
pub const LEG_LAST_PX: u32 = 637;
/// PriorityIndicator(638).
pub const PRIORITY_INDICATOR: u32 = 638;
/// PriceImprovement(639).
pub const PRICE_IMPROVEMENT: u32 = 639;
/// Price2(640).
pub const PRICE2: u32 = 640;
/// LastForwardPoints2(641).
pub const LAST_FORWARD_POINTS2: u32 = 641;
/// BidForwardPoints2(642).
pub const BID_FORWARD_POINTS2: u32 = 642;
/// OfferForwardPoints2(643).
pub const OFFER_FORWARD_POINTS2: u32 = 643;
/// RFQReqID(644).
pub const RFQ_REQ_ID: u32 = 644;
/// MktBidPx(645).
pub const MKT_BID_PX: u32 = 645;
/// MktOfferPx(646).
pub const MKT_OFFER_PX: u32 = 646;
/// MinBidSize(647).
pub const MIN_BID_SIZE: u32 = 647;
/// MinOfferSize(648).
pub const MIN_OFFER_SIZE: u32 = 648;
/// QuoteStatusReqID(649).
pub const QUOTE_STATUS_REQ_ID: u32 = 649;
/// LegalConfirm(650).
pub const LEGAL_CONFIRM: u32 = 650;
/// UnderlyingLastPx(651).
pub const UNDERLYING_LAST_PX: u32 = 651;
/// UnderlyingLastQty(652).
pub const UNDERLYING_LAST_QTY: u32 = 652;
/// LegRefID(654).
pub const LEG_REF_ID: u32 = 654;
/// ContraLegRefID(655).
pub const CONTRA_LEG_REF_ID: u32 = 655;
/// SettlCurrBidFxRate(656).
pub const SETTL_CURR_BID_FX_RATE: u32 = 656;
/// SettlCurrOfferFxRate(657).
pub const SETTL_CURR_OFFER_FX_RATE: u32 = 657;
/// QuoteRequestRejectReason(658).
pub const QUOTE_REQUEST_REJECT_REASON: u32 = 658;
/// SideComplianceID(659).
pub const SIDE_COMPLIANCE_ID: u32 = 659;
/// AcctIDSource(660).
pub const ACCT_ID_SOURCE: u32 = 660;
/// AllocAcctIDSource(661).
pub const ALLOC_ACCT_ID_SOURCE: u32 = 661;
/// BenchmarkPrice(662).
pub const BENCHMARK_PRICE: u32 = 662;
/// BenchmarkPriceType(663).
pub const BENCHMARK_PRICE_TYPE: u32 = 663;
/// ConfirmID(664).
pub const CONFIRM_ID: u32 = 664;
/// ConfirmStatus(665).
pub const CONFIRM_STATUS: u32 = 665;
/// ConfirmTransType(666).
pub const CONFIRM_TRANS_TYPE: u32 = 666;
/// ContractSettlMonth(667).
pub const CONTRACT_SETTL_MONTH: u32 = 667;
/// DeliveryForm(668).
pub const DELIVERY_FORM: u32 = 668;
/// LastParPx(669).
pub const LAST_PAR_PX: u32 = 669;
/// NoLegAllocs(670).
pub const NO_LEG_ALLOCS: u32 = 670;
/// LegAllocAccount(671).
pub const LEG_ALLOC_ACCOUNT: u32 = 671;
/// LegIndividualAllocID(672).
pub const LEG_INDIVIDUAL_ALLOC_ID: u32 = 672;
/// LegAllocQty(673).
pub const LEG_ALLOC_QTY: u32 = 673;
/// LegAllocAcctIDSource(674).
pub const LEG_ALLOC_ACCT_ID_SOURCE: u32 = 674;
/// LegSettlCurrency(675).
pub const LEG_SETTL_CURRENCY: u32 = 675;
/// LegBenchmarkCurveCurrency(676).
pub const LEG_BENCHMARK_CURVE_CURRENCY: u32 = 676;
/// LegBenchmarkCurveName(677).
pub const LEG_BENCHMARK_CURVE_NAME: u32 = 677;
/// LegBenchmarkCurvePoint(678).
pub const LEG_BENCHMARK_CURVE_POINT: u32 = 678;
/// LegBenchmarkPrice(679).
pub const LEG_BENCHMARK_PRICE: u32 = 679;
/// LegBenchmarkPriceType(680).
pub const LEG_BENCHMARK_PRICE_TYPE: u32 = 680;
/// LegBidPx(681).
pub const LEG_BID_PX: u32 = 681;
/// LegIOIQty(682).
pub const LEG_IOI_QTY: u32 = 682;
/// NoLegStipulations(683).
pub const NO_LEG_STIPULATIONS: u32 = 683;
/// LegOfferPx(684).
pub const LEG_OFFER_PX: u32 = 684;
/// LegOrderQty(685).
pub const LEG_ORDER_QTY: u32 = 685;
/// LegPriceType(686).
pub const LEG_PRICE_TYPE: u32 = 686;
/// LegQty(687).
pub const LEG_QTY: u32 = 687;
/// LegStipulationType(688).
pub const LEG_STIPULATION_TYPE: u32 = 688;
/// LegStipulationValue(689).
pub const LEG_STIPULATION_VALUE: u32 = 689;
/// LegSwapType(690).
pub const LEG_SWAP_TYPE: u32 = 690;
/// Pool(691).
pub const POOL: u32 = 691;
/// QuotePriceType(692).
pub const QUOTE_PRICE_TYPE: u32 = 692;
/// QuoteRespID(693).
pub const QUOTE_RESP_ID: u32 = 693;
/// QuoteRespType(694).
pub const QUOTE_RESP_TYPE: u32 = 694;
/// QuoteQualifier(695).
pub const QUOTE_QUALIFIER: u32 = 695;
/// YieldRedemptionDate(696).
pub const YIELD_REDEMPTION_DATE: u32 = 696;
/// YieldRedemptionPrice(697).
pub const YIELD_REDEMPTION_PRICE: u32 = 697;
/// YieldRedemptionPriceType(698).
pub const YIELD_REDEMPTION_PRICE_TYPE: u32 = 698;
/// BenchmarkSecurityID(699).
pub const BENCHMARK_SECURITY_ID: u32 = 699;
/// ReversalIndicator(700).
pub const REVERSAL_INDICATOR: u32 = 700;
/// YieldCalcDate(701).
pub const YIELD_CALC_DATE: u32 = 701;
/// NoPositions(702).
pub const NO_POSITIONS: u32 = 702;
/// PosType(703).
pub const POS_TYPE: u32 = 703;
/// LongQty(704).
pub const LONG_QTY: u32 = 704;
/// ShortQty(705).
pub const SHORT_QTY: u32 = 705;
/// PosQtyStatus(706).
pub const POS_QTY_STATUS: u32 = 706;
/// PosAmtType(707).
pub const POS_AMT_TYPE: u32 = 707;
/// PosAmt(708).
pub const POS_AMT: u32 = 708;
/// PosTransType(709).
pub const POS_TRANS_TYPE: u32 = 709;
/// PosReqID(710).
pub const POS_REQ_ID: u32 = 710;
/// NoUnderlyings(711).
pub const NO_UNDERLYINGS: u32 = 711;
/// PosMaintAction(712).
pub const POS_MAINT_ACTION: u32 = 712;
/// OrigPosReqRefID(713).
pub const ORIG_POS_REQ_REF_ID: u32 = 713;
/// PosMaintRptRefID(714).
pub const POS_MAINT_RPT_REF_ID: u32 = 714;
/// ClearingBusinessDate(715).
pub const CLEARING_BUSINESS_DATE: u32 = 715;
/// SettlSessID(716).
pub const SETTL_SESS_ID: u32 = 716;
/// SettlSessSubID(717).
pub const SETTL_SESS_SUB_ID: u32 = 717;
/// AdjustmentType(718).
pub const ADJUSTMENT_TYPE: u32 = 718;
/// ContraryInstructionIndicator(719).
pub const CONTRARY_INSTRUCTION_INDICATOR: u32 = 719;
/// PriorSpreadIndicator(720).
pub const PRIOR_SPREAD_INDICATOR: u32 = 720;
/// PosMaintRptID(721).
pub const POS_MAINT_RPT_ID: u32 = 721;
/// PosMaintStatus(722).
pub const POS_MAINT_STATUS: u32 = 722;
/// PosMaintResult(723).
pub const POS_MAINT_RESULT: u32 = 723;
/// PosReqType(724).
pub const POS_REQ_TYPE: u32 = 724;
/// ResponseTransportType(725).
pub const RESPONSE_TRANSPORT_TYPE: u32 = 725;
/// ResponseDestination(726).
pub const RESPONSE_DESTINATION: u32 = 726;
/// TotalNumPosReports(727).
pub const TOTAL_NUM_POS_REPORTS: u32 = 727;
/// PosReqResult(728).
pub const POS_REQ_RESULT: u32 = 728;
/// PosReqStatus(729).
pub const POS_REQ_STATUS: u32 = 729;
/// SettlPrice(730).
pub const SETTL_PRICE: u32 = 730;
/// SettlPriceType(731).
pub const SETTL_PRICE_TYPE: u32 = 731;
/// UnderlyingSettlPrice(732).
pub const UNDERLYING_SETTL_PRICE: u32 = 732;
/// UnderlyingSettlPriceType(733).
pub const UNDERLYING_SETTL_PRICE_TYPE: u32 = 733;
/// PriorSettlPrice(734).
pub const PRIOR_SETTL_PRICE: u32 = 734;
/// NoQuoteQualifiers(735).
pub const NO_QUOTE_QUALIFIERS: u32 = 735;
/// AllocSettlCurrency(736).
pub const ALLOC_SETTL_CURRENCY: u32 = 736;
/// AllocSettlCurrAmt(737).
pub const ALLOC_SETTL_CURR_AMT: u32 = 737;
/// InterestAtMaturity(738).
pub const INTEREST_AT_MATURITY: u32 = 738;
/// LegDatedDate(739).
pub const LEG_DATED_DATE: u32 = 739;
/// LegPool(740).
pub const LEG_POOL: u32 = 740;
/// AllocInterestAtMaturity(741).
pub const ALLOC_INTEREST_AT_MATURITY: u32 = 741;
/// AllocAccruedInterestAmt(742).
pub const ALLOC_ACCRUED_INTEREST_AMT: u32 = 742;
/// DeliveryDate(743).
pub const DELIVERY_DATE: u32 = 743;
/// AssignmentMethod(744).
pub const ASSIGNMENT_METHOD: u32 = 744;
/// AssignmentUnit(745).
pub const ASSIGNMENT_UNIT: u32 = 745;
/// OpenInterest(746).
pub const OPEN_INTEREST: u32 = 746;
/// ExerciseMethod(747).
pub const EXERCISE_METHOD: u32 = 747;
/// TotNumTradeReports(748).
pub const TOT_NUM_TRADE_REPORTS: u32 = 748;
/// TradeRequestResult(749).
pub const TRADE_REQUEST_RESULT: u32 = 749;
/// TradeRequestStatus(750).
pub const TRADE_REQUEST_STATUS: u32 = 750;
/// TradeReportRejectReason(751).
pub const TRADE_REPORT_REJECT_REASON: u32 = 751;
/// SideMultiLegReportingType(752).
pub const SIDE_MULTI_LEG_REPORTING_TYPE: u32 = 752;
/// NoPosAmt(753).
pub const NO_POS_AMT: u32 = 753;
/// AutoAcceptIndicator(754).
pub const AUTO_ACCEPT_INDICATOR: u32 = 754;
/// AllocReportID(755).
pub const ALLOC_REPORT_ID: u32 = 755;
/// NoNested2PartyIDs(756).
pub const NO_NESTED2_PARTY_IDS: u32 = 756;
/// Nested2PartyID(757).
pub const NESTED2_PARTY_ID: u32 = 757;
/// Nested2PartyIDSource(758).
pub const NESTED2_PARTY_ID_SOURCE: u32 = 758;
/// Nested2PartyRole(759).
pub const NESTED2_PARTY_ROLE: u32 = 759;
/// Nested2PartySubID(760).
pub const NESTED2_PARTY_SUB_ID: u32 = 760;
/// BenchmarkSecurityIDSource(761).
pub const BENCHMARK_SECURITY_ID_SOURCE: u32 = 761;
/// SecuritySubType(762).
pub const SECURITY_SUB_TYPE: u32 = 762;
/// UnderlyingSecuritySubType(763).
pub const UNDERLYING_SECURITY_SUB_TYPE: u32 = 763;
/// LegSecuritySubType(764).
pub const LEG_SECURITY_SUB_TYPE: u32 = 764;
/// AllowableOneSidednessPct(765).
pub const ALLOWABLE_ONE_SIDEDNESS_PCT: u32 = 765;
/// AllowableOneSidednessValue(766).
pub const ALLOWABLE_ONE_SIDEDNESS_VALUE: u32 = 766;
/// AllowableOneSidednessCurr(767).
pub const ALLOWABLE_ONE_SIDEDNESS_CURR: u32 = 767;
/// NoTrdRegTimestamps(768).
pub const NO_TRD_REG_TIMESTAMPS: u32 = 768;
/// TrdRegTimestamp(769).
pub const TRD_REG_TIMESTAMP: u32 = 769;
/// TrdRegTimestampType(770).
pub const TRD_REG_TIMESTAMP_TYPE: u32 = 770;
/// TrdRegTimestampOrigin(771).
pub const TRD_REG_TIMESTAMP_ORIGIN: u32 = 771;
/// ConfirmRefID(772).
pub const CONFIRM_REF_ID: u32 = 772;
/// ConfirmType(773).
pub const CONFIRM_TYPE: u32 = 773;
/// ConfirmRejReason(774).
pub const CONFIRM_REJ_REASON: u32 = 774;
/// BookingType(775).
pub const BOOKING_TYPE: u32 = 775;
/// IndividualAllocRejCode(776).
pub const INDIVIDUAL_ALLOC_REJ_CODE: u32 = 776;
/// SettlInstMsgID(777).
pub const SETTL_INST_MSG_ID: u32 = 777;
/// NoSettlInst(778).
pub const NO_SETTL_INST: u32 = 778;
/// LastUpdateTime(779).
pub const LAST_UPDATE_TIME: u32 = 779;
/// AllocSettlInstType(780).
pub const ALLOC_SETTL_INST_TYPE: u32 = 780;
/// NoSettlPartyIDs(781).
pub const NO_SETTL_PARTY_IDS: u32 = 781;
/// SettlPartyID(782).
pub const SETTL_PARTY_ID: u32 = 782;
/// SettlPartyIDSource(783).
pub const SETTL_PARTY_ID_SOURCE: u32 = 783;
/// SettlPartyRole(784).
pub const SETTL_PARTY_ROLE: u32 = 784;
/// SettlPartySubID(785).
pub const SETTL_PARTY_SUB_ID: u32 = 785;
/// SettlPartySubIDType(786).
pub const SETTL_PARTY_SUB_ID_TYPE: u32 = 786;
/// DlvyInstType(787).
pub const DLVY_INST_TYPE: u32 = 787;
/// TerminationType(788).
pub const TERMINATION_TYPE: u32 = 788;
/// NextExpectedMsgSeqNum(789).
pub const NEXT_EXPECTED_MSG_SEQ_NUM: u32 = 789;
/// OrdStatusReqID(790).
pub const ORD_STATUS_REQ_ID: u32 = 790;
/// SettlInstReqID(791).
pub const SETTL_INST_REQ_ID: u32 = 791;
/// SettlInstReqRejCode(792).
pub const SETTL_INST_REQ_REJ_CODE: u32 = 792;
/// SecondaryAllocID(793).
pub const SECONDARY_ALLOC_ID: u32 = 793;
/// AllocReportType(794).
pub const ALLOC_REPORT_TYPE: u32 = 794;
/// AllocReportRefID(795).
pub const ALLOC_REPORT_REF_ID: u32 = 795;
/// AllocCancReplaceReason(796).
pub const ALLOC_CANC_REPLACE_REASON: u32 = 796;
/// CopyMsgIndicator(797).
pub const COPY_MSG_INDICATOR: u32 = 797;
/// AllocAccountType(798).
pub const ALLOC_ACCOUNT_TYPE: u32 = 798;
/// OrderAvgPx(799).
pub const ORDER_AVG_PX: u32 = 799;
/// OrderBookingQty(800).
pub const ORDER_BOOKING_QTY: u32 = 800;
/// NoSettlPartySubIDs(801).
pub const NO_SETTL_PARTY_SUB_IDS: u32 = 801;
/// NoPartySubIDs(802).
pub const NO_PARTY_SUB_IDS: u32 = 802;
/// PartySubIDType(803).
pub const PARTY_SUB_ID_TYPE: u32 = 803;
/// NoNestedPartySubIDs(804).
pub const NO_NESTED_PARTY_SUB_IDS: u32 = 804;
/// NestedPartySubIDType(805).
pub const NESTED_PARTY_SUB_ID_TYPE: u32 = 805;
/// NoNested2PartySubIDs(806).
pub const NO_NESTED2_PARTY_SUB_IDS: u32 = 806;
/// Nested2PartySubIDType(807).
pub const NESTED2_PARTY_SUB_ID_TYPE: u32 = 807;
/// AllocIntermedReqType(808).
pub const ALLOC_INTERMED_REQ_TYPE: u32 = 808;
/// NoUsernames(809).
pub const NO_USERNAMES: u32 = 809;
/// UnderlyingPx(810).
pub const UNDERLYING_PX: u32 = 810;
/// PriceDelta(811).
pub const PRICE_DELTA: u32 = 811;
/// ApplQueueMax(812).
pub const APPL_QUEUE_MAX: u32 = 812;
/// ApplQueueDepth(813).
pub const APPL_QUEUE_DEPTH: u32 = 813;
/// ApplQueueResolution(814).
pub const APPL_QUEUE_RESOLUTION: u32 = 814;
/// ApplQueueAction(815).
pub const APPL_QUEUE_ACTION: u32 = 815;
/// NoAltMDSource(816).
pub const NO_ALT_MD_SOURCE: u32 = 816;
/// AltMDSourceID(817).
pub const ALT_MD_SOURCE_ID: u32 = 817;
/// SecondaryTradeReportID(818).
pub const SECONDARY_TRADE_REPORT_ID: u32 = 818;
/// AvgPxIndicator(819).
pub const AVG_PX_INDICATOR: u32 = 819;
/// TradeLinkID(820).
pub const TRADE_LINK_ID: u32 = 820;
/// OrderInputDevice(821).
pub const ORDER_INPUT_DEVICE: u32 = 821;
/// UnderlyingTradingSessionID(822).
pub const UNDERLYING_TRADING_SESSION_ID: u32 = 822;
/// UnderlyingTradingSessionSubID(823).
pub const UNDERLYING_TRADING_SESSION_SUB_ID: u32 = 823;
/// TradeLegRefID(824).
pub const TRADE_LEG_REF_ID: u32 = 824;
/// ExchangeRule(825).
pub const EXCHANGE_RULE: u32 = 825;
/// TradeAllocIndicator(826).
pub const TRADE_ALLOC_INDICATOR: u32 = 826;
/// ExpirationCycle(827).
pub const EXPIRATION_CYCLE: u32 = 827;
/// TrdType(828).
pub const TRD_TYPE: u32 = 828;
/// TrdSubType(829).
pub const TRD_SUB_TYPE: u32 = 829;
/// TransferReason(830).
pub const TRANSFER_REASON: u32 = 830;
/// TotNumAssignmentReports(832).
pub const TOT_NUM_ASSIGNMENT_REPORTS: u32 = 832;
/// AsgnRptID(833).
pub const ASGN_RPT_ID: u32 = 833;
/// ThresholdAmount(834).
pub const THRESHOLD_AMOUNT: u32 = 834;
/// PegMoveType(835).
pub const PEG_MOVE_TYPE: u32 = 835;
/// PegOffsetType(836).
pub const PEG_OFFSET_TYPE: u32 = 836;
/// PegLimitType(837).
pub const PEG_LIMIT_TYPE: u32 = 837;
/// PegRoundDirection(838).
pub const PEG_ROUND_DIRECTION: u32 = 838;
/// PeggedPrice(839).
pub const PEGGED_PRICE: u32 = 839;
/// PegScope(840).
pub const PEG_SCOPE: u32 = 840;
/// DiscretionMoveType(841).
pub const DISCRETION_MOVE_TYPE: u32 = 841;
/// DiscretionOffsetType(842).
pub const DISCRETION_OFFSET_TYPE: u32 = 842;
/// DiscretionLimitType(843).
pub const DISCRETION_LIMIT_TYPE: u32 = 843;
/// DiscretionRoundDirection(844).
pub const DISCRETION_ROUND_DIRECTION: u32 = 844;
/// DiscretionPrice(845).
pub const DISCRETION_PRICE: u32 = 845;
/// DiscretionScope(846).
pub const DISCRETION_SCOPE: u32 = 846;
/// TargetStrategy(847).
pub const TARGET_STRATEGY: u32 = 847;
/// TargetStrategyParameters(848).
pub const TARGET_STRATEGY_PARAMETERS: u32 = 848;
/// ParticipationRate(849).
pub const PARTICIPATION_RATE: u32 = 849;
/// TargetStrategyPerformance(850).
pub const TARGET_STRATEGY_PERFORMANCE: u32 = 850;
/// LastLiquidityInd(851).
pub const LAST_LIQUIDITY_IND: u32 = 851;
/// PublishTrdIndicator(852).
pub const PUBLISH_TRD_INDICATOR: u32 = 852;
/// ShortSaleReason(853).
pub const SHORT_SALE_REASON: u32 = 853;
/// QtyType(854).
pub const QTY_TYPE: u32 = 854;
/// SecondaryTrdType(855).
pub const SECONDARY_TRD_TYPE: u32 = 855;
/// TradeReportType(856).
pub const TRADE_REPORT_TYPE: u32 = 856;
/// AllocNoOrdersType(857).
pub const ALLOC_NO_ORDERS_TYPE: u32 = 857;
/// SharedCommission(858).
pub const SHARED_COMMISSION: u32 = 858;
/// ConfirmReqID(859).
pub const CONFIRM_REQ_ID: u32 = 859;
/// AvgParPx(860).
pub const AVG_PAR_PX: u32 = 860;
/// ReportedPx(861).
pub const REPORTED_PX: u32 = 861;
/// NoCapacities(862).
pub const NO_CAPACITIES: u32 = 862;
/// OrderCapacityQty(863).
pub const ORDER_CAPACITY_QTY: u32 = 863;
/// NoEvents(864).
pub const NO_EVENTS: u32 = 864;
/// EventType(865).
pub const EVENT_TYPE: u32 = 865;
/// EventDate(866).
pub const EVENT_DATE: u32 = 866;
/// EventPx(867).
pub const EVENT_PX: u32 = 867;
/// EventText(868).
pub const EVENT_TEXT: u32 = 868;
/// PctAtRisk(869).
pub const PCT_AT_RISK: u32 = 869;
/// NoInstrAttrib(870).
pub const NO_INSTR_ATTRIB: u32 = 870;
/// InstrAttribType(871).
pub const INSTR_ATTRIB_TYPE: u32 = 871;
/// InstrAttribValue(872).
pub const INSTR_ATTRIB_VALUE: u32 = 872;
/// DatedDate(873).
pub const DATED_DATE: u32 = 873;
/// InterestAccrualDate(874).
pub const INTEREST_ACCRUAL_DATE: u32 = 874;
/// CPProgram(875).
pub const CP_PROGRAM: u32 = 875;
/// CPRegType(876).
pub const CP_REG_TYPE: u32 = 876;
/// UnderlyingCPProgram(877).
pub const UNDERLYING_CP_PROGRAM: u32 = 877;
/// UnderlyingCPRegType(878).
pub const UNDERLYING_CP_REG_TYPE: u32 = 878;
/// UnderlyingQty(879).
pub const UNDERLYING_QTY: u32 = 879;
/// TrdMatchID(880).
pub const TRD_MATCH_ID: u32 = 880;
/// SecondaryTradeReportRefID(881).
pub const SECONDARY_TRADE_REPORT_REF_ID: u32 = 881;
/// UnderlyingDirtyPrice(882).
pub const UNDERLYING_DIRTY_PRICE: u32 = 882;
/// UnderlyingEndPrice(883).
pub const UNDERLYING_END_PRICE: u32 = 883;
/// UnderlyingStartValue(884).
pub const UNDERLYING_START_VALUE: u32 = 884;
/// UnderlyingCurrentValue(885).
pub const UNDERLYING_CURRENT_VALUE: u32 = 885;
/// UnderlyingEndValue(886).
pub const UNDERLYING_END_VALUE: u32 = 886;
/// NoUnderlyingStips(887).
pub const NO_UNDERLYING_STIPS: u32 = 887;
/// UnderlyingStipType(888).
pub const UNDERLYING_STIP_TYPE: u32 = 888;
/// UnderlyingStipValue(889).
pub const UNDERLYING_STIP_VALUE: u32 = 889;
/// MaturityNetMoney(890).
pub const MATURITY_NET_MONEY: u32 = 890;
/// MiscFeeBasis(891).
pub const MISC_FEE_BASIS: u32 = 891;
/// TotNoAllocs(892).
pub const TOT_NO_ALLOCS: u32 = 892;
/// LastFragment(893).
pub const LAST_FRAGMENT: u32 = 893;
/// CollReqID(894).
pub const COLL_REQ_ID: u32 = 894;
/// CollAsgnReason(895).
pub const COLL_ASGN_REASON: u32 = 895;
/// CollInquiryQualifier(896).
pub const COLL_INQUIRY_QUALIFIER: u32 = 896;
/// NoTrades(897).
pub const NO_TRADES: u32 = 897;
/// MarginRatio(898).
pub const MARGIN_RATIO: u32 = 898;
/// MarginExcess(899).
pub const MARGIN_EXCESS: u32 = 899;
/// TotalNetValue(900).
pub const TOTAL_NET_VALUE: u32 = 900;
/// CashOutstanding(901).
pub const CASH_OUTSTANDING: u32 = 901;
/// CollAsgnID(902).
pub const COLL_ASGN_ID: u32 = 902;
/// CollAsgnTransType(903).
pub const COLL_ASGN_TRANS_TYPE: u32 = 903;
/// CollRespID(904).
pub const COLL_RESP_ID: u32 = 904;
/// CollAsgnRespType(905).
pub const COLL_ASGN_RESP_TYPE: u32 = 905;
/// CollAsgnRejectReason(906).
pub const COLL_ASGN_REJECT_REASON: u32 = 906;
/// CollAsgnRefID(907).
pub const COLL_ASGN_REF_ID: u32 = 907;
/// CollRptID(908).
pub const COLL_RPT_ID: u32 = 908;
/// CollInquiryID(909).
pub const COLL_INQUIRY_ID: u32 = 909;
/// CollStatus(910).
pub const COLL_STATUS: u32 = 910;
/// TotNumReports(911).
pub const TOT_NUM_REPORTS: u32 = 911;
/// LastRptRequested(912).
pub const LAST_RPT_REQUESTED: u32 = 912;
/// AgreementDesc(913).
pub const AGREEMENT_DESC: u32 = 913;
/// AgreementID(914).
pub const AGREEMENT_ID: u32 = 914;
/// AgreementDate(915).
pub const AGREEMENT_DATE: u32 = 915;
/// StartDate(916).
pub const START_DATE: u32 = 916;
/// EndDate(917).
pub const END_DATE: u32 = 917;
/// AgreementCurrency(918).
pub const AGREEMENT_CURRENCY: u32 = 918;
/// DeliveryType(919).
pub const DELIVERY_TYPE: u32 = 919;
/// EndAccruedInterestAmt(920).
pub const END_ACCRUED_INTEREST_AMT: u32 = 920;
/// StartCash(921).
pub const START_CASH: u32 = 921;
/// EndCash(922).
pub const END_CASH: u32 = 922;
/// UserRequestID(923).
pub const USER_REQUEST_ID: u32 = 923;
/// UserRequestType(924).
pub const USER_REQUEST_TYPE: u32 = 924;
/// NewPassword(925).
pub const NEW_PASSWORD: u32 = 925;
/// UserStatus(926).
pub const USER_STATUS: u32 = 926;
/// UserStatusText(927).
pub const USER_STATUS_TEXT: u32 = 927;
/// StatusValue(928).
pub const STATUS_VALUE: u32 = 928;
/// StatusText(929).
pub const STATUS_TEXT: u32 = 929;
/// RefCompID(930).
pub const REF_COMP_ID: u32 = 930;
/// RefSubID(931).
pub const REF_SUB_ID: u32 = 931;
/// NetworkResponseID(932).
pub const NETWORK_RESPONSE_ID: u32 = 932;
/// NetworkRequestID(933).
pub const NETWORK_REQUEST_ID: u32 = 933;
/// LastNetworkResponseID(934).
pub const LAST_NETWORK_RESPONSE_ID: u32 = 934;
/// NetworkRequestType(935).
pub const NETWORK_REQUEST_TYPE: u32 = 935;
/// NoCompIDs(936).
pub const NO_COMP_IDS: u32 = 936;
/// NetworkStatusResponseType(937).
pub const NETWORK_STATUS_RESPONSE_TYPE: u32 = 937;
/// NoCollInquiryQualifier(938).
pub const NO_COLL_INQUIRY_QUALIFIER: u32 = 938;
/// TrdRptStatus(939).
pub const TRD_RPT_STATUS: u32 = 939;
/// AffirmStatus(940).
pub const AFFIRM_STATUS: u32 = 940;
/// UnderlyingStrikeCurrency(941).
pub const UNDERLYING_STRIKE_CURRENCY: u32 = 941;
/// LegStrikeCurrency(942).
pub const LEG_STRIKE_CURRENCY: u32 = 942;
/// TimeBracket(943).
pub const TIME_BRACKET: u32 = 943;
/// CollAction(944).
pub const COLL_ACTION: u32 = 944;
/// CollInquiryStatus(945).
pub const COLL_INQUIRY_STATUS: u32 = 945;
/// CollInquiryResult(946).
pub const COLL_INQUIRY_RESULT: u32 = 946;
/// StrikeCurrency(947).
pub const STRIKE_CURRENCY: u32 = 947;
/// NoNested3PartyIDs(948).
pub const NO_NESTED3_PARTY_IDS: u32 = 948;
/// Nested3PartyID(949).
pub const NESTED3_PARTY_ID: u32 = 949;
/// Nested3PartyIDSource(950).
pub const NESTED3_PARTY_ID_SOURCE: u32 = 950;
/// Nested3PartyRole(951).
pub const NESTED3_PARTY_ROLE: u32 = 951;
/// NoNested3PartySubIDs(952).
pub const NO_NESTED3_PARTY_SUB_IDS: u32 = 952;
/// Nested3PartySubID(953).
pub const NESTED3_PARTY_SUB_ID: u32 = 953;
/// Nested3PartySubIDType(954).
pub const NESTED3_PARTY_SUB_ID_TYPE: u32 = 954;
/// LegContractSettlMonth(955).
pub const LEG_CONTRACT_SETTL_MONTH: u32 = 955;
/// LegInterestAccrualDate(956).
pub const LEG_INTEREST_ACCRUAL_DATE: u32 = 956;
/// NoStrategyParameters(957).
pub const NO_STRATEGY_PARAMETERS: u32 = 957;
/// StrategyParameterName(958).
pub const STRATEGY_PARAMETER_NAME: u32 = 958;
/// StrategyParameterType(959).
pub const STRATEGY_PARAMETER_TYPE: u32 = 959;
/// StrategyParameterValue(960).
pub const STRATEGY_PARAMETER_VALUE: u32 = 960;
/// HostCrossID(961).
pub const HOST_CROSS_ID: u32 = 961;
/// SideTimeInForce(962).
pub const SIDE_TIME_IN_FORCE: u32 = 962;
/// MDReportID(963).
pub const MD_REPORT_ID: u32 = 963;
/// SecurityReportID(964).
pub const SECURITY_REPORT_ID: u32 = 964;
/// SecurityStatus(965).
pub const SECURITY_STATUS: u32 = 965;
/// SettleOnOpenFlag(966).
pub const SETTLE_ON_OPEN_FLAG: u32 = 966;
/// StrikeMultiplier(967).
pub const STRIKE_MULTIPLIER: u32 = 967;
/// StrikeValue(968).
pub const STRIKE_VALUE: u32 = 968;
/// MinPriceIncrement(969).
pub const MIN_PRICE_INCREMENT: u32 = 969;
/// PositionLimit(970).
pub const POSITION_LIMIT: u32 = 970;
/// NTPositionLimit(971).
pub const NT_POSITION_LIMIT: u32 = 971;
/// UnderlyingAllocationPercent(972).
pub const UNDERLYING_ALLOCATION_PERCENT: u32 = 972;
/// UnderlyingCashAmount(973).
pub const UNDERLYING_CASH_AMOUNT: u32 = 973;
/// UnderlyingCashType(974).
pub const UNDERLYING_CASH_TYPE: u32 = 974;
/// UnderlyingSettlementType(975).
pub const UNDERLYING_SETTLEMENT_TYPE: u32 = 975;
/// QuantityDate(976).
pub const QUANTITY_DATE: u32 = 976;
/// ContIntRptID(977).
pub const CONT_INT_RPT_ID: u32 = 977;
/// LateIndicator(978).
pub const LATE_INDICATOR: u32 = 978;
/// InputSource(979).
pub const INPUT_SOURCE: u32 = 979;
/// SecurityUpdateAction(980).
pub const SECURITY_UPDATE_ACTION: u32 = 980;
/// NoExpiration(981).
pub const NO_EXPIRATION: u32 = 981;
/// ExpirationQtyType(982).
pub const EXPIRATION_QTY_TYPE: u32 = 982;
/// ExpQty(983).
pub const EXP_QTY: u32 = 983;
/// NoUnderlyingAmounts(984).
pub const NO_UNDERLYING_AMOUNTS: u32 = 984;
/// UnderlyingPayAmount(985).
pub const UNDERLYING_PAY_AMOUNT: u32 = 985;
/// UnderlyingCollectAmount(986).
pub const UNDERLYING_COLLECT_AMOUNT: u32 = 986;
/// UnderlyingSettlementDate(987).
pub const UNDERLYING_SETTLEMENT_DATE: u32 = 987;
/// UnderlyingSettlementStatus(988).
pub const UNDERLYING_SETTLEMENT_STATUS: u32 = 988;
/// SecondaryIndividualAllocID(989).
pub const SECONDARY_INDIVIDUAL_ALLOC_ID: u32 = 989;
/// LegReportID(990).
pub const LEG_REPORT_ID: u32 = 990;
/// RndPx(991).
pub const RND_PX: u32 = 991;
/// IndividualAllocType(992).
pub const INDIVIDUAL_ALLOC_TYPE: u32 = 992;
/// AllocCustomerCapacity(993).
pub const ALLOC_CUSTOMER_CAPACITY: u32 = 993;
/// TierCode(994).
pub const TIER_CODE: u32 = 994;
/// UnitOfMeasure(996).
pub const UNIT_OF_MEASURE: u32 = 996;
/// TimeUnit(997).
pub const TIME_UNIT: u32 = 997;
/// UnderlyingUnitOfMeasure(998).
pub const UNDERLYING_UNIT_OF_MEASURE: u32 = 998;
/// LegUnitOfMeasure(999).
pub const LEG_UNIT_OF_MEASURE: u32 = 999;
/// UnderlyingTimeUnit(1000).
pub const UNDERLYING_TIME_UNIT: u32 = 1000;
/// LegTimeUnit(1001).
pub const LEG_TIME_UNIT: u32 = 1001;
/// AllocMethod(1002).
pub const ALLOC_METHOD: u32 = 1002;
/// TradeID(1003).
pub const TRADE_ID: u32 = 1003;
/// SideTradeReportID(1005).
pub const SIDE_TRADE_REPORT_ID: u32 = 1005;
/// SideFillStationCd(1006).
pub const SIDE_FILL_STATION_CD: u32 = 1006;
/// SideReasonCd(1007).
pub const SIDE_REASON_CD: u32 = 1007;
/// SideTrdSubType(1008).
pub const SIDE_TRD_SUB_TYPE: u32 = 1008;
/// SideLastQty(1009).
pub const SIDE_LAST_QTY: u32 = 1009;
/// MessageEventSource(1011).
pub const MESSAGE_EVENT_SOURCE: u32 = 1011;
/// SideTrdRegTimestamp(1012).
pub const SIDE_TRD_REG_TIMESTAMP: u32 = 1012;
/// SideTrdRegTimestampType(1013).
pub const SIDE_TRD_REG_TIMESTAMP_TYPE: u32 = 1013;
/// SideTrdRegTimestampSrc(1014).
pub const SIDE_TRD_REG_TIMESTAMP_SRC: u32 = 1014;
/// AsOfIndicator(1015).
pub const AS_OF_INDICATOR: u32 = 1015;
/// NoSideTrdRegTS(1016).
pub const NO_SIDE_TRD_REG_TS: u32 = 1016;
/// LegOptionRatio(1017).
pub const LEG_OPTION_RATIO: u32 = 1017;
/// NoInstrumentParties(1018).
pub const NO_INSTRUMENT_PARTIES: u32 = 1018;
/// InstrumentPartyID(1019).
pub const INSTRUMENT_PARTY_ID: u32 = 1019;
/// TradeVolume(1020).
pub const TRADE_VOLUME: u32 = 1020;
/// MDBookType(1021).
pub const MD_BOOK_TYPE: u32 = 1021;
/// MDFeedType(1022).
pub const MD_FEED_TYPE: u32 = 1022;
/// MDPriceLevel(1023).
pub const MD_PRICE_LEVEL: u32 = 1023;
/// MDOriginType(1024).
pub const MD_ORIGIN_TYPE: u32 = 1024;
/// FirstPx(1025).
pub const FIRST_PX: u32 = 1025;
/// MDEntrySpotRate(1026).
pub const MD_ENTRY_SPOT_RATE: u32 = 1026;
/// MDEntryForwardPoints(1027).
pub const MD_ENTRY_FORWARD_POINTS: u32 = 1027;
/// ManualOrderIndicator(1028).
pub const MANUAL_ORDER_INDICATOR: u32 = 1028;
/// CustDirectedOrder(1029).
pub const CUST_DIRECTED_ORDER: u32 = 1029;
/// ReceivedDeptID(1030).
pub const RECEIVED_DEPT_ID: u32 = 1030;
/// CustOrderHandlingInst(1031).
pub const CUST_ORDER_HANDLING_INST: u32 = 1031;
/// OrderHandlingInstSource(1032).
pub const ORDER_HANDLING_INST_SOURCE: u32 = 1032;
/// DeskType(1033).
pub const DESK_TYPE: u32 = 1033;
/// DeskTypeSource(1034).
pub const DESK_TYPE_SOURCE: u32 = 1034;
/// DeskOrderHandlingInst(1035).
pub const DESK_ORDER_HANDLING_INST: u32 = 1035;
/// ExecAckStatus(1036).
pub const EXEC_ACK_STATUS: u32 = 1036;
/// UnderlyingDeliveryAmount(1037).
pub const UNDERLYING_DELIVERY_AMOUNT: u32 = 1037;
/// UnderlyingCapValue(1038).
pub const UNDERLYING_CAP_VALUE: u32 = 1038;
/// UnderlyingSettlMethod(1039).
pub const UNDERLYING_SETTL_METHOD: u32 = 1039;
/// SecondaryTradeID(1040).
pub const SECONDARY_TRADE_ID: u32 = 1040;
/// FirmTradeID(1041).
pub const FIRM_TRADE_ID: u32 = 1041;
/// SecondaryFirmTradeID(1042).
pub const SECONDARY_FIRM_TRADE_ID: u32 = 1042;
/// CollApplType(1043).
pub const COLL_APPL_TYPE: u32 = 1043;
/// UnderlyingAdjustedQuantity(1044).
pub const UNDERLYING_ADJUSTED_QUANTITY: u32 = 1044;
/// UnderlyingFXRate(1045).
pub const UNDERLYING_FX_RATE: u32 = 1045;
/// UnderlyingFXRateCalc(1046).
pub const UNDERLYING_FX_RATE_CALC: u32 = 1046;
/// AllocPositionEffect(1047).
pub const ALLOC_POSITION_EFFECT: u32 = 1047;
/// DealingCapacity(1048).
pub const DEALING_CAPACITY: u32 = 1048;
/// InstrmtAssignmentMethod(1049).
pub const INSTRMT_ASSIGNMENT_METHOD: u32 = 1049;
/// InstrumentPartyIDSource(1050).
pub const INSTRUMENT_PARTY_ID_SOURCE: u32 = 1050;
/// InstrumentPartyRole(1051).
pub const INSTRUMENT_PARTY_ROLE: u32 = 1051;
/// NoInstrumentPartySubIDs(1052).
pub const NO_INSTRUMENT_PARTY_SUB_IDS: u32 = 1052;
/// InstrumentPartySubID(1053).
pub const INSTRUMENT_PARTY_SUB_ID: u32 = 1053;
/// InstrumentPartySubIDType(1054).
pub const INSTRUMENT_PARTY_SUB_ID_TYPE: u32 = 1054;
/// PositionCurrency(1055).
pub const POSITION_CURRENCY: u32 = 1055;
/// CalculatedCcyLastQty(1056).
pub const CALCULATED_CCY_LAST_QTY: u32 = 1056;
/// AggressorIndicator(1057).
pub const AGGRESSOR_INDICATOR: u32 = 1057;
/// NoUndlyInstrumentParties(1058).
pub const NO_UNDLY_INSTRUMENT_PARTIES: u32 = 1058;
/// UnderlyingInstrumentPartyID(1059).
pub const UNDERLYING_INSTRUMENT_PARTY_ID: u32 = 1059;
/// UnderlyingInstrumentPartyIDSource(1060).
pub const UNDERLYING_INSTRUMENT_PARTY_ID_SOURCE: u32 = 1060;
/// UnderlyingInstrumentPartyRole(1061).
pub const UNDERLYING_INSTRUMENT_PARTY_ROLE: u32 = 1061;
/// NoUndlyInstrumentPartySubIDs(1062).
pub const NO_UNDLY_INSTRUMENT_PARTY_SUB_IDS: u32 = 1062;
/// UnderlyingInstrumentPartySubID(1063).
pub const UNDERLYING_INSTRUMENT_PARTY_SUB_ID: u32 = 1063;
/// UnderlyingInstrumentPartySubIDType(1064).
pub const UNDERLYING_INSTRUMENT_PARTY_SUB_ID_TYPE: u32 = 1064;
/// BidSwapPoints(1065).
pub const BID_SWAP_POINTS: u32 = 1065;
/// OfferSwapPoints(1066).
pub const OFFER_SWAP_POINTS: u32 = 1066;
/// LegBidForwardPoints(1067).
pub const LEG_BID_FORWARD_POINTS: u32 = 1067;
/// LegOfferForwardPoints(1068).
pub const LEG_OFFER_FORWARD_POINTS: u32 = 1068;
/// SwapPoints(1069).
pub const SWAP_POINTS: u32 = 1069;
/// MDQuoteType(1070).
pub const MD_QUOTE_TYPE: u32 = 1070;
/// LastSwapPoints(1071).
pub const LAST_SWAP_POINTS: u32 = 1071;
/// SideGrossTradeAmt(1072).
pub const SIDE_GROSS_TRADE_AMT: u32 = 1072;
/// LegLastForwardPoints(1073).
pub const LEG_LAST_FORWARD_POINTS: u32 = 1073;
/// LegCalculatedCcyLastQty(1074).
pub const LEG_CALCULATED_CCY_LAST_QTY: u32 = 1074;
/// LegGrossTradeAmt(1075).
pub const LEG_GROSS_TRADE_AMT: u32 = 1075;
/// MaturityTime(1079).
pub const MATURITY_TIME: u32 = 1079;
/// RefOrderID(1080).
pub const REF_ORDER_ID: u32 = 1080;
/// RefOrderIDSource(1081).
pub const REF_ORDER_ID_SOURCE: u32 = 1081;
/// SecondaryDisplayQty(1082).
pub const SECONDARY_DISPLAY_QTY: u32 = 1082;
/// DisplayWhen(1083).
pub const DISPLAY_WHEN: u32 = 1083;
/// DisplayMethod(1084).
pub const DISPLAY_METHOD: u32 = 1084;
/// DisplayLowQty(1085).
pub const DISPLAY_LOW_QTY: u32 = 1085;
/// DisplayHighQty(1086).
pub const DISPLAY_HIGH_QTY: u32 = 1086;
/// DisplayMinIncr(1087).
pub const DISPLAY_MIN_INCR: u32 = 1087;
/// RefreshQty(1088).
pub const REFRESH_QTY: u32 = 1088;
/// MatchIncrement(1089).
pub const MATCH_INCREMENT: u32 = 1089;
/// MaxPriceLevels(1090).
pub const MAX_PRICE_LEVELS: u32 = 1090;
/// PreTradeAnonymity(1091).
pub const PRE_TRADE_ANONYMITY: u32 = 1091;
/// PriceProtectionScope(1092).
pub const PRICE_PROTECTION_SCOPE: u32 = 1092;
/// LotType(1093).
pub const LOT_TYPE: u32 = 1093;
/// PegPriceType(1094).
pub const PEG_PRICE_TYPE: u32 = 1094;
/// PeggedRefPrice(1095).
pub const PEGGED_REF_PRICE: u32 = 1095;
/// PegSecurityIDSource(1096).
pub const PEG_SECURITY_ID_SOURCE: u32 = 1096;
/// PegSecurityID(1097).
pub const PEG_SECURITY_ID: u32 = 1097;
/// PegSymbol(1098).
pub const PEG_SYMBOL: u32 = 1098;
/// PegSecurityDesc(1099).
pub const PEG_SECURITY_DESC: u32 = 1099;
/// TriggerType(1100).
pub const TRIGGER_TYPE: u32 = 1100;
/// TriggerAction(1101).
pub const TRIGGER_ACTION: u32 = 1101;
/// TriggerPrice(1102).
pub const TRIGGER_PRICE: u32 = 1102;
/// TriggerSymbol(1103).
pub const TRIGGER_SYMBOL: u32 = 1103;
/// TriggerSecurityID(1104).
pub const TRIGGER_SECURITY_ID: u32 = 1104;
/// TriggerSecurityIDSource(1105).
pub const TRIGGER_SECURITY_ID_SOURCE: u32 = 1105;
/// TriggerSecurityDesc(1106).
pub const TRIGGER_SECURITY_DESC: u32 = 1106;
/// TriggerPriceType(1107).
pub const TRIGGER_PRICE_TYPE: u32 = 1107;
/// TriggerPriceTypeScope(1108).
pub const TRIGGER_PRICE_TYPE_SCOPE: u32 = 1108;
/// TriggerPriceDirection(1109).
pub const TRIGGER_PRICE_DIRECTION: u32 = 1109;
/// TriggerNewPrice(1110).
pub const TRIGGER_NEW_PRICE: u32 = 1110;
/// TriggerOrderType(1111).
pub const TRIGGER_ORDER_TYPE: u32 = 1111;
/// TriggerNewQty(1112).
pub const TRIGGER_NEW_QTY: u32 = 1112;
/// TriggerTradingSessionID(1113).
pub const TRIGGER_TRADING_SESSION_ID: u32 = 1113;
/// TriggerTradingSessionSubID(1114).
pub const TRIGGER_TRADING_SESSION_SUB_ID: u32 = 1114;
/// OrderCategory(1115).
pub const ORDER_CATEGORY: u32 = 1115;
/// NoRootPartyIDs(1116).
pub const NO_ROOT_PARTY_IDS: u32 = 1116;
/// RootPartyID(1117).
pub const ROOT_PARTY_ID: u32 = 1117;
/// RootPartyIDSource(1118).
pub const ROOT_PARTY_ID_SOURCE: u32 = 1118;
/// RootPartyRole(1119).
pub const ROOT_PARTY_ROLE: u32 = 1119;
/// NoRootPartySubIDs(1120).
pub const NO_ROOT_PARTY_SUB_IDS: u32 = 1120;
/// RootPartySubID(1121).
pub const ROOT_PARTY_SUB_ID: u32 = 1121;
/// RootPartySubIDType(1122).
pub const ROOT_PARTY_SUB_ID_TYPE: u32 = 1122;
/// TradeHandlingInstr(1123).
pub const TRADE_HANDLING_INSTR: u32 = 1123;
/// OrigTradeHandlingInstr(1124).
pub const ORIG_TRADE_HANDLING_INSTR: u32 = 1124;
/// OrigTradeDate(1125).
pub const ORIG_TRADE_DATE: u32 = 1125;
/// OrigTradeID(1126).
pub const ORIG_TRADE_ID: u32 = 1126;
/// OrigSecondaryTradeID(1127).
pub const ORIG_SECONDARY_TRADE_ID: u32 = 1127;
/// ApplVerID(1128).
pub const APPL_VER_ID: u32 = 1128;
/// CstmApplVerID(1129).
pub const CSTM_APPL_VER_ID: u32 = 1129;
/// RefApplVerID(1130).
pub const REF_APPL_VER_ID: u32 = 1130;
/// RefCstmApplVerID(1131).
pub const REF_CSTM_APPL_VER_ID: u32 = 1131;
/// TZTransactTime(1132).
pub const TZ_TRANSACT_TIME: u32 = 1132;
/// ExDestinationIDSource(1133).
pub const EX_DESTINATION_ID_SOURCE: u32 = 1133;
/// ReportedPxDiff(1134).
pub const REPORTED_PX_DIFF: u32 = 1134;
/// RptSys(1135).
pub const RPT_SYS: u32 = 1135;
/// AllocClearingFeeIndicator(1136).
pub const ALLOC_CLEARING_FEE_INDICATOR: u32 = 1136;
/// DefaultApplVerID(1137).
pub const DEFAULT_APPL_VER_ID: u32 = 1137;
/// DisplayQty(1138).
pub const DISPLAY_QTY: u32 = 1138;
/// ExchangeSpecialInstructions(1139).
pub const EXCHANGE_SPECIAL_INSTRUCTIONS: u32 = 1139;
/// MaxTradeVol(1140).
pub const MAX_TRADE_VOL: u32 = 1140;
/// NoMDFeedTypes(1141).
pub const NO_MD_FEED_TYPES: u32 = 1141;
/// MatchAlgorithm(1142).
pub const MATCH_ALGORITHM: u32 = 1142;
/// MaxPriceVariation(1143).
pub const MAX_PRICE_VARIATION: u32 = 1143;
/// ImpliedMarketIndicator(1144).
pub const IMPLIED_MARKET_INDICATOR: u32 = 1144;
/// EventTime(1145).
pub const EVENT_TIME: u32 = 1145;
/// MinPriceIncrementAmount(1146).
pub const MIN_PRICE_INCREMENT_AMOUNT: u32 = 1146;
/// UnitOfMeasureQty(1147).
pub const UNIT_OF_MEASURE_QTY: u32 = 1147;
/// LowLimitPrice(1148).
pub const LOW_LIMIT_PRICE: u32 = 1148;
/// HighLimitPrice(1149).
pub const HIGH_LIMIT_PRICE: u32 = 1149;
/// TradingReferencePrice(1150).
pub const TRADING_REFERENCE_PRICE: u32 = 1150;
/// SecurityGroup(1151).
pub const SECURITY_GROUP: u32 = 1151;
/// LegNumber(1152).
pub const LEG_NUMBER: u32 = 1152;
/// SettlementCycleNo(1153).
pub const SETTLEMENT_CYCLE_NO: u32 = 1153;
/// SideCurrency(1154).
pub const SIDE_CURRENCY: u32 = 1154;
/// SideSettlCurrency(1155).
pub const SIDE_SETTL_CURRENCY: u32 = 1155;
/// ApplExtID(1156).
pub const APPL_EXT_ID: u32 = 1156;
/// CcyAmt(1157).
pub const CCY_AMT: u32 = 1157;
/// NoSettlDetails(1158).
pub const NO_SETTL_DETAILS: u32 = 1158;
/// SettlObligMode(1159).
pub const SETTL_OBLIG_MODE: u32 = 1159;
/// SettlObligMsgID(1160).
pub const SETTL_OBLIG_MSG_ID: u32 = 1160;
/// SettlObligID(1161).
pub const SETTL_OBLIG_ID: u32 = 1161;
/// SettlObligTransType(1162).
pub const SETTL_OBLIG_TRANS_TYPE: u32 = 1162;
/// SettlObligRefID(1163).
pub const SETTL_OBLIG_REF_ID: u32 = 1163;
/// SettlObligSource(1164).
pub const SETTL_OBLIG_SOURCE: u32 = 1164;
/// NoSettlOblig(1165).
pub const NO_SETTL_OBLIG: u32 = 1165;
/// QuoteMsgID(1166).
pub const QUOTE_MSG_ID: u32 = 1166;
/// QuoteEntryStatus(1167).
pub const QUOTE_ENTRY_STATUS: u32 = 1167;
/// TotNoCxldQuotes(1168).
pub const TOT_NO_CXLD_QUOTES: u32 = 1168;
/// TotNoAccQuotes(1169).
pub const TOT_NO_ACC_QUOTES: u32 = 1169;
/// TotNoRejQuotes(1170).
pub const TOT_NO_REJ_QUOTES: u32 = 1170;
/// PrivateQuote(1171).
pub const PRIVATE_QUOTE: u32 = 1171;
/// RespondentType(1172).
pub const RESPONDENT_TYPE: u32 = 1172;
/// MDSubBookType(1173).
pub const MD_SUB_BOOK_TYPE: u32 = 1173;
/// SecurityTradingEvent(1174).
pub const SECURITY_TRADING_EVENT: u32 = 1174;
/// NoStatsIndicators(1175).
pub const NO_STATS_INDICATORS: u32 = 1175;
/// StatsType(1176).
pub const STATS_TYPE: u32 = 1176;
/// NoOfSecSizes(1177).
pub const NO_OF_SEC_SIZES: u32 = 1177;
/// MDSecSizeType(1178).
pub const MD_SEC_SIZE_TYPE: u32 = 1178;
/// MDSecSize(1179).
pub const MD_SEC_SIZE: u32 = 1179;
/// ApplID(1180).
pub const APPL_ID: u32 = 1180;
/// ApplSeqNum(1181).
pub const APPL_SEQ_NUM: u32 = 1181;
/// ApplBegSeqNum(1182).
pub const APPL_BEG_SEQ_NUM: u32 = 1182;
/// ApplEndSeqNum(1183).
pub const APPL_END_SEQ_NUM: u32 = 1183;
/// SecurityXMLLen(1184).
pub const SECURITY_XML_LEN: u32 = 1184;
/// SecurityXML(1185).
pub const SECURITY_XML: u32 = 1185;
/// SecurityXMLSchema(1186).
pub const SECURITY_XML_SCHEMA: u32 = 1186;
/// RefreshIndicator(1187).
pub const REFRESH_INDICATOR: u32 = 1187;
/// Volatility(1188).
pub const VOLATILITY: u32 = 1188;
/// TimeToExpiration(1189).
pub const TIME_TO_EXPIRATION: u32 = 1189;
/// RiskFreeRate(1190).
pub const RISK_FREE_RATE: u32 = 1190;
/// PriceUnitOfMeasure(1191).
pub const PRICE_UNIT_OF_MEASURE: u32 = 1191;
/// PriceUnitOfMeasureQty(1192).
pub const PRICE_UNIT_OF_MEASURE_QTY: u32 = 1192;
/// SettlMethod(1193).
pub const SETTL_METHOD: u32 = 1193;
/// ExerciseStyle(1194).
pub const EXERCISE_STYLE: u32 = 1194;
/// OptPayoutAmount(1195).
pub const OPT_PAYOUT_AMOUNT: u32 = 1195;
/// PriceQuoteMethod(1196).
pub const PRICE_QUOTE_METHOD: u32 = 1196;
/// ValuationMethod(1197).
pub const VALUATION_METHOD: u32 = 1197;
/// ListMethod(1198).
pub const LIST_METHOD: u32 = 1198;
/// CapPrice(1199).
pub const CAP_PRICE: u32 = 1199;
/// FloorPrice(1200).
pub const FLOOR_PRICE: u32 = 1200;
/// NoStrikeRules(1201).
pub const NO_STRIKE_RULES: u32 = 1201;
/// StartStrikePxRange(1202).
pub const START_STRIKE_PX_RANGE: u32 = 1202;
/// EndStrikePxRange(1203).
pub const END_STRIKE_PX_RANGE: u32 = 1203;
/// StrikeIncrement(1204).
pub const STRIKE_INCREMENT: u32 = 1204;
/// NoTickRules(1205).
pub const NO_TICK_RULES: u32 = 1205;
/// StartTickPriceRange(1206).
pub const START_TICK_PRICE_RANGE: u32 = 1206;
/// EndTickPriceRange(1207).
pub const END_TICK_PRICE_RANGE: u32 = 1207;
/// TickIncrement(1208).
pub const TICK_INCREMENT: u32 = 1208;
/// TickRuleType(1209).
pub const TICK_RULE_TYPE: u32 = 1209;
/// NestedInstrAttribType(1210).
pub const NESTED_INSTR_ATTRIB_TYPE: u32 = 1210;
/// NestedInstrAttribValue(1211).
pub const NESTED_INSTR_ATTRIB_VALUE: u32 = 1211;
/// LegMaturityTime(1212).
pub const LEG_MATURITY_TIME: u32 = 1212;
/// UnderlyingMaturityTime(1213).
pub const UNDERLYING_MATURITY_TIME: u32 = 1213;
/// DerivativeSymbol(1214).
pub const DERIVATIVE_SYMBOL: u32 = 1214;
/// DerivativeSymbolSfx(1215).
pub const DERIVATIVE_SYMBOL_SFX: u32 = 1215;
/// DerivativeSecurityID(1216).
pub const DERIVATIVE_SECURITY_ID: u32 = 1216;
/// DerivativeSecurityIDSource(1217).
pub const DERIVATIVE_SECURITY_ID_SOURCE: u32 = 1217;
/// NoDerivativeSecurityAltID(1218).
pub const NO_DERIVATIVE_SECURITY_ALT_ID: u32 = 1218;
/// DerivativeSecurityAltID(1219).
pub const DERIVATIVE_SECURITY_ALT_ID: u32 = 1219;
/// DerivativeSecurityAltIDSource(1220).
pub const DERIVATIVE_SECURITY_ALT_ID_SOURCE: u32 = 1220;
/// SecondaryLowLimitPrice(1221).
pub const SECONDARY_LOW_LIMIT_PRICE: u32 = 1221;
/// MaturityRuleID(1222).
pub const MATURITY_RULE_ID: u32 = 1222;
/// StrikeRuleID(1223).
pub const STRIKE_RULE_ID: u32 = 1223;
/// LegUnitOfMeasureQty(1224).
pub const LEG_UNIT_OF_MEASURE_QTY: u32 = 1224;
/// DerivativeOptPayoutAmount(1225).
pub const DERIVATIVE_OPT_PAYOUT_AMOUNT: u32 = 1225;
/// EndMaturityMonthYear(1226).
pub const END_MATURITY_MONTH_YEAR: u32 = 1226;
/// ProductComplex(1227).
pub const PRODUCT_COMPLEX: u32 = 1227;
/// DerivativeProductComplex(1228).
pub const DERIVATIVE_PRODUCT_COMPLEX: u32 = 1228;
/// MaturityMonthYearIncrement(1229).
pub const MATURITY_MONTH_YEAR_INCREMENT: u32 = 1229;
/// SecondaryHighLimitPrice(1230).
pub const SECONDARY_HIGH_LIMIT_PRICE: u32 = 1230;
/// MinLotSize(1231).
pub const MIN_LOT_SIZE: u32 = 1231;
/// NoExecInstRules(1232).
pub const NO_EXEC_INST_RULES: u32 = 1232;
/// CommRate(1233).
pub const COMM_RATE: u32 = 1233;
/// NoLotTypeRules(1234).
pub const NO_LOT_TYPE_RULES: u32 = 1234;
/// NoMatchRules(1235).
pub const NO_MATCH_RULES: u32 = 1235;
/// NoMaturityRules(1236).
pub const NO_MATURITY_RULES: u32 = 1236;
/// NoOrdTypeRules(1237).
pub const NO_ORD_TYPE_RULES: u32 = 1237;
/// CommUnitOfMeasure(1238).
pub const COMM_UNIT_OF_MEASURE: u32 = 1238;
/// NoTimeInForceRules(1239).
pub const NO_TIME_IN_FORCE_RULES: u32 = 1239;
/// SecondaryTradingReferencePrice(1240).
pub const SECONDARY_TRADING_REFERENCE_PRICE: u32 = 1240;
/// StartMaturityMonthYear(1241).
pub const START_MATURITY_MONTH_YEAR: u32 = 1241;
/// FlexProductEligibilityIndicator(1242).
pub const FLEX_PRODUCT_ELIGIBILITY_INDICATOR: u32 = 1242;
/// DerivFlexProductEligibilityIndicator(1243).
pub const DERIV_FLEX_PRODUCT_ELIGIBILITY_INDICATOR: u32 = 1243;
/// FlexibleIndicator(1244).
pub const FLEXIBLE_INDICATOR: u32 = 1244;
/// TradingCurrency(1245).
pub const TRADING_CURRENCY: u32 = 1245;
/// DerivativeProduct(1246).
pub const DERIVATIVE_PRODUCT: u32 = 1246;
/// DerivativeSecurityGroup(1247).
pub const DERIVATIVE_SECURITY_GROUP: u32 = 1247;
/// DerivativeCFICode(1248).
pub const DERIVATIVE_CFI_CODE: u32 = 1248;
/// DerivativeSecurityType(1249).
pub const DERIVATIVE_SECURITY_TYPE: u32 = 1249;
/// DerivativeSecuritySubType(1250).
pub const DERIVATIVE_SECURITY_SUB_TYPE: u32 = 1250;
/// DerivativeMaturityMonthYear(1251).
pub const DERIVATIVE_MATURITY_MONTH_YEAR: u32 = 1251;
/// DerivativeMaturityDate(1252).
pub const DERIVATIVE_MATURITY_DATE: u32 = 1252;
/// DerivativeMaturityTime(1253).
pub const DERIVATIVE_MATURITY_TIME: u32 = 1253;
/// DerivativeSettleOnOpenFlag(1254).
pub const DERIVATIVE_SETTLE_ON_OPEN_FLAG: u32 = 1254;
/// DerivativeInstrmtAssignmentMethod(1255).
pub const DERIVATIVE_INSTRMT_ASSIGNMENT_METHOD: u32 = 1255;
/// DerivativeSecurityStatus(1256).
pub const DERIVATIVE_SECURITY_STATUS: u32 = 1256;
/// DerivativeInstrRegistry(1257).
pub const DERIVATIVE_INSTR_REGISTRY: u32 = 1257;
/// DerivativeCountryOfIssue(1258).
pub const DERIVATIVE_COUNTRY_OF_ISSUE: u32 = 1258;
/// DerivativeStateOrProvinceOfIssue(1259).
pub const DERIVATIVE_STATE_OR_PROVINCE_OF_ISSUE: u32 = 1259;
/// DerivativeLocaleOfIssue(1260).
pub const DERIVATIVE_LOCALE_OF_ISSUE: u32 = 1260;
/// DerivativeStrikePrice(1261).
pub const DERIVATIVE_STRIKE_PRICE: u32 = 1261;
/// DerivativeStrikeCurrency(1262).
pub const DERIVATIVE_STRIKE_CURRENCY: u32 = 1262;
/// DerivativeStrikeMultiplier(1263).
pub const DERIVATIVE_STRIKE_MULTIPLIER: u32 = 1263;
/// DerivativeStrikeValue(1264).
pub const DERIVATIVE_STRIKE_VALUE: u32 = 1264;
/// DerivativeOptAttribute(1265).
pub const DERIVATIVE_OPT_ATTRIBUTE: u32 = 1265;
/// DerivativeContractMultiplier(1266).
pub const DERIVATIVE_CONTRACT_MULTIPLIER: u32 = 1266;
/// DerivativeMinPriceIncrement(1267).
pub const DERIVATIVE_MIN_PRICE_INCREMENT: u32 = 1267;
/// DerivativeMinPriceIncrementAmount(1268).
pub const DERIVATIVE_MIN_PRICE_INCREMENT_AMOUNT: u32 = 1268;
/// DerivativeUnitOfMeasure(1269).
pub const DERIVATIVE_UNIT_OF_MEASURE: u32 = 1269;
/// DerivativeUnitOfMeasureQty(1270).
pub const DERIVATIVE_UNIT_OF_MEASURE_QTY: u32 = 1270;
/// DerivativeTimeUnit(1271).
pub const DERIVATIVE_TIME_UNIT: u32 = 1271;
/// DerivativeSecurityExchange(1272).
pub const DERIVATIVE_SECURITY_EXCHANGE: u32 = 1272;
/// DerivativePositionLimit(1273).
pub const DERIVATIVE_POSITION_LIMIT: u32 = 1273;
/// DerivativeNTPositionLimit(1274).
pub const DERIVATIVE_NT_POSITION_LIMIT: u32 = 1274;
/// DerivativeIssuer(1275).
pub const DERIVATIVE_ISSUER: u32 = 1275;
/// DerivativeIssueDate(1276).
pub const DERIVATIVE_ISSUE_DATE: u32 = 1276;
/// DerivativeEncodedIssuerLen(1277).
pub const DERIVATIVE_ENCODED_ISSUER_LEN: u32 = 1277;
/// DerivativeEncodedIssuer(1278).
pub const DERIVATIVE_ENCODED_ISSUER: u32 = 1278;
/// DerivativeSecurityDesc(1279).
pub const DERIVATIVE_SECURITY_DESC: u32 = 1279;
/// DerivativeEncodedSecurityDescLen(1280).
pub const DERIVATIVE_ENCODED_SECURITY_DESC_LEN: u32 = 1280;
/// DerivativeEncodedSecurityDesc(1281).
pub const DERIVATIVE_ENCODED_SECURITY_DESC: u32 = 1281;
/// DerivativeSecurityXMLLen(1282).
pub const DERIVATIVE_SECURITY_XML_LEN: u32 = 1282;
/// DerivativeSecurityXML(1283).
pub const DERIVATIVE_SECURITY_XML: u32 = 1283;
/// DerivativeSecurityXMLSchema(1284).
pub const DERIVATIVE_SECURITY_XML_SCHEMA: u32 = 1284;
/// DerivativeContractSettlMonth(1285).
pub const DERIVATIVE_CONTRACT_SETTL_MONTH: u32 = 1285;
/// NoDerivativeEvents(1286).
pub const NO_DERIVATIVE_EVENTS: u32 = 1286;
/// DerivativeEventType(1287).
pub const DERIVATIVE_EVENT_TYPE: u32 = 1287;
/// DerivativeEventDate(1288).
pub const DERIVATIVE_EVENT_DATE: u32 = 1288;
/// DerivativeEventTime(1289).
pub const DERIVATIVE_EVENT_TIME: u32 = 1289;
/// DerivativeEventPx(1290).
pub const DERIVATIVE_EVENT_PX: u32 = 1290;
/// DerivativeEventText(1291).
pub const DERIVATIVE_EVENT_TEXT: u32 = 1291;
/// NoDerivativeInstrumentParties(1292).
pub const NO_DERIVATIVE_INSTRUMENT_PARTIES: u32 = 1292;
/// DerivativeInstrumentPartyID(1293).
pub const DERIVATIVE_INSTRUMENT_PARTY_ID: u32 = 1293;
/// DerivativeInstrumentPartyIDSource(1294).
pub const DERIVATIVE_INSTRUMENT_PARTY_ID_SOURCE: u32 = 1294;
/// DerivativeInstrumentPartyRole(1295).
pub const DERIVATIVE_INSTRUMENT_PARTY_ROLE: u32 = 1295;
/// NoDerivativeInstrumentPartySubIDs(1296).
pub const NO_DERIVATIVE_INSTRUMENT_PARTY_SUB_IDS: u32 = 1296;
/// DerivativeInstrumentPartySubID(1297).
pub const DERIVATIVE_INSTRUMENT_PARTY_SUB_ID: u32 = 1297;
/// DerivativeInstrumentPartySubIDType(1298).
pub const DERIVATIVE_INSTRUMENT_PARTY_SUB_ID_TYPE: u32 = 1298;
/// DerivativeExerciseStyle(1299).
pub const DERIVATIVE_EXERCISE_STYLE: u32 = 1299;
/// MarketSegmentID(1300).
pub const MARKET_SEGMENT_ID: u32 = 1300;
/// MarketID(1301).
pub const MARKET_ID: u32 = 1301;
/// MaturityMonthYearIncrementUnits(1302).
pub const MATURITY_MONTH_YEAR_INCREMENT_UNITS: u32 = 1302;
/// MaturityMonthYearFormat(1303).
pub const MATURITY_MONTH_YEAR_FORMAT: u32 = 1303;
/// StrikeExerciseStyle(1304).
pub const STRIKE_EXERCISE_STYLE: u32 = 1304;
/// SecondaryPriceLimitType(1305).
pub const SECONDARY_PRICE_LIMIT_TYPE: u32 = 1305;
/// PriceLimitType(1306).
pub const PRICE_LIMIT_TYPE: u32 = 1306;
/// ExecInstValue(1308).
pub const EXEC_INST_VALUE: u32 = 1308;
/// NoTradingSessionRules(1309).
pub const NO_TRADING_SESSION_RULES: u32 = 1309;
/// NoMarketSegments(1310).
pub const NO_MARKET_SEGMENTS: u32 = 1310;
/// NoDerivativeInstrAttrib(1311).
pub const NO_DERIVATIVE_INSTR_ATTRIB: u32 = 1311;
/// NoNestedInstrAttrib(1312).
pub const NO_NESTED_INSTR_ATTRIB: u32 = 1312;
/// DerivativeInstrAttribType(1313).
pub const DERIVATIVE_INSTR_ATTRIB_TYPE: u32 = 1313;
/// DerivativeInstrAttribValue(1314).
pub const DERIVATIVE_INSTR_ATTRIB_VALUE: u32 = 1314;
/// DerivativePriceUnitOfMeasure(1315).
pub const DERIVATIVE_PRICE_UNIT_OF_MEASURE: u32 = 1315;
/// DerivativePriceUnitOfMeasureQty(1316).
pub const DERIVATIVE_PRICE_UNIT_OF_MEASURE_QTY: u32 = 1316;
/// DerivativeSettlMethod(1317).
pub const DERIVATIVE_SETTL_METHOD: u32 = 1317;
/// DerivativePriceQuoteMethod(1318).
pub const DERIVATIVE_PRICE_QUOTE_METHOD: u32 = 1318;
/// DerivativeValuationMethod(1319).
pub const DERIVATIVE_VALUATION_METHOD: u32 = 1319;
/// DerivativeListMethod(1320).
pub const DERIVATIVE_LIST_METHOD: u32 = 1320;
/// DerivativeCapPrice(1321).
pub const DERIVATIVE_CAP_PRICE: u32 = 1321;
/// DerivativeFloorPrice(1322).
pub const DERIVATIVE_FLOOR_PRICE: u32 = 1322;
/// DerivativePutOrCall(1323).
pub const DERIVATIVE_PUT_OR_CALL: u32 = 1323;
/// ListUpdateAction(1324).
pub const LIST_UPDATE_ACTION: u32 = 1324;
/// ParentMktSegmID(1325).
pub const PARENT_MKT_SEGM_ID: u32 = 1325;
/// TradingSessionDesc(1326).
pub const TRADING_SESSION_DESC: u32 = 1326;
/// TradSesUpdateAction(1327).
pub const TRAD_SES_UPDATE_ACTION: u32 = 1327;
/// RejectText(1328).
pub const REJECT_TEXT: u32 = 1328;
/// FeeMultiplier(1329).
pub const FEE_MULTIPLIER: u32 = 1329;
/// UnderlyingLegSymbol(1330).
pub const UNDERLYING_LEG_SYMBOL: u32 = 1330;
/// UnderlyingLegSymbolSfx(1331).
pub const UNDERLYING_LEG_SYMBOL_SFX: u32 = 1331;
/// UnderlyingLegSecurityID(1332).
pub const UNDERLYING_LEG_SECURITY_ID: u32 = 1332;
/// UnderlyingLegSecurityIDSource(1333).
pub const UNDERLYING_LEG_SECURITY_ID_SOURCE: u32 = 1333;
/// NoUnderlyingLegSecurityAltID(1334).
pub const NO_UNDERLYING_LEG_SECURITY_ALT_ID: u32 = 1334;
/// UnderlyingLegSecurityAltID(1335).
pub const UNDERLYING_LEG_SECURITY_ALT_ID: u32 = 1335;
/// UnderlyingLegSecurityAltIDSource(1336).
pub const UNDERLYING_LEG_SECURITY_ALT_ID_SOURCE: u32 = 1336;
/// UnderlyingLegSecurityType(1337).
pub const UNDERLYING_LEG_SECURITY_TYPE: u32 = 1337;
/// UnderlyingLegSecuritySubType(1338).
pub const UNDERLYING_LEG_SECURITY_SUB_TYPE: u32 = 1338;
/// UnderlyingLegMaturityMonthYear(1339).
pub const UNDERLYING_LEG_MATURITY_MONTH_YEAR: u32 = 1339;
/// UnderlyingLegStrikePrice(1340).
pub const UNDERLYING_LEG_STRIKE_PRICE: u32 = 1340;
/// UnderlyingLegSecurityExchange(1341).
pub const UNDERLYING_LEG_SECURITY_EXCHANGE: u32 = 1341;
/// NoOfLegUnderlyings(1342).
pub const NO_OF_LEG_UNDERLYINGS: u32 = 1342;
/// UnderlyingLegPutOrCall(1343).
pub const UNDERLYING_LEG_PUT_OR_CALL: u32 = 1343;
/// UnderlyingLegCFICode(1344).
pub const UNDERLYING_LEG_CFI_CODE: u32 = 1344;
/// UnderlyingLegMaturityDate(1345).
pub const UNDERLYING_LEG_MATURITY_DATE: u32 = 1345;
/// ApplReqID(1346).
pub const APPL_REQ_ID: u32 = 1346;
/// ApplReqType(1347).
pub const APPL_REQ_TYPE: u32 = 1347;
/// ApplResponseType(1348).
pub const APPL_RESPONSE_TYPE: u32 = 1348;
/// ApplTotalMessageCount(1349).
pub const APPL_TOTAL_MESSAGE_COUNT: u32 = 1349;
/// ApplLastSeqNum(1350).
pub const APPL_LAST_SEQ_NUM: u32 = 1350;
/// NoApplIDs(1351).
pub const NO_APPL_IDS: u32 = 1351;
/// ApplResendFlag(1352).
pub const APPL_RESEND_FLAG: u32 = 1352;
/// ApplResponseID(1353).
pub const APPL_RESPONSE_ID: u32 = 1353;
/// ApplResponseError(1354).
pub const APPL_RESPONSE_ERROR: u32 = 1354;
/// RefApplID(1355).
pub const REF_APPL_ID: u32 = 1355;
/// ApplReportID(1356).
pub const APPL_REPORT_ID: u32 = 1356;
/// RefApplLastSeqNum(1357).
pub const REF_APPL_LAST_SEQ_NUM: u32 = 1357;
/// LegPutOrCall(1358).
pub const LEG_PUT_OR_CALL: u32 = 1358;
/// TotNoFills(1361).
pub const TOT_NO_FILLS: u32 = 1361;
/// NoFills(1362).
pub const NO_FILLS: u32 = 1362;
/// FillExecID(1363).
pub const FILL_EXEC_ID: u32 = 1363;
/// FillPx(1364).
pub const FILL_PX: u32 = 1364;
/// FillQty(1365).
pub const FILL_QTY: u32 = 1365;
/// LegAllocID(1366).
pub const LEG_ALLOC_ID: u32 = 1366;
/// LegAllocSettlCurrency(1367).
pub const LEG_ALLOC_SETTL_CURRENCY: u32 = 1367;
/// TradSesEvent(1368).
pub const TRAD_SES_EVENT: u32 = 1368;
/// MassActionReportID(1369).
pub const MASS_ACTION_REPORT_ID: u32 = 1369;
/// NoNotAffectedOrders(1370).
pub const NO_NOT_AFFECTED_ORDERS: u32 = 1370;
/// NotAffectedOrderID(1371).
pub const NOT_AFFECTED_ORDER_ID: u32 = 1371;
/// NotAffOrigClOrdID(1372).
pub const NOT_AFF_ORIG_CL_ORD_ID: u32 = 1372;
/// MassActionType(1373).
pub const MASS_ACTION_TYPE: u32 = 1373;
/// MassActionScope(1374).
pub const MASS_ACTION_SCOPE: u32 = 1374;
/// MassActionResponse(1375).
pub const MASS_ACTION_RESPONSE: u32 = 1375;
/// MassActionRejectReason(1376).
pub const MASS_ACTION_REJECT_REASON: u32 = 1376;
/// MultilegModel(1377).
pub const MULTILEG_MODEL: u32 = 1377;
/// MultilegPriceMethod(1378).
pub const MULTILEG_PRICE_METHOD: u32 = 1378;
/// LegVolatility(1379).
pub const LEG_VOLATILITY: u32 = 1379;
/// DividendYield(1380).
pub const DIVIDEND_YIELD: u32 = 1380;
/// LegDividendYield(1381).
pub const LEG_DIVIDEND_YIELD: u32 = 1381;
/// CurrencyRatio(1382).
pub const CURRENCY_RATIO: u32 = 1382;
/// LegCurrencyRatio(1383).
pub const LEG_CURRENCY_RATIO: u32 = 1383;
/// LegExecInst(1384).
pub const LEG_EXEC_INST: u32 = 1384;
/// ContingencyType(1385).
pub const CONTINGENCY_TYPE: u32 = 1385;
/// ListRejectReason(1386).
pub const LIST_REJECT_REASON: u32 = 1386;
/// NoTrdRepIndicators(1387).
pub const NO_TRD_REP_INDICATORS: u32 = 1387;
/// TrdRepPartyRole(1388).
pub const TRD_REP_PARTY_ROLE: u32 = 1388;
/// TrdRepIndicator(1389).
pub const TRD_REP_INDICATOR: u32 = 1389;
/// TradePublishIndicator(1390).
pub const TRADE_PUBLISH_INDICATOR: u32 = 1390;
/// UnderlyingLegOptAttribute(1391).
pub const UNDERLYING_LEG_OPT_ATTRIBUTE: u32 = 1391;
/// UnderlyingLegSecurityDesc(1392).
pub const UNDERLYING_LEG_SECURITY_DESC: u32 = 1392;
/// MarketReqID(1393).
pub const MARKET_REQ_ID: u32 = 1393;
/// MarketReportID(1394).
pub const MARKET_REPORT_ID: u32 = 1394;
/// MarketUpdateAction(1395).
pub const MARKET_UPDATE_ACTION: u32 = 1395;
/// MarketSegmentDesc(1396).
pub const MARKET_SEGMENT_DESC: u32 = 1396;
/// EncodedMktSegmDescLen(1397).
pub const ENCODED_MKT_SEGM_DESC_LEN: u32 = 1397;
/// EncodedMktSegmDesc(1398).
pub const ENCODED_MKT_SEGM_DESC: u32 = 1398;
/// ApplNewSeqNum(1399).
pub const APPL_NEW_SEQ_NUM: u32 = 1399;
/// EncryptedPasswordMethod(1400).
pub const ENCRYPTED_PASSWORD_METHOD: u32 = 1400;
/// EncryptedPasswordLen(1401).
pub const ENCRYPTED_PASSWORD_LEN: u32 = 1401;
/// EncryptedPassword(1402).
pub const ENCRYPTED_PASSWORD: u32 = 1402;
/// EncryptedNewPasswordLen(1403).
pub const ENCRYPTED_NEW_PASSWORD_LEN: u32 = 1403;
/// EncryptedNewPassword(1404).
pub const ENCRYPTED_NEW_PASSWORD: u32 = 1404;
/// UnderlyingLegMaturityTime(1405).
pub const UNDERLYING_LEG_MATURITY_TIME: u32 = 1405;
/// RefApplExtID(1406).
pub const REF_APPL_EXT_ID: u32 = 1406;
/// DefaultApplExtID(1407).
pub const DEFAULT_APPL_EXT_ID: u32 = 1407;
/// DefaultCstmApplVerID(1408).
pub const DEFAULT_CSTM_APPL_VER_ID: u32 = 1408;
/// SessionStatus(1409).
pub const SESSION_STATUS: u32 = 1409;
/// DefaultVerIndicator(1410).
pub const DEFAULT_VER_INDICATOR: u32 = 1410;
/// Nested4PartySubIDType(1411).
pub const NESTED4_PARTY_SUB_ID_TYPE: u32 = 1411;
/// Nested4PartySubID(1412).
pub const NESTED4_PARTY_SUB_ID: u32 = 1412;
/// NoNested4PartySubIDs(1413).
pub const NO_NESTED4_PARTY_SUB_IDS: u32 = 1413;
/// NoNested4PartyIDs(1414).
pub const NO_NESTED4_PARTY_IDS: u32 = 1414;
/// Nested4PartyID(1415).
pub const NESTED4_PARTY_ID: u32 = 1415;
/// Nested4PartyIDSource(1416).
pub const NESTED4_PARTY_ID_SOURCE: u32 = 1416;
/// Nested4PartyRole(1417).
pub const NESTED4_PARTY_ROLE: u32 = 1417;
/// LegLastQty(1418).
pub const LEG_LAST_QTY: u32 = 1418;
/// UnderlyingExerciseStyle(1419).
pub const UNDERLYING_EXERCISE_STYLE: u32 = 1419;
/// LegExerciseStyle(1420).
pub const LEG_EXERCISE_STYLE: u32 = 1420;
/// LegPriceUnitOfMeasure(1421).
pub const LEG_PRICE_UNIT_OF_MEASURE: u32 = 1421;
/// LegPriceUnitOfMeasureQty(1422).
pub const LEG_PRICE_UNIT_OF_MEASURE_QTY: u32 = 1422;
/// UnderlyingUnitOfMeasureQty(1423).
pub const UNDERLYING_UNIT_OF_MEASURE_QTY: u32 = 1423;
/// UnderlyingPriceUnitOfMeasure(1424).
pub const UNDERLYING_PRICE_UNIT_OF_MEASURE: u32 = 1424;
/// UnderlyingPriceUnitOfMeasureQty(1425).
pub const UNDERLYING_PRICE_UNIT_OF_MEASURE_QTY: u32 = 1425;
/// ApplReportType(1426).
pub const APPL_REPORT_TYPE: u32 = 1426;
/// SideExecID(1427).
pub const SIDE_EXEC_ID: u32 = 1427;
/// OrderDelay(1428).
pub const ORDER_DELAY: u32 = 1428;
/// OrderDelayUnit(1429).
pub const ORDER_DELAY_UNIT: u32 = 1429;
/// VenueType(1430).
pub const VENUE_TYPE: u32 = 1430;
/// RefOrdIDReason(1431).
pub const REF_ORD_ID_REASON: u32 = 1431;
/// OrigCustOrderCapacity(1432).
pub const ORIG_CUST_ORDER_CAPACITY: u32 = 1432;
/// RefApplReqID(1433).
pub const REF_APPL_REQ_ID: u32 = 1433;
/// ModelType(1434).
pub const MODEL_TYPE: u32 = 1434;
/// ContractMultiplierUnit(1435).
pub const CONTRACT_MULTIPLIER_UNIT: u32 = 1435;
/// LegContractMultiplierUnit(1436).
pub const LEG_CONTRACT_MULTIPLIER_UNIT: u32 = 1436;
/// UnderlyingContractMultiplierUnit(1437).
pub const UNDERLYING_CONTRACT_MULTIPLIER_UNIT: u32 = 1437;
/// DerivativeContractMultiplierUnit(1438).
pub const DERIVATIVE_CONTRACT_MULTIPLIER_UNIT: u32 = 1438;
/// FlowScheduleType(1439).
pub const FLOW_SCHEDULE_TYPE: u32 = 1439;
/// LegFlowScheduleType(1440).
pub const LEG_FLOW_SCHEDULE_TYPE: u32 = 1440;
/// UnderlyingFlowScheduleType(1441).
pub const UNDERLYING_FLOW_SCHEDULE_TYPE: u32 = 1441;
/// DerivativeFlowScheduleType(1442).
pub const DERIVATIVE_FLOW_SCHEDULE_TYPE: u32 = 1442;
/// FillLiquidityInd(1443).
pub const FILL_LIQUIDITY_IND: u32 = 1443;
/// SideLiquidityInd(1444).
pub const SIDE_LIQUIDITY_IND: u32 = 1444;
/// NoRateSources(1445).
pub const NO_RATE_SOURCES: u32 = 1445;
/// RateSource(1446).
pub const RATE_SOURCE: u32 = 1446;
/// RateSourceType(1447).
pub const RATE_SOURCE_TYPE: u32 = 1447;
/// ReferencePage(1448).
pub const REFERENCE_PAGE: u32 = 1448;
/// RestructuringType(1449).
pub const RESTRUCTURING_TYPE: u32 = 1449;
/// Seniority(1450).
pub const SENIORITY: u32 = 1450;
/// NotionalPercentageOutstanding(1451).
pub const NOTIONAL_PERCENTAGE_OUTSTANDING: u32 = 1451;
/// OriginalNotionalPercentageOutstanding(1452).
pub const ORIGINAL_NOTIONAL_PERCENTAGE_OUTSTANDING: u32 = 1452;
/// UnderlyingRestructuringType(1453).
pub const UNDERLYING_RESTRUCTURING_TYPE: u32 = 1453;
/// UnderlyingSeniority(1454).
pub const UNDERLYING_SENIORITY: u32 = 1454;
/// UnderlyingNotionalPercentageOutstanding(1455).
pub const UNDERLYING_NOTIONAL_PERCENTAGE_OUTSTANDING: u32 = 1455;
/// UnderlyingOriginalNotionalPercentageOutstanding(1456).
pub const UNDERLYING_ORIGINAL_NOTIONAL_PERCENTAGE_OUTSTANDING: u32 = 1456;
/// AttachmentPoint(1457).
pub const ATTACHMENT_POINT: u32 = 1457;
/// DetachmentPoint(1458).
pub const DETACHMENT_POINT: u32 = 1458;
/// UnderlyingAttachmentPoint(1459).
pub const UNDERLYING_ATTACHMENT_POINT: u32 = 1459;
/// UnderlyingDetachmentPoint(1460).
pub const UNDERLYING_DETACHMENT_POINT: u32 = 1460;
/// NoTargetPartyIDs(1461).
pub const NO_TARGET_PARTY_IDS: u32 = 1461;
/// TargetPartyID(1462).
pub const TARGET_PARTY_ID: u32 = 1462;
/// TargetPartyIDSource(1463).
pub const TARGET_PARTY_ID_SOURCE: u32 = 1463;
/// TargetPartyRole(1464).
pub const TARGET_PARTY_ROLE: u32 = 1464;
/// SecurityListID(1465).
pub const SECURITY_LIST_ID: u32 = 1465;
/// SecurityListRefID(1466).
pub const SECURITY_LIST_REF_ID: u32 = 1466;
/// SecurityListDesc(1467).
pub const SECURITY_LIST_DESC: u32 = 1467;
/// EncodedSecurityListDescLen(1468).
pub const ENCODED_SECURITY_LIST_DESC_LEN: u32 = 1468;
/// EncodedSecurityListDesc(1469).
pub const ENCODED_SECURITY_LIST_DESC: u32 = 1469;
/// SecurityListType(1470).
pub const SECURITY_LIST_TYPE: u32 = 1470;
/// SecurityListTypeSource(1471).
pub const SECURITY_LIST_TYPE_SOURCE: u32 = 1471;
/// NewsID(1472).
pub const NEWS_ID: u32 = 1472;
/// NewsCategory(1473).
pub const NEWS_CATEGORY: u32 = 1473;
/// LanguageCode(1474).
pub const LANGUAGE_CODE: u32 = 1474;
/// NoNewsRefIDs(1475).
pub const NO_NEWS_REF_IDS: u32 = 1475;
/// NewsRefID(1476).
pub const NEWS_REF_ID: u32 = 1476;
/// NewsRefType(1477).
pub const NEWS_REF_TYPE: u32 = 1477;
/// StrikePriceDeterminationMethod(1478).
pub const STRIKE_PRICE_DETERMINATION_METHOD: u32 = 1478;
/// StrikePriceBoundaryMethod(1479).
pub const STRIKE_PRICE_BOUNDARY_METHOD: u32 = 1479;
/// StrikePriceBoundaryPrecision(1480).
pub const STRIKE_PRICE_BOUNDARY_PRECISION: u32 = 1480;
/// UnderlyingPriceDeterminationMethod(1481).
pub const UNDERLYING_PRICE_DETERMINATION_METHOD: u32 = 1481;
/// OptPayoutType(1482).
pub const OPT_PAYOUT_TYPE: u32 = 1482;
/// NoComplexEvents(1483).
pub const NO_COMPLEX_EVENTS: u32 = 1483;
/// ComplexEventType(1484).
pub const COMPLEX_EVENT_TYPE: u32 = 1484;
/// ComplexOptPayoutAmount(1485).
pub const COMPLEX_OPT_PAYOUT_AMOUNT: u32 = 1485;
/// ComplexEventPrice(1486).
pub const COMPLEX_EVENT_PRICE: u32 = 1486;
/// ComplexEventPriceBoundaryMethod(1487).
pub const COMPLEX_EVENT_PRICE_BOUNDARY_METHOD: u32 = 1487;
/// ComplexEventPriceBoundaryPrecision(1488).
pub const COMPLEX_EVENT_PRICE_BOUNDARY_PRECISION: u32 = 1488;
/// ComplexEventPriceTimeType(1489).
pub const COMPLEX_EVENT_PRICE_TIME_TYPE: u32 = 1489;
/// ComplexEventCondition(1490).
pub const COMPLEX_EVENT_CONDITION: u32 = 1490;
/// NoComplexEventDates(1491).
pub const NO_COMPLEX_EVENT_DATES: u32 = 1491;
/// ComplexEventStartDate(1492).
pub const COMPLEX_EVENT_START_DATE: u32 = 1492;
/// ComplexEventEndDate(1493).
pub const COMPLEX_EVENT_END_DATE: u32 = 1493;
/// NoComplexEventTimes(1494).
pub const NO_COMPLEX_EVENT_TIMES: u32 = 1494;
/// ComplexEventStartTime(1495).
pub const COMPLEX_EVENT_START_TIME: u32 = 1495;
/// ComplexEventEndTime(1496).
pub const COMPLEX_EVENT_END_TIME: u32 = 1496;
/// StreamAsgnReqID(1497).
pub const STREAM_ASGN_REQ_ID: u32 = 1497;
/// StreamAsgnReqType(1498).
pub const STREAM_ASGN_REQ_TYPE: u32 = 1498;
/// NoAsgnReqs(1499).
pub const NO_ASGN_REQS: u32 = 1499;
/// MDStreamID(1500).
pub const MD_STREAM_ID: u32 = 1500;
/// StreamAsgnRptID(1501).
pub const STREAM_ASGN_RPT_ID: u32 = 1501;
/// StreamAsgnRejReason(1502).
pub const STREAM_ASGN_REJ_REASON: u32 = 1502;
/// StreamAsgnAckType(1503).
pub const STREAM_ASGN_ACK_TYPE: u32 = 1503;
/// RelSymTransactTime(1504).
pub const REL_SYM_TRANSACT_TIME: u32 = 1504;
/// PartyDetailsListRequestID(1505).
pub const PARTY_DETAILS_LIST_REQUEST_ID: u32 = 1505;
/// SideTradeID(1506).
pub const SIDE_TRADE_ID: u32 = 1506;
/// SideOrigTradeID(1507).
pub const SIDE_ORIG_TRADE_ID: u32 = 1507;
/// NoRequestedPartyRoles(1508).
pub const NO_REQUESTED_PARTY_ROLES: u32 = 1508;
/// RequestedPartyRole(1509).
pub const REQUESTED_PARTY_ROLE: u32 = 1509;
/// PartyDetailsListReportID(1510).
pub const PARTY_DETAILS_LIST_REPORT_ID: u32 = 1510;
/// RequestResult(1511).
pub const REQUEST_RESULT: u32 = 1511;
/// TotNoParties(1512).
pub const TOT_NO_PARTIES: u32 = 1512;
/// DocumentationText(1513).
pub const DOCUMENTATION_TEXT: u32 = 1513;
/// NoPartyRelationships(1514).
pub const NO_PARTY_RELATIONSHIPS: u32 = 1514;
/// PartyRelationship(1515).
pub const PARTY_RELATIONSHIP: u32 = 1515;
/// NoPartyDetailAltID(1516).
pub const NO_PARTY_DETAIL_ALT_ID: u32 = 1516;
/// PartyDetailAltID(1517).
pub const PARTY_DETAIL_ALT_ID: u32 = 1517;
/// PartyDetailAltIDSource(1518).
pub const PARTY_DETAIL_ALT_ID_SOURCE: u32 = 1518;
/// NoPartyDetailAltSubIDs(1519).
pub const NO_PARTY_DETAIL_ALT_SUB_IDS: u32 = 1519;
/// PartyDetailAltSubID(1520).
pub const PARTY_DETAIL_ALT_SUB_ID: u32 = 1520;
/// PartyDetailAltSubIDType(1521).
pub const PARTY_DETAIL_ALT_SUB_ID_TYPE: u32 = 1521;
/// DifferentialPrice(1522).
pub const DIFFERENTIAL_PRICE: u32 = 1522;
/// TrdAckStatus(1523).
pub const TRD_ACK_STATUS: u32 = 1523;
/// PriceQuoteCurrency(1524).
pub const PRICE_QUOTE_CURRENCY: u32 = 1524;
/// EncodedDocumentationTextLen(1525).
pub const ENCODED_DOCUMENTATION_TEXT_LEN: u32 = 1525;
/// UnderlyingPriceQuoteCurrency(1526).
pub const UNDERLYING_PRICE_QUOTE_CURRENCY: u32 = 1526;
/// EncodedDocumentationText(1527).
pub const ENCODED_DOCUMENTATION_TEXT: u32 = 1527;
/// LegPriceQuoteCurrency(1528).
pub const LEG_PRICE_QUOTE_CURRENCY: u32 = 1528;
/// NoRiskLimitTypes(1529).
pub const NO_RISK_LIMIT_TYPES: u32 = 1529;
/// RiskLimitType(1530).
pub const RISK_LIMIT_TYPE: u32 = 1530;
/// RiskLimitAmount(1531).
pub const RISK_LIMIT_AMOUNT: u32 = 1531;
/// RiskLimitCurrency(1532).
pub const RISK_LIMIT_CURRENCY: u32 = 1532;
/// RiskLimitPlatform(1533).
pub const RISK_LIMIT_PLATFORM: u32 = 1533;
/// NoRiskInstrumentScopes(1534).
pub const NO_RISK_INSTRUMENT_SCOPES: u32 = 1534;
/// InstrumentScopeOperator(1535).
pub const INSTRUMENT_SCOPE_OPERATOR: u32 = 1535;
/// InstrumentScopeSymbol(1536).
pub const INSTRUMENT_SCOPE_SYMBOL: u32 = 1536;
/// InstrumentScopeSymbolSfx(1537).
pub const INSTRUMENT_SCOPE_SYMBOL_SFX: u32 = 1537;
/// InstrumentScopeSecurityID(1538).
pub const INSTRUMENT_SCOPE_SECURITY_ID: u32 = 1538;
/// InstrumentScopeSecurityIDSource(1539).
pub const INSTRUMENT_SCOPE_SECURITY_ID_SOURCE: u32 = 1539;
/// NoInstrumentScopeSecurityAltID(1540).
pub const NO_INSTRUMENT_SCOPE_SECURITY_ALT_ID: u32 = 1540;
/// InstrumentScopeSecurityAltID(1541).
pub const INSTRUMENT_SCOPE_SECURITY_ALT_ID: u32 = 1541;
/// InstrumentScopeSecurityAltIDSource(1542).
pub const INSTRUMENT_SCOPE_SECURITY_ALT_ID_SOURCE: u32 = 1542;
/// InstrumentScopeProduct(1543).
pub const INSTRUMENT_SCOPE_PRODUCT: u32 = 1543;
/// InstrumentScopeProductComplex(1544).
pub const INSTRUMENT_SCOPE_PRODUCT_COMPLEX: u32 = 1544;
/// InstrumentScopeSecurityGroup(1545).
pub const INSTRUMENT_SCOPE_SECURITY_GROUP: u32 = 1545;
/// InstrumentScopeCFICode(1546).
pub const INSTRUMENT_SCOPE_CFI_CODE: u32 = 1546;
/// InstrumentScopeSecurityType(1547).
pub const INSTRUMENT_SCOPE_SECURITY_TYPE: u32 = 1547;
/// InstrumentScopeSecuritySubType(1548).
pub const INSTRUMENT_SCOPE_SECURITY_SUB_TYPE: u32 = 1548;
/// InstrumentScopeMaturityMonthYear(1549).
pub const INSTRUMENT_SCOPE_MATURITY_MONTH_YEAR: u32 = 1549;
/// InstrumentScopeMaturityTime(1550).
pub const INSTRUMENT_SCOPE_MATURITY_TIME: u32 = 1550;
/// InstrumentScopeRestructuringType(1551).
pub const INSTRUMENT_SCOPE_RESTRUCTURING_TYPE: u32 = 1551;
/// InstrumentScopeSeniority(1552).
pub const INSTRUMENT_SCOPE_SENIORITY: u32 = 1552;
/// InstrumentScopePutOrCall(1553).
pub const INSTRUMENT_SCOPE_PUT_OR_CALL: u32 = 1553;
/// InstrumentScopeFlexibleIndicator(1554).
pub const INSTRUMENT_SCOPE_FLEXIBLE_INDICATOR: u32 = 1554;
/// InstrumentScopeCouponRate(1555).
pub const INSTRUMENT_SCOPE_COUPON_RATE: u32 = 1555;
/// InstrumentScopeSecurityDesc(1556).
pub const INSTRUMENT_SCOPE_SECURITY_DESC: u32 = 1556;
/// InstrumentScopeSettlType(1557).
pub const INSTRUMENT_SCOPE_SETTL_TYPE: u32 = 1557;
/// RiskInstrumentMultiplier(1558).
pub const RISK_INSTRUMENT_MULTIPLIER: u32 = 1558;
/// NoRiskWarningLevels(1559).
pub const NO_RISK_WARNING_LEVELS: u32 = 1559;
/// RiskWarningLevelPercent(1560).
pub const RISK_WARNING_LEVEL_PERCENT: u32 = 1560;
/// RiskWarningLevelName(1561).
pub const RISK_WARNING_LEVEL_NAME: u32 = 1561;
/// NoRelatedPartyDetailID(1562).
pub const NO_RELATED_PARTY_DETAIL_ID: u32 = 1562;
/// RelatedPartyDetailID(1563).
pub const RELATED_PARTY_DETAIL_ID: u32 = 1563;
/// RelatedPartyDetailIDSource(1564).
pub const RELATED_PARTY_DETAIL_ID_SOURCE: u32 = 1564;
/// RelatedPartyDetailRole(1565).
pub const RELATED_PARTY_DETAIL_ROLE: u32 = 1565;
/// NoRelatedPartyDetailSubIDs(1566).
pub const NO_RELATED_PARTY_DETAIL_SUB_IDS: u32 = 1566;
/// RelatedPartyDetailSubID(1567).
pub const RELATED_PARTY_DETAIL_SUB_ID: u32 = 1567;
/// RelatedPartyDetailSubIDType(1568).
pub const RELATED_PARTY_DETAIL_SUB_ID_TYPE: u32 = 1568;
/// NoRelatedPartyDetailAltID(1569).
pub const NO_RELATED_PARTY_DETAIL_ALT_ID: u32 = 1569;
/// RelatedPartyDetailAltID(1570).
pub const RELATED_PARTY_DETAIL_ALT_ID: u32 = 1570;
/// RelatedPartyDetailAltIDSource(1571).
pub const RELATED_PARTY_DETAIL_ALT_ID_SOURCE: u32 = 1571;
/// NoRelatedPartyDetailAltSubIDs(1572).
pub const NO_RELATED_PARTY_DETAIL_ALT_SUB_IDS: u32 = 1572;
/// RelatedPartyDetailAltSubID(1573).
pub const RELATED_PARTY_DETAIL_ALT_SUB_ID: u32 = 1573;
/// RelatedPartyDetailAltSubIDType(1574).
pub const RELATED_PARTY_DETAIL_ALT_SUB_ID_TYPE: u32 = 1574;
/// SwapSubClass(1575).
pub const SWAP_SUB_CLASS: u32 = 1575;
/// DerivativePriceQuoteCurrency(1576).
pub const DERIVATIVE_PRICE_QUOTE_CURRENCY: u32 = 1576;
/// SettlRateIndex(1577).
pub const SETTL_RATE_INDEX: u32 = 1577;
/// EncodedEventTextLen(1578).
pub const ENCODED_EVENT_TEXT_LEN: u32 = 1578;
/// EncodedEventText(1579).
pub const ENCODED_EVENT_TEXT: u32 = 1579;
/// SettlRateIndexLocation(1580).
pub const SETTL_RATE_INDEX_LOCATION: u32 = 1580;
/// OptionExpirationDesc(1581).
pub const OPTION_EXPIRATION_DESC: u32 = 1581;
/// NoSecurityClassifications(1582).
pub const NO_SECURITY_CLASSIFICATIONS: u32 = 1582;
/// SecurityClassificationReason(1583).
pub const SECURITY_CLASSIFICATION_REASON: u32 = 1583;
/// SecurityClassificationValue(1584).
pub const SECURITY_CLASSIFICATION_VALUE: u32 = 1584;
/// PosAmtReason(1585).
pub const POS_AMT_REASON: u32 = 1585;
/// NoLegPosAmt(1586).
pub const NO_LEG_POS_AMT: u32 = 1586;
/// LegPosAmt(1587).
pub const LEG_POS_AMT: u32 = 1587;
/// LegPosAmtType(1588).
pub const LEG_POS_AMT_TYPE: u32 = 1588;
/// LegPosCurrency(1589).
pub const LEG_POS_CURRENCY: u32 = 1589;
/// LegPosAmtReason(1590).
pub const LEG_POS_AMT_REASON: u32 = 1590;
/// LegQtyType(1591).
pub const LEG_QTY_TYPE: u32 = 1591;
/// DiscountFactor(1592).
pub const DISCOUNT_FACTOR: u32 = 1592;
/// ParentAllocID(1593).
pub const PARENT_ALLOC_ID: u32 = 1593;
/// LegSecurityGroup(1594).
pub const LEG_SECURITY_GROUP: u32 = 1594;
/// PositionContingentPrice(1595).
pub const POSITION_CONTINGENT_PRICE: u32 = 1595;
/// ClearingTradePrice(1596).
pub const CLEARING_TRADE_PRICE: u32 = 1596;
/// SideClearingTradePrice(1597).
pub const SIDE_CLEARING_TRADE_PRICE: u32 = 1597;
/// SideClearingTradePriceType(1598).
pub const SIDE_CLEARING_TRADE_PRICE_TYPE: u32 = 1598;
/// SidePriceDifferential(1599).
pub const SIDE_PRICE_DIFFERENTIAL: u32 = 1599;
/// FIXEngineName(1600).
pub const FIX_ENGINE_NAME: u32 = 1600;
/// FIXEngineVersion(1601).
pub const FIX_ENGINE_VERSION: u32 = 1601;
/// FIXEngineVendor(1602).
pub const FIX_ENGINE_VENDOR: u32 = 1602;
/// ApplicationSystemName(1603).
pub const APPLICATION_SYSTEM_NAME: u32 = 1603;
/// ApplicationSystemVersion(1604).
pub const APPLICATION_SYSTEM_VERSION: u32 = 1604;
/// ApplicationSystemVendor(1605).
pub const APPLICATION_SYSTEM_VENDOR: u32 = 1605;
/// NumOfSimpleInstruments(1606).
pub const NUM_OF_SIMPLE_INSTRUMENTS: u32 = 1606;
/// SecurityRejectReason(1607).
pub const SECURITY_REJECT_REASON: u32 = 1607;
/// InitialDisplayQty(1608).
pub const INITIAL_DISPLAY_QTY: u32 = 1608;
/// ThrottleStatus(1609).
pub const THROTTLE_STATUS: u32 = 1609;
/// NoThrottles(1610).
pub const NO_THROTTLES: u32 = 1610;
/// ThrottleAction(1611).
pub const THROTTLE_ACTION: u32 = 1611;
/// ThrottleType(1612).
pub const THROTTLE_TYPE: u32 = 1612;
/// ThrottleNoMsgs(1613).
pub const THROTTLE_NO_MSGS: u32 = 1613;
/// ThrottleTimeInterval(1614).
pub const THROTTLE_TIME_INTERVAL: u32 = 1614;
/// ThrottleTimeUnit(1615).
pub const THROTTLE_TIME_UNIT: u32 = 1615;
/// InstrumentScopeSecurityExchange(1616).
pub const INSTRUMENT_SCOPE_SECURITY_EXCHANGE: u32 = 1616;
/// StreamAsgnType(1617).
pub const STREAM_ASGN_TYPE: u32 = 1617;
/// NoThrottleMsgType(1618).
pub const NO_THROTTLE_MSG_TYPE: u32 = 1618;
/// ThrottleMsgType(1619).
pub const THROTTLE_MSG_TYPE: u32 = 1619;
/// InstrumentScopeEncodedSecurityDescLen(1620).
pub const INSTRUMENT_SCOPE_ENCODED_SECURITY_DESC_LEN: u32 = 1620;
/// InstrumentScopeEncodedSecurityDesc(1621).
pub const INSTRUMENT_SCOPE_ENCODED_SECURITY_DESC: u32 = 1621;
/// FillYieldType(1622).
pub const FILL_YIELD_TYPE: u32 = 1622;
/// FillYield(1623).
pub const FILL_YIELD: u32 = 1623;
/// NoMatchInst(1624).
pub const NO_MATCH_INST: u32 = 1624;
/// MatchInst(1625).
pub const MATCH_INST: u32 = 1625;
/// MatchAttribTagID(1626).
pub const MATCH_ATTRIB_TAG_ID: u32 = 1626;
/// MatchAttribValue(1627).
pub const MATCH_ATTRIB_VALUE: u32 = 1627;
/// TriggerScope(1628).
pub const TRIGGER_SCOPE: u32 = 1628;
/// ExposureDuration(1629).
pub const EXPOSURE_DURATION: u32 = 1629;
/// NoLimitAmts(1630).
pub const NO_LIMIT_AMTS: u32 = 1630;
/// LimitAmtType(1631).
pub const LIMIT_AMT_TYPE: u32 = 1631;
/// LastLimitAmt(1632).
pub const LAST_LIMIT_AMT: u32 = 1632;
/// LimitAmtRemaining(1633).
pub const LIMIT_AMT_REMAINING: u32 = 1633;
/// LimitAmtCurrency(1634).
pub const LIMIT_AMT_CURRENCY: u32 = 1634;
/// MarginReqmtInqID(1635).
pub const MARGIN_REQMT_INQ_ID: u32 = 1635;
/// NoMarginReqmtInqQualifier(1636).
pub const NO_MARGIN_REQMT_INQ_QUALIFIER: u32 = 1636;
/// MarginReqmtInqQualifier(1637).
pub const MARGIN_REQMT_INQ_QUALIFIER: u32 = 1637;
/// MarginReqmtRptType(1638).
pub const MARGIN_REQMT_RPT_TYPE: u32 = 1638;
/// MarginClass(1639).
pub const MARGIN_CLASS: u32 = 1639;
/// MarginReqmtInqStatus(1640).
pub const MARGIN_REQMT_INQ_STATUS: u32 = 1640;
/// MarginReqmtInqResult(1641).
pub const MARGIN_REQMT_INQ_RESULT: u32 = 1641;
/// MarginReqmtRptID(1642).
pub const MARGIN_REQMT_RPT_ID: u32 = 1642;
/// NoMarginAmt(1643).
pub const NO_MARGIN_AMT: u32 = 1643;
/// MarginAmtType(1644).
pub const MARGIN_AMT_TYPE: u32 = 1644;
/// MarginAmt(1645).
pub const MARGIN_AMT: u32 = 1645;
/// MarginAmtCcy(1646).
pub const MARGIN_AMT_CCY: u32 = 1646;
/// NoRelatedInstruments(1647).
pub const NO_RELATED_INSTRUMENTS: u32 = 1647;
/// RelatedInstrumentType(1648).
pub const RELATED_INSTRUMENT_TYPE: u32 = 1648;
/// RelatedSymbol(1649).
pub const RELATED_SYMBOL: u32 = 1649;
/// RelatedSecurityID(1650).
pub const RELATED_SECURITY_ID: u32 = 1650;
/// RelatedSecurityIDSource(1651).
pub const RELATED_SECURITY_ID_SOURCE: u32 = 1651;
/// RelatedSecurityType(1652).
pub const RELATED_SECURITY_TYPE: u32 = 1652;
/// RelatedMaturityMonthYear(1653).
pub const RELATED_MATURITY_MONTH_YEAR: u32 = 1653;
/// CoveredQty(1654).
pub const COVERED_QTY: u32 = 1654;
/// MarketMakerActivity(1655).
pub const MARKET_MAKER_ACTIVITY: u32 = 1655;
/// NoInstrumentScopes(1656).
pub const NO_INSTRUMENT_SCOPES: u32 = 1656;
/// NoRequestingPartyIDs(1657).
pub const NO_REQUESTING_PARTY_IDS: u32 = 1657;
/// RequestingPartyID(1658).
pub const REQUESTING_PARTY_ID: u32 = 1658;
/// RequestingPartyIDSource(1659).
pub const REQUESTING_PARTY_ID_SOURCE: u32 = 1659;
/// RequestingPartyRole(1660).
pub const REQUESTING_PARTY_ROLE: u32 = 1660;
/// NoRequestingPartySubIDs(1661).
pub const NO_REQUESTING_PARTY_SUB_IDS: u32 = 1661;
/// RequestingPartySubID(1662).
pub const REQUESTING_PARTY_SUB_ID: u32 = 1662;
/// RequestingPartySubIDType(1663).
pub const REQUESTING_PARTY_SUB_ID_TYPE: u32 = 1663;
/// EncodedRejectTextLen(1664).
pub const ENCODED_REJECT_TEXT_LEN: u32 = 1664;
/// EncodedRejectText(1665).
pub const ENCODED_REJECT_TEXT: u32 = 1665;
/// RiskLimitRequestID(1666).
pub const RISK_LIMIT_REQUEST_ID: u32 = 1666;
/// RiskLimitReportID(1667).
pub const RISK_LIMIT_REPORT_ID: u32 = 1667;
/// NoRequestedRiskLimitType(1668).
pub const NO_REQUESTED_RISK_LIMIT_TYPE: u32 = 1668;
/// NoRiskLimits(1669).
pub const NO_RISK_LIMITS: u32 = 1669;
/// RiskLimitID(1670).
pub const RISK_LIMIT_ID: u32 = 1670;
/// NoPartyDetails(1671).
pub const NO_PARTY_DETAILS: u32 = 1671;
/// PartyDetailStatus(1672).
pub const PARTY_DETAIL_STATUS: u32 = 1672;
/// MatchInstMarketID(1673).
pub const MATCH_INST_MARKET_ID: u32 = 1673;
/// PartyDetailRoleQualifier(1674).
pub const PARTY_DETAIL_ROLE_QUALIFIER: u32 = 1674;
/// RelatedPartyDetailRoleQualifier(1675).
pub const RELATED_PARTY_DETAIL_ROLE_QUALIFIER: u32 = 1675;
/// NoPartyUpdates(1676).
pub const NO_PARTY_UPDATES: u32 = 1676;
/// NoPartyRiskLimits(1677).
pub const NO_PARTY_RISK_LIMITS: u32 = 1677;
/// EncodedOptionExpirationDescLen(1678).
pub const ENCODED_OPTION_EXPIRATION_DESC_LEN: u32 = 1678;
/// SecurityMassTradingStatus(1679).
pub const SECURITY_MASS_TRADING_STATUS: u32 = 1679;
/// SecurityMassTradingEvent(1680).
pub const SECURITY_MASS_TRADING_EVENT: u32 = 1680;
/// MassHaltReason(1681).
pub const MASS_HALT_REASON: u32 = 1681;
/// MDSecurityTradingStatus(1682).
pub const MD_SECURITY_TRADING_STATUS: u32 = 1682;
/// MDSubFeedType(1683).
pub const MD_SUB_FEED_TYPE: u32 = 1683;
/// MDHaltReason(1684).
pub const MD_HALT_REASON: u32 = 1684;
/// ThrottleInst(1685).
pub const THROTTLE_INST: u32 = 1685;
/// ThrottleCountIndicator(1686).
pub const THROTTLE_COUNT_INDICATOR: u32 = 1686;
/// ShortSaleRestriction(1687).
pub const SHORT_SALE_RESTRICTION: u32 = 1687;
/// ShortSaleExemptionReason(1688).
pub const SHORT_SALE_EXEMPTION_REASON: u32 = 1688;
/// LegShortSaleExemptionReason(1689).
pub const LEG_SHORT_SALE_EXEMPTION_REASON: u32 = 1689;
/// SideShortSaleExemptionReason(1690).
pub const SIDE_SHORT_SALE_EXEMPTION_REASON: u32 = 1690;
/// PartyDetailID(1691).
pub const PARTY_DETAIL_ID: u32 = 1691;
/// PartyDetailIDSource(1692).
pub const PARTY_DETAIL_ID_SOURCE: u32 = 1692;
/// PartyDetailRole(1693).
pub const PARTY_DETAIL_ROLE: u32 = 1693;
/// NoPartyDetailSubIDs(1694).
pub const NO_PARTY_DETAIL_SUB_IDS: u32 = 1694;
/// PartyDetailSubID(1695).
pub const PARTY_DETAIL_SUB_ID: u32 = 1695;
/// PartyDetailSubIDType(1696).
pub const PARTY_DETAIL_SUB_ID_TYPE: u32 = 1696;
/// EncodedOptionExpirationDesc(1697).
pub const ENCODED_OPTION_EXPIRATION_DESC: u32 = 1697;
/// StrikeUnitOfMeasure(1698).
pub const STRIKE_UNIT_OF_MEASURE: u32 = 1698;
/// AccountSummaryReportID(1699).
pub const ACCOUNT_SUMMARY_REPORT_ID: u32 = 1699;
/// NoSettlementAmounts(1700).
pub const NO_SETTLEMENT_AMOUNTS: u32 = 1700;
/// SettlementAmount(1701).
pub const SETTLEMENT_AMOUNT: u32 = 1701;
/// SettlementAmountCurrency(1702).
pub const SETTLEMENT_AMOUNT_CURRENCY: u32 = 1702;
/// NoCollateralAmounts(1703).
pub const NO_COLLATERAL_AMOUNTS: u32 = 1703;
/// CurrentCollateralAmount(1704).
pub const CURRENT_COLLATERAL_AMOUNT: u32 = 1704;
/// CollateralCurrency(1705).
pub const COLLATERAL_CURRENCY: u32 = 1705;
/// CollateralType(1706).
pub const COLLATERAL_TYPE: u32 = 1706;
/// NoPayCollects(1707).
pub const NO_PAY_COLLECTS: u32 = 1707;
/// PayCollectType(1708).
pub const PAY_COLLECT_TYPE: u32 = 1708;
/// PayCollectCurrency(1709).
pub const PAY_COLLECT_CURRENCY: u32 = 1709;
/// PayAmount(1710).
pub const PAY_AMOUNT: u32 = 1710;
/// CollectAmount(1711).
pub const COLLECT_AMOUNT: u32 = 1711;
/// PayCollectMarketSegmentID(1712).
pub const PAY_COLLECT_MARKET_SEGMENT_ID: u32 = 1712;
/// PayCollectMarketID(1713).
pub const PAY_COLLECT_MARKET_ID: u32 = 1713;
/// MarginAmountMarketSegmentID(1714).
pub const MARGIN_AMOUNT_MARKET_SEGMENT_ID: u32 = 1714;
/// MarginAmountMarketID(1715).
pub const MARGIN_AMOUNT_MARKET_ID: u32 = 1715;
/// UnitOfMeasureCurrency(1716).
pub const UNIT_OF_MEASURE_CURRENCY: u32 = 1716;
/// PriceUnitOfMeasureCurrency(1717).
pub const PRICE_UNIT_OF_MEASURE_CURRENCY: u32 = 1717;
/// UnderlyingUnitOfMeasureCurrency(1718).
pub const UNDERLYING_UNIT_OF_MEASURE_CURRENCY: u32 = 1718;
/// UnderlyingPriceUnitOfMeasureCurrency(1719).
pub const UNDERLYING_PRICE_UNIT_OF_MEASURE_CURRENCY: u32 = 1719;
/// LegUnitOfMeasureCurrency(1720).
pub const LEG_UNIT_OF_MEASURE_CURRENCY: u32 = 1720;
/// LegPriceUnitOfMeasureCurrency(1721).
pub const LEG_PRICE_UNIT_OF_MEASURE_CURRENCY: u32 = 1721;
/// DerivativeUnitOfMeasureCurrency(1722).
pub const DERIVATIVE_UNIT_OF_MEASURE_CURRENCY: u32 = 1722;
/// DerivativePriceUnitOfMeasureCurrency(1723).
pub const DERIVATIVE_PRICE_UNIT_OF_MEASURE_CURRENCY: u32 = 1723;
/// OrderOrigination(1724).
pub const ORDER_ORIGINATION: u32 = 1724;
/// OriginatingDeptID(1725).
pub const ORIGINATING_DEPT_ID: u32 = 1725;
/// ReceivingDeptID(1726).
pub const RECEIVING_DEPT_ID: u32 = 1726;
/// InformationBarrierID(1727).
pub const INFORMATION_BARRIER_ID: u32 = 1727;
/// FirmGroupID(1728).
pub const FIRM_GROUP_ID: u32 = 1728;
/// FirmMnemonic(1729).
pub const FIRM_MNEMONIC: u32 = 1729;
/// AllocGroupID(1730).
pub const ALLOC_GROUP_ID: u32 = 1730;
/// AvgPxGroupID(1731).
pub const AVG_PX_GROUP_ID: u32 = 1731;
/// FirmAllocText(1732).
pub const FIRM_ALLOC_TEXT: u32 = 1732;
/// EncodedFirmAllocTextLen(1733).
pub const ENCODED_FIRM_ALLOC_TEXT_LEN: u32 = 1733;
/// EncodedFirmAllocText(1734).
pub const ENCODED_FIRM_ALLOC_TEXT: u32 = 1734;
/// AllocationRollupInstruction(1735).
pub const ALLOCATION_ROLLUP_INSTRUCTION: u32 = 1735;
/// AllocGroupQuantity(1736).
pub const ALLOC_GROUP_QUANTITY: u32 = 1736;
/// AllocGroupRemainingQuantity(1737).
pub const ALLOC_GROUP_REMAINING_QUANTITY: u32 = 1737;
/// AllocReversalStatus(1738).
pub const ALLOC_REVERSAL_STATUS: u32 = 1738;
/// ObligationType(1739).
pub const OBLIGATION_TYPE: u32 = 1739;
/// TradePriceNegotiationMethod(1740).
pub const TRADE_PRICE_NEGOTIATION_METHOD: u32 = 1740;
/// UpfrontPriceType(1741).
pub const UPFRONT_PRICE_TYPE: u32 = 1741;
/// UpfrontPrice(1742).
pub const UPFRONT_PRICE: u32 = 1742;
/// LastUpfrontPrice(1743).
pub const LAST_UPFRONT_PRICE: u32 = 1743;
/// ApplLevelRecoveryIndicator(1744).
pub const APPL_LEVEL_RECOVERY_INDICATOR: u32 = 1744;
/// BidMDEntryID(1745).
pub const BID_MD_ENTRY_ID: u32 = 1745;
/// OfferMDEntryID(1746).
pub const OFFER_MD_ENTRY_ID: u32 = 1746;
/// BidQuoteID(1747).
pub const BID_QUOTE_ID: u32 = 1747;
/// OfferQuoteID(1748).
pub const OFFER_QUOTE_ID: u32 = 1748;
/// TotalBidSize(1749).
pub const TOTAL_BID_SIZE: u32 = 1749;
/// TotalOfferSize(1750).
pub const TOTAL_OFFER_SIZE: u32 = 1750;
/// SecondaryQuoteID(1751).
pub const SECONDARY_QUOTE_ID: u32 = 1751;
/// CustodialLotID(1752).
pub const CUSTODIAL_LOT_ID: u32 = 1752;
/// VersusPurchaseDate(1753).
pub const VERSUS_PURCHASE_DATE: u32 = 1753;
/// VersusPurchasePrice(1754).
pub const VERSUS_PURCHASE_PRICE: u32 = 1754;
/// CurrentCostBasis(1755).
pub const CURRENT_COST_BASIS: u32 = 1755;
/// LegCustodialLotID(1756).
pub const LEG_CUSTODIAL_LOT_ID: u32 = 1756;
/// LegVersusPurchaseDate(1757).
pub const LEG_VERSUS_PURCHASE_DATE: u32 = 1757;
/// LegVersusPurchasePrice(1758).
pub const LEG_VERSUS_PURCHASE_PRICE: u32 = 1758;
/// LegCurrentCostBasis(1759).
pub const LEG_CURRENT_COST_BASIS: u32 = 1759;
/// RiskLimitRequestType(1760).
pub const RISK_LIMIT_REQUEST_TYPE: u32 = 1760;
/// RiskLimitRequestResult(1761).
pub const RISK_LIMIT_REQUEST_RESULT: u32 = 1761;
/// RiskLimitRequestStatus(1762).
pub const RISK_LIMIT_REQUEST_STATUS: u32 = 1762;
/// RiskLimitStatus(1763).
pub const RISK_LIMIT_STATUS: u32 = 1763;
/// RiskLimitResult(1764).
pub const RISK_LIMIT_RESULT: u32 = 1764;
/// RiskLimitUtilizationPercent(1765).
pub const RISK_LIMIT_UTILIZATION_PERCENT: u32 = 1765;
/// RiskLimitUtilizationAmount(1766).
pub const RISK_LIMIT_UTILIZATION_AMOUNT: u32 = 1766;
/// RiskLimitAction(1767).
pub const RISK_LIMIT_ACTION: u32 = 1767;
/// RiskWarningLevelAmount(1768).
pub const RISK_WARNING_LEVEL_AMOUNT: u32 = 1768;
/// RiskWarningLevelAction(1769).
pub const RISK_WARNING_LEVEL_ACTION: u32 = 1769;
/// EntitlementRequestID(1770).
pub const ENTITLEMENT_REQUEST_ID: u32 = 1770;
/// EntitlementReportID(1771).
pub const ENTITLEMENT_REPORT_ID: u32 = 1771;
/// NoPartyEntitlements(1772).
pub const NO_PARTY_ENTITLEMENTS: u32 = 1772;
/// NoEntitlements(1773).
pub const NO_ENTITLEMENTS: u32 = 1773;
/// EntitlementIndicator(1774).
pub const ENTITLEMENT_INDICATOR: u32 = 1774;
/// EntitlementType(1775).
pub const ENTITLEMENT_TYPE: u32 = 1775;
/// EntitlementID(1776).
pub const ENTITLEMENT_ID: u32 = 1776;
/// NoEntitlementAttrib(1777).
pub const NO_ENTITLEMENT_ATTRIB: u32 = 1777;
/// EntitlementAttribType(1778).
pub const ENTITLEMENT_ATTRIB_TYPE: u32 = 1778;
/// EntitlementAttribDatatype(1779).
pub const ENTITLEMENT_ATTRIB_DATATYPE: u32 = 1779;
/// EntitlementAttribValue(1780).
pub const ENTITLEMENT_ATTRIB_VALUE: u32 = 1780;
/// EntitlementAttribCurrency(1781).
pub const ENTITLEMENT_ATTRIB_CURRENCY: u32 = 1781;
/// EntitlementStartDate(1782).
pub const ENTITLEMENT_START_DATE: u32 = 1782;
/// EntitlementEndDate(1783).
pub const ENTITLEMENT_END_DATE: u32 = 1783;
/// EntitlementPlatform(1784).
pub const ENTITLEMENT_PLATFORM: u32 = 1784;
/// TradSesControl(1785).
pub const TRAD_SES_CONTROL: u32 = 1785;
/// TradeVolType(1786).
pub const TRADE_VOL_TYPE: u32 = 1786;
/// RefTickTableID(1787).
pub const REF_TICK_TABLE_ID: u32 = 1787;
/// LegID(1788).
pub const LEG_ID: u32 = 1788;
/// NoTargetMarketSegments(1789).
pub const NO_TARGET_MARKET_SEGMENTS: u32 = 1789;
/// TargetMarketSegmentID(1790).
pub const TARGET_MARKET_SEGMENT_ID: u32 = 1790;
/// NoAffectedMarketSegments(1791).
pub const NO_AFFECTED_MARKET_SEGMENTS: u32 = 1791;
/// AffectedMarketSegmentID(1792).
pub const AFFECTED_MARKET_SEGMENT_ID: u32 = 1792;
/// NoNotAffectedMarketSegments(1793).
pub const NO_NOT_AFFECTED_MARKET_SEGMENTS: u32 = 1793;
/// NotAffectedMarketSegmentID(1794).
pub const NOT_AFFECTED_MARKET_SEGMENT_ID: u32 = 1794;
/// NoOrderEvents(1795).
pub const NO_ORDER_EVENTS: u32 = 1795;
/// OrderEventType(1796).
pub const ORDER_EVENT_TYPE: u32 = 1796;
/// OrderEventExecID(1797).
pub const ORDER_EVENT_EXEC_ID: u32 = 1797;
/// OrderEventReason(1798).
pub const ORDER_EVENT_REASON: u32 = 1798;
/// OrderEventPx(1799).
pub const ORDER_EVENT_PX: u32 = 1799;
/// OrderEventQty(1800).
pub const ORDER_EVENT_QTY: u32 = 1800;
/// OrderEventLiquidityIndicator(1801).
pub const ORDER_EVENT_LIQUIDITY_INDICATOR: u32 = 1801;
/// OrderEventText(1802).
pub const ORDER_EVENT_TEXT: u32 = 1802;
/// AuctionType(1803).
pub const AUCTION_TYPE: u32 = 1803;
/// AuctionAllocationPct(1804).
pub const AUCTION_ALLOCATION_PCT: u32 = 1804;
/// AuctionInstruction(1805).
pub const AUCTION_INSTRUCTION: u32 = 1805;
/// RefClOrdID(1806).
pub const REF_CL_ORD_ID: u32 = 1806;
/// LockType(1807).
pub const LOCK_TYPE: u32 = 1807;
/// LockedQty(1808).
pub const LOCKED_QTY: u32 = 1808;
/// SecondaryLockedQty(1809).
pub const SECONDARY_LOCKED_QTY: u32 = 1809;
/// ReleaseInstruction(1810).
pub const RELEASE_INSTRUCTION: u32 = 1810;
/// ReleaseQty(1811).
pub const RELEASE_QTY: u32 = 1811;
/// NoDisclosureInstructions(1812).
pub const NO_DISCLOSURE_INSTRUCTIONS: u32 = 1812;
/// DisclosureType(1813).
pub const DISCLOSURE_TYPE: u32 = 1813;
/// DisclosureInstruction(1814).
pub const DISCLOSURE_INSTRUCTION: u32 = 1814;
/// TradingCapacity(1815).
pub const TRADING_CAPACITY: u32 = 1815;
/// ClearingAccountType(1816).
pub const CLEARING_ACCOUNT_TYPE: u32 = 1816;
/// LegClearingAccountType(1817).
pub const LEG_CLEARING_ACCOUNT_TYPE: u32 = 1817;
/// TargetPartyRoleQualifier(1818).
pub const TARGET_PARTY_ROLE_QUALIFIER: u32 = 1818;
/// RelatedHighPrice(1819).
pub const RELATED_HIGH_PRICE: u32 = 1819;
/// RelatedLowPrice(1820).
pub const RELATED_LOW_PRICE: u32 = 1820;
/// RelatedPriceSource(1821).
pub const RELATED_PRICE_SOURCE: u32 = 1821;
/// MinQtyMethod(1822).
pub const MIN_QTY_METHOD: u32 = 1822;
/// Triggered(1823).
pub const TRIGGERED: u32 = 1823;
/// AffectedOrigClOrdID(1824).
pub const AFFECTED_ORIG_CL_ORD_ID: u32 = 1824;
/// NotAffSecondaryOrderID(1825).
pub const NOT_AFF_SECONDARY_ORDER_ID: u32 = 1825;
/// EventTimePeriod(1826).
pub const EVENT_TIME_PERIOD: u32 = 1826;
/// EventTimeUnit(1827).
pub const EVENT_TIME_UNIT: u32 = 1827;
/// LastQtyVariance(1828).
pub const LAST_QTY_VARIANCE: u32 = 1828;
/// NoCrossLegs(1829).
pub const NO_CROSS_LEGS: u32 = 1829;
/// SettlPriceIncrement(1830).
pub const SETTL_PRICE_INCREMENT: u32 = 1830;
/// SettlPriceSecondaryIncrement(1831).
pub const SETTL_PRICE_SECONDARY_INCREMENT: u32 = 1831;
/// ClearedIndicator(1832).
pub const CLEARED_INDICATOR: u32 = 1832;
/// ContractRefPosType(1833).
pub const CONTRACT_REF_POS_TYPE: u32 = 1833;
/// PositionCapacity(1834).
pub const POSITION_CAPACITY: u32 = 1834;
/// PosQtyUnitOfMeasureCurrency(1835).
pub const POS_QTY_UNIT_OF_MEASURE_CURRENCY: u32 = 1835;
/// PosQtyUnitOfMeasure(1836).
pub const POS_QTY_UNIT_OF_MEASURE: u32 = 1836;
/// UnderlyingContractPriceRefMonth(1837).
pub const UNDERLYING_CONTRACT_PRICE_REF_MONTH: u32 = 1837;
/// NoTradePriceConditions(1838).
pub const NO_TRADE_PRICE_CONDITIONS: u32 = 1838;
/// TradePriceCondition(1839).
pub const TRADE_PRICE_CONDITION: u32 = 1839;
/// TradeAllocStatus(1840).
pub const TRADE_ALLOC_STATUS: u32 = 1840;
/// NoTradeQtys(1841).
pub const NO_TRADE_QTYS: u32 = 1841;
/// TradeQtyType(1842).
pub const TRADE_QTY_TYPE: u32 = 1842;
/// TradeQty(1843).
pub const TRADE_QTY: u32 = 1843;
/// NoTradeAllocAmts(1844).
pub const NO_TRADE_ALLOC_AMTS: u32 = 1844;
/// TradeAllocAmtType(1845).
pub const TRADE_ALLOC_AMT_TYPE: u32 = 1845;
/// TradeAllocAmt(1846).
pub const TRADE_ALLOC_AMT: u32 = 1846;
/// TradeAllocCurrency(1847).
pub const TRADE_ALLOC_CURRENCY: u32 = 1847;
/// TradeAllocGroupInstruction(1848).
pub const TRADE_ALLOC_GROUP_INSTRUCTION: u32 = 1848;
/// OffsetInstruction(1849).
pub const OFFSET_INSTRUCTION: u32 = 1849;
/// TradeAllocAmtReason(1850).
pub const TRADE_ALLOC_AMT_REASON: u32 = 1850;
/// StrategyLinkID(1851).
pub const STRATEGY_LINK_ID: u32 = 1851;
/// SideAvgPx(1852).
pub const SIDE_AVG_PX: u32 = 1852;
/// SideAvgPxIndicator(1853).
pub const SIDE_AVG_PX_INDICATOR: u32 = 1853;
/// SideAvgPxGroupID(1854).
pub const SIDE_AVG_PX_GROUP_ID: u32 = 1854;
/// NoRelatedTrades(1855).
pub const NO_RELATED_TRADES: u32 = 1855;
/// RelatedTradeID(1856).
pub const RELATED_TRADE_ID: u32 = 1856;
/// RelatedTradeIDSource(1857).
pub const RELATED_TRADE_ID_SOURCE: u32 = 1857;
/// RelatedTradeDate(1858).
pub const RELATED_TRADE_DATE: u32 = 1858;
/// RelatedTradeMarketID(1859).
pub const RELATED_TRADE_MARKET_ID: u32 = 1859;
/// RelatedTradeQuantity(1860).
pub const RELATED_TRADE_QUANTITY: u32 = 1860;
/// NoRelatedPositions(1861).
pub const NO_RELATED_POSITIONS: u32 = 1861;
/// RelatedPositionID(1862).
pub const RELATED_POSITION_ID: u32 = 1862;
/// RelatedPositionIDSource(1863).
pub const RELATED_POSITION_ID_SOURCE: u32 = 1863;
/// RelatedPositionDate(1864).
pub const RELATED_POSITION_DATE: u32 = 1864;
/// QuoteAckStatus(1865).
pub const QUOTE_ACK_STATUS: u32 = 1865;
/// StrikeIndex(1866).
pub const STRIKE_INDEX: u32 = 1866;
/// OfferID(1867).
pub const OFFER_ID: u32 = 1867;
/// NoValueChecks(1868).
pub const NO_VALUE_CHECKS: u32 = 1868;
/// ValueCheckType(1869).
pub const VALUE_CHECK_TYPE: u32 = 1869;
/// ValueCheckAction(1870).
pub const VALUE_CHECK_ACTION: u32 = 1870;
/// LegSecurityXMLLen(1871).
pub const LEG_SECURITY_XML_LEN: u32 = 1871;
/// LegSecurityXML(1872).
pub const LEG_SECURITY_XML: u32 = 1872;
/// LegSecurityXMLSchema(1873).
pub const LEG_SECURITY_XML_SCHEMA: u32 = 1873;
/// UnderlyingSecurityXMLLen(1874).
pub const UNDERLYING_SECURITY_XML_LEN: u32 = 1874;
/// UnderlyingSecurityXML(1875).
pub const UNDERLYING_SECURITY_XML: u32 = 1875;
/// UnderlyingSecurityXMLSchema(1876).
pub const UNDERLYING_SECURITY_XML_SCHEMA: u32 = 1876;
/// PartyDetailRequestResult(1877).
pub const PARTY_DETAIL_REQUEST_RESULT: u32 = 1877;
/// PartyDetailRequestStatus(1878).
pub const PARTY_DETAIL_REQUEST_STATUS: u32 = 1878;
/// PartyDetailDefinitionStatus(1879).
pub const PARTY_DETAIL_DEFINITION_STATUS: u32 = 1879;
/// PartyDetailDefinitionResult(1880).
pub const PARTY_DETAIL_DEFINITION_RESULT: u32 = 1880;
/// EntitlementRequestResult(1881).
pub const ENTITLEMENT_REQUEST_RESULT: u32 = 1881;
/// EntitlementRequestStatus(1882).
pub const ENTITLEMENT_REQUEST_STATUS: u32 = 1882;
/// EntitlementStatus(1883).
pub const ENTITLEMENT_STATUS: u32 = 1883;
/// EntitlementResult(1884).
pub const ENTITLEMENT_RESULT: u32 = 1884;
/// EntitlementRefID(1885).
pub const ENTITLEMENT_REF_ID: u32 = 1885;
/// SettlPriceUnitOfMeasure(1886).
pub const SETTL_PRICE_UNIT_OF_MEASURE: u32 = 1886;
/// SettlPriceUnitOfMeasureCurrency(1887).
pub const SETTL_PRICE_UNIT_OF_MEASURE_CURRENCY: u32 = 1887;
/// TradeMatchTimestamp(1888).
pub const TRADE_MATCH_TIMESTAMP: u32 = 1888;
/// NoInstrmtMatchSides(1889).
pub const NO_INSTRMT_MATCH_SIDES: u32 = 1889;
/// NoTrdMatchSides(1890).
pub const NO_TRD_MATCH_SIDES: u32 = 1890;
/// TrdMatchSubID(1891).
pub const TRD_MATCH_SUB_ID: u32 = 1891;
/// NoLegExecs(1892).
pub const NO_LEG_EXECS: u32 = 1892;
/// LegExecID(1893).
pub const LEG_EXEC_ID: u32 = 1893;
/// LegTradeID(1894).
pub const LEG_TRADE_ID: u32 = 1894;
/// LegTradeReportID(1895).
pub const LEG_TRADE_REPORT_ID: u32 = 1895;
/// TradeMatchAckStatus(1896).
pub const TRADE_MATCH_ACK_STATUS: u32 = 1896;
/// TradeMatchRejectReason(1897).
pub const TRADE_MATCH_REJECT_REASON: u32 = 1897;
/// SideMarketSegmentID(1898).
pub const SIDE_MARKET_SEGMENT_ID: u32 = 1898;
/// SideVenueType(1899).
pub const SIDE_VENUE_TYPE: u32 = 1899;
/// SideExecRefID(1900).
pub const SIDE_EXEC_REF_ID: u32 = 1900;
/// LegExecRefID(1901).
pub const LEG_EXEC_REF_ID: u32 = 1901;
/// HaircutIndicator(1902).
pub const HAIRCUT_INDICATOR: u32 = 1902;
/// RegulatoryTradeID(1903).
pub const REGULATORY_TRADE_ID: u32 = 1903;
/// RegulatoryTradeIDEvent(1904).
pub const REGULATORY_TRADE_ID_EVENT: u32 = 1904;
/// RegulatoryTradeIDSource(1905).
pub const REGULATORY_TRADE_ID_SOURCE: u32 = 1905;
/// RegulatoryTradeIDType(1906).
pub const REGULATORY_TRADE_ID_TYPE: u32 = 1906;
/// NoRegulatoryTradeIDs(1907).
pub const NO_REGULATORY_TRADE_IDS: u32 = 1907;
/// NoAllocRegulatoryTradeIDs(1908).
pub const NO_ALLOC_REGULATORY_TRADE_IDS: u32 = 1908;
/// AllocRegulatoryTradeID(1909).
pub const ALLOC_REGULATORY_TRADE_ID: u32 = 1909;
/// AllocRegulatoryTradeIDSource(1910).
pub const ALLOC_REGULATORY_TRADE_ID_SOURCE: u32 = 1910;
/// AllocRegulatoryTradeIDEvent(1911).
pub const ALLOC_REGULATORY_TRADE_ID_EVENT: u32 = 1911;
/// AllocRegulatoryTradeIDType(1912).
pub const ALLOC_REGULATORY_TRADE_ID_TYPE: u32 = 1912;
/// NumOfCompetitors(1913).
pub const NUM_OF_COMPETITORS: u32 = 1913;
/// ResponseTime(1914).
pub const RESPONSE_TIME: u32 = 1914;
/// QuoteDisplayTime(1915).
pub const QUOTE_DISPLAY_TIME: u32 = 1915;
/// ExposureDurationUnit(1916).
pub const EXPOSURE_DURATION_UNIT: u32 = 1916;
/// CoverPrice(1917).
pub const COVER_PRICE: u32 = 1917;
/// NoClearingAccountTypes(1918).
pub const NO_CLEARING_ACCOUNT_TYPES: u32 = 1918;
/// NoPriceMovements(1919).
pub const NO_PRICE_MOVEMENTS: u32 = 1919;
/// NoPriceMovementValues(1920).
pub const NO_PRICE_MOVEMENT_VALUES: u32 = 1920;
/// PriceMovementValue(1921).
pub const PRICE_MOVEMENT_VALUE: u32 = 1921;
/// PriceMovementPoint(1922).
pub const PRICE_MOVEMENT_POINT: u32 = 1922;
/// PriceMovementType(1923).
pub const PRICE_MOVEMENT_TYPE: u32 = 1923;
/// ClearingIntention(1924).
pub const CLEARING_INTENTION: u32 = 1924;
/// TradeClearingInstruction(1925).
pub const TRADE_CLEARING_INSTRUCTION: u32 = 1925;
/// BackloadedTradeIndicator(1926).
pub const BACKLOADED_TRADE_INDICATOR: u32 = 1926;
/// ConfirmationMethod(1927).
pub const CONFIRMATION_METHOD: u32 = 1927;
/// MandatoryClearingIndicator(1928).
pub const MANDATORY_CLEARING_INDICATOR: u32 = 1928;
/// MixedSwapIndicator(1929).
pub const MIXED_SWAP_INDICATOR: u32 = 1929;
/// OffMarketPriceIndicator(1930).
pub const OFF_MARKET_PRICE_INDICATOR: u32 = 1930;
/// VerificationMethod(1931).
pub const VERIFICATION_METHOD: u32 = 1931;
/// ClearingRequirementException(1932).
pub const CLEARING_REQUIREMENT_EXCEPTION: u32 = 1932;
/// IRSDirection(1933).
pub const IRS_DIRECTION: u32 = 1933;
/// RegulatoryReportType(1934).
pub const REGULATORY_REPORT_TYPE: u32 = 1934;
/// VoluntaryRegulatoryReport(1935).
pub const VOLUNTARY_REGULATORY_REPORT: u32 = 1935;
/// TradeCollateralization(1936).
pub const TRADE_COLLATERALIZATION: u32 = 1936;
/// TradeContinuation(1937).
pub const TRADE_CONTINUATION: u32 = 1937;
/// AssetClass(1938).
pub const ASSET_CLASS: u32 = 1938;
/// AssetSubClass(1939).
pub const ASSET_SUB_CLASS: u32 = 1939;
/// AssetType(1940).
pub const ASSET_TYPE: u32 = 1940;
/// SwapClass(1941).
pub const SWAP_CLASS: u32 = 1941;
/// NthToDefault(1942).
pub const NTH_TO_DEFAULT: u32 = 1942;
/// MthToDefault(1943).
pub const MTH_TO_DEFAULT: u32 = 1943;
/// SettledEntityMatrixSource(1944).
pub const SETTLED_ENTITY_MATRIX_SOURCE: u32 = 1944;
/// SettledEntityMatrixPublicationDate(1945).
pub const SETTLED_ENTITY_MATRIX_PUBLICATION_DATE: u32 = 1945;
/// CouponType(1946).
pub const COUPON_TYPE: u32 = 1946;
/// TotalIssuedAmount(1947).
pub const TOTAL_ISSUED_AMOUNT: u32 = 1947;
/// CouponFrequencyPeriod(1948).
pub const COUPON_FREQUENCY_PERIOD: u32 = 1948;
/// CouponFrequencyUnit(1949).
pub const COUPON_FREQUENCY_UNIT: u32 = 1949;
/// CouponDayCount(1950).
pub const COUPON_DAY_COUNT: u32 = 1950;
/// ConvertibleBondEquityID(1951).
pub const CONVERTIBLE_BOND_EQUITY_ID: u32 = 1951;
/// ConvertibleBondEquityIDSource(1952).
pub const CONVERTIBLE_BOND_EQUITY_ID_SOURCE: u32 = 1952;
/// ContractPriceRefMonth(1953).
pub const CONTRACT_PRICE_REF_MONTH: u32 = 1953;
/// LienSeniority(1954).
pub const LIEN_SENIORITY: u32 = 1954;
/// LoanFacility(1955).
pub const LOAN_FACILITY: u32 = 1955;
/// ReferenceEntityType(1956).
pub const REFERENCE_ENTITY_TYPE: u32 = 1956;
/// IndexSeries(1957).
pub const INDEX_SERIES: u32 = 1957;
/// IndexAnnexVersion(1958).
pub const INDEX_ANNEX_VERSION: u32 = 1958;
/// IndexAnnexDate(1959).
pub const INDEX_ANNEX_DATE: u32 = 1959;
/// IndexAnnexSource(1960).
pub const INDEX_ANNEX_SOURCE: u32 = 1960;
/// AgreementVersion(1961).
pub const AGREEMENT_VERSION: u32 = 1961;
/// MasterConfirmationDesc(1962).
pub const MASTER_CONFIRMATION_DESC: u32 = 1962;
/// MasterConfirmationDate(1963).
pub const MASTER_CONFIRMATION_DATE: u32 = 1963;
/// MasterConfirmationAnnexDesc(1964).
pub const MASTER_CONFIRMATION_ANNEX_DESC: u32 = 1964;
/// MasterConfirmationAnnexDate(1965).
pub const MASTER_CONFIRMATION_ANNEX_DATE: u32 = 1965;
/// BrokerConfirmationDesc(1966).
pub const BROKER_CONFIRMATION_DESC: u32 = 1966;
/// CreditSupportAgreementDesc(1967).
pub const CREDIT_SUPPORT_AGREEMENT_DESC: u32 = 1967;
/// CreditSupportAgreementDate(1968).
pub const CREDIT_SUPPORT_AGREEMENT_DATE: u32 = 1968;
/// CreditSupportAgreementID(1969).
pub const CREDIT_SUPPORT_AGREEMENT_ID: u32 = 1969;
/// GoverningLaw(1970).
pub const GOVERNING_LAW: u32 = 1970;
/// NoSideRegulatoryTradeIDs(1971).
pub const NO_SIDE_REGULATORY_TRADE_IDS: u32 = 1971;
/// SideRegulatoryTradeID(1972).
pub const SIDE_REGULATORY_TRADE_ID: u32 = 1972;
/// SideRegulatoryTradeIDSource(1973).
pub const SIDE_REGULATORY_TRADE_ID_SOURCE: u32 = 1973;
/// SideRegulatoryTradeIDEvent(1974).
pub const SIDE_REGULATORY_TRADE_ID_EVENT: u32 = 1974;
/// SideRegulatoryTradeIDType(1975).
pub const SIDE_REGULATORY_TRADE_ID_TYPE: u32 = 1975;
/// NoSecondaryAssetClasses(1976).
pub const NO_SECONDARY_ASSET_CLASSES: u32 = 1976;
/// SecondaryAssetClass(1977).
pub const SECONDARY_ASSET_CLASS: u32 = 1977;
/// SecondaryAssetSubClass(1978).
pub const SECONDARY_ASSET_SUB_CLASS: u32 = 1978;
/// SecondaryAssetType(1979).
pub const SECONDARY_ASSET_TYPE: u32 = 1979;
/// BlockTrdAllocIndicator(1980).
pub const BLOCK_TRD_ALLOC_INDICATOR: u32 = 1980;
/// NoUnderlyingEvents(1981).
pub const NO_UNDERLYING_EVENTS: u32 = 1981;
/// UnderlyingEventType(1982).
pub const UNDERLYING_EVENT_TYPE: u32 = 1982;
/// UnderlyingEventDate(1983).
pub const UNDERLYING_EVENT_DATE: u32 = 1983;
/// UnderlyingEventTime(1984).
pub const UNDERLYING_EVENT_TIME: u32 = 1984;
/// UnderlyingEventTimeUnit(1985).
pub const UNDERLYING_EVENT_TIME_UNIT: u32 = 1985;
/// UnderlyingEventTimePeriod(1986).
pub const UNDERLYING_EVENT_TIME_PERIOD: u32 = 1986;
/// UnderlyingEventPx(1987).
pub const UNDERLYING_EVENT_PX: u32 = 1987;
/// UnderlyingConstituentWeight(1988).
pub const UNDERLYING_CONSTITUENT_WEIGHT: u32 = 1988;
/// UnderlyingCouponType(1989).
pub const UNDERLYING_COUPON_TYPE: u32 = 1989;
/// UnderlyingTotalIssuedAmount(1990).
pub const UNDERLYING_TOTAL_ISSUED_AMOUNT: u32 = 1990;
/// UnderlyingCouponFrequencyPeriod(1991).
pub const UNDERLYING_COUPON_FREQUENCY_PERIOD: u32 = 1991;
/// UnderlyingCouponFrequencyUnit(1992).
pub const UNDERLYING_COUPON_FREQUENCY_UNIT: u32 = 1992;
/// UnderlyingCouponDayCount(1993).
pub const UNDERLYING_COUPON_DAY_COUNT: u32 = 1993;
/// UnderlyingObligationID(1994).
pub const UNDERLYING_OBLIGATION_ID: u32 = 1994;
/// UnderlyingObligationIDSource(1995).
pub const UNDERLYING_OBLIGATION_ID_SOURCE: u32 = 1995;
/// UnderlyingEquityID(1996).
pub const UNDERLYING_EQUITY_ID: u32 = 1996;
/// UnderlyingEquityIDSource(1997).
pub const UNDERLYING_EQUITY_ID_SOURCE: u32 = 1997;
/// UnderlyingLienSeniority(1998).
pub const UNDERLYING_LIEN_SENIORITY: u32 = 1998;
/// UnderlyingLoanFacility(1999).
pub const UNDERLYING_LOAN_FACILITY: u32 = 1999;
/// UnderlyingReferenceEntityType(2000).
pub const UNDERLYING_REFERENCE_ENTITY_TYPE: u32 = 2000;
/// StrikeIndexSpread(2001).
pub const STRIKE_INDEX_SPREAD: u32 = 2001;
/// ValuationSource(2002).
pub const VALUATION_SOURCE: u32 = 2002;
/// UnderlyingIndexSeries(2003).
pub const UNDERLYING_INDEX_SERIES: u32 = 2003;
/// UnderlyingIndexAnnexVersion(2004).
pub const UNDERLYING_INDEX_ANNEX_VERSION: u32 = 2004;
/// UnderlyingIndexAnnexDate(2005).
pub const UNDERLYING_INDEX_ANNEX_DATE: u32 = 2005;
/// UnderlyingIndexAnnexSource(2006).
pub const UNDERLYING_INDEX_ANNEX_SOURCE: u32 = 2006;
/// UnderlyingProductComplex(2007).
pub const UNDERLYING_PRODUCT_COMPLEX: u32 = 2007;
/// UnderlyingSecurityGroup(2008).
pub const UNDERLYING_SECURITY_GROUP: u32 = 2008;
/// UnderlyingSettleOnOpenFlag(2009).
pub const UNDERLYING_SETTLE_ON_OPEN_FLAG: u32 = 2009;
/// UnderlyingAssignmentMethod(2010).
pub const UNDERLYING_ASSIGNMENT_METHOD: u32 = 2010;
/// UnderlyingSecurityStatus(2011).
pub const UNDERLYING_SECURITY_STATUS: u32 = 2011;
/// UnderlyingObligationType(2012).
pub const UNDERLYING_OBLIGATION_TYPE: u32 = 2012;
/// UnderlyingAssetClass(2013).
pub const UNDERLYING_ASSET_CLASS: u32 = 2013;
/// UnderlyingAssetSubClass(2014).
pub const UNDERLYING_ASSET_SUB_CLASS: u32 = 2014;
/// UnderlyingAssetType(2015).
pub const UNDERLYING_ASSET_TYPE: u32 = 2015;
/// UnderlyingSwapClass(2016).
pub const UNDERLYING_SWAP_CLASS: u32 = 2016;
/// UnderlyingNthToDefault(2017).
pub const UNDERLYING_NTH_TO_DEFAULT: u32 = 2017;
/// UnderlyingMthToDefault(2018).
pub const UNDERLYING_MTH_TO_DEFAULT: u32 = 2018;
/// UnderlyingSettledEntityMatrixSource(2019).
pub const UNDERLYING_SETTLED_ENTITY_MATRIX_SOURCE: u32 = 2019;
/// UnderlyingSettledEntityMatrixPublicationDate(2020).
pub const UNDERLYING_SETTLED_ENTITY_MATRIX_PUBLICATION_DATE: u32 = 2020;
/// UnderlyingStrikeMultiplier(2021).
pub const UNDERLYING_STRIKE_MULTIPLIER: u32 = 2021;
/// UnderlyingStrikeValue(2022).
pub const UNDERLYING_STRIKE_VALUE: u32 = 2022;
/// UnderlyingStrikePriceDeterminationMethod(2023).
pub const UNDERLYING_STRIKE_PRICE_DETERMINATION_METHOD: u32 = 2023;
/// UnderlyingStrikePriceBoundaryMethod(2024).
pub const UNDERLYING_STRIKE_PRICE_BOUNDARY_METHOD: u32 = 2024;
/// UnderlyingStrikePriceBoundaryPrecision(2025).
pub const UNDERLYING_STRIKE_PRICE_BOUNDARY_PRECISION: u32 = 2025;
/// UnderlyingMinPriceIncrement(2026).
pub const UNDERLYING_MIN_PRICE_INCREMENT: u32 = 2026;
/// UnderlyingMinPriceIncrementAmount(2027).
pub const UNDERLYING_MIN_PRICE_INCREMENT_AMOUNT: u32 = 2027;
/// UnderlyingOptPayoutType(2028).
pub const UNDERLYING_OPT_PAYOUT_TYPE: u32 = 2028;
/// UnderlyingOptPayoutAmount(2029).
pub const UNDERLYING_OPT_PAYOUT_AMOUNT: u32 = 2029;
/// UnderlyingPriceQuoteMethod(2030).
pub const UNDERLYING_PRICE_QUOTE_METHOD: u32 = 2030;
/// UnderlyingValuationMethod(2031).
pub const UNDERLYING_VALUATION_METHOD: u32 = 2031;
/// UnderlyingListMethod(2032).
pub const UNDERLYING_LIST_METHOD: u32 = 2032;
/// UnderlyingCapPrice(2033).
pub const UNDERLYING_CAP_PRICE: u32 = 2033;
/// UnderlyingFloorPrice(2034).
pub const UNDERLYING_FLOOR_PRICE: u32 = 2034;
/// UnderlyingFlexibleIndicator(2035).
pub const UNDERLYING_FLEXIBLE_INDICATOR: u32 = 2035;
/// UnderlyingFlexProductEligibilityIndicator(2036).
pub const UNDERLYING_FLEX_PRODUCT_ELIGIBILITY_INDICATOR: u32 = 2036;
/// UnderlyingPositionLimit(2037).
pub const UNDERLYING_POSITION_LIMIT: u32 = 2037;
/// UnderlyingNTPositionLimit(2038).
pub const UNDERLYING_NT_POSITION_LIMIT: u32 = 2038;
/// UnderlyingPool(2039).
pub const UNDERLYING_POOL: u32 = 2039;
/// UnderlyingContractSettlMonth(2040).
pub const UNDERLYING_CONTRACT_SETTL_MONTH: u32 = 2040;
/// UnderlyingDatedDate(2041).
pub const UNDERLYING_DATED_DATE: u32 = 2041;
/// UnderlyingInterestAccrualDate(2042).
pub const UNDERLYING_INTEREST_ACCRUAL_DATE: u32 = 2042;
/// UnderlyingShortSaleRestriction(2043).
pub const UNDERLYING_SHORT_SALE_RESTRICTION: u32 = 2043;
/// UnderlyingRefTickTableID(2044).
pub const UNDERLYING_REF_TICK_TABLE_ID: u32 = 2044;
/// NoUnderlyingComplexEvents(2045).
pub const NO_UNDERLYING_COMPLEX_EVENTS: u32 = 2045;
/// UnderlyingComplexEventType(2046).
pub const UNDERLYING_COMPLEX_EVENT_TYPE: u32 = 2046;
/// UnderlyingComplexOptPayoutAmount(2047).
pub const UNDERLYING_COMPLEX_OPT_PAYOUT_AMOUNT: u32 = 2047;
/// UnderlyingComplexEventPrice(2048).
pub const UNDERLYING_COMPLEX_EVENT_PRICE: u32 = 2048;
/// UnderlyingComplexEventPriceBoundaryMethod(2049).
pub const UNDERLYING_COMPLEX_EVENT_PRICE_BOUNDARY_METHOD: u32 = 2049;
/// UnderlyingComplexEventPriceBoundaryPrecision(2050).
pub const UNDERLYING_COMPLEX_EVENT_PRICE_BOUNDARY_PRECISION: u32 = 2050;
/// UnderlyingComplexEventPriceTimeType(2051).
pub const UNDERLYING_COMPLEX_EVENT_PRICE_TIME_TYPE: u32 = 2051;
/// UnderlyingComplexEventCondition(2052).
pub const UNDERLYING_COMPLEX_EVENT_CONDITION: u32 = 2052;
/// NoUnderlyingComplexEventDates(2053).
pub const NO_UNDERLYING_COMPLEX_EVENT_DATES: u32 = 2053;
/// UnderlyingComplexEventStartDate(2054).
pub const UNDERLYING_COMPLEX_EVENT_START_DATE: u32 = 2054;
/// UnderlyingComplexEventEndDate(2055).
pub const UNDERLYING_COMPLEX_EVENT_END_DATE: u32 = 2055;
/// NoUnderlyingComplexEventTimes(2056).
pub const NO_UNDERLYING_COMPLEX_EVENT_TIMES: u32 = 2056;
/// UnderlyingComplexEventStartTime(2057).
pub const UNDERLYING_COMPLEX_EVENT_START_TIME: u32 = 2057;
/// UnderlyingComplexEventEndTime(2058).
pub const UNDERLYING_COMPLEX_EVENT_END_TIME: u32 = 2058;
/// NoLegEvents(2059).
pub const NO_LEG_EVENTS: u32 = 2059;
/// LegEventType(2060).
pub const LEG_EVENT_TYPE: u32 = 2060;
/// LegEventDate(2061).
pub const LEG_EVENT_DATE: u32 = 2061;
/// LegEventTime(2062).
pub const LEG_EVENT_TIME: u32 = 2062;
/// LegEventTimeUnit(2063).
pub const LEG_EVENT_TIME_UNIT: u32 = 2063;
/// LegEventTimePeriod(2064).
pub const LEG_EVENT_TIME_PERIOD: u32 = 2064;
/// LegEventPx(2065).
pub const LEG_EVENT_PX: u32 = 2065;
/// LegEventText(2066).
pub const LEG_EVENT_TEXT: u32 = 2066;
/// LegAssetClass(2067).
pub const LEG_ASSET_CLASS: u32 = 2067;
/// LegAssetSubClass(2068).
pub const LEG_ASSET_SUB_CLASS: u32 = 2068;
/// LegAssetType(2069).
pub const LEG_ASSET_TYPE: u32 = 2069;
/// LegSwapClass(2070).
pub const LEG_SWAP_CLASS: u32 = 2070;
/// UnderlyingEventText(2071).
pub const UNDERLYING_EVENT_TEXT: u32 = 2071;
/// EncodedUnderlyingEventTextLen(2072).
pub const ENCODED_UNDERLYING_EVENT_TEXT_LEN: u32 = 2072;
/// EncodedUnderlyingEventText(2073).
pub const ENCODED_UNDERLYING_EVENT_TEXT: u32 = 2073;
/// EncodedLegEventTextLen(2074).
pub const ENCODED_LEG_EVENT_TEXT_LEN: u32 = 2074;
/// EncodedLegEventText(2075).
pub const ENCODED_LEG_EVENT_TEXT: u32 = 2075;
/// NoLegSecondaryAssetClasses(2076).
pub const NO_LEG_SECONDARY_ASSET_CLASSES: u32 = 2076;
/// LegSecondaryAssetClass(2077).
pub const LEG_SECONDARY_ASSET_CLASS: u32 = 2077;
/// LegSecondaryAssetSubClass(2078).
pub const LEG_SECONDARY_ASSET_SUB_CLASS: u32 = 2078;
/// LegSecondaryAssetType(2079).
pub const LEG_SECONDARY_ASSET_TYPE: u32 = 2079;
/// NoUnderlyingSecondaryAssetClasses(2080).
pub const NO_UNDERLYING_SECONDARY_ASSET_CLASSES: u32 = 2080;
/// UnderlyingSecondaryAssetClass(2081).
pub const UNDERLYING_SECONDARY_ASSET_CLASS: u32 = 2081;
/// UnderlyingSecondaryAssetSubClass(2082).
pub const UNDERLYING_SECONDARY_ASSET_SUB_CLASS: u32 = 2082;
/// UnderlyingSecondaryAssetType(2083).
pub const UNDERLYING_SECONDARY_ASSET_TYPE: u32 = 2083;
/// PreviousClearingBusinessDate(2084).
pub const PREVIOUS_CLEARING_BUSINESS_DATE: u32 = 2084;
/// ValuationDate(2085).
pub const VALUATION_DATE: u32 = 2085;
/// ValuationTime(2086).
pub const VALUATION_TIME: u32 = 2086;
/// ValuationBusinessCenter(2087).
pub const VALUATION_BUSINESS_CENTER: u32 = 2087;
/// MarginAmtFXRate(2088).
pub const MARGIN_AMT_FX_RATE: u32 = 2088;
/// MarginAmtFXRateCalc(2089).
pub const MARGIN_AMT_FX_RATE_CALC: u32 = 2089;
/// CollateralFXRate(2090).
pub const COLLATERAL_FX_RATE: u32 = 2090;
/// CollateralFXRateCalc(2091).
pub const COLLATERAL_FX_RATE_CALC: u32 = 2091;
/// CollateralAmountMarketSegmentID(2092).
pub const COLLATERAL_AMOUNT_MARKET_SEGMENT_ID: u32 = 2092;
/// CollateralAmountMarketID(2093).
pub const COLLATERAL_AMOUNT_MARKET_ID: u32 = 2093;
/// PayCollectFXRate(2094).
pub const PAY_COLLECT_FX_RATE: u32 = 2094;
/// PayCollectFXRateCalc(2095).
pub const PAY_COLLECT_FX_RATE_CALC: u32 = 2095;
/// PosAmtStreamDesc(2096).
pub const POS_AMT_STREAM_DESC: u32 = 2096;
/// PositionFXRate(2097).
pub const POSITION_FX_RATE: u32 = 2097;
/// PositionFXRateCalc(2098).
pub const POSITION_FX_RATE_CALC: u32 = 2098;
/// PosAmtMarketSegmentID(2099).
pub const POS_AMT_MARKET_SEGMENT_ID: u32 = 2099;
/// PosAmtMarketID(2100).
pub const POS_AMT_MARKET_ID: u32 = 2100;
/// TerminatedIndicator(2101).
pub const TERMINATED_INDICATOR: u32 = 2101;
/// ShortMarkingExemptIndicator(2102).
pub const SHORT_MARKING_EXEMPT_INDICATOR: u32 = 2102;
/// RelatedRegulatoryTradeIDSource(2103).
pub const RELATED_REGULATORY_TRADE_ID_SOURCE: u32 = 2103;
/// NoAttachments(2104).
pub const NO_ATTACHMENTS: u32 = 2104;
/// AttachmentName(2105).
pub const ATTACHMENT_NAME: u32 = 2105;
/// AttachmentMediaType(2106).
pub const ATTACHMENT_MEDIA_TYPE: u32 = 2106;
/// AttachmentClassification(2107).
pub const ATTACHMENT_CLASSIFICATION: u32 = 2107;
/// AttachmentExternalURL(2108).
pub const ATTACHMENT_EXTERNAL_URL: u32 = 2108;
/// AttachmentEncodingType(2109).
pub const ATTACHMENT_ENCODING_TYPE: u32 = 2109;
/// UnencodedAttachmentLen(2110).
pub const UNENCODED_ATTACHMENT_LEN: u32 = 2110;
/// EncodedAttachmentLen(2111).
pub const ENCODED_ATTACHMENT_LEN: u32 = 2111;
/// EncodedAttachment(2112).
pub const ENCODED_ATTACHMENT: u32 = 2112;
/// NoAttachmentKeywords(2113).
pub const NO_ATTACHMENT_KEYWORDS: u32 = 2113;
/// AttachmentKeyword(2114).
pub const ATTACHMENT_KEYWORD: u32 = 2114;
/// NegotiationMethod(2115).
pub const NEGOTIATION_METHOD: u32 = 2115;
/// NextAuctionTime(2116).
pub const NEXT_AUCTION_TIME: u32 = 2116;
/// ComplexOptPayoutPaySide(2117).
pub const COMPLEX_OPT_PAYOUT_PAY_SIDE: u32 = 2117;
/// ComplexOptPayoutReceiveSide(2118).
pub const COMPLEX_OPT_PAYOUT_RECEIVE_SIDE: u32 = 2118;
/// ComplexOptPayoutUnderlier(2119).
pub const COMPLEX_OPT_PAYOUT_UNDERLIER: u32 = 2119;
/// ComplexOptPayoutPercentage(2120).
pub const COMPLEX_OPT_PAYOUT_PERCENTAGE: u32 = 2120;
/// ComplexOptPayoutTime(2121).
pub const COMPLEX_OPT_PAYOUT_TIME: u32 = 2121;
/// ComplexOptPayoutCurrency(2122).
pub const COMPLEX_OPT_PAYOUT_CURRENCY: u32 = 2122;
/// ComplexEventPricePercentage(2123).
pub const COMPLEX_EVENT_PRICE_PERCENTAGE: u32 = 2123;
/// ComplexEventCurrencyOne(2124).
pub const COMPLEX_EVENT_CURRENCY_ONE: u32 = 2124;
/// ComplexEventCurrencyTwo(2125).
pub const COMPLEX_EVENT_CURRENCY_TWO: u32 = 2125;
/// ComplexEventQuoteBasis(2126).
pub const COMPLEX_EVENT_QUOTE_BASIS: u32 = 2126;
/// ComplexEventFixedFXRate(2127).
pub const COMPLEX_EVENT_FIXED_FX_RATE: u32 = 2127;
/// ComplexEventDeterminationMethod(2128).
pub const COMPLEX_EVENT_DETERMINATION_METHOD: u32 = 2128;
/// ComplexEventCalculationAgent(2129).
pub const COMPLEX_EVENT_CALCULATION_AGENT: u32 = 2129;
/// ComplexEventStrikePrice(2130).
pub const COMPLEX_EVENT_STRIKE_PRICE: u32 = 2130;
/// ComplexEventStrikeFactor(2131).
pub const COMPLEX_EVENT_STRIKE_FACTOR: u32 = 2131;
/// ComplexEventStrikeNumberOfOptions(2132).
pub const COMPLEX_EVENT_STRIKE_NUMBER_OF_OPTIONS: u32 = 2132;
/// ComplexEventCreditEventsXIDRef(2133).
pub const COMPLEX_EVENT_CREDIT_EVENTS_X_ID_REF: u32 = 2133;
/// ComplexEventCreditEventNotifyingParty(2134).
pub const COMPLEX_EVENT_CREDIT_EVENT_NOTIFYING_PARTY: u32 = 2134;
/// ComplexEventCreditEventBusinessCenter(2135).
pub const COMPLEX_EVENT_CREDIT_EVENT_BUSINESS_CENTER: u32 = 2135;
/// ComplexEventCreditEventStandardSources(2136).
pub const COMPLEX_EVENT_CREDIT_EVENT_STANDARD_SOURCES: u32 = 2136;
/// ComplexEventCreditEventMinimumSources(2137).
pub const COMPLEX_EVENT_CREDIT_EVENT_MINIMUM_SOURCES: u32 = 2137;
/// ComplexEventXID(2138).
pub const COMPLEX_EVENT_X_ID: u32 = 2138;
/// ComplexEventXIDRef(2139).
pub const COMPLEX_EVENT_X_ID_REF: u32 = 2139;
/// ValuationReferenceModel(2140).
pub const VALUATION_REFERENCE_MODEL: u32 = 2140;
/// StrategyType(2141).
pub const STRATEGY_TYPE: u32 = 2141;
/// CommonPricingIndicator(2142).
pub const COMMON_PRICING_INDICATOR: u32 = 2142;
/// SettlDisruptionProvision(2143).
pub const SETTL_DISRUPTION_PROVISION: u32 = 2143;
/// InstrumentRoundingDirection(2144).
pub const INSTRUMENT_ROUNDING_DIRECTION: u32 = 2144;
/// InstrumentRoundingPrecision(2145).
pub const INSTRUMENT_ROUNDING_PRECISION: u32 = 2145;
/// LegSettleOnOpenFlag(2146).
pub const LEG_SETTLE_ON_OPEN_FLAG: u32 = 2146;
/// LegInstrmtAssignmentMethod(2147).
pub const LEG_INSTRMT_ASSIGNMENT_METHOD: u32 = 2147;
/// LegSecurityStatus(2148).
pub const LEG_SECURITY_STATUS: u32 = 2148;
/// LegRestructuringType(2149).
pub const LEG_RESTRUCTURING_TYPE: u32 = 2149;
/// LegSeniority(2150).
pub const LEG_SENIORITY: u32 = 2150;
/// LegNotionalPercentageOutstanding(2151).
pub const LEG_NOTIONAL_PERCENTAGE_OUTSTANDING: u32 = 2151;
/// LegOriginalNotionalPercentageOutstanding(2152).
pub const LEG_ORIGINAL_NOTIONAL_PERCENTAGE_OUTSTANDING: u32 = 2152;
/// LegAttachmentPoint(2153).
pub const LEG_ATTACHMENT_POINT: u32 = 2153;
/// LegDetachmentPoint(2154).
pub const LEG_DETACHMENT_POINT: u32 = 2154;
/// LegObligationType(2155).
pub const LEG_OBLIGATION_TYPE: u32 = 2155;
/// LegSwapSubClass(2156).
pub const LEG_SWAP_SUB_CLASS: u32 = 2156;
/// LegNthToDefault(2157).
pub const LEG_NTH_TO_DEFAULT: u32 = 2157;
/// LegMthToDefault(2158).
pub const LEG_MTH_TO_DEFAULT: u32 = 2158;
/// LegSettledEntityMatrixSource(2159).
pub const LEG_SETTLED_ENTITY_MATRIX_SOURCE: u32 = 2159;
/// LegSettledEntityMatrixPublicationDate(2160).
pub const LEG_SETTLED_ENTITY_MATRIX_PUBLICATION_DATE: u32 = 2160;
/// LegCouponType(2161).
pub const LEG_COUPON_TYPE: u32 = 2161;
/// LegTotalIssuedAmount(2162).
pub const LEG_TOTAL_ISSUED_AMOUNT: u32 = 2162;
/// LegCouponFrequencyPeriod(2163).
pub const LEG_COUPON_FREQUENCY_PERIOD: u32 = 2163;
/// LegCouponFrequencyUnit(2164).
pub const LEG_COUPON_FREQUENCY_UNIT: u32 = 2164;
/// LegCouponDayCount(2165).
pub const LEG_COUPON_DAY_COUNT: u32 = 2165;
/// LegConvertibleBondEquityID(2166).
pub const LEG_CONVERTIBLE_BOND_EQUITY_ID: u32 = 2166;
/// LegConvertibleBondEquityIDSource(2167).
pub const LEG_CONVERTIBLE_BOND_EQUITY_ID_SOURCE: u32 = 2167;
/// LegContractPriceRefMonth(2168).
pub const LEG_CONTRACT_PRICE_REF_MONTH: u32 = 2168;
/// LegLienSeniority(2169).
pub const LEG_LIEN_SENIORITY: u32 = 2169;
/// LegLoanFacility(2170).
pub const LEG_LOAN_FACILITY: u32 = 2170;
/// LegReferenceEntityType(2171).
pub const LEG_REFERENCE_ENTITY_TYPE: u32 = 2171;
/// LegIndexSeries(2172).
pub const LEG_INDEX_SERIES: u32 = 2172;
/// LegIndexAnnexVersion(2173).
pub const LEG_INDEX_ANNEX_VERSION: u32 = 2173;
/// LegIndexAnnexDate(2174).
pub const LEG_INDEX_ANNEX_DATE: u32 = 2174;
/// LegIndexAnnexSource(2175).
pub const LEG_INDEX_ANNEX_SOURCE: u32 = 2175;
/// LegSettlRateIndex(2176).
pub const LEG_SETTL_RATE_INDEX: u32 = 2176;
/// LegSettlRateIndexLocation(2177).
pub const LEG_SETTL_RATE_INDEX_LOCATION: u32 = 2177;
/// LegOptionExpirationDesc(2178).
pub const LEG_OPTION_EXPIRATION_DESC: u32 = 2178;
/// EncodedLegOptionExpirationDescLen(2179).
pub const ENCODED_LEG_OPTION_EXPIRATION_DESC_LEN: u32 = 2179;
/// EncodedLegOptionExpirationDesc(2180).
pub const ENCODED_LEG_OPTION_EXPIRATION_DESC: u32 = 2180;
/// LegStrikeMultiplier(2181).
pub const LEG_STRIKE_MULTIPLIER: u32 = 2181;
/// LegStrikeValue(2182).
pub const LEG_STRIKE_VALUE: u32 = 2182;
/// LegStrikeUnitOfMeasure(2183).
pub const LEG_STRIKE_UNIT_OF_MEASURE: u32 = 2183;
/// LegStrikeIndex(2184).
pub const LEG_STRIKE_INDEX: u32 = 2184;
/// LegStrikeIndexSpread(2185).
pub const LEG_STRIKE_INDEX_SPREAD: u32 = 2185;
/// LegStrikePriceDeterminationMethod(2186).
pub const LEG_STRIKE_PRICE_DETERMINATION_METHOD: u32 = 2186;
/// LegStrikePriceBoundaryMethod(2187).
pub const LEG_STRIKE_PRICE_BOUNDARY_METHOD: u32 = 2187;
/// LegStrikePriceBoundaryPrecision(2188).
pub const LEG_STRIKE_PRICE_BOUNDARY_PRECISION: u32 = 2188;
/// LegUnderlyingPriceDeterminationMethod(2189).
pub const LEG_UNDERLYING_PRICE_DETERMINATION_METHOD: u32 = 2189;
/// LegMinPriceIncrement(2190).
pub const LEG_MIN_PRICE_INCREMENT: u32 = 2190;
/// LegMinPriceIncrementAmount(2191).
pub const LEG_MIN_PRICE_INCREMENT_AMOUNT: u32 = 2191;
/// LegSettlMethod(2192).
pub const LEG_SETTL_METHOD: u32 = 2192;
/// LegOptPayoutType(2193).
pub const LEG_OPT_PAYOUT_TYPE: u32 = 2193;
/// LegOptPayoutAmount(2194).
pub const LEG_OPT_PAYOUT_AMOUNT: u32 = 2194;
/// LegPriceQuoteMethod(2195).
pub const LEG_PRICE_QUOTE_METHOD: u32 = 2195;
/// LegValuationMethod(2196).
pub const LEG_VALUATION_METHOD: u32 = 2196;
/// LegValuationSource(2197).
pub const LEG_VALUATION_SOURCE: u32 = 2197;
/// LegValuationReferenceModel(2198).
pub const LEG_VALUATION_REFERENCE_MODEL: u32 = 2198;
/// LegListMethod(2199).
pub const LEG_LIST_METHOD: u32 = 2199;
/// LegCapPrice(2200).
pub const LEG_CAP_PRICE: u32 = 2200;
/// LegFloorPrice(2201).
pub const LEG_FLOOR_PRICE: u32 = 2201;
/// LegFlexibleIndicator(2202).
pub const LEG_FLEXIBLE_INDICATOR: u32 = 2202;
/// LegFlexProductEligibilityIndicator(2203).
pub const LEG_FLEX_PRODUCT_ELIGIBILITY_INDICATOR: u32 = 2203;
/// LegComplexEventStartTime(2204).
pub const LEG_COMPLEX_EVENT_START_TIME: u32 = 2204;
/// LegPositionLimit(2205).
pub const LEG_POSITION_LIMIT: u32 = 2205;
/// LegNTPositionLimit(2206).
pub const LEG_NT_POSITION_LIMIT: u32 = 2206;
/// LegCPProgram(2207).
pub const LEG_CP_PROGRAM: u32 = 2207;
/// LegCPRegType(2208).
pub const LEG_CP_REG_TYPE: u32 = 2208;
/// LegShortSaleRestriction(2209).
pub const LEG_SHORT_SALE_RESTRICTION: u32 = 2209;
/// AssetGroup(2210).
pub const ASSET_GROUP: u32 = 2210;
/// LegStrategyType(2211).
pub const LEG_STRATEGY_TYPE: u32 = 2211;
/// LegCommonPricingIndicator(2212).
pub const LEG_COMMON_PRICING_INDICATOR: u32 = 2212;
/// LegSettlDisruptionProvision(2213).
pub const LEG_SETTL_DISRUPTION_PROVISION: u32 = 2213;
/// LegInstrumentRoundingDirection(2214).
pub const LEG_INSTRUMENT_ROUNDING_DIRECTION: u32 = 2214;
/// LegInstrumentRoundingPrecision(2215).
pub const LEG_INSTRUMENT_ROUNDING_PRECISION: u32 = 2215;
/// MiscFeeRate(2216).
pub const MISC_FEE_RATE: u32 = 2216;
/// MiscFeeAmountDue(2217).
pub const MISC_FEE_AMOUNT_DUE: u32 = 2217;
/// NoLegComplexEvents(2218).
pub const NO_LEG_COMPLEX_EVENTS: u32 = 2218;
/// LegComplexEventType(2219).
pub const LEG_COMPLEX_EVENT_TYPE: u32 = 2219;
/// LegComplexOptPayoutPaySide(2220).
pub const LEG_COMPLEX_OPT_PAYOUT_PAY_SIDE: u32 = 2220;
/// LegComplexOptPayoutReceiveSide(2221).
pub const LEG_COMPLEX_OPT_PAYOUT_RECEIVE_SIDE: u32 = 2221;
/// LegComplexOptPayoutUnderlier(2222).
pub const LEG_COMPLEX_OPT_PAYOUT_UNDERLIER: u32 = 2222;
/// LegComplexOptPayoutAmount(2223).
pub const LEG_COMPLEX_OPT_PAYOUT_AMOUNT: u32 = 2223;
/// LegComplexOptPayoutPercentage(2224).
pub const LEG_COMPLEX_OPT_PAYOUT_PERCENTAGE: u32 = 2224;
/// LegComplexOptPayoutTime(2225).
pub const LEG_COMPLEX_OPT_PAYOUT_TIME: u32 = 2225;
/// LegComplexOptPayoutCurrency(2226).
pub const LEG_COMPLEX_OPT_PAYOUT_CURRENCY: u32 = 2226;
/// LegComplexEventPrice(2227).
pub const LEG_COMPLEX_EVENT_PRICE: u32 = 2227;
/// LegComplexEventPricePercentage(2228).
pub const LEG_COMPLEX_EVENT_PRICE_PERCENTAGE: u32 = 2228;
/// LegComplexEventPriceBoundaryMethod(2229).
pub const LEG_COMPLEX_EVENT_PRICE_BOUNDARY_METHOD: u32 = 2229;
/// LegComplexEventPriceBoundaryPrecision(2230).
pub const LEG_COMPLEX_EVENT_PRICE_BOUNDARY_PRECISION: u32 = 2230;
/// LegComplexEventPriceTimeType(2231).
pub const LEG_COMPLEX_EVENT_PRICE_TIME_TYPE: u32 = 2231;
/// LegComplexEventCondition(2232).
pub const LEG_COMPLEX_EVENT_CONDITION: u32 = 2232;
/// LegComplexEventCurrencyOne(2233).
pub const LEG_COMPLEX_EVENT_CURRENCY_ONE: u32 = 2233;
/// LegComplexEventCurrencyTwo(2234).
pub const LEG_COMPLEX_EVENT_CURRENCY_TWO: u32 = 2234;
/// LegComplexEventQuoteBasis(2235).
pub const LEG_COMPLEX_EVENT_QUOTE_BASIS: u32 = 2235;
/// LegComplexEventFixedFXRate(2236).
pub const LEG_COMPLEX_EVENT_FIXED_FX_RATE: u32 = 2236;
/// LegComplexEventDeterminationMethod(2237).
pub const LEG_COMPLEX_EVENT_DETERMINATION_METHOD: u32 = 2237;
/// LegComplexEventCalculationAgent(2238).
pub const LEG_COMPLEX_EVENT_CALCULATION_AGENT: u32 = 2238;
/// LegComplexEventStrikePrice(2239).
pub const LEG_COMPLEX_EVENT_STRIKE_PRICE: u32 = 2239;
/// LegComplexEventStrikeFactor(2240).
pub const LEG_COMPLEX_EVENT_STRIKE_FACTOR: u32 = 2240;
/// LegComplexEventStrikeNumberOfOptions(2241).
pub const LEG_COMPLEX_EVENT_STRIKE_NUMBER_OF_OPTIONS: u32 = 2241;
/// LegComplexEventCreditEventsXIDRef(2242).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENTS_X_ID_REF: u32 = 2242;
/// LegComplexEventCreditEventNotifyingParty(2243).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_NOTIFYING_PARTY: u32 = 2243;
/// LegComplexEventCreditEventBusinessCenter(2244).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_BUSINESS_CENTER: u32 = 2244;
/// LegComplexEventCreditEventStandardSources(2245).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_STANDARD_SOURCES: u32 = 2245;
/// LegComplexEventCreditEventMinimumSources(2246).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_MINIMUM_SOURCES: u32 = 2246;
/// LegComplexEventEndTime(2247).
pub const LEG_COMPLEX_EVENT_END_TIME: u32 = 2247;
/// LegComplexEventXID(2248).
pub const LEG_COMPLEX_EVENT_X_ID: u32 = 2248;
/// LegComplexEventXIDRef(2249).
pub const LEG_COMPLEX_EVENT_X_ID_REF: u32 = 2249;
/// NoLegComplexEventDates(2250).
pub const NO_LEG_COMPLEX_EVENT_DATES: u32 = 2250;
/// LegComplexEventStartDate(2251).
pub const LEG_COMPLEX_EVENT_START_DATE: u32 = 2251;
/// LegComplexEventEndDate(2252).
pub const LEG_COMPLEX_EVENT_END_DATE: u32 = 2252;
/// NoLegComplexEventTimes(2253).
pub const NO_LEG_COMPLEX_EVENT_TIMES: u32 = 2253;
/// NoLegInstrumentParties(2254).
pub const NO_LEG_INSTRUMENT_PARTIES: u32 = 2254;
/// LegInstrumentPartyID(2255).
pub const LEG_INSTRUMENT_PARTY_ID: u32 = 2255;
/// LegInstrumentPartyIDSource(2256).
pub const LEG_INSTRUMENT_PARTY_ID_SOURCE: u32 = 2256;
/// LegInstrumentPartyRole(2257).
pub const LEG_INSTRUMENT_PARTY_ROLE: u32 = 2257;
/// NoLegInstrumentPartySubIDs(2258).
pub const NO_LEG_INSTRUMENT_PARTY_SUB_IDS: u32 = 2258;
/// LegInstrumentPartySubID(2259).
pub const LEG_INSTRUMENT_PARTY_SUB_ID: u32 = 2259;
/// LegInstrumentPartySubIDType(2260).
pub const LEG_INSTRUMENT_PARTY_SUB_ID_TYPE: u32 = 2260;
/// UnderlyingComplexOptPayoutPaySide(2261).
pub const UNDERLYING_COMPLEX_OPT_PAYOUT_PAY_SIDE: u32 = 2261;
/// UnderlyingComplexOptPayoutReceiveSide(2262).
pub const UNDERLYING_COMPLEX_OPT_PAYOUT_RECEIVE_SIDE: u32 = 2262;
/// UnderlyingComplexOptPayoutUnderlier(2263).
pub const UNDERLYING_COMPLEX_OPT_PAYOUT_UNDERLIER: u32 = 2263;
/// UnderlyingComplexOptPayoutPercentage(2264).
pub const UNDERLYING_COMPLEX_OPT_PAYOUT_PERCENTAGE: u32 = 2264;
/// UnderlyingComplexOptPayoutTime(2265).
pub const UNDERLYING_COMPLEX_OPT_PAYOUT_TIME: u32 = 2265;
/// UnderlyingComplexOptPayoutCurrency(2266).
pub const UNDERLYING_COMPLEX_OPT_PAYOUT_CURRENCY: u32 = 2266;
/// UnderlyingComplexEventPricePercentage(2267).
pub const UNDERLYING_COMPLEX_EVENT_PRICE_PERCENTAGE: u32 = 2267;
/// UnderlyingComplexEventCurrencyOne(2268).
pub const UNDERLYING_COMPLEX_EVENT_CURRENCY_ONE: u32 = 2268;
/// UnderlyingComplexEventCurrencyTwo(2269).
pub const UNDERLYING_COMPLEX_EVENT_CURRENCY_TWO: u32 = 2269;
/// UnderlyingComplexEventQuoteBasis(2270).
pub const UNDERLYING_COMPLEX_EVENT_QUOTE_BASIS: u32 = 2270;
/// UnderlyingComplexEventFixedFXRate(2271).
pub const UNDERLYING_COMPLEX_EVENT_FIXED_FX_RATE: u32 = 2271;
/// UnderlyingComplexEventDeterminationMethod(2272).
pub const UNDERLYING_COMPLEX_EVENT_DETERMINATION_METHOD: u32 = 2272;
/// UnderlyingComplexEventCalculationAgent(2273).
pub const UNDERLYING_COMPLEX_EVENT_CALCULATION_AGENT: u32 = 2273;
/// UnderlyingComplexEventStrikePrice(2274).
pub const UNDERLYING_COMPLEX_EVENT_STRIKE_PRICE: u32 = 2274;
/// UnderlyingComplexEventStrikeFactor(2275).
pub const UNDERLYING_COMPLEX_EVENT_STRIKE_FACTOR: u32 = 2275;
/// UnderlyingComplexEventStrikeNumberOfOptions(2276).
pub const UNDERLYING_COMPLEX_EVENT_STRIKE_NUMBER_OF_OPTIONS: u32 = 2276;
/// UnderlyingComplexEventCreditEventsXIDRef(2277).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENTS_X_ID_REF: u32 = 2277;
/// UnderlyingComplexEventCreditEventNotifyingParty(2278).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_NOTIFYING_PARTY: u32 = 2278;
/// UnderlyingComplexEventCreditEventBusinessCenter(2279).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_BUSINESS_CENTER: u32 = 2279;
/// UnderlyingComplexEventCreditEventStandardSources(2280).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_STANDARD_SOURCES: u32 = 2280;
/// UnderlyingComplexEventCreditEventMinimumSources(2281).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_MINIMUM_SOURCES: u32 = 2281;
/// UnderlyingComplexEventXID(2282).
pub const UNDERLYING_COMPLEX_EVENT_X_ID: u32 = 2282;
/// UnderlyingComplexEventXIDRef(2283).
pub const UNDERLYING_COMPLEX_EVENT_X_ID_REF: u32 = 2283;
/// UnderlyingSettlRateIndex(2284).
pub const UNDERLYING_SETTL_RATE_INDEX: u32 = 2284;
/// UnderlyingSettlRateIndexLocation(2285).
pub const UNDERLYING_SETTL_RATE_INDEX_LOCATION: u32 = 2285;
/// UnderlyingOptionExpirationDesc(2286).
pub const UNDERLYING_OPTION_EXPIRATION_DESC: u32 = 2286;
/// EncodedUnderlyingOptionExpirationDescLen(2287).
pub const ENCODED_UNDERLYING_OPTION_EXPIRATION_DESC_LEN: u32 = 2287;
/// EncodedUnderlyingOptionExpirationDesc(2288).
pub const ENCODED_UNDERLYING_OPTION_EXPIRATION_DESC: u32 = 2288;
/// UnderlyingSwapSubClass(2289).
pub const UNDERLYING_SWAP_SUB_CLASS: u32 = 2289;
/// UnderlyingStrikeUnitOfMeasure(2290).
pub const UNDERLYING_STRIKE_UNIT_OF_MEASURE: u32 = 2290;
/// UnderlyingStrikeIndex(2291).
pub const UNDERLYING_STRIKE_INDEX: u32 = 2291;
/// UnderlyingStrikeIndexSpread(2292).
pub const UNDERLYING_STRIKE_INDEX_SPREAD: u32 = 2292;
/// UnderlyingValuationSource(2293).
pub const UNDERLYING_VALUATION_SOURCE: u32 = 2293;
/// UnderlyingValuationReferenceModel(2294).
pub const UNDERLYING_VALUATION_REFERENCE_MODEL: u32 = 2294;
/// UnderlyingStrategyType(2295).
pub const UNDERLYING_STRATEGY_TYPE: u32 = 2295;
/// UnderlyingCommonPricingIndicator(2296).
pub const UNDERLYING_COMMON_PRICING_INDICATOR: u32 = 2296;
/// UnderlyingSettlDisruptionProvision(2297).
pub const UNDERLYING_SETTL_DISRUPTION_PROVISION: u32 = 2297;
/// UnderlyingInstrumentRoundingDirection(2298).
pub const UNDERLYING_INSTRUMENT_ROUNDING_DIRECTION: u32 = 2298;
/// UnderlyingInstrumentRoundingPrecision(2299).
pub const UNDERLYING_INSTRUMENT_ROUNDING_PRECISION: u32 = 2299;
/// AllocGrossTradeAmt(2300).
pub const ALLOC_GROSS_TRADE_AMT: u32 = 2300;
/// LastQtyChanged(2301).
pub const LAST_QTY_CHANGED: u32 = 2301;
/// TradeVersion(2302).
pub const TRADE_VERSION: u32 = 2302;
/// HistoricalReportIndicator(2303).
pub const HISTORICAL_REPORT_INDICATOR: u32 = 2303;
/// NoAssetAttributes(2304).
pub const NO_ASSET_ATTRIBUTES: u32 = 2304;
/// AssetAttributeType(2305).
pub const ASSET_ATTRIBUTE_TYPE: u32 = 2305;
/// AssetAttributeValue(2306).
pub const ASSET_ATTRIBUTE_VALUE: u32 = 2306;
/// AssetAttributeLimit(2307).
pub const ASSET_ATTRIBUTE_LIMIT: u32 = 2307;
/// NoLegAssetAttributes(2308).
pub const NO_LEG_ASSET_ATTRIBUTES: u32 = 2308;
/// LegAssetAttributeType(2309).
pub const LEG_ASSET_ATTRIBUTE_TYPE: u32 = 2309;
/// LegAssetAttributeValue(2310).
pub const LEG_ASSET_ATTRIBUTE_VALUE: u32 = 2310;
/// LegAssetAttributeLimit(2311).
pub const LEG_ASSET_ATTRIBUTE_LIMIT: u32 = 2311;
/// NoUnderlyingAssetAttributes(2312).
pub const NO_UNDERLYING_ASSET_ATTRIBUTES: u32 = 2312;
/// UnderlyingAssetAttributeType(2313).
pub const UNDERLYING_ASSET_ATTRIBUTE_TYPE: u32 = 2313;
/// UnderlyingAssetAttributeValue(2314).
pub const UNDERLYING_ASSET_ATTRIBUTE_VALUE: u32 = 2314;
/// UnderlyingAssetAttributeLimit(2315).
pub const UNDERLYING_ASSET_ATTRIBUTE_LIMIT: u32 = 2315;
/// RiskLimitReportStatus(2316).
pub const RISK_LIMIT_REPORT_STATUS: u32 = 2316;
/// RiskLimitReportRejectReason(2317).
pub const RISK_LIMIT_REPORT_REJECT_REASON: u32 = 2317;
/// RiskLimitCheckRequestID(2318).
pub const RISK_LIMIT_CHECK_REQUEST_ID: u32 = 2318;
/// RiskLimitCheckID(2319).
pub const RISK_LIMIT_CHECK_ID: u32 = 2319;
/// RiskLimitCheckTransType(2320).
pub const RISK_LIMIT_CHECK_TRANS_TYPE: u32 = 2320;
/// RiskLimitCheckType(2321).
pub const RISK_LIMIT_CHECK_TYPE: u32 = 2321;
/// RiskLimitCheckRequestRefID(2322).
pub const RISK_LIMIT_CHECK_REQUEST_REF_ID: u32 = 2322;
/// RiskLimitCheckRequestType(2323).
pub const RISK_LIMIT_CHECK_REQUEST_TYPE: u32 = 2323;
/// RiskLimitCheckAmount(2324).
pub const RISK_LIMIT_CHECK_AMOUNT: u32 = 2324;
/// RiskLimitCheckRequestStatus(2325).
pub const RISK_LIMIT_CHECK_REQUEST_STATUS: u32 = 2325;
/// RiskLimitCheckRequestResult(2326).
pub const RISK_LIMIT_CHECK_REQUEST_RESULT: u32 = 2326;
/// RiskLimitApprovedAmount(2327).
pub const RISK_LIMIT_APPROVED_AMOUNT: u32 = 2327;
/// PartyActionRequestID(2328).
pub const PARTY_ACTION_REQUEST_ID: u32 = 2328;
/// PartyActionType(2329).
pub const PARTY_ACTION_TYPE: u32 = 2329;
/// ApplTestMessageIndicator(2330).
pub const APPL_TEST_MESSAGE_INDICATOR: u32 = 2330;
/// PartyActionReportID(2331).
pub const PARTY_ACTION_REPORT_ID: u32 = 2331;
/// PartyActionResponse(2332).
pub const PARTY_ACTION_RESPONSE: u32 = 2332;
/// PartyActionRejectReason(2333).
pub const PARTY_ACTION_REJECT_REASON: u32 = 2333;
/// RefRiskLimitCheckID(2334).
pub const REF_RISK_LIMIT_CHECK_ID: u32 = 2334;
/// RefRiskLimitCheckIDType(2335).
pub const REF_RISK_LIMIT_CHECK_ID_TYPE: u32 = 2335;
/// RiskLimitVelocityPeriod(2336).
pub const RISK_LIMIT_VELOCITY_PERIOD: u32 = 2336;
/// RiskLimitVelocityUnit(2337).
pub const RISK_LIMIT_VELOCITY_UNIT: u32 = 2337;
/// RequestingPartyRoleQualifier(2338).
pub const REQUESTING_PARTY_ROLE_QUALIFIER: u32 = 2338;
/// RiskLimitCheckModelType(2339).
pub const RISK_LIMIT_CHECK_MODEL_TYPE: u32 = 2339;
/// EventMonthYear(2340).
pub const EVENT_MONTH_YEAR: u32 = 2340;
/// LegEventMonthYear(2341).
pub const LEG_EVENT_MONTH_YEAR: u32 = 2341;
/// UnderlyingEventMonthYear(2342).
pub const UNDERLYING_EVENT_MONTH_YEAR: u32 = 2342;
/// RiskLimitCheckStatus(2343).
pub const RISK_LIMIT_CHECK_STATUS: u32 = 2343;
/// SideRiskLimitCheckStatus(2344).
pub const SIDE_RISK_LIMIT_CHECK_STATUS: u32 = 2344;
/// NoEntitlementTypes(2345).
pub const NO_ENTITLEMENT_TYPES: u32 = 2345;
/// LegMidPx(2346).
pub const LEG_MID_PX: u32 = 2346;
/// RegulatoryTransactionType(2347).
pub const REGULATORY_TRANSACTION_TYPE: u32 = 2347;
/// LegAssetGroup(2348).
pub const LEG_ASSET_GROUP: u32 = 2348;
/// PricePrecision(2349).
pub const PRICE_PRECISION: u32 = 2349;
/// CollateralPortfolioID(2350).
pub const COLLATERAL_PORTFOLIO_ID: u32 = 2350;
/// EncodedComplianceTextLen(2351).
pub const ENCODED_COMPLIANCE_TEXT_LEN: u32 = 2351;
/// EncodedComplianceText(2352).
pub const ENCODED_COMPLIANCE_TEXT: u32 = 2352;
/// TradingUnitPeriodMultiplier(2353).
pub const TRADING_UNIT_PERIOD_MULTIPLIER: u32 = 2353;
/// LegTradingUnitPeriodMultiplier(2354).
pub const LEG_TRADING_UNIT_PERIOD_MULTIPLIER: u32 = 2354;
/// PartyRiskLimitStatus(2355).
pub const PARTY_RISK_LIMIT_STATUS: u32 = 2355;
/// RemunerationIndicator(2356).
pub const REMUNERATION_INDICATOR: u32 = 2356;
/// LegTotalTradeQty(2357).
pub const LEG_TOTAL_TRADE_QTY: u32 = 2357;
/// LegLastMultipliedQty(2358).
pub const LEG_LAST_MULTIPLIED_QTY: u32 = 2358;
/// LegTotalGrossTradeAmt(2359).
pub const LEG_TOTAL_GROSS_TRADE_AMT: u32 = 2359;
/// LegTotalTradeMultipliedQty(2360).
pub const LEG_TOTAL_TRADE_MULTIPLIED_QTY: u32 = 2360;
/// CompressionGroupID(2361).
pub const COMPRESSION_GROUP_ID: u32 = 2361;
/// SelfMatchPreventionID(2362).
pub const SELF_MATCH_PREVENTION_ID: u32 = 2362;
/// UnderlyingTradingUnitPeriodMultiplier(2363).
pub const UNDERLYING_TRADING_UNIT_PERIOD_MULTIPLIER: u32 = 2363;
/// PosReportAction(2364).
pub const POS_REPORT_ACTION: u32 = 2364;
/// SettlForwardPoints(2365).
pub const SETTL_FORWARD_POINTS: u32 = 2365;
/// SettlPriceFxRateCalc(2366).
pub const SETTL_PRICE_FX_RATE_CALC: u32 = 2366;
/// TotalTradeQty(2367).
pub const TOTAL_TRADE_QTY: u32 = 2367;
/// LastMultipliedQty(2368).
pub const LAST_MULTIPLIED_QTY: u32 = 2368;
/// TotalGrossTradeAmt(2369).
pub const TOTAL_GROSS_TRADE_AMT: u32 = 2369;
/// TotalTradeMultipliedQty(2370).
pub const TOTAL_TRADE_MULTIPLIED_QTY: u32 = 2370;
/// EncodedTradeContinuationText(2371).
pub const ENCODED_TRADE_CONTINUATION_TEXT: u32 = 2371;
/// EncodedTradeContinuationTextLen(2372).
pub const ENCODED_TRADE_CONTINUATION_TEXT_LEN: u32 = 2372;
/// IntraFirmTradeIndicator(2373).
pub const INTRA_FIRM_TRADE_INDICATOR: u32 = 2373;
/// TradeContinuationText(2374).
pub const TRADE_CONTINUATION_TEXT: u32 = 2374;
/// TaxonomyType(2375).
pub const TAXONOMY_TYPE: u32 = 2375;
/// PartyRoleQualifier(2376).
pub const PARTY_ROLE_QUALIFIER: u32 = 2376;
/// DerivativeInstrumentPartyRoleQualifier(2377).
pub const DERIVATIVE_INSTRUMENT_PARTY_ROLE_QUALIFIER: u32 = 2377;
/// InstrumentPartyRoleQualifier(2378).
pub const INSTRUMENT_PARTY_ROLE_QUALIFIER: u32 = 2378;
/// LegInstrumentPartyRoleQualifier(2379).
pub const LEG_INSTRUMENT_PARTY_ROLE_QUALIFIER: u32 = 2379;
/// LegProvisionPartyRoleQualifier(2380).
pub const LEG_PROVISION_PARTY_ROLE_QUALIFIER: u32 = 2380;
/// Nested2PartyRoleQualifier(2381).
pub const NESTED2_PARTY_ROLE_QUALIFIER: u32 = 2381;
/// Nested3PartyRoleQualifier(2382).
pub const NESTED3_PARTY_ROLE_QUALIFIER: u32 = 2382;
/// Nested4PartyRoleQualifier(2383).
pub const NESTED4_PARTY_ROLE_QUALIFIER: u32 = 2383;
/// NestedPartyRoleQualifier(2384).
pub const NESTED_PARTY_ROLE_QUALIFIER: u32 = 2384;
/// ProvisionPartyRoleQualifier(2385).
pub const PROVISION_PARTY_ROLE_QUALIFIER: u32 = 2385;
/// RequestedPartyRoleQualifier(2386).
pub const REQUESTED_PARTY_ROLE_QUALIFIER: u32 = 2386;
/// TradeContingency(2387).
pub const TRADE_CONTINGENCY: u32 = 2387;
/// RootPartyRoleQualifier(2388).
pub const ROOT_PARTY_ROLE_QUALIFIER: u32 = 2388;
/// SettlPartyRoleQualifier(2389).
pub const SETTL_PARTY_ROLE_QUALIFIER: u32 = 2389;
/// TradeConfirmationReferenceID(2390).
pub const TRADE_CONFIRMATION_REFERENCE_ID: u32 = 2390;
/// UnderlyingInstrumentPartyRoleQualifier(2391).
pub const UNDERLYING_INSTRUMENT_PARTY_ROLE_QUALIFIER: u32 = 2391;
/// AllocRefRiskLimitCheckID(2392).
pub const ALLOC_REF_RISK_LIMIT_CHECK_ID: u32 = 2392;
/// AllocRefRiskLimitCheckIDType(2393).
pub const ALLOC_REF_RISK_LIMIT_CHECK_ID_TYPE: u32 = 2393;
/// LimitUtilizationAmt(2394).
pub const LIMIT_UTILIZATION_AMT: u32 = 2394;
/// LimitAmt(2395).
pub const LIMIT_AMT: u32 = 2395;
/// LimitRole(2396).
pub const LIMIT_ROLE: u32 = 2396;
/// RegulatoryTradeIDScope(2397).
pub const REGULATORY_TRADE_ID_SCOPE: u32 = 2397;
/// SideRegulatoryTradeIDScope(2398).
pub const SIDE_REGULATORY_TRADE_ID_SCOPE: u32 = 2398;
/// AllocRegulatoryTradeIDScope(2399).
pub const ALLOC_REGULATORY_TRADE_ID_SCOPE: u32 = 2399;
/// EffectiveBusinessDate(2400).
pub const EFFECTIVE_BUSINESS_DATE: u32 = 2400;
/// ListManualOrderIndicator(2401).
pub const LIST_MANUAL_ORDER_INDICATOR: u32 = 2401;
/// EntitlementSubType(2402).
pub const ENTITLEMENT_SUB_TYPE: u32 = 2402;
/// QuoteModelType(2403).
pub const QUOTE_MODEL_TYPE: u32 = 2403;
/// ComplianceText(2404).
pub const COMPLIANCE_TEXT: u32 = 2404;
/// ExecMethod(2405).
pub const EXEC_METHOD: u32 = 2405;
/// AllocRegulatoryLegRefID(2406).
pub const ALLOC_REGULATORY_LEG_REF_ID: u32 = 2406;
/// ComplexEventSpotRate(2407).
pub const COMPLEX_EVENT_SPOT_RATE: u32 = 2407;
/// ComplexEventForwardPoints(2408).
pub const COMPLEX_EVENT_FORWARD_POINTS: u32 = 2408;
/// LegComplexEventSpotRate(2409).
pub const LEG_COMPLEX_EVENT_SPOT_RATE: u32 = 2409;
/// LegComplexEventForwardPoints(2410).
pub const LEG_COMPLEX_EVENT_FORWARD_POINTS: u32 = 2410;
/// RegulatoryLegRefID(2411).
pub const REGULATORY_LEG_REF_ID: u32 = 2411;
/// RateSourceReferencePageHeading(2412).
pub const RATE_SOURCE_REFERENCE_PAGE_HEADING: u32 = 2412;
/// RelatedToSecurityID(2413).
pub const RELATED_TO_SECURITY_ID: u32 = 2413;
/// RelatedToSecurityIDSource(2414).
pub const RELATED_TO_SECURITY_ID_SOURCE: u32 = 2414;
/// RelatedToStreamXIDRef(2415).
pub const RELATED_TO_STREAM_X_ID_REF: u32 = 2415;
/// SideRegulatoryLegRefID(2416).
pub const SIDE_REGULATORY_LEG_REF_ID: u32 = 2416;
/// RelatedToDividendPeriodXIDRef(2417).
pub const RELATED_TO_DIVIDEND_PERIOD_X_ID_REF: u32 = 2417;
/// FirmTradeEventID(2418).
pub const FIRM_TRADE_EVENT_ID: u32 = 2418;
/// UnderlyingComplexEventSpotRate(2419).
pub const UNDERLYING_COMPLEX_EVENT_SPOT_RATE: u32 = 2419;
/// UnderlyingComplexEventForwardPoints(2420).
pub const UNDERLYING_COMPLEX_EVENT_FORWARD_POINTS: u32 = 2420;
/// FillRefID(2421).
pub const FILL_REF_ID: u32 = 2421;
/// OrderRequestID(2422).
pub const ORDER_REQUEST_ID: u32 = 2422;
/// MassOrderRequestID(2423).
pub const MASS_ORDER_REQUEST_ID: u32 = 2423;
/// MassOrderReportID(2424).
pub const MASS_ORDER_REPORT_ID: u32 = 2424;
/// MassOrderRequestStatus(2425).
pub const MASS_ORDER_REQUEST_STATUS: u32 = 2425;
/// MassOrderRequestResult(2426).
pub const MASS_ORDER_REQUEST_RESULT: u32 = 2426;
/// OrderResponseLevel(2427).
pub const ORDER_RESPONSE_LEVEL: u32 = 2427;
/// NoOrderEntries(2428).
pub const NO_ORDER_ENTRIES: u32 = 2428;
/// OrderEntryAction(2429).
pub const ORDER_ENTRY_ACTION: u32 = 2429;
/// OrderEntryID(2430).
pub const ORDER_ENTRY_ID: u32 = 2430;
/// ExecTypeReason(2431).
pub const EXEC_TYPE_REASON: u32 = 2431;
/// TotNoOrderEntries(2432).
pub const TOT_NO_ORDER_ENTRIES: u32 = 2432;
/// NoTargetPartySubIDs(2433).
pub const NO_TARGET_PARTY_SUB_IDS: u32 = 2433;
/// TargetPartySubID(2434).
pub const TARGET_PARTY_SUB_ID: u32 = 2434;
/// TargetPartySubIDType(2435).
pub const TARGET_PARTY_SUB_ID_TYPE: u32 = 2435;
/// TransferInstructionID(2436).
pub const TRANSFER_INSTRUCTION_ID: u32 = 2436;
/// TransferID(2437).
pub const TRANSFER_ID: u32 = 2437;
/// TransferReportID(2438).
pub const TRANSFER_REPORT_ID: u32 = 2438;
/// TransferTransType(2439).
pub const TRANSFER_TRANS_TYPE: u32 = 2439;
/// TransferType(2440).
pub const TRANSFER_TYPE: u32 = 2440;
/// TransferScope(2441).
pub const TRANSFER_SCOPE: u32 = 2441;
/// TransferStatus(2442).
pub const TRANSFER_STATUS: u32 = 2442;
/// TransferRejectReason(2443).
pub const TRANSFER_REJECT_REASON: u32 = 2443;
/// TransferReportType(2444).
pub const TRANSFER_REPORT_TYPE: u32 = 2444;
/// AggressorTime(2445).
pub const AGGRESSOR_TIME: u32 = 2445;
/// AggressorSide(2446).
pub const AGGRESSOR_SIDE: u32 = 2446;
/// FastMarketIndicator(2447).
pub const FAST_MARKET_INDICATOR: u32 = 2447;
/// LinkageHandlingIndicator(2448).
pub const LINKAGE_HANDLING_INDICATOR: u32 = 2448;
/// NumberOfBuyOrders(2449).
pub const NUMBER_OF_BUY_ORDERS: u32 = 2449;
/// NumberOfSellOrders(2450).
pub const NUMBER_OF_SELL_ORDERS: u32 = 2450;
/// SettlPriceDeterminationMethod(2451).
pub const SETTL_PRICE_DETERMINATION_METHOD: u32 = 2451;
/// MDStatisticReqID(2452).
pub const MD_STATISTIC_REQ_ID: u32 = 2452;
/// MDStatisticRptID(2453).
pub const MD_STATISTIC_RPT_ID: u32 = 2453;
/// MDStatisticName(2454).
pub const MD_STATISTIC_NAME: u32 = 2454;
/// MDStatisticDesc(2455).
pub const MD_STATISTIC_DESC: u32 = 2455;
/// MDStatisticType(2456).
pub const MD_STATISTIC_TYPE: u32 = 2456;
/// MDStatisticScope(2457).
pub const MD_STATISTIC_SCOPE: u32 = 2457;
/// MDStatisticSubScope(2458).
pub const MD_STATISTIC_SUB_SCOPE: u32 = 2458;
/// MDStatisticScopeType(2459).
pub const MD_STATISTIC_SCOPE_TYPE: u32 = 2459;
/// MDStatisticFrequencyPeriod(2460).
pub const MD_STATISTIC_FREQUENCY_PERIOD: u32 = 2460;
/// MDStatisticFrequencyUnit(2461).
pub const MD_STATISTIC_FREQUENCY_UNIT: u32 = 2461;
/// MDStatisticDelayPeriod(2462).
pub const MD_STATISTIC_DELAY_PERIOD: u32 = 2462;
/// MDStatisticDelayUnit(2463).
pub const MD_STATISTIC_DELAY_UNIT: u32 = 2463;
/// MDStatisticIntervalType(2464).
pub const MD_STATISTIC_INTERVAL_TYPE: u32 = 2464;
/// MDStatisticIntervalTypeUnit(2465).
pub const MD_STATISTIC_INTERVAL_TYPE_UNIT: u32 = 2465;
/// MDStatisticIntervalPeriod(2466).
pub const MD_STATISTIC_INTERVAL_PERIOD: u32 = 2466;
/// MDStatisticIntervalUnit(2467).
pub const MD_STATISTIC_INTERVAL_UNIT: u32 = 2467;
/// MDStatisticStartDate(2468).
pub const MD_STATISTIC_START_DATE: u32 = 2468;
/// MDStatisticEndDate(2469).
pub const MD_STATISTIC_END_DATE: u32 = 2469;
/// MDStatisticStartTime(2470).
pub const MD_STATISTIC_START_TIME: u32 = 2470;
/// MDStatisticEndTime(2471).
pub const MD_STATISTIC_END_TIME: u32 = 2471;
/// MDStatisticRatioType(2472).
pub const MD_STATISTIC_RATIO_TYPE: u32 = 2472;
/// MDStatisticRequestResult(2473).
pub const MD_STATISTIC_REQUEST_RESULT: u32 = 2473;
/// NoMDStatistics(2474).
pub const NO_MD_STATISTICS: u32 = 2474;
/// MDStatisticID(2475).
pub const MD_STATISTIC_ID: u32 = 2475;
/// MDStatisticTime(2476).
pub const MD_STATISTIC_TIME: u32 = 2476;
/// MDStatisticStatus(2477).
pub const MD_STATISTIC_STATUS: u32 = 2477;
/// MDStatisticValue(2478).
pub const MD_STATISTIC_VALUE: u32 = 2478;
/// MDStatisticValueType(2479).
pub const MD_STATISTIC_VALUE_TYPE: u32 = 2479;
/// MDStatisticValueUnit(2480).
pub const MD_STATISTIC_VALUE_UNIT: u32 = 2480;
/// EncodedMDStatisticDescLen(2481).
pub const ENCODED_MD_STATISTIC_DESC_LEN: u32 = 2481;
/// EncodedMDStatisticDesc(2482).
pub const ENCODED_MD_STATISTIC_DESC: u32 = 2482;
/// AllocRiskLimitCheckStatus(2483).
pub const ALLOC_RISK_LIMIT_CHECK_STATUS: u32 = 2483;
/// FirmTransactionID(2484).
pub const FIRM_TRANSACTION_ID: u32 = 2484;
/// TransactionID(2485).
pub const TRANSACTION_ID: u32 = 2485;
/// WireReference(2486).
pub const WIRE_REFERENCE: u32 = 2486;
/// CollRptRejectReason(2487).
pub const COLL_RPT_REJECT_REASON: u32 = 2487;
/// CollRptStatus(2488).
pub const COLL_RPT_STATUS: u32 = 2488;
/// PackageID(2489).
pub const PACKAGE_ID: u32 = 2489;
/// TradeNumber(2490).
pub const TRADE_NUMBER: u32 = 2490;
/// UnderlyingAssetGroup(2491).
pub const UNDERLYING_ASSET_GROUP: u32 = 2491;
/// LegDifferentialPrice(2492).
pub const LEG_DIFFERENTIAL_PRICE: u32 = 2492;
/// EncodedLegDocumentationText(2493).
pub const ENCODED_LEG_DOCUMENTATION_TEXT: u32 = 2493;
/// EncodedLegDocumentationTextLen(2494).
pub const ENCODED_LEG_DOCUMENTATION_TEXT_LEN: u32 = 2494;
/// LegAgreementCurrency(2495).
pub const LEG_AGREEMENT_CURRENCY: u32 = 2495;
/// LegAgreementDate(2496).
pub const LEG_AGREEMENT_DATE: u32 = 2496;
/// LegAgreementDesc(2497).
pub const LEG_AGREEMENT_DESC: u32 = 2497;
/// LegAgreementID(2498).
pub const LEG_AGREEMENT_ID: u32 = 2498;
/// LegAgreementVersion(2499).
pub const LEG_AGREEMENT_VERSION: u32 = 2499;
/// LegBrokerConfirmationDesc(2500).
pub const LEG_BROKER_CONFIRMATION_DESC: u32 = 2500;
/// LegCreditSupportAgreementDate(2501).
pub const LEG_CREDIT_SUPPORT_AGREEMENT_DATE: u32 = 2501;
/// LegCreditSupportAgreementDesc(2502).
pub const LEG_CREDIT_SUPPORT_AGREEMENT_DESC: u32 = 2502;
/// LegCreditSupportAgreementID(2503).
pub const LEG_CREDIT_SUPPORT_AGREEMENT_ID: u32 = 2503;
/// LegDeliveryType(2504).
pub const LEG_DELIVERY_TYPE: u32 = 2504;
/// LegDocumentationText(2505).
pub const LEG_DOCUMENTATION_TEXT: u32 = 2505;
/// LegEndDate(2506).
pub const LEG_END_DATE: u32 = 2506;
/// LegGoverningLaw(2507).
pub const LEG_GOVERNING_LAW: u32 = 2507;
/// LegMarginRatio(2508).
pub const LEG_MARGIN_RATIO: u32 = 2508;
/// LegMasterConfirmationAnnexDate(2509).
pub const LEG_MASTER_CONFIRMATION_ANNEX_DATE: u32 = 2509;
/// LegMasterConfirmationDate(2510).
pub const LEG_MASTER_CONFIRMATION_DATE: u32 = 2510;
/// LegMasterConfirmationDesc(2511).
pub const LEG_MASTER_CONFIRMATION_DESC: u32 = 2511;
/// LegMasterConfirmationAnnexDesc(2512).
pub const LEG_MASTER_CONFIRMATION_ANNEX_DESC: u32 = 2512;
/// LegStartDate(2513).
pub const LEG_START_DATE: u32 = 2513;
/// LegTerminationType(2514).
pub const LEG_TERMINATION_TYPE: u32 = 2514;
/// AllocCalculatedCcyQty(2515).
pub const ALLOC_CALCULATED_CCY_QTY: u32 = 2515;
/// CollateralRequestInstruction(2516).
pub const COLLATERAL_REQUEST_INSTRUCTION: u32 = 2516;
/// CollateralRequestLinkID(2517).
pub const COLLATERAL_REQUEST_LINK_ID: u32 = 2517;
/// CollateralRequestNumber(2518).
pub const COLLATERAL_REQUEST_NUMBER: u32 = 2518;
/// TotNumCollateralRequests(2519).
pub const TOT_NUM_COLLATERAL_REQUESTS: u32 = 2519;
/// WarningText(2520).
pub const WARNING_TEXT: u32 = 2520;
/// EncodedWarningText(2521).
pub const ENCODED_WARNING_TEXT: u32 = 2521;
/// EncodedWarningTextLen(2522).
pub const ENCODED_WARNING_TEXT_LEN: u32 = 2522;
/// CrossedIndicator(2523).
pub const CROSSED_INDICATOR: u32 = 2523;
/// TradeReportingIndicator(2524).
pub const TRADE_REPORTING_INDICATOR: u32 = 2524;
/// AffiliatedFirmsTradeIndicator(2525).
pub const AFFILIATED_FIRMS_TRADE_INDICATOR: u32 = 2525;
/// InternationalSwapIndicator(2526).
pub const INTERNATIONAL_SWAP_INDICATOR: u32 = 2526;
/// MultiAssetSwapIndicator(2527).
pub const MULTI_ASSET_SWAP_INDICATOR: u32 = 2527;
/// ClearingSettlPrice(2528).
pub const CLEARING_SETTL_PRICE: u32 = 2528;
/// NoRelativeValues(2529).
pub const NO_RELATIVE_VALUES: u32 = 2529;
/// RelativeValueType(2530).
pub const RELATIVE_VALUE_TYPE: u32 = 2530;
/// RelativeValue(2531).
pub const RELATIVE_VALUE: u32 = 2531;
/// RelativeValueSide(2532).
pub const RELATIVE_VALUE_SIDE: u32 = 2532;
/// BidSpread(2533).
pub const BID_SPREAD: u32 = 2533;
/// OfferSpread(2534).
pub const OFFER_SPREAD: u32 = 2534;
/// MDReportEvent(2535).
pub const MD_REPORT_EVENT: u32 = 2535;
/// MDReportCount(2536).
pub const MD_REPORT_COUNT: u32 = 2536;
/// TotNoMarketSegmentReports(2537).
pub const TOT_NO_MARKET_SEGMENT_REPORTS: u32 = 2537;
/// TotNoInstrumentReports(2538).
pub const TOT_NO_INSTRUMENT_REPORTS: u32 = 2538;
/// TotNoPartyDetailReports(2539).
pub const TOT_NO_PARTY_DETAIL_REPORTS: u32 = 2539;
/// TotNoEntitlementReports(2540).
pub const TOT_NO_ENTITLEMENT_REPORTS: u32 = 2540;
/// TotNoRiskLimitReports(2541).
pub const TOT_NO_RISK_LIMIT_REPORTS: u32 = 2541;
/// MarketSegmentStatus(2542).
pub const MARKET_SEGMENT_STATUS: u32 = 2542;
/// MarketSegmentType(2543).
pub const MARKET_SEGMENT_TYPE: u32 = 2543;
/// MarketSegmentSubType(2544).
pub const MARKET_SEGMENT_SUB_TYPE: u32 = 2544;
/// NoRelatedMarketSegments(2545).
pub const NO_RELATED_MARKET_SEGMENTS: u32 = 2545;
/// RelatedMarketSegmentID(2546).
pub const RELATED_MARKET_SEGMENT_ID: u32 = 2546;
/// MarketSegmentRelationship(2547).
pub const MARKET_SEGMENT_RELATIONSHIP: u32 = 2547;
/// NoAuctionTypeRules(2548).
pub const NO_AUCTION_TYPE_RULES: u32 = 2548;
/// AuctionTypeProductComplex(2549).
pub const AUCTION_TYPE_PRODUCT_COMPLEX: u32 = 2549;
/// NoPriceRangeRules(2550).
pub const NO_PRICE_RANGE_RULES: u32 = 2550;
/// StartPriceRange(2551).
pub const START_PRICE_RANGE: u32 = 2551;
/// EndPriceRange(2552).
pub const END_PRICE_RANGE: u32 = 2552;
/// PriceRangeValue(2553).
pub const PRICE_RANGE_VALUE: u32 = 2553;
/// PriceRangePercentage(2554).
pub const PRICE_RANGE_PERCENTAGE: u32 = 2554;
/// PriceRangeProductComplex(2555).
pub const PRICE_RANGE_PRODUCT_COMPLEX: u32 = 2555;
/// PriceRangeRuleID(2556).
pub const PRICE_RANGE_RULE_ID: u32 = 2556;
/// FastMarketPercentage(2557).
pub const FAST_MARKET_PERCENTAGE: u32 = 2557;
/// NoQuoteSizeRules(2558).
pub const NO_QUOTE_SIZE_RULES: u32 = 2558;
/// QuoteSideIndicator(2559).
pub const QUOTE_SIDE_INDICATOR: u32 = 2559;
/// NoFlexProductEligibilities(2560).
pub const NO_FLEX_PRODUCT_ELIGIBILITIES: u32 = 2560;
/// FlexProductEligibilityComplex(2561).
pub const FLEX_PRODUCT_ELIGIBILITY_COMPLEX: u32 = 2561;
/// NumOfComplexInstruments(2562).
pub const NUM_OF_COMPLEX_INSTRUMENTS: u32 = 2562;
/// MarketDepthTimeInterval(2563).
pub const MARKET_DEPTH_TIME_INTERVAL: u32 = 2563;
/// MarketDepthTimeIntervalUnit(2564).
pub const MARKET_DEPTH_TIME_INTERVAL_UNIT: u32 = 2564;
/// MDRecoveryTimeInterval(2565).
pub const MD_RECOVERY_TIME_INTERVAL: u32 = 2565;
/// MDRecoveryTimeIntervalUnit(2566).
pub const MD_RECOVERY_TIME_INTERVAL_UNIT: u32 = 2566;
/// PrimaryServiceLocationID(2567).
pub const PRIMARY_SERVICE_LOCATION_ID: u32 = 2567;
/// SecondaryServiceLocationID(2568).
pub const SECONDARY_SERVICE_LOCATION_ID: u32 = 2568;
/// MatchRuleProductComplex(2569).
pub const MATCH_RULE_PRODUCT_COMPLEX: u32 = 2569;
/// CustomerPriority(2570).
pub const CUSTOMER_PRIORITY: u32 = 2570;
/// TickRuleProductComplex(2571).
pub const TICK_RULE_PRODUCT_COMPLEX: u32 = 2571;
/// PreviousAdjustedOpenInterest(2572).
pub const PREVIOUS_ADJUSTED_OPEN_INTEREST: u32 = 2572;
/// PreviousUnadjustedOpenInterest(2573).
pub const PREVIOUS_UNADJUSTED_OPEN_INTEREST: u32 = 2573;
/// LowExercisePriceOptionIndicator(2574).
pub const LOW_EXERCISE_PRICE_OPTION_INDICATOR: u32 = 2574;
/// BlockTradeEligibilityIndicator(2575).
pub const BLOCK_TRADE_ELIGIBILITY_INDICATOR: u32 = 2575;
/// InstrumentPricePrecision(2576).
pub const INSTRUMENT_PRICE_PRECISION: u32 = 2576;
/// StrikePricePrecision(2577).
pub const STRIKE_PRICE_PRECISION: u32 = 2577;
/// OrigStrikePrice(2578).
pub const ORIG_STRIKE_PRICE: u32 = 2578;
/// SettlSubMethod(2579).
pub const SETTL_SUB_METHOD: u32 = 2579;
/// NoClearingPriceParameters(2580).
pub const NO_CLEARING_PRICE_PARAMETERS: u32 = 2580;
/// BusinessDayType(2581).
pub const BUSINESS_DAY_TYPE: u32 = 2581;
/// ClearingPriceOffset(2582).
pub const CLEARING_PRICE_OFFSET: u32 = 2582;
/// VegaMultiplier(2583).
pub const VEGA_MULTIPLIER: u32 = 2583;
/// AnnualTradingBusinessDays(2584).
pub const ANNUAL_TRADING_BUSINESS_DAYS: u32 = 2584;
/// TotalTradingBusinessDays(2585).
pub const TOTAL_TRADING_BUSINESS_DAYS: u32 = 2585;
/// TradingBusinessDays(2586).
pub const TRADING_BUSINESS_DAYS: u32 = 2586;
/// RealizedVariance(2587).
pub const REALIZED_VARIANCE: u32 = 2587;
/// StandardVariance(2588).
pub const STANDARD_VARIANCE: u32 = 2588;
/// RelatedClosePrice(2589).
pub const RELATED_CLOSE_PRICE: u32 = 2589;
/// OvernightInterestRate(2590).
pub const OVERNIGHT_INTEREST_RATE: u32 = 2590;
/// AccumulatedReturnModifiedVariationMargin(2591).
pub const ACCUMULATED_RETURN_MODIFIED_VARIATION_MARGIN: u32 = 2591;
/// CalculationMethod(2592).
pub const CALCULATION_METHOD: u32 = 2592;
/// NoOrderAttributes(2593).
pub const NO_ORDER_ATTRIBUTES: u32 = 2593;
/// OrderAttributeType(2594).
pub const ORDER_ATTRIBUTE_TYPE: u32 = 2594;
/// OrderAttributeValue(2595).
pub const ORDER_ATTRIBUTE_VALUE: u32 = 2595;
/// DeltaCrossed(2596).
pub const DELTA_CROSSED: u32 = 2596;
/// ComplexEventFuturesPriceValuation(2597).
pub const COMPLEX_EVENT_FUTURES_PRICE_VALUATION: u32 = 2597;
/// ComplexEventOptionsPriceValuation(2598).
pub const COMPLEX_EVENT_OPTIONS_PRICE_VALUATION: u32 = 2598;
/// ComplexEventPVFinalPriceElectionFallback(2599).
pub const COMPLEX_EVENT_PV_FINAL_PRICE_ELECTION_FALLBACK: u32 = 2599;
/// StrikeIndexCurvePoint(2600).
pub const STRIKE_INDEX_CURVE_POINT: u32 = 2600;
/// StrikeIndexQuote(2601).
pub const STRIKE_INDEX_QUOTE: u32 = 2601;
/// ExtraordinaryEventAdjustmentMethod(2602).
pub const EXTRAORDINARY_EVENT_ADJUSTMENT_METHOD: u32 = 2602;
/// ExchangeLookAlike(2603).
pub const EXCHANGE_LOOK_ALIKE: u32 = 2603;
/// LegStrikeIndexCurvePoint(2604).
pub const LEG_STRIKE_INDEX_CURVE_POINT: u32 = 2604;
/// LegStrikeIndexQuote(2605).
pub const LEG_STRIKE_INDEX_QUOTE: u32 = 2605;
/// LegExtraordinaryEventAdjustmentMethod(2606).
pub const LEG_EXTRAORDINARY_EVENT_ADJUSTMENT_METHOD: u32 = 2606;
/// LegExchangeLookAlike(2607).
pub const LEG_EXCHANGE_LOOK_ALIKE: u32 = 2607;
/// LegComplexEventFuturesPriceValuation(2608).
pub const LEG_COMPLEX_EVENT_FUTURES_PRICE_VALUATION: u32 = 2608;
/// LegComplexEventOptionsPriceValuation(2609).
pub const LEG_COMPLEX_EVENT_OPTIONS_PRICE_VALUATION: u32 = 2609;
/// LegComplexEventPVFinalPriceElectionFallback(2610).
pub const LEG_COMPLEX_EVENT_PV_FINAL_PRICE_ELECTION_FALLBACK: u32 = 2610;
/// UnderlyingComplexEventFuturesPriceValuation(2611).
pub const UNDERLYING_COMPLEX_EVENT_FUTURES_PRICE_VALUATION: u32 = 2611;
/// UnderlyingComplexEventOptionsPriceValuation(2612).
pub const UNDERLYING_COMPLEX_EVENT_OPTIONS_PRICE_VALUATION: u32 = 2612;
/// UnderlyingComplexEventPVFinalPriceElectionFallback(2613).
pub const UNDERLYING_COMPLEX_EVENT_PV_FINAL_PRICE_ELECTION_FALLBACK: u32 = 2613;
/// UnderlyingNotional(2614).
pub const UNDERLYING_NOTIONAL: u32 = 2614;
/// UnderlyingNotionalCurrency(2615).
pub const UNDERLYING_NOTIONAL_CURRENCY: u32 = 2615;
/// UnderlyingNotionalDeterminationMethod(2616).
pub const UNDERLYING_NOTIONAL_DETERMINATION_METHOD: u32 = 2616;
/// UnderlyingNotionalAdjustments(2617).
pub const UNDERLYING_NOTIONAL_ADJUSTMENTS: u32 = 2617;
/// PositionID(2618).
pub const POSITION_ID: u32 = 2618;
/// UnderlyingNotionalXIDRef(2619).
pub const UNDERLYING_NOTIONAL_X_ID_REF: u32 = 2619;
/// UnderlyingFutureID(2620).
pub const UNDERLYING_FUTURE_ID: u32 = 2620;
/// UnderlyingFutureIDSource(2621).
pub const UNDERLYING_FUTURE_ID_SOURCE: u32 = 2621;
/// UnderlyingStrikeIndexCurvePoint(2622).
pub const UNDERLYING_STRIKE_INDEX_CURVE_POINT: u32 = 2622;
/// UnderlyingStrikeIndexQuote(2623).
pub const UNDERLYING_STRIKE_INDEX_QUOTE: u32 = 2623;
/// UnderlyingExtraordinaryEventAdjustmentMethod(2624).
pub const UNDERLYING_EXTRAORDINARY_EVENT_ADJUSTMENT_METHOD: u32 = 2624;
/// UnderlyingExchangeLookAlike(2625).
pub const UNDERLYING_EXCHANGE_LOOK_ALIKE: u32 = 2625;
/// UnderlyingAverageVolumeLimitationPercentage(2626).
pub const UNDERLYING_AVERAGE_VOLUME_LIMITATION_PERCENTAGE: u32 = 2626;
/// UnderlyingAverageVolumeLimitationPeriodDays(2627).
pub const UNDERLYING_AVERAGE_VOLUME_LIMITATION_PERIOD_DAYS: u32 = 2627;
/// UnderlyingDepositoryReceiptIndicator(2628).
pub const UNDERLYING_DEPOSITORY_RECEIPT_INDICATOR: u32 = 2628;
/// UnderlyingOpenUnits(2629).
pub const UNDERLYING_OPEN_UNITS: u32 = 2629;
/// UnderlyingBasketDivisor(2630).
pub const UNDERLYING_BASKET_DIVISOR: u32 = 2630;
/// UnderlyingInstrumentXID(2631).
pub const UNDERLYING_INSTRUMENT_X_ID: u32 = 2631;
/// CollateralAmountType(2632).
pub const COLLATERAL_AMOUNT_TYPE: u32 = 2632;
/// NoMiscFeeSubTypes(2633).
pub const NO_MISC_FEE_SUB_TYPES: u32 = 2633;
/// MiscFeeSubType(2634).
pub const MISC_FEE_SUB_TYPE: u32 = 2634;
/// MiscFeeSubTypeAmt(2635).
pub const MISC_FEE_SUB_TYPE_AMT: u32 = 2635;
/// MiscFeeSubTypeDesc(2636).
pub const MISC_FEE_SUB_TYPE_DESC: u32 = 2636;
/// EncodedMiscFeeSubTypeDescLen(2637).
pub const ENCODED_MISC_FEE_SUB_TYPE_DESC_LEN: u32 = 2637;
/// EncodedMiscFeeSubTypeDesc(2638).
pub const ENCODED_MISC_FEE_SUB_TYPE_DESC: u32 = 2638;
/// NoCommissions(2639).
pub const NO_COMMISSIONS: u32 = 2639;
/// CommissionAmount(2640).
pub const COMMISSION_AMOUNT: u32 = 2640;
/// CommissionAmountType(2641).
pub const COMMISSION_AMOUNT_TYPE: u32 = 2641;
/// CommissionBasis(2642).
pub const COMMISSION_BASIS: u32 = 2642;
/// CommissionCurrency(2643).
pub const COMMISSION_CURRENCY: u32 = 2643;
/// CommissionUnitOfMeasure(2644).
pub const COMMISSION_UNIT_OF_MEASURE: u32 = 2644;
/// CommissionUnitOfMeasureCurrency(2645).
pub const COMMISSION_UNIT_OF_MEASURE_CURRENCY: u32 = 2645;
/// CommissionRate(2646).
pub const COMMISSION_RATE: u32 = 2646;
/// CommissionSharedIndicator(2647).
pub const COMMISSION_SHARED_INDICATOR: u32 = 2647;
/// CommissionAmountShared(2648).
pub const COMMISSION_AMOUNT_SHARED: u32 = 2648;
/// CommissionLegRefID(2649).
pub const COMMISSION_LEG_REF_ID: u32 = 2649;
/// CommissionDesc(2650).
pub const COMMISSION_DESC: u32 = 2650;
/// EncodedCommissionDescLen(2651).
pub const ENCODED_COMMISSION_DESC_LEN: u32 = 2651;
/// EncodedCommissionDesc(2652).
pub const ENCODED_COMMISSION_DESC: u32 = 2652;
/// NoAllocCommissions(2653).
pub const NO_ALLOC_COMMISSIONS: u32 = 2653;
/// AllocCommissionAmount(2654).
pub const ALLOC_COMMISSION_AMOUNT: u32 = 2654;
/// AllocCommissionAmountType(2655).
pub const ALLOC_COMMISSION_AMOUNT_TYPE: u32 = 2655;
/// AllocCommissionBasis(2656).
pub const ALLOC_COMMISSION_BASIS: u32 = 2656;
/// AllocCommissionCurrency(2657).
pub const ALLOC_COMMISSION_CURRENCY: u32 = 2657;
/// AllocCommissionUnitOfMeasure(2658).
pub const ALLOC_COMMISSION_UNIT_OF_MEASURE: u32 = 2658;
/// AllocCommissionUnitOfMeasureCurrency(2659).
pub const ALLOC_COMMISSION_UNIT_OF_MEASURE_CURRENCY: u32 = 2659;
/// AllocCommissionRate(2660).
pub const ALLOC_COMMISSION_RATE: u32 = 2660;
/// AllocCommissionSharedIndicator(2661).
pub const ALLOC_COMMISSION_SHARED_INDICATOR: u32 = 2661;
/// AllocCommissionAmountShared(2662).
pub const ALLOC_COMMISSION_AMOUNT_SHARED: u32 = 2662;
/// AllocCommissionLegRefID(2663).
pub const ALLOC_COMMISSION_LEG_REF_ID: u32 = 2663;
/// AllocCommissionDesc(2664).
pub const ALLOC_COMMISSION_DESC: u32 = 2664;
/// EncodedAllocCommissionDescLen(2665).
pub const ENCODED_ALLOC_COMMISSION_DESC_LEN: u32 = 2665;
/// EncodedAllocCommissionDesc(2666).
pub const ENCODED_ALLOC_COMMISSION_DESC: u32 = 2666;
/// AlgorithmicTradeIndicator(2667).
pub const ALGORITHMIC_TRADE_INDICATOR: u32 = 2667;
/// NoTrdRegPublications(2668).
pub const NO_TRD_REG_PUBLICATIONS: u32 = 2668;
/// TrdRegPublicationType(2669).
pub const TRD_REG_PUBLICATION_TYPE: u32 = 2669;
/// TrdRegPublicationReason(2670).
pub const TRD_REG_PUBLICATION_REASON: u32 = 2670;
/// SideTradeReportingIndicator(2671).
pub const SIDE_TRADE_REPORTING_INDICATOR: u32 = 2671;
/// CrossRequestID(2672).
pub const CROSS_REQUEST_ID: u32 = 2672;
/// FillMatchID(2673).
pub const FILL_MATCH_ID: u32 = 2673;
/// FillMatchSubID(2674).
pub const FILL_MATCH_SUB_ID: u32 = 2674;
/// MassActionReason(2675).
pub const MASS_ACTION_REASON: u32 = 2675;
/// MaximumPriceDeviation(2676).
pub const MAXIMUM_PRICE_DEVIATION: u32 = 2676;
/// NotAffectedReason(2677).
pub const NOT_AFFECTED_REASON: u32 = 2677;
/// TotalNotAffectedOrders(2678).
pub const TOTAL_NOT_AFFECTED_ORDERS: u32 = 2678;
/// OrderOwnershipIndicator(2679).
pub const ORDER_OWNERSHIP_INDICATOR: u32 = 2679;
/// LegAccount(2680).
pub const LEG_ACCOUNT: u32 = 2680;
/// InTheMoneyCondition(2681).
pub const IN_THE_MONEY_CONDITION: u32 = 2681;
/// LegInTheMoneyCondition(2682).
pub const LEG_IN_THE_MONEY_CONDITION: u32 = 2682;
/// UnderlyingInTheMoneyCondition(2683).
pub const UNDERLYING_IN_THE_MONEY_CONDITION: u32 = 2683;
/// DerivativeInTheMoneyCondition(2684).
pub const DERIVATIVE_IN_THE_MONEY_CONDITION: u32 = 2684;
/// ContraryInstructionEligibilityIndicator(2685).
pub const CONTRARY_INSTRUCTION_ELIGIBILITY_INDICATOR: u32 = 2685;
/// LegContraryInstructionEligibilityIndicator(2686).
pub const LEG_CONTRARY_INSTRUCTION_ELIGIBILITY_INDICATOR: u32 = 2686;
/// UnderlyingContraryInstructionEligibilityIndicator(2687).
pub const UNDERLYING_CONTRARY_INSTRUCTION_ELIGIBILITY_INDICATOR: u32 = 2687;
/// DerivativeContraryInstructionEligibilityIndicator(2688).
pub const DERIVATIVE_CONTRARY_INSTRUCTION_ELIGIBILITY_INDICATOR: u32 = 2688;
/// CollateralMarketPrice(2689).
pub const COLLATERAL_MARKET_PRICE: u32 = 2689;
/// CollateralPercentOverage(2690).
pub const COLLATERAL_PERCENT_OVERAGE: u32 = 2690;
/// NoSideCollateralAmounts(2691).
pub const NO_SIDE_COLLATERAL_AMOUNTS: u32 = 2691;
/// SideCollateralAmountMarketID(2692).
pub const SIDE_COLLATERAL_AMOUNT_MARKET_ID: u32 = 2692;
/// SideCollateralAmountMarketSegmentID(2693).
pub const SIDE_COLLATERAL_AMOUNT_MARKET_SEGMENT_ID: u32 = 2693;
/// SideCollateralAmountType(2694).
pub const SIDE_COLLATERAL_AMOUNT_TYPE: u32 = 2694;
/// SideCollateralCurrency(2695).
pub const SIDE_COLLATERAL_CURRENCY: u32 = 2695;
/// SideCollateralFXRate(2696).
pub const SIDE_COLLATERAL_FX_RATE: u32 = 2696;
/// SideCollateralFXRateCalc(2697).
pub const SIDE_COLLATERAL_FX_RATE_CALC: u32 = 2697;
/// SideCollateralMarketPrice(2698).
pub const SIDE_COLLATERAL_MARKET_PRICE: u32 = 2698;
/// SideCollateralPercentOverage(2699).
pub const SIDE_COLLATERAL_PERCENT_OVERAGE: u32 = 2699;
/// SideCollateralPortfolioID(2700).
pub const SIDE_COLLATERAL_PORTFOLIO_ID: u32 = 2700;
/// SideCollateralType(2701).
pub const SIDE_COLLATERAL_TYPE: u32 = 2701;
/// SideCurrentCollateralAmount(2702).
pub const SIDE_CURRENT_COLLATERAL_AMOUNT: u32 = 2702;
/// SideHaircutIndicator(2703).
pub const SIDE_HAIRCUT_INDICATOR: u32 = 2703;
/// ExDestinationType(2704).
pub const EX_DESTINATION_TYPE: u32 = 2704;
/// MarketCondition(2705).
pub const MARKET_CONDITION: u32 = 2705;
/// NoQuoteAttributes(2706).
pub const NO_QUOTE_ATTRIBUTES: u32 = 2706;
/// QuoteAttributeType(2707).
pub const QUOTE_ATTRIBUTE_TYPE: u32 = 2707;
/// QuoteAttributeValue(2708).
pub const QUOTE_ATTRIBUTE_VALUE: u32 = 2708;
/// NoPriceQualifiers(2709).
pub const NO_PRICE_QUALIFIERS: u32 = 2709;
/// PriceQualifier(2710).
pub const PRICE_QUALIFIER: u32 = 2710;
/// MDValueTier(2711).
pub const MD_VALUE_TIER: u32 = 2711;
/// MiscFeeQualifier(2712).
pub const MISC_FEE_QUALIFIER: u32 = 2712;
/// MiscFeeDesc(2713).
pub const MISC_FEE_DESC: u32 = 2713;
/// FinancialInstrumentFullName(2714).
pub const FINANCIAL_INSTRUMENT_FULL_NAME: u32 = 2714;
/// EncodedFinancialInstrumentFullNameLen(2715).
pub const ENCODED_FINANCIAL_INSTRUMENT_FULL_NAME_LEN: u32 = 2715;
/// EncodedFinancialInstrumentFullName(2716).
pub const ENCODED_FINANCIAL_INSTRUMENT_FULL_NAME: u32 = 2716;
/// LegFinancialInstrumentFullName(2717).
pub const LEG_FINANCIAL_INSTRUMENT_FULL_NAME: u32 = 2717;
/// EncodedLegFinancialInstrumentFullNameLen(2718).
pub const ENCODED_LEG_FINANCIAL_INSTRUMENT_FULL_NAME_LEN: u32 = 2718;
/// EncodedLegFinancialInstrumentFullName(2719).
pub const ENCODED_LEG_FINANCIAL_INSTRUMENT_FULL_NAME: u32 = 2719;
/// UnderlyingFinancialInstrumentFullName(2720).
pub const UNDERLYING_FINANCIAL_INSTRUMENT_FULL_NAME: u32 = 2720;
/// EncodedUnderlyingFinancialInstrumentFullNameLen(2721).
pub const ENCODED_UNDERLYING_FINANCIAL_INSTRUMENT_FULL_NAME_LEN: u32 = 2721;
/// EncodedUnderlyingFinancialInstrumentFullName(2722).
pub const ENCODED_UNDERLYING_FINANCIAL_INSTRUMENT_FULL_NAME: u32 = 2722;
/// UnderlyingIndexCurveUnit(2723).
pub const UNDERLYING_INDEX_CURVE_UNIT: u32 = 2723;
/// UnderlyingIndexCurvePeriod(2724).
pub const UNDERLYING_INDEX_CURVE_PERIOD: u32 = 2724;
/// CommissionAmountSubType(2725).
pub const COMMISSION_AMOUNT_SUB_TYPE: u32 = 2725;
/// AllocCommissionAmountSubType(2726).
pub const ALLOC_COMMISSION_AMOUNT_SUB_TYPE: u32 = 2726;
/// AllocLegRefID(2727).
pub const ALLOC_LEG_REF_ID: u32 = 2727;
/// FloatingRateIndexCurvePeriod(2728).
pub const FLOATING_RATE_INDEX_CURVE_PERIOD: u32 = 2728;
/// FloatingRateIndexCurveSpread(2729).
pub const FLOATING_RATE_INDEX_CURVE_SPREAD: u32 = 2729;
/// FloatingRateIndexCurveUnit(2730).
pub const FLOATING_RATE_INDEX_CURVE_UNIT: u32 = 2730;
/// FloatingRateIndexID(2731).
pub const FLOATING_RATE_INDEX_ID: u32 = 2731;
/// FloatingRateIndexIDSource(2732).
pub const FLOATING_RATE_INDEX_ID_SOURCE: u32 = 2732;
/// IndexRollMonth(2733).
pub const INDEX_ROLL_MONTH: u32 = 2733;
/// NoIndexRollMonths(2734).
pub const NO_INDEX_ROLL_MONTHS: u32 = 2734;
/// AssetSubType(2735).
pub const ASSET_SUB_TYPE: u32 = 2735;
/// CommodityFinalPriceType(2736).
pub const COMMODITY_FINAL_PRICE_TYPE: u32 = 2736;
/// FinancialInstrumentShortName(2737).
pub const FINANCIAL_INSTRUMENT_SHORT_NAME: u32 = 2737;
/// NextIndexRollDate(2738).
pub const NEXT_INDEX_ROLL_DATE: u32 = 2738;
/// LegAssetSubType(2739).
pub const LEG_ASSET_SUB_TYPE: u32 = 2739;
/// LegFinancialInstrumentShortName(2740).
pub const LEG_FINANCIAL_INSTRUMENT_SHORT_NAME: u32 = 2740;
/// SecondaryAssetSubType(2741).
pub const SECONDARY_ASSET_SUB_TYPE: u32 = 2741;
/// UnderlyingFinancialInstrumentShortName(2742).
pub const UNDERLYING_FINANCIAL_INSTRUMENT_SHORT_NAME: u32 = 2742;
/// LegSecondaryAssetSubType(2743).
pub const LEG_SECONDARY_ASSET_SUB_TYPE: u32 = 2743;
/// UnderlyingAssetSubType(2744).
pub const UNDERLYING_ASSET_SUB_TYPE: u32 = 2744;
/// UnderlyingSecondaryAssetSubType(2745).
pub const UNDERLYING_SECONDARY_ASSET_SUB_TYPE: u32 = 2745;
/// NoReferenceDataDates(2746).
pub const NO_REFERENCE_DATA_DATES: u32 = 2746;
/// ReferenceDataDate(2747).
pub const REFERENCE_DATA_DATE: u32 = 2747;
/// ReferenceDataDateType(2748).
pub const REFERENCE_DATA_DATE_TYPE: u32 = 2748;
/// ExecutionTimestamp(2749).
pub const EXECUTION_TIMESTAMP: u32 = 2749;
/// ReportingPx(2750).
pub const REPORTING_PX: u32 = 2750;
/// ReportingQty(2751).
pub const REPORTING_QTY: u32 = 2751;
/// DeliveryRouteOrCharter(2752).
pub const DELIVERY_ROUTE_OR_CHARTER: u32 = 2752;
/// ReturnTrigger(2753).
pub const RETURN_TRIGGER: u32 = 2753;
/// LegDeliveryRouteOrCharter(2754).
pub const LEG_DELIVERY_ROUTE_OR_CHARTER: u32 = 2754;
/// LegReturnTrigger(2755).
pub const LEG_RETURN_TRIGGER: u32 = 2755;
/// UnderlyingDeliveryRouteOrCharter(2756).
pub const UNDERLYING_DELIVERY_ROUTE_OR_CHARTER: u32 = 2756;
/// UnderlyingReturnTrigger(2757).
pub const UNDERLYING_RETURN_TRIGGER: u32 = 2757;
/// AllocRequestID(2758).
pub const ALLOC_REQUEST_ID: u32 = 2758;
/// GroupAmount(2759).
pub const GROUP_AMOUNT: u32 = 2759;
/// GroupRemainingAmount(2760).
pub const GROUP_REMAINING_AMOUNT: u32 = 2760;
/// AllocGroupAmount(2761).
pub const ALLOC_GROUP_AMOUNT: u32 = 2761;
/// PriceMarkup(2762).
pub const PRICE_MARKUP: u32 = 2762;
/// AveragePriceType(2763).
pub const AVERAGE_PRICE_TYPE: u32 = 2763;
/// AveragePriceStartTime(2764).
pub const AVERAGE_PRICE_START_TIME: u32 = 2764;
/// AveragePriceEndTime(2765).
pub const AVERAGE_PRICE_END_TIME: u32 = 2765;
/// OrderPercentOfTotalVolume(2766).
pub const ORDER_PERCENT_OF_TOTAL_VOLUME: u32 = 2766;
/// AllocGroupStatus(2767).
pub const ALLOC_GROUP_STATUS: u32 = 2767;
/// AllocRequestStatus(2768).
pub const ALLOC_REQUEST_STATUS: u32 = 2768;
/// AllocAvgPxIndicator(2769).
pub const ALLOC_AVG_PX_INDICATOR: u32 = 2769;
/// AllocAvgPxGroupID(2770).
pub const ALLOC_AVG_PX_GROUP_ID: u32 = 2770;
/// PreviousAllocGroupID(2771).
pub const PREVIOUS_ALLOC_GROUP_ID: u32 = 2771;
/// NoMatchExceptions(2772).
pub const NO_MATCH_EXCEPTIONS: u32 = 2772;
/// MatchExceptionType(2773).
pub const MATCH_EXCEPTION_TYPE: u32 = 2773;
/// MatchExceptionElementType(2774).
pub const MATCH_EXCEPTION_ELEMENT_TYPE: u32 = 2774;
/// MatchExceptionElementName(2775).
pub const MATCH_EXCEPTION_ELEMENT_NAME: u32 = 2775;
/// MatchExceptionAllocValue(2776).
pub const MATCH_EXCEPTION_ALLOC_VALUE: u32 = 2776;
/// MatchExceptionConfirmValue(2777).
pub const MATCH_EXCEPTION_CONFIRM_VALUE: u32 = 2777;
/// MatchExceptionToleranceValue(2778).
pub const MATCH_EXCEPTION_TOLERANCE_VALUE: u32 = 2778;
/// MatchExceptionToleranceValueType(2779).
pub const MATCH_EXCEPTION_TOLERANCE_VALUE_TYPE: u32 = 2779;
/// MatchExceptionText(2780).
pub const MATCH_EXCEPTION_TEXT: u32 = 2780;
/// NoMatchingDataPoints(2781).
pub const NO_MATCHING_DATA_POINTS: u32 = 2781;
/// MatchingDataPointIndicator(2782).
pub const MATCHING_DATA_POINT_INDICATOR: u32 = 2782;
/// MatchingDataPointValue(2783).
pub const MATCHING_DATA_POINT_VALUE: u32 = 2783;
/// MatchingDataPointType(2784).
pub const MATCHING_DATA_POINT_TYPE: u32 = 2784;
/// MatchingDataPointName(2785).
pub const MATCHING_DATA_POINT_NAME: u32 = 2785;
/// TradeAggregationRequestID(2786).
pub const TRADE_AGGREGATION_REQUEST_ID: u32 = 2786;
/// TradeAggregationRequestRefID(2787).
pub const TRADE_AGGREGATION_REQUEST_REF_ID: u32 = 2787;
/// TradeAggregationTransType(2788).
pub const TRADE_AGGREGATION_TRANS_TYPE: u32 = 2788;
/// AggregatedQty(2789).
pub const AGGREGATED_QTY: u32 = 2789;
/// TradeAggregationRequestStatus(2790).
pub const TRADE_AGGREGATION_REQUEST_STATUS: u32 = 2790;
/// TradeAggregationRejectReason(2791).
pub const TRADE_AGGREGATION_REJECT_REASON: u32 = 2791;
/// TradeAggregationReportID(2792).
pub const TRADE_AGGREGATION_REPORT_ID: u32 = 2792;
/// AvgSpotRate(2793).
pub const AVG_SPOT_RATE: u32 = 2793;
/// AvgForwardPoints(2794).
pub const AVG_FORWARD_POINTS: u32 = 2794;
/// OffshoreIndicator(2795).
pub const OFFSHORE_INDICATOR: u32 = 2795;
/// FXBenchmarkRateFix(2796).
pub const FX_BENCHMARK_RATE_FIX: u32 = 2796;
/// EncodedMatchExceptionTextLen(2797).
pub const ENCODED_MATCH_EXCEPTION_TEXT_LEN: u32 = 2797;
/// EncodedMatchExceptionText(2798).
pub const ENCODED_MATCH_EXCEPTION_TEXT: u32 = 2798;
/// PayReportID(2799).
pub const PAY_REPORT_ID: u32 = 2799;
/// PayDisputeReason(2800).
pub const PAY_DISPUTE_REASON: u32 = 2800;
/// EncodedReplaceText(2801).
pub const ENCODED_REPLACE_TEXT: u32 = 2801;
/// EncodedReplaceTextLen(2802).
pub const ENCODED_REPLACE_TEXT_LEN: u32 = 2802;
/// PayReportRefID(2803).
pub const PAY_REPORT_REF_ID: u32 = 2803;
/// PayReportTransType(2804).
pub const PAY_REPORT_TRANS_TYPE: u32 = 2804;
/// ReplaceText(2805).
pub const REPLACE_TEXT: u32 = 2805;
/// PayReportStatus(2806).
pub const PAY_REPORT_STATUS: u32 = 2806;
/// CancelText(2807).
pub const CANCEL_TEXT: u32 = 2807;
/// EncodedCancelText(2808).
pub const ENCODED_CANCEL_TEXT: u32 = 2808;
/// EncodedCancelTextLen(2809).
pub const ENCODED_CANCEL_TEXT_LEN: u32 = 2809;
/// PayRequestRefID(2810).
pub const PAY_REQUEST_REF_ID: u32 = 2810;
/// PayRequestTransType(2811).
pub const PAY_REQUEST_TRANS_TYPE: u32 = 2811;
/// PayRequestID(2812).
pub const PAY_REQUEST_ID: u32 = 2812;
/// PayRequestStatus(2813).
pub const PAY_REQUEST_STATUS: u32 = 2813;
/// EncodedPostTradePaymentDesc(2814).
pub const ENCODED_POST_TRADE_PAYMENT_DESC: u32 = 2814;
/// EncodedPostTradePaymentDescLen(2815).
pub const ENCODED_POST_TRADE_PAYMENT_DESC_LEN: u32 = 2815;
/// PostTradePaymentAccount(2816).
pub const POST_TRADE_PAYMENT_ACCOUNT: u32 = 2816;
/// PostTradePaymentAmount(2817).
pub const POST_TRADE_PAYMENT_AMOUNT: u32 = 2817;
/// PostTradePaymentCurrency(2818).
pub const POST_TRADE_PAYMENT_CURRENCY: u32 = 2818;
/// PostTradePaymentDebitOrCredit(2819).
pub const POST_TRADE_PAYMENT_DEBIT_OR_CREDIT: u32 = 2819;
/// PostTradePaymentDesc(2820).
pub const POST_TRADE_PAYMENT_DESC: u32 = 2820;
/// PostTradePaymentID(2821).
pub const POST_TRADE_PAYMENT_ID: u32 = 2821;
/// PostTradePaymentLinkID(2822).
pub const POST_TRADE_PAYMENT_LINK_ID: u32 = 2822;
/// PostTradePaymentStatus(2823).
pub const POST_TRADE_PAYMENT_STATUS: u32 = 2823;
/// PostTradePaymentType(2824).
pub const POST_TRADE_PAYMENT_TYPE: u32 = 2824;
/// PostTradePaymentCalculationDate(2825).
pub const POST_TRADE_PAYMENT_CALCULATION_DATE: u32 = 2825;
/// PostTradePaymentValueDate(2826).
pub const POST_TRADE_PAYMENT_VALUE_DATE: u32 = 2826;
/// PostTradePaymentFinalValueDate(2827).
pub const POST_TRADE_PAYMENT_FINAL_VALUE_DATE: u32 = 2827;
/// CurrentDisplayPrice(2828).
pub const CURRENT_DISPLAY_PRICE: u32 = 2828;
/// DuplicateClOrdIDIndicator(2829).
pub const DUPLICATE_CL_ORD_ID_INDICATOR: u32 = 2829;
/// EventInitiatorType(2830).
pub const EVENT_INITIATOR_TYPE: u32 = 2830;
/// NBBOEntryType(2831).
pub const NBBO_ENTRY_TYPE: u32 = 2831;
/// NBBOPrice(2832).
pub const NBBO_PRICE: u32 = 2832;
/// NBBOQty(2833).
pub const NBBO_QTY: u32 = 2833;
/// NBBOSource(2834).
pub const NBBO_SOURCE: u32 = 2834;
/// OrderOriginationFirmID(2835).
pub const ORDER_ORIGINATION_FIRM_ID: u32 = 2835;
/// RelatedOrderTime(2836).
pub const RELATED_ORDER_TIME: u32 = 2836;
/// SingleQuoteIndicator(2837).
pub const SINGLE_QUOTE_INDICATOR: u32 = 2837;
/// CurrentWorkingPrice(2838).
pub const CURRENT_WORKING_PRICE: u32 = 2838;
/// TrdRegTimestampManualIndicator(2839).
pub const TRD_REG_TIMESTAMP_MANUAL_INDICATOR: u32 = 2839;
/// CollateralReinvestmentRate(2840).
pub const COLLATERAL_REINVESTMENT_RATE: u32 = 2840;
/// UnderlyingRefID(2841).
pub const UNDERLYING_REF_ID: u32 = 2841;
/// CollateralReinvestmentAmount(2842).
pub const COLLATERAL_REINVESTMENT_AMOUNT: u32 = 2842;
/// CollateralReinvestmentCurrency(2843).
pub const COLLATERAL_REINVESTMENT_CURRENCY: u32 = 2843;
/// CollateralReinvestmentType(2844).
pub const COLLATERAL_REINVESTMENT_TYPE: u32 = 2844;
/// NoCollateralReinvestments(2845).
pub const NO_COLLATERAL_REINVESTMENTS: u32 = 2845;
/// FundingSource(2846).
pub const FUNDING_SOURCE: u32 = 2846;
/// FundingSourceCurrency(2847).
pub const FUNDING_SOURCE_CURRENCY: u32 = 2847;
/// FundingSourceMarketValue(2848).
pub const FUNDING_SOURCE_MARKET_VALUE: u32 = 2848;
/// NoFundingSources(2849).
pub const NO_FUNDING_SOURCES: u32 = 2849;
/// MarginDirection(2851).
pub const MARGIN_DIRECTION: u32 = 2851;
/// SideCollateralReinvestmentRate(2862).
pub const SIDE_COLLATERAL_REINVESTMENT_RATE: u32 = 2862;
/// SideUnderlyingRefID(2863).
pub const SIDE_UNDERLYING_REF_ID: u32 = 2863;
/// NoSideCollateralReinvestments(2864).
pub const NO_SIDE_COLLATERAL_REINVESTMENTS: u32 = 2864;
/// SideCollateralReinvestmentAmount(2865).
pub const SIDE_COLLATERAL_REINVESTMENT_AMOUNT: u32 = 2865;
/// SideCollateralReinvestmentCurrency(2866).
pub const SIDE_COLLATERAL_REINVESTMENT_CURRENCY: u32 = 2866;
/// SideCollateralReinvestmentType(2867).
pub const SIDE_COLLATERAL_REINVESTMENT_TYPE: u32 = 2867;
/// CollateralizationValueDate(2868).
pub const COLLATERALIZATION_VALUE_DATE: u32 = 2868;
/// RegulatoryReportTypeBusinessDate(2869).
pub const REGULATORY_REPORT_TYPE_BUSINESS_DATE: u32 = 2869;
/// ClearingPortfolioID(2870).
pub const CLEARING_PORTFOLIO_ID: u32 = 2870;
/// NoTransactionAttributes(2871).
pub const NO_TRANSACTION_ATTRIBUTES: u32 = 2871;
/// TransactionAttributeType(2872).
pub const TRANSACTION_ATTRIBUTE_TYPE: u32 = 2872;
/// TransactionAttributeValue(2873).
pub const TRANSACTION_ATTRIBUTE_VALUE: u32 = 2873;
/// UnderlyingID(2874).
pub const UNDERLYING_ID: u32 = 2874;
/// PosAmtPrice(2876).
pub const POS_AMT_PRICE: u32 = 2876;
/// PosAmtPriceType(2877).
pub const POS_AMT_PRICE_TYPE: u32 = 2877;
/// TerminationDate(2878).
pub const TERMINATION_DATE: u32 = 2878;
/// CouponOtherDayCount(2879).
pub const COUPON_OTHER_DAY_COUNT: u32 = 2879;
/// LegCouponOtherDayCount(2880).
pub const LEG_COUPON_OTHER_DAY_COUNT: u32 = 2880;
/// UnderlyingCouponOtherDayCount(2881).
pub const UNDERLYING_COUPON_OTHER_DAY_COUNT: u32 = 2881;
/// ContraOrderOrigination(2882).
pub const CONTRA_ORDER_ORIGINATION: u32 = 2882;
/// RoutingArrangementIndicator(2883).
pub const ROUTING_ARRANGEMENT_INDICATOR: u32 = 2883;
/// ContraRoutingArrangementIndicator(2884).
pub const CONTRA_ROUTING_ARRANGEMENT_INDICATOR: u32 = 2884;
/// UnderlyingAccruedInterestAmt(2885).
pub const UNDERLYING_ACCRUED_INTEREST_AMT: u32 = 2885;
/// UnderlyingNumDaysInterest(2886).
pub const UNDERLYING_NUM_DAYS_INTEREST: u32 = 2886;
/// RelatedOrderID(2887).
pub const RELATED_ORDER_ID: u32 = 2887;
/// RelatedOrderIDSource(2888).
pub const RELATED_ORDER_ID_SOURCE: u32 = 2888;
/// RelatedOrderQty(2889).
pub const RELATED_ORDER_QTY: u32 = 2889;
/// OrderRelationship(2890).
pub const ORDER_RELATIONSHIP: u32 = 2890;
/// UPICode(2891).
pub const UPI_CODE: u32 = 2891;
/// DerivativeUPICode(2892).
pub const DERIVATIVE_UPI_CODE: u32 = 2892;
/// LegUPICode(2893).
pub const LEG_UPI_CODE: u32 = 2893;
/// UnderlyingUPICode(2894).
pub const UNDERLYING_UPI_CODE: u32 = 2894;
/// InstrumentScopeUPICode(2895).
pub const INSTRUMENT_SCOPE_UPI_CODE: u32 = 2895;
/// TertiaryTrdType(2896).
pub const TERTIARY_TRD_TYPE: u32 = 2896;
/// CurrencyCodeSource(2897).
pub const CURRENCY_CODE_SOURCE: u32 = 2897;
/// LegCurrencyCodeSource(2898).
pub const LEG_CURRENCY_CODE_SOURCE: u32 = 2898;
/// SettlCurrencyCodeSource(2899).
pub const SETTL_CURRENCY_CODE_SOURCE: u32 = 2899;
/// LegSettlCurrencyCodeSource(2900).
pub const LEG_SETTL_CURRENCY_CODE_SOURCE: u32 = 2900;
/// SideCurrencyCodeSource(2901).
pub const SIDE_CURRENCY_CODE_SOURCE: u32 = 2901;
/// SideSettlCurrencyCodeSource(2902).
pub const SIDE_SETTL_CURRENCY_CODE_SOURCE: u32 = 2902;
/// SettlementAmountCurrencyCodeSource(2903).
pub const SETTLEMENT_AMOUNT_CURRENCY_CODE_SOURCE: u32 = 2903;
/// StrikeCurrencyCodeSource(2904).
pub const STRIKE_CURRENCY_CODE_SOURCE: u32 = 2904;
/// UnitOfMeasureCurrencyCodeSource(2905).
pub const UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2905;
/// PriceUnitOfMeasureCurrencyCodeSource(2906).
pub const PRICE_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2906;
/// PriceQuoteCurrencyCodeSource(2907).
pub const PRICE_QUOTE_CURRENCY_CODE_SOURCE: u32 = 2907;
/// LegStrikeCurrencyCodeSource(2908).
pub const LEG_STRIKE_CURRENCY_CODE_SOURCE: u32 = 2908;
/// LegUnitOfMeasureCurrencyCodeSource(2909).
pub const LEG_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2909;
/// LegPriceUnitOfMeasureCurrencyCodeSource(2910).
pub const LEG_PRICE_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2910;
/// LegPriceQuoteCurrencyCodeSource(2911).
pub const LEG_PRICE_QUOTE_CURRENCY_CODE_SOURCE: u32 = 2911;
/// DerivativeStrikeCurrencyCodeSource(2912).
pub const DERIVATIVE_STRIKE_CURRENCY_CODE_SOURCE: u32 = 2912;
/// DerivativeUnitOfMeasureCurrencyCodeSource(2913).
pub const DERIVATIVE_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2913;
/// DerivativePriceUnitOfMeasureCurrencyCodeSource(2914).
pub const DERIVATIVE_PRICE_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2914;
/// DerivativePriceQuoteCurrencyCodeSource(2915).
pub const DERIVATIVE_PRICE_QUOTE_CURRENCY_CODE_SOURCE: u32 = 2915;
/// UnderlyingCurrencyCodeSource(2916).
pub const UNDERLYING_CURRENCY_CODE_SOURCE: u32 = 2916;
/// UnderlyingStrikeCurrencyCodeSource(2917).
pub const UNDERLYING_STRIKE_CURRENCY_CODE_SOURCE: u32 = 2917;
/// UnderlyingUnitOfMeasureCurrencyCodeSource(2918).
pub const UNDERLYING_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2918;
/// UnderlyingPriceUnitOfMeasureCurrencyCodeSource(2919).
pub const UNDERLYING_PRICE_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2919;
/// UnderlyingPriceQuoteCurrencyCodeSource(2920).
pub const UNDERLYING_PRICE_QUOTE_CURRENCY_CODE_SOURCE: u32 = 2920;
/// UnderlyingNotionalCurrencyCodeSource(2921).
pub const UNDERLYING_NOTIONAL_CURRENCY_CODE_SOURCE: u32 = 2921;
/// CommCurrencyCodeSource(2922).
pub const COMM_CURRENCY_CODE_SOURCE: u32 = 2922;
/// CommissionCurrencyCodeSource(2923).
pub const COMMISSION_CURRENCY_CODE_SOURCE: u32 = 2923;
/// CommissionUnitOfMeasureCurrencyCodeSource(2924).
pub const COMMISSION_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2924;
/// AllocCommissionCurrencyCodeSource(2925).
pub const ALLOC_COMMISSION_CURRENCY_CODE_SOURCE: u32 = 2925;
/// AllocCommissionUnitOfMeasureCurrencyCodeSource(2926).
pub const ALLOC_COMMISSION_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2926;
/// AllocSettlCurrencyCodeSource(2927).
pub const ALLOC_SETTL_CURRENCY_CODE_SOURCE: u32 = 2927;
/// LegAllocSettlCurrencyCodeSource(2928).
pub const LEG_ALLOC_SETTL_CURRENCY_CODE_SOURCE: u32 = 2928;
/// CollateralCurrencyCodeSource(2929).
pub const COLLATERAL_CURRENCY_CODE_SOURCE: u32 = 2929;
/// SideCollateralCurrencyCodeSource(2930).
pub const SIDE_COLLATERAL_CURRENCY_CODE_SOURCE: u32 = 2930;
/// CollateralReinvestmentCurrencyCodeSource(2931).
pub const COLLATERAL_REINVESTMENT_CURRENCY_CODE_SOURCE: u32 = 2931;
/// SideCollateralReinvestmentCurrencyCodeSource(2932).
pub const SIDE_COLLATERAL_REINVESTMENT_CURRENCY_CODE_SOURCE: u32 = 2932;
/// TradeAllocCurrencyCodeSource(2933).
pub const TRADE_ALLOC_CURRENCY_CODE_SOURCE: u32 = 2933;
/// TradingCurrencyCodeSource(2934).
pub const TRADING_CURRENCY_CODE_SOURCE: u32 = 2934;
/// LimitAmtCurrencyCodeSource(2935).
pub const LIMIT_AMT_CURRENCY_CODE_SOURCE: u32 = 2935;
/// PosQtyUnitOfMeasureCurrencyCodeSource(2936).
pub const POS_QTY_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2936;
/// PositionCurrencyCodeSource(2937).
pub const POSITION_CURRENCY_CODE_SOURCE: u32 = 2937;
/// LegPosCurrencyCodeSource(2938).
pub const LEG_POS_CURRENCY_CODE_SOURCE: u32 = 2938;
/// RiskLimitCurrencyCodeSource(2939).
pub const RISK_LIMIT_CURRENCY_CODE_SOURCE: u32 = 2939;
/// EntitlementAttribCurrencyCodeSource(2940).
pub const ENTITLEMENT_ATTRIB_CURRENCY_CODE_SOURCE: u32 = 2940;
/// ComplexOptPayoutCurrencyCodeSource(2941).
pub const COMPLEX_OPT_PAYOUT_CURRENCY_CODE_SOURCE: u32 = 2941;
/// ComplexEventCurrencyOneCodeSource(2942).
pub const COMPLEX_EVENT_CURRENCY_ONE_CODE_SOURCE: u32 = 2942;
/// ComplexEventCurrencyTwoCodeSource(2943).
pub const COMPLEX_EVENT_CURRENCY_TWO_CODE_SOURCE: u32 = 2943;
/// LegComplexOptPayoutCurrencyCodeSource(2944).
pub const LEG_COMPLEX_OPT_PAYOUT_CURRENCY_CODE_SOURCE: u32 = 2944;
/// LegComplexEventCurrencyOneCodeSource(2945).
pub const LEG_COMPLEX_EVENT_CURRENCY_ONE_CODE_SOURCE: u32 = 2945;
/// LegComplexEventCurrencyTwoCodeSource(2946).
pub const LEG_COMPLEX_EVENT_CURRENCY_TWO_CODE_SOURCE: u32 = 2946;
/// UnderlyingComplexOptPayoutCurrencyCodeSource(2947).
pub const UNDERLYING_COMPLEX_OPT_PAYOUT_CURRENCY_CODE_SOURCE: u32 = 2947;
/// UnderlyingComplexEventCurrencyOneCodeSource(2948).
pub const UNDERLYING_COMPLEX_EVENT_CURRENCY_ONE_CODE_SOURCE: u32 = 2948;
/// UnderlyingComplexEventCurrencyTwoCodeSource(2949).
pub const UNDERLYING_COMPLEX_EVENT_CURRENCY_TWO_CODE_SOURCE: u32 = 2949;
/// BenchmarkCurveCurrencyCodeSource(2950).
pub const BENCHMARK_CURVE_CURRENCY_CODE_SOURCE: u32 = 2950;
/// LegBenchmarkCurveCurrencyCodeSource(2951).
pub const LEG_BENCHMARK_CURVE_CURRENCY_CODE_SOURCE: u32 = 2951;
/// AgreementCurrencyCodeSource(2952).
pub const AGREEMENT_CURRENCY_CODE_SOURCE: u32 = 2952;
/// LegAgreementCurrencyCodeSource(2953).
pub const LEG_AGREEMENT_CURRENCY_CODE_SOURCE: u32 = 2953;
/// FundingSourceCurrencyCodeSource(2954).
pub const FUNDING_SOURCE_CURRENCY_CODE_SOURCE: u32 = 2954;
/// PayCollectCurrencyCodeSource(2955).
pub const PAY_COLLECT_CURRENCY_CODE_SOURCE: u32 = 2955;
/// PostTradePaymentCurrencyCodeSource(2956).
pub const POST_TRADE_PAYMENT_CURRENCY_CODE_SOURCE: u32 = 2956;
/// SymbolPositionNumber(2957).
pub const SYMBOL_POSITION_NUMBER: u32 = 2957;
/// LegSymbolPositionNumber(2958).
pub const LEG_SYMBOL_POSITION_NUMBER: u32 = 2958;
/// UnderlyingSymbolPositionNumber(2959).
pub const UNDERLYING_SYMBOL_POSITION_NUMBER: u32 = 2959;
/// SettlPriceUnitOfMeasureCurrencyCodeSource(2960).
pub const SETTL_PRICE_UNIT_OF_MEASURE_CURRENCY_CODE_SOURCE: u32 = 2960;
/// AnonymousTradeIndicator(2961).
pub const ANONYMOUS_TRADE_INDICATOR: u32 = 2961;
/// SecurityReferenceDataSupplement(2962).
pub const SECURITY_REFERENCE_DATA_SUPPLEMENT: u32 = 2962;
/// MultiJurisdictionReportingIndicator(2963).
pub const MULTI_JURISDICTION_REPORTING_INDICATOR: u32 = 2963;
/// SelfMatchPreventionInstruction(2964).
pub const SELF_MATCH_PREVENTION_INSTRUCTION: u32 = 2964;
/// SettlStatusRequestID(2965).
pub const SETTL_STATUS_REQUEST_ID: u32 = 2965;
/// SettlStatusRequestStatus(2966).
pub const SETTL_STATUS_REQUEST_STATUS: u32 = 2966;
/// SettlStatusReportID(2967).
pub const SETTL_STATUS_REPORT_ID: u32 = 2967;
/// SettlStatus(2968).
pub const SETTL_STATUS: u32 = 2968;
/// SettlStatusReason(2969).
pub const SETTL_STATUS_REASON: u32 = 2969;
/// SettlStatusReasonText(2970).
pub const SETTL_STATUS_REASON_TEXT: u32 = 2970;
/// EncodedSettlStatusReasonTextLen(2971).
pub const ENCODED_SETTL_STATUS_REASON_TEXT_LEN: u32 = 2971;
/// EncodedSettlStatusReasonText(2972).
pub const ENCODED_SETTL_STATUS_REASON_TEXT: u32 = 2972;
/// SettlStatusReportStatus(2973).
pub const SETTL_STATUS_REPORT_STATUS: u32 = 2973;
/// AllocGroupSubQtyID(2974).
pub const ALLOC_GROUP_SUB_QTY_ID: u32 = 2974;
/// NoAllocGroupSubQtys(2975).
pub const NO_ALLOC_GROUP_SUB_QTYS: u32 = 2975;
/// AllocGroupSubQty(2976).
pub const ALLOC_GROUP_SUB_QTY: u32 = 2976;
/// AllocGroupSubQtyOffset(2977).
pub const ALLOC_GROUP_SUB_QTY_OFFSET: u32 = 2977;
/// AllocGroupRemainingSubQty(2978).
pub const ALLOC_GROUP_REMAINING_SUB_QTY: u32 = 2978;
/// NoAllocGroupSubQtyAttributes(2979).
pub const NO_ALLOC_GROUP_SUB_QTY_ATTRIBUTES: u32 = 2979;
/// AllocGroupSubQtyType(2980).
pub const ALLOC_GROUP_SUB_QTY_TYPE: u32 = 2980;
/// AllocGroupSubQtyValue(2981).
pub const ALLOC_GROUP_SUB_QTY_VALUE: u32 = 2981;
/// MaturityFrequencyUnit(2982).
pub const MATURITY_FREQUENCY_UNIT: u32 = 2982;
/// MaturityFrequencyPeriod(2983).
pub const MATURITY_FREQUENCY_PERIOD: u32 = 2983;
/// UnderlyingMaturityFrequencyUnit(2984).
pub const UNDERLYING_MATURITY_FREQUENCY_UNIT: u32 = 2984;
/// UnderlyingMaturityFrequencyPeriod(2985).
pub const UNDERLYING_MATURITY_FREQUENCY_PERIOD: u32 = 2985;
/// LegMaturityFrequencyUnit(2986).
pub const LEG_MATURITY_FREQUENCY_UNIT: u32 = 2986;
/// LegMaturityFrequencyPeriod(2987).
pub const LEG_MATURITY_FREQUENCY_PERIOD: u32 = 2987;
/// SecurityRiskMetricsReportID(2988).
pub const SECURITY_RISK_METRICS_REPORT_ID: u32 = 2988;
/// RiskMetricsSecurityGroup(2989).
pub const RISK_METRICS_SECURITY_GROUP: u32 = 2989;
/// RiskMetricsSecuritySubGroup(2990).
pub const RISK_METRICS_SECURITY_SUB_GROUP: u32 = 2990;
/// UnderlyingBidPx(2991).
pub const UNDERLYING_BID_PX: u32 = 2991;
/// UnderlyingOfferPx(2992).
pub const UNDERLYING_OFFER_PX: u32 = 2992;
/// MetricsCalculationPriceSource(2993).
pub const METRICS_CALCULATION_PRICE_SOURCE: u32 = 2993;
/// AssetValuationModel(2994).
pub const ASSET_VALUATION_MODEL: u32 = 2994;
/// NoSecurityRiskMetrics(2995).
pub const NO_SECURITY_RISK_METRICS: u32 = 2995;
/// Gamma(2996).
pub const GAMMA: u32 = 2996;
/// Rho(2997).
pub const RHO: u32 = 2997;
/// Theta(2998).
pub const THETA: u32 = 2998;
/// Vega(2999).
pub const VEGA: u32 = 2999;
/// VolatilityTime(3000).
pub const VOLATILITY_TIME: u32 = 3000;
/// BidVolatility(3001).
pub const BID_VOLATILITY: u32 = 3001;
/// OfferVolatility(3002).
pub const OFFER_VOLATILITY: u32 = 3002;
/// MidVolatility(3003).
pub const MID_VOLATILITY: u32 = 3003;
/// RelativeValueTimestamp(3004).
pub const RELATIVE_VALUE_TIMESTAMP: u32 = 3004;
/// NoTradeTypes(3005).
pub const NO_TRADE_TYPES: u32 = 3005;
/// TradeType(3006).
pub const TRADE_TYPE: u32 = 3006;
/// TradeSubType(3007).
pub const TRADE_SUB_TYPE: u32 = 3007;
/// NoAllocTrdRegTimestamps(3008).
pub const NO_ALLOC_TRD_REG_TIMESTAMPS: u32 = 3008;
/// AllocTrdRegTimestamp(3009).
pub const ALLOC_TRD_REG_TIMESTAMP: u32 = 3009;
/// AllocTrdRegTimestampType(3010).
pub const ALLOC_TRD_REG_TIMESTAMP_TYPE: u32 = 3010;
/// AllocTrdRegTimestampSrc(3011).
pub const ALLOC_TRD_REG_TIMESTAMP_SRC: u32 = 3011;
/// AlgoCertificateID(3012).
pub const ALGO_CERTIFICATE_ID: u32 = 3012;
/// AlgoCertificateDesc(3013).
pub const ALGO_CERTIFICATE_DESC: u32 = 3013;
/// AlgoCertificateRequestID(3014).
pub const ALGO_CERTIFICATE_REQUEST_ID: u32 = 3014;
/// AlgoCertificateRequestRefID(3015).
pub const ALGO_CERTIFICATE_REQUEST_REF_ID: u32 = 3015;
/// AlgoCertificateRequestTransType(3016).
pub const ALGO_CERTIFICATE_REQUEST_TRANS_TYPE: u32 = 3016;
/// AlgoCertificateRequestStatus(3017).
pub const ALGO_CERTIFICATE_REQUEST_STATUS: u32 = 3017;
/// AlgoCertificateReportID(3018).
pub const ALGO_CERTIFICATE_REPORT_ID: u32 = 3018;
/// AlgoCertificateReportRefID(3019).
pub const ALGO_CERTIFICATE_REPORT_REF_ID: u32 = 3019;
/// AlgoCertificateReportTransType(3020).
pub const ALGO_CERTIFICATE_REPORT_TRANS_TYPE: u32 = 3020;
/// AlgoCertificateReportStatus(3021).
pub const ALGO_CERTIFICATE_REPORT_STATUS: u32 = 3021;
/// AlgoCertificateStatus(3022).
pub const ALGO_CERTIFICATE_STATUS: u32 = 3022;
/// ApprovalTime(3023).
pub const APPROVAL_TIME: u32 = 3023;
/// AlgoTestDesc(3024).
pub const ALGO_TEST_DESC: u32 = 3024;
/// NoAlgoSystemModules(3025).
pub const NO_ALGO_SYSTEM_MODULES: u32 = 3025;
/// AlgoSystemModuleName(3026).
pub const ALGO_SYSTEM_MODULE_NAME: u32 = 3026;
/// AlgoSystemModuleVersion(3027).
pub const ALGO_SYSTEM_MODULE_VERSION: u32 = 3027;
/// NoTestScenarios(3028).
pub const NO_TEST_SCENARIOS: u32 = 3028;
/// TestScenarioID(3029).
pub const TEST_SCENARIO_ID: u32 = 3029;
/// TestScenarioStatus(3030).
pub const TEST_SCENARIO_STATUS: u32 = 3030;
/// TestScenarioStartTime(3031).
pub const TEST_SCENARIO_START_TIME: u32 = 3031;
/// TestScenarioEndTime(3032).
pub const TEST_SCENARIO_END_TIME: u32 = 3032;
/// MDOriginDesc(3033).
pub const MD_ORIGIN_DESC: u32 = 3033;
/// MDOriginTime(3034).
pub const MD_ORIGIN_TIME: u32 = 3034;
/// TestStepGroupID(3035).
pub const TEST_STEP_GROUP_ID: u32 = 3035;
/// NoTestSteps(3036).
pub const NO_TEST_STEPS: u32 = 3036;
/// TestStepID(3037).
pub const TEST_STEP_ID: u32 = 3037;
/// TestStepDesc(3038).
pub const TEST_STEP_DESC: u32 = 3038;
/// TestStepStartTime(3039).
pub const TEST_STEP_START_TIME: u32 = 3039;
/// TestStepStartOffsetPeriod(3040).
pub const TEST_STEP_START_OFFSET_PERIOD: u32 = 3040;
/// TestStepStartOffsetUnit(3041).
pub const TEST_STEP_START_OFFSET_UNIT: u32 = 3041;
/// TestStepEndTime(3042).
pub const TEST_STEP_END_TIME: u32 = 3042;
/// TestStepEndOffsetPeriod(3043).
pub const TEST_STEP_END_OFFSET_PERIOD: u32 = 3043;
/// TestStepEndOffsetUnit(3044).
pub const TEST_STEP_END_OFFSET_UNIT: u32 = 3044;
/// NoTestStepParameters(3045).
pub const NO_TEST_STEP_PARAMETERS: u32 = 3045;
/// TestStepParameterName(3046).
pub const TEST_STEP_PARAMETER_NAME: u32 = 3046;
/// TestStepParameterType(3047).
pub const TEST_STEP_PARAMETER_TYPE: u32 = 3047;
/// TestStepParameterValue(3048).
pub const TEST_STEP_PARAMETER_VALUE: u32 = 3048;
/// NoTestSystemModules(3049).
pub const NO_TEST_SYSTEM_MODULES: u32 = 3049;
/// TestSystemModuleName(3050).
pub const TEST_SYSTEM_MODULE_NAME: u32 = 3050;
/// TestSystemModuleVersion(3051).
pub const TEST_SYSTEM_MODULE_VERSION: u32 = 3051;
/// NoTestMeasures(3052).
pub const NO_TEST_MEASURES: u32 = 3052;
/// TestMeasureName(3053).
pub const TEST_MEASURE_NAME: u32 = 3053;
/// TestMeasureDesc(3054).
pub const TEST_MEASURE_DESC: u32 = 3054;
/// TestMeasureType(3055).
pub const TEST_MEASURE_TYPE: u32 = 3055;
/// TestMeasurePrecision(3056).
pub const TEST_MEASURE_PRECISION: u32 = 3056;
/// TestMeasureResult(3057).
pub const TEST_MEASURE_RESULT: u32 = 3057;
/// TestThresholdType(3058).
pub const TEST_THRESHOLD_TYPE: u32 = 3058;
/// TestWarningLevelValue(3059).
pub const TEST_WARNING_LEVEL_VALUE: u32 = 3059;
/// TestFailLevelValue(3060).
pub const TEST_FAIL_LEVEL_VALUE: u32 = 3060;
/// TestPeakLevelValue(3061).
pub const TEST_PEAK_LEVEL_VALUE: u32 = 3061;
/// TestSuiteRequestID(3062).
pub const TEST_SUITE_REQUEST_ID: u32 = 3062;
/// TestSuiteRequestRefID(3063).
pub const TEST_SUITE_REQUEST_REF_ID: u32 = 3063;
/// TestSuiteRequestTransType(3064).
pub const TEST_SUITE_REQUEST_TRANS_TYPE: u32 = 3064;
/// TestSuiteRequestStatus(3065).
pub const TEST_SUITE_REQUEST_STATUS: u32 = 3065;
/// TestActionRequestID(3066).
pub const TEST_ACTION_REQUEST_ID: u32 = 3066;
/// TestActionType(3067).
pub const TEST_ACTION_TYPE: u32 = 3067;
/// TestActionRequestStatus(3068).
pub const TEST_ACTION_REQUEST_STATUS: u32 = 3068;
/// TestSuiteActivityState(3069).
pub const TEST_SUITE_ACTIVITY_STATE: u32 = 3069;
/// TestSuiteStatus(3070).
pub const TEST_SUITE_STATUS: u32 = 3070;
/// TestActionReportID(3071).
pub const TEST_ACTION_REPORT_ID: u32 = 3071;
/// RateSourceSymbol(3072).
pub const RATE_SOURCE_SYMBOL: u32 = 3072;
/// FXBenchmark(3073).
pub const FX_BENCHMARK: u32 = 3073;
/// FXBenchmarkDate(3074).
pub const FX_BENCHMARK_DATE: u32 = 3074;
/// FXBenchmarkTime(3075).
pub const FX_BENCHMARK_TIME: u32 = 3075;
/// FXBenchmarkBusinessCenter(3076).
pub const FX_BENCHMARK_BUSINESS_CENTER: u32 = 3076;
/// AlgoCertificateRequestType(3077).
pub const ALGO_CERTIFICATE_REQUEST_TYPE: u32 = 3077;
/// AlgoCertificateReportType(3078).
pub const ALGO_CERTIFICATE_REPORT_TYPE: u32 = 3078;
/// TestScenarioGroupID(3079).
pub const TEST_SCENARIO_GROUP_ID: u32 = 3079;
/// AlgoSystemModuleLastUpdateTime(3080).
pub const ALGO_SYSTEM_MODULE_LAST_UPDATE_TIME: u32 = 3080;
/// TestSystemModuleLastUpdateTime(3081).
pub const TEST_SYSTEM_MODULE_LAST_UPDATE_TIME: u32 = 3081;
/// NoTestOrders(3082).
pub const NO_TEST_ORDERS: u32 = 3082;
/// TestOrderID(3083).
pub const TEST_ORDER_ID: u32 = 3083;
/// TestOrderSymbol(3084).
pub const TEST_ORDER_SYMBOL: u32 = 3084;
/// TestOrderSecurityID(3085).
pub const TEST_ORDER_SECURITY_ID: u32 = 3085;
/// TestOrderSecurityIDSource(3086).
pub const TEST_ORDER_SECURITY_ID_SOURCE: u32 = 3086;
/// TestOrderPrice(3087).
pub const TEST_ORDER_PRICE: u32 = 3087;
/// TestOrderPriceType(3088).
pub const TEST_ORDER_PRICE_TYPE: u32 = 3088;
/// TestOrderQty(3089).
pub const TEST_ORDER_QTY: u32 = 3089;
/// TestOrderOffsetPeriod(3090).
pub const TEST_ORDER_OFFSET_PERIOD: u32 = 3090;
/// TestOrderOffsetUnit(3091).
pub const TEST_ORDER_OFFSET_UNIT: u32 = 3091;
/// NoTestGatewayDetails(3092).
pub const NO_TEST_GATEWAY_DETAILS: u32 = 3092;
/// TestGatewayDetailName(3093).
pub const TEST_GATEWAY_DETAIL_NAME: u32 = 3093;
/// TestGatewayDetailType(3094).
pub const TEST_GATEWAY_DETAIL_TYPE: u32 = 3094;
/// TestGatewayDetailValue(3095).
pub const TEST_GATEWAY_DETAIL_VALUE: u32 = 3095;
/// TestGatewayMarketID(3096).
pub const TEST_GATEWAY_MARKET_ID: u32 = 3096;
/// AlgoTrialID(3097).
pub const ALGO_TRIAL_ID: u32 = 3097;
/// LastAlgoID(3098).
pub const LAST_ALGO_ID: u32 = 3098;
/// NoIndividualAllocSubQtyAttributes(3099).
pub const NO_INDIVIDUAL_ALLOC_SUB_QTY_ATTRIBUTES: u32 = 3099;
/// IndividualAllocSubQtyType(3100).
pub const INDIVIDUAL_ALLOC_SUB_QTY_TYPE: u32 = 3100;
/// IndividualAllocSubQtyValue(3101).
pub const INDIVIDUAL_ALLOC_SUB_QTY_VALUE: u32 = 3101;
/// MostLiquidMarketID(3102).
pub const MOST_LIQUID_MARKET_ID: u32 = 3102;
/// MostLiquidMarketIndicator(3103).
pub const MOST_LIQUID_MARKET_INDICATOR: u32 = 3103;
/// NumberOfTrades(3104).
pub const NUMBER_OF_TRADES: u32 = 3104;
/// MDQualityIndicator(3105).
pub const MD_QUALITY_INDICATOR: u32 = 3105;
/// MDEntryStatus(3106).
pub const MD_ENTRY_STATUS: u32 = 3106;
/// MDEntryStatusText(3107).
pub const MD_ENTRY_STATUS_TEXT: u32 = 3107;
/// EncodedMDEntryStatusTextLen(3108).
pub const ENCODED_MD_ENTRY_STATUS_TEXT_LEN: u32 = 3108;
/// EncodedMDEntryStatusText(3109).
pub const ENCODED_MD_ENTRY_STATUS_TEXT: u32 = 3109;
/// MDMsgID(3110).
pub const MD_MSG_ID: u32 = 3110;
/// SecurityStatusReportID(3111).
pub const SECURITY_STATUS_REPORT_ID: u32 = 3111;
/// TradingSessionStatusReportID(3112).
pub const TRADING_SESSION_STATUS_REPORT_ID: u32 = 3112;
/// ReportStatus(3113).
pub const REPORT_STATUS: u32 = 3113;
/// MarginPrice(3114).
pub const MARGIN_PRICE: u32 = 3114;
/// DividendPayoutRatio(3115).
pub const DIVIDEND_PAYOUT_RATIO: u32 = 3115;
/// NoLegRateSources(3116).
pub const NO_LEG_RATE_SOURCES: u32 = 3116;
/// LegRateSource(3117).
pub const LEG_RATE_SOURCE: u32 = 3117;
/// LegRateSourceType(3118).
pub const LEG_RATE_SOURCE_TYPE: u32 = 3118;
/// LegReferencePage(3119).
pub const LEG_REFERENCE_PAGE: u32 = 3119;
/// LegRateSourceReferencePageHeading(3120).
pub const LEG_RATE_SOURCE_REFERENCE_PAGE_HEADING: u32 = 3120;
/// LegRateSourceSymbol(3121).
pub const LEG_RATE_SOURCE_SYMBOL: u32 = 3121;
/// LegFXBenchmark(3122).
pub const LEG_FX_BENCHMARK: u32 = 3122;
/// LegFXBenchmarkDate(3123).
pub const LEG_FX_BENCHMARK_DATE: u32 = 3123;
/// LegFXBenchmarkTime(3124).
pub const LEG_FX_BENCHMARK_TIME: u32 = 3124;
/// LegFXBenchmarkBusinessCenter(3125).
pub const LEG_FX_BENCHMARK_BUSINESS_CENTER: u32 = 3125;
/// NoTestSuiteParameters(3126).
pub const NO_TEST_SUITE_PARAMETERS: u32 = 3126;
/// TestSuiteParameterName(3127).
pub const TEST_SUITE_PARAMETER_NAME: u32 = 3127;
/// TestSuiteParameterType(3128).
pub const TEST_SUITE_PARAMETER_TYPE: u32 = 3128;
/// TestSuiteParameterValue(3129).
pub const TEST_SUITE_PARAMETER_VALUE: u32 = 3129;
/// NoTestScenarioParameters(3130).
pub const NO_TEST_SCENARIO_PARAMETERS: u32 = 3130;
/// TestScenarioParameterName(3131).
pub const TEST_SCENARIO_PARAMETER_NAME: u32 = 3131;
/// TestScenarioParameterType(3132).
pub const TEST_SCENARIO_PARAMETER_TYPE: u32 = 3132;
/// TestScenarioParameterValue(3133).
pub const TEST_SCENARIO_PARAMETER_VALUE: u32 = 3133;
/// NoTradingServices(3134).
pub const NO_TRADING_SERVICES: u32 = 3134;
/// TradingServiceType(3135).
pub const TRADING_SERVICE_TYPE: u32 = 3135;
/// TradingServiceDesc(3136).
pub const TRADING_SERVICE_DESC: u32 = 3136;
/// OutageReason(3137).
pub const OUTAGE_REASON: u32 = 3137;
/// HaltActionType(3138).
pub const HALT_ACTION_TYPE: u32 = 3138;
/// TradingSessionEnvironment(3139).
pub const TRADING_SESSION_ENVIRONMENT: u32 = 3139;
/// NoAdditionalTermBondRefs(40000).
pub const NO_ADDITIONAL_TERM_BOND_REFS: u32 = 40000;
/// AdditionalTermBondSecurityID(40001).
pub const ADDITIONAL_TERM_BOND_SECURITY_ID: u32 = 40001;
/// AdditionalTermBondSecurityIDSource(40002).
pub const ADDITIONAL_TERM_BOND_SECURITY_ID_SOURCE: u32 = 40002;
/// AdditionalTermBondDesc(40003).
pub const ADDITIONAL_TERM_BOND_DESC: u32 = 40003;
/// EncodedAdditionalTermBondDescLen(40004).
pub const ENCODED_ADDITIONAL_TERM_BOND_DESC_LEN: u32 = 40004;
/// EncodedAdditionalTermBondDesc(40005).
pub const ENCODED_ADDITIONAL_TERM_BOND_DESC: u32 = 40005;
/// AdditionalTermBondCurrency(40006).
pub const ADDITIONAL_TERM_BOND_CURRENCY: u32 = 40006;
/// AdditionalTermBondIssuer(40007).
pub const ADDITIONAL_TERM_BOND_ISSUER: u32 = 40007;
/// EncodedAdditionalTermBondIssuerLen(40008).
pub const ENCODED_ADDITIONAL_TERM_BOND_ISSUER_LEN: u32 = 40008;
/// EncodedAdditionalTermBondIssuer(40009).
pub const ENCODED_ADDITIONAL_TERM_BOND_ISSUER: u32 = 40009;
/// AdditionalTermBondSeniority(40010).
pub const ADDITIONAL_TERM_BOND_SENIORITY: u32 = 40010;
/// AdditionalTermBondCouponType(40011).
pub const ADDITIONAL_TERM_BOND_COUPON_TYPE: u32 = 40011;
/// AdditionalTermBondCouponRate(40012).
pub const ADDITIONAL_TERM_BOND_COUPON_RATE: u32 = 40012;
/// AdditionalTermBondMaturityDate(40013).
pub const ADDITIONAL_TERM_BOND_MATURITY_DATE: u32 = 40013;
/// AdditionalTermBondParValue(40014).
pub const ADDITIONAL_TERM_BOND_PAR_VALUE: u32 = 40014;
/// AdditionalTermBondCurrentTotalIssuedAmount(40015).
pub const ADDITIONAL_TERM_BOND_CURRENT_TOTAL_ISSUED_AMOUNT: u32 = 40015;
/// AdditionalTermBondCouponFrequencyPeriod(40016).
pub const ADDITIONAL_TERM_BOND_COUPON_FREQUENCY_PERIOD: u32 = 40016;
/// AdditionalTermBondCouponFrequencyUnit(40017).
pub const ADDITIONAL_TERM_BOND_COUPON_FREQUENCY_UNIT: u32 = 40017;
/// AdditionalTermBondDayCount(40018).
pub const ADDITIONAL_TERM_BOND_DAY_COUNT: u32 = 40018;
/// NoAdditionalTerms(40019).
pub const NO_ADDITIONAL_TERMS: u32 = 40019;
/// AdditionalTermConditionPrecedentBondIndicator(40020).
pub const ADDITIONAL_TERM_CONDITION_PRECEDENT_BOND_INDICATOR: u32 = 40020;
/// AdditionalTermDiscrepancyClauseIndicator(40021).
pub const ADDITIONAL_TERM_DISCREPANCY_CLAUSE_INDICATOR: u32 = 40021;
/// NoCashSettlTerms(40022).
pub const NO_CASH_SETTL_TERMS: u32 = 40022;
/// CashSettlCurrency(40023).
pub const CASH_SETTL_CURRENCY: u32 = 40023;
/// CashSettlValuationFirstBusinessDayOffset(40024).
pub const CASH_SETTL_VALUATION_FIRST_BUSINESS_DAY_OFFSET: u32 = 40024;
/// CashSettlValuationTime(40025).
pub const CASH_SETTL_VALUATION_TIME: u32 = 40025;
/// CashSettlBusinessCenter(40026).
pub const CASH_SETTL_BUSINESS_CENTER: u32 = 40026;
/// CashSettlQuoteMethod(40027).
pub const CASH_SETTL_QUOTE_METHOD: u32 = 40027;
/// CashSettlQuoteAmount(40028).
pub const CASH_SETTL_QUOTE_AMOUNT: u32 = 40028;
/// CashSettlQuoteCurrency(40029).
pub const CASH_SETTL_QUOTE_CURRENCY: u32 = 40029;
/// CashSettlMinimumQuoteAmount(40030).
pub const CASH_SETTL_MINIMUM_QUOTE_AMOUNT: u32 = 40030;
/// CashSettlMinimumQuoteCurrency(40031).
pub const CASH_SETTL_MINIMUM_QUOTE_CURRENCY: u32 = 40031;
/// CashSettlDealer(40032).
pub const CASH_SETTL_DEALER: u32 = 40032;
/// CashSettlBusinessDays(40033).
pub const CASH_SETTL_BUSINESS_DAYS: u32 = 40033;
/// CashSettlAmount(40034).
pub const CASH_SETTL_AMOUNT: u32 = 40034;
/// CashSettlRecoveryFactor(40035).
pub const CASH_SETTL_RECOVERY_FACTOR: u32 = 40035;
/// CashSettlFixedTermIndicator(40036).
pub const CASH_SETTL_FIXED_TERM_INDICATOR: u32 = 40036;
/// CashSettlAccruedInterestIndicator(40037).
pub const CASH_SETTL_ACCRUED_INTEREST_INDICATOR: u32 = 40037;
/// CashSettlValuationMethod(40038).
pub const CASH_SETTL_VALUATION_METHOD: u32 = 40038;
/// CashSettlTermXID(40039).
pub const CASH_SETTL_TERM_X_ID: u32 = 40039;
/// NoContractualDefinitions(40040).
pub const NO_CONTRACTUAL_DEFINITIONS: u32 = 40040;
/// ContractualDefinition(40041).
pub const CONTRACTUAL_DEFINITION: u32 = 40041;
/// NoContractualMatrices(40042).
pub const NO_CONTRACTUAL_MATRICES: u32 = 40042;
/// ContractualMatrixSource(40043).
pub const CONTRACTUAL_MATRIX_SOURCE: u32 = 40043;
/// ContractualMatrixDate(40044).
pub const CONTRACTUAL_MATRIX_DATE: u32 = 40044;
/// ContractualMatrixTerm(40045).
pub const CONTRACTUAL_MATRIX_TERM: u32 = 40045;
/// NoFinancingTermSupplements(40046).
pub const NO_FINANCING_TERM_SUPPLEMENTS: u32 = 40046;
/// FinancingTermSupplementDesc(40047).
pub const FINANCING_TERM_SUPPLEMENT_DESC: u32 = 40047;
/// FinancingTermSupplementDate(40048).
pub const FINANCING_TERM_SUPPLEMENT_DATE: u32 = 40048;
/// NoStreams(40049).
pub const NO_STREAMS: u32 = 40049;
/// StreamType(40050).
pub const STREAM_TYPE: u32 = 40050;
/// StreamDesc(40051).
pub const STREAM_DESC: u32 = 40051;
/// StreamPaySide(40052).
pub const STREAM_PAY_SIDE: u32 = 40052;
/// StreamReceiveSide(40053).
pub const STREAM_RECEIVE_SIDE: u32 = 40053;
/// StreamNotional(40054).
pub const STREAM_NOTIONAL: u32 = 40054;
/// StreamCurrency(40055).
pub const STREAM_CURRENCY: u32 = 40055;
/// StreamText(40056).
pub const STREAM_TEXT: u32 = 40056;
/// UnderlyingStreamEffectiveDateUnadjusted(40057).
pub const UNDERLYING_STREAM_EFFECTIVE_DATE_UNADJUSTED: u32 = 40057;
/// UnderlyingStreamEffectiveDateBusinessDayConvention(40058).
pub const UNDERLYING_STREAM_EFFECTIVE_DATE_BUSINESS_DAY_CONVENTION: u32 = 40058;
/// UnderlyingStreamEffectiveDateBusinessCenter(40059).
pub const UNDERLYING_STREAM_EFFECTIVE_DATE_BUSINESS_CENTER: u32 = 40059;
/// UnderlyingStreamEffectiveDateRelativeTo(40060).
pub const UNDERLYING_STREAM_EFFECTIVE_DATE_RELATIVE_TO: u32 = 40060;
/// UnderlyingStreamEffectiveDateOffsetPeriod(40061).
pub const UNDERLYING_STREAM_EFFECTIVE_DATE_OFFSET_PERIOD: u32 = 40061;
/// UnderlyingStreamEffectiveDateOffsetUnit(40062).
pub const UNDERLYING_STREAM_EFFECTIVE_DATE_OFFSET_UNIT: u32 = 40062;
/// UnderlyingStreamEffectiveDateOffsetDayType(40063).
pub const UNDERLYING_STREAM_EFFECTIVE_DATE_OFFSET_DAY_TYPE: u32 = 40063;
/// UnderlyingStreamEffectiveDateAdjusted(40064).
pub const UNDERLYING_STREAM_EFFECTIVE_DATE_ADJUSTED: u32 = 40064;
/// StreamTerminationDateUnadjusted(40065).
pub const STREAM_TERMINATION_DATE_UNADJUSTED: u32 = 40065;
/// StreamTerminationDateBusinessDayConvention(40066).
pub const STREAM_TERMINATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 40066;
/// StreamTerminationDateBusinessCenter(40067).
pub const STREAM_TERMINATION_DATE_BUSINESS_CENTER: u32 = 40067;
/// StreamTerminationDateRelativeTo(40068).
pub const STREAM_TERMINATION_DATE_RELATIVE_TO: u32 = 40068;
/// StreamTerminationDateOffsetPeriod(40069).
pub const STREAM_TERMINATION_DATE_OFFSET_PERIOD: u32 = 40069;
/// StreamTerminationDateOffsetUnit(40070).
pub const STREAM_TERMINATION_DATE_OFFSET_UNIT: u32 = 40070;
/// StreamTerminationDateOffsetDayType(40071).
pub const STREAM_TERMINATION_DATE_OFFSET_DAY_TYPE: u32 = 40071;
/// StreamTerminationDateAdjusted(40072).
pub const STREAM_TERMINATION_DATE_ADJUSTED: u32 = 40072;
/// StreamCalculationPeriodBusinessDayConvention(40073).
pub const STREAM_CALCULATION_PERIOD_BUSINESS_DAY_CONVENTION: u32 = 40073;
/// StreamCalculationPeriodBusinessCenter(40074).
pub const STREAM_CALCULATION_PERIOD_BUSINESS_CENTER: u32 = 40074;
/// StreamFirstPeriodStartDateUnadjusted(40075).
pub const STREAM_FIRST_PERIOD_START_DATE_UNADJUSTED: u32 = 40075;
/// StreamFirstPeriodStartDateBusinessDayConvention(40076).
pub const STREAM_FIRST_PERIOD_START_DATE_BUSINESS_DAY_CONVENTION: u32 = 40076;
/// StreamFirstPeriodStartDateBusinessCenter(40077).
pub const STREAM_FIRST_PERIOD_START_DATE_BUSINESS_CENTER: u32 = 40077;
/// StreamFirstPeriodStartDateAdjusted(40078).
pub const STREAM_FIRST_PERIOD_START_DATE_ADJUSTED: u32 = 40078;
/// StreamFirstRegularPeriodStartDateUnadjusted(40079).
pub const STREAM_FIRST_REGULAR_PERIOD_START_DATE_UNADJUSTED: u32 = 40079;
/// StreamFirstCompoundingPeriodEndDateUnadjusted(40080).
pub const STREAM_FIRST_COMPOUNDING_PERIOD_END_DATE_UNADJUSTED: u32 = 40080;
/// StreamLastRegularPeriodEndDateUnadjusted(40081).
pub const STREAM_LAST_REGULAR_PERIOD_END_DATE_UNADJUSTED: u32 = 40081;
/// StreamCalculationFrequencyPeriod(40082).
pub const STREAM_CALCULATION_FREQUENCY_PERIOD: u32 = 40082;
/// StreamCalculationFrequencyUnit(40083).
pub const STREAM_CALCULATION_FREQUENCY_UNIT: u32 = 40083;
/// StreamCalculationRollConvention(40084).
pub const STREAM_CALCULATION_ROLL_CONVENTION: u32 = 40084;
/// NoSettlRateFallbacks(40085).
pub const NO_SETTL_RATE_FALLBACKS: u32 = 40085;
/// SettlRatePostponementMaximumDays(40086).
pub const SETTL_RATE_POSTPONEMENT_MAXIMUM_DAYS: u32 = 40086;
/// LegPaymentStreamNonDeliverableSettlRateSource(40087).
pub const LEG_PAYMENT_STREAM_NON_DELIVERABLE_SETTL_RATE_SOURCE: u32 = 40087;
/// SettlRatePostponementSurvey(40088).
pub const SETTL_RATE_POSTPONEMENT_SURVEY: u32 = 40088;
/// SettlRatePostponementCalculationAgent(40089).
pub const SETTL_RATE_POSTPONEMENT_CALCULATION_AGENT: u32 = 40089;
/// NoProvisions(40090).
pub const NO_PROVISIONS: u32 = 40090;
/// ProvisionType(40091).
pub const PROVISION_TYPE: u32 = 40091;
/// ProvisionDateUnadjusted(40092).
pub const PROVISION_DATE_UNADJUSTED: u32 = 40092;
/// ProvisionDateBusinessDayConvention(40093).
pub const PROVISION_DATE_BUSINESS_DAY_CONVENTION: u32 = 40093;
/// ProvisionDateBusinessCenter(40094).
pub const PROVISION_DATE_BUSINESS_CENTER: u32 = 40094;
/// ProvisionDateAdjusted(40095).
pub const PROVISION_DATE_ADJUSTED: u32 = 40095;
/// ProvisionDateTenorPeriod(40096).
pub const PROVISION_DATE_TENOR_PERIOD: u32 = 40096;
/// ProvisionDateTenorUnit(40097).
pub const PROVISION_DATE_TENOR_UNIT: u32 = 40097;
/// ProvisionCalculationAgent(40098).
pub const PROVISION_CALCULATION_AGENT: u32 = 40098;
/// ProvisionOptionSinglePartyBuyerSide(40099).
pub const PROVISION_OPTION_SINGLE_PARTY_BUYER_SIDE: u32 = 40099;
/// ProvisionOptionSinglePartySellerSide(40100).
pub const PROVISION_OPTION_SINGLE_PARTY_SELLER_SIDE: u32 = 40100;
/// ProvisionOptionExerciseStyle(40101).
pub const PROVISION_OPTION_EXERCISE_STYLE: u32 = 40101;
/// ProvisionOptionExerciseMultipleNotional(40102).
pub const PROVISION_OPTION_EXERCISE_MULTIPLE_NOTIONAL: u32 = 40102;
/// ProvisionOptionExerciseMinimumNotional(40103).
pub const PROVISION_OPTION_EXERCISE_MINIMUM_NOTIONAL: u32 = 40103;
/// ProvisionOptionExerciseMaximumNotional(40104).
pub const PROVISION_OPTION_EXERCISE_MAXIMUM_NOTIONAL: u32 = 40104;
/// ProvisionOptionMinimumNumber(40105).
pub const PROVISION_OPTION_MINIMUM_NUMBER: u32 = 40105;
/// ProvisionOptionMaximumNumber(40106).
pub const PROVISION_OPTION_MAXIMUM_NUMBER: u32 = 40106;
/// ProvisionOptionExerciseConfirmation(40107).
pub const PROVISION_OPTION_EXERCISE_CONFIRMATION: u32 = 40107;
/// ProvisionCashSettlMethod(40108).
pub const PROVISION_CASH_SETTL_METHOD: u32 = 40108;
/// ProvisionCashSettlCurrency(40109).
pub const PROVISION_CASH_SETTL_CURRENCY: u32 = 40109;
/// ProvisionCashSettlCurrency2(40110).
pub const PROVISION_CASH_SETTL_CURRENCY2: u32 = 40110;
/// ProvisionCashSettlQuoteType(40111).
pub const PROVISION_CASH_SETTL_QUOTE_TYPE: u32 = 40111;
/// ProvisionCashSettlQuoteSource(40112).
pub const PROVISION_CASH_SETTL_QUOTE_SOURCE: u32 = 40112;
/// ProvisionText(40113).
pub const PROVISION_TEXT: u32 = 40113;
/// ProvisionCashSettlValueTime(40114).
pub const PROVISION_CASH_SETTL_VALUE_TIME: u32 = 40114;
/// ProvisionCashSettlValueTimeBusinessCenter(40115).
pub const PROVISION_CASH_SETTL_VALUE_TIME_BUSINESS_CENTER: u32 = 40115;
/// ProvisionCashSettlValueDateBusinessDayConvention(40116).
pub const PROVISION_CASH_SETTL_VALUE_DATE_BUSINESS_DAY_CONVENTION: u32 = 40116;
/// ProvisionCashSettlValueDateBusinessCenter(40117).
pub const PROVISION_CASH_SETTL_VALUE_DATE_BUSINESS_CENTER: u32 = 40117;
/// ProvisionCashSettlValueDateRelativeTo(40118).
pub const PROVISION_CASH_SETTL_VALUE_DATE_RELATIVE_TO: u32 = 40118;
/// ProvisionCashSettlValueDateOffsetPeriod(40119).
pub const PROVISION_CASH_SETTL_VALUE_DATE_OFFSET_PERIOD: u32 = 40119;
/// ProvisionCashSettlValueDateOffsetUnit(40120).
pub const PROVISION_CASH_SETTL_VALUE_DATE_OFFSET_UNIT: u32 = 40120;
/// ProvisionCashSettlValueDateOffsetDayType(40121).
pub const PROVISION_CASH_SETTL_VALUE_DATE_OFFSET_DAY_TYPE: u32 = 40121;
/// ProvisionCashSettlValueDateAdjusted(40122).
pub const PROVISION_CASH_SETTL_VALUE_DATE_ADJUSTED: u32 = 40122;
/// ProvisionOptionExerciseBusinessDayConvention(40123).
pub const PROVISION_OPTION_EXERCISE_BUSINESS_DAY_CONVENTION: u32 = 40123;
/// ProvisionOptionExerciseBusinessCenter(40124).
pub const PROVISION_OPTION_EXERCISE_BUSINESS_CENTER: u32 = 40124;
/// ProvisionOptionExerciseEarliestDateOffsetPeriod(40125).
pub const PROVISION_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_PERIOD: u32 = 40125;
/// ProvisionOptionExerciseEarliestDateOffsetUnit(40126).
pub const PROVISION_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_UNIT: u32 = 40126;
/// ProvisionOptionExerciseFrequencyPeriod(40127).
pub const PROVISION_OPTION_EXERCISE_FREQUENCY_PERIOD: u32 = 40127;
/// ProvisionOptionExerciseFrequencyUnit(40128).
pub const PROVISION_OPTION_EXERCISE_FREQUENCY_UNIT: u32 = 40128;
/// ProvisionOptionExerciseStartDateUnadjusted(40129).
pub const PROVISION_OPTION_EXERCISE_START_DATE_UNADJUSTED: u32 = 40129;
/// ProvisionOptionExerciseStartDateRelativeTo(40130).
pub const PROVISION_OPTION_EXERCISE_START_DATE_RELATIVE_TO: u32 = 40130;
/// ProvisionOptionExerciseStartDateOffsetPeriod(40131).
pub const PROVISION_OPTION_EXERCISE_START_DATE_OFFSET_PERIOD: u32 = 40131;
/// ProvisionOptionExerciseStartDateOffsetUnit(40132).
pub const PROVISION_OPTION_EXERCISE_START_DATE_OFFSET_UNIT: u32 = 40132;
/// ProvisionOptionExerciseStartDateOffsetDayType(40133).
pub const PROVISION_OPTION_EXERCISE_START_DATE_OFFSET_DAY_TYPE: u32 = 40133;
/// ProvisionOptionExerciseStartDateAdjusted(40134).
pub const PROVISION_OPTION_EXERCISE_START_DATE_ADJUSTED: u32 = 40134;
/// ProvisionOptionExercisePeriodSkip(40135).
pub const PROVISION_OPTION_EXERCISE_PERIOD_SKIP: u32 = 40135;
/// ProvisionOptionExerciseBoundsFirstDateUnadjusted(40136).
pub const PROVISION_OPTION_EXERCISE_BOUNDS_FIRST_DATE_UNADJUSTED: u32 = 40136;
/// ProvisionOptionExerciseBoundsLastDateUnadjusted(40137).
pub const PROVISION_OPTION_EXERCISE_BOUNDS_LAST_DATE_UNADJUSTED: u32 = 40137;
/// ProvisionOptionExerciseEarliestTime(40138).
pub const PROVISION_OPTION_EXERCISE_EARLIEST_TIME: u32 = 40138;
/// ProvisionOptionExerciseEarliestTimeBusinessCenter(40139).
pub const PROVISION_OPTION_EXERCISE_EARLIEST_TIME_BUSINESS_CENTER: u32 = 40139;
/// ProvisionOptionExerciseLatestTime(40140).
pub const PROVISION_OPTION_EXERCISE_LATEST_TIME: u32 = 40140;
/// ProvisionOptionExerciseLatestTimeBusinessCenter(40141).
pub const PROVISION_OPTION_EXERCISE_LATEST_TIME_BUSINESS_CENTER: u32 = 40141;
/// NoProvisionOptionExerciseFixedDates(40142).
pub const NO_PROVISION_OPTION_EXERCISE_FIXED_DATES: u32 = 40142;
/// ProvisionOptionExerciseFixedDate(40143).
pub const PROVISION_OPTION_EXERCISE_FIXED_DATE: u32 = 40143;
/// ProvisionOptionExerciseFixedDateType(40144).
pub const PROVISION_OPTION_EXERCISE_FIXED_DATE_TYPE: u32 = 40144;
/// ProvisionOptionExpirationDateUnadjusted(40145).
pub const PROVISION_OPTION_EXPIRATION_DATE_UNADJUSTED: u32 = 40145;
/// ProvisionOptionExpirationDateBusinessDayConvention(40146).
pub const PROVISION_OPTION_EXPIRATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 40146;
/// ProvisionOptionExpirationDateBusinessCenter(40147).
pub const PROVISION_OPTION_EXPIRATION_DATE_BUSINESS_CENTER: u32 = 40147;
/// ProvisionOptionExpirationDateRelativeTo(40148).
pub const PROVISION_OPTION_EXPIRATION_DATE_RELATIVE_TO: u32 = 40148;
/// ProvisionOptionExpirationDateOffsetPeriod(40149).
pub const PROVISION_OPTION_EXPIRATION_DATE_OFFSET_PERIOD: u32 = 40149;
/// ProvisionOptionExpirationDateOffsetUnit(40150).
pub const PROVISION_OPTION_EXPIRATION_DATE_OFFSET_UNIT: u32 = 40150;
/// ProvisionOptionExpirationDateOffsetDayType(40151).
pub const PROVISION_OPTION_EXPIRATION_DATE_OFFSET_DAY_TYPE: u32 = 40151;
/// ProvisionOptionExpirationDateAdjusted(40152).
pub const PROVISION_OPTION_EXPIRATION_DATE_ADJUSTED: u32 = 40152;
/// ProvisionOptionExpirationTime(40153).
pub const PROVISION_OPTION_EXPIRATION_TIME: u32 = 40153;
/// ProvisionOptionExpirationTimeBusinessCenter(40154).
pub const PROVISION_OPTION_EXPIRATION_TIME_BUSINESS_CENTER: u32 = 40154;
/// ProvisionOptionRelevantUnderlyingDateUnadjusted(40155).
pub const PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_UNADJUSTED: u32 = 40155;
/// ProvisionOptionRelevantUnderlyingDateBusinessDayConvention(40156).
pub const PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40156;
/// ProvisionOptionRelevantUnderlyingDateBusinessCenter(40157).
pub const PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_BUSINESS_CENTER: u32 = 40157;
/// ProvisionOptionRelevantUnderlyingDateRelativeTo(40158).
pub const PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_RELATIVE_TO: u32 = 40158;
/// ProvisionOptionRelevantUnderlyingDateOffsetPeriod(40159).
pub const PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_OFFSET_PERIOD: u32 = 40159;
/// ProvisionOptionRelevantUnderlyingDateOffsetUnit(40160).
pub const PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_OFFSET_UNIT: u32 = 40160;
/// ProvisionOptionRelevantUnderlyingDateOffsetDayType(40161).
pub const PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_OFFSET_DAY_TYPE: u32 = 40161;
/// ProvisionOptionRelevantUnderlyingDateAdjusted(40162).
pub const PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_ADJUSTED: u32 = 40162;
/// ProvisionCashSettlPaymentDateBusinessDayConvention(40163).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 40163;
/// ProvisionCashSettlPaymentDateBusinessCenter(40164).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE_BUSINESS_CENTER: u32 = 40164;
/// ProvisionCashSettlPaymentDateRelativeTo(40165).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE_RELATIVE_TO: u32 = 40165;
/// ProvisionCashSettlPaymentDateOffsetPeriod(40166).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE_OFFSET_PERIOD: u32 = 40166;
/// ProvisionCashSettlPaymentDateOffsetUnit(40167).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE_OFFSET_UNIT: u32 = 40167;
/// ProvisionCashSettlPaymentDateOffsetDayType(40168).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 40168;
/// ProvisionCashSettlPaymentDateRangeFirst(40169).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE_RANGE_FIRST: u32 = 40169;
/// ProvisionCashSettlPaymentDateRangeLast(40170).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE_RANGE_LAST: u32 = 40170;
/// NoProvisionCashSettlPaymentDates(40171).
pub const NO_PROVISION_CASH_SETTL_PAYMENT_DATES: u32 = 40171;
/// ProvisionCashSettlPaymentDate(40172).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE: u32 = 40172;
/// ProvisionCashSettlPaymentDateType(40173).
pub const PROVISION_CASH_SETTL_PAYMENT_DATE_TYPE: u32 = 40173;
/// NoProvisionPartyIDs(40174).
pub const NO_PROVISION_PARTY_IDS: u32 = 40174;
/// ProvisionPartyID(40175).
pub const PROVISION_PARTY_ID: u32 = 40175;
/// ProvisionPartyIDSource(40176).
pub const PROVISION_PARTY_ID_SOURCE: u32 = 40176;
/// ProvisionPartyRole(40177).
pub const PROVISION_PARTY_ROLE: u32 = 40177;
/// NoProvisionPartySubIDs(40178).
pub const NO_PROVISION_PARTY_SUB_IDS: u32 = 40178;
/// ProvisionPartySubID(40179).
pub const PROVISION_PARTY_SUB_ID: u32 = 40179;
/// ProvisionPartySubIDType(40180).
pub const PROVISION_PARTY_SUB_ID_TYPE: u32 = 40180;
/// NoProtectionTerms(40181).
pub const NO_PROTECTION_TERMS: u32 = 40181;
/// ProtectionTermNotional(40182).
pub const PROTECTION_TERM_NOTIONAL: u32 = 40182;
/// ProtectionTermCurrency(40183).
pub const PROTECTION_TERM_CURRENCY: u32 = 40183;
/// ProtectionTermSellerNotifies(40184).
pub const PROTECTION_TERM_SELLER_NOTIFIES: u32 = 40184;
/// ProtectionTermBuyerNotifies(40185).
pub const PROTECTION_TERM_BUYER_NOTIFIES: u32 = 40185;
/// ProtectionTermEventBusinessCenter(40186).
pub const PROTECTION_TERM_EVENT_BUSINESS_CENTER: u32 = 40186;
/// ProtectionTermStandardSources(40187).
pub const PROTECTION_TERM_STANDARD_SOURCES: u32 = 40187;
/// ProtectionTermEventMinimumSources(40188).
pub const PROTECTION_TERM_EVENT_MINIMUM_SOURCES: u32 = 40188;
/// ProtectionTermEventNewsSource(40189).
pub const PROTECTION_TERM_EVENT_NEWS_SOURCE: u32 = 40189;
/// ProtectionTermXID(40190).
pub const PROTECTION_TERM_X_ID: u32 = 40190;
/// NoProtectionTermEvents(40191).
pub const NO_PROTECTION_TERM_EVENTS: u32 = 40191;
/// ProtectionTermEventType(40192).
pub const PROTECTION_TERM_EVENT_TYPE: u32 = 40192;
/// ProtectionTermEventValue(40193).
pub const PROTECTION_TERM_EVENT_VALUE: u32 = 40193;
/// ProtectionTermEventCurrency(40194).
pub const PROTECTION_TERM_EVENT_CURRENCY: u32 = 40194;
/// ProtectionTermEventPeriod(40195).
pub const PROTECTION_TERM_EVENT_PERIOD: u32 = 40195;
/// ProtectionTermEventUnit(40196).
pub const PROTECTION_TERM_EVENT_UNIT: u32 = 40196;
/// ProtectionTermEventDayType(40197).
pub const PROTECTION_TERM_EVENT_DAY_TYPE: u32 = 40197;
/// ProtectionTermEventRateSource(40198).
pub const PROTECTION_TERM_EVENT_RATE_SOURCE: u32 = 40198;
/// NoProtectionTermEventQualifiers(40199).
pub const NO_PROTECTION_TERM_EVENT_QUALIFIERS: u32 = 40199;
/// ProtectionTermEventQualifier(40200).
pub const PROTECTION_TERM_EVENT_QUALIFIER: u32 = 40200;
/// NoProtectionTermObligations(40201).
pub const NO_PROTECTION_TERM_OBLIGATIONS: u32 = 40201;
/// ProtectionTermObligationType(40202).
pub const PROTECTION_TERM_OBLIGATION_TYPE: u32 = 40202;
/// ProtectionTermObligationValue(40203).
pub const PROTECTION_TERM_OBLIGATION_VALUE: u32 = 40203;
/// NoPhysicalSettlTerms(40204).
pub const NO_PHYSICAL_SETTL_TERMS: u32 = 40204;
/// PhysicalSettlCurrency(40205).
pub const PHYSICAL_SETTL_CURRENCY: u32 = 40205;
/// PhysicalSettlBusinessDays(40206).
pub const PHYSICAL_SETTL_BUSINESS_DAYS: u32 = 40206;
/// PhysicalSettlMaximumBusinessDays(40207).
pub const PHYSICAL_SETTL_MAXIMUM_BUSINESS_DAYS: u32 = 40207;
/// PhysicalSettlTermXID(40208).
pub const PHYSICAL_SETTL_TERM_X_ID: u32 = 40208;
/// NoPhysicalSettlDeliverableObligations(40209).
pub const NO_PHYSICAL_SETTL_DELIVERABLE_OBLIGATIONS: u32 = 40209;
/// PhysicalSettlDeliverableObligationType(40210).
pub const PHYSICAL_SETTL_DELIVERABLE_OBLIGATION_TYPE: u32 = 40210;
/// PhysicalSettlDeliverableObligationValue(40211).
pub const PHYSICAL_SETTL_DELIVERABLE_OBLIGATION_VALUE: u32 = 40211;
/// NoPayments(40212).
pub const NO_PAYMENTS: u32 = 40212;
/// PaymentType(40213).
pub const PAYMENT_TYPE: u32 = 40213;
/// PaymentPaySide(40214).
pub const PAYMENT_PAY_SIDE: u32 = 40214;
/// PaymentReceiveSide(40215).
pub const PAYMENT_RECEIVE_SIDE: u32 = 40215;
/// PaymentCurrency(40216).
pub const PAYMENT_CURRENCY: u32 = 40216;
/// PaymentAmount(40217).
pub const PAYMENT_AMOUNT: u32 = 40217;
/// PaymentPrice(40218).
pub const PAYMENT_PRICE: u32 = 40218;
/// PaymentDateUnadjusted(40219).
pub const PAYMENT_DATE_UNADJUSTED: u32 = 40219;
/// PaymentBusinessDayConvention(40220).
pub const PAYMENT_BUSINESS_DAY_CONVENTION: u32 = 40220;
/// PaymentBusinessCenter(40221).
pub const PAYMENT_BUSINESS_CENTER: u32 = 40221;
/// PaymentDateAdjusted(40222).
pub const PAYMENT_DATE_ADJUSTED: u32 = 40222;
/// LegMarketDisruptionValue(40223).
pub const LEG_MARKET_DISRUPTION_VALUE: u32 = 40223;
/// PaymentDiscountFactor(40224).
pub const PAYMENT_DISCOUNT_FACTOR: u32 = 40224;
/// PaymentPresentValueAmount(40225).
pub const PAYMENT_PRESENT_VALUE_AMOUNT: u32 = 40225;
/// PaymentPresentValueCurrency(40226).
pub const PAYMENT_PRESENT_VALUE_CURRENCY: u32 = 40226;
/// PaymentSettlStyle(40227).
pub const PAYMENT_SETTL_STYLE: u32 = 40227;
/// LegPaymentStreamNonDeliverableSettlReferencePage(40228).
pub const LEG_PAYMENT_STREAM_NON_DELIVERABLE_SETTL_REFERENCE_PAGE: u32 = 40228;
/// PaymentText(40229).
pub const PAYMENT_TEXT: u32 = 40229;
/// NoPaymentSettls(40230).
pub const NO_PAYMENT_SETTLS: u32 = 40230;
/// PaymentSettlAmount(40231).
pub const PAYMENT_SETTL_AMOUNT: u32 = 40231;
/// PaymentSettlCurrency(40232).
pub const PAYMENT_SETTL_CURRENCY: u32 = 40232;
/// NoPaymentSettlPartyIDs(40233).
pub const NO_PAYMENT_SETTL_PARTY_IDS: u32 = 40233;
/// PaymentSettlPartyID(40234).
pub const PAYMENT_SETTL_PARTY_ID: u32 = 40234;
/// PaymentSettlPartyIDSource(40235).
pub const PAYMENT_SETTL_PARTY_ID_SOURCE: u32 = 40235;
/// PaymentSettlPartyRole(40236).
pub const PAYMENT_SETTL_PARTY_ROLE: u32 = 40236;
/// PaymentSettlPartyRoleQualifier(40237).
pub const PAYMENT_SETTL_PARTY_ROLE_QUALIFIER: u32 = 40237;
/// NoPaymentSettlPartySubIDs(40238).
pub const NO_PAYMENT_SETTL_PARTY_SUB_IDS: u32 = 40238;
/// PaymentSettlPartySubID(40239).
pub const PAYMENT_SETTL_PARTY_SUB_ID: u32 = 40239;
/// PaymentSettlPartySubIDType(40240).
pub const PAYMENT_SETTL_PARTY_SUB_ID_TYPE: u32 = 40240;
/// NoLegStreams(40241).
pub const NO_LEG_STREAMS: u32 = 40241;
/// LegStreamType(40242).
pub const LEG_STREAM_TYPE: u32 = 40242;
/// LegStreamDesc(40243).
pub const LEG_STREAM_DESC: u32 = 40243;
/// LegStreamPaySide(40244).
pub const LEG_STREAM_PAY_SIDE: u32 = 40244;
/// LegStreamReceiveSide(40245).
pub const LEG_STREAM_RECEIVE_SIDE: u32 = 40245;
/// LegStreamNotional(40246).
pub const LEG_STREAM_NOTIONAL: u32 = 40246;
/// LegStreamCurrency(40247).
pub const LEG_STREAM_CURRENCY: u32 = 40247;
/// LegStreamText(40248).
pub const LEG_STREAM_TEXT: u32 = 40248;
/// LegStreamEffectiveDateUnadjusted(40249).
pub const LEG_STREAM_EFFECTIVE_DATE_UNADJUSTED: u32 = 40249;
/// LegStreamEffectiveDateBusinessDayConvention(40250).
pub const LEG_STREAM_EFFECTIVE_DATE_BUSINESS_DAY_CONVENTION: u32 = 40250;
/// LegStreamEffectiveDateBusinessCenter(40251).
pub const LEG_STREAM_EFFECTIVE_DATE_BUSINESS_CENTER: u32 = 40251;
/// LegStreamEffectiveDateRelativeTo(40252).
pub const LEG_STREAM_EFFECTIVE_DATE_RELATIVE_TO: u32 = 40252;
/// LegStreamEffectiveDateOffsetPeriod(40253).
pub const LEG_STREAM_EFFECTIVE_DATE_OFFSET_PERIOD: u32 = 40253;
/// LegStreamEffectiveDateOffsetUnit(40254).
pub const LEG_STREAM_EFFECTIVE_DATE_OFFSET_UNIT: u32 = 40254;
/// LegStreamEffectiveDateOffsetDayType(40255).
pub const LEG_STREAM_EFFECTIVE_DATE_OFFSET_DAY_TYPE: u32 = 40255;
/// LegStreamEffectiveDateAdjusted(40256).
pub const LEG_STREAM_EFFECTIVE_DATE_ADJUSTED: u32 = 40256;
/// LegStreamTerminationDateUnadjusted(40257).
pub const LEG_STREAM_TERMINATION_DATE_UNADJUSTED: u32 = 40257;
/// LegStreamTerminationDateBusinessDayConvention(40258).
pub const LEG_STREAM_TERMINATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 40258;
/// LegStreamTerminationDateBusinessCenter(40259).
pub const LEG_STREAM_TERMINATION_DATE_BUSINESS_CENTER: u32 = 40259;
/// LegStreamTerminationDateRelativeTo(40260).
pub const LEG_STREAM_TERMINATION_DATE_RELATIVE_TO: u32 = 40260;
/// LegStreamTerminationDateOffsetPeriod(40261).
pub const LEG_STREAM_TERMINATION_DATE_OFFSET_PERIOD: u32 = 40261;
/// LegStreamTerminationDateOffsetUnit(40262).
pub const LEG_STREAM_TERMINATION_DATE_OFFSET_UNIT: u32 = 40262;
/// LegStreamTerminationDateOffsetDayType(40263).
pub const LEG_STREAM_TERMINATION_DATE_OFFSET_DAY_TYPE: u32 = 40263;
/// LegStreamTerminationDateAdjusted(40264).
pub const LEG_STREAM_TERMINATION_DATE_ADJUSTED: u32 = 40264;
/// LegStreamCalculationPeriodBusinessDayConvention(40265).
pub const LEG_STREAM_CALCULATION_PERIOD_BUSINESS_DAY_CONVENTION: u32 = 40265;
/// LegStreamCalculationPeriodBusinessCenter(40266).
pub const LEG_STREAM_CALCULATION_PERIOD_BUSINESS_CENTER: u32 = 40266;
/// LegStreamFirstPeriodStartDateUnadjusted(40267).
pub const LEG_STREAM_FIRST_PERIOD_START_DATE_UNADJUSTED: u32 = 40267;
/// LegStreamFirstPeriodStartDateBusinessDayConvention(40268).
pub const LEG_STREAM_FIRST_PERIOD_START_DATE_BUSINESS_DAY_CONVENTION: u32 = 40268;
/// LegStreamFirstPeriodStartDateBusinessCenter(40269).
pub const LEG_STREAM_FIRST_PERIOD_START_DATE_BUSINESS_CENTER: u32 = 40269;
/// LegStreamFirstPeriodStartDateAdjusted(40270).
pub const LEG_STREAM_FIRST_PERIOD_START_DATE_ADJUSTED: u32 = 40270;
/// LegStreamFirstRegularPeriodStartDateUnadjusted(40271).
pub const LEG_STREAM_FIRST_REGULAR_PERIOD_START_DATE_UNADJUSTED: u32 = 40271;
/// LegStreamFirstCompoundingPeriodEndDateUnadjusted(40272).
pub const LEG_STREAM_FIRST_COMPOUNDING_PERIOD_END_DATE_UNADJUSTED: u32 = 40272;
/// LegStreamLastRegularPeriodEndDateUnadjusted(40273).
pub const LEG_STREAM_LAST_REGULAR_PERIOD_END_DATE_UNADJUSTED: u32 = 40273;
/// LegStreamCalculationFrequencyPeriod(40274).
pub const LEG_STREAM_CALCULATION_FREQUENCY_PERIOD: u32 = 40274;
/// LegStreamCalculationFrequencyUnit(40275).
pub const LEG_STREAM_CALCULATION_FREQUENCY_UNIT: u32 = 40275;
/// LegStreamCalculationRollConvention(40276).
pub const LEG_STREAM_CALCULATION_ROLL_CONVENTION: u32 = 40276;
/// NoCashSettlDealers(40277).
pub const NO_CASH_SETTL_DEALERS: u32 = 40277;
/// NoBusinessCenters(40278).
pub const NO_BUSINESS_CENTERS: u32 = 40278;
/// LegPaymentStreamType(40279).
pub const LEG_PAYMENT_STREAM_TYPE: u32 = 40279;
/// LegPaymentStreamMarketRate(40280).
pub const LEG_PAYMENT_STREAM_MARKET_RATE: u32 = 40280;
/// LegPaymentStreamDelayIndicator(40281).
pub const LEG_PAYMENT_STREAM_DELAY_INDICATOR: u32 = 40281;
/// LegPaymentStreamSettlCurrency(40282).
pub const LEG_PAYMENT_STREAM_SETTL_CURRENCY: u32 = 40282;
/// LegPaymentStreamDayCount(40283).
pub const LEG_PAYMENT_STREAM_DAY_COUNT: u32 = 40283;
/// LegPaymentStreamAccrualDays(40284).
pub const LEG_PAYMENT_STREAM_ACCRUAL_DAYS: u32 = 40284;
/// LegPaymentStreamDiscountType(40285).
pub const LEG_PAYMENT_STREAM_DISCOUNT_TYPE: u32 = 40285;
/// LegPaymentStreamDiscountRate(40286).
pub const LEG_PAYMENT_STREAM_DISCOUNT_RATE: u32 = 40286;
/// LegPaymentStreamDiscountRateDayCount(40287).
pub const LEG_PAYMENT_STREAM_DISCOUNT_RATE_DAY_COUNT: u32 = 40287;
/// LegPaymentStreamCompoundingMethod(40288).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_METHOD: u32 = 40288;
/// LegPaymentStreamInitialPrincipalExchangeIndicator(40289).
pub const LEG_PAYMENT_STREAM_INITIAL_PRINCIPAL_EXCHANGE_INDICATOR: u32 = 40289;
/// LegPaymentStreamInterimPrincipalExchangeIndicator(40290).
pub const LEG_PAYMENT_STREAM_INTERIM_PRINCIPAL_EXCHANGE_INDICATOR: u32 = 40290;
/// LegPaymentStreamFinalPrincipalExchangeIndicator(40291).
pub const LEG_PAYMENT_STREAM_FINAL_PRINCIPAL_EXCHANGE_INDICATOR: u32 = 40291;
/// LegPaymentStreamPaymentDateBusinessDayConvention(40292).
pub const LEG_PAYMENT_STREAM_PAYMENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 40292;
/// LegPaymentStreamPaymentDateBusinessCenter(40293).
pub const LEG_PAYMENT_STREAM_PAYMENT_DATE_BUSINESS_CENTER: u32 = 40293;
/// LegPaymentStreamPaymentFrequencyPeriod(40294).
pub const LEG_PAYMENT_STREAM_PAYMENT_FREQUENCY_PERIOD: u32 = 40294;
/// LegPaymentStreamPaymentFrequencyUnit(40295).
pub const LEG_PAYMENT_STREAM_PAYMENT_FREQUENCY_UNIT: u32 = 40295;
/// LegPaymentStreamPaymentRollConvention(40296).
pub const LEG_PAYMENT_STREAM_PAYMENT_ROLL_CONVENTION: u32 = 40296;
/// LegPaymentStreamFirstPaymentDateUnadjusted(40297).
pub const LEG_PAYMENT_STREAM_FIRST_PAYMENT_DATE_UNADJUSTED: u32 = 40297;
/// LegPaymentStreamLastRegularPaymentDateUnadjusted(40298).
pub const LEG_PAYMENT_STREAM_LAST_REGULAR_PAYMENT_DATE_UNADJUSTED: u32 = 40298;
/// LegPaymentStreamPaymentDateRelativeTo(40299).
pub const LEG_PAYMENT_STREAM_PAYMENT_DATE_RELATIVE_TO: u32 = 40299;
/// LegPaymentStreamPaymentDateOffsetPeriod(40300).
pub const LEG_PAYMENT_STREAM_PAYMENT_DATE_OFFSET_PERIOD: u32 = 40300;
/// LegPaymentStreamPaymentDateOffsetUnit(40301).
pub const LEG_PAYMENT_STREAM_PAYMENT_DATE_OFFSET_UNIT: u32 = 40301;
/// LegPaymentStreamPaymentDateOffsetDayType(40302).
pub const LEG_PAYMENT_STREAM_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 40302;
/// LegPaymentStreamResetDateRelativeTo(40303).
pub const LEG_PAYMENT_STREAM_RESET_DATE_RELATIVE_TO: u32 = 40303;
/// LegPaymentStreamResetDateBusinessDayConvention(40304).
pub const LEG_PAYMENT_STREAM_RESET_DATE_BUSINESS_DAY_CONVENTION: u32 = 40304;
/// LegPaymentStreamResetDateBusinessCenter(40305).
pub const LEG_PAYMENT_STREAM_RESET_DATE_BUSINESS_CENTER: u32 = 40305;
/// LegPaymentStreamResetFrequencyPeriod(40306).
pub const LEG_PAYMENT_STREAM_RESET_FREQUENCY_PERIOD: u32 = 40306;
/// LegPaymentStreamResetFrequencyUnit(40307).
pub const LEG_PAYMENT_STREAM_RESET_FREQUENCY_UNIT: u32 = 40307;
/// LegPaymentStreamResetWeeklyRollConvention(40308).
pub const LEG_PAYMENT_STREAM_RESET_WEEKLY_ROLL_CONVENTION: u32 = 40308;
/// LegPaymentStreamInitialFixingDateRelativeTo(40309).
pub const LEG_PAYMENT_STREAM_INITIAL_FIXING_DATE_RELATIVE_TO: u32 = 40309;
/// LegPaymentStreamInitialFixingDateBusinessDayConvention(40310).
pub const LEG_PAYMENT_STREAM_INITIAL_FIXING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40310;
/// LegPaymentStreamInitialFixingDateBusinessCenter(40311).
pub const LEG_PAYMENT_STREAM_INITIAL_FIXING_DATE_BUSINESS_CENTER: u32 = 40311;
/// LegPaymentStreamInitialFixingDateOffsetPeriod(40312).
pub const LEG_PAYMENT_STREAM_INITIAL_FIXING_DATE_OFFSET_PERIOD: u32 = 40312;
/// LegPaymentStreamInitialFixingDateOffsetUnit(40313).
pub const LEG_PAYMENT_STREAM_INITIAL_FIXING_DATE_OFFSET_UNIT: u32 = 40313;
/// LegPaymentStreamInitialFixingDateOffsetDayType(40314).
pub const LEG_PAYMENT_STREAM_INITIAL_FIXING_DATE_OFFSET_DAY_TYPE: u32 = 40314;
/// LegPaymentStreamInitialFixingDateAdjusted(40315).
pub const LEG_PAYMENT_STREAM_INITIAL_FIXING_DATE_ADJUSTED: u32 = 40315;
/// LegPaymentStreamFixingDateRelativeTo(40316).
pub const LEG_PAYMENT_STREAM_FIXING_DATE_RELATIVE_TO: u32 = 40316;
/// LegPaymentStreamFixingDateBusinessDayConvention(40317).
pub const LEG_PAYMENT_STREAM_FIXING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40317;
/// LegPaymentStreamFixingDateBusinessCenter(40318).
pub const LEG_PAYMENT_STREAM_FIXING_DATE_BUSINESS_CENTER: u32 = 40318;
/// LegPaymentStreamFixingDateOffsetPeriod(40319).
pub const LEG_PAYMENT_STREAM_FIXING_DATE_OFFSET_PERIOD: u32 = 40319;
/// LegPaymentStreamFixingDateOffsetUnit(40320).
pub const LEG_PAYMENT_STREAM_FIXING_DATE_OFFSET_UNIT: u32 = 40320;
/// LegPaymentStreamFixingDateOffsetDayType(40321).
pub const LEG_PAYMENT_STREAM_FIXING_DATE_OFFSET_DAY_TYPE: u32 = 40321;
/// LegPaymentStreamFixingDateAdjusted(40322).
pub const LEG_PAYMENT_STREAM_FIXING_DATE_ADJUSTED: u32 = 40322;
/// LegPaymentStreamRateCutoffDateOffsetPeriod(40323).
pub const LEG_PAYMENT_STREAM_RATE_CUTOFF_DATE_OFFSET_PERIOD: u32 = 40323;
/// LegPaymentStreamRateCutoffDateOffsetUnit(40324).
pub const LEG_PAYMENT_STREAM_RATE_CUTOFF_DATE_OFFSET_UNIT: u32 = 40324;
/// LegPaymentStreamRateCutoffDateOffsetDayType(40325).
pub const LEG_PAYMENT_STREAM_RATE_CUTOFF_DATE_OFFSET_DAY_TYPE: u32 = 40325;
/// LegPaymentStreamRate(40326).
pub const LEG_PAYMENT_STREAM_RATE: u32 = 40326;
/// LegPaymentStreamFixedAmount(40327).
pub const LEG_PAYMENT_STREAM_FIXED_AMOUNT: u32 = 40327;
/// LegPaymentStreamRateOrAmountCurrency(40328).
pub const LEG_PAYMENT_STREAM_RATE_OR_AMOUNT_CURRENCY: u32 = 40328;
/// LegPaymentStreamFutureValueNotional(40329).
pub const LEG_PAYMENT_STREAM_FUTURE_VALUE_NOTIONAL: u32 = 40329;
/// LegPaymentStreamFutureValueDateAdjusted(40330).
pub const LEG_PAYMENT_STREAM_FUTURE_VALUE_DATE_ADJUSTED: u32 = 40330;
/// LegPaymentStreamRateIndex(40331).
pub const LEG_PAYMENT_STREAM_RATE_INDEX: u32 = 40331;
/// LegPaymentStreamRateIndexSource(40332).
pub const LEG_PAYMENT_STREAM_RATE_INDEX_SOURCE: u32 = 40332;
/// LegPaymentStreamRateIndexCurveUnit(40333).
pub const LEG_PAYMENT_STREAM_RATE_INDEX_CURVE_UNIT: u32 = 40333;
/// LegPaymentStreamRateIndexCurvePeriod(40334).
pub const LEG_PAYMENT_STREAM_RATE_INDEX_CURVE_PERIOD: u32 = 40334;
/// LegPaymentStreamRateMultiplier(40335).
pub const LEG_PAYMENT_STREAM_RATE_MULTIPLIER: u32 = 40335;
/// LegPaymentStreamRateSpread(40336).
pub const LEG_PAYMENT_STREAM_RATE_SPREAD: u32 = 40336;
/// LegPaymentStreamRateSpreadPositionType(40337).
pub const LEG_PAYMENT_STREAM_RATE_SPREAD_POSITION_TYPE: u32 = 40337;
/// LegPaymentStreamRateTreatment(40338).
pub const LEG_PAYMENT_STREAM_RATE_TREATMENT: u32 = 40338;
/// LegPaymentStreamCapRate(40339).
pub const LEG_PAYMENT_STREAM_CAP_RATE: u32 = 40339;
/// LegPaymentStreamCapRateBuySide(40340).
pub const LEG_PAYMENT_STREAM_CAP_RATE_BUY_SIDE: u32 = 40340;
/// LegPaymentStreamCapRateSellSide(40341).
pub const LEG_PAYMENT_STREAM_CAP_RATE_SELL_SIDE: u32 = 40341;
/// LegPaymentStreamFloorRate(40342).
pub const LEG_PAYMENT_STREAM_FLOOR_RATE: u32 = 40342;
/// LegPaymentStreamFloorRateBuySide(40343).
pub const LEG_PAYMENT_STREAM_FLOOR_RATE_BUY_SIDE: u32 = 40343;
/// LegPaymentStreamFloorRateSellSide(40344).
pub const LEG_PAYMENT_STREAM_FLOOR_RATE_SELL_SIDE: u32 = 40344;
/// LegPaymentStreamInitialRate(40345).
pub const LEG_PAYMENT_STREAM_INITIAL_RATE: u32 = 40345;
/// LegPaymentStreamFinalRateRoundingDirection(40346).
pub const LEG_PAYMENT_STREAM_FINAL_RATE_ROUNDING_DIRECTION: u32 = 40346;
/// LegPaymentStreamFinalRatePrecision(40347).
pub const LEG_PAYMENT_STREAM_FINAL_RATE_PRECISION: u32 = 40347;
/// LegPaymentStreamAveragingMethod(40348).
pub const LEG_PAYMENT_STREAM_AVERAGING_METHOD: u32 = 40348;
/// LegPaymentStreamNegativeRateTreatment(40349).
pub const LEG_PAYMENT_STREAM_NEGATIVE_RATE_TREATMENT: u32 = 40349;
/// LegPaymentStreamInflationLagPeriod(40350).
pub const LEG_PAYMENT_STREAM_INFLATION_LAG_PERIOD: u32 = 40350;
/// LegPaymentStreamInflationLagUnit(40351).
pub const LEG_PAYMENT_STREAM_INFLATION_LAG_UNIT: u32 = 40351;
/// LegPaymentStreamInflationLagDayType(40352).
pub const LEG_PAYMENT_STREAM_INFLATION_LAG_DAY_TYPE: u32 = 40352;
/// LegPaymentStreamInflationInterpolationMethod(40353).
pub const LEG_PAYMENT_STREAM_INFLATION_INTERPOLATION_METHOD: u32 = 40353;
/// LegPaymentStreamInflationIndexSource(40354).
pub const LEG_PAYMENT_STREAM_INFLATION_INDEX_SOURCE: u32 = 40354;
/// LegPaymentStreamInflationPublicationSource(40355).
pub const LEG_PAYMENT_STREAM_INFLATION_PUBLICATION_SOURCE: u32 = 40355;
/// LegPaymentStreamInflationInitialIndexLevel(40356).
pub const LEG_PAYMENT_STREAM_INFLATION_INITIAL_INDEX_LEVEL: u32 = 40356;
/// LegPaymentStreamInflationFallbackBondApplicable(40357).
pub const LEG_PAYMENT_STREAM_INFLATION_FALLBACK_BOND_APPLICABLE: u32 = 40357;
/// LegPaymentStreamFRADiscounting(40358).
pub const LEG_PAYMENT_STREAM_FRA_DISCOUNTING: u32 = 40358;
/// LegPaymentStreamNonDeliverableRefCurrency(40359).
pub const LEG_PAYMENT_STREAM_NON_DELIVERABLE_REF_CURRENCY: u32 = 40359;
/// LegPaymentStreamNonDeliverableFixingDatesBusinessDayConvention(40360).
pub const LEG_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_BUSINESS_DAY_CONVENTION: u32 = 40360;
/// LegPaymentStreamNonDeliverableFixingDatesBusinessCenter(40361).
pub const LEG_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_BUSINESS_CENTER: u32 = 40361;
/// LegPaymentStreamNonDeliverableFixingDatesRelativeTo(40362).
pub const LEG_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_RELATIVE_TO: u32 = 40362;
/// LegPaymentStreamNonDeliverableFixingDatesOffsetPeriod(40363).
pub const LEG_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_OFFSET_PERIOD: u32 = 40363;
/// LegPaymentStreamNonDeliverableFixingDatesOffsetUnit(40364).
pub const LEG_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_OFFSET_UNIT: u32 = 40364;
/// LegPaymentStreamNonDeliverableFixingDatesOffsetDayType(40365).
pub const LEG_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_OFFSET_DAY_TYPE: u32 = 40365;
/// LegSettlRateFallbackRateSource(40366).
pub const LEG_SETTL_RATE_FALLBACK_RATE_SOURCE: u32 = 40366;
/// NoLegNonDeliverableFixingDates(40367).
pub const NO_LEG_NON_DELIVERABLE_FIXING_DATES: u32 = 40367;
/// LegNonDeliverableFixingDate(40368).
pub const LEG_NON_DELIVERABLE_FIXING_DATE: u32 = 40368;
/// LegNonDeliverableFixingDateType(40369).
pub const LEG_NON_DELIVERABLE_FIXING_DATE_TYPE: u32 = 40369;
/// LegSettlRateFallbackReferencePage(40370).
pub const LEG_SETTL_RATE_FALLBACK_REFERENCE_PAGE: u32 = 40370;
/// PaymentStreamNonDeliverableSettlRateSource(40371).
pub const PAYMENT_STREAM_NON_DELIVERABLE_SETTL_RATE_SOURCE: u32 = 40371;
/// PaymentStreamNonDeliverableSettlReferencePage(40372).
pub const PAYMENT_STREAM_NON_DELIVERABLE_SETTL_REFERENCE_PAGE: u32 = 40372;
/// SettlRateFallbackRateSource(40373).
pub const SETTL_RATE_FALLBACK_RATE_SOURCE: u32 = 40373;
/// NoLegPaymentSchedules(40374).
pub const NO_LEG_PAYMENT_SCHEDULES: u32 = 40374;
/// LegPaymentScheduleType(40375).
pub const LEG_PAYMENT_SCHEDULE_TYPE: u32 = 40375;
/// LegPaymentScheduleStubType(40376).
pub const LEG_PAYMENT_SCHEDULE_STUB_TYPE: u32 = 40376;
/// LegPaymentScheduleStartDateUnadjusted(40377).
pub const LEG_PAYMENT_SCHEDULE_START_DATE_UNADJUSTED: u32 = 40377;
/// LegPaymentScheduleEndDateUnadjusted(40378).
pub const LEG_PAYMENT_SCHEDULE_END_DATE_UNADJUSTED: u32 = 40378;
/// LegPaymentSchedulePaySide(40379).
pub const LEG_PAYMENT_SCHEDULE_PAY_SIDE: u32 = 40379;
/// LegPaymentScheduleReceiveSide(40380).
pub const LEG_PAYMENT_SCHEDULE_RECEIVE_SIDE: u32 = 40380;
/// LegPaymentScheduleNotional(40381).
pub const LEG_PAYMENT_SCHEDULE_NOTIONAL: u32 = 40381;
/// LegPaymentScheduleCurrency(40382).
pub const LEG_PAYMENT_SCHEDULE_CURRENCY: u32 = 40382;
/// LegPaymentScheduleRate(40383).
pub const LEG_PAYMENT_SCHEDULE_RATE: u32 = 40383;
/// LegPaymentScheduleRateMultiplier(40384).
pub const LEG_PAYMENT_SCHEDULE_RATE_MULTIPLIER: u32 = 40384;
/// LegPaymentScheduleRateSpread(40385).
pub const LEG_PAYMENT_SCHEDULE_RATE_SPREAD: u32 = 40385;
/// LegPaymentScheduleRateSpreadPositionType(40386).
pub const LEG_PAYMENT_SCHEDULE_RATE_SPREAD_POSITION_TYPE: u32 = 40386;
/// LegPaymentScheduleRateTreatment(40387).
pub const LEG_PAYMENT_SCHEDULE_RATE_TREATMENT: u32 = 40387;
/// LegPaymentScheduleFixedAmount(40388).
pub const LEG_PAYMENT_SCHEDULE_FIXED_AMOUNT: u32 = 40388;
/// LegPaymentScheduleFixedCurrency(40389).
pub const LEG_PAYMENT_SCHEDULE_FIXED_CURRENCY: u32 = 40389;
/// LegPaymentScheduleStepFrequencyPeriod(40390).
pub const LEG_PAYMENT_SCHEDULE_STEP_FREQUENCY_PERIOD: u32 = 40390;
/// LegPaymentScheduleStepFrequencyUnit(40391).
pub const LEG_PAYMENT_SCHEDULE_STEP_FREQUENCY_UNIT: u32 = 40391;
/// LegPaymentScheduleStepOffsetValue(40392).
pub const LEG_PAYMENT_SCHEDULE_STEP_OFFSET_VALUE: u32 = 40392;
/// LegPaymentScheduleStepRate(40393).
pub const LEG_PAYMENT_SCHEDULE_STEP_RATE: u32 = 40393;
/// LegPaymentScheduleStepOffsetRate(40394).
pub const LEG_PAYMENT_SCHEDULE_STEP_OFFSET_RATE: u32 = 40394;
/// LegPaymentScheduleStepRelativeTo(40395).
pub const LEG_PAYMENT_SCHEDULE_STEP_RELATIVE_TO: u32 = 40395;
/// LegPaymentScheduleFixingDateUnadjusted(40396).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DATE_UNADJUSTED: u32 = 40396;
/// LegPaymentScheduleWeight(40397).
pub const LEG_PAYMENT_SCHEDULE_WEIGHT: u32 = 40397;
/// LegPaymentScheduleFixingDateRelativeTo(40398).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DATE_RELATIVE_TO: u32 = 40398;
/// LegPaymentScheduleFixingDateBusinessDayConvention(40399).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40399;
/// LegPaymentScheduleFixingDateBusinessCenter(40400).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DATE_BUSINESS_CENTER: u32 = 40400;
/// LegPaymentScheduleFixingDateOffsetPeriod(40401).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DATE_OFFSET_PERIOD: u32 = 40401;
/// LegPaymentScheduleFixingDateOffsetUnit(40402).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DATE_OFFSET_UNIT: u32 = 40402;
/// LegPaymentScheduleFixingDateOffsetDayType(40403).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DATE_OFFSET_DAY_TYPE: u32 = 40403;
/// LegPaymentScheduleFixingDateAdjusted(40404).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DATE_ADJUSTED: u32 = 40404;
/// LegPaymentScheduleFixingTime(40405).
pub const LEG_PAYMENT_SCHEDULE_FIXING_TIME: u32 = 40405;
/// LegPaymentScheduleFixingTimeBusinessCenter(40406).
pub const LEG_PAYMENT_SCHEDULE_FIXING_TIME_BUSINESS_CENTER: u32 = 40406;
/// LegPaymentScheduleInterimExchangePaymentDateRelativeTo(40407).
pub const LEG_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_PAYMENT_DATE_RELATIVE_TO: u32 = 40407;
/// LegPaymentScheduleInterimExchangeDatesBusinessDayConvention(40408).
pub const LEG_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_BUSINESS_DAY_CONVENTION: u32 = 40408;
/// LegPaymentScheduleInterimExchangeDatesBusinessCenter(40409).
pub const LEG_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_BUSINESS_CENTER: u32 = 40409;
/// LegPaymentScheduleInterimExchangeDatesOffsetPeriod(40410).
pub const LEG_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_OFFSET_PERIOD: u32 = 40410;
/// LegPaymentScheduleInterimExchangeDatesOffsetUnit(40411).
pub const LEG_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_OFFSET_UNIT: u32 = 40411;
/// LegPaymentScheduleInterimExchangeDatesOffsetDayType(40412).
pub const LEG_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_OFFSET_DAY_TYPE: u32 = 40412;
/// LegPaymentScheduleInterimExchangeDateAdjusted(40413).
pub const LEG_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATE_ADJUSTED: u32 = 40413;
/// NoLegPaymentScheduleRateSources(40414).
pub const NO_LEG_PAYMENT_SCHEDULE_RATE_SOURCES: u32 = 40414;
/// LegPaymentScheduleRateSource(40415).
pub const LEG_PAYMENT_SCHEDULE_RATE_SOURCE: u32 = 40415;
/// LegPaymentScheduleRateSourceType(40416).
pub const LEG_PAYMENT_SCHEDULE_RATE_SOURCE_TYPE: u32 = 40416;
/// LegPaymentScheduleReferencePage(40417).
pub const LEG_PAYMENT_SCHEDULE_REFERENCE_PAGE: u32 = 40417;
/// NoLegPaymentStubs(40418).
pub const NO_LEG_PAYMENT_STUBS: u32 = 40418;
/// LegPaymentStubType(40419).
pub const LEG_PAYMENT_STUB_TYPE: u32 = 40419;
/// LegPaymentStubLength(40420).
pub const LEG_PAYMENT_STUB_LENGTH: u32 = 40420;
/// LegPaymentStubRate(40421).
pub const LEG_PAYMENT_STUB_RATE: u32 = 40421;
/// LegPaymentStubFixedAmount(40422).
pub const LEG_PAYMENT_STUB_FIXED_AMOUNT: u32 = 40422;
/// LegPaymentStubFixedCurrency(40423).
pub const LEG_PAYMENT_STUB_FIXED_CURRENCY: u32 = 40423;
/// LegPaymentStubIndex(40424).
pub const LEG_PAYMENT_STUB_INDEX: u32 = 40424;
/// LegPaymentStubIndexSource(40425).
pub const LEG_PAYMENT_STUB_INDEX_SOURCE: u32 = 40425;
/// LegPaymentStubIndexCurvePeriod(40426).
pub const LEG_PAYMENT_STUB_INDEX_CURVE_PERIOD: u32 = 40426;
/// LegPaymentStubIndexCurveUnit(40427).
pub const LEG_PAYMENT_STUB_INDEX_CURVE_UNIT: u32 = 40427;
/// LegPaymentStubIndexRateMultiplier(40428).
pub const LEG_PAYMENT_STUB_INDEX_RATE_MULTIPLIER: u32 = 40428;
/// LegPaymentStubIndexRateSpread(40429).
pub const LEG_PAYMENT_STUB_INDEX_RATE_SPREAD: u32 = 40429;
/// LegPaymentStubIndexRateSpreadPositionType(40430).
pub const LEG_PAYMENT_STUB_INDEX_RATE_SPREAD_POSITION_TYPE: u32 = 40430;
/// LegPaymentStubIndexRateTreatment(40431).
pub const LEG_PAYMENT_STUB_INDEX_RATE_TREATMENT: u32 = 40431;
/// LegPaymentStubIndexCapRate(40432).
pub const LEG_PAYMENT_STUB_INDEX_CAP_RATE: u32 = 40432;
/// LegPaymentStubIndexCapRateBuySide(40433).
pub const LEG_PAYMENT_STUB_INDEX_CAP_RATE_BUY_SIDE: u32 = 40433;
/// LegPaymentStubIndexCapRateSellSide(40434).
pub const LEG_PAYMENT_STUB_INDEX_CAP_RATE_SELL_SIDE: u32 = 40434;
/// LegPaymentStubIndexFloorRate(40435).
pub const LEG_PAYMENT_STUB_INDEX_FLOOR_RATE: u32 = 40435;
/// LegPaymentStubIndexFloorRateBuySide(40436).
pub const LEG_PAYMENT_STUB_INDEX_FLOOR_RATE_BUY_SIDE: u32 = 40436;
/// LegPaymentStubIndexFloorRateSellSide(40437).
pub const LEG_PAYMENT_STUB_INDEX_FLOOR_RATE_SELL_SIDE: u32 = 40437;
/// LegPaymentStubIndex2(40438).
pub const LEG_PAYMENT_STUB_INDEX2: u32 = 40438;
/// LegPaymentStubIndex2Source(40439).
pub const LEG_PAYMENT_STUB_INDEX2_SOURCE: u32 = 40439;
/// LegPaymentStubIndex2CurvePeriod(40440).
pub const LEG_PAYMENT_STUB_INDEX2_CURVE_PERIOD: u32 = 40440;
/// LegPaymentStubIndex2CurveUnit(40441).
pub const LEG_PAYMENT_STUB_INDEX2_CURVE_UNIT: u32 = 40441;
/// LegPaymentStubIndex2RateMultiplier(40442).
pub const LEG_PAYMENT_STUB_INDEX2_RATE_MULTIPLIER: u32 = 40442;
/// LegPaymentStubIndex2RateSpread(40443).
pub const LEG_PAYMENT_STUB_INDEX2_RATE_SPREAD: u32 = 40443;
/// LegPaymentStubIndex2RateSpreadPositionType(40444).
pub const LEG_PAYMENT_STUB_INDEX2_RATE_SPREAD_POSITION_TYPE: u32 = 40444;
/// LegPaymentStubIndex2RateTreatment(40445).
pub const LEG_PAYMENT_STUB_INDEX2_RATE_TREATMENT: u32 = 40445;
/// LegPaymentStubIndex2CapRate(40446).
pub const LEG_PAYMENT_STUB_INDEX2_CAP_RATE: u32 = 40446;
/// LegPaymentStubIndex2FloorRate(40447).
pub const LEG_PAYMENT_STUB_INDEX2_FLOOR_RATE: u32 = 40447;
/// NoLegProvisions(40448).
pub const NO_LEG_PROVISIONS: u32 = 40448;
/// LegProvisionType(40449).
pub const LEG_PROVISION_TYPE: u32 = 40449;
/// LegProvisionDateUnadjusted(40450).
pub const LEG_PROVISION_DATE_UNADJUSTED: u32 = 40450;
/// LegProvisionDateBusinessDayConvention(40451).
pub const LEG_PROVISION_DATE_BUSINESS_DAY_CONVENTION: u32 = 40451;
/// LegProvisionDateBusinessCenter(40452).
pub const LEG_PROVISION_DATE_BUSINESS_CENTER: u32 = 40452;
/// LegProvisionDateAdjusted(40453).
pub const LEG_PROVISION_DATE_ADJUSTED: u32 = 40453;
/// LegProvisionDateTenorPeriod(40454).
pub const LEG_PROVISION_DATE_TENOR_PERIOD: u32 = 40454;
/// LegProvisionDateTenorUnit(40455).
pub const LEG_PROVISION_DATE_TENOR_UNIT: u32 = 40455;
/// LegProvisionCalculationAgent(40456).
pub const LEG_PROVISION_CALCULATION_AGENT: u32 = 40456;
/// LegProvisionOptionSinglePartyBuyerSide(40457).
pub const LEG_PROVISION_OPTION_SINGLE_PARTY_BUYER_SIDE: u32 = 40457;
/// LegProvisionOptionSinglePartySellerSide(40458).
pub const LEG_PROVISION_OPTION_SINGLE_PARTY_SELLER_SIDE: u32 = 40458;
/// LegProvisionOptionExerciseStyle(40459).
pub const LEG_PROVISION_OPTION_EXERCISE_STYLE: u32 = 40459;
/// LegProvisionOptionExerciseMultipleNotional(40460).
pub const LEG_PROVISION_OPTION_EXERCISE_MULTIPLE_NOTIONAL: u32 = 40460;
/// LegProvisionOptionExerciseMinimumNotional(40461).
pub const LEG_PROVISION_OPTION_EXERCISE_MINIMUM_NOTIONAL: u32 = 40461;
/// LegProvisionOptionExerciseMaximumNotional(40462).
pub const LEG_PROVISION_OPTION_EXERCISE_MAXIMUM_NOTIONAL: u32 = 40462;
/// LegProvisionOptionMinimumNumber(40463).
pub const LEG_PROVISION_OPTION_MINIMUM_NUMBER: u32 = 40463;
/// LegProvisionOptionMaximumNumber(40464).
pub const LEG_PROVISION_OPTION_MAXIMUM_NUMBER: u32 = 40464;
/// LegProvisionOptionExerciseConfirmation(40465).
pub const LEG_PROVISION_OPTION_EXERCISE_CONFIRMATION: u32 = 40465;
/// LegProvisionCashSettlMethod(40466).
pub const LEG_PROVISION_CASH_SETTL_METHOD: u32 = 40466;
/// LegProvisionCashSettlCurrency(40467).
pub const LEG_PROVISION_CASH_SETTL_CURRENCY: u32 = 40467;
/// LegProvisionCashSettlCurrency2(40468).
pub const LEG_PROVISION_CASH_SETTL_CURRENCY2: u32 = 40468;
/// LegProvisionCashSettlQuoteType(40469).
pub const LEG_PROVISION_CASH_SETTL_QUOTE_TYPE: u32 = 40469;
/// LegProvisionCashSettlQuoteSource(40470).
pub const LEG_PROVISION_CASH_SETTL_QUOTE_SOURCE: u32 = 40470;
/// BusinessCenter(40471).
pub const BUSINESS_CENTER: u32 = 40471;
/// LegProvisionText(40472).
pub const LEG_PROVISION_TEXT: u32 = 40472;
/// NoLegProvisionCashSettlPaymentDates(40473).
pub const NO_LEG_PROVISION_CASH_SETTL_PAYMENT_DATES: u32 = 40473;
/// LegProvisionCashSettlPaymentDate(40474).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE: u32 = 40474;
/// LegProvisionCashSettlPaymentDateType(40475).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_TYPE: u32 = 40475;
/// LegProvisionOptionExerciseBusinessDayConvention(40476).
pub const LEG_PROVISION_OPTION_EXERCISE_BUSINESS_DAY_CONVENTION: u32 = 40476;
/// LegProvisionOptionExerciseBusinessCenter(40477).
pub const LEG_PROVISION_OPTION_EXERCISE_BUSINESS_CENTER: u32 = 40477;
/// LegProvisionOptionExerciseEarliestDateOffsetPeriod(40478).
pub const LEG_PROVISION_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_PERIOD: u32 = 40478;
/// LegProvisionOptionExerciseEarliestDateOffsetUnit(40479).
pub const LEG_PROVISION_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_UNIT: u32 = 40479;
/// LegProvisionOptionExerciseFrequencyPeriod(40480).
pub const LEG_PROVISION_OPTION_EXERCISE_FREQUENCY_PERIOD: u32 = 40480;
/// LegProvisionOptionExerciseFrequencyUnit(40481).
pub const LEG_PROVISION_OPTION_EXERCISE_FREQUENCY_UNIT: u32 = 40481;
/// LegProvisionOptionExerciseStartDateUnadjusted(40482).
pub const LEG_PROVISION_OPTION_EXERCISE_START_DATE_UNADJUSTED: u32 = 40482;
/// LegProvisionOptionExerciseStartDateRelativeTo(40483).
pub const LEG_PROVISION_OPTION_EXERCISE_START_DATE_RELATIVE_TO: u32 = 40483;
/// LegProvisionOptionExerciseStartDateOffsetPeriod(40484).
pub const LEG_PROVISION_OPTION_EXERCISE_START_DATE_OFFSET_PERIOD: u32 = 40484;
/// LegProvisionOptionExerciseStartDateOffsetUnit(40485).
pub const LEG_PROVISION_OPTION_EXERCISE_START_DATE_OFFSET_UNIT: u32 = 40485;
/// LegProvisionOptionExerciseStartDateOffsetDayType(40486).
pub const LEG_PROVISION_OPTION_EXERCISE_START_DATE_OFFSET_DAY_TYPE: u32 = 40486;
/// LegProvisionOptionExerciseStartDateAdjusted(40487).
pub const LEG_PROVISION_OPTION_EXERCISE_START_DATE_ADJUSTED: u32 = 40487;
/// LegProvisionOptionExercisePeriodSkip(40488).
pub const LEG_PROVISION_OPTION_EXERCISE_PERIOD_SKIP: u32 = 40488;
/// LegProvisionOptionExerciseBoundsFirstDateUnadjusted(40489).
pub const LEG_PROVISION_OPTION_EXERCISE_BOUNDS_FIRST_DATE_UNADJUSTED: u32 = 40489;
/// LegProvisionOptionExerciseBoundsLastDateUnadjusted(40490).
pub const LEG_PROVISION_OPTION_EXERCISE_BOUNDS_LAST_DATE_UNADJUSTED: u32 = 40490;
/// LegProvisionOptionExerciseEarliestTime(40491).
pub const LEG_PROVISION_OPTION_EXERCISE_EARLIEST_TIME: u32 = 40491;
/// LegProvisionOptionExerciseEarliestTimeBusinessCenter(40492).
pub const LEG_PROVISION_OPTION_EXERCISE_EARLIEST_TIME_BUSINESS_CENTER: u32 = 40492;
/// LegProvisionOptionExerciseLatestTime(40493).
pub const LEG_PROVISION_OPTION_EXERCISE_LATEST_TIME: u32 = 40493;
/// LegProvisionOptionExerciseLatestTimeBusinessCenter(40494).
pub const LEG_PROVISION_OPTION_EXERCISE_LATEST_TIME_BUSINESS_CENTER: u32 = 40494;
/// NoLegProvisionOptionExerciseFixedDates(40495).
pub const NO_LEG_PROVISION_OPTION_EXERCISE_FIXED_DATES: u32 = 40495;
/// LegProvisionOptionExerciseFixedDate(40496).
pub const LEG_PROVISION_OPTION_EXERCISE_FIXED_DATE: u32 = 40496;
/// LegProvisionOptionExerciseFixedDateType(40497).
pub const LEG_PROVISION_OPTION_EXERCISE_FIXED_DATE_TYPE: u32 = 40497;
/// LegProvisionOptionExpirationDateUnadjusted(40498).
pub const LEG_PROVISION_OPTION_EXPIRATION_DATE_UNADJUSTED: u32 = 40498;
/// LegProvisionOptionExpirationDateBusinessDayConvention(40499).
pub const LEG_PROVISION_OPTION_EXPIRATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 40499;
/// LegProvisionOptionExpirationDateBusinessCenter(40500).
pub const LEG_PROVISION_OPTION_EXPIRATION_DATE_BUSINESS_CENTER: u32 = 40500;
/// LegProvisionOptionExpirationDateRelativeTo(40501).
pub const LEG_PROVISION_OPTION_EXPIRATION_DATE_RELATIVE_TO: u32 = 40501;
/// LegProvisionOptionExpirationDateOffsetPeriod(40502).
pub const LEG_PROVISION_OPTION_EXPIRATION_DATE_OFFSET_PERIOD: u32 = 40502;
/// LegProvisionOptionExpirationDateOffsetUnit(40503).
pub const LEG_PROVISION_OPTION_EXPIRATION_DATE_OFFSET_UNIT: u32 = 40503;
/// LegProvisionOptionExpirationDateOffsetDayType(40504).
pub const LEG_PROVISION_OPTION_EXPIRATION_DATE_OFFSET_DAY_TYPE: u32 = 40504;
/// LegProvisionOptionExpirationDateAdjusted(40505).
pub const LEG_PROVISION_OPTION_EXPIRATION_DATE_ADJUSTED: u32 = 40505;
/// LegProvisionOptionExpirationTime(40506).
pub const LEG_PROVISION_OPTION_EXPIRATION_TIME: u32 = 40506;
/// LegProvisionOptionExpirationTimeBusinessCenter(40507).
pub const LEG_PROVISION_OPTION_EXPIRATION_TIME_BUSINESS_CENTER: u32 = 40507;
/// LegProvisionOptionRelevantUnderlyingDateUnadjusted(40508).
pub const LEG_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_UNADJUSTED: u32 = 40508;
/// LegProvisionOptionRelevantUnderlyingDateBusinessDayConvention(40509).
pub const LEG_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40509;
/// LegProvisionOptionRelevantUnderlyingDateBusinessCenter(40510).
pub const LEG_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_BUSINESS_CENTER: u32 = 40510;
/// LegProvisionOptionRelevantUnderlyingDateRelativeTo(40511).
pub const LEG_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_RELATIVE_TO: u32 = 40511;
/// LegProvisionOptionRelevantUnderlyingDateOffsetPeriod(40512).
pub const LEG_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_OFFSET_PERIOD: u32 = 40512;
/// LegProvisionOptionRelevantUnderlyingDateOffsetUnit(40513).
pub const LEG_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_OFFSET_UNIT: u32 = 40513;
/// LegProvisionOptionRelevantUnderlyingDateOffsetDayType(40514).
pub const LEG_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_OFFSET_DAY_TYPE: u32 = 40514;
/// LegProvisionOptionRelevantUnderlyingDateAdjusted(40515).
pub const LEG_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_ADJUSTED: u32 = 40515;
/// LegProvisionCashSettlPaymentDateBusinessDayConvention(40516).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 40516;
/// LegProvisionCashSettlPaymentDateBusinessCenter(40517).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_BUSINESS_CENTER: u32 = 40517;
/// LegProvisionCashSettlPaymentDateRelativeTo(40518).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_RELATIVE_TO: u32 = 40518;
/// LegProvisionCashSettlPaymentDateOffsetPeriod(40519).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_OFFSET_PERIOD: u32 = 40519;
/// LegProvisionCashSettlPaymentDateOffsetUnit(40520).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_OFFSET_UNIT: u32 = 40520;
/// LegProvisionCashSettlPaymentDateOffsetDayType(40521).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 40521;
/// LegProvisionCashSettlPaymentDateRangeFirst(40522).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_RANGE_FIRST: u32 = 40522;
/// LegProvisionCashSettlPaymentDateRangeLast(40523).
pub const LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_RANGE_LAST: u32 = 40523;
/// LegProvisionCashSettlValueTime(40524).
pub const LEG_PROVISION_CASH_SETTL_VALUE_TIME: u32 = 40524;
/// LegProvisionCashSettlValueTimeBusinessCenter(40525).
pub const LEG_PROVISION_CASH_SETTL_VALUE_TIME_BUSINESS_CENTER: u32 = 40525;
/// LegProvisionCashSettlValueDateBusinessDayConvention(40526).
pub const LEG_PROVISION_CASH_SETTL_VALUE_DATE_BUSINESS_DAY_CONVENTION: u32 = 40526;
/// LegProvisionCashSettlValueDateBusinessCenter(40527).
pub const LEG_PROVISION_CASH_SETTL_VALUE_DATE_BUSINESS_CENTER: u32 = 40527;
/// LegProvisionCashSettlValueDateRelativeTo(40528).
pub const LEG_PROVISION_CASH_SETTL_VALUE_DATE_RELATIVE_TO: u32 = 40528;
/// LegProvisionCashSettlValueDateOffsetPeriod(40529).
pub const LEG_PROVISION_CASH_SETTL_VALUE_DATE_OFFSET_PERIOD: u32 = 40529;
/// LegProvisionCashSettlValueDateOffsetUnit(40530).
pub const LEG_PROVISION_CASH_SETTL_VALUE_DATE_OFFSET_UNIT: u32 = 40530;
/// LegProvisionCashSettlValueDateOffsetDayType(40531).
pub const LEG_PROVISION_CASH_SETTL_VALUE_DATE_OFFSET_DAY_TYPE: u32 = 40531;
/// LegProvisionCashSettlValueDateAdjusted(40532).
pub const LEG_PROVISION_CASH_SETTL_VALUE_DATE_ADJUSTED: u32 = 40532;
/// NoLegProvisionPartyIDs(40533).
pub const NO_LEG_PROVISION_PARTY_IDS: u32 = 40533;
/// LegProvisionPartyID(40534).
pub const LEG_PROVISION_PARTY_ID: u32 = 40534;
/// LegProvisionPartyIDSource(40535).
pub const LEG_PROVISION_PARTY_ID_SOURCE: u32 = 40535;
/// LegProvisionPartyRole(40536).
pub const LEG_PROVISION_PARTY_ROLE: u32 = 40536;
/// NoLegProvisionPartySubIDs(40537).
pub const NO_LEG_PROVISION_PARTY_SUB_IDS: u32 = 40537;
/// LegProvisionPartySubID(40538).
pub const LEG_PROVISION_PARTY_SUB_ID: u32 = 40538;
/// LegProvisionPartySubIDType(40539).
pub const LEG_PROVISION_PARTY_SUB_ID_TYPE: u32 = 40539;
/// NoUnderlyingStreams(40540).
pub const NO_UNDERLYING_STREAMS: u32 = 40540;
/// UnderlyingStreamType(40541).
pub const UNDERLYING_STREAM_TYPE: u32 = 40541;
/// UnderlyingStreamDesc(40542).
pub const UNDERLYING_STREAM_DESC: u32 = 40542;
/// UnderlyingStreamPaySide(40543).
pub const UNDERLYING_STREAM_PAY_SIDE: u32 = 40543;
/// UnderlyingStreamReceiveSide(40544).
pub const UNDERLYING_STREAM_RECEIVE_SIDE: u32 = 40544;
/// UnderlyingStreamNotional(40545).
pub const UNDERLYING_STREAM_NOTIONAL: u32 = 40545;
/// UnderlyingStreamCurrency(40546).
pub const UNDERLYING_STREAM_CURRENCY: u32 = 40546;
/// UnderlyingStreamText(40547).
pub const UNDERLYING_STREAM_TEXT: u32 = 40547;
/// UnderlyingStreamTerminationDateUnadjusted(40548).
pub const UNDERLYING_STREAM_TERMINATION_DATE_UNADJUSTED: u32 = 40548;
/// UnderlyingStreamTerminationDateBusinessDayConvention(40549).
pub const UNDERLYING_STREAM_TERMINATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 40549;
/// UnderlyingStreamTerminationDateBusinessCenter(40550).
pub const UNDERLYING_STREAM_TERMINATION_DATE_BUSINESS_CENTER: u32 = 40550;
/// UnderlyingStreamTerminationDateRelativeTo(40551).
pub const UNDERLYING_STREAM_TERMINATION_DATE_RELATIVE_TO: u32 = 40551;
/// UnderlyingStreamTerminationDateOffsetPeriod(40552).
pub const UNDERLYING_STREAM_TERMINATION_DATE_OFFSET_PERIOD: u32 = 40552;
/// UnderlyingStreamTerminationDateOffsetUnit(40553).
pub const UNDERLYING_STREAM_TERMINATION_DATE_OFFSET_UNIT: u32 = 40553;
/// UnderlyingStreamTerminationDateOffsetDayType(40554).
pub const UNDERLYING_STREAM_TERMINATION_DATE_OFFSET_DAY_TYPE: u32 = 40554;
/// UnderlyingStreamTerminationDateAdjusted(40555).
pub const UNDERLYING_STREAM_TERMINATION_DATE_ADJUSTED: u32 = 40555;
/// UnderlyingStreamCalculationPeriodBusinessDayConvention(40556).
pub const UNDERLYING_STREAM_CALCULATION_PERIOD_BUSINESS_DAY_CONVENTION: u32 = 40556;
/// UnderlyingStreamCalculationPeriodBusinessCenter(40557).
pub const UNDERLYING_STREAM_CALCULATION_PERIOD_BUSINESS_CENTER: u32 = 40557;
/// UnderlyingStreamFirstPeriodStartDateUnadjusted(40558).
pub const UNDERLYING_STREAM_FIRST_PERIOD_START_DATE_UNADJUSTED: u32 = 40558;
/// UnderlyingStreamFirstPeriodStartDateBusinessDayConvention(40559).
pub const UNDERLYING_STREAM_FIRST_PERIOD_START_DATE_BUSINESS_DAY_CONVENTION: u32 = 40559;
/// UnderlyingStreamFirstPeriodStartDateBusinessCenter(40560).
pub const UNDERLYING_STREAM_FIRST_PERIOD_START_DATE_BUSINESS_CENTER: u32 = 40560;
/// UnderlyingStreamFirstPeriodStartDateAdjusted(40561).
pub const UNDERLYING_STREAM_FIRST_PERIOD_START_DATE_ADJUSTED: u32 = 40561;
/// UnderlyingStreamFirstRegularPeriodStartDateUnadjusted(40562).
pub const UNDERLYING_STREAM_FIRST_REGULAR_PERIOD_START_DATE_UNADJUSTED: u32 = 40562;
/// UnderlyingStreamFirstCompoundingPeriodEndDateUnadjusted(40563).
pub const UNDERLYING_STREAM_FIRST_COMPOUNDING_PERIOD_END_DATE_UNADJUSTED: u32 = 40563;
/// UnderlyingStreamLastRegularPeriodEndDateUnadjusted(40564).
pub const UNDERLYING_STREAM_LAST_REGULAR_PERIOD_END_DATE_UNADJUSTED: u32 = 40564;
/// UnderlyingStreamCalculationFrequencyPeriod(40565).
pub const UNDERLYING_STREAM_CALCULATION_FREQUENCY_PERIOD: u32 = 40565;
/// UnderlyingStreamCalculationFrequencyUnit(40566).
pub const UNDERLYING_STREAM_CALCULATION_FREQUENCY_UNIT: u32 = 40566;
/// UnderlyingStreamCalculationRollConvention(40567).
pub const UNDERLYING_STREAM_CALCULATION_ROLL_CONVENTION: u32 = 40567;
/// UnderlyingPaymentStreamType(40568).
pub const UNDERLYING_PAYMENT_STREAM_TYPE: u32 = 40568;
/// UnderlyingPaymentStreamMarketRate(40569).
pub const UNDERLYING_PAYMENT_STREAM_MARKET_RATE: u32 = 40569;
/// UnderlyingPaymentStreamDelayIndicator(40570).
pub const UNDERLYING_PAYMENT_STREAM_DELAY_INDICATOR: u32 = 40570;
/// UnderlyingPaymentStreamSettlCurrency(40571).
pub const UNDERLYING_PAYMENT_STREAM_SETTL_CURRENCY: u32 = 40571;
/// UnderlyingPaymentStreamDayCount(40572).
pub const UNDERLYING_PAYMENT_STREAM_DAY_COUNT: u32 = 40572;
/// UnderlyingPaymentStreamAccrualDays(40573).
pub const UNDERLYING_PAYMENT_STREAM_ACCRUAL_DAYS: u32 = 40573;
/// UnderlyingPaymentStreamDiscountType(40574).
pub const UNDERLYING_PAYMENT_STREAM_DISCOUNT_TYPE: u32 = 40574;
/// UnderlyingPaymentStreamDiscountRate(40575).
pub const UNDERLYING_PAYMENT_STREAM_DISCOUNT_RATE: u32 = 40575;
/// UnderlyingPaymentStreamDiscountRateDayCount(40576).
pub const UNDERLYING_PAYMENT_STREAM_DISCOUNT_RATE_DAY_COUNT: u32 = 40576;
/// UnderlyingPaymentStreamCompoundingMethod(40577).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_METHOD: u32 = 40577;
/// UnderlyingPaymentStreamInitialPrincipalExchangeIndicator(40578).
pub const UNDERLYING_PAYMENT_STREAM_INITIAL_PRINCIPAL_EXCHANGE_INDICATOR: u32 = 40578;
/// UnderlyingPaymentStreamInterimPrincipalExchangeIndicator(40579).
pub const UNDERLYING_PAYMENT_STREAM_INTERIM_PRINCIPAL_EXCHANGE_INDICATOR: u32 = 40579;
/// UnderlyingPaymentStreamFinalPrincipalExchangeIndicator(40580).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_PRINCIPAL_EXCHANGE_INDICATOR: u32 = 40580;
/// UnderlyingPaymentStreamPaymentDateBusinessDayConvention(40581).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 40581;
/// UnderlyingPaymentStreamPaymentDateBusinessCenter(40582).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_DATE_BUSINESS_CENTER: u32 = 40582;
/// UnderlyingPaymentStreamPaymentFrequencyPeriod(40583).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_FREQUENCY_PERIOD: u32 = 40583;
/// UnderlyingPaymentStreamPaymentFrequencyUnit(40584).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_FREQUENCY_UNIT: u32 = 40584;
/// UnderlyingPaymentStreamPaymentRollConvention(40585).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_ROLL_CONVENTION: u32 = 40585;
/// UnderlyingPaymentStreamFirstPaymentDateUnadjusted(40586).
pub const UNDERLYING_PAYMENT_STREAM_FIRST_PAYMENT_DATE_UNADJUSTED: u32 = 40586;
/// UnderlyingPaymentStreamLastRegularPaymentDateUnadjusted(40587).
pub const UNDERLYING_PAYMENT_STREAM_LAST_REGULAR_PAYMENT_DATE_UNADJUSTED: u32 = 40587;
/// UnderlyingPaymentStreamPaymentDateRelativeTo(40588).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_DATE_RELATIVE_TO: u32 = 40588;
/// UnderlyingPaymentStreamPaymentDateOffsetPeriod(40589).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_DATE_OFFSET_PERIOD: u32 = 40589;
/// UnderlyingPaymentStreamPaymentDateOffsetUnit(40590).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_DATE_OFFSET_UNIT: u32 = 40590;
/// UnderlyingPaymentStreamPaymentDateOffsetDayType(40591).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 40591;
/// UnderlyingPaymentStreamResetDateRelativeTo(40592).
pub const UNDERLYING_PAYMENT_STREAM_RESET_DATE_RELATIVE_TO: u32 = 40592;
/// UnderlyingPaymentStreamResetDateBusinessDayConvention(40593).
pub const UNDERLYING_PAYMENT_STREAM_RESET_DATE_BUSINESS_DAY_CONVENTION: u32 = 40593;
/// UnderlyingPaymentStreamResetDateBusinessCenter(40594).
pub const UNDERLYING_PAYMENT_STREAM_RESET_DATE_BUSINESS_CENTER: u32 = 40594;
/// UnderlyingPaymentStreamResetFrequencyPeriod(40595).
pub const UNDERLYING_PAYMENT_STREAM_RESET_FREQUENCY_PERIOD: u32 = 40595;
/// UnderlyingPaymentStreamResetFrequencyUnit(40596).
pub const UNDERLYING_PAYMENT_STREAM_RESET_FREQUENCY_UNIT: u32 = 40596;
/// UnderlyingPaymentStreamResetWeeklyRollConvention(40597).
pub const UNDERLYING_PAYMENT_STREAM_RESET_WEEKLY_ROLL_CONVENTION: u32 = 40597;
/// UnderlyingPaymentStreamInitialFixingDateRelativeTo(40598).
pub const UNDERLYING_PAYMENT_STREAM_INITIAL_FIXING_DATE_RELATIVE_TO: u32 = 40598;
/// UnderlyingPaymentStreamInitialFixingDateBusinessDayConvention(40599).
pub const UNDERLYING_PAYMENT_STREAM_INITIAL_FIXING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40599;
/// UnderlyingPaymentStreamInitialFixingDateBusinessCenter(40600).
pub const UNDERLYING_PAYMENT_STREAM_INITIAL_FIXING_DATE_BUSINESS_CENTER: u32 = 40600;
/// UnderlyingPaymentStreamInitialFixingDateOffsetPeriod(40601).
pub const UNDERLYING_PAYMENT_STREAM_INITIAL_FIXING_DATE_OFFSET_PERIOD: u32 = 40601;
/// UnderlyingPaymentStreamInitialFixingDateOffsetUnit(40602).
pub const UNDERLYING_PAYMENT_STREAM_INITIAL_FIXING_DATE_OFFSET_UNIT: u32 = 40602;
/// UnderlyingPaymentStreamInitialFixingDateOffsetDayType(40603).
pub const UNDERLYING_PAYMENT_STREAM_INITIAL_FIXING_DATE_OFFSET_DAY_TYPE: u32 = 40603;
/// UnderlyingPaymentStreamInitialFixingDateAdjusted(40604).
pub const UNDERLYING_PAYMENT_STREAM_INITIAL_FIXING_DATE_ADJUSTED: u32 = 40604;
/// UnderlyingPaymentStreamFixingDateRelativeTo(40605).
pub const UNDERLYING_PAYMENT_STREAM_FIXING_DATE_RELATIVE_TO: u32 = 40605;
/// UnderlyingPaymentStreamFixingDateBusinessDayConvention(40606).
pub const UNDERLYING_PAYMENT_STREAM_FIXING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40606;
/// UnderlyingPaymentStreamFixingDateBusinessCenter(40607).
pub const UNDERLYING_PAYMENT_STREAM_FIXING_DATE_BUSINESS_CENTER: u32 = 40607;
/// UnderlyingPaymentStreamFixingDateOffsetPeriod(40608).
pub const UNDERLYING_PAYMENT_STREAM_FIXING_DATE_OFFSET_PERIOD: u32 = 40608;
/// UnderlyingPaymentStreamFixingDateOffsetUnit(40609).
pub const UNDERLYING_PAYMENT_STREAM_FIXING_DATE_OFFSET_UNIT: u32 = 40609;
/// UnderlyingPaymentStreamFixingDateOffsetDayType(40610).
pub const UNDERLYING_PAYMENT_STREAM_FIXING_DATE_OFFSET_DAY_TYPE: u32 = 40610;
/// UnderlyingPaymentStreamFixingDateAdjusted(40611).
pub const UNDERLYING_PAYMENT_STREAM_FIXING_DATE_ADJUSTED: u32 = 40611;
/// UnderlyingPaymentStreamRateCutoffDateOffsetPeriod(40612).
pub const UNDERLYING_PAYMENT_STREAM_RATE_CUTOFF_DATE_OFFSET_PERIOD: u32 = 40612;
/// UnderlyingPaymentStreamRateCutoffDateOffsetUnit(40613).
pub const UNDERLYING_PAYMENT_STREAM_RATE_CUTOFF_DATE_OFFSET_UNIT: u32 = 40613;
/// UnderlyingPaymentStreamRateCutoffDateOffsetDayType(40614).
pub const UNDERLYING_PAYMENT_STREAM_RATE_CUTOFF_DATE_OFFSET_DAY_TYPE: u32 = 40614;
/// UnderlyingPaymentStreamRate(40615).
pub const UNDERLYING_PAYMENT_STREAM_RATE: u32 = 40615;
/// UnderlyingPaymentStreamFixedAmount(40616).
pub const UNDERLYING_PAYMENT_STREAM_FIXED_AMOUNT: u32 = 40616;
/// UnderlyingPaymentStreamRateOrAmountCurrency(40617).
pub const UNDERLYING_PAYMENT_STREAM_RATE_OR_AMOUNT_CURRENCY: u32 = 40617;
/// UnderlyingPaymentStreamFutureValueNotional(40618).
pub const UNDERLYING_PAYMENT_STREAM_FUTURE_VALUE_NOTIONAL: u32 = 40618;
/// UnderlyingPaymentStreamFutureValueDateAdjusted(40619).
pub const UNDERLYING_PAYMENT_STREAM_FUTURE_VALUE_DATE_ADJUSTED: u32 = 40619;
/// UnderlyingPaymentStreamRateIndex(40620).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX: u32 = 40620;
/// UnderlyingPaymentStreamRateIndexSource(40621).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX_SOURCE: u32 = 40621;
/// UnderlyingPaymentStreamRateIndexCurveUnit(40622).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX_CURVE_UNIT: u32 = 40622;
/// UnderlyingPaymentStreamRateIndexCurvePeriod(40623).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX_CURVE_PERIOD: u32 = 40623;
/// UnderlyingPaymentStreamRateMultiplier(40624).
pub const UNDERLYING_PAYMENT_STREAM_RATE_MULTIPLIER: u32 = 40624;
/// UnderlyingPaymentStreamRateSpread(40625).
pub const UNDERLYING_PAYMENT_STREAM_RATE_SPREAD: u32 = 40625;
/// UnderlyingPaymentStreamRateSpreadPositionType(40626).
pub const UNDERLYING_PAYMENT_STREAM_RATE_SPREAD_POSITION_TYPE: u32 = 40626;
/// UnderlyingPaymentStreamRateTreatment(40627).
pub const UNDERLYING_PAYMENT_STREAM_RATE_TREATMENT: u32 = 40627;
/// UnderlyingPaymentStreamCapRate(40628).
pub const UNDERLYING_PAYMENT_STREAM_CAP_RATE: u32 = 40628;
/// UnderlyingPaymentStreamCapRateBuySide(40629).
pub const UNDERLYING_PAYMENT_STREAM_CAP_RATE_BUY_SIDE: u32 = 40629;
/// UnderlyingPaymentStreamCapRateSellSide(40630).
pub const UNDERLYING_PAYMENT_STREAM_CAP_RATE_SELL_SIDE: u32 = 40630;
/// UnderlyingPaymentStreamFloorRate(40631).
pub const UNDERLYING_PAYMENT_STREAM_FLOOR_RATE: u32 = 40631;
/// UnderlyingPaymentStreamFloorRateBuySide(40632).
pub const UNDERLYING_PAYMENT_STREAM_FLOOR_RATE_BUY_SIDE: u32 = 40632;
/// UnderlyingPaymentStreamFloorRateSellSide(40633).
pub const UNDERLYING_PAYMENT_STREAM_FLOOR_RATE_SELL_SIDE: u32 = 40633;
/// UnderlyingPaymentStreamInitialRate(40634).
pub const UNDERLYING_PAYMENT_STREAM_INITIAL_RATE: u32 = 40634;
/// UnderlyingPaymentStreamFinalRateRoundingDirection(40635).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_RATE_ROUNDING_DIRECTION: u32 = 40635;
/// UnderlyingPaymentStreamFinalRatePrecision(40636).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_RATE_PRECISION: u32 = 40636;
/// UnderlyingPaymentStreamAveragingMethod(40637).
pub const UNDERLYING_PAYMENT_STREAM_AVERAGING_METHOD: u32 = 40637;
/// UnderlyingPaymentStreamNegativeRateTreatment(40638).
pub const UNDERLYING_PAYMENT_STREAM_NEGATIVE_RATE_TREATMENT: u32 = 40638;
/// UnderlyingPaymentStreamInflationLagPeriod(40639).
pub const UNDERLYING_PAYMENT_STREAM_INFLATION_LAG_PERIOD: u32 = 40639;
/// UnderlyingPaymentStreamInflationLagUnit(40640).
pub const UNDERLYING_PAYMENT_STREAM_INFLATION_LAG_UNIT: u32 = 40640;
/// UnderlyingPaymentStreamInflationLagDayType(40641).
pub const UNDERLYING_PAYMENT_STREAM_INFLATION_LAG_DAY_TYPE: u32 = 40641;
/// UnderlyingPaymentStreamInflationInterpolationMethod(40642).
pub const UNDERLYING_PAYMENT_STREAM_INFLATION_INTERPOLATION_METHOD: u32 = 40642;
/// UnderlyingPaymentStreamInflationIndexSource(40643).
pub const UNDERLYING_PAYMENT_STREAM_INFLATION_INDEX_SOURCE: u32 = 40643;
/// UnderlyingPaymentStreamInflationPublicationSource(40644).
pub const UNDERLYING_PAYMENT_STREAM_INFLATION_PUBLICATION_SOURCE: u32 = 40644;
/// UnderlyingPaymentStreamInflationInitialIndexLevel(40645).
pub const UNDERLYING_PAYMENT_STREAM_INFLATION_INITIAL_INDEX_LEVEL: u32 = 40645;
/// UnderlyingPaymentStreamInflationFallbackBondApplicable(40646).
pub const UNDERLYING_PAYMENT_STREAM_INFLATION_FALLBACK_BOND_APPLICABLE: u32 = 40646;
/// UnderlyingPaymentStreamFRADiscounting(40647).
pub const UNDERLYING_PAYMENT_STREAM_FRA_DISCOUNTING: u32 = 40647;
/// UnderlyingPaymentStreamNonDeliverableRefCurrency(40648).
pub const UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_REF_CURRENCY: u32 = 40648;
/// UnderlyingPaymentStreamNonDeliverableFixingDatesBizDayConvention(40649).
pub const UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_BIZ_DAY_CONVENTION: u32 = 40649;
/// UnderlyingPaymentStreamNonDeliverableFixingDatesBusinessCenter(40650).
pub const UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_BUSINESS_CENTER: u32 = 40650;
/// UnderlyingPaymentStreamNonDeliverableFixingDatesRelativeTo(40651).
pub const UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_RELATIVE_TO: u32 = 40651;
/// UnderlyingPaymentStreamNonDeliverableFixingDatesOffsetPeriod(40652).
pub const UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_OFFSET_PERIOD: u32 = 40652;
/// UnderlyingPaymentStreamNonDeliverableFixingDatesOffsetUnit(40653).
pub const UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_OFFSET_UNIT: u32 = 40653;
/// UnderlyingPaymentStreamNonDeliverableFixingDatesOffsetDayType(40654).
pub const UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_OFFSET_DAY_TYPE: u32 = 40654;
/// SettlRateFallbackReferencePage(40655).
pub const SETTL_RATE_FALLBACK_REFERENCE_PAGE: u32 = 40655;
/// NoUnderlyingNonDeliverableFixingDates(40656).
pub const NO_UNDERLYING_NON_DELIVERABLE_FIXING_DATES: u32 = 40656;
/// UnderlyingNonDeliverableFixingDate(40657).
pub const UNDERLYING_NON_DELIVERABLE_FIXING_DATE: u32 = 40657;
/// UnderlyingNonDeliverableFixingDateType(40658).
pub const UNDERLYING_NON_DELIVERABLE_FIXING_DATE_TYPE: u32 = 40658;
/// NoUnderlyingSettlRateFallbacks(40659).
pub const NO_UNDERLYING_SETTL_RATE_FALLBACKS: u32 = 40659;
/// UnderlyingSettlRatePostponementMaximumDays(40660).
pub const UNDERLYING_SETTL_RATE_POSTPONEMENT_MAXIMUM_DAYS: u32 = 40660;
/// UnderlyingPaymentStreamNonDeliverableSettlRateSource(40661).
pub const UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_SETTL_RATE_SOURCE: u32 = 40661;
/// UnderlyingSettlRatePostponementSurvey(40662).
pub const UNDERLYING_SETTL_RATE_POSTPONEMENT_SURVEY: u32 = 40662;
/// UnderlyingSettlRatePostponementCalculationAgent(40663).
pub const UNDERLYING_SETTL_RATE_POSTPONEMENT_CALCULATION_AGENT: u32 = 40663;
/// NoUnderlyingPaymentSchedules(40664).
pub const NO_UNDERLYING_PAYMENT_SCHEDULES: u32 = 40664;
/// UnderlyingPaymentScheduleType(40665).
pub const UNDERLYING_PAYMENT_SCHEDULE_TYPE: u32 = 40665;
/// UnderlyingPaymentScheduleStubType(40666).
pub const UNDERLYING_PAYMENT_SCHEDULE_STUB_TYPE: u32 = 40666;
/// UnderlyingPaymentScheduleStartDateUnadjusted(40667).
pub const UNDERLYING_PAYMENT_SCHEDULE_START_DATE_UNADJUSTED: u32 = 40667;
/// UnderlyingPaymentScheduleEndDateUnadjusted(40668).
pub const UNDERLYING_PAYMENT_SCHEDULE_END_DATE_UNADJUSTED: u32 = 40668;
/// UnderlyingPaymentSchedulePaySide(40669).
pub const UNDERLYING_PAYMENT_SCHEDULE_PAY_SIDE: u32 = 40669;
/// UnderlyingPaymentScheduleReceiveSide(40670).
pub const UNDERLYING_PAYMENT_SCHEDULE_RECEIVE_SIDE: u32 = 40670;
/// UnderlyingPaymentScheduleNotional(40671).
pub const UNDERLYING_PAYMENT_SCHEDULE_NOTIONAL: u32 = 40671;
/// UnderlyingPaymentScheduleCurrency(40672).
pub const UNDERLYING_PAYMENT_SCHEDULE_CURRENCY: u32 = 40672;
/// UnderlyingPaymentScheduleRate(40673).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE: u32 = 40673;
/// UnderlyingPaymentScheduleRateMultiplier(40674).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_MULTIPLIER: u32 = 40674;
/// UnderlyingPaymentScheduleRateSpread(40675).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_SPREAD: u32 = 40675;
/// UnderlyingPaymentScheduleRateSpreadPositionType(40676).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_SPREAD_POSITION_TYPE: u32 = 40676;
/// UnderlyingPaymentScheduleRateTreatment(40677).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_TREATMENT: u32 = 40677;
/// UnderlyingPaymentScheduleFixedAmount(40678).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXED_AMOUNT: u32 = 40678;
/// UnderlyingPaymentScheduleFixedCurrency(40679).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXED_CURRENCY: u32 = 40679;
/// UnderlyingPaymentScheduleStepFrequencyPeriod(40680).
pub const UNDERLYING_PAYMENT_SCHEDULE_STEP_FREQUENCY_PERIOD: u32 = 40680;
/// UnderlyingPaymentScheduleStepFrequencyUnit(40681).
pub const UNDERLYING_PAYMENT_SCHEDULE_STEP_FREQUENCY_UNIT: u32 = 40681;
/// UnderlyingPaymentScheduleStepOffsetValue(40682).
pub const UNDERLYING_PAYMENT_SCHEDULE_STEP_OFFSET_VALUE: u32 = 40682;
/// UnderlyingPaymentScheduleStepRate(40683).
pub const UNDERLYING_PAYMENT_SCHEDULE_STEP_RATE: u32 = 40683;
/// UnderlyingPaymentScheduleStepOffsetRate(40684).
pub const UNDERLYING_PAYMENT_SCHEDULE_STEP_OFFSET_RATE: u32 = 40684;
/// UnderlyingPaymentScheduleStepRelativeTo(40685).
pub const UNDERLYING_PAYMENT_SCHEDULE_STEP_RELATIVE_TO: u32 = 40685;
/// UnderlyingPaymentScheduleFixingDateUnadjusted(40686).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DATE_UNADJUSTED: u32 = 40686;
/// UnderlyingPaymentScheduleWeight(40687).
pub const UNDERLYING_PAYMENT_SCHEDULE_WEIGHT: u32 = 40687;
/// UnderlyingPaymentScheduleFixingDateRelativeTo(40688).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DATE_RELATIVE_TO: u32 = 40688;
/// UnderlyingPaymentScheduleFixingDateBusinessDayCnvtn(40689).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DATE_BUSINESS_DAY_CNVTN: u32 = 40689;
/// UnderlyingPaymentScheduleFixingDateBusinessCenter(40690).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DATE_BUSINESS_CENTER: u32 = 40690;
/// UnderlyingPaymentScheduleFixingDateOffsetPeriod(40691).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DATE_OFFSET_PERIOD: u32 = 40691;
/// UnderlyingPaymentScheduleFixingDateOffsetUnit(40692).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DATE_OFFSET_UNIT: u32 = 40692;
/// UnderlyingPaymentScheduleFixingDateOffsetDayType(40693).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DATE_OFFSET_DAY_TYPE: u32 = 40693;
/// UnderlyingPaymentScheduleFixingDateAdjusted(40694).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DATE_ADJUSTED: u32 = 40694;
/// UnderlyingPaymentScheduleFixingTime(40695).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_TIME: u32 = 40695;
/// UnderlyingPaymentScheduleFixingTimeBusinessCenter(40696).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_TIME_BUSINESS_CENTER: u32 = 40696;
/// UnderlyingPaymentScheduleInterimExchangePaymentDateRelativeTo(40697).
pub const UNDERLYING_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_PAYMENT_DATE_RELATIVE_TO: u32 = 40697;
/// UnderlyingPaymentScheduleInterimExchangeDatesBizDayConvention(40698).
pub const UNDERLYING_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_BIZ_DAY_CONVENTION: u32 = 40698;
/// UnderlyingPaymentScheduleInterimExchangeDatesBusinessCenter(40699).
pub const UNDERLYING_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_BUSINESS_CENTER: u32 = 40699;
/// UnderlyingPaymentScheduleInterimExchangeDatesOffsetPeriod(40700).
pub const UNDERLYING_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_OFFSET_PERIOD: u32 = 40700;
/// UnderlyingPaymentScheduleInterimExchangeDatesOffsetUnit(40701).
pub const UNDERLYING_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_OFFSET_UNIT: u32 = 40701;
/// UnderlyingPaymentScheduleInterimExchangeDatesOffsetDayType(40702).
pub const UNDERLYING_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_OFFSET_DAY_TYPE: u32 = 40702;
/// UnderlyingPaymentScheduleInterimExchangeDateAdjusted(40703).
pub const UNDERLYING_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATE_ADJUSTED: u32 = 40703;
/// NoUnderlyingPaymentScheduleRateSources(40704).
pub const NO_UNDERLYING_PAYMENT_SCHEDULE_RATE_SOURCES: u32 = 40704;
/// UnderlyingPaymentScheduleRateSource(40705).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_SOURCE: u32 = 40705;
/// UnderlyingPaymentScheduleRateSourceType(40706).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_SOURCE_TYPE: u32 = 40706;
/// UnderlyingPaymentScheduleReferencePage(40707).
pub const UNDERLYING_PAYMENT_SCHEDULE_REFERENCE_PAGE: u32 = 40707;
/// NoUnderlyingPaymentStubs(40708).
pub const NO_UNDERLYING_PAYMENT_STUBS: u32 = 40708;
/// UnderlyingPaymentStubType(40709).
pub const UNDERLYING_PAYMENT_STUB_TYPE: u32 = 40709;
/// UnderlyingPaymentStubLength(40710).
pub const UNDERLYING_PAYMENT_STUB_LENGTH: u32 = 40710;
/// UnderlyingPaymentStubRate(40711).
pub const UNDERLYING_PAYMENT_STUB_RATE: u32 = 40711;
/// UnderlyingPaymentStubFixedAmount(40712).
pub const UNDERLYING_PAYMENT_STUB_FIXED_AMOUNT: u32 = 40712;
/// UnderlyingPaymentStubFixedCurrency(40713).
pub const UNDERLYING_PAYMENT_STUB_FIXED_CURRENCY: u32 = 40713;
/// UnderlyingPaymentStubIndex(40714).
pub const UNDERLYING_PAYMENT_STUB_INDEX: u32 = 40714;
/// UnderlyingPaymentStubIndexSource(40715).
pub const UNDERLYING_PAYMENT_STUB_INDEX_SOURCE: u32 = 40715;
/// UnderlyingPaymentStubIndexCurvePeriod(40716).
pub const UNDERLYING_PAYMENT_STUB_INDEX_CURVE_PERIOD: u32 = 40716;
/// UnderlyingPaymentStubIndexCurveUnit(40717).
pub const UNDERLYING_PAYMENT_STUB_INDEX_CURVE_UNIT: u32 = 40717;
/// UnderlyingPaymentStubIndexRateMultiplier(40718).
pub const UNDERLYING_PAYMENT_STUB_INDEX_RATE_MULTIPLIER: u32 = 40718;
/// UnderlyingPaymentStubIndexRateSpread(40719).
pub const UNDERLYING_PAYMENT_STUB_INDEX_RATE_SPREAD: u32 = 40719;
/// UnderlyingPaymentStubIndexRateSpreadPositionType(40720).
pub const UNDERLYING_PAYMENT_STUB_INDEX_RATE_SPREAD_POSITION_TYPE: u32 = 40720;
/// UnderlyingPaymentStubIndexRateTreatment(40721).
pub const UNDERLYING_PAYMENT_STUB_INDEX_RATE_TREATMENT: u32 = 40721;
/// UnderlyingPaymentStubIndexCapRate(40722).
pub const UNDERLYING_PAYMENT_STUB_INDEX_CAP_RATE: u32 = 40722;
/// UnderlyingPaymentStubIndexCapRateBuySide(40723).
pub const UNDERLYING_PAYMENT_STUB_INDEX_CAP_RATE_BUY_SIDE: u32 = 40723;
/// UnderlyingPaymentStubIndexCapRateSellSide(40724).
pub const UNDERLYING_PAYMENT_STUB_INDEX_CAP_RATE_SELL_SIDE: u32 = 40724;
/// UnderlyingPaymentStubIndexFloorRate(40725).
pub const UNDERLYING_PAYMENT_STUB_INDEX_FLOOR_RATE: u32 = 40725;
/// UnderlyingPaymentStubIndexFloorRateBuySide(40726).
pub const UNDERLYING_PAYMENT_STUB_INDEX_FLOOR_RATE_BUY_SIDE: u32 = 40726;
/// UnderlyingPaymentStubIndexFloorRateSellSide(40727).
pub const UNDERLYING_PAYMENT_STUB_INDEX_FLOOR_RATE_SELL_SIDE: u32 = 40727;
/// UnderlyingPaymentStubIndex2(40728).
pub const UNDERLYING_PAYMENT_STUB_INDEX2: u32 = 40728;
/// UnderlyingPaymentStubIndex2Source(40729).
pub const UNDERLYING_PAYMENT_STUB_INDEX2_SOURCE: u32 = 40729;
/// UnderlyingPaymentStubIndex2CurvePeriod(40730).
pub const UNDERLYING_PAYMENT_STUB_INDEX2_CURVE_PERIOD: u32 = 40730;
/// UnderlyingPaymentStubIndex2CurveUnit(40731).
pub const UNDERLYING_PAYMENT_STUB_INDEX2_CURVE_UNIT: u32 = 40731;
/// UnderlyingPaymentStubIndex2RateMultiplier(40732).
pub const UNDERLYING_PAYMENT_STUB_INDEX2_RATE_MULTIPLIER: u32 = 40732;
/// UnderlyingPaymentStubIndex2RateSpread(40733).
pub const UNDERLYING_PAYMENT_STUB_INDEX2_RATE_SPREAD: u32 = 40733;
/// UnderlyingPaymentStubIndex2RateSpreadPositionType(40734).
pub const UNDERLYING_PAYMENT_STUB_INDEX2_RATE_SPREAD_POSITION_TYPE: u32 = 40734;
/// UnderlyingPaymentStubIndex2RateTreatment(40735).
pub const UNDERLYING_PAYMENT_STUB_INDEX2_RATE_TREATMENT: u32 = 40735;
/// UnderlyingPaymentStubIndex2CapRate(40736).
pub const UNDERLYING_PAYMENT_STUB_INDEX2_CAP_RATE: u32 = 40736;
/// UnderlyingPaymentStubIndex2FloorRate(40737).
pub const UNDERLYING_PAYMENT_STUB_INDEX2_FLOOR_RATE: u32 = 40737;
/// PaymentStreamType(40738).
pub const PAYMENT_STREAM_TYPE: u32 = 40738;
/// PaymentStreamMarketRate(40739).
pub const PAYMENT_STREAM_MARKET_RATE: u32 = 40739;
/// PaymentStreamDelayIndicator(40740).
pub const PAYMENT_STREAM_DELAY_INDICATOR: u32 = 40740;
/// PaymentStreamSettlCurrency(40741).
pub const PAYMENT_STREAM_SETTL_CURRENCY: u32 = 40741;
/// PaymentStreamDayCount(40742).
pub const PAYMENT_STREAM_DAY_COUNT: u32 = 40742;
/// PaymentStreamAccrualDays(40743).
pub const PAYMENT_STREAM_ACCRUAL_DAYS: u32 = 40743;
/// PaymentStreamDiscountType(40744).
pub const PAYMENT_STREAM_DISCOUNT_TYPE: u32 = 40744;
/// PaymentStreamDiscountRate(40745).
pub const PAYMENT_STREAM_DISCOUNT_RATE: u32 = 40745;
/// PaymentStreamDiscountRateDayCount(40746).
pub const PAYMENT_STREAM_DISCOUNT_RATE_DAY_COUNT: u32 = 40746;
/// PaymentStreamCompoundingMethod(40747).
pub const PAYMENT_STREAM_COMPOUNDING_METHOD: u32 = 40747;
/// PaymentStreamInitialPrincipalExchangeIndicator(40748).
pub const PAYMENT_STREAM_INITIAL_PRINCIPAL_EXCHANGE_INDICATOR: u32 = 40748;
/// PaymentStreamInterimPrincipalExchangeIndicator(40749).
pub const PAYMENT_STREAM_INTERIM_PRINCIPAL_EXCHANGE_INDICATOR: u32 = 40749;
/// PaymentStreamFinalPrincipalExchangeIndicator(40750).
pub const PAYMENT_STREAM_FINAL_PRINCIPAL_EXCHANGE_INDICATOR: u32 = 40750;
/// PaymentStreamPaymentDateBusinessDayConvention(40751).
pub const PAYMENT_STREAM_PAYMENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 40751;
/// PaymentStreamPaymentDateBusinessCenter(40752).
pub const PAYMENT_STREAM_PAYMENT_DATE_BUSINESS_CENTER: u32 = 40752;
/// PaymentStreamPaymentFrequencyPeriod(40753).
pub const PAYMENT_STREAM_PAYMENT_FREQUENCY_PERIOD: u32 = 40753;
/// PaymentStreamPaymentFrequencyUnit(40754).
pub const PAYMENT_STREAM_PAYMENT_FREQUENCY_UNIT: u32 = 40754;
/// PaymentStreamPaymentRollConvention(40755).
pub const PAYMENT_STREAM_PAYMENT_ROLL_CONVENTION: u32 = 40755;
/// PaymentStreamFirstPaymentDateUnadjusted(40756).
pub const PAYMENT_STREAM_FIRST_PAYMENT_DATE_UNADJUSTED: u32 = 40756;
/// PaymentStreamLastRegularPaymentDateUnadjusted(40757).
pub const PAYMENT_STREAM_LAST_REGULAR_PAYMENT_DATE_UNADJUSTED: u32 = 40757;
/// PaymentStreamPaymentDateRelativeTo(40758).
pub const PAYMENT_STREAM_PAYMENT_DATE_RELATIVE_TO: u32 = 40758;
/// PaymentStreamPaymentDateOffsetPeriod(40759).
pub const PAYMENT_STREAM_PAYMENT_DATE_OFFSET_PERIOD: u32 = 40759;
/// PaymentStreamPaymentDateOffsetUnit(40760).
pub const PAYMENT_STREAM_PAYMENT_DATE_OFFSET_UNIT: u32 = 40760;
/// PaymentStreamResetDateRelativeTo(40761).
pub const PAYMENT_STREAM_RESET_DATE_RELATIVE_TO: u32 = 40761;
/// PaymentStreamResetDateBusinessDayConvention(40762).
pub const PAYMENT_STREAM_RESET_DATE_BUSINESS_DAY_CONVENTION: u32 = 40762;
/// PaymentStreamResetDateBusinessCenter(40763).
pub const PAYMENT_STREAM_RESET_DATE_BUSINESS_CENTER: u32 = 40763;
/// PaymentStreamResetFrequencyPeriod(40764).
pub const PAYMENT_STREAM_RESET_FREQUENCY_PERIOD: u32 = 40764;
/// PaymentStreamResetFrequencyUnit(40765).
pub const PAYMENT_STREAM_RESET_FREQUENCY_UNIT: u32 = 40765;
/// PaymentStreamResetWeeklyRollConvention(40766).
pub const PAYMENT_STREAM_RESET_WEEKLY_ROLL_CONVENTION: u32 = 40766;
/// PaymentStreamInitialFixingDateRelativeTo(40767).
pub const PAYMENT_STREAM_INITIAL_FIXING_DATE_RELATIVE_TO: u32 = 40767;
/// PaymentStreamInitialFixingDateBusinessDayConvention(40768).
pub const PAYMENT_STREAM_INITIAL_FIXING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40768;
/// PaymentStreamInitialFixingDateBusinessCenter(40769).
pub const PAYMENT_STREAM_INITIAL_FIXING_DATE_BUSINESS_CENTER: u32 = 40769;
/// PaymentStreamInitialFixingDateOffsetPeriod(40770).
pub const PAYMENT_STREAM_INITIAL_FIXING_DATE_OFFSET_PERIOD: u32 = 40770;
/// PaymentStreamInitialFixingDateOffsetUnit(40771).
pub const PAYMENT_STREAM_INITIAL_FIXING_DATE_OFFSET_UNIT: u32 = 40771;
/// PaymentStreamInitialFixingDateOffsetDayType(40772).
pub const PAYMENT_STREAM_INITIAL_FIXING_DATE_OFFSET_DAY_TYPE: u32 = 40772;
/// PaymentStreamInitialFixingDateAdjusted(40773).
pub const PAYMENT_STREAM_INITIAL_FIXING_DATE_ADJUSTED: u32 = 40773;
/// PaymentStreamFixingDateRelativeTo(40774).
pub const PAYMENT_STREAM_FIXING_DATE_RELATIVE_TO: u32 = 40774;
/// PaymentStreamFixingDateBusinessDayConvention(40775).
pub const PAYMENT_STREAM_FIXING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40775;
/// PaymentStreamFixingDateBusinessCenter(40776).
pub const PAYMENT_STREAM_FIXING_DATE_BUSINESS_CENTER: u32 = 40776;
/// PaymentStreamFixingDateOffsetPeriod(40777).
pub const PAYMENT_STREAM_FIXING_DATE_OFFSET_PERIOD: u32 = 40777;
/// PaymentStreamFixingDateOffsetUnit(40778).
pub const PAYMENT_STREAM_FIXING_DATE_OFFSET_UNIT: u32 = 40778;
/// PaymentStreamFixingDateOffsetDayType(40779).
pub const PAYMENT_STREAM_FIXING_DATE_OFFSET_DAY_TYPE: u32 = 40779;
/// PaymentStreamFixingDateAdjusted(40780).
pub const PAYMENT_STREAM_FIXING_DATE_ADJUSTED: u32 = 40780;
/// PaymentStreamRateCutoffDateOffsetPeriod(40781).
pub const PAYMENT_STREAM_RATE_CUTOFF_DATE_OFFSET_PERIOD: u32 = 40781;
/// PaymentStreamRateCutoffDateOffsetUnit(40782).
pub const PAYMENT_STREAM_RATE_CUTOFF_DATE_OFFSET_UNIT: u32 = 40782;
/// PaymentStreamRateCutoffDateOffsetDayType(40783).
pub const PAYMENT_STREAM_RATE_CUTOFF_DATE_OFFSET_DAY_TYPE: u32 = 40783;
/// PaymentStreamRate(40784).
pub const PAYMENT_STREAM_RATE: u32 = 40784;
/// PaymentStreamFixedAmount(40785).
pub const PAYMENT_STREAM_FIXED_AMOUNT: u32 = 40785;
/// PaymentStreamRateOrAmountCurrency(40786).
pub const PAYMENT_STREAM_RATE_OR_AMOUNT_CURRENCY: u32 = 40786;
/// PaymentStreamFutureValueNotional(40787).
pub const PAYMENT_STREAM_FUTURE_VALUE_NOTIONAL: u32 = 40787;
/// PaymentStreamFutureValueDateAdjusted(40788).
pub const PAYMENT_STREAM_FUTURE_VALUE_DATE_ADJUSTED: u32 = 40788;
/// PaymentStreamRateIndex(40789).
pub const PAYMENT_STREAM_RATE_INDEX: u32 = 40789;
/// PaymentStreamRateIndexSource(40790).
pub const PAYMENT_STREAM_RATE_INDEX_SOURCE: u32 = 40790;
/// PaymentStreamRateIndexCurveUnit(40791).
pub const PAYMENT_STREAM_RATE_INDEX_CURVE_UNIT: u32 = 40791;
/// PaymentStreamRateIndexCurvePeriod(40792).
pub const PAYMENT_STREAM_RATE_INDEX_CURVE_PERIOD: u32 = 40792;
/// PaymentStreamRateMultiplier(40793).
pub const PAYMENT_STREAM_RATE_MULTIPLIER: u32 = 40793;
/// PaymentStreamRateSpread(40794).
pub const PAYMENT_STREAM_RATE_SPREAD: u32 = 40794;
/// PaymentStreamRateSpreadPositionType(40795).
pub const PAYMENT_STREAM_RATE_SPREAD_POSITION_TYPE: u32 = 40795;
/// PaymentStreamRateTreatment(40796).
pub const PAYMENT_STREAM_RATE_TREATMENT: u32 = 40796;
/// PaymentStreamCapRate(40797).
pub const PAYMENT_STREAM_CAP_RATE: u32 = 40797;
/// PaymentStreamCapRateBuySide(40798).
pub const PAYMENT_STREAM_CAP_RATE_BUY_SIDE: u32 = 40798;
/// PaymentStreamCapRateSellSide(40799).
pub const PAYMENT_STREAM_CAP_RATE_SELL_SIDE: u32 = 40799;
/// PaymentStreamFloorRate(40800).
pub const PAYMENT_STREAM_FLOOR_RATE: u32 = 40800;
/// PaymentStreamFloorRateBuySide(40801).
pub const PAYMENT_STREAM_FLOOR_RATE_BUY_SIDE: u32 = 40801;
/// PaymentStreamFloorRateSellSide(40802).
pub const PAYMENT_STREAM_FLOOR_RATE_SELL_SIDE: u32 = 40802;
/// PaymentStreamInitialRate(40803).
pub const PAYMENT_STREAM_INITIAL_RATE: u32 = 40803;
/// PaymentStreamFinalRateRoundingDirection(40804).
pub const PAYMENT_STREAM_FINAL_RATE_ROUNDING_DIRECTION: u32 = 40804;
/// PaymentStreamFinalRatePrecision(40805).
pub const PAYMENT_STREAM_FINAL_RATE_PRECISION: u32 = 40805;
/// PaymentStreamAveragingMethod(40806).
pub const PAYMENT_STREAM_AVERAGING_METHOD: u32 = 40806;
/// PaymentStreamNegativeRateTreatment(40807).
pub const PAYMENT_STREAM_NEGATIVE_RATE_TREATMENT: u32 = 40807;
/// PaymentStreamInflationLagPeriod(40808).
pub const PAYMENT_STREAM_INFLATION_LAG_PERIOD: u32 = 40808;
/// PaymentStreamInflationLagUnit(40809).
pub const PAYMENT_STREAM_INFLATION_LAG_UNIT: u32 = 40809;
/// PaymentStreamInflationLagDayType(40810).
pub const PAYMENT_STREAM_INFLATION_LAG_DAY_TYPE: u32 = 40810;
/// PaymentStreamInflationInterpolationMethod(40811).
pub const PAYMENT_STREAM_INFLATION_INTERPOLATION_METHOD: u32 = 40811;
/// PaymentStreamInflationIndexSource(40812).
pub const PAYMENT_STREAM_INFLATION_INDEX_SOURCE: u32 = 40812;
/// PaymentStreamInflationPublicationSource(40813).
pub const PAYMENT_STREAM_INFLATION_PUBLICATION_SOURCE: u32 = 40813;
/// PaymentStreamInflationInitialIndexLevel(40814).
pub const PAYMENT_STREAM_INFLATION_INITIAL_INDEX_LEVEL: u32 = 40814;
/// PaymentStreamInflationFallbackBondApplicable(40815).
pub const PAYMENT_STREAM_INFLATION_FALLBACK_BOND_APPLICABLE: u32 = 40815;
/// PaymentStreamFRADiscounting(40816).
pub const PAYMENT_STREAM_FRA_DISCOUNTING: u32 = 40816;
/// PaymentStreamNonDeliverableRefCurrency(40817).
pub const PAYMENT_STREAM_NON_DELIVERABLE_REF_CURRENCY: u32 = 40817;
/// PaymentStreamNonDeliverableFixingDatesBusinessDayConvention(40818).
pub const PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_BUSINESS_DAY_CONVENTION: u32 = 40818;
/// PaymentStreamNonDeliverableFixingDatesBusinessCenter(40819).
pub const PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_BUSINESS_CENTER: u32 = 40819;
/// PaymentStreamNonDeliverableFixingDatesRelativeTo(40820).
pub const PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_RELATIVE_TO: u32 = 40820;
/// PaymentStreamNonDeliverableFixingDatesOffsetPeriod(40821).
pub const PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_OFFSET_PERIOD: u32 = 40821;
/// PaymentStreamNonDeliverableFixingDatesOffsetUnit(40822).
pub const PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_OFFSET_UNIT: u32 = 40822;
/// PaymentStreamNonDeliverableFixingDatesOffsetDayType(40823).
pub const PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_OFFSET_DAY_TYPE: u32 = 40823;
/// UnderlyingPaymentStreamNonDeliverableSettlReferencePage(40824).
pub const UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_SETTL_REFERENCE_PAGE: u32 = 40824;
/// NoNonDeliverableFixingDates(40825).
pub const NO_NON_DELIVERABLE_FIXING_DATES: u32 = 40825;
/// NonDeliverableFixingDate(40826).
pub const NON_DELIVERABLE_FIXING_DATE: u32 = 40826;
/// NonDeliverableFixingDateType(40827).
pub const NON_DELIVERABLE_FIXING_DATE_TYPE: u32 = 40827;
/// NoPaymentSchedules(40828).
pub const NO_PAYMENT_SCHEDULES: u32 = 40828;
/// PaymentScheduleType(40829).
pub const PAYMENT_SCHEDULE_TYPE: u32 = 40829;
/// PaymentScheduleStubType(40830).
pub const PAYMENT_SCHEDULE_STUB_TYPE: u32 = 40830;
/// PaymentScheduleStartDateUnadjusted(40831).
pub const PAYMENT_SCHEDULE_START_DATE_UNADJUSTED: u32 = 40831;
/// PaymentScheduleEndDateUnadjusted(40832).
pub const PAYMENT_SCHEDULE_END_DATE_UNADJUSTED: u32 = 40832;
/// PaymentSchedulePaySide(40833).
pub const PAYMENT_SCHEDULE_PAY_SIDE: u32 = 40833;
/// PaymentScheduleReceiveSide(40834).
pub const PAYMENT_SCHEDULE_RECEIVE_SIDE: u32 = 40834;
/// PaymentScheduleNotional(40835).
pub const PAYMENT_SCHEDULE_NOTIONAL: u32 = 40835;
/// PaymentScheduleCurrency(40836).
pub const PAYMENT_SCHEDULE_CURRENCY: u32 = 40836;
/// PaymentScheduleRate(40837).
pub const PAYMENT_SCHEDULE_RATE: u32 = 40837;
/// PaymentScheduleRateMultiplier(40838).
pub const PAYMENT_SCHEDULE_RATE_MULTIPLIER: u32 = 40838;
/// PaymentScheduleRateSpread(40839).
pub const PAYMENT_SCHEDULE_RATE_SPREAD: u32 = 40839;
/// PaymentScheduleRateSpreadPositionType(40840).
pub const PAYMENT_SCHEDULE_RATE_SPREAD_POSITION_TYPE: u32 = 40840;
/// PaymentScheduleRateTreatment(40841).
pub const PAYMENT_SCHEDULE_RATE_TREATMENT: u32 = 40841;
/// PaymentScheduleFixedAmount(40842).
pub const PAYMENT_SCHEDULE_FIXED_AMOUNT: u32 = 40842;
/// PaymentScheduleFixedCurrency(40843).
pub const PAYMENT_SCHEDULE_FIXED_CURRENCY: u32 = 40843;
/// PaymentScheduleStepFrequencyPeriod(40844).
pub const PAYMENT_SCHEDULE_STEP_FREQUENCY_PERIOD: u32 = 40844;
/// PaymentScheduleStepFrequencyUnit(40845).
pub const PAYMENT_SCHEDULE_STEP_FREQUENCY_UNIT: u32 = 40845;
/// PaymentScheduleStepOffsetValue(40846).
pub const PAYMENT_SCHEDULE_STEP_OFFSET_VALUE: u32 = 40846;
/// PaymentScheduleStepRate(40847).
pub const PAYMENT_SCHEDULE_STEP_RATE: u32 = 40847;
/// PaymentScheduleStepOffsetRate(40848).
pub const PAYMENT_SCHEDULE_STEP_OFFSET_RATE: u32 = 40848;
/// PaymentScheduleStepRelativeTo(40849).
pub const PAYMENT_SCHEDULE_STEP_RELATIVE_TO: u32 = 40849;
/// PaymentScheduleFixingDateUnadjusted(40850).
pub const PAYMENT_SCHEDULE_FIXING_DATE_UNADJUSTED: u32 = 40850;
/// PaymentScheduleWeight(40851).
pub const PAYMENT_SCHEDULE_WEIGHT: u32 = 40851;
/// PaymentScheduleFixingDateRelativeTo(40852).
pub const PAYMENT_SCHEDULE_FIXING_DATE_RELATIVE_TO: u32 = 40852;
/// PaymentScheduleFixingDateBusinessDayConvention(40853).
pub const PAYMENT_SCHEDULE_FIXING_DATE_BUSINESS_DAY_CONVENTION: u32 = 40853;
/// PaymentScheduleFixingDateBusinessCenter(40854).
pub const PAYMENT_SCHEDULE_FIXING_DATE_BUSINESS_CENTER: u32 = 40854;
/// PaymentScheduleFixingDateOffsetPeriod(40855).
pub const PAYMENT_SCHEDULE_FIXING_DATE_OFFSET_PERIOD: u32 = 40855;
/// PaymentScheduleFixingDateOffsetUnit(40856).
pub const PAYMENT_SCHEDULE_FIXING_DATE_OFFSET_UNIT: u32 = 40856;
/// PaymentScheduleFixingDateOffsetDayType(40857).
pub const PAYMENT_SCHEDULE_FIXING_DATE_OFFSET_DAY_TYPE: u32 = 40857;
/// PaymentScheduleFixingDateAdjusted(40858).
pub const PAYMENT_SCHEDULE_FIXING_DATE_ADJUSTED: u32 = 40858;
/// PaymentScheduleFixingTime(40859).
pub const PAYMENT_SCHEDULE_FIXING_TIME: u32 = 40859;
/// PaymentScheduleFixingTimeBusinessCenter(40860).
pub const PAYMENT_SCHEDULE_FIXING_TIME_BUSINESS_CENTER: u32 = 40860;
/// PaymentScheduleInterimExchangePaymentDateRelativeTo(40861).
pub const PAYMENT_SCHEDULE_INTERIM_EXCHANGE_PAYMENT_DATE_RELATIVE_TO: u32 = 40861;
/// PaymentScheduleInterimExchangeDatesBusinessDayConvention(40862).
pub const PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_BUSINESS_DAY_CONVENTION: u32 = 40862;
/// PaymentScheduleInterimExchangeDatesBusinessCenter(40863).
pub const PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_BUSINESS_CENTER: u32 = 40863;
/// PaymentScheduleInterimExchangeDatesOffsetPeriod(40864).
pub const PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_OFFSET_PERIOD: u32 = 40864;
/// PaymentScheduleInterimExchangeDatesOffsetUnit(40865).
pub const PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_OFFSET_UNIT: u32 = 40865;
/// PaymentScheduleInterimExchangeDatesOffsetDayType(40866).
pub const PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATES_OFFSET_DAY_TYPE: u32 = 40866;
/// PaymentScheduleInterimExchangeDateAdjusted(40867).
pub const PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATE_ADJUSTED: u32 = 40867;
/// NoPaymentScheduleRateSources(40868).
pub const NO_PAYMENT_SCHEDULE_RATE_SOURCES: u32 = 40868;
/// PaymentScheduleRateSource(40869).
pub const PAYMENT_SCHEDULE_RATE_SOURCE: u32 = 40869;
/// PaymentScheduleRateSourceType(40870).
pub const PAYMENT_SCHEDULE_RATE_SOURCE_TYPE: u32 = 40870;
/// PaymentScheduleReferencePage(40871).
pub const PAYMENT_SCHEDULE_REFERENCE_PAGE: u32 = 40871;
/// NoPaymentStubs(40872).
pub const NO_PAYMENT_STUBS: u32 = 40872;
/// PaymentStubType(40873).
pub const PAYMENT_STUB_TYPE: u32 = 40873;
/// PaymentStubLength(40874).
pub const PAYMENT_STUB_LENGTH: u32 = 40874;
/// PaymentStubRate(40875).
pub const PAYMENT_STUB_RATE: u32 = 40875;
/// PaymentStubFixedAmount(40876).
pub const PAYMENT_STUB_FIXED_AMOUNT: u32 = 40876;
/// PaymentStubFixedCurrency(40877).
pub const PAYMENT_STUB_FIXED_CURRENCY: u32 = 40877;
/// PaymentStubIndex(40878).
pub const PAYMENT_STUB_INDEX: u32 = 40878;
/// PaymentStubIndexSource(40879).
pub const PAYMENT_STUB_INDEX_SOURCE: u32 = 40879;
/// PaymentStubIndexCurvePeriod(40880).
pub const PAYMENT_STUB_INDEX_CURVE_PERIOD: u32 = 40880;
/// PaymentStubIndexCurveUnit(40881).
pub const PAYMENT_STUB_INDEX_CURVE_UNIT: u32 = 40881;
/// PaymentStubIndexRateMultiplier(40882).
pub const PAYMENT_STUB_INDEX_RATE_MULTIPLIER: u32 = 40882;
/// PaymentStubIndexRateSpread(40883).
pub const PAYMENT_STUB_INDEX_RATE_SPREAD: u32 = 40883;
/// PaymentStubIndexRateSpreadPositionType(40884).
pub const PAYMENT_STUB_INDEX_RATE_SPREAD_POSITION_TYPE: u32 = 40884;
/// PaymentStubIndexRateTreatment(40885).
pub const PAYMENT_STUB_INDEX_RATE_TREATMENT: u32 = 40885;
/// PaymentStubIndexCapRate(40886).
pub const PAYMENT_STUB_INDEX_CAP_RATE: u32 = 40886;
/// PaymentStubIndexCapRateBuySide(40887).
pub const PAYMENT_STUB_INDEX_CAP_RATE_BUY_SIDE: u32 = 40887;
/// PaymentStubIndexCapRateSellSide(40888).
pub const PAYMENT_STUB_INDEX_CAP_RATE_SELL_SIDE: u32 = 40888;
/// PaymentStubIndexFloorRate(40889).
pub const PAYMENT_STUB_INDEX_FLOOR_RATE: u32 = 40889;
/// PaymentStubIndexFloorRateBuySide(40890).
pub const PAYMENT_STUB_INDEX_FLOOR_RATE_BUY_SIDE: u32 = 40890;
/// PaymentStubIndexFloorRateSellSide(40891).
pub const PAYMENT_STUB_INDEX_FLOOR_RATE_SELL_SIDE: u32 = 40891;
/// PaymentStubIndex2(40892).
pub const PAYMENT_STUB_INDEX2: u32 = 40892;
/// PaymentStubIndex2Source(40893).
pub const PAYMENT_STUB_INDEX2_SOURCE: u32 = 40893;
/// PaymentStubIndex2CurvePeriod(40894).
pub const PAYMENT_STUB_INDEX2_CURVE_PERIOD: u32 = 40894;
/// PaymentStubIndex2CurveUnit(40895).
pub const PAYMENT_STUB_INDEX2_CURVE_UNIT: u32 = 40895;
/// PaymentStubIndex2RateMultiplier(40896).
pub const PAYMENT_STUB_INDEX2_RATE_MULTIPLIER: u32 = 40896;
/// PaymentStubIndex2RateSpread(40897).
pub const PAYMENT_STUB_INDEX2_RATE_SPREAD: u32 = 40897;
/// PaymentStubIndex2RateSpreadPositionType(40898).
pub const PAYMENT_STUB_INDEX2_RATE_SPREAD_POSITION_TYPE: u32 = 40898;
/// PaymentStubIndex2RateTreatment(40899).
pub const PAYMENT_STUB_INDEX2_RATE_TREATMENT: u32 = 40899;
/// PaymentStubIndex2CapRate(40900).
pub const PAYMENT_STUB_INDEX2_CAP_RATE: u32 = 40900;
/// PaymentStubIndex2FloorRate(40901).
pub const PAYMENT_STUB_INDEX2_FLOOR_RATE: u32 = 40901;
/// NoLegSettlRateFallbacks(40902).
pub const NO_LEG_SETTL_RATE_FALLBACKS: u32 = 40902;
/// LegSettlRatePostponementMaximumDays(40903).
pub const LEG_SETTL_RATE_POSTPONEMENT_MAXIMUM_DAYS: u32 = 40903;
/// UnderlyingSettlRateFallbackRateSource(40904).
pub const UNDERLYING_SETTL_RATE_FALLBACK_RATE_SOURCE: u32 = 40904;
/// LegSettlRatePostponementSurvey(40905).
pub const LEG_SETTL_RATE_POSTPONEMENT_SURVEY: u32 = 40905;
/// LegSettlRatePostponementCalculationAgent(40906).
pub const LEG_SETTL_RATE_POSTPONEMENT_CALCULATION_AGENT: u32 = 40906;
/// StreamEffectiveDateUnadjusted(40907).
pub const STREAM_EFFECTIVE_DATE_UNADJUSTED: u32 = 40907;
/// StreamEffectiveDateBusinessDayConvention(40908).
pub const STREAM_EFFECTIVE_DATE_BUSINESS_DAY_CONVENTION: u32 = 40908;
/// StreamEffectiveDateBusinessCenter(40909).
pub const STREAM_EFFECTIVE_DATE_BUSINESS_CENTER: u32 = 40909;
/// StreamEffectiveDateRelativeTo(40910).
pub const STREAM_EFFECTIVE_DATE_RELATIVE_TO: u32 = 40910;
/// StreamEffectiveDateOffsetPeriod(40911).
pub const STREAM_EFFECTIVE_DATE_OFFSET_PERIOD: u32 = 40911;
/// StreamEffectiveDateOffsetUnit(40912).
pub const STREAM_EFFECTIVE_DATE_OFFSET_UNIT: u32 = 40912;
/// StreamEffectiveDateOffsetDayType(40913).
pub const STREAM_EFFECTIVE_DATE_OFFSET_DAY_TYPE: u32 = 40913;
/// StreamEffectiveDateAdjusted(40914).
pub const STREAM_EFFECTIVE_DATE_ADJUSTED: u32 = 40914;
/// UnderlyingSettlRateFallbackReferencePage(40915).
pub const UNDERLYING_SETTL_RATE_FALLBACK_REFERENCE_PAGE: u32 = 40915;
/// CashSettlValuationSubsequentBusinessDaysOffset(40916).
pub const CASH_SETTL_VALUATION_SUBSEQUENT_BUSINESS_DAYS_OFFSET: u32 = 40916;
/// CashSettlNumOfValuationDates(40917).
pub const CASH_SETTL_NUM_OF_VALUATION_DATES: u32 = 40917;
/// UnderlyingProvisionPartyRoleQualifier(40918).
pub const UNDERLYING_PROVISION_PARTY_ROLE_QUALIFIER: u32 = 40918;
/// PaymentPriceType(40919).
pub const PAYMENT_PRICE_TYPE: u32 = 40919;
/// PaymentStreamPaymentDateOffsetDayType(40920).
pub const PAYMENT_STREAM_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 40920;
/// BusinessDayConvention(40921).
pub const BUSINESS_DAY_CONVENTION: u32 = 40921;
/// DateRollConvention(40922).
pub const DATE_ROLL_CONVENTION: u32 = 40922;
/// NoLegBusinessCenters(40923).
pub const NO_LEG_BUSINESS_CENTERS: u32 = 40923;
/// LegBusinessCenter(40924).
pub const LEG_BUSINESS_CENTER: u32 = 40924;
/// LegBusinessDayConvention(40925).
pub const LEG_BUSINESS_DAY_CONVENTION: u32 = 40925;
/// LegDateRollConvention(40926).
pub const LEG_DATE_ROLL_CONVENTION: u32 = 40926;
/// NoLegPaymentScheduleFixingDateBusinessCenters(40927).
pub const NO_LEG_PAYMENT_SCHEDULE_FIXING_DATE_BUSINESS_CENTERS: u32 = 40927;
/// NoLegPaymentScheduleInterimExchangeDateBusinessCenters(40928).
pub const NO_LEG_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATE_BUSINESS_CENTERS: u32 = 40928;
/// NoLegPaymentStreamNonDeliverableFixingDateBusinessCenters(40929).
pub const NO_LEG_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATE_BUSINESS_CENTERS: u32 = 40929;
/// NoLegPaymentStreamPaymentDateBusinessCenters(40930).
pub const NO_LEG_PAYMENT_STREAM_PAYMENT_DATE_BUSINESS_CENTERS: u32 = 40930;
/// NoLegPaymentStreamResetDateBusinessCenters(40931).
pub const NO_LEG_PAYMENT_STREAM_RESET_DATE_BUSINESS_CENTERS: u32 = 40931;
/// NoLegPaymentStreamInitialFixingDateBusinessCenters(40932).
pub const NO_LEG_PAYMENT_STREAM_INITIAL_FIXING_DATE_BUSINESS_CENTERS: u32 = 40932;
/// NoLegPaymentStreamFixingDateBusinessCenters(40933).
pub const NO_LEG_PAYMENT_STREAM_FIXING_DATE_BUSINESS_CENTERS: u32 = 40933;
/// NoLegProvisionCashSettlPaymentDateBusinessCenters(40934).
pub const NO_LEG_PROVISION_CASH_SETTL_PAYMENT_DATE_BUSINESS_CENTERS: u32 = 40934;
/// NoLegProvisionCashSettlValueDateBusinessCenters(40935).
pub const NO_LEG_PROVISION_CASH_SETTL_VALUE_DATE_BUSINESS_CENTERS: u32 = 40935;
/// NoLegProvisionOptionExerciseBusinessCenters(40936).
pub const NO_LEG_PROVISION_OPTION_EXERCISE_BUSINESS_CENTERS: u32 = 40936;
/// NoLegProvisionOptionExpirationDateBusinessCenters(40937).
pub const NO_LEG_PROVISION_OPTION_EXPIRATION_DATE_BUSINESS_CENTERS: u32 = 40937;
/// NoLegProvisionOptionRelevantUnderlyingDateBusinessCenters(40938).
pub const NO_LEG_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_BUSINESS_CENTERS: u32 = 40938;
/// NoLegProvisionDateBusinessCenters(40939).
pub const NO_LEG_PROVISION_DATE_BUSINESS_CENTERS: u32 = 40939;
/// NoLegStreamCalculationPeriodBusinessCenters(40940).
pub const NO_LEG_STREAM_CALCULATION_PERIOD_BUSINESS_CENTERS: u32 = 40940;
/// NoLegStreamFirstPeriodStartDateBusinessCenters(40941).
pub const NO_LEG_STREAM_FIRST_PERIOD_START_DATE_BUSINESS_CENTERS: u32 = 40941;
/// NoLegStreamEffectiveDateBusinessCenters(40942).
pub const NO_LEG_STREAM_EFFECTIVE_DATE_BUSINESS_CENTERS: u32 = 40942;
/// NoLegStreamTerminationDateBusinessCenters(40943).
pub const NO_LEG_STREAM_TERMINATION_DATE_BUSINESS_CENTERS: u32 = 40943;
/// NoPaymentBusinessCenters(40944).
pub const NO_PAYMENT_BUSINESS_CENTERS: u32 = 40944;
/// NoPaymentScheduleInterimExchangeDateBusinessCenters(40945).
pub const NO_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATE_BUSINESS_CENTERS: u32 = 40945;
/// NoPaymentStreamNonDeliverableFixingDatesBusinessCenters(40946).
pub const NO_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_BUSINESS_CENTERS: u32 = 40946;
/// NoPaymentStreamPaymentDateBusinessCenters(40947).
pub const NO_PAYMENT_STREAM_PAYMENT_DATE_BUSINESS_CENTERS: u32 = 40947;
/// NoPaymentStreamResetDateBusinessCenters(40948).
pub const NO_PAYMENT_STREAM_RESET_DATE_BUSINESS_CENTERS: u32 = 40948;
/// NoPaymentStreamInitialFixingDateBusinessCenters(40949).
pub const NO_PAYMENT_STREAM_INITIAL_FIXING_DATE_BUSINESS_CENTERS: u32 = 40949;
/// NoPaymentStreamFixingDateBusinessCenters(40950).
pub const NO_PAYMENT_STREAM_FIXING_DATE_BUSINESS_CENTERS: u32 = 40950;
/// NoProtectionTermEventNewsSources(40951).
pub const NO_PROTECTION_TERM_EVENT_NEWS_SOURCES: u32 = 40951;
/// NoProvisionCashSettlPaymentDateBusinessCenters(40952).
pub const NO_PROVISION_CASH_SETTL_PAYMENT_DATE_BUSINESS_CENTERS: u32 = 40952;
/// NoProvisionCashSettlValueDateBusinessCenters(40953).
pub const NO_PROVISION_CASH_SETTL_VALUE_DATE_BUSINESS_CENTERS: u32 = 40953;
/// NoProvisionOptionExerciseBusinessCenters(40954).
pub const NO_PROVISION_OPTION_EXERCISE_BUSINESS_CENTERS: u32 = 40954;
/// NoProvisionOptionExpirationDateBusinessCenters(40955).
pub const NO_PROVISION_OPTION_EXPIRATION_DATE_BUSINESS_CENTERS: u32 = 40955;
/// NoProvisionOptionRelevantUnderlyingDateBusinessCenters(40956).
pub const NO_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_BUSINESS_CENTERS: u32 = 40956;
/// NoProvisionDateBusinessCenters(40957).
pub const NO_PROVISION_DATE_BUSINESS_CENTERS: u32 = 40957;
/// NoStreamCalculationPeriodBusinessCenters(40958).
pub const NO_STREAM_CALCULATION_PERIOD_BUSINESS_CENTERS: u32 = 40958;
/// NoStreamFirstPeriodStartDateBusinessCenters(40959).
pub const NO_STREAM_FIRST_PERIOD_START_DATE_BUSINESS_CENTERS: u32 = 40959;
/// NoStreamEffectiveDateBusinessCenters(40960).
pub const NO_STREAM_EFFECTIVE_DATE_BUSINESS_CENTERS: u32 = 40960;
/// NoStreamTerminationDateBusinessCenters(40961).
pub const NO_STREAM_TERMINATION_DATE_BUSINESS_CENTERS: u32 = 40961;
/// NoUnderlyingBusinessCenters(40962).
pub const NO_UNDERLYING_BUSINESS_CENTERS: u32 = 40962;
/// UnderlyingBusinessCenter(40963).
pub const UNDERLYING_BUSINESS_CENTER: u32 = 40963;
/// UnderlyingBusinessDayConvention(40964).
pub const UNDERLYING_BUSINESS_DAY_CONVENTION: u32 = 40964;
/// UnderlyingDateRollConvention(40965).
pub const UNDERLYING_DATE_ROLL_CONVENTION: u32 = 40965;
/// NoUnderlyingPaymentScheduleFixingDateBusinessCenters(40966).
pub const NO_UNDERLYING_PAYMENT_SCHEDULE_FIXING_DATE_BUSINESS_CENTERS: u32 = 40966;
/// NoUnderlyingPaymentScheduleInterimExchangeDateBusinessCenters(40967).
pub const NO_UNDERLYING_PAYMENT_SCHEDULE_INTERIM_EXCHANGE_DATE_BUSINESS_CENTERS: u32 = 40967;
/// NoUnderlyingPaymentStreamNonDeliverableFixingDatesBizCenters(40968).
pub const NO_UNDERLYING_PAYMENT_STREAM_NON_DELIVERABLE_FIXING_DATES_BIZ_CENTERS: u32 = 40968;
/// NoUnderlyingPaymentStreamPaymentDateBusinessCenters(40969).
pub const NO_UNDERLYING_PAYMENT_STREAM_PAYMENT_DATE_BUSINESS_CENTERS: u32 = 40969;
/// NoUnderlyingPaymentStreamResetDateBusinessCenters(40970).
pub const NO_UNDERLYING_PAYMENT_STREAM_RESET_DATE_BUSINESS_CENTERS: u32 = 40970;
/// NoUnderlyingPaymentStreamInitialFixingDateBusinessCenters(40971).
pub const NO_UNDERLYING_PAYMENT_STREAM_INITIAL_FIXING_DATE_BUSINESS_CENTERS: u32 = 40971;
/// NoUnderlyingPaymentStreamFixingDateBusinessCenters(40972).
pub const NO_UNDERLYING_PAYMENT_STREAM_FIXING_DATE_BUSINESS_CENTERS: u32 = 40972;
/// NoUnderlyingStreamCalculationPeriodBusinessCenters(40973).
pub const NO_UNDERLYING_STREAM_CALCULATION_PERIOD_BUSINESS_CENTERS: u32 = 40973;
/// NoUnderlyingStreamFirstPeriodStartDateBusinessCenters(40974).
pub const NO_UNDERLYING_STREAM_FIRST_PERIOD_START_DATE_BUSINESS_CENTERS: u32 = 40974;
/// NoUnderlyingStreamEffectiveDateBusinessCenters(40975).
pub const NO_UNDERLYING_STREAM_EFFECTIVE_DATE_BUSINESS_CENTERS: u32 = 40975;
/// NoUnderlyingStreamTerminationDateBusinessCenters(40976).
pub const NO_UNDERLYING_STREAM_TERMINATION_DATE_BUSINESS_CENTERS: u32 = 40976;
/// NoPaymentScheduleFixingDateBusinessCenters(40977).
pub const NO_PAYMENT_SCHEDULE_FIXING_DATE_BUSINESS_CENTERS: u32 = 40977;
/// EncodedLegStreamTextLen(40978).
pub const ENCODED_LEG_STREAM_TEXT_LEN: u32 = 40978;
/// EncodedLegStreamText(40979).
pub const ENCODED_LEG_STREAM_TEXT: u32 = 40979;
/// EncodedLegProvisionTextLen(40980).
pub const ENCODED_LEG_PROVISION_TEXT_LEN: u32 = 40980;
/// EncodedLegProvisionText(40981).
pub const ENCODED_LEG_PROVISION_TEXT: u32 = 40981;
/// EncodedStreamTextLen(40982).
pub const ENCODED_STREAM_TEXT_LEN: u32 = 40982;
/// EncodedStreamText(40983).
pub const ENCODED_STREAM_TEXT: u32 = 40983;
/// EncodedPaymentTextLen(40984).
pub const ENCODED_PAYMENT_TEXT_LEN: u32 = 40984;
/// EncodedPaymentText(40985).
pub const ENCODED_PAYMENT_TEXT: u32 = 40985;
/// EncodedProvisionTextLen(40986).
pub const ENCODED_PROVISION_TEXT_LEN: u32 = 40986;
/// EncodedProvisionText(40987).
pub const ENCODED_PROVISION_TEXT: u32 = 40987;
/// EncodedUnderlyingStreamTextLen(40988).
pub const ENCODED_UNDERLYING_STREAM_TEXT_LEN: u32 = 40988;
/// EncodedUnderlyingStreamText(40989).
pub const ENCODED_UNDERLYING_STREAM_TEXT: u32 = 40989;
/// LegMarketDisruptionFallbackValue(40990).
pub const LEG_MARKET_DISRUPTION_FALLBACK_VALUE: u32 = 40990;
/// MarketDisruptionValue(40991).
pub const MARKET_DISRUPTION_VALUE: u32 = 40991;
/// MarketDisruptionFallbackValue(40992).
pub const MARKET_DISRUPTION_FALLBACK_VALUE: u32 = 40992;
/// PaymentSubType(40993).
pub const PAYMENT_SUB_TYPE: u32 = 40993;
/// NoComplexEventAveragingObservations(40994).
pub const NO_COMPLEX_EVENT_AVERAGING_OBSERVATIONS: u32 = 40994;
/// ComplexEventAveragingObservationNumber(40995).
pub const COMPLEX_EVENT_AVERAGING_OBSERVATION_NUMBER: u32 = 40995;
/// ComplexEventAveragingWeight(40996).
pub const COMPLEX_EVENT_AVERAGING_WEIGHT: u32 = 40996;
/// NoComplexEventCreditEvents(40997).
pub const NO_COMPLEX_EVENT_CREDIT_EVENTS: u32 = 40997;
/// ComplexEventCreditEventType(40998).
pub const COMPLEX_EVENT_CREDIT_EVENT_TYPE: u32 = 40998;
/// ComplexEventCreditEventValue(40999).
pub const COMPLEX_EVENT_CREDIT_EVENT_VALUE: u32 = 40999;
/// ComplexEventCreditEventCurrency(41000).
pub const COMPLEX_EVENT_CREDIT_EVENT_CURRENCY: u32 = 41000;
/// ComplexEventCreditEventPeriod(41001).
pub const COMPLEX_EVENT_CREDIT_EVENT_PERIOD: u32 = 41001;
/// ComplexEventCreditEventUnit(41002).
pub const COMPLEX_EVENT_CREDIT_EVENT_UNIT: u32 = 41002;
/// ComplexEventCreditEventDayType(41003).
pub const COMPLEX_EVENT_CREDIT_EVENT_DAY_TYPE: u32 = 41003;
/// ComplexEventCreditEventRateSource(41004).
pub const COMPLEX_EVENT_CREDIT_EVENT_RATE_SOURCE: u32 = 41004;
/// NoComplexEventCreditEventQualifiers(41005).
pub const NO_COMPLEX_EVENT_CREDIT_EVENT_QUALIFIERS: u32 = 41005;
/// ComplexEventCreditEventQualifier(41006).
pub const COMPLEX_EVENT_CREDIT_EVENT_QUALIFIER: u32 = 41006;
/// NoComplexEventPeriodDateTimes(41007).
pub const NO_COMPLEX_EVENT_PERIOD_DATE_TIMES: u32 = 41007;
/// ComplexEventPeriodDate(41008).
pub const COMPLEX_EVENT_PERIOD_DATE: u32 = 41008;
/// ComplexEventPeriodTime(41009).
pub const COMPLEX_EVENT_PERIOD_TIME: u32 = 41009;
/// NoComplexEventPeriods(41010).
pub const NO_COMPLEX_EVENT_PERIODS: u32 = 41010;
/// ComplexEventPeriodType(41011).
pub const COMPLEX_EVENT_PERIOD_TYPE: u32 = 41011;
/// ComplexEventBusinessCenter(41012).
pub const COMPLEX_EVENT_BUSINESS_CENTER: u32 = 41012;
/// NoComplexEventRateSources(41013).
pub const NO_COMPLEX_EVENT_RATE_SOURCES: u32 = 41013;
/// ComplexEventRateSource(41014).
pub const COMPLEX_EVENT_RATE_SOURCE: u32 = 41014;
/// ComplexEventRateSourceType(41015).
pub const COMPLEX_EVENT_RATE_SOURCE_TYPE: u32 = 41015;
/// ComplexEventReferencePage(41016).
pub const COMPLEX_EVENT_REFERENCE_PAGE: u32 = 41016;
/// ComplexEventReferencePageHeading(41017).
pub const COMPLEX_EVENT_REFERENCE_PAGE_HEADING: u32 = 41017;
/// NoComplexEventDateBusinessCenters(41018).
pub const NO_COMPLEX_EVENT_DATE_BUSINESS_CENTERS: u32 = 41018;
/// ComplexEventDateBusinessCenter(41019).
pub const COMPLEX_EVENT_DATE_BUSINESS_CENTER: u32 = 41019;
/// ComplexEventDateUnadjusted(41020).
pub const COMPLEX_EVENT_DATE_UNADJUSTED: u32 = 41020;
/// ComplexEventDateRelativeTo(41021).
pub const COMPLEX_EVENT_DATE_RELATIVE_TO: u32 = 41021;
/// ComplexEventDateOffsetPeriod(41022).
pub const COMPLEX_EVENT_DATE_OFFSET_PERIOD: u32 = 41022;
/// ComplexEventDateOffsetUnit(41023).
pub const COMPLEX_EVENT_DATE_OFFSET_UNIT: u32 = 41023;
/// ComplexEventDateOffsetDayType(41024).
pub const COMPLEX_EVENT_DATE_OFFSET_DAY_TYPE: u32 = 41024;
/// ComplexEventDateBusinessDayConvention(41025).
pub const COMPLEX_EVENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 41025;
/// ComplexEventDateAdjusted(41026).
pub const COMPLEX_EVENT_DATE_ADJUSTED: u32 = 41026;
/// ComplexEventFixingTime(41027).
pub const COMPLEX_EVENT_FIXING_TIME: u32 = 41027;
/// ComplexEventFixingTimeBusinessCenter(41028).
pub const COMPLEX_EVENT_FIXING_TIME_BUSINESS_CENTER: u32 = 41028;
/// NoComplexEventCreditEventSources(41029).
pub const NO_COMPLEX_EVENT_CREDIT_EVENT_SOURCES: u32 = 41029;
/// ComplexEventCreditEventSource(41030).
pub const COMPLEX_EVENT_CREDIT_EVENT_SOURCE: u32 = 41030;
/// NoComplexEventSchedules(41031).
pub const NO_COMPLEX_EVENT_SCHEDULES: u32 = 41031;
/// ComplexEventScheduleStartDate(41032).
pub const COMPLEX_EVENT_SCHEDULE_START_DATE: u32 = 41032;
/// ComplexEventScheduleEndDate(41033).
pub const COMPLEX_EVENT_SCHEDULE_END_DATE: u32 = 41033;
/// ComplexEventScheduleFrequencyPeriod(41034).
pub const COMPLEX_EVENT_SCHEDULE_FREQUENCY_PERIOD: u32 = 41034;
/// ComplexEventScheduleFrequencyUnit(41035).
pub const COMPLEX_EVENT_SCHEDULE_FREQUENCY_UNIT: u32 = 41035;
/// ComplexEventScheduleRollConvention(41036).
pub const COMPLEX_EVENT_SCHEDULE_ROLL_CONVENTION: u32 = 41036;
/// NoDeliverySchedules(41037).
pub const NO_DELIVERY_SCHEDULES: u32 = 41037;
/// DeliveryScheduleType(41038).
pub const DELIVERY_SCHEDULE_TYPE: u32 = 41038;
/// DeliveryScheduleXID(41039).
pub const DELIVERY_SCHEDULE_X_ID: u32 = 41039;
/// DeliveryScheduleNotional(41040).
pub const DELIVERY_SCHEDULE_NOTIONAL: u32 = 41040;
/// DeliveryScheduleNotionalUnitOfMeasure(41041).
pub const DELIVERY_SCHEDULE_NOTIONAL_UNIT_OF_MEASURE: u32 = 41041;
/// DeliveryScheduleNotionalCommodityFrequency(41042).
pub const DELIVERY_SCHEDULE_NOTIONAL_COMMODITY_FREQUENCY: u32 = 41042;
/// DeliveryScheduleNegativeTolerance(41043).
pub const DELIVERY_SCHEDULE_NEGATIVE_TOLERANCE: u32 = 41043;
/// DeliverySchedulePositiveTolerance(41044).
pub const DELIVERY_SCHEDULE_POSITIVE_TOLERANCE: u32 = 41044;
/// DeliveryScheduleToleranceUnitOfMeasure(41045).
pub const DELIVERY_SCHEDULE_TOLERANCE_UNIT_OF_MEASURE: u32 = 41045;
/// DeliveryScheduleToleranceType(41046).
pub const DELIVERY_SCHEDULE_TOLERANCE_TYPE: u32 = 41046;
/// DeliveryScheduleSettlCountry(41047).
pub const DELIVERY_SCHEDULE_SETTL_COUNTRY: u32 = 41047;
/// DeliveryScheduleSettlTimeZone(41048).
pub const DELIVERY_SCHEDULE_SETTL_TIME_ZONE: u32 = 41048;
/// DeliveryScheduleSettlFlowType(41049).
pub const DELIVERY_SCHEDULE_SETTL_FLOW_TYPE: u32 = 41049;
/// DeliveryScheduleSettlHolidaysProcessingInstruction(41050).
pub const DELIVERY_SCHEDULE_SETTL_HOLIDAYS_PROCESSING_INSTRUCTION: u32 = 41050;
/// NoDeliveryScheduleSettlDays(41051).
pub const NO_DELIVERY_SCHEDULE_SETTL_DAYS: u32 = 41051;
/// DeliveryScheduleSettlDay(41052).
pub const DELIVERY_SCHEDULE_SETTL_DAY: u32 = 41052;
/// DeliveryScheduleSettlTotalHours(41053).
pub const DELIVERY_SCHEDULE_SETTL_TOTAL_HOURS: u32 = 41053;
/// NoDeliveryScheduleSettlTimes(41054).
pub const NO_DELIVERY_SCHEDULE_SETTL_TIMES: u32 = 41054;
/// DeliveryScheduleSettlStart(41055).
pub const DELIVERY_SCHEDULE_SETTL_START: u32 = 41055;
/// DeliveryScheduleSettlEnd(41056).
pub const DELIVERY_SCHEDULE_SETTL_END: u32 = 41056;
/// DeliveryScheduleSettlTimeType(41057).
pub const DELIVERY_SCHEDULE_SETTL_TIME_TYPE: u32 = 41057;
/// DeliveryStreamType(41058).
pub const DELIVERY_STREAM_TYPE: u32 = 41058;
/// DeliveryStreamPipeline(41059).
pub const DELIVERY_STREAM_PIPELINE: u32 = 41059;
/// DeliveryStreamEntryPoint(41060).
pub const DELIVERY_STREAM_ENTRY_POINT: u32 = 41060;
/// DeliveryStreamWithdrawalPoint(41061).
pub const DELIVERY_STREAM_WITHDRAWAL_POINT: u32 = 41061;
/// DeliveryStreamDeliveryPoint(41062).
pub const DELIVERY_STREAM_DELIVERY_POINT: u32 = 41062;
/// DeliveryStreamDeliveryRestriction(41063).
pub const DELIVERY_STREAM_DELIVERY_RESTRICTION: u32 = 41063;
/// DeliveryStreamDeliveryContingency(41064).
pub const DELIVERY_STREAM_DELIVERY_CONTINGENCY: u32 = 41064;
/// DeliveryStreamDeliveryContingentPartySide(41065).
pub const DELIVERY_STREAM_DELIVERY_CONTINGENT_PARTY_SIDE: u32 = 41065;
/// DeliveryStreamDeliverAtSourceIndicator(41066).
pub const DELIVERY_STREAM_DELIVER_AT_SOURCE_INDICATOR: u32 = 41066;
/// DeliveryStreamRiskApportionment(41067).
pub const DELIVERY_STREAM_RISK_APPORTIONMENT: u32 = 41067;
/// DeliveryStreamTitleTransferLocation(41068).
pub const DELIVERY_STREAM_TITLE_TRANSFER_LOCATION: u32 = 41068;
/// DeliveryStreamTitleTransferCondition(41069).
pub const DELIVERY_STREAM_TITLE_TRANSFER_CONDITION: u32 = 41069;
/// DeliveryStreamImporterOfRecord(41070).
pub const DELIVERY_STREAM_IMPORTER_OF_RECORD: u32 = 41070;
/// DeliveryStreamNegativeTolerance(41071).
pub const DELIVERY_STREAM_NEGATIVE_TOLERANCE: u32 = 41071;
/// DeliveryStreamPositiveTolerance(41072).
pub const DELIVERY_STREAM_POSITIVE_TOLERANCE: u32 = 41072;
/// DeliveryStreamToleranceUnitOfMeasure(41073).
pub const DELIVERY_STREAM_TOLERANCE_UNIT_OF_MEASURE: u32 = 41073;
/// DeliveryStreamToleranceType(41074).
pub const DELIVERY_STREAM_TOLERANCE_TYPE: u32 = 41074;
/// DeliveryStreamToleranceOptionSide(41075).
pub const DELIVERY_STREAM_TOLERANCE_OPTION_SIDE: u32 = 41075;
/// DeliveryStreamTotalPositiveTolerance(41076).
pub const DELIVERY_STREAM_TOTAL_POSITIVE_TOLERANCE: u32 = 41076;
/// DeliveryStreamTotalNegativeTolerance(41077).
pub const DELIVERY_STREAM_TOTAL_NEGATIVE_TOLERANCE: u32 = 41077;
/// DeliveryStreamNotionalConversionFactor(41078).
pub const DELIVERY_STREAM_NOTIONAL_CONVERSION_FACTOR: u32 = 41078;
/// DeliveryStreamTransportEquipment(41079).
pub const DELIVERY_STREAM_TRANSPORT_EQUIPMENT: u32 = 41079;
/// DeliveryStreamElectingPartySide(41080).
pub const DELIVERY_STREAM_ELECTING_PARTY_SIDE: u32 = 41080;
/// NoDeliveryStreamCycles(41081).
pub const NO_DELIVERY_STREAM_CYCLES: u32 = 41081;
/// DeliveryStreamCycleDesc(41082).
pub const DELIVERY_STREAM_CYCLE_DESC: u32 = 41082;
/// EncodedDeliveryStreamCycleDescLen(41083).
pub const ENCODED_DELIVERY_STREAM_CYCLE_DESC_LEN: u32 = 41083;
/// EncodedDeliveryStreamCycleDesc(41084).
pub const ENCODED_DELIVERY_STREAM_CYCLE_DESC: u32 = 41084;
/// NoDeliveryStreamCommoditySources(41085).
pub const NO_DELIVERY_STREAM_COMMODITY_SOURCES: u32 = 41085;
/// DeliveryStreamCommoditySource(41086).
pub const DELIVERY_STREAM_COMMODITY_SOURCE: u32 = 41086;
/// MarketDisruptionProvision(41087).
pub const MARKET_DISRUPTION_PROVISION: u32 = 41087;
/// MarketDisruptionFallbackProvision(41088).
pub const MARKET_DISRUPTION_FALLBACK_PROVISION: u32 = 41088;
/// MarketDisruptionMaximumDays(41089).
pub const MARKET_DISRUPTION_MAXIMUM_DAYS: u32 = 41089;
/// MarketDisruptionMaterialityPercentage(41090).
pub const MARKET_DISRUPTION_MATERIALITY_PERCENTAGE: u32 = 41090;
/// MarketDisruptionMinimumFuturesContracts(41091).
pub const MARKET_DISRUPTION_MINIMUM_FUTURES_CONTRACTS: u32 = 41091;
/// NoMarketDisruptionEvents(41092).
pub const NO_MARKET_DISRUPTION_EVENTS: u32 = 41092;
/// MarketDisruptionEvent(41093).
pub const MARKET_DISRUPTION_EVENT: u32 = 41093;
/// NoMarketDisruptionFallbacks(41094).
pub const NO_MARKET_DISRUPTION_FALLBACKS: u32 = 41094;
/// MarketDisruptionFallbackType(41095).
pub const MARKET_DISRUPTION_FALLBACK_TYPE: u32 = 41095;
/// NoMarketDisruptionFallbackReferencePrices(41096).
pub const NO_MARKET_DISRUPTION_FALLBACK_REFERENCE_PRICES: u32 = 41096;
/// MarketDisruptionFallbackUnderlierType(41097).
pub const MARKET_DISRUPTION_FALLBACK_UNDERLIER_TYPE: u32 = 41097;
/// MarketDisruptionFallbackUnderlierSecurityID(41098).
pub const MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_ID: u32 = 41098;
/// MarketDisruptionFallbackUnderlierSecurityIDSource(41099).
pub const MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_ID_SOURCE: u32 = 41099;
/// MarketDisruptionFallbackUnderlierSecurityDesc(41100).
pub const MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_DESC: u32 = 41100;
/// EncodedMarketDisruptionFallbackUnderlierSecurityDescLen(41101).
pub const ENCODED_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_DESC_LEN: u32 = 41101;
/// EncodedMarketDisruptionFallbackUnderlierSecurityDesc(41102).
pub const ENCODED_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_DESC: u32 = 41102;
/// MarketDisruptionFallbackOpenUnits(41103).
pub const MARKET_DISRUPTION_FALLBACK_OPEN_UNITS: u32 = 41103;
/// MarketDisruptionFallbackBasketCurrency(41104).
pub const MARKET_DISRUPTION_FALLBACK_BASKET_CURRENCY: u32 = 41104;
/// MarketDisruptionFallbackBasketDivisor(41105).
pub const MARKET_DISRUPTION_FALLBACK_BASKET_DIVISOR: u32 = 41105;
/// ExerciseDesc(41106).
pub const EXERCISE_DESC: u32 = 41106;
/// EncodedExerciseDescLen(41107).
pub const ENCODED_EXERCISE_DESC_LEN: u32 = 41107;
/// EncodedExerciseDesc(41108).
pub const ENCODED_EXERCISE_DESC: u32 = 41108;
/// AutomaticExerciseIndicator(41109).
pub const AUTOMATIC_EXERCISE_INDICATOR: u32 = 41109;
/// AutomaticExerciseThresholdRate(41110).
pub const AUTOMATIC_EXERCISE_THRESHOLD_RATE: u32 = 41110;
/// ExerciseConfirmationMethod(41111).
pub const EXERCISE_CONFIRMATION_METHOD: u32 = 41111;
/// ManualNoticeBusinessCenter(41112).
pub const MANUAL_NOTICE_BUSINESS_CENTER: u32 = 41112;
/// FallbackExerciseIndicator(41113).
pub const FALLBACK_EXERCISE_INDICATOR: u32 = 41113;
/// LimitedRightToConfirmIndicator(41114).
pub const LIMITED_RIGHT_TO_CONFIRM_INDICATOR: u32 = 41114;
/// ExerciseSplitTicketIndicator(41115).
pub const EXERCISE_SPLIT_TICKET_INDICATOR: u32 = 41115;
/// NoOptionExerciseBusinessCenters(41116).
pub const NO_OPTION_EXERCISE_BUSINESS_CENTERS: u32 = 41116;
/// OptionExerciseBusinessCenter(41117).
pub const OPTION_EXERCISE_BUSINESS_CENTER: u32 = 41117;
/// OptionExerciseBusinessDayConvention(41118).
pub const OPTION_EXERCISE_BUSINESS_DAY_CONVENTION: u32 = 41118;
/// OptionExerciseEarliestDateOffsetDayType(41119).
pub const OPTION_EXERCISE_EARLIEST_DATE_OFFSET_DAY_TYPE: u32 = 41119;
/// OptionExerciseEarliestDateOffsetPeriod(41120).
pub const OPTION_EXERCISE_EARLIEST_DATE_OFFSET_PERIOD: u32 = 41120;
/// OptionExerciseEarliestDateOffsetUnit(41121).
pub const OPTION_EXERCISE_EARLIEST_DATE_OFFSET_UNIT: u32 = 41121;
/// OptionExerciseFrequencyPeriod(41122).
pub const OPTION_EXERCISE_FREQUENCY_PERIOD: u32 = 41122;
/// OptionExerciseFrequencyUnit(41123).
pub const OPTION_EXERCISE_FREQUENCY_UNIT: u32 = 41123;
/// OptionExerciseStartDateUnadjusted(41124).
pub const OPTION_EXERCISE_START_DATE_UNADJUSTED: u32 = 41124;
/// OptionExerciseStartDateRelativeTo(41125).
pub const OPTION_EXERCISE_START_DATE_RELATIVE_TO: u32 = 41125;
/// OptionExerciseStartDateOffsetPeriod(41126).
pub const OPTION_EXERCISE_START_DATE_OFFSET_PERIOD: u32 = 41126;
/// OptionExerciseStartDateOffsetUnit(41127).
pub const OPTION_EXERCISE_START_DATE_OFFSET_UNIT: u32 = 41127;
/// OptionExerciseStartDateOffsetDayType(41128).
pub const OPTION_EXERCISE_START_DATE_OFFSET_DAY_TYPE: u32 = 41128;
/// OptionExerciseStartDateAdjusted(41129).
pub const OPTION_EXERCISE_START_DATE_ADJUSTED: u32 = 41129;
/// OptionExerciseSkip(41130).
pub const OPTION_EXERCISE_SKIP: u32 = 41130;
/// OptionExerciseNominationDeadline(41131).
pub const OPTION_EXERCISE_NOMINATION_DEADLINE: u32 = 41131;
/// OptionExerciseFirstDateUnadjusted(41132).
pub const OPTION_EXERCISE_FIRST_DATE_UNADJUSTED: u32 = 41132;
/// OptionExerciseLastDateUnadjusted(41133).
pub const OPTION_EXERCISE_LAST_DATE_UNADJUSTED: u32 = 41133;
/// OptionExerciseEarliestTime(41134).
pub const OPTION_EXERCISE_EARLIEST_TIME: u32 = 41134;
/// OptionExerciseLatestTime(41135).
pub const OPTION_EXERCISE_LATEST_TIME: u32 = 41135;
/// OptionExerciseTimeBusinessCenter(41136).
pub const OPTION_EXERCISE_TIME_BUSINESS_CENTER: u32 = 41136;
/// NoOptionExerciseDates(41137).
pub const NO_OPTION_EXERCISE_DATES: u32 = 41137;
/// OptionExerciseDate(41138).
pub const OPTION_EXERCISE_DATE: u32 = 41138;
/// OptionExerciseDateType(41139).
pub const OPTION_EXERCISE_DATE_TYPE: u32 = 41139;
/// NoOptionExerciseExpirationDateBusinessCenters(41140).
pub const NO_OPTION_EXERCISE_EXPIRATION_DATE_BUSINESS_CENTERS: u32 = 41140;
/// OptionExerciseExpirationDateBusinessCenter(41141).
pub const OPTION_EXERCISE_EXPIRATION_DATE_BUSINESS_CENTER: u32 = 41141;
/// OptionExerciseExpirationDateBusinessDayConvention(41142).
pub const OPTION_EXERCISE_EXPIRATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 41142;
/// OptionExerciseExpirationDateRelativeTo(41143).
pub const OPTION_EXERCISE_EXPIRATION_DATE_RELATIVE_TO: u32 = 41143;
/// OptionExerciseExpirationDateOffsetPeriod(41144).
pub const OPTION_EXERCISE_EXPIRATION_DATE_OFFSET_PERIOD: u32 = 41144;
/// OptionExerciseExpirationDateOffsetUnit(41145).
pub const OPTION_EXERCISE_EXPIRATION_DATE_OFFSET_UNIT: u32 = 41145;
/// OptionExerciseExpirationFrequencyPeriod(41146).
pub const OPTION_EXERCISE_EXPIRATION_FREQUENCY_PERIOD: u32 = 41146;
/// OptionExerciseExpirationFrequencyUnit(41147).
pub const OPTION_EXERCISE_EXPIRATION_FREQUENCY_UNIT: u32 = 41147;
/// OptionExerciseExpirationRollConvention(41148).
pub const OPTION_EXERCISE_EXPIRATION_ROLL_CONVENTION: u32 = 41148;
/// OptionExerciseExpirationDateOffsetDayType(41149).
pub const OPTION_EXERCISE_EXPIRATION_DATE_OFFSET_DAY_TYPE: u32 = 41149;
/// OptionExerciseExpirationTime(41150).
pub const OPTION_EXERCISE_EXPIRATION_TIME: u32 = 41150;
/// OptionExerciseExpirationTimeBusinessCenter(41151).
pub const OPTION_EXERCISE_EXPIRATION_TIME_BUSINESS_CENTER: u32 = 41151;
/// NoOptionExerciseExpirationDates(41152).
pub const NO_OPTION_EXERCISE_EXPIRATION_DATES: u32 = 41152;
/// OptionExerciseExpirationDate(41153).
pub const OPTION_EXERCISE_EXPIRATION_DATE: u32 = 41153;
/// OptionExerciseExpirationDateType(41154).
pub const OPTION_EXERCISE_EXPIRATION_DATE_TYPE: u32 = 41154;
/// PaymentUnitOfMeasure(41155).
pub const PAYMENT_UNIT_OF_MEASURE: u32 = 41155;
/// PaymentDateRelativeTo(41156).
pub const PAYMENT_DATE_RELATIVE_TO: u32 = 41156;
/// PaymentDateOffsetPeriod(41157).
pub const PAYMENT_DATE_OFFSET_PERIOD: u32 = 41157;
/// PaymentDateOffsetUnit(41158).
pub const PAYMENT_DATE_OFFSET_UNIT: u32 = 41158;
/// PaymentDateOffsetDayType(41159).
pub const PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 41159;
/// PaymentForwardStartType(41160).
pub const PAYMENT_FORWARD_START_TYPE: u32 = 41160;
/// NoPaymentScheduleFixingDays(41161).
pub const NO_PAYMENT_SCHEDULE_FIXING_DAYS: u32 = 41161;
/// PaymentScheduleFixingDayOfWeek(41162).
pub const PAYMENT_SCHEDULE_FIXING_DAY_OF_WEEK: u32 = 41162;
/// PaymentScheduleFixingDayNumber(41163).
pub const PAYMENT_SCHEDULE_FIXING_DAY_NUMBER: u32 = 41163;
/// PaymentScheduleXID(41164).
pub const PAYMENT_SCHEDULE_X_ID: u32 = 41164;
/// PaymentScheduleXIDRef(41165).
pub const PAYMENT_SCHEDULE_X_ID_REF: u32 = 41165;
/// PaymentScheduleRateCurrency(41166).
pub const PAYMENT_SCHEDULE_RATE_CURRENCY: u32 = 41166;
/// PaymentScheduleRateUnitOfMeasure(41167).
pub const PAYMENT_SCHEDULE_RATE_UNIT_OF_MEASURE: u32 = 41167;
/// PaymentScheduleRateConversionFactor(41168).
pub const PAYMENT_SCHEDULE_RATE_CONVERSION_FACTOR: u32 = 41168;
/// PaymentScheduleRateSpreadType(41169).
pub const PAYMENT_SCHEDULE_RATE_SPREAD_TYPE: u32 = 41169;
/// PaymentScheduleSettlPeriodPrice(41170).
pub const PAYMENT_SCHEDULE_SETTL_PERIOD_PRICE: u32 = 41170;
/// PaymentScheduleSettlPeriodPriceCurrency(41171).
pub const PAYMENT_SCHEDULE_SETTL_PERIOD_PRICE_CURRENCY: u32 = 41171;
/// PaymentScheduleSettlPeriodPriceUnitOfMeasure(41172).
pub const PAYMENT_SCHEDULE_SETTL_PERIOD_PRICE_UNIT_OF_MEASURE: u32 = 41172;
/// PaymentScheduleStepUnitOfMeasure(41173).
pub const PAYMENT_SCHEDULE_STEP_UNIT_OF_MEASURE: u32 = 41173;
/// PaymentScheduleFixingDayDistribution(41174).
pub const PAYMENT_SCHEDULE_FIXING_DAY_DISTRIBUTION: u32 = 41174;
/// PaymentScheduleFixingDayCount(41175).
pub const PAYMENT_SCHEDULE_FIXING_DAY_COUNT: u32 = 41175;
/// PaymentScheduleFixingLagPeriod(41176).
pub const PAYMENT_SCHEDULE_FIXING_LAG_PERIOD: u32 = 41176;
/// PaymentScheduleFixingLagUnit(41177).
pub const PAYMENT_SCHEDULE_FIXING_LAG_UNIT: u32 = 41177;
/// PaymentScheduleFixingFirstObservationDateOffsetPeriod(41178).
pub const PAYMENT_SCHEDULE_FIXING_FIRST_OBSERVATION_DATE_OFFSET_PERIOD: u32 = 41178;
/// PaymentScheduleFixingFirstObservationDateOffsetUnit(41179).
pub const PAYMENT_SCHEDULE_FIXING_FIRST_OBSERVATION_DATE_OFFSET_UNIT: u32 = 41179;
/// PaymentStreamFlatRateIndicator(41180).
pub const PAYMENT_STREAM_FLAT_RATE_INDICATOR: u32 = 41180;
/// PaymentStreamFlatRateAmount(41181).
pub const PAYMENT_STREAM_FLAT_RATE_AMOUNT: u32 = 41181;
/// PaymentStreamFlatRateCurrency(41182).
pub const PAYMENT_STREAM_FLAT_RATE_CURRENCY: u32 = 41182;
/// PaymentStreamMaximumPaymentAmount(41183).
pub const PAYMENT_STREAM_MAXIMUM_PAYMENT_AMOUNT: u32 = 41183;
/// PaymentStreamMaximumPaymentCurrency(41184).
pub const PAYMENT_STREAM_MAXIMUM_PAYMENT_CURRENCY: u32 = 41184;
/// PaymentStreamMaximumTransactionAmount(41185).
pub const PAYMENT_STREAM_MAXIMUM_TRANSACTION_AMOUNT: u32 = 41185;
/// PaymentStreamMaximumTransactionCurrency(41186).
pub const PAYMENT_STREAM_MAXIMUM_TRANSACTION_CURRENCY: u32 = 41186;
/// PaymentStreamFixedAmountUnitOfMeasure(41187).
pub const PAYMENT_STREAM_FIXED_AMOUNT_UNIT_OF_MEASURE: u32 = 41187;
/// PaymentStreamTotalFixedAmount(41188).
pub const PAYMENT_STREAM_TOTAL_FIXED_AMOUNT: u32 = 41188;
/// PaymentStreamWorldScaleRate(41189).
pub const PAYMENT_STREAM_WORLD_SCALE_RATE: u32 = 41189;
/// PaymentStreamContractPrice(41190).
pub const PAYMENT_STREAM_CONTRACT_PRICE: u32 = 41190;
/// PaymentStreamContractPriceCurrency(41191).
pub const PAYMENT_STREAM_CONTRACT_PRICE_CURRENCY: u32 = 41191;
/// NoPaymentStreamPricingBusinessCenters(41192).
pub const NO_PAYMENT_STREAM_PRICING_BUSINESS_CENTERS: u32 = 41192;
/// PaymentStreamPricingBusinessCenter(41193).
pub const PAYMENT_STREAM_PRICING_BUSINESS_CENTER: u32 = 41193;
/// PaymentStreamRateIndex2CurvePeriod(41194).
pub const PAYMENT_STREAM_RATE_INDEX2_CURVE_PERIOD: u32 = 41194;
/// PaymentStreamRateIndex2CurveUnit(41195).
pub const PAYMENT_STREAM_RATE_INDEX2_CURVE_UNIT: u32 = 41195;
/// PaymentStreamRateIndexLocation(41196).
pub const PAYMENT_STREAM_RATE_INDEX_LOCATION: u32 = 41196;
/// PaymentStreamRateIndexLevel(41197).
pub const PAYMENT_STREAM_RATE_INDEX_LEVEL: u32 = 41197;
/// PaymentStreamRateIndexUnitOfMeasure(41198).
pub const PAYMENT_STREAM_RATE_INDEX_UNIT_OF_MEASURE: u32 = 41198;
/// PaymentStreamSettlLevel(41199).
pub const PAYMENT_STREAM_SETTL_LEVEL: u32 = 41199;
/// PaymentStreamReferenceLevel(41200).
pub const PAYMENT_STREAM_REFERENCE_LEVEL: u32 = 41200;
/// PaymentStreamReferenceLevelUnitOfMeasure(41201).
pub const PAYMENT_STREAM_REFERENCE_LEVEL_UNIT_OF_MEASURE: u32 = 41201;
/// PaymentStreamReferenceLevelEqualsZeroIndicator(41202).
pub const PAYMENT_STREAM_REFERENCE_LEVEL_EQUALS_ZERO_INDICATOR: u32 = 41202;
/// PaymentStreamRateSpreadCurrency(41203).
pub const PAYMENT_STREAM_RATE_SPREAD_CURRENCY: u32 = 41203;
/// PaymentStreamRateSpreadUnitOfMeasure(41204).
pub const PAYMENT_STREAM_RATE_SPREAD_UNIT_OF_MEASURE: u32 = 41204;
/// PaymentStreamRateConversionFactor(41205).
pub const PAYMENT_STREAM_RATE_CONVERSION_FACTOR: u32 = 41205;
/// PaymentStreamRateSpreadType(41206).
pub const PAYMENT_STREAM_RATE_SPREAD_TYPE: u32 = 41206;
/// PaymentStreamLastResetRate(41207).
pub const PAYMENT_STREAM_LAST_RESET_RATE: u32 = 41207;
/// PaymentStreamFinalRate(41208).
pub const PAYMENT_STREAM_FINAL_RATE: u32 = 41208;
/// PaymentStreamCalculationLagPeriod(41209).
pub const PAYMENT_STREAM_CALCULATION_LAG_PERIOD: u32 = 41209;
/// PaymentStreamCalculationLagUnit(41210).
pub const PAYMENT_STREAM_CALCULATION_LAG_UNIT: u32 = 41210;
/// PaymentStreamFirstObservationDateOffsetPeriod(41211).
pub const PAYMENT_STREAM_FIRST_OBSERVATION_DATE_OFFSET_PERIOD: u32 = 41211;
/// PaymentStreamFirstObservationDateOffsetUnit(41212).
pub const PAYMENT_STREAM_FIRST_OBSERVATION_DATE_OFFSET_UNIT: u32 = 41212;
/// PaymentStreamPricingDayType(41213).
pub const PAYMENT_STREAM_PRICING_DAY_TYPE: u32 = 41213;
/// PaymentStreamPricingDayDistribution(41214).
pub const PAYMENT_STREAM_PRICING_DAY_DISTRIBUTION: u32 = 41214;
/// PaymentStreamPricingDayCount(41215).
pub const PAYMENT_STREAM_PRICING_DAY_COUNT: u32 = 41215;
/// PaymentStreamPricingBusinessCalendar(41216).
pub const PAYMENT_STREAM_PRICING_BUSINESS_CALENDAR: u32 = 41216;
/// PaymentStreamPricingBusinessDayConvention(41217).
pub const PAYMENT_STREAM_PRICING_BUSINESS_DAY_CONVENTION: u32 = 41217;
/// DeliveryStreamRiskApportionmentSource(41218).
pub const DELIVERY_STREAM_RISK_APPORTIONMENT_SOURCE: u32 = 41218;
/// LegDeliveryStreamRiskApportionmentSource(41219).
pub const LEG_DELIVERY_STREAM_RISK_APPORTIONMENT_SOURCE: u32 = 41219;
/// NoPaymentStreamPaymentDates(41220).
pub const NO_PAYMENT_STREAM_PAYMENT_DATES: u32 = 41220;
/// PaymentStreamPaymentDate(41221).
pub const PAYMENT_STREAM_PAYMENT_DATE: u32 = 41221;
/// PaymentStreamPaymentDateType(41222).
pub const PAYMENT_STREAM_PAYMENT_DATE_TYPE: u32 = 41222;
/// PaymentStreamMasterAgreementPaymentDatesIndicator(41223).
pub const PAYMENT_STREAM_MASTER_AGREEMENT_PAYMENT_DATES_INDICATOR: u32 = 41223;
/// NoPaymentStreamPricingDates(41224).
pub const NO_PAYMENT_STREAM_PRICING_DATES: u32 = 41224;
/// PaymentStreamPricingDate(41225).
pub const PAYMENT_STREAM_PRICING_DATE: u32 = 41225;
/// PaymentStreamPricingDateType(41226).
pub const PAYMENT_STREAM_PRICING_DATE_TYPE: u32 = 41226;
/// NoPaymentStreamPricingDays(41227).
pub const NO_PAYMENT_STREAM_PRICING_DAYS: u32 = 41227;
/// PaymentStreamPricingDayOfWeek(41228).
pub const PAYMENT_STREAM_PRICING_DAY_OF_WEEK: u32 = 41228;
/// PaymentStreamPricingDayNumber(41229).
pub const PAYMENT_STREAM_PRICING_DAY_NUMBER: u32 = 41229;
/// NoPricingDateBusinessCenters(41230).
pub const NO_PRICING_DATE_BUSINESS_CENTERS: u32 = 41230;
/// PricingDateBusinessCenter(41231).
pub const PRICING_DATE_BUSINESS_CENTER: u32 = 41231;
/// PricingDateUnadjusted(41232).
pub const PRICING_DATE_UNADJUSTED: u32 = 41232;
/// PricingDateBusinessDayConvention(41233).
pub const PRICING_DATE_BUSINESS_DAY_CONVENTION: u32 = 41233;
/// PricingDateAdjusted(41234).
pub const PRICING_DATE_ADJUSTED: u32 = 41234;
/// PricingTime(41235).
pub const PRICING_TIME: u32 = 41235;
/// PricingTimeBusinessCenter(41236).
pub const PRICING_TIME_BUSINESS_CENTER: u32 = 41236;
/// NoStreamAssetAttributes(41237).
pub const NO_STREAM_ASSET_ATTRIBUTES: u32 = 41237;
/// StreamAssetAttributeType(41238).
pub const STREAM_ASSET_ATTRIBUTE_TYPE: u32 = 41238;
/// StreamAssetAttributeValue(41239).
pub const STREAM_ASSET_ATTRIBUTE_VALUE: u32 = 41239;
/// StreamAssetAttributeLimit(41240).
pub const STREAM_ASSET_ATTRIBUTE_LIMIT: u32 = 41240;
/// NoStreamCalculationPeriodDates(41241).
pub const NO_STREAM_CALCULATION_PERIOD_DATES: u32 = 41241;
/// StreamCalculationPeriodDate(41242).
pub const STREAM_CALCULATION_PERIOD_DATE: u32 = 41242;
/// StreamCalculationPeriodDateType(41243).
pub const STREAM_CALCULATION_PERIOD_DATE_TYPE: u32 = 41243;
/// StreamCalculationPeriodDatesXID(41244).
pub const STREAM_CALCULATION_PERIOD_DATES_X_ID: u32 = 41244;
/// StreamCalculationPeriodDatesXIDRef(41245).
pub const STREAM_CALCULATION_PERIOD_DATES_X_ID_REF: u32 = 41245;
/// StreamCalculationBalanceOfFirstPeriod(41246).
pub const STREAM_CALCULATION_BALANCE_OF_FIRST_PERIOD: u32 = 41246;
/// StreamCalculationCorrectionPeriod(41247).
pub const STREAM_CALCULATION_CORRECTION_PERIOD: u32 = 41247;
/// StreamCalculationCorrectionUnit(41248).
pub const STREAM_CALCULATION_CORRECTION_UNIT: u32 = 41248;
/// NoStreamCommoditySettlBusinessCenters(41249).
pub const NO_STREAM_COMMODITY_SETTL_BUSINESS_CENTERS: u32 = 41249;
/// StreamCommoditySettlBusinessCenter(41250).
pub const STREAM_COMMODITY_SETTL_BUSINESS_CENTER: u32 = 41250;
/// StreamCommodityBase(41251).
pub const STREAM_COMMODITY_BASE: u32 = 41251;
/// StreamCommodityType(41252).
pub const STREAM_COMMODITY_TYPE: u32 = 41252;
/// StreamCommoditySecurityID(41253).
pub const STREAM_COMMODITY_SECURITY_ID: u32 = 41253;
/// StreamCommoditySecurityIDSource(41254).
pub const STREAM_COMMODITY_SECURITY_ID_SOURCE: u32 = 41254;
/// StreamCommodityDesc(41255).
pub const STREAM_COMMODITY_DESC: u32 = 41255;
/// EncodedStreamCommodityDescLen(41256).
pub const ENCODED_STREAM_COMMODITY_DESC_LEN: u32 = 41256;
/// EncodedStreamCommodityDesc(41257).
pub const ENCODED_STREAM_COMMODITY_DESC: u32 = 41257;
/// StreamCommodityUnitOfMeasure(41258).
pub const STREAM_COMMODITY_UNIT_OF_MEASURE: u32 = 41258;
/// StreamCommodityCurrency(41259).
pub const STREAM_COMMODITY_CURRENCY: u32 = 41259;
/// StreamCommodityExchange(41260).
pub const STREAM_COMMODITY_EXCHANGE: u32 = 41260;
/// StreamCommodityRateSource(41261).
pub const STREAM_COMMODITY_RATE_SOURCE: u32 = 41261;
/// StreamCommodityRateReferencePage(41262).
pub const STREAM_COMMODITY_RATE_REFERENCE_PAGE: u32 = 41262;
/// StreamCommodityRateReferencePageHeading(41263).
pub const STREAM_COMMODITY_RATE_REFERENCE_PAGE_HEADING: u32 = 41263;
/// StreamDataProvider(41264).
pub const STREAM_DATA_PROVIDER: u32 = 41264;
/// StreamCommodityPricingType(41265).
pub const STREAM_COMMODITY_PRICING_TYPE: u32 = 41265;
/// StreamCommodityNearbySettlDayPeriod(41266).
pub const STREAM_COMMODITY_NEARBY_SETTL_DAY_PERIOD: u32 = 41266;
/// StreamCommodityNearbySettlDayUnit(41267).
pub const STREAM_COMMODITY_NEARBY_SETTL_DAY_UNIT: u32 = 41267;
/// StreamCommoditySettlDateUnadjusted(41268).
pub const STREAM_COMMODITY_SETTL_DATE_UNADJUSTED: u32 = 41268;
/// StreamCommoditySettlDateBusinessDayConvention(41269).
pub const STREAM_COMMODITY_SETTL_DATE_BUSINESS_DAY_CONVENTION: u32 = 41269;
/// StreamCommoditySettlDateAdjusted(41270).
pub const STREAM_COMMODITY_SETTL_DATE_ADJUSTED: u32 = 41270;
/// StreamCommoditySettlMonth(41271).
pub const STREAM_COMMODITY_SETTL_MONTH: u32 = 41271;
/// StreamCommoditySettlDateRollPeriod(41272).
pub const STREAM_COMMODITY_SETTL_DATE_ROLL_PERIOD: u32 = 41272;
/// StreamCommoditySettlDateRollUnit(41273).
pub const STREAM_COMMODITY_SETTL_DATE_ROLL_UNIT: u32 = 41273;
/// StreamCommoditySettlDayType(41274).
pub const STREAM_COMMODITY_SETTL_DAY_TYPE: u32 = 41274;
/// StreamCommodityXID(41275).
pub const STREAM_COMMODITY_X_ID: u32 = 41275;
/// StreamCommodityXIDRef(41276).
pub const STREAM_COMMODITY_X_ID_REF: u32 = 41276;
/// NoStreamCommodityAltIDs(41277).
pub const NO_STREAM_COMMODITY_ALT_IDS: u32 = 41277;
/// StreamCommodityAltID(41278).
pub const STREAM_COMMODITY_ALT_ID: u32 = 41278;
/// StreamCommodityAltIDSource(41279).
pub const STREAM_COMMODITY_ALT_ID_SOURCE: u32 = 41279;
/// NoStreamCommodityDataSources(41280).
pub const NO_STREAM_COMMODITY_DATA_SOURCES: u32 = 41280;
/// StreamCommodityDataSourceID(41281).
pub const STREAM_COMMODITY_DATA_SOURCE_ID: u32 = 41281;
/// StreamCommodityDataSourceIDType(41282).
pub const STREAM_COMMODITY_DATA_SOURCE_ID_TYPE: u32 = 41282;
/// NoStreamCommoditySettlDays(41283).
pub const NO_STREAM_COMMODITY_SETTL_DAYS: u32 = 41283;
/// StreamCommoditySettlDay(41284).
pub const STREAM_COMMODITY_SETTL_DAY: u32 = 41284;
/// StreamCommoditySettlTotalHours(41285).
pub const STREAM_COMMODITY_SETTL_TOTAL_HOURS: u32 = 41285;
/// NoStreamCommoditySettlTimes(41286).
pub const NO_STREAM_COMMODITY_SETTL_TIMES: u32 = 41286;
/// StreamCommoditySettlStart(41287).
pub const STREAM_COMMODITY_SETTL_START: u32 = 41287;
/// StreamCommoditySettlEnd(41288).
pub const STREAM_COMMODITY_SETTL_END: u32 = 41288;
/// NoStreamCommoditySettlPeriods(41289).
pub const NO_STREAM_COMMODITY_SETTL_PERIODS: u32 = 41289;
/// StreamCommoditySettlCountry(41290).
pub const STREAM_COMMODITY_SETTL_COUNTRY: u32 = 41290;
/// StreamCommoditySettlTimeZone(41291).
pub const STREAM_COMMODITY_SETTL_TIME_ZONE: u32 = 41291;
/// StreamCommoditySettlFlowType(41292).
pub const STREAM_COMMODITY_SETTL_FLOW_TYPE: u32 = 41292;
/// StreamCommoditySettlPeriodNotional(41293).
pub const STREAM_COMMODITY_SETTL_PERIOD_NOTIONAL: u32 = 41293;
/// StreamCommoditySettlPeriodNotionalUnitOfMeasure(41294).
pub const STREAM_COMMODITY_SETTL_PERIOD_NOTIONAL_UNIT_OF_MEASURE: u32 = 41294;
/// StreamCommoditySettlPeriodFrequencyPeriod(41295).
pub const STREAM_COMMODITY_SETTL_PERIOD_FREQUENCY_PERIOD: u32 = 41295;
/// StreamCommoditySettlPeriodFrequencyUnit(41296).
pub const STREAM_COMMODITY_SETTL_PERIOD_FREQUENCY_UNIT: u32 = 41296;
/// StreamCommoditySettlPeriodPrice(41297).
pub const STREAM_COMMODITY_SETTL_PERIOD_PRICE: u32 = 41297;
/// StreamCommoditySettlPeriodPriceUnitOfMeasure(41298).
pub const STREAM_COMMODITY_SETTL_PERIOD_PRICE_UNIT_OF_MEASURE: u32 = 41298;
/// StreamCommoditySettlPeriodPriceCurrency(41299).
pub const STREAM_COMMODITY_SETTL_PERIOD_PRICE_CURRENCY: u32 = 41299;
/// StreamCommoditySettlHolidaysProcessingInstruction(41300).
pub const STREAM_COMMODITY_SETTL_HOLIDAYS_PROCESSING_INSTRUCTION: u32 = 41300;
/// StreamCommoditySettlPeriodXID(41301).
pub const STREAM_COMMODITY_SETTL_PERIOD_X_ID: u32 = 41301;
/// StreamCommoditySettlPeriodXIDRef(41302).
pub const STREAM_COMMODITY_SETTL_PERIOD_X_ID_REF: u32 = 41302;
/// StreamXID(41303).
pub const STREAM_X_ID: u32 = 41303;
/// PaymentLegRefID(41304).
pub const PAYMENT_LEG_REF_ID: u32 = 41304;
/// StreamNotionalXIDRef(41305).
pub const STREAM_NOTIONAL_X_ID_REF: u32 = 41305;
/// StreamNotionalFrequencyPeriod(41306).
pub const STREAM_NOTIONAL_FREQUENCY_PERIOD: u32 = 41306;
/// StreamNotionalFrequencyUnit(41307).
pub const STREAM_NOTIONAL_FREQUENCY_UNIT: u32 = 41307;
/// StreamNotionalCommodityFrequency(41308).
pub const STREAM_NOTIONAL_COMMODITY_FREQUENCY: u32 = 41308;
/// StreamNotionalUnitOfMeasure(41309).
pub const STREAM_NOTIONAL_UNIT_OF_MEASURE: u32 = 41309;
/// StreamTotalNotional(41310).
pub const STREAM_TOTAL_NOTIONAL: u32 = 41310;
/// StreamTotalNotionalUnitOfMeasure(41311).
pub const STREAM_TOTAL_NOTIONAL_UNIT_OF_MEASURE: u32 = 41311;
/// NoMandatoryClearingJurisdictions(41312).
pub const NO_MANDATORY_CLEARING_JURISDICTIONS: u32 = 41312;
/// MandatoryClearingJurisdiction(41313).
pub const MANDATORY_CLEARING_JURISDICTION: u32 = 41313;
/// UnderlyingProtectionTermXIDRef(41314).
pub const UNDERLYING_PROTECTION_TERM_X_ID_REF: u32 = 41314;
/// UnderlyingSettlTermXIDRef(41315).
pub const UNDERLYING_SETTL_TERM_X_ID_REF: u32 = 41315;
/// NoLegAdditionalTermBondRefs(41316).
pub const NO_LEG_ADDITIONAL_TERM_BOND_REFS: u32 = 41316;
/// LegAdditionalTermBondSecurityID(41317).
pub const LEG_ADDITIONAL_TERM_BOND_SECURITY_ID: u32 = 41317;
/// LegAdditionalTermBondSecurityIDSource(41318).
pub const LEG_ADDITIONAL_TERM_BOND_SECURITY_ID_SOURCE: u32 = 41318;
/// LegAdditionalTermBondDesc(41319).
pub const LEG_ADDITIONAL_TERM_BOND_DESC: u32 = 41319;
/// EncodedLegAdditionalTermBondDescLen(41320).
pub const ENCODED_LEG_ADDITIONAL_TERM_BOND_DESC_LEN: u32 = 41320;
/// EncodedLegAdditionalTermBondDesc(41321).
pub const ENCODED_LEG_ADDITIONAL_TERM_BOND_DESC: u32 = 41321;
/// LegAdditionalTermBondCurrency(41322).
pub const LEG_ADDITIONAL_TERM_BOND_CURRENCY: u32 = 41322;
/// LegAdditionalTermBondIssuer(41323).
pub const LEG_ADDITIONAL_TERM_BOND_ISSUER: u32 = 41323;
/// EncodedLegAdditionalTermBondIssuerLen(41324).
pub const ENCODED_LEG_ADDITIONAL_TERM_BOND_ISSUER_LEN: u32 = 41324;
/// EncodedLegAdditionalTermBondIssuer(41325).
pub const ENCODED_LEG_ADDITIONAL_TERM_BOND_ISSUER: u32 = 41325;
/// LegAdditionalTermBondSeniority(41326).
pub const LEG_ADDITIONAL_TERM_BOND_SENIORITY: u32 = 41326;
/// LegAdditionalTermBondCouponType(41327).
pub const LEG_ADDITIONAL_TERM_BOND_COUPON_TYPE: u32 = 41327;
/// LegAdditionalTermBondCouponRate(41328).
pub const LEG_ADDITIONAL_TERM_BOND_COUPON_RATE: u32 = 41328;
/// LegAdditionalTermBondMaturityDate(41329).
pub const LEG_ADDITIONAL_TERM_BOND_MATURITY_DATE: u32 = 41329;
/// LegAdditionalTermBondParValue(41330).
pub const LEG_ADDITIONAL_TERM_BOND_PAR_VALUE: u32 = 41330;
/// LegAdditionalTermBondCurrentTotalIssuedAmount(41331).
pub const LEG_ADDITIONAL_TERM_BOND_CURRENT_TOTAL_ISSUED_AMOUNT: u32 = 41331;
/// LegAdditionalTermBondCouponFrequencyPeriod(41332).
pub const LEG_ADDITIONAL_TERM_BOND_COUPON_FREQUENCY_PERIOD: u32 = 41332;
/// LegAdditionalTermBondCouponFrequencyUnit(41333).
pub const LEG_ADDITIONAL_TERM_BOND_COUPON_FREQUENCY_UNIT: u32 = 41333;
/// LegAdditionalTermBondDayCount(41334).
pub const LEG_ADDITIONAL_TERM_BOND_DAY_COUNT: u32 = 41334;
/// NoLegAdditionalTerms(41335).
pub const NO_LEG_ADDITIONAL_TERMS: u32 = 41335;
/// LegAdditionalTermConditionPrecedentBondIndicator(41336).
pub const LEG_ADDITIONAL_TERM_CONDITION_PRECEDENT_BOND_INDICATOR: u32 = 41336;
/// LegAdditionalTermDiscrepancyClauseIndicator(41337).
pub const LEG_ADDITIONAL_TERM_DISCREPANCY_CLAUSE_INDICATOR: u32 = 41337;
/// UnderlyingMarketDisruptionValue(41338).
pub const UNDERLYING_MARKET_DISRUPTION_VALUE: u32 = 41338;
/// UnderlyingMarketDisruptionFallbackValue(41339).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_VALUE: u32 = 41339;
/// NoUnderlyingAdditionalTermBondRefs(41340).
pub const NO_UNDERLYING_ADDITIONAL_TERM_BOND_REFS: u32 = 41340;
/// UnderlyingAdditionalTermBondSecurityID(41341).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_SECURITY_ID: u32 = 41341;
/// NoLegCashSettlDealers(41342).
pub const NO_LEG_CASH_SETTL_DEALERS: u32 = 41342;
/// LegCashSettlDealer(41343).
pub const LEG_CASH_SETTL_DEALER: u32 = 41343;
/// NoLegCashSettlTerms(41344).
pub const NO_LEG_CASH_SETTL_TERMS: u32 = 41344;
/// LegCashSettlCurrency(41345).
pub const LEG_CASH_SETTL_CURRENCY: u32 = 41345;
/// LegCasSettlValuationFirstBusinessDayOffset(41346).
pub const LEG_CAS_SETTL_VALUATION_FIRST_BUSINESS_DAY_OFFSET: u32 = 41346;
/// LegCashSettlValuationSubsequentBusinessDaysOffset(41347).
pub const LEG_CASH_SETTL_VALUATION_SUBSEQUENT_BUSINESS_DAYS_OFFSET: u32 = 41347;
/// LegCashSettlNumOfValuationDates(41348).
pub const LEG_CASH_SETTL_NUM_OF_VALUATION_DATES: u32 = 41348;
/// LegCashSettlValuationTime(41349).
pub const LEG_CASH_SETTL_VALUATION_TIME: u32 = 41349;
/// LegCashSettlBusinessCenter(41350).
pub const LEG_CASH_SETTL_BUSINESS_CENTER: u32 = 41350;
/// LegCashSettlQuoteMethod(41351).
pub const LEG_CASH_SETTL_QUOTE_METHOD: u32 = 41351;
/// LegCashSettlQuoteAmount(41352).
pub const LEG_CASH_SETTL_QUOTE_AMOUNT: u32 = 41352;
/// LegCashSettlQuoteCurrency(41353).
pub const LEG_CASH_SETTL_QUOTE_CURRENCY: u32 = 41353;
/// LegCashSettlMinimumQuoteAmount(41354).
pub const LEG_CASH_SETTL_MINIMUM_QUOTE_AMOUNT: u32 = 41354;
/// LegCashSettlMinimumQuoteCurrency(41355).
pub const LEG_CASH_SETTL_MINIMUM_QUOTE_CURRENCY: u32 = 41355;
/// LegCashSettlBusinessDays(41356).
pub const LEG_CASH_SETTL_BUSINESS_DAYS: u32 = 41356;
/// LegCashSettlAmount(41357).
pub const LEG_CASH_SETTL_AMOUNT: u32 = 41357;
/// LegCashSettlRecoveryFactor(41358).
pub const LEG_CASH_SETTL_RECOVERY_FACTOR: u32 = 41358;
/// LegCashSettlFixedTermIndicator(41359).
pub const LEG_CASH_SETTL_FIXED_TERM_INDICATOR: u32 = 41359;
/// LegCashSettlAccruedInterestIndicator(41360).
pub const LEG_CASH_SETTL_ACCRUED_INTEREST_INDICATOR: u32 = 41360;
/// LegCashSettlValuationMethod(41361).
pub const LEG_CASH_SETTL_VALUATION_METHOD: u32 = 41361;
/// LegCashSettlTermXID(41362).
pub const LEG_CASH_SETTL_TERM_X_ID: u32 = 41362;
/// NoLegComplexEventAveragingObservations(41363).
pub const NO_LEG_COMPLEX_EVENT_AVERAGING_OBSERVATIONS: u32 = 41363;
/// LegComplexEventAveragingObservationNumber(41364).
pub const LEG_COMPLEX_EVENT_AVERAGING_OBSERVATION_NUMBER: u32 = 41364;
/// LegComplexEventAveragingWeight(41365).
pub const LEG_COMPLEX_EVENT_AVERAGING_WEIGHT: u32 = 41365;
/// NoLegComplexEventCreditEvents(41366).
pub const NO_LEG_COMPLEX_EVENT_CREDIT_EVENTS: u32 = 41366;
/// LegComplexEventCreditEventType(41367).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_TYPE: u32 = 41367;
/// LegComplexEventCreditEventValue(41368).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_VALUE: u32 = 41368;
/// LegComplexEventCreditEventCurrency(41369).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_CURRENCY: u32 = 41369;
/// LegComplexEventCreditEventPeriod(41370).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_PERIOD: u32 = 41370;
/// LegComplexEventCreditEventUnit(41371).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_UNIT: u32 = 41371;
/// LegComplexEventCreditEventDayType(41372).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_DAY_TYPE: u32 = 41372;
/// LegComplexEventCreditEventRateSource(41373).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_RATE_SOURCE: u32 = 41373;
/// NoLegComplexEventCreditEventQualifiers(41374).
pub const NO_LEG_COMPLEX_EVENT_CREDIT_EVENT_QUALIFIERS: u32 = 41374;
/// LegComplexEventCreditEventQualifier(41375).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_QUALIFIER: u32 = 41375;
/// NoLegComplexEventPeriodDateTimes(41376).
pub const NO_LEG_COMPLEX_EVENT_PERIOD_DATE_TIMES: u32 = 41376;
/// LegComplexEventPeriodDate(41377).
pub const LEG_COMPLEX_EVENT_PERIOD_DATE: u32 = 41377;
/// LegComplexEventPeriodTime(41378).
pub const LEG_COMPLEX_EVENT_PERIOD_TIME: u32 = 41378;
/// NoLegComplexEventPeriods(41379).
pub const NO_LEG_COMPLEX_EVENT_PERIODS: u32 = 41379;
/// LegComplexEventPeriodType(41380).
pub const LEG_COMPLEX_EVENT_PERIOD_TYPE: u32 = 41380;
/// LegComplexEventBusinessCenter(41381).
pub const LEG_COMPLEX_EVENT_BUSINESS_CENTER: u32 = 41381;
/// NoLegComplexEventRateSources(41382).
pub const NO_LEG_COMPLEX_EVENT_RATE_SOURCES: u32 = 41382;
/// LegComplexEventRateSource(41383).
pub const LEG_COMPLEX_EVENT_RATE_SOURCE: u32 = 41383;
/// LegComplexEventRateSourceType(41384).
pub const LEG_COMPLEX_EVENT_RATE_SOURCE_TYPE: u32 = 41384;
/// LegComplexEventReferencePage(41385).
pub const LEG_COMPLEX_EVENT_REFERENCE_PAGE: u32 = 41385;
/// LegComplexEvenReferencePageHeading(41386).
pub const LEG_COMPLEX_EVEN_REFERENCE_PAGE_HEADING: u32 = 41386;
/// NoLegComplexEventDateBusinessCenters(41387).
pub const NO_LEG_COMPLEX_EVENT_DATE_BUSINESS_CENTERS: u32 = 41387;
/// LegComplexEventDateBusinessCenter(41388).
pub const LEG_COMPLEX_EVENT_DATE_BUSINESS_CENTER: u32 = 41388;
/// LegComplexEventDateUnadjusted(41389).
pub const LEG_COMPLEX_EVENT_DATE_UNADJUSTED: u32 = 41389;
/// LegComplexEventDateRelativeTo(41390).
pub const LEG_COMPLEX_EVENT_DATE_RELATIVE_TO: u32 = 41390;
/// LegComplexEventDateOffsetPeriod(41391).
pub const LEG_COMPLEX_EVENT_DATE_OFFSET_PERIOD: u32 = 41391;
/// LegComplexEventDateOffsetUnit(41392).
pub const LEG_COMPLEX_EVENT_DATE_OFFSET_UNIT: u32 = 41392;
/// LegComplexEventDateOffsetDayType(41393).
pub const LEG_COMPLEX_EVENT_DATE_OFFSET_DAY_TYPE: u32 = 41393;
/// LegComplexEventDateBusinessDayConvention(41394).
pub const LEG_COMPLEX_EVENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 41394;
/// LegComplexEventDateAdjusted(41395).
pub const LEG_COMPLEX_EVENT_DATE_ADJUSTED: u32 = 41395;
/// LegComplexEventFixingTime(41396).
pub const LEG_COMPLEX_EVENT_FIXING_TIME: u32 = 41396;
/// LegComplexEventFixingTimeBusinessCenter(41397).
pub const LEG_COMPLEX_EVENT_FIXING_TIME_BUSINESS_CENTER: u32 = 41397;
/// NoLegComplexEventCreditEventSources(41398).
pub const NO_LEG_COMPLEX_EVENT_CREDIT_EVENT_SOURCES: u32 = 41398;
/// LegComplexEventCreditEventSource(41399).
pub const LEG_COMPLEX_EVENT_CREDIT_EVENT_SOURCE: u32 = 41399;
/// NoLegComplexEventSchedules(41400).
pub const NO_LEG_COMPLEX_EVENT_SCHEDULES: u32 = 41400;
/// LegComplexEventScheduleStartDate(41401).
pub const LEG_COMPLEX_EVENT_SCHEDULE_START_DATE: u32 = 41401;
/// LegComplexEventScheduleEndDate(41402).
pub const LEG_COMPLEX_EVENT_SCHEDULE_END_DATE: u32 = 41402;
/// LegComplexEventScheduleFrequencyPeriod(41403).
pub const LEG_COMPLEX_EVENT_SCHEDULE_FREQUENCY_PERIOD: u32 = 41403;
/// LegComplexEventScheduleFrequencyUnit(41404).
pub const LEG_COMPLEX_EVENT_SCHEDULE_FREQUENCY_UNIT: u32 = 41404;
/// LegComplexEventScheduleRollConvention(41405).
pub const LEG_COMPLEX_EVENT_SCHEDULE_ROLL_CONVENTION: u32 = 41405;
/// ProvisionCashSettlQuoteReferencePage(41406).
pub const PROVISION_CASH_SETTL_QUOTE_REFERENCE_PAGE: u32 = 41406;
/// LegProvisionCashSettlQuoteReferencePage(41407).
pub const LEG_PROVISION_CASH_SETTL_QUOTE_REFERENCE_PAGE: u32 = 41407;
/// NoLegDeliverySchedules(41408).
pub const NO_LEG_DELIVERY_SCHEDULES: u32 = 41408;
/// LegDeliveryScheduleType(41409).
pub const LEG_DELIVERY_SCHEDULE_TYPE: u32 = 41409;
/// LegDeliveryScheduleXID(41410).
pub const LEG_DELIVERY_SCHEDULE_X_ID: u32 = 41410;
/// LegDeliveryScheduleNotional(41411).
pub const LEG_DELIVERY_SCHEDULE_NOTIONAL: u32 = 41411;
/// LegDeliveryScheduleNotionalUnitOfMeasure(41412).
pub const LEG_DELIVERY_SCHEDULE_NOTIONAL_UNIT_OF_MEASURE: u32 = 41412;
/// LegDeliveryScheduleNotionalCommodityFrequency(41413).
pub const LEG_DELIVERY_SCHEDULE_NOTIONAL_COMMODITY_FREQUENCY: u32 = 41413;
/// LegDeliveryScheduleNegativeTolerance(41414).
pub const LEG_DELIVERY_SCHEDULE_NEGATIVE_TOLERANCE: u32 = 41414;
/// LegDeliverySchedulePositiveTolerance(41415).
pub const LEG_DELIVERY_SCHEDULE_POSITIVE_TOLERANCE: u32 = 41415;
/// LegDeliveryScheduleToleranceUnitOfMeasure(41416).
pub const LEG_DELIVERY_SCHEDULE_TOLERANCE_UNIT_OF_MEASURE: u32 = 41416;
/// LegDeliveryScheduleToleranceType(41417).
pub const LEG_DELIVERY_SCHEDULE_TOLERANCE_TYPE: u32 = 41417;
/// LegDeliveryScheduleSettlCountry(41418).
pub const LEG_DELIVERY_SCHEDULE_SETTL_COUNTRY: u32 = 41418;
/// LegDeliveryScheduleSettlTimeZone(41419).
pub const LEG_DELIVERY_SCHEDULE_SETTL_TIME_ZONE: u32 = 41419;
/// LegDeliveryScheduleSettlFlowType(41420).
pub const LEG_DELIVERY_SCHEDULE_SETTL_FLOW_TYPE: u32 = 41420;
/// LegDeliveryScheduleSettlHolidaysProcessingInstruction(41421).
pub const LEG_DELIVERY_SCHEDULE_SETTL_HOLIDAYS_PROCESSING_INSTRUCTION: u32 = 41421;
/// NoLegDeliveryScheduleSettlDays(41422).
pub const NO_LEG_DELIVERY_SCHEDULE_SETTL_DAYS: u32 = 41422;
/// LegDeliveryScheduleSettlDay(41423).
pub const LEG_DELIVERY_SCHEDULE_SETTL_DAY: u32 = 41423;
/// LegDeliveryScheduleSettlTotalHours(41424).
pub const LEG_DELIVERY_SCHEDULE_SETTL_TOTAL_HOURS: u32 = 41424;
/// NoLegDeliveryScheduleSettlTimes(41425).
pub const NO_LEG_DELIVERY_SCHEDULE_SETTL_TIMES: u32 = 41425;
/// LegDeliveryScheduleSettlStart(41426).
pub const LEG_DELIVERY_SCHEDULE_SETTL_START: u32 = 41426;
/// LegDeliveryScheduleSettlEnd(41427).
pub const LEG_DELIVERY_SCHEDULE_SETTL_END: u32 = 41427;
/// LegDeliveryScheduleSettlTimeType(41428).
pub const LEG_DELIVERY_SCHEDULE_SETTL_TIME_TYPE: u32 = 41428;
/// LegDeliveryStreamType(41429).
pub const LEG_DELIVERY_STREAM_TYPE: u32 = 41429;
/// LegDeliveryStreamPipeline(41430).
pub const LEG_DELIVERY_STREAM_PIPELINE: u32 = 41430;
/// LegDeliveryStreamEntryPoint(41431).
pub const LEG_DELIVERY_STREAM_ENTRY_POINT: u32 = 41431;
/// LegDeliveryStreamWithdrawalPoint(41432).
pub const LEG_DELIVERY_STREAM_WITHDRAWAL_POINT: u32 = 41432;
/// LegDeliveryStreamDeliveryPoint(41433).
pub const LEG_DELIVERY_STREAM_DELIVERY_POINT: u32 = 41433;
/// LegDeliveryStreamDeliveryRestriction(41434).
pub const LEG_DELIVERY_STREAM_DELIVERY_RESTRICTION: u32 = 41434;
/// LegDeliveryStreamDeliveryContingency(41435).
pub const LEG_DELIVERY_STREAM_DELIVERY_CONTINGENCY: u32 = 41435;
/// LegDeliveryStreamDeliveryContingentPartySide(41436).
pub const LEG_DELIVERY_STREAM_DELIVERY_CONTINGENT_PARTY_SIDE: u32 = 41436;
/// LegDeliveryStreamDeliverAtSourceIndicator(41437).
pub const LEG_DELIVERY_STREAM_DELIVER_AT_SOURCE_INDICATOR: u32 = 41437;
/// LegDeliveryStreamRiskApportionment(41438).
pub const LEG_DELIVERY_STREAM_RISK_APPORTIONMENT: u32 = 41438;
/// LegDeliveryStreamTitleTransferLocation(41439).
pub const LEG_DELIVERY_STREAM_TITLE_TRANSFER_LOCATION: u32 = 41439;
/// LegDeliveryStreamTitleTransferCondition(41440).
pub const LEG_DELIVERY_STREAM_TITLE_TRANSFER_CONDITION: u32 = 41440;
/// LegDeliveryStreamImporterOfRecord(41441).
pub const LEG_DELIVERY_STREAM_IMPORTER_OF_RECORD: u32 = 41441;
/// LegDeliveryStreamNegativeTolerance(41442).
pub const LEG_DELIVERY_STREAM_NEGATIVE_TOLERANCE: u32 = 41442;
/// LegDeliveryStreamPositiveTolerance(41443).
pub const LEG_DELIVERY_STREAM_POSITIVE_TOLERANCE: u32 = 41443;
/// LegDeliveryStreamToleranceUnitOfMeasure(41444).
pub const LEG_DELIVERY_STREAM_TOLERANCE_UNIT_OF_MEASURE: u32 = 41444;
/// LegDeliveryStreamToleranceType(41445).
pub const LEG_DELIVERY_STREAM_TOLERANCE_TYPE: u32 = 41445;
/// LegDeliveryStreamToleranceOptionSide(41446).
pub const LEG_DELIVERY_STREAM_TOLERANCE_OPTION_SIDE: u32 = 41446;
/// LegDeliveryStreamTotalPositiveTolerance(41447).
pub const LEG_DELIVERY_STREAM_TOTAL_POSITIVE_TOLERANCE: u32 = 41447;
/// LegDeliveryStreamTotalNegativeTolerance(41448).
pub const LEG_DELIVERY_STREAM_TOTAL_NEGATIVE_TOLERANCE: u32 = 41448;
/// LegDeliveryStreamNotionalConversionFactor(41449).
pub const LEG_DELIVERY_STREAM_NOTIONAL_CONVERSION_FACTOR: u32 = 41449;
/// LegDeliveryStreamTransportEquipment(41450).
pub const LEG_DELIVERY_STREAM_TRANSPORT_EQUIPMENT: u32 = 41450;
/// LegDeliveryStreamElectingPartySide(41451).
pub const LEG_DELIVERY_STREAM_ELECTING_PARTY_SIDE: u32 = 41451;
/// NoLegStreamAssetAttributes(41452).
pub const NO_LEG_STREAM_ASSET_ATTRIBUTES: u32 = 41452;
/// LegStreamAssetAttributeType(41453).
pub const LEG_STREAM_ASSET_ATTRIBUTE_TYPE: u32 = 41453;
/// LegStreamAssetAttributeValue(41454).
pub const LEG_STREAM_ASSET_ATTRIBUTE_VALUE: u32 = 41454;
/// LegStreamAssetAttributeLimit(41455).
pub const LEG_STREAM_ASSET_ATTRIBUTE_LIMIT: u32 = 41455;
/// NoLegDeliveryStreamCycles(41456).
pub const NO_LEG_DELIVERY_STREAM_CYCLES: u32 = 41456;
/// LegDeliveryStreamCycleDesc(41457).
pub const LEG_DELIVERY_STREAM_CYCLE_DESC: u32 = 41457;
/// EncodedLegDeliveryStreamCycleDescLen(41458).
pub const ENCODED_LEG_DELIVERY_STREAM_CYCLE_DESC_LEN: u32 = 41458;
/// EncodedLegDeliveryStreamCycleDesc(41459).
pub const ENCODED_LEG_DELIVERY_STREAM_CYCLE_DESC: u32 = 41459;
/// NoLegDeliveryStreamCommoditySources(41460).
pub const NO_LEG_DELIVERY_STREAM_COMMODITY_SOURCES: u32 = 41460;
/// LegDeliveryStreamCommoditySource(41461).
pub const LEG_DELIVERY_STREAM_COMMODITY_SOURCE: u32 = 41461;
/// LegMarketDisruptionProvision(41462).
pub const LEG_MARKET_DISRUPTION_PROVISION: u32 = 41462;
/// LegMarketDisruptionFallbackProvision(41463).
pub const LEG_MARKET_DISRUPTION_FALLBACK_PROVISION: u32 = 41463;
/// LegMarketDisruptionMaximumDays(41464).
pub const LEG_MARKET_DISRUPTION_MAXIMUM_DAYS: u32 = 41464;
/// LegMarketDisruptionMaterialityPercentage(41465).
pub const LEG_MARKET_DISRUPTION_MATERIALITY_PERCENTAGE: u32 = 41465;
/// LegMarketDisruptionMinimumFuturesContracts(41466).
pub const LEG_MARKET_DISRUPTION_MINIMUM_FUTURES_CONTRACTS: u32 = 41466;
/// NoLegMarketDisruptionEvents(41467).
pub const NO_LEG_MARKET_DISRUPTION_EVENTS: u32 = 41467;
/// LegMarketDisruptionEvent(41468).
pub const LEG_MARKET_DISRUPTION_EVENT: u32 = 41468;
/// NoLegMarketDisruptionFallbacks(41469).
pub const NO_LEG_MARKET_DISRUPTION_FALLBACKS: u32 = 41469;
/// LegMarketDisruptionFallbackType(41470).
pub const LEG_MARKET_DISRUPTION_FALLBACK_TYPE: u32 = 41470;
/// NoLegMarketDisruptionFallbackReferencePrices(41471).
pub const NO_LEG_MARKET_DISRUPTION_FALLBACK_REFERENCE_PRICES: u32 = 41471;
/// LegMarketDisruptionFallbackUnderlierType(41472).
pub const LEG_MARKET_DISRUPTION_FALLBACK_UNDERLIER_TYPE: u32 = 41472;
/// LegMarketDisruptionFallbackUnderlierSecurityID(41473).
pub const LEG_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_ID: u32 = 41473;
/// LegMarketDisruptionFallbackUnderlierSecurityIDSource(41474).
pub const LEG_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_ID_SOURCE: u32 = 41474;
/// LegMarketDisruptionFallbackUnderlierSecurityDesc(41475).
pub const LEG_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_DESC: u32 = 41475;
/// EncodedLegMarketDisruptionFallbackUnderlierSecurityDescLen(41476).
pub const ENCODED_LEG_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_DESC_LEN: u32 = 41476;
/// EncodedLegMarketDisruptionFallbackUnderlierSecurityDesc(41477).
pub const ENCODED_LEG_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_DESC: u32 = 41477;
/// LegMarketDisruptionFallbackOpenUnits(41478).
pub const LEG_MARKET_DISRUPTION_FALLBACK_OPEN_UNITS: u32 = 41478;
/// LegMarketDisruptionFallbackBasketCurrency(41479).
pub const LEG_MARKET_DISRUPTION_FALLBACK_BASKET_CURRENCY: u32 = 41479;
/// LegMarketDisruptionFallbackBasketDivisor(41480).
pub const LEG_MARKET_DISRUPTION_FALLBACK_BASKET_DIVISOR: u32 = 41480;
/// LegExerciseDesc(41481).
pub const LEG_EXERCISE_DESC: u32 = 41481;
/// EncodedLegExerciseDescLen(41482).
pub const ENCODED_LEG_EXERCISE_DESC_LEN: u32 = 41482;
/// EncodedLegExerciseDesc(41483).
pub const ENCODED_LEG_EXERCISE_DESC: u32 = 41483;
/// LegAutomaticExerciseIndicator(41484).
pub const LEG_AUTOMATIC_EXERCISE_INDICATOR: u32 = 41484;
/// LegAutomaticExerciseThresholdRate(41485).
pub const LEG_AUTOMATIC_EXERCISE_THRESHOLD_RATE: u32 = 41485;
/// LegExerciseConfirmationMethod(41486).
pub const LEG_EXERCISE_CONFIRMATION_METHOD: u32 = 41486;
/// LegManualNoticeBusinessCenter(41487).
pub const LEG_MANUAL_NOTICE_BUSINESS_CENTER: u32 = 41487;
/// LegFallbackExerciseIndicator(41488).
pub const LEG_FALLBACK_EXERCISE_INDICATOR: u32 = 41488;
/// LegLimitRightToConfirmIndicator(41489).
pub const LEG_LIMIT_RIGHT_TO_CONFIRM_INDICATOR: u32 = 41489;
/// LegExerciseSplitTicketIndicator(41490).
pub const LEG_EXERCISE_SPLIT_TICKET_INDICATOR: u32 = 41490;
/// NoLegOptionExerciseBusinessCenters(41491).
pub const NO_LEG_OPTION_EXERCISE_BUSINESS_CENTERS: u32 = 41491;
/// LegOptionExerciseBusinessCenter(41492).
pub const LEG_OPTION_EXERCISE_BUSINESS_CENTER: u32 = 41492;
/// LegOptionExerciseBusinessDayConvention(41493).
pub const LEG_OPTION_EXERCISE_BUSINESS_DAY_CONVENTION: u32 = 41493;
/// LegOptionExerciseEarliestDateOffsetDayType(41494).
pub const LEG_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_DAY_TYPE: u32 = 41494;
/// LegOptionExerciseEarliestDateOffsetPeriod(41495).
pub const LEG_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_PERIOD: u32 = 41495;
/// LegOptionExerciseEarliestDateOffsetUnit(41496).
pub const LEG_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_UNIT: u32 = 41496;
/// LegOptionExerciseFrequencyPeriod(41497).
pub const LEG_OPTION_EXERCISE_FREQUENCY_PERIOD: u32 = 41497;
/// LegOptionExerciseFrequencyUnit(41498).
pub const LEG_OPTION_EXERCISE_FREQUENCY_UNIT: u32 = 41498;
/// LegOptionExerciseStartDateUnadjusted(41499).
pub const LEG_OPTION_EXERCISE_START_DATE_UNADJUSTED: u32 = 41499;
/// LegOptionExerciseStartDateRelativeTo(41500).
pub const LEG_OPTION_EXERCISE_START_DATE_RELATIVE_TO: u32 = 41500;
/// LegOptionExerciseStartDateOffsetPeriod(41501).
pub const LEG_OPTION_EXERCISE_START_DATE_OFFSET_PERIOD: u32 = 41501;
/// LegOptionExerciseStartDateOffsetUnit(41502).
pub const LEG_OPTION_EXERCISE_START_DATE_OFFSET_UNIT: u32 = 41502;
/// LegOptionExerciseStartDateOffsetDayType(41503).
pub const LEG_OPTION_EXERCISE_START_DATE_OFFSET_DAY_TYPE: u32 = 41503;
/// LegOptionExerciseStartDateAdjusted(41504).
pub const LEG_OPTION_EXERCISE_START_DATE_ADJUSTED: u32 = 41504;
/// LegOptionExerciseSkip(41505).
pub const LEG_OPTION_EXERCISE_SKIP: u32 = 41505;
/// LegOptionExerciseNominationDeadline(41506).
pub const LEG_OPTION_EXERCISE_NOMINATION_DEADLINE: u32 = 41506;
/// LegOptionExerciseFirstDateUnadjusted(41507).
pub const LEG_OPTION_EXERCISE_FIRST_DATE_UNADJUSTED: u32 = 41507;
/// LegOptionExerciseLastDateUnadjusted(41508).
pub const LEG_OPTION_EXERCISE_LAST_DATE_UNADJUSTED: u32 = 41508;
/// LegOptionExerciseEarliestTime(41509).
pub const LEG_OPTION_EXERCISE_EARLIEST_TIME: u32 = 41509;
/// LegOptionExerciseLatestTime(41510).
pub const LEG_OPTION_EXERCISE_LATEST_TIME: u32 = 41510;
/// LegOptionExerciseTimeBusinessCenter(41511).
pub const LEG_OPTION_EXERCISE_TIME_BUSINESS_CENTER: u32 = 41511;
/// NoLegOptionExerciseDates(41512).
pub const NO_LEG_OPTION_EXERCISE_DATES: u32 = 41512;
/// LegOptionExerciseDate(41513).
pub const LEG_OPTION_EXERCISE_DATE: u32 = 41513;
/// LegOptionExerciseDateType(41514).
pub const LEG_OPTION_EXERCISE_DATE_TYPE: u32 = 41514;
/// NoLegOptionExerciseExpirationDateBusinessCenters(41515).
pub const NO_LEG_OPTION_EXERCISE_EXPIRATION_DATE_BUSINESS_CENTERS: u32 = 41515;
/// LegOptionExerciseExpirationDateBusinessCenter(41516).
pub const LEG_OPTION_EXERCISE_EXPIRATION_DATE_BUSINESS_CENTER: u32 = 41516;
/// LegOptionExerciseExpirationDateBusinessDayConvention(41517).
pub const LEG_OPTION_EXERCISE_EXPIRATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 41517;
/// LegOptionExerciseExpirationDateRelativeTo(41518).
pub const LEG_OPTION_EXERCISE_EXPIRATION_DATE_RELATIVE_TO: u32 = 41518;
/// LegOptionExerciseExpirationDateOffsetPeriod(41519).
pub const LEG_OPTION_EXERCISE_EXPIRATION_DATE_OFFSET_PERIOD: u32 = 41519;
/// LegOptionExerciseExpirationDateOffsetUnit(41520).
pub const LEG_OPTION_EXERCISE_EXPIRATION_DATE_OFFSET_UNIT: u32 = 41520;
/// LegOptionExerciseExpirationFrequencyPeriod(41521).
pub const LEG_OPTION_EXERCISE_EXPIRATION_FREQUENCY_PERIOD: u32 = 41521;
/// LegOptionExerciseExpirationFrequencyUnit(41522).
pub const LEG_OPTION_EXERCISE_EXPIRATION_FREQUENCY_UNIT: u32 = 41522;
/// LegOptionExerciseExpirationRollConvention(41523).
pub const LEG_OPTION_EXERCISE_EXPIRATION_ROLL_CONVENTION: u32 = 41523;
/// LegOptionExerciseExpirationDateOffsetDayType(41524).
pub const LEG_OPTION_EXERCISE_EXPIRATION_DATE_OFFSET_DAY_TYPE: u32 = 41524;
/// LegOptionExerciseExpirationTime(41525).
pub const LEG_OPTION_EXERCISE_EXPIRATION_TIME: u32 = 41525;
/// LegOptionExerciseExpirationTimeBusinessCenter(41526).
pub const LEG_OPTION_EXERCISE_EXPIRATION_TIME_BUSINESS_CENTER: u32 = 41526;
/// NoLegOptionExerciseExpirationDates(41527).
pub const NO_LEG_OPTION_EXERCISE_EXPIRATION_DATES: u32 = 41527;
/// LegOptionExerciseExpirationDate(41528).
pub const LEG_OPTION_EXERCISE_EXPIRATION_DATE: u32 = 41528;
/// LegOptionExerciseExpirationDateType(41529).
pub const LEG_OPTION_EXERCISE_EXPIRATION_DATE_TYPE: u32 = 41529;
/// NoLegPaymentScheduleFixingDays(41530).
pub const NO_LEG_PAYMENT_SCHEDULE_FIXING_DAYS: u32 = 41530;
/// LegPaymentScheduleFixingDayOfWeek(41531).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DAY_OF_WEEK: u32 = 41531;
/// LegPaymentScheduleFixingDayNumber(41532).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DAY_NUMBER: u32 = 41532;
/// LegPaymentScheduleXID(41533).
pub const LEG_PAYMENT_SCHEDULE_X_ID: u32 = 41533;
/// LegPaymentScheduleXIDRef(41534).
pub const LEG_PAYMENT_SCHEDULE_X_ID_REF: u32 = 41534;
/// LegPaymentScheduleRateCurrency(41535).
pub const LEG_PAYMENT_SCHEDULE_RATE_CURRENCY: u32 = 41535;
/// LegPaymentScheduleRateUnitOfMeasure(41536).
pub const LEG_PAYMENT_SCHEDULE_RATE_UNIT_OF_MEASURE: u32 = 41536;
/// LegPaymentScheduleRateConversionFactor(41537).
pub const LEG_PAYMENT_SCHEDULE_RATE_CONVERSION_FACTOR: u32 = 41537;
/// LegPaymentScheduleRateSpreadType(41538).
pub const LEG_PAYMENT_SCHEDULE_RATE_SPREAD_TYPE: u32 = 41538;
/// LegPaymentScheduleSettlPeriodPrice(41539).
pub const LEG_PAYMENT_SCHEDULE_SETTL_PERIOD_PRICE: u32 = 41539;
/// LegPaymentScheduleSettlPeriodPriceCurrency(41540).
pub const LEG_PAYMENT_SCHEDULE_SETTL_PERIOD_PRICE_CURRENCY: u32 = 41540;
/// LegPaymentScheduleSettlPeriodPriceUnitOfMeasure(41541).
pub const LEG_PAYMENT_SCHEDULE_SETTL_PERIOD_PRICE_UNIT_OF_MEASURE: u32 = 41541;
/// LegPaymentScheduleStepUnitOfMeasure(41542).
pub const LEG_PAYMENT_SCHEDULE_STEP_UNIT_OF_MEASURE: u32 = 41542;
/// LegPaymentScheduleFixingDayDistribution(41543).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DAY_DISTRIBUTION: u32 = 41543;
/// LegPaymentScheduleFixingDayCount(41544).
pub const LEG_PAYMENT_SCHEDULE_FIXING_DAY_COUNT: u32 = 41544;
/// LegPaymentScheduleFixingLagPeriod(41545).
pub const LEG_PAYMENT_SCHEDULE_FIXING_LAG_PERIOD: u32 = 41545;
/// LegPaymentScheduleFixingLagUnit(41546).
pub const LEG_PAYMENT_SCHEDULE_FIXING_LAG_UNIT: u32 = 41546;
/// LegPaymentScheduleFixingFirstObservationDateOffsetPeriod(41547).
pub const LEG_PAYMENT_SCHEDULE_FIXING_FIRST_OBSERVATION_DATE_OFFSET_PERIOD: u32 = 41547;
/// LegPaymentScheduleFixingFirstObservationDateOffsetUnit(41548).
pub const LEG_PAYMENT_SCHEDULE_FIXING_FIRST_OBSERVATION_DATE_OFFSET_UNIT: u32 = 41548;
/// LegPaymentStreamFlatRateIndicator(41549).
pub const LEG_PAYMENT_STREAM_FLAT_RATE_INDICATOR: u32 = 41549;
/// LegPaymentStreamFlatRateAmount(41550).
pub const LEG_PAYMENT_STREAM_FLAT_RATE_AMOUNT: u32 = 41550;
/// LegPaymentStreamFlatRateCurrency(41551).
pub const LEG_PAYMENT_STREAM_FLAT_RATE_CURRENCY: u32 = 41551;
/// LegStreamMaximumPaymentAmount(41552).
pub const LEG_STREAM_MAXIMUM_PAYMENT_AMOUNT: u32 = 41552;
/// LegStreamMaximumPaymentCurrency(41553).
pub const LEG_STREAM_MAXIMUM_PAYMENT_CURRENCY: u32 = 41553;
/// LegStreamMaximumTransactionAmount(41554).
pub const LEG_STREAM_MAXIMUM_TRANSACTION_AMOUNT: u32 = 41554;
/// LegStreamMaximumTransactionCurrency(41555).
pub const LEG_STREAM_MAXIMUM_TRANSACTION_CURRENCY: u32 = 41555;
/// LegPaymentStreamFixedAmountUnitOfMeasure(41556).
pub const LEG_PAYMENT_STREAM_FIXED_AMOUNT_UNIT_OF_MEASURE: u32 = 41556;
/// LegPaymentStreamTotalFixedAmount(41557).
pub const LEG_PAYMENT_STREAM_TOTAL_FIXED_AMOUNT: u32 = 41557;
/// LegPaymentStreamWorldScaleRate(41558).
pub const LEG_PAYMENT_STREAM_WORLD_SCALE_RATE: u32 = 41558;
/// LegPaymentStreamContractPrice(41559).
pub const LEG_PAYMENT_STREAM_CONTRACT_PRICE: u32 = 41559;
/// LegPaymentStreamContractPriceCurrency(41560).
pub const LEG_PAYMENT_STREAM_CONTRACT_PRICE_CURRENCY: u32 = 41560;
/// NoLegPaymentStreamPricingBusinessCenters(41561).
pub const NO_LEG_PAYMENT_STREAM_PRICING_BUSINESS_CENTERS: u32 = 41561;
/// LegPaymentStreamPricingBusinessCenter(41562).
pub const LEG_PAYMENT_STREAM_PRICING_BUSINESS_CENTER: u32 = 41562;
/// LegPaymentStreamRateIndex2CurveUnit(41563).
pub const LEG_PAYMENT_STREAM_RATE_INDEX2_CURVE_UNIT: u32 = 41563;
/// LegPaymentStreamRateIndex2CurvePeriod(41564).
pub const LEG_PAYMENT_STREAM_RATE_INDEX2_CURVE_PERIOD: u32 = 41564;
/// LegPaymentStreamRateIndexLocation(41565).
pub const LEG_PAYMENT_STREAM_RATE_INDEX_LOCATION: u32 = 41565;
/// LegPaymentStreamRateIndexLevel(41566).
pub const LEG_PAYMENT_STREAM_RATE_INDEX_LEVEL: u32 = 41566;
/// LegPaymentStreamRateIndexUnitOfMeasure(41567).
pub const LEG_PAYMENT_STREAM_RATE_INDEX_UNIT_OF_MEASURE: u32 = 41567;
/// LegPaymentStreamSettlLevel(41568).
pub const LEG_PAYMENT_STREAM_SETTL_LEVEL: u32 = 41568;
/// LegPaymentStreamReferenceLevel(41569).
pub const LEG_PAYMENT_STREAM_REFERENCE_LEVEL: u32 = 41569;
/// LegPaymentStreamReferenceLevelUnitOfMeasure(41570).
pub const LEG_PAYMENT_STREAM_REFERENCE_LEVEL_UNIT_OF_MEASURE: u32 = 41570;
/// LegPaymentStreamReferenceLevelEqualsZeroIndicator(41571).
pub const LEG_PAYMENT_STREAM_REFERENCE_LEVEL_EQUALS_ZERO_INDICATOR: u32 = 41571;
/// LegPaymentStreamRateSpreadCurrency(41572).
pub const LEG_PAYMENT_STREAM_RATE_SPREAD_CURRENCY: u32 = 41572;
/// LegPaymentStreamRateSpreadUnitOfMeasure(41573).
pub const LEG_PAYMENT_STREAM_RATE_SPREAD_UNIT_OF_MEASURE: u32 = 41573;
/// LegPaymentStreamRateConversionFactor(41574).
pub const LEG_PAYMENT_STREAM_RATE_CONVERSION_FACTOR: u32 = 41574;
/// LegPaymentStreamRateSpreadType(41575).
pub const LEG_PAYMENT_STREAM_RATE_SPREAD_TYPE: u32 = 41575;
/// LegPaymentStreamLastResetRate(41576).
pub const LEG_PAYMENT_STREAM_LAST_RESET_RATE: u32 = 41576;
/// LegPaymentStreamFinalRate(41577).
pub const LEG_PAYMENT_STREAM_FINAL_RATE: u32 = 41577;
/// LegPaymentStreamCalculationLagPeriod(41578).
pub const LEG_PAYMENT_STREAM_CALCULATION_LAG_PERIOD: u32 = 41578;
/// LegPaymentStreamCalculationLagUnit(41579).
pub const LEG_PAYMENT_STREAM_CALCULATION_LAG_UNIT: u32 = 41579;
/// LegPaymentStreamFirstObservationDateOffsetPeriod(41580).
pub const LEG_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_OFFSET_PERIOD: u32 = 41580;
/// LegPaymentStreamFirstObservationDateOffsetUnit(41581).
pub const LEG_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_OFFSET_UNIT: u32 = 41581;
/// LegPaymentStreamPricingDayType(41582).
pub const LEG_PAYMENT_STREAM_PRICING_DAY_TYPE: u32 = 41582;
/// LegPaymentStreamPricingDayDistribution(41583).
pub const LEG_PAYMENT_STREAM_PRICING_DAY_DISTRIBUTION: u32 = 41583;
/// LegPaymentStreamPricingDayCount(41584).
pub const LEG_PAYMENT_STREAM_PRICING_DAY_COUNT: u32 = 41584;
/// LegPaymentStreamPricingBusinessCalendar(41585).
pub const LEG_PAYMENT_STREAM_PRICING_BUSINESS_CALENDAR: u32 = 41585;
/// LegPaymentStreamPricingBusinessDayConvention(41586).
pub const LEG_PAYMENT_STREAM_PRICING_BUSINESS_DAY_CONVENTION: u32 = 41586;
/// UnderlyingDeliveryStreamRiskApportionmentSource(41587).
pub const UNDERLYING_DELIVERY_STREAM_RISK_APPORTIONMENT_SOURCE: u32 = 41587;
/// StreamCommoditySettlTimeType(41588).
pub const STREAM_COMMODITY_SETTL_TIME_TYPE: u32 = 41588;
/// NoLegPaymentStreamPaymentDates(41589).
pub const NO_LEG_PAYMENT_STREAM_PAYMENT_DATES: u32 = 41589;
/// LegPaymentStreamPaymentDate(41590).
pub const LEG_PAYMENT_STREAM_PAYMENT_DATE: u32 = 41590;
/// LegPaymentStreamPaymentDateType(41591).
pub const LEG_PAYMENT_STREAM_PAYMENT_DATE_TYPE: u32 = 41591;
/// LegPaymentStreamMasterAgreementPaymentDatesIndicator(41592).
pub const LEG_PAYMENT_STREAM_MASTER_AGREEMENT_PAYMENT_DATES_INDICATOR: u32 = 41592;
/// NoLegPaymentStreamPricingDates(41593).
pub const NO_LEG_PAYMENT_STREAM_PRICING_DATES: u32 = 41593;
/// LegPaymentStreamPricingDate(41594).
pub const LEG_PAYMENT_STREAM_PRICING_DATE: u32 = 41594;
/// LegPaymentStreamPricingDateType(41595).
pub const LEG_PAYMENT_STREAM_PRICING_DATE_TYPE: u32 = 41595;
/// NoLegPaymentStreamPricingDays(41596).
pub const NO_LEG_PAYMENT_STREAM_PRICING_DAYS: u32 = 41596;
/// LegPaymentStreamPricingDayOfWeek(41597).
pub const LEG_PAYMENT_STREAM_PRICING_DAY_OF_WEEK: u32 = 41597;
/// LegPaymentStreamPricingDayNumber(41598).
pub const LEG_PAYMENT_STREAM_PRICING_DAY_NUMBER: u32 = 41598;
/// NoLegPhysicalSettlTerms(41599).
pub const NO_LEG_PHYSICAL_SETTL_TERMS: u32 = 41599;
/// LegPhysicalSettlTermXID(41600).
pub const LEG_PHYSICAL_SETTL_TERM_X_ID: u32 = 41600;
/// LegPhysicalSettlCurency(41601).
pub const LEG_PHYSICAL_SETTL_CURENCY: u32 = 41601;
/// LegPhysicalSettlBusinessDays(41602).
pub const LEG_PHYSICAL_SETTL_BUSINESS_DAYS: u32 = 41602;
/// LegPhysicalSettlMaximumBusinessDays(41603).
pub const LEG_PHYSICAL_SETTL_MAXIMUM_BUSINESS_DAYS: u32 = 41603;
/// NoLegPhysicalSettlDeliverableObligations(41604).
pub const NO_LEG_PHYSICAL_SETTL_DELIVERABLE_OBLIGATIONS: u32 = 41604;
/// LegPhysicalSettlDeliverableObligationType(41605).
pub const LEG_PHYSICAL_SETTL_DELIVERABLE_OBLIGATION_TYPE: u32 = 41605;
/// LegPhysicalSettlDeliverableObligationValue(41606).
pub const LEG_PHYSICAL_SETTL_DELIVERABLE_OBLIGATION_VALUE: u32 = 41606;
/// NoLegPricingDateBusinessCenters(41607).
pub const NO_LEG_PRICING_DATE_BUSINESS_CENTERS: u32 = 41607;
/// LegPricingDateBusinessCenter(41608).
pub const LEG_PRICING_DATE_BUSINESS_CENTER: u32 = 41608;
/// LegPricingDateUnadjusted(41609).
pub const LEG_PRICING_DATE_UNADJUSTED: u32 = 41609;
/// LegPricingDateBusinessDayConvention(41610).
pub const LEG_PRICING_DATE_BUSINESS_DAY_CONVENTION: u32 = 41610;
/// LegPricingDateAdjusted(41611).
pub const LEG_PRICING_DATE_ADJUSTED: u32 = 41611;
/// LegPricingTime(41612).
pub const LEG_PRICING_TIME: u32 = 41612;
/// LegPricingTimeBusinessCenter(41613).
pub const LEG_PRICING_TIME_BUSINESS_CENTER: u32 = 41613;
/// NoLegProtectionTermEventNewsSources(41614).
pub const NO_LEG_PROTECTION_TERM_EVENT_NEWS_SOURCES: u32 = 41614;
/// LegProtectionTermEventNewsSource(41615).
pub const LEG_PROTECTION_TERM_EVENT_NEWS_SOURCE: u32 = 41615;
/// NoLegProtectionTerms(41616).
pub const NO_LEG_PROTECTION_TERMS: u32 = 41616;
/// LegProtectionTermXID(41617).
pub const LEG_PROTECTION_TERM_X_ID: u32 = 41617;
/// LegProtectionTermNotional(41618).
pub const LEG_PROTECTION_TERM_NOTIONAL: u32 = 41618;
/// LegProtectionTermCurrency(41619).
pub const LEG_PROTECTION_TERM_CURRENCY: u32 = 41619;
/// LegProtectionTermSellerNotifies(41620).
pub const LEG_PROTECTION_TERM_SELLER_NOTIFIES: u32 = 41620;
/// LegProtectionTermBuyerNotifies(41621).
pub const LEG_PROTECTION_TERM_BUYER_NOTIFIES: u32 = 41621;
/// LegProtectionTermEventBusinessCenter(41622).
pub const LEG_PROTECTION_TERM_EVENT_BUSINESS_CENTER: u32 = 41622;
/// LegProtectionTermStandardSources(41623).
pub const LEG_PROTECTION_TERM_STANDARD_SOURCES: u32 = 41623;
/// LegProtectionTermEventMinimumSources(41624).
pub const LEG_PROTECTION_TERM_EVENT_MINIMUM_SOURCES: u32 = 41624;
/// NoLegProtectionTermEvents(41625).
pub const NO_LEG_PROTECTION_TERM_EVENTS: u32 = 41625;
/// LegProtectionTermEventType(41626).
pub const LEG_PROTECTION_TERM_EVENT_TYPE: u32 = 41626;
/// LegProtectionTermEventValue(41627).
pub const LEG_PROTECTION_TERM_EVENT_VALUE: u32 = 41627;
/// LegProtectionTermEventCurrency(41628).
pub const LEG_PROTECTION_TERM_EVENT_CURRENCY: u32 = 41628;
/// LegProtectionTermEventPeriod(41629).
pub const LEG_PROTECTION_TERM_EVENT_PERIOD: u32 = 41629;
/// LegProtectionTermEventUnit(41630).
pub const LEG_PROTECTION_TERM_EVENT_UNIT: u32 = 41630;
/// LegProtectionTermEventDayType(41631).
pub const LEG_PROTECTION_TERM_EVENT_DAY_TYPE: u32 = 41631;
/// LegProtectionTermEventRateSource(41632).
pub const LEG_PROTECTION_TERM_EVENT_RATE_SOURCE: u32 = 41632;
/// NoLegProtectionTermEventQualifiers(41633).
pub const NO_LEG_PROTECTION_TERM_EVENT_QUALIFIERS: u32 = 41633;
/// LegProtectionTermEventQualifier(41634).
pub const LEG_PROTECTION_TERM_EVENT_QUALIFIER: u32 = 41634;
/// NoLegProtectionTermObligations(41635).
pub const NO_LEG_PROTECTION_TERM_OBLIGATIONS: u32 = 41635;
/// LegProtectionTermObligationType(41636).
pub const LEG_PROTECTION_TERM_OBLIGATION_TYPE: u32 = 41636;
/// LegProtectionTermObligationValue(41637).
pub const LEG_PROTECTION_TERM_OBLIGATION_VALUE: u32 = 41637;
/// NoLegStreamCalculationPeriodDates(41638).
pub const NO_LEG_STREAM_CALCULATION_PERIOD_DATES: u32 = 41638;
/// LegStreamCalculationPeriodDate(41639).
pub const LEG_STREAM_CALCULATION_PERIOD_DATE: u32 = 41639;
/// LegStreamCalculationPeriodDateType(41640).
pub const LEG_STREAM_CALCULATION_PERIOD_DATE_TYPE: u32 = 41640;
/// LegStreamCalculationPeriodDatesXID(41641).
pub const LEG_STREAM_CALCULATION_PERIOD_DATES_X_ID: u32 = 41641;
/// LegStreamCalculationPeriodDatesXIDRef(41642).
pub const LEG_STREAM_CALCULATION_PERIOD_DATES_X_ID_REF: u32 = 41642;
/// LegStreamCalculationBalanceOfFirstPeriod(41643).
pub const LEG_STREAM_CALCULATION_BALANCE_OF_FIRST_PERIOD: u32 = 41643;
/// LegStreamCalculationCorrectionPeriod(41644).
pub const LEG_STREAM_CALCULATION_CORRECTION_PERIOD: u32 = 41644;
/// LegStreamCalculationCorrectionUnit(41645).
pub const LEG_STREAM_CALCULATION_CORRECTION_UNIT: u32 = 41645;
/// NoLegStreamCommoditySettlBusinessCenters(41646).
pub const NO_LEG_STREAM_COMMODITY_SETTL_BUSINESS_CENTERS: u32 = 41646;
/// LegStreamCommoditySettlBusinessCenter(41647).
pub const LEG_STREAM_COMMODITY_SETTL_BUSINESS_CENTER: u32 = 41647;
/// LegStreamCommodityBase(41648).
pub const LEG_STREAM_COMMODITY_BASE: u32 = 41648;
/// LegStreamCommodityType(41649).
pub const LEG_STREAM_COMMODITY_TYPE: u32 = 41649;
/// LegStreamCommoditySecurityID(41650).
pub const LEG_STREAM_COMMODITY_SECURITY_ID: u32 = 41650;
/// LegStreamCommoditySecurityIDSource(41651).
pub const LEG_STREAM_COMMODITY_SECURITY_ID_SOURCE: u32 = 41651;
/// LegStreamCommodityDesc(41652).
pub const LEG_STREAM_COMMODITY_DESC: u32 = 41652;
/// EncodedLegStreamCommodityDescLen(41653).
pub const ENCODED_LEG_STREAM_COMMODITY_DESC_LEN: u32 = 41653;
/// EncodedLegStreamCommodityDesc(41654).
pub const ENCODED_LEG_STREAM_COMMODITY_DESC: u32 = 41654;
/// LegStreamCommodityUnitOfMeasure(41655).
pub const LEG_STREAM_COMMODITY_UNIT_OF_MEASURE: u32 = 41655;
/// LegStreamCommodityCurrency(41656).
pub const LEG_STREAM_COMMODITY_CURRENCY: u32 = 41656;
/// LegStreamCommodityExchange(41657).
pub const LEG_STREAM_COMMODITY_EXCHANGE: u32 = 41657;
/// LegStreamCommodityRateSource(41658).
pub const LEG_STREAM_COMMODITY_RATE_SOURCE: u32 = 41658;
/// LegStreamCommodityRateReferencePage(41659).
pub const LEG_STREAM_COMMODITY_RATE_REFERENCE_PAGE: u32 = 41659;
/// LegStreamCommodityRateReferencePageHeading(41660).
pub const LEG_STREAM_COMMODITY_RATE_REFERENCE_PAGE_HEADING: u32 = 41660;
/// LegStreamDataProvider(41661).
pub const LEG_STREAM_DATA_PROVIDER: u32 = 41661;
/// LegStreamCommodityPricingType(41662).
pub const LEG_STREAM_COMMODITY_PRICING_TYPE: u32 = 41662;
/// LegStreamCommodityNearbySettlDayPeriod(41663).
pub const LEG_STREAM_COMMODITY_NEARBY_SETTL_DAY_PERIOD: u32 = 41663;
/// LegStreamCommodityNearbySettlDayUnit(41664).
pub const LEG_STREAM_COMMODITY_NEARBY_SETTL_DAY_UNIT: u32 = 41664;
/// LegStreamCommoditySettlDateUnadjusted(41665).
pub const LEG_STREAM_COMMODITY_SETTL_DATE_UNADJUSTED: u32 = 41665;
/// LegStreamCommoditySettlDateBusinessDayConvention(41666).
pub const LEG_STREAM_COMMODITY_SETTL_DATE_BUSINESS_DAY_CONVENTION: u32 = 41666;
/// LegStreamCommoditySettlDateAdjusted(41667).
pub const LEG_STREAM_COMMODITY_SETTL_DATE_ADJUSTED: u32 = 41667;
/// LegStreamCommoditySettlMonth(41668).
pub const LEG_STREAM_COMMODITY_SETTL_MONTH: u32 = 41668;
/// LegStreamCommoditySettlDateRollPeriod(41669).
pub const LEG_STREAM_COMMODITY_SETTL_DATE_ROLL_PERIOD: u32 = 41669;
/// LegStreamCommoditySettlDateRollUnit(41670).
pub const LEG_STREAM_COMMODITY_SETTL_DATE_ROLL_UNIT: u32 = 41670;
/// LegStreamCommoditySettlDayType(41671).
pub const LEG_STREAM_COMMODITY_SETTL_DAY_TYPE: u32 = 41671;
/// LegStreamCommodityXID(41672).
pub const LEG_STREAM_COMMODITY_X_ID: u32 = 41672;
/// LegStreamCommodityXIDRef(41673).
pub const LEG_STREAM_COMMODITY_X_ID_REF: u32 = 41673;
/// NoLegStreamCommodityAltIDs(41674).
pub const NO_LEG_STREAM_COMMODITY_ALT_IDS: u32 = 41674;
/// LegStreamCommodityAltID(41675).
pub const LEG_STREAM_COMMODITY_ALT_ID: u32 = 41675;
/// LegStreamCommodityAltIDSource(41676).
pub const LEG_STREAM_COMMODITY_ALT_ID_SOURCE: u32 = 41676;
/// NoLegStreamCommodityDataSources(41677).
pub const NO_LEG_STREAM_COMMODITY_DATA_SOURCES: u32 = 41677;
/// LegStreamCommodityDataSourceID(41678).
pub const LEG_STREAM_COMMODITY_DATA_SOURCE_ID: u32 = 41678;
/// LegStreamCommodityDataSourceIDType(41679).
pub const LEG_STREAM_COMMODITY_DATA_SOURCE_ID_TYPE: u32 = 41679;
/// NoLegStreamCommoditySettlDays(41680).
pub const NO_LEG_STREAM_COMMODITY_SETTL_DAYS: u32 = 41680;
/// LegStreamCommoditySettlDay(41681).
pub const LEG_STREAM_COMMODITY_SETTL_DAY: u32 = 41681;
/// LegStreamCommoditySettlTotalHours(41682).
pub const LEG_STREAM_COMMODITY_SETTL_TOTAL_HOURS: u32 = 41682;
/// NoLegStreamCommoditySettlTimes(41683).
pub const NO_LEG_STREAM_COMMODITY_SETTL_TIMES: u32 = 41683;
/// LegStreamCommoditySettlStart(41684).
pub const LEG_STREAM_COMMODITY_SETTL_START: u32 = 41684;
/// LegStreamCommoditySettlEnd(41685).
pub const LEG_STREAM_COMMODITY_SETTL_END: u32 = 41685;
/// NoLegStreamCommoditySettlPeriods(41686).
pub const NO_LEG_STREAM_COMMODITY_SETTL_PERIODS: u32 = 41686;
/// LegStreamCommoditySettlCountry(41687).
pub const LEG_STREAM_COMMODITY_SETTL_COUNTRY: u32 = 41687;
/// LegStreamCommoditySettlTimeZone(41688).
pub const LEG_STREAM_COMMODITY_SETTL_TIME_ZONE: u32 = 41688;
/// LegStreamCommoditySettlFlowType(41689).
pub const LEG_STREAM_COMMODITY_SETTL_FLOW_TYPE: u32 = 41689;
/// LegStreamCommoditySettlPeriodNotional(41690).
pub const LEG_STREAM_COMMODITY_SETTL_PERIOD_NOTIONAL: u32 = 41690;
/// LegStreamCommoditySettlPeriodNotionalUnitOfMeasure(41691).
pub const LEG_STREAM_COMMODITY_SETTL_PERIOD_NOTIONAL_UNIT_OF_MEASURE: u32 = 41691;
/// LegStreamCommoditySettlPeriodFrequencyPeriod(41692).
pub const LEG_STREAM_COMMODITY_SETTL_PERIOD_FREQUENCY_PERIOD: u32 = 41692;
/// LegStreamCommoditySettlPeriodFrequencyUnit(41693).
pub const LEG_STREAM_COMMODITY_SETTL_PERIOD_FREQUENCY_UNIT: u32 = 41693;
/// LegStreamCommoditySettlPeriodPrice(41694).
pub const LEG_STREAM_COMMODITY_SETTL_PERIOD_PRICE: u32 = 41694;
/// LegStreamCommoditySettlPeriodPriceUnitOfMeasure(41695).
pub const LEG_STREAM_COMMODITY_SETTL_PERIOD_PRICE_UNIT_OF_MEASURE: u32 = 41695;
/// LegStreamCommoditySettlPeriodPriceCurrency(41696).
pub const LEG_STREAM_COMMODITY_SETTL_PERIOD_PRICE_CURRENCY: u32 = 41696;
/// LegStreamCommoditySettlHolidaysProcessingInstruction(41697).
pub const LEG_STREAM_COMMODITY_SETTL_HOLIDAYS_PROCESSING_INSTRUCTION: u32 = 41697;
/// LegStreamCommoditySettlPeriodXID(41698).
pub const LEG_STREAM_COMMODITY_SETTL_PERIOD_X_ID: u32 = 41698;
/// LegStreamCommoditySettlPeriodXIDRef(41699).
pub const LEG_STREAM_COMMODITY_SETTL_PERIOD_X_ID_REF: u32 = 41699;
/// LegStreamXID(41700).
pub const LEG_STREAM_X_ID: u32 = 41700;
/// UnderlyingAdditionalTermBondSecurityIDSource(41701).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_SECURITY_ID_SOURCE: u32 = 41701;
/// LegStreamNotionalXIDRef(41702).
pub const LEG_STREAM_NOTIONAL_X_ID_REF: u32 = 41702;
/// LegStreamNotionalFrequencyPeriod(41703).
pub const LEG_STREAM_NOTIONAL_FREQUENCY_PERIOD: u32 = 41703;
/// LegStreamNotionalFrequencyUnit(41704).
pub const LEG_STREAM_NOTIONAL_FREQUENCY_UNIT: u32 = 41704;
/// LegStreamNotionalCommodityFrequency(41705).
pub const LEG_STREAM_NOTIONAL_COMMODITY_FREQUENCY: u32 = 41705;
/// LegStreamNotionalUnitOfMeasure(41706).
pub const LEG_STREAM_NOTIONAL_UNIT_OF_MEASURE: u32 = 41706;
/// LegStreamTotalNotional(41707).
pub const LEG_STREAM_TOTAL_NOTIONAL: u32 = 41707;
/// LegStreamTotalNotionalUnitOfMeasure(41708).
pub const LEG_STREAM_TOTAL_NOTIONAL_UNIT_OF_MEASURE: u32 = 41708;
/// UnderlyingAdditionalTermBondDesc(41709).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_DESC: u32 = 41709;
/// EncodedUnderlyingAdditionalTermBondDescLen(41710).
pub const ENCODED_UNDERLYING_ADDITIONAL_TERM_BOND_DESC_LEN: u32 = 41710;
/// EncodedUnderlyingAdditionalTermBondDesc(41711).
pub const ENCODED_UNDERLYING_ADDITIONAL_TERM_BOND_DESC: u32 = 41711;
/// UnderlyingAdditionalTermBondCurrency(41712).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_CURRENCY: u32 = 41712;
/// NoUnderlyingComplexEventAveragingObservations(41713).
pub const NO_UNDERLYING_COMPLEX_EVENT_AVERAGING_OBSERVATIONS: u32 = 41713;
/// UnderlyingComplexEventAveragingObservationNumber(41714).
pub const UNDERLYING_COMPLEX_EVENT_AVERAGING_OBSERVATION_NUMBER: u32 = 41714;
/// UnderlyingComplexEventAveragingWeight(41715).
pub const UNDERLYING_COMPLEX_EVENT_AVERAGING_WEIGHT: u32 = 41715;
/// NoUnderlyingComplexEventCreditEvents(41716).
pub const NO_UNDERLYING_COMPLEX_EVENT_CREDIT_EVENTS: u32 = 41716;
/// UnderlyingComplexEventCreditEventType(41717).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_TYPE: u32 = 41717;
/// UnderlyingComplexEventCreditEventValue(41718).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_VALUE: u32 = 41718;
/// UnderlyingComplexEventCreditEventCurrency(41719).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_CURRENCY: u32 = 41719;
/// UnderlyingComplexEventCreditEventPeriod(41720).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_PERIOD: u32 = 41720;
/// UnderlyingComplexEventCreditEventUnit(41721).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_UNIT: u32 = 41721;
/// UnderlyingComplexEventCreditEventDayType(41722).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_DAY_TYPE: u32 = 41722;
/// UnderlyingComplexEventCreditEventRateSource(41723).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_RATE_SOURCE: u32 = 41723;
/// NoUnderlyingComplexEventCreditEventQualifiers(41724).
pub const NO_UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_QUALIFIERS: u32 = 41724;
/// UnderlyingComplexEventCreditEventQualifier(41725).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_QUALIFIER: u32 = 41725;
/// NoUnderlyingComplexEventPeriodDateTimes(41726).
pub const NO_UNDERLYING_COMPLEX_EVENT_PERIOD_DATE_TIMES: u32 = 41726;
/// UnderlyingComplexEventPeriodDate(41727).
pub const UNDERLYING_COMPLEX_EVENT_PERIOD_DATE: u32 = 41727;
/// UnderlyingComplexEventPeriodTime(41728).
pub const UNDERLYING_COMPLEX_EVENT_PERIOD_TIME: u32 = 41728;
/// NoUnderlyingComplexEventPeriods(41729).
pub const NO_UNDERLYING_COMPLEX_EVENT_PERIODS: u32 = 41729;
/// UnderlyingComplexEventPeriodType(41730).
pub const UNDERLYING_COMPLEX_EVENT_PERIOD_TYPE: u32 = 41730;
/// UnderlyingComplexEventBusinessCenter(41731).
pub const UNDERLYING_COMPLEX_EVENT_BUSINESS_CENTER: u32 = 41731;
/// NoUnderlyingComplexEventRateSources(41732).
pub const NO_UNDERLYING_COMPLEX_EVENT_RATE_SOURCES: u32 = 41732;
/// UnderlyingComplexEventRateSource(41733).
pub const UNDERLYING_COMPLEX_EVENT_RATE_SOURCE: u32 = 41733;
/// UnderlyingComplexEventRateSourceType(41734).
pub const UNDERLYING_COMPLEX_EVENT_RATE_SOURCE_TYPE: u32 = 41734;
/// UnderlyingComplexEventReferencePage(41735).
pub const UNDERLYING_COMPLEX_EVENT_REFERENCE_PAGE: u32 = 41735;
/// UnderlyingComplexEventReferencePageHeading(41736).
pub const UNDERLYING_COMPLEX_EVENT_REFERENCE_PAGE_HEADING: u32 = 41736;
/// NoUnderlyingComplexEventDateBusinessCenters(41737).
pub const NO_UNDERLYING_COMPLEX_EVENT_DATE_BUSINESS_CENTERS: u32 = 41737;
/// UnderlyingComplexEventDateBusinessCenter(41738).
pub const UNDERLYING_COMPLEX_EVENT_DATE_BUSINESS_CENTER: u32 = 41738;
/// UnderlyingComplexEventDateUnadjusted(41739).
pub const UNDERLYING_COMPLEX_EVENT_DATE_UNADJUSTED: u32 = 41739;
/// UnderlyingComplexEventDateRelativeTo(41740).
pub const UNDERLYING_COMPLEX_EVENT_DATE_RELATIVE_TO: u32 = 41740;
/// UnderlyingComplexEventDateOffsetPeriod(41741).
pub const UNDERLYING_COMPLEX_EVENT_DATE_OFFSET_PERIOD: u32 = 41741;
/// UnderlyingComplexEventDateOffsetUnit(41742).
pub const UNDERLYING_COMPLEX_EVENT_DATE_OFFSET_UNIT: u32 = 41742;
/// UnderlyingComplexEventDateOffsetDayType(41743).
pub const UNDERLYING_COMPLEX_EVENT_DATE_OFFSET_DAY_TYPE: u32 = 41743;
/// UnderlyingComplexEventDateBusinessDayConvention(41744).
pub const UNDERLYING_COMPLEX_EVENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 41744;
/// UnderlyingComplexEventDateAdjusted(41745).
pub const UNDERLYING_COMPLEX_EVENT_DATE_ADJUSTED: u32 = 41745;
/// UnderlyingComplexEventFixingTime(41746).
pub const UNDERLYING_COMPLEX_EVENT_FIXING_TIME: u32 = 41746;
/// UnderlyingComplexEventFixingTimeBusinessCenter(41747).
pub const UNDERLYING_COMPLEX_EVENT_FIXING_TIME_BUSINESS_CENTER: u32 = 41747;
/// NoUnderlyingComplexEventCreditEventSources(41748).
pub const NO_UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_SOURCES: u32 = 41748;
/// UnderlyingComplexEventCreditEventSource(41749).
pub const UNDERLYING_COMPLEX_EVENT_CREDIT_EVENT_SOURCE: u32 = 41749;
/// NoUnderlyingComplexEventSchedules(41750).
pub const NO_UNDERLYING_COMPLEX_EVENT_SCHEDULES: u32 = 41750;
/// UnderlyingComplexEventScheduleStartDate(41751).
pub const UNDERLYING_COMPLEX_EVENT_SCHEDULE_START_DATE: u32 = 41751;
/// UnderlyingComplexEventScheduleEndDate(41752).
pub const UNDERLYING_COMPLEX_EVENT_SCHEDULE_END_DATE: u32 = 41752;
/// UnderlyingComplexEventScheduleFrequencyPeriod(41753).
pub const UNDERLYING_COMPLEX_EVENT_SCHEDULE_FREQUENCY_PERIOD: u32 = 41753;
/// UnderlyingComplexEventScheduleFrequencyUnit(41754).
pub const UNDERLYING_COMPLEX_EVENT_SCHEDULE_FREQUENCY_UNIT: u32 = 41754;
/// UnderlyingComplexEventScheduleRollConvention(41755).
pub const UNDERLYING_COMPLEX_EVENT_SCHEDULE_ROLL_CONVENTION: u32 = 41755;
/// NoUnderlyingDeliverySchedules(41756).
pub const NO_UNDERLYING_DELIVERY_SCHEDULES: u32 = 41756;
/// UnderlyingDeliveryScheduleType(41757).
pub const UNDERLYING_DELIVERY_SCHEDULE_TYPE: u32 = 41757;
/// UnderlyingDeliveryScheduleXID(41758).
pub const UNDERLYING_DELIVERY_SCHEDULE_X_ID: u32 = 41758;
/// UnderlyingDeliveryScheduleNotional(41759).
pub const UNDERLYING_DELIVERY_SCHEDULE_NOTIONAL: u32 = 41759;
/// UnderlyingDeliveryScheduleNotionalUnitOfMeasure(41760).
pub const UNDERLYING_DELIVERY_SCHEDULE_NOTIONAL_UNIT_OF_MEASURE: u32 = 41760;
/// UnderlyingDeliveryScheduleNotionalCommodityFrequency(41761).
pub const UNDERLYING_DELIVERY_SCHEDULE_NOTIONAL_COMMODITY_FREQUENCY: u32 = 41761;
/// UnderlyingDeliveryScheduleNegativeTolerance(41762).
pub const UNDERLYING_DELIVERY_SCHEDULE_NEGATIVE_TOLERANCE: u32 = 41762;
/// UnderlyingDeliverySchedulePositiveTolerance(41763).
pub const UNDERLYING_DELIVERY_SCHEDULE_POSITIVE_TOLERANCE: u32 = 41763;
/// UnderlyingDeliveryScheduleToleranceUnitOfMeasure(41764).
pub const UNDERLYING_DELIVERY_SCHEDULE_TOLERANCE_UNIT_OF_MEASURE: u32 = 41764;
/// UnderlyingDeliveryScheduleToleranceType(41765).
pub const UNDERLYING_DELIVERY_SCHEDULE_TOLERANCE_TYPE: u32 = 41765;
/// UnderlyingDeliveryScheduleSettlCountry(41766).
pub const UNDERLYING_DELIVERY_SCHEDULE_SETTL_COUNTRY: u32 = 41766;
/// UnderlyingDeliveryScheduleSettlTimeZone(41767).
pub const UNDERLYING_DELIVERY_SCHEDULE_SETTL_TIME_ZONE: u32 = 41767;
/// UnderlyingDeliveryScheduleSettlFlowType(41768).
pub const UNDERLYING_DELIVERY_SCHEDULE_SETTL_FLOW_TYPE: u32 = 41768;
/// UnderlyingDeliveryScheduleSettlHolidaysProcessingInstruction(41769).
pub const UNDERLYING_DELIVERY_SCHEDULE_SETTL_HOLIDAYS_PROCESSING_INSTRUCTION: u32 = 41769;
/// NoUnderlyingDeliveryScheduleSettlDays(41770).
pub const NO_UNDERLYING_DELIVERY_SCHEDULE_SETTL_DAYS: u32 = 41770;
/// UnderlyingDeliveryScheduleSettlDay(41771).
pub const UNDERLYING_DELIVERY_SCHEDULE_SETTL_DAY: u32 = 41771;
/// UnderlyingDeliveryScheduleSettlTotalHours(41772).
pub const UNDERLYING_DELIVERY_SCHEDULE_SETTL_TOTAL_HOURS: u32 = 41772;
/// NoUnderlyingDeliveryScheduleSettlTimes(41773).
pub const NO_UNDERLYING_DELIVERY_SCHEDULE_SETTL_TIMES: u32 = 41773;
/// UnderlyingDeliveryScheduleSettlStart(41774).
pub const UNDERLYING_DELIVERY_SCHEDULE_SETTL_START: u32 = 41774;
/// UnderlyingDeliveryScheduleSettlEnd(41775).
pub const UNDERLYING_DELIVERY_SCHEDULE_SETTL_END: u32 = 41775;
/// UnderlyingDeliveryScheduleSettlTimeType(41776).
pub const UNDERLYING_DELIVERY_SCHEDULE_SETTL_TIME_TYPE: u32 = 41776;
/// UnderlyingDeliveryStreamType(41777).
pub const UNDERLYING_DELIVERY_STREAM_TYPE: u32 = 41777;
/// UnderlyingDeliveryStreamPipeline(41778).
pub const UNDERLYING_DELIVERY_STREAM_PIPELINE: u32 = 41778;
/// UnderlyingDeliveryStreamEntryPoint(41779).
pub const UNDERLYING_DELIVERY_STREAM_ENTRY_POINT: u32 = 41779;
/// UnderlyingDeliveryStreamWithdrawalPoint(41780).
pub const UNDERLYING_DELIVERY_STREAM_WITHDRAWAL_POINT: u32 = 41780;
/// UnderlyingDeliveryStreamDeliveryPoint(41781).
pub const UNDERLYING_DELIVERY_STREAM_DELIVERY_POINT: u32 = 41781;
/// UnderlyingDeliveryStreamDeliveryRestriction(41782).
pub const UNDERLYING_DELIVERY_STREAM_DELIVERY_RESTRICTION: u32 = 41782;
/// UnderlyingDeliveryStreamDeliveryContingency(41783).
pub const UNDERLYING_DELIVERY_STREAM_DELIVERY_CONTINGENCY: u32 = 41783;
/// UnderlyingDeliveryStreamDeliveryContingentPartySide(41784).
pub const UNDERLYING_DELIVERY_STREAM_DELIVERY_CONTINGENT_PARTY_SIDE: u32 = 41784;
/// UnderlyingDeliveryStreamDeliverAtSourceIndicator(41785).
pub const UNDERLYING_DELIVERY_STREAM_DELIVER_AT_SOURCE_INDICATOR: u32 = 41785;
/// UnderlyingDeliveryStreamRiskApportionment(41786).
pub const UNDERLYING_DELIVERY_STREAM_RISK_APPORTIONMENT: u32 = 41786;
/// UnderlyingDeliveryStreamTitleTransferLocation(41787).
pub const UNDERLYING_DELIVERY_STREAM_TITLE_TRANSFER_LOCATION: u32 = 41787;
/// UnderlyingDeliveryStreamTitleTransferCondition(41788).
pub const UNDERLYING_DELIVERY_STREAM_TITLE_TRANSFER_CONDITION: u32 = 41788;
/// UnderlyingDeliveryStreamImporterOfRecord(41789).
pub const UNDERLYING_DELIVERY_STREAM_IMPORTER_OF_RECORD: u32 = 41789;
/// UnderlyingDeliveryStreamNegativeTolerance(41790).
pub const UNDERLYING_DELIVERY_STREAM_NEGATIVE_TOLERANCE: u32 = 41790;
/// UnderlyingDeliveryStreamPositiveTolerance(41791).
pub const UNDERLYING_DELIVERY_STREAM_POSITIVE_TOLERANCE: u32 = 41791;
/// UnderlyingDeliveryStreamToleranceUnitOfMeasure(41792).
pub const UNDERLYING_DELIVERY_STREAM_TOLERANCE_UNIT_OF_MEASURE: u32 = 41792;
/// UnderlyingDeliveryStreamToleranceType(41793).
pub const UNDERLYING_DELIVERY_STREAM_TOLERANCE_TYPE: u32 = 41793;
/// UnderlyingDeliveryStreamToleranceOptionSide(41794).
pub const UNDERLYING_DELIVERY_STREAM_TOLERANCE_OPTION_SIDE: u32 = 41794;
/// UnderlyingDeliveryStreamTotalPositiveTolerance(41795).
pub const UNDERLYING_DELIVERY_STREAM_TOTAL_POSITIVE_TOLERANCE: u32 = 41795;
/// UnderlyingDeliveryStreamTotalNegativeTolerance(41796).
pub const UNDERLYING_DELIVERY_STREAM_TOTAL_NEGATIVE_TOLERANCE: u32 = 41796;
/// UnderlyingDeliveryStreamNotionalConversionFactor(41797).
pub const UNDERLYING_DELIVERY_STREAM_NOTIONAL_CONVERSION_FACTOR: u32 = 41797;
/// UnderlyingDeliveryStreamTransportEquipment(41798).
pub const UNDERLYING_DELIVERY_STREAM_TRANSPORT_EQUIPMENT: u32 = 41798;
/// UnderlyingDeliveryStreamElectingPartySide(41799).
pub const UNDERLYING_DELIVERY_STREAM_ELECTING_PARTY_SIDE: u32 = 41799;
/// NoUnderlyingStreamAssetAttributes(41800).
pub const NO_UNDERLYING_STREAM_ASSET_ATTRIBUTES: u32 = 41800;
/// UnderlyingStreamAssetAttributeType(41801).
pub const UNDERLYING_STREAM_ASSET_ATTRIBUTE_TYPE: u32 = 41801;
/// UnderlyingStreamAssetAttributeValue(41802).
pub const UNDERLYING_STREAM_ASSET_ATTRIBUTE_VALUE: u32 = 41802;
/// UnderlyingStreamAssetAttributeLimit(41803).
pub const UNDERLYING_STREAM_ASSET_ATTRIBUTE_LIMIT: u32 = 41803;
/// NoUnderlyingDeliveryStreamCycles(41804).
pub const NO_UNDERLYING_DELIVERY_STREAM_CYCLES: u32 = 41804;
/// UnderlyingDeliveryStreamCycleDesc(41805).
pub const UNDERLYING_DELIVERY_STREAM_CYCLE_DESC: u32 = 41805;
/// EncodedUnderlyingDeliveryStreamCycleDescLen(41806).
pub const ENCODED_UNDERLYING_DELIVERY_STREAM_CYCLE_DESC_LEN: u32 = 41806;
/// EncodedUnderlyingDeliveryStreamCycleDesc(41807).
pub const ENCODED_UNDERLYING_DELIVERY_STREAM_CYCLE_DESC: u32 = 41807;
/// NoUnderlyingDeliveryStreamCommoditySources(41808).
pub const NO_UNDERLYING_DELIVERY_STREAM_COMMODITY_SOURCES: u32 = 41808;
/// UnderlyingDeliveryStreamCommoditySource(41809).
pub const UNDERLYING_DELIVERY_STREAM_COMMODITY_SOURCE: u32 = 41809;
/// UnderlyingExerciseDesc(41810).
pub const UNDERLYING_EXERCISE_DESC: u32 = 41810;
/// EncodedUnderlyingExerciseDescLen(41811).
pub const ENCODED_UNDERLYING_EXERCISE_DESC_LEN: u32 = 41811;
/// EncodedUnderlyingExerciseDesc(41812).
pub const ENCODED_UNDERLYING_EXERCISE_DESC: u32 = 41812;
/// UnderlyingAutomaticExerciseIndicator(41813).
pub const UNDERLYING_AUTOMATIC_EXERCISE_INDICATOR: u32 = 41813;
/// UnderlyingAutomaticExerciseThresholdRate(41814).
pub const UNDERLYING_AUTOMATIC_EXERCISE_THRESHOLD_RATE: u32 = 41814;
/// UnderlyingExerciseConfirmationMethod(41815).
pub const UNDERLYING_EXERCISE_CONFIRMATION_METHOD: u32 = 41815;
/// UnderlyingManualNoticeBusinessCenter(41816).
pub const UNDERLYING_MANUAL_NOTICE_BUSINESS_CENTER: u32 = 41816;
/// UnderlyingFallbackExerciseIndicator(41817).
pub const UNDERLYING_FALLBACK_EXERCISE_INDICATOR: u32 = 41817;
/// UnderlyingLimitedRightToConfirmIndicator(41818).
pub const UNDERLYING_LIMITED_RIGHT_TO_CONFIRM_INDICATOR: u32 = 41818;
/// UnderlyingExerciseSplitTicketIndicator(41819).
pub const UNDERLYING_EXERCISE_SPLIT_TICKET_INDICATOR: u32 = 41819;
/// NoUnderlyingOptionExerciseBusinessCenters(41820).
pub const NO_UNDERLYING_OPTION_EXERCISE_BUSINESS_CENTERS: u32 = 41820;
/// UnderlyingOptionExerciseBusinessCenter(41821).
pub const UNDERLYING_OPTION_EXERCISE_BUSINESS_CENTER: u32 = 41821;
/// UnderlyingOptionExerciseBusinessDayConvention(41822).
pub const UNDERLYING_OPTION_EXERCISE_BUSINESS_DAY_CONVENTION: u32 = 41822;
/// UnderlyingOptionExerciseEarliestDateOffsetDayType(41823).
pub const UNDERLYING_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_DAY_TYPE: u32 = 41823;
/// UnderlyingOptionExerciseEarliestDateOffsetPeriod(41824).
pub const UNDERLYING_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_PERIOD: u32 = 41824;
/// UnderlyingOptionExerciseEarliestDateOffsetUnit(41825).
pub const UNDERLYING_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_UNIT: u32 = 41825;
/// UnderlyingOptionExerciseFrequencyPeriod(41826).
pub const UNDERLYING_OPTION_EXERCISE_FREQUENCY_PERIOD: u32 = 41826;
/// UnderlyingOptionExerciseFrequencyUnit(41827).
pub const UNDERLYING_OPTION_EXERCISE_FREQUENCY_UNIT: u32 = 41827;
/// UnderlyingOptionExerciseStartDateUnadjusted(41828).
pub const UNDERLYING_OPTION_EXERCISE_START_DATE_UNADJUSTED: u32 = 41828;
/// UnderlyingOptionExerciseStartDateRelativeTo(41829).
pub const UNDERLYING_OPTION_EXERCISE_START_DATE_RELATIVE_TO: u32 = 41829;
/// UnderlyingOptionExerciseStartDateOffsetPeriod(41830).
pub const UNDERLYING_OPTION_EXERCISE_START_DATE_OFFSET_PERIOD: u32 = 41830;
/// UnderlyingOptionExerciseStartDateOffsetUnit(41831).
pub const UNDERLYING_OPTION_EXERCISE_START_DATE_OFFSET_UNIT: u32 = 41831;
/// UnderlyingOptionExerciseStartDateOffsetDayType(41832).
pub const UNDERLYING_OPTION_EXERCISE_START_DATE_OFFSET_DAY_TYPE: u32 = 41832;
/// UnderlyingOptionExerciseStartDateAdjusted(41833).
pub const UNDERLYING_OPTION_EXERCISE_START_DATE_ADJUSTED: u32 = 41833;
/// UnderlyingOptionExerciseSkip(41834).
pub const UNDERLYING_OPTION_EXERCISE_SKIP: u32 = 41834;
/// UnderlyingOptionExerciseNominationDeadline(41835).
pub const UNDERLYING_OPTION_EXERCISE_NOMINATION_DEADLINE: u32 = 41835;
/// UnderlyingOptionExerciseFirstDateUnadjusted(41836).
pub const UNDERLYING_OPTION_EXERCISE_FIRST_DATE_UNADJUSTED: u32 = 41836;
/// UnderlyingOptionExerciseLastDateUnadjusted(41837).
pub const UNDERLYING_OPTION_EXERCISE_LAST_DATE_UNADJUSTED: u32 = 41837;
/// UnderlyingOptionExerciseEarliestTime(41838).
pub const UNDERLYING_OPTION_EXERCISE_EARLIEST_TIME: u32 = 41838;
/// UnderlyingOptionExerciseLatestTime(41839).
pub const UNDERLYING_OPTION_EXERCISE_LATEST_TIME: u32 = 41839;
/// UnderlyingOptionExerciseTimeBusinessCenter(41840).
pub const UNDERLYING_OPTION_EXERCISE_TIME_BUSINESS_CENTER: u32 = 41840;
/// NoUnderlyingOptionExerciseDates(41841).
pub const NO_UNDERLYING_OPTION_EXERCISE_DATES: u32 = 41841;
/// UnderlyingOptionExerciseDate(41842).
pub const UNDERLYING_OPTION_EXERCISE_DATE: u32 = 41842;
/// UnderlyingOptionExerciseDateType(41843).
pub const UNDERLYING_OPTION_EXERCISE_DATE_TYPE: u32 = 41843;
/// NoUnderlyingOptionExerciseExpirationDateBusinessCenters(41844).
pub const NO_UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATE_BUSINESS_CENTERS: u32 = 41844;
/// UnderlyingOptionExerciseExpirationDateBusinessCenter(41845).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATE_BUSINESS_CENTER: u32 = 41845;
/// UnderlyingOptionExerciseExpirationDateBusinessDayConvention(41846).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 41846;
/// UnderlyingOptionExerciseExpirationDateRelativeTo(41847).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATE_RELATIVE_TO: u32 = 41847;
/// UnderlyingOptionExerciseExpirationDateOffsetPeriod(41848).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATE_OFFSET_PERIOD: u32 = 41848;
/// UnderlyingOptionExerciseExpirationDateOffsetUnit(41849).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATE_OFFSET_UNIT: u32 = 41849;
/// UnderlyingOptionExerciseExpirationFrequencyPeriod(41850).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_FREQUENCY_PERIOD: u32 = 41850;
/// UnderlyingOptionExerciseExpirationFrequencyUnit(41851).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_FREQUENCY_UNIT: u32 = 41851;
/// UnderlyingOptionExerciseExpirationRollConvention(41852).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_ROLL_CONVENTION: u32 = 41852;
/// UnderlyingOptionExerciseExpirationDateOffsetDayType(41853).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATE_OFFSET_DAY_TYPE: u32 = 41853;
/// UnderlyingOptionExerciseExpirationTime(41854).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_TIME: u32 = 41854;
/// UnderlyingOptionExerciseExpirationTimeBusinessCenter(41855).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_TIME_BUSINESS_CENTER: u32 = 41855;
/// NoUnderlyingOptionExerciseExpirationDates(41856).
pub const NO_UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATES: u32 = 41856;
/// UnderlyingOptionExerciseExpirationDate(41857).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATE: u32 = 41857;
/// UnderlyingOptionExerciseExpirationDateType(41858).
pub const UNDERLYING_OPTION_EXERCISE_EXPIRATION_DATE_TYPE: u32 = 41858;
/// UnderlyingMarketDisruptionProvision(41859).
pub const UNDERLYING_MARKET_DISRUPTION_PROVISION: u32 = 41859;
/// UnderlyingMarketDisruptionFallbackProvision(41860).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_PROVISION: u32 = 41860;
/// UnderlyingMarketDisruptionMaximumDays(41861).
pub const UNDERLYING_MARKET_DISRUPTION_MAXIMUM_DAYS: u32 = 41861;
/// UnderlyingMarketDisruptionMaterialityPercentage(41862).
pub const UNDERLYING_MARKET_DISRUPTION_MATERIALITY_PERCENTAGE: u32 = 41862;
/// UnderlyingMarketDisruptionMinimumFuturesContracts(41863).
pub const UNDERLYING_MARKET_DISRUPTION_MINIMUM_FUTURES_CONTRACTS: u32 = 41863;
/// NoUnderlyingMarketDisruptionEvents(41864).
pub const NO_UNDERLYING_MARKET_DISRUPTION_EVENTS: u32 = 41864;
/// UnderlyingMarketDisruptionEvent(41865).
pub const UNDERLYING_MARKET_DISRUPTION_EVENT: u32 = 41865;
/// NoUnderlyingMarketDisruptionFallbacks(41866).
pub const NO_UNDERLYING_MARKET_DISRUPTION_FALLBACKS: u32 = 41866;
/// UnderlyingMarketDisruptionFallbackType(41867).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_TYPE: u32 = 41867;
/// NoUnderlyingMarketDisruptionFallbackReferencePrices(41868).
pub const NO_UNDERLYING_MARKET_DISRUPTION_FALLBACK_REFERENCE_PRICES: u32 = 41868;
/// UnderlyingMarketDisruptionFallbackUnderlierType(41869).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_UNDERLIER_TYPE: u32 = 41869;
/// UnderlyingMarketDisruptionFallbackUnderlierSecurityID(41870).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_ID: u32 = 41870;
/// UnderlyingMarketDisruptionFallbackUnderlierSecurityIDSource(41871).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_ID_SOURCE: u32 = 41871;
/// UnderlyingMarketDisruptionFallbackUnderlierSecurityDesc(41872).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_DESC: u32 = 41872;
/// EncodedUnderlyingMarketDisruptionFallbackUnderlierSecDescLen(41873).
pub const ENCODED_UNDERLYING_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SEC_DESC_LEN: u32 = 41873;
/// EncodedUnderlyingMarketDisruptionFallbackUnderlierSecurityDesc(41874).
pub const ENCODED_UNDERLYING_MARKET_DISRUPTION_FALLBACK_UNDERLIER_SECURITY_DESC: u32 = 41874;
/// UnderlyingMarketDisruptionFallbackOpenUnits(41875).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_OPEN_UNITS: u32 = 41875;
/// UnderlyingMarketDisruptionFallbackBasketCurrency(41876).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_BASKET_CURRENCY: u32 = 41876;
/// UnderlyingMarketDisruptionFallbackBasketDivisor(41877).
pub const UNDERLYING_MARKET_DISRUPTION_FALLBACK_BASKET_DIVISOR: u32 = 41877;
/// NoUnderlyingPaymentScheduleFixingDays(41878).
pub const NO_UNDERLYING_PAYMENT_SCHEDULE_FIXING_DAYS: u32 = 41878;
/// UnderlyingPaymentScheduleFixingDayOfWeek(41879).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DAY_OF_WEEK: u32 = 41879;
/// UnderlyingPaymentScheduleFixingDayNumber(41880).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DAY_NUMBER: u32 = 41880;
/// UnderlyingPaymentScheduleXID(41881).
pub const UNDERLYING_PAYMENT_SCHEDULE_X_ID: u32 = 41881;
/// UnderlyingPaymentScheduleXIDRef(41882).
pub const UNDERLYING_PAYMENT_SCHEDULE_X_ID_REF: u32 = 41882;
/// UnderlyingPaymentScheduleRateCurrency(41883).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_CURRENCY: u32 = 41883;
/// UnderlyingPaymentScheduleRateUnitOfMeasure(41884).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_UNIT_OF_MEASURE: u32 = 41884;
/// UnderlyingPaymentScheduleRateConversionFactor(41885).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_CONVERSION_FACTOR: u32 = 41885;
/// UnderlyingPaymentScheduleRateSpreadType(41886).
pub const UNDERLYING_PAYMENT_SCHEDULE_RATE_SPREAD_TYPE: u32 = 41886;
/// UnderlyingPaymentScheduleSettlPeriodPrice(41887).
pub const UNDERLYING_PAYMENT_SCHEDULE_SETTL_PERIOD_PRICE: u32 = 41887;
/// UnderlyingPaymentScheduleSettlPeriodPriceCurrency(41888).
pub const UNDERLYING_PAYMENT_SCHEDULE_SETTL_PERIOD_PRICE_CURRENCY: u32 = 41888;
/// UnderlyingPaymentScheduleSettlPeriodPriceUnitOfMeasure(41889).
pub const UNDERLYING_PAYMENT_SCHEDULE_SETTL_PERIOD_PRICE_UNIT_OF_MEASURE: u32 = 41889;
/// UnderlyingPaymentScheduleStepUnitOfMeasure(41890).
pub const UNDERLYING_PAYMENT_SCHEDULE_STEP_UNIT_OF_MEASURE: u32 = 41890;
/// UnderlyingPaymentScheduleFixingDayDistribution(41891).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DAY_DISTRIBUTION: u32 = 41891;
/// UnderlyingPaymentScheduleFixingDayCount(41892).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_DAY_COUNT: u32 = 41892;
/// UnderlyingPaymentScheduleFixingLagPeriod(41893).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_LAG_PERIOD: u32 = 41893;
/// UnderlyingPaymentScheduleFixingLagUnit(41894).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_LAG_UNIT: u32 = 41894;
/// UnderlyingPaymentScheduleFixingFirstObservationDateOffsetPeriod(41895).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_FIRST_OBSERVATION_DATE_OFFSET_PERIOD: u32 = 41895;
/// UnderlyingPaymentScheduleFixingFirstObservationDateOffsetUnit(41896).
pub const UNDERLYING_PAYMENT_SCHEDULE_FIXING_FIRST_OBSERVATION_DATE_OFFSET_UNIT: u32 = 41896;
/// UnderlyingPaymentStreamFlatRateIndicator(41897).
pub const UNDERLYING_PAYMENT_STREAM_FLAT_RATE_INDICATOR: u32 = 41897;
/// UnderlyingPaymentStreamFlatRateAmount(41898).
pub const UNDERLYING_PAYMENT_STREAM_FLAT_RATE_AMOUNT: u32 = 41898;
/// UnderlyingPaymentStreamFlatRateCurrency(41899).
pub const UNDERLYING_PAYMENT_STREAM_FLAT_RATE_CURRENCY: u32 = 41899;
/// UnderlyingPaymentStreamMaximumPaymentAmount(41900).
pub const UNDERLYING_PAYMENT_STREAM_MAXIMUM_PAYMENT_AMOUNT: u32 = 41900;
/// UnderlyingPaymentStreamMaximumPaymentCurrency(41901).
pub const UNDERLYING_PAYMENT_STREAM_MAXIMUM_PAYMENT_CURRENCY: u32 = 41901;
/// UnderlyingPaymentStreamMaximumTransactionAmount(41902).
pub const UNDERLYING_PAYMENT_STREAM_MAXIMUM_TRANSACTION_AMOUNT: u32 = 41902;
/// UnderlyingPaymentStreamMaximumTransactionCurrency(41903).
pub const UNDERLYING_PAYMENT_STREAM_MAXIMUM_TRANSACTION_CURRENCY: u32 = 41903;
/// UnderlyingPaymentStreamFixedAmountUnitOfMeasure(41904).
pub const UNDERLYING_PAYMENT_STREAM_FIXED_AMOUNT_UNIT_OF_MEASURE: u32 = 41904;
/// UnderlyingPaymentStreamTotalFixedAmount(41905).
pub const UNDERLYING_PAYMENT_STREAM_TOTAL_FIXED_AMOUNT: u32 = 41905;
/// UnderlyingPaymentStreamWorldScaleRate(41906).
pub const UNDERLYING_PAYMENT_STREAM_WORLD_SCALE_RATE: u32 = 41906;
/// UnderlyingPaymentStreamContractPrice(41907).
pub const UNDERLYING_PAYMENT_STREAM_CONTRACT_PRICE: u32 = 41907;
/// UnderlyingPaymentStreamContractPriceCurrency(41908).
pub const UNDERLYING_PAYMENT_STREAM_CONTRACT_PRICE_CURRENCY: u32 = 41908;
/// NoUnderlyingPaymentStreamPricingBusinessCenters(41909).
pub const NO_UNDERLYING_PAYMENT_STREAM_PRICING_BUSINESS_CENTERS: u32 = 41909;
/// UnderlyingPaymentStreamPricingBusinessCenter(41910).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_BUSINESS_CENTER: u32 = 41910;
/// UnderlyingPaymentStreamRateIndex2CurveUnit(41911).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX2_CURVE_UNIT: u32 = 41911;
/// UnderlyingPaymentStreamRateIndex2CurvePeriod(41912).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX2_CURVE_PERIOD: u32 = 41912;
/// UnderlyingPaymentStreamRateIndexLocation(41913).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX_LOCATION: u32 = 41913;
/// UnderlyingPaymentStreamRateIndexLevel(41914).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX_LEVEL: u32 = 41914;
/// UnderlyingPaymentStreamRateIndexUnitOfMeasure(41915).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX_UNIT_OF_MEASURE: u32 = 41915;
/// UnderlyingPaymentStreamSettlLevel(41916).
pub const UNDERLYING_PAYMENT_STREAM_SETTL_LEVEL: u32 = 41916;
/// UnderlyingPaymentStreamReferenceLevel(41917).
pub const UNDERLYING_PAYMENT_STREAM_REFERENCE_LEVEL: u32 = 41917;
/// UnderlyingPaymentStreamReferenceLevelUnitOfMeasure(41918).
pub const UNDERLYING_PAYMENT_STREAM_REFERENCE_LEVEL_UNIT_OF_MEASURE: u32 = 41918;
/// UnderlyingPaymentStreamReferenceLevelEqualsZeroIndicator(41919).
pub const UNDERLYING_PAYMENT_STREAM_REFERENCE_LEVEL_EQUALS_ZERO_INDICATOR: u32 = 41919;
/// UnderlyingPaymentStreamRateSpreadCurrency(41920).
pub const UNDERLYING_PAYMENT_STREAM_RATE_SPREAD_CURRENCY: u32 = 41920;
/// UnderlyingPaymentStreamRateSpreadUnitOfMeasure(41921).
pub const UNDERLYING_PAYMENT_STREAM_RATE_SPREAD_UNIT_OF_MEASURE: u32 = 41921;
/// UnderlyingPaymentStreamRateConversionFactor(41922).
pub const UNDERLYING_PAYMENT_STREAM_RATE_CONVERSION_FACTOR: u32 = 41922;
/// UnderlyingPaymentStreamRateSpreadType(41923).
pub const UNDERLYING_PAYMENT_STREAM_RATE_SPREAD_TYPE: u32 = 41923;
/// UnderlyingPaymentStreamLastResetRate(41924).
pub const UNDERLYING_PAYMENT_STREAM_LAST_RESET_RATE: u32 = 41924;
/// UnderlyingPaymentStreamFinalRate(41925).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_RATE: u32 = 41925;
/// UnderlyingPaymentStreamCalculationLagPeriod(41926).
pub const UNDERLYING_PAYMENT_STREAM_CALCULATION_LAG_PERIOD: u32 = 41926;
/// UnderlyingPaymentStreamCalculationLagUnit(41927).
pub const UNDERLYING_PAYMENT_STREAM_CALCULATION_LAG_UNIT: u32 = 41927;
/// UnderlyingPaymentStreamFirstObservationDateOffsetPeriod(41928).
pub const UNDERLYING_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_OFFSET_PERIOD: u32 = 41928;
/// UnderlyingPaymentStreamFirstObservationDateOffsetUnit(41929).
pub const UNDERLYING_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_OFFSET_UNIT: u32 = 41929;
/// UnderlyingPaymentStreamPricingDayType(41930).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_DAY_TYPE: u32 = 41930;
/// UnderlyingPaymentStreamPricingDayDistribution(41931).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_DAY_DISTRIBUTION: u32 = 41931;
/// UnderlyingPaymentStreamPricingDayCount(41932).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_DAY_COUNT: u32 = 41932;
/// UnderlyingPaymentStreamPricingBusinessCalendar(41933).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_BUSINESS_CALENDAR: u32 = 41933;
/// UnderlyingPaymentStreamPricingBusinessDayConvention(41934).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_BUSINESS_DAY_CONVENTION: u32 = 41934;
/// LegStreamCommoditySettlTimeType(41935).
pub const LEG_STREAM_COMMODITY_SETTL_TIME_TYPE: u32 = 41935;
/// UnderlyingStreamCommoditySettlTimeType(41936).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_TIME_TYPE: u32 = 41936;
/// NoUnderlyingPaymentStreamPaymentDates(41937).
pub const NO_UNDERLYING_PAYMENT_STREAM_PAYMENT_DATES: u32 = 41937;
/// UnderlyingPaymentStreamPaymentDate(41938).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_DATE: u32 = 41938;
/// UnderlyingPaymentStreamPaymentDateType(41939).
pub const UNDERLYING_PAYMENT_STREAM_PAYMENT_DATE_TYPE: u32 = 41939;
/// UnderlyingPaymentStreamMasterAgreementPaymentDatesIndicator(41940).
pub const UNDERLYING_PAYMENT_STREAM_MASTER_AGREEMENT_PAYMENT_DATES_INDICATOR: u32 = 41940;
/// NoUnderlyingPaymentStreamPricingDates(41941).
pub const NO_UNDERLYING_PAYMENT_STREAM_PRICING_DATES: u32 = 41941;
/// UnderlyingPaymentStreamPricingDate(41942).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_DATE: u32 = 41942;
/// UnderlyingPaymentStreamPricingDateType(41943).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_DATE_TYPE: u32 = 41943;
/// NoUnderlyingPaymentStreamPricingDays(41944).
pub const NO_UNDERLYING_PAYMENT_STREAM_PRICING_DAYS: u32 = 41944;
/// UnderlyingPaymentStreamPricingDayOfWeek(41945).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_DAY_OF_WEEK: u32 = 41945;
/// UnderlyingPaymentStreamPricingDayNumber(41946).
pub const UNDERLYING_PAYMENT_STREAM_PRICING_DAY_NUMBER: u32 = 41946;
/// NoUnderlyingPricingDateBusinessCenters(41947).
pub const NO_UNDERLYING_PRICING_DATE_BUSINESS_CENTERS: u32 = 41947;
/// UnderlyingPricingDateBusinessCenter(41948).
pub const UNDERLYING_PRICING_DATE_BUSINESS_CENTER: u32 = 41948;
/// UnderlyingPricingDateUnadjusted(41949).
pub const UNDERLYING_PRICING_DATE_UNADJUSTED: u32 = 41949;
/// UnderlyingPricingDateBusinessDayConvention(41950).
pub const UNDERLYING_PRICING_DATE_BUSINESS_DAY_CONVENTION: u32 = 41950;
/// UnderlyingPricingDateAdjusted(41951).
pub const UNDERLYING_PRICING_DATE_ADJUSTED: u32 = 41951;
/// UnderlyingPricingTime(41952).
pub const UNDERLYING_PRICING_TIME: u32 = 41952;
/// UnderlyingPricingTimeBusinessCenter(41953).
pub const UNDERLYING_PRICING_TIME_BUSINESS_CENTER: u32 = 41953;
/// NoUnderlyingStreamCalculationPeriodDates(41954).
pub const NO_UNDERLYING_STREAM_CALCULATION_PERIOD_DATES: u32 = 41954;
/// UnderlyingStreamCalculationPeriodDate(41955).
pub const UNDERLYING_STREAM_CALCULATION_PERIOD_DATE: u32 = 41955;
/// UnderlyingStreamCalculationPeriodDateType(41956).
pub const UNDERLYING_STREAM_CALCULATION_PERIOD_DATE_TYPE: u32 = 41956;
/// UnderlyingStreamCalculationPeriodDatesXID(41957).
pub const UNDERLYING_STREAM_CALCULATION_PERIOD_DATES_X_ID: u32 = 41957;
/// UnderlyingStreamCalculationPeriodDatesXIDRef(41958).
pub const UNDERLYING_STREAM_CALCULATION_PERIOD_DATES_X_ID_REF: u32 = 41958;
/// UnderlyingStreamCalculationBalanceOfFirstPeriod(41959).
pub const UNDERLYING_STREAM_CALCULATION_BALANCE_OF_FIRST_PERIOD: u32 = 41959;
/// UnderlyingStreamCalculationCorrectionPeriod(41960).
pub const UNDERLYING_STREAM_CALCULATION_CORRECTION_PERIOD: u32 = 41960;
/// UnderlyingStreamCalculationCorrectionUnit(41961).
pub const UNDERLYING_STREAM_CALCULATION_CORRECTION_UNIT: u32 = 41961;
/// NoUnderlyingStreamCommoditySettlBusinessCenters(41962).
pub const NO_UNDERLYING_STREAM_COMMODITY_SETTL_BUSINESS_CENTERS: u32 = 41962;
/// UnderlyingStreamCommoditySettlBusinessCenter(41963).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_BUSINESS_CENTER: u32 = 41963;
/// UnderlyingStreamCommodityBase(41964).
pub const UNDERLYING_STREAM_COMMODITY_BASE: u32 = 41964;
/// UnderlyingStreamCommodityType(41965).
pub const UNDERLYING_STREAM_COMMODITY_TYPE: u32 = 41965;
/// UnderlyingStreamCommoditySecurityID(41966).
pub const UNDERLYING_STREAM_COMMODITY_SECURITY_ID: u32 = 41966;
/// UnderlyingStreamCommoditySecurityIDSource(41967).
pub const UNDERLYING_STREAM_COMMODITY_SECURITY_ID_SOURCE: u32 = 41967;
/// UnderlyingStreamCommodityDesc(41968).
pub const UNDERLYING_STREAM_COMMODITY_DESC: u32 = 41968;
/// EncodedUnderlyingStreamCommodityDescLen(41969).
pub const ENCODED_UNDERLYING_STREAM_COMMODITY_DESC_LEN: u32 = 41969;
/// EncodedUnderlyingStreamCommodityDesc(41970).
pub const ENCODED_UNDERLYING_STREAM_COMMODITY_DESC: u32 = 41970;
/// UnderlyingStreamCommodityUnitOfMeasure(41971).
pub const UNDERLYING_STREAM_COMMODITY_UNIT_OF_MEASURE: u32 = 41971;
/// UnderlyingStreamCommodityCurrency(41972).
pub const UNDERLYING_STREAM_COMMODITY_CURRENCY: u32 = 41972;
/// UnderlyingStreamCommodityExchange(41973).
pub const UNDERLYING_STREAM_COMMODITY_EXCHANGE: u32 = 41973;
/// UnderlyingStreamCommodityRateSource(41974).
pub const UNDERLYING_STREAM_COMMODITY_RATE_SOURCE: u32 = 41974;
/// UnderlyingStreamCommodityRateReferencePage(41975).
pub const UNDERLYING_STREAM_COMMODITY_RATE_REFERENCE_PAGE: u32 = 41975;
/// UnderlyingStreamCommodityRateReferencePageHeading(41976).
pub const UNDERLYING_STREAM_COMMODITY_RATE_REFERENCE_PAGE_HEADING: u32 = 41976;
/// UnderlyingStreamDataProvider(41977).
pub const UNDERLYING_STREAM_DATA_PROVIDER: u32 = 41977;
/// UnderlyingStreamCommodityPricingType(41978).
pub const UNDERLYING_STREAM_COMMODITY_PRICING_TYPE: u32 = 41978;
/// UnderlyingStreamCommodityNearbySettlDayPeriod(41979).
pub const UNDERLYING_STREAM_COMMODITY_NEARBY_SETTL_DAY_PERIOD: u32 = 41979;
/// UnderlyingStreamCommodityNearbySettlDayUnit(41980).
pub const UNDERLYING_STREAM_COMMODITY_NEARBY_SETTL_DAY_UNIT: u32 = 41980;
/// UnderlyingStreamCommoditySettlDateUnadjusted(41981).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_DATE_UNADJUSTED: u32 = 41981;
/// UnderlyingStreamCommoditySettlDateBusinessDayConvention(41982).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_DATE_BUSINESS_DAY_CONVENTION: u32 = 41982;
/// UnderlyingStreamCommoditySettlDateAdjusted(41983).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_DATE_ADJUSTED: u32 = 41983;
/// UnderlyingStreamCommoditySettlMonth(41984).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_MONTH: u32 = 41984;
/// UnderlyingStreamCommoditySettlDateRollPeriod(41985).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_DATE_ROLL_PERIOD: u32 = 41985;
/// UnderlyingStreamCommoditySettlDateRollUnit(41986).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_DATE_ROLL_UNIT: u32 = 41986;
/// UnderlyingStreamCommoditySettlDayType(41987).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_DAY_TYPE: u32 = 41987;
/// UnderlyingStreamCommodityXID(41988).
pub const UNDERLYING_STREAM_COMMODITY_X_ID: u32 = 41988;
/// UnderlyingStreamCommodityXIDRef(41989).
pub const UNDERLYING_STREAM_COMMODITY_X_ID_REF: u32 = 41989;
/// NoUnderlyingStreamCommodityAltIDs(41990).
pub const NO_UNDERLYING_STREAM_COMMODITY_ALT_IDS: u32 = 41990;
/// UnderlyingStreamCommodityAltID(41991).
pub const UNDERLYING_STREAM_COMMODITY_ALT_ID: u32 = 41991;
/// UnderlyingStreamCommodityAltIDSource(41992).
pub const UNDERLYING_STREAM_COMMODITY_ALT_ID_SOURCE: u32 = 41992;
/// NoUnderlyingStreamCommodityDataSources(41993).
pub const NO_UNDERLYING_STREAM_COMMODITY_DATA_SOURCES: u32 = 41993;
/// UnderlyingStreamCommodityDataSourceID(41994).
pub const UNDERLYING_STREAM_COMMODITY_DATA_SOURCE_ID: u32 = 41994;
/// UnderlyingStreamCommodityDataSourceIDType(41995).
pub const UNDERLYING_STREAM_COMMODITY_DATA_SOURCE_ID_TYPE: u32 = 41995;
/// NoUnderlyingStreamCommoditySettlDays(41996).
pub const NO_UNDERLYING_STREAM_COMMODITY_SETTL_DAYS: u32 = 41996;
/// UnderlyingStreamCommoditySettlDay(41997).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_DAY: u32 = 41997;
/// UnderlyingStreamCommoditySettlTotalHours(41998).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_TOTAL_HOURS: u32 = 41998;
/// NoUnderlyingStreamCommoditySettlTimes(41999).
pub const NO_UNDERLYING_STREAM_COMMODITY_SETTL_TIMES: u32 = 41999;
/// UnderlyingStreamCommoditySettlStart(42000).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_START: u32 = 42000;
/// UnderlyingStreamCommoditySettlEnd(42001).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_END: u32 = 42001;
/// NoUnderlyingStreamCommoditySettlPeriods(42002).
pub const NO_UNDERLYING_STREAM_COMMODITY_SETTL_PERIODS: u32 = 42002;
/// UnderlyingStreamCommoditySettlCountry(42003).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_COUNTRY: u32 = 42003;
/// UnderlyingStreamCommoditySettlTimeZone(42004).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_TIME_ZONE: u32 = 42004;
/// UnderlyingStreamCommoditySettlFlowType(42005).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_FLOW_TYPE: u32 = 42005;
/// UnderlyingStreamCommoditySettlPeriodNotional(42006).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_PERIOD_NOTIONAL: u32 = 42006;
/// UnderlyingStreamCommoditySettlPeriodNotionalUnitOfMeasure(42007).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_PERIOD_NOTIONAL_UNIT_OF_MEASURE: u32 = 42007;
/// UnderlyingStreamCommoditySettlPeriodFrequencyPeriod(42008).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_PERIOD_FREQUENCY_PERIOD: u32 = 42008;
/// UnderlyingStreamCommoditySettlPeriodFrequencyUnit(42009).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_PERIOD_FREQUENCY_UNIT: u32 = 42009;
/// UnderlyingStreamCommoditySettlPeriodPrice(42010).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_PERIOD_PRICE: u32 = 42010;
/// UnderlyingStreamCommoditySettlPeriodPriceUnitOfMeasure(42011).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_PERIOD_PRICE_UNIT_OF_MEASURE: u32 = 42011;
/// UnderlyingStreamCommoditySettlPeriodPriceCurrency(42012).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_PERIOD_PRICE_CURRENCY: u32 = 42012;
/// UnderlyingStreamCommoditySettlHolidaysProcessingInstruction(42013).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_HOLIDAYS_PROCESSING_INSTRUCTION: u32 = 42013;
/// UnderlyingStreamCommoditySettlPeriodXID(42014).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_PERIOD_X_ID: u32 = 42014;
/// UnderlyingStreamCommoditySettlPeriodXIDRef(42015).
pub const UNDERLYING_STREAM_COMMODITY_SETTL_PERIOD_X_ID_REF: u32 = 42015;
/// UnderlyingStreamXID(42016).
pub const UNDERLYING_STREAM_X_ID: u32 = 42016;
/// UnderlyingAdditionalTermBondIssuer(42017).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_ISSUER: u32 = 42017;
/// UnderlyingStreamNotionalXIDRef(42018).
pub const UNDERLYING_STREAM_NOTIONAL_X_ID_REF: u32 = 42018;
/// UnderlyingStreamNotionalFrequencyPeriod(42019).
pub const UNDERLYING_STREAM_NOTIONAL_FREQUENCY_PERIOD: u32 = 42019;
/// UnderlyingStreamNotionalFrequencyUnit(42020).
pub const UNDERLYING_STREAM_NOTIONAL_FREQUENCY_UNIT: u32 = 42020;
/// UnderlyingStreamNotionalCommodityFrequency(42021).
pub const UNDERLYING_STREAM_NOTIONAL_COMMODITY_FREQUENCY: u32 = 42021;
/// UnderlyingStreamNotionalUnitOfMeasure(42022).
pub const UNDERLYING_STREAM_NOTIONAL_UNIT_OF_MEASURE: u32 = 42022;
/// UnderlyingStreamTotalNotional(42023).
pub const UNDERLYING_STREAM_TOTAL_NOTIONAL: u32 = 42023;
/// UnderlyingStreamTotalNotionalUnitOfMeasure(42024).
pub const UNDERLYING_STREAM_TOTAL_NOTIONAL_UNIT_OF_MEASURE: u32 = 42024;
/// EncodedUnderlyingAdditionalTermBondIssuerLen(42025).
pub const ENCODED_UNDERLYING_ADDITIONAL_TERM_BOND_ISSUER_LEN: u32 = 42025;
/// EncodedUnderlyingAdditionalTermBondIssuer(42026).
pub const ENCODED_UNDERLYING_ADDITIONAL_TERM_BOND_ISSUER: u32 = 42026;
/// UnderlyingAdditionalTermBondSeniority(42027).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_SENIORITY: u32 = 42027;
/// UnderlyingAdditionalTermBondCouponType(42028).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_COUPON_TYPE: u32 = 42028;
/// UnderlyingAdditionalTermBondCouponRate(42029).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_COUPON_RATE: u32 = 42029;
/// UnderlyingAdditionalTermBondMaturityDate(42030).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_MATURITY_DATE: u32 = 42030;
/// UnderlyingAdditionalTermBondParValue(42031).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_PAR_VALUE: u32 = 42031;
/// UnderlyingAdditionalTermBondCurrentTotalIssuedAmount(42032).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_CURRENT_TOTAL_ISSUED_AMOUNT: u32 = 42032;
/// UnderlyingAdditionalTermBondCouponFrequencyPeriod(42033).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_COUPON_FREQUENCY_PERIOD: u32 = 42033;
/// UnderlyingAdditionalTermBondCouponFrequencyUnit(42034).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_COUPON_FREQUENCY_UNIT: u32 = 42034;
/// UnderlyingAdditionalTermBondDayCount(42035).
pub const UNDERLYING_ADDITIONAL_TERM_BOND_DAY_COUNT: u32 = 42035;
/// NoUnderlyingAdditionalTerms(42036).
pub const NO_UNDERLYING_ADDITIONAL_TERMS: u32 = 42036;
/// UnderlyingAdditionalTermConditionPrecedentBondIndicator(42037).
pub const UNDERLYING_ADDITIONAL_TERM_CONDITION_PRECEDENT_BOND_INDICATOR: u32 = 42037;
/// UnderlyingAdditionalTermDiscrepancyClauseIndicator(42038).
pub const UNDERLYING_ADDITIONAL_TERM_DISCREPANCY_CLAUSE_INDICATOR: u32 = 42038;
/// NoUnderlyingCashSettlDealers(42039).
pub const NO_UNDERLYING_CASH_SETTL_DEALERS: u32 = 42039;
/// UnderlyingCashSettlDealer(42040).
pub const UNDERLYING_CASH_SETTL_DEALER: u32 = 42040;
/// NoUnderlyingCashSettlTerms(42041).
pub const NO_UNDERLYING_CASH_SETTL_TERMS: u32 = 42041;
/// UnderlyingCashSettlCurrency(42042).
pub const UNDERLYING_CASH_SETTL_CURRENCY: u32 = 42042;
/// UnderlyingCashSettlValuationFirstBusinessDayOffset(42043).
pub const UNDERLYING_CASH_SETTL_VALUATION_FIRST_BUSINESS_DAY_OFFSET: u32 = 42043;
/// UnderlyingCashSettlValuationSubsequentBusinessDaysOffset(42044).
pub const UNDERLYING_CASH_SETTL_VALUATION_SUBSEQUENT_BUSINESS_DAYS_OFFSET: u32 = 42044;
/// UnderlyingCashSettlNumOfValuationDates(42045).
pub const UNDERLYING_CASH_SETTL_NUM_OF_VALUATION_DATES: u32 = 42045;
/// UnderlyingCashSettlValuationTime(42046).
pub const UNDERLYING_CASH_SETTL_VALUATION_TIME: u32 = 42046;
/// UnderlyingCashSettlBusinessCenter(42047).
pub const UNDERLYING_CASH_SETTL_BUSINESS_CENTER: u32 = 42047;
/// UnderlyingCashSettlQuoteMethod(42048).
pub const UNDERLYING_CASH_SETTL_QUOTE_METHOD: u32 = 42048;
/// UnderlyingCashSettlQuoteAmount(42049).
pub const UNDERLYING_CASH_SETTL_QUOTE_AMOUNT: u32 = 42049;
/// UnderlyingCashSettlQuoteCurrency(42050).
pub const UNDERLYING_CASH_SETTL_QUOTE_CURRENCY: u32 = 42050;
/// UnderlyingCashSettlMinimumQuoteAmount(42051).
pub const UNDERLYING_CASH_SETTL_MINIMUM_QUOTE_AMOUNT: u32 = 42051;
/// UnderlyingCashSettlMinimumQuoteCurrency(42052).
pub const UNDERLYING_CASH_SETTL_MINIMUM_QUOTE_CURRENCY: u32 = 42052;
/// UnderlyingCashSettlBusinessDays(42053).
pub const UNDERLYING_CASH_SETTL_BUSINESS_DAYS: u32 = 42053;
/// UnderlyingCashSettlAmount(42054).
pub const UNDERLYING_CASH_SETTL_AMOUNT: u32 = 42054;
/// UnderlyingCashSettlRecoveryFactor(42055).
pub const UNDERLYING_CASH_SETTL_RECOVERY_FACTOR: u32 = 42055;
/// UnderlyingCashSettlFixedTermIndicator(42056).
pub const UNDERLYING_CASH_SETTL_FIXED_TERM_INDICATOR: u32 = 42056;
/// UnderlyingCashSettlAccruedInterestIndicator(42057).
pub const UNDERLYING_CASH_SETTL_ACCRUED_INTEREST_INDICATOR: u32 = 42057;
/// UnderlyingCashSettlValuationMethod(42058).
pub const UNDERLYING_CASH_SETTL_VALUATION_METHOD: u32 = 42058;
/// UnderlyingCashSettlTermXID(42059).
pub const UNDERLYING_CASH_SETTL_TERM_X_ID: u32 = 42059;
/// NoUnderlyingPhysicalSettlTerms(42060).
pub const NO_UNDERLYING_PHYSICAL_SETTL_TERMS: u32 = 42060;
/// UnderlyingPhysicalSettlCurrency(42061).
pub const UNDERLYING_PHYSICAL_SETTL_CURRENCY: u32 = 42061;
/// UnderlyingPhysicalSettlBusinessDays(42062).
pub const UNDERLYING_PHYSICAL_SETTL_BUSINESS_DAYS: u32 = 42062;
/// UnderlyingPhysicalSettlMaximumBusinessDays(42063).
pub const UNDERLYING_PHYSICAL_SETTL_MAXIMUM_BUSINESS_DAYS: u32 = 42063;
/// UnderlyingPhysicalSettlTermXID(42064).
pub const UNDERLYING_PHYSICAL_SETTL_TERM_X_ID: u32 = 42064;
/// NoUnderlyingPhysicalSettlDeliverableObligations(42065).
pub const NO_UNDERLYING_PHYSICAL_SETTL_DELIVERABLE_OBLIGATIONS: u32 = 42065;
/// UnderlyingPhysicalSettlDeliverableObligationType(42066).
pub const UNDERLYING_PHYSICAL_SETTL_DELIVERABLE_OBLIGATION_TYPE: u32 = 42066;
/// UnderlyingPhysicalSettlDeliverableObligationValue(42067).
pub const UNDERLYING_PHYSICAL_SETTL_DELIVERABLE_OBLIGATION_VALUE: u32 = 42067;
/// NoUnderlyingProtectionTerms(42068).
pub const NO_UNDERLYING_PROTECTION_TERMS: u32 = 42068;
/// UnderlyingProtectionTermNotional(42069).
pub const UNDERLYING_PROTECTION_TERM_NOTIONAL: u32 = 42069;
/// UnderlyingProtectionTermCurrency(42070).
pub const UNDERLYING_PROTECTION_TERM_CURRENCY: u32 = 42070;
/// UnderlyingProtectionTermSellerNotifies(42071).
pub const UNDERLYING_PROTECTION_TERM_SELLER_NOTIFIES: u32 = 42071;
/// UnderlyingProtectionTermBuyerNotifies(42072).
pub const UNDERLYING_PROTECTION_TERM_BUYER_NOTIFIES: u32 = 42072;
/// UnderlyingProtectionTermEventBusinessCenter(42073).
pub const UNDERLYING_PROTECTION_TERM_EVENT_BUSINESS_CENTER: u32 = 42073;
/// UnderlyingProtectionTermStandardSources(42074).
pub const UNDERLYING_PROTECTION_TERM_STANDARD_SOURCES: u32 = 42074;
/// UnderlyingProtectionTermEventMinimumSources(42075).
pub const UNDERLYING_PROTECTION_TERM_EVENT_MINIMUM_SOURCES: u32 = 42075;
/// UnderlyingProtectionTermXID(42076).
pub const UNDERLYING_PROTECTION_TERM_X_ID: u32 = 42076;
/// NoUnderlyingProtectionTermEvents(42077).
pub const NO_UNDERLYING_PROTECTION_TERM_EVENTS: u32 = 42077;
/// UnderlyingProtectionTermEventType(42078).
pub const UNDERLYING_PROTECTION_TERM_EVENT_TYPE: u32 = 42078;
/// UnderlyingProtectionTermEventValue(42079).
pub const UNDERLYING_PROTECTION_TERM_EVENT_VALUE: u32 = 42079;
/// UnderlyingProtectionTermEventCurrency(42080).
pub const UNDERLYING_PROTECTION_TERM_EVENT_CURRENCY: u32 = 42080;
/// UnderlyingProtectionTermEventPeriod(42081).
pub const UNDERLYING_PROTECTION_TERM_EVENT_PERIOD: u32 = 42081;
/// UnderlyingProtectionTermEventUnit(42082).
pub const UNDERLYING_PROTECTION_TERM_EVENT_UNIT: u32 = 42082;
/// UnderlyingProtectionTermEventDayType(42083).
pub const UNDERLYING_PROTECTION_TERM_EVENT_DAY_TYPE: u32 = 42083;
/// UnderlyingProtectionTermEventRateSource(42084).
pub const UNDERLYING_PROTECTION_TERM_EVENT_RATE_SOURCE: u32 = 42084;
/// NoUnderlyingProtectionTermEventQualifiers(42085).
pub const NO_UNDERLYING_PROTECTION_TERM_EVENT_QUALIFIERS: u32 = 42085;
/// UnderlyingProtectionTermEventQualifier(42086).
pub const UNDERLYING_PROTECTION_TERM_EVENT_QUALIFIER: u32 = 42086;
/// NoUnderlyingProtectionTermObligations(42087).
pub const NO_UNDERLYING_PROTECTION_TERM_OBLIGATIONS: u32 = 42087;
/// UnderlyingProtectionTermObligationType(42088).
pub const UNDERLYING_PROTECTION_TERM_OBLIGATION_TYPE: u32 = 42088;
/// UnderlyingProtectionTermObligationValue(42089).
pub const UNDERLYING_PROTECTION_TERM_OBLIGATION_VALUE: u32 = 42089;
/// NoUnderlyingProtectionTermEventNewsSources(42090).
pub const NO_UNDERLYING_PROTECTION_TERM_EVENT_NEWS_SOURCES: u32 = 42090;
/// UnderlyingProtectionTermEventNewsSource(42091).
pub const UNDERLYING_PROTECTION_TERM_EVENT_NEWS_SOURCE: u32 = 42091;
/// UnderlyingProvisionCashSettlPaymentDateBusinessDayConvention(42092).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 42092;
/// UnderlyingProvisionCashSettlPaymentDateRelativeTo(42093).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_RELATIVE_TO: u32 = 42093;
/// UnderlyingProvisionCashSettlPaymentDateOffsetPeriod(42094).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_OFFSET_PERIOD: u32 = 42094;
/// UnderlyingProvisionCashSettlPaymentDateOffsetUnit(42095).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_OFFSET_UNIT: u32 = 42095;
/// UnderlyingProvisionCashSettlPaymentDateOffsetDayType(42096).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42096;
/// UnderlyingProvisionCashSettlPaymentDateRangeFirst(42097).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_RANGE_FIRST: u32 = 42097;
/// UnderlyingProvisionCashSettlPaymentDateRangeLast(42098).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_RANGE_LAST: u32 = 42098;
/// NoUnderlyingProvisionCashSettlPaymentDates(42099).
pub const NO_UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATES: u32 = 42099;
/// UnderlyingProvisionCashSettlPaymentDate(42100).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE: u32 = 42100;
/// UnderlyingProvisionCashSettlPaymentDateType(42101).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_TYPE: u32 = 42101;
/// UnderlyingProvisionCashSettlQuoteSource(42102).
pub const UNDERLYING_PROVISION_CASH_SETTL_QUOTE_SOURCE: u32 = 42102;
/// UnderlyingProvisionCashSettlQuoteReferencePage(42103).
pub const UNDERLYING_PROVISION_CASH_SETTL_QUOTE_REFERENCE_PAGE: u32 = 42103;
/// UnderlyingProvisionCashSettlValueTime(42104).
pub const UNDERLYING_PROVISION_CASH_SETTL_VALUE_TIME: u32 = 42104;
/// UnderlyingProvisionCashSettlValueTimeBusinessCenter(42105).
pub const UNDERLYING_PROVISION_CASH_SETTL_VALUE_TIME_BUSINESS_CENTER: u32 = 42105;
/// UnderlyingProvisionCashSettlValueDateBusinessDayConvention(42106).
pub const UNDERLYING_PROVISION_CASH_SETTL_VALUE_DATE_BUSINESS_DAY_CONVENTION: u32 = 42106;
/// UnderlyingProvisionCashSettlValueDateRelativeTo(42107).
pub const UNDERLYING_PROVISION_CASH_SETTL_VALUE_DATE_RELATIVE_TO: u32 = 42107;
/// UnderlyingProvisionCashSettlValueDateOffsetPeriod(42108).
pub const UNDERLYING_PROVISION_CASH_SETTL_VALUE_DATE_OFFSET_PERIOD: u32 = 42108;
/// UnderlyingProvisionCashSettlValueDateOffsetUnit(42109).
pub const UNDERLYING_PROVISION_CASH_SETTL_VALUE_DATE_OFFSET_UNIT: u32 = 42109;
/// UnderlyingProvisionCashSettlValueDateOffsetDayType(42110).
pub const UNDERLYING_PROVISION_CASH_SETTL_VALUE_DATE_OFFSET_DAY_TYPE: u32 = 42110;
/// UnderlyingProvisionCashSettlValueDateAdjusted(42111).
pub const UNDERLYING_PROVISION_CASH_SETTL_VALUE_DATE_ADJUSTED: u32 = 42111;
/// NoUnderlyingProvisionOptionExerciseFixedDates(42112).
pub const NO_UNDERLYING_PROVISION_OPTION_EXERCISE_FIXED_DATES: u32 = 42112;
/// UnderlyingProvisionOptionExerciseFixedDate(42113).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_FIXED_DATE: u32 = 42113;
/// UnderlyingProvisionOptionExerciseFixedDateType(42114).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_FIXED_DATE_TYPE: u32 = 42114;
/// UnderlyingProvisionOptionExerciseBusinessDayConvention(42115).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_BUSINESS_DAY_CONVENTION: u32 = 42115;
/// UnderlyingProvisionOptionExerciseEarliestDateOffsetPeriod(42116).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_PERIOD: u32 = 42116;
/// UnderlyingProvisionOptionExerciseEarliestDateOffsetUnit(42117).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_EARLIEST_DATE_OFFSET_UNIT: u32 = 42117;
/// UnderlyingProvisionOptionExerciseFrequencyPeriod(42118).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_FREQUENCY_PERIOD: u32 = 42118;
/// UnderlyingProvisionOptionExerciseFrequencyUnit(42119).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_FREQUENCY_UNIT: u32 = 42119;
/// UnderlyingProvisionOptionExerciseStartDateUnadjusted(42120).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_START_DATE_UNADJUSTED: u32 = 42120;
/// UnderlyingProvisionOptionExerciseStartDateRelativeTo(42121).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_START_DATE_RELATIVE_TO: u32 = 42121;
/// UnderlyingProvisionOptionExerciseStartDateOffsetPeriod(42122).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_START_DATE_OFFSET_PERIOD: u32 = 42122;
/// UnderlyingProvisionOptionExerciseStartDateOffsetUnit(42123).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_START_DATE_OFFSET_UNIT: u32 = 42123;
/// UnderlyingProvisionOptionExerciseStartDateOffsetDayType(42124).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_START_DATE_OFFSET_DAY_TYPE: u32 = 42124;
/// UnderlyingProvisionOptionExerciseStartDateAdjusted(42125).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_START_DATE_ADJUSTED: u32 = 42125;
/// UnderlyingProvisionOptionExercisePeriodSkip(42126).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_PERIOD_SKIP: u32 = 42126;
/// UnderlyingProvisionOptionExerciseBoundsFirstDateUnadjusted(42127).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_BOUNDS_FIRST_DATE_UNADJUSTED: u32 = 42127;
/// UnderlyingProvisionOptionExerciseBoundsLastDateUnadjusted(42128).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_BOUNDS_LAST_DATE_UNADJUSTED: u32 = 42128;
/// UnderlyingProvisionOptionExerciseEarliestTime(42129).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_EARLIEST_TIME: u32 = 42129;
/// UnderlyingProvisionOptionExerciseEarliestTimeBusinessCenter(42130).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_EARLIEST_TIME_BUSINESS_CENTER: u32 = 42130;
/// UnderlyingProvisionOptionExerciseLatestTime(42131).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_LATEST_TIME: u32 = 42131;
/// UnderlyingProvisionOptionExerciseLatestTimeBusinessCenter(42132).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_LATEST_TIME_BUSINESS_CENTER: u32 = 42132;
/// UnderlyingProvisionOptionExpirationDateUnadjusted(42133).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_DATE_UNADJUSTED: u32 = 42133;
/// UnderlyingProvisionOptionExpirationDateBusinessDayConvention(42134).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 42134;
/// UnderlyingProvisionOptionExpirationDateRelativeTo(42135).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_DATE_RELATIVE_TO: u32 = 42135;
/// UnderlyingProvisionOptionExpirationDateOffsetPeriod(42136).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_DATE_OFFSET_PERIOD: u32 = 42136;
/// UnderlyingProvisionOptionExpirationDateOffsetUnit(42137).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_DATE_OFFSET_UNIT: u32 = 42137;
/// UnderlyingProvisionOptionExpirationDateOffsetDayType(42138).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_DATE_OFFSET_DAY_TYPE: u32 = 42138;
/// UnderlyingProvisionOptionExpirationDateAdjusted(42139).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_DATE_ADJUSTED: u32 = 42139;
/// UnderlyingProvisionOptionExpirationTime(42140).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_TIME: u32 = 42140;
/// UnderlyingProvisionOptionExpirationTimeBusinessCenter(42141).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_TIME_BUSINESS_CENTER: u32 = 42141;
/// UnderlyingProvisionOptionRelevantUnderlyingDateUnadjusted(42142).
pub const UNDERLYING_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_UNADJUSTED: u32 = 42142;
/// UnderlyingProvisionOptionRelevantUnderlyingDateBizDayConvention(42143).
pub const UNDERLYING_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_BIZ_DAY_CONVENTION: u32 = 42143;
/// UnderlyingProvisionOptionRelevantUnderlyingDateRelativeTo(42144).
pub const UNDERLYING_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_RELATIVE_TO: u32 = 42144;
/// UnderlyingProvisionOptionRelevantUnderlyingDateOffsetPeriod(42145).
pub const UNDERLYING_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_OFFSET_PERIOD: u32 = 42145;
/// UnderlyingProvisionOptionRelevantUnderlyingDateOffsetUnit(42146).
pub const UNDERLYING_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_OFFSET_UNIT: u32 = 42146;
/// UnderlyingProvisionOptionRelevantUnderlyingDateOffsetDayType(42147).
pub const UNDERLYING_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_OFFSET_DAY_TYPE: u32 = 42147;
/// UnderlyingProvisionOptionRelevantUnderlyingDateAdjusted(42148).
pub const UNDERLYING_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_ADJUSTED: u32 = 42148;
/// NoUnderlyingProvisions(42149).
pub const NO_UNDERLYING_PROVISIONS: u32 = 42149;
/// UnderlyingProvisionType(42150).
pub const UNDERLYING_PROVISION_TYPE: u32 = 42150;
/// UnderlyingProvisionDateUnadjusted(42151).
pub const UNDERLYING_PROVISION_DATE_UNADJUSTED: u32 = 42151;
/// UnderlyingProvisionDateBusinessDayConvention(42152).
pub const UNDERLYING_PROVISION_DATE_BUSINESS_DAY_CONVENTION: u32 = 42152;
/// UnderlyingProvisionDateAdjusted(42153).
pub const UNDERLYING_PROVISION_DATE_ADJUSTED: u32 = 42153;
/// UnderlyingProvisionDateTenorPeriod(42154).
pub const UNDERLYING_PROVISION_DATE_TENOR_PERIOD: u32 = 42154;
/// UnderlyingProvisionDateTenorUnit(42155).
pub const UNDERLYING_PROVISION_DATE_TENOR_UNIT: u32 = 42155;
/// UnderlyingProvisionCalculationAgent(42156).
pub const UNDERLYING_PROVISION_CALCULATION_AGENT: u32 = 42156;
/// UnderlyingProvisionOptionSinglePartyBuyerSide(42157).
pub const UNDERLYING_PROVISION_OPTION_SINGLE_PARTY_BUYER_SIDE: u32 = 42157;
/// UnderlyingProvisionOptionSinglePartySellerSide(42158).
pub const UNDERLYING_PROVISION_OPTION_SINGLE_PARTY_SELLER_SIDE: u32 = 42158;
/// UnderlyingProvisionOptionExerciseStyle(42159).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_STYLE: u32 = 42159;
/// UnderlyingProvisionOptionExerciseMultipleNotional(42160).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_MULTIPLE_NOTIONAL: u32 = 42160;
/// UnderlyingProvisionOptionExerciseMinimumNotional(42161).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_MINIMUM_NOTIONAL: u32 = 42161;
/// UnderlyingProvisionOptionExerciseMaximumNotional(42162).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_MAXIMUM_NOTIONAL: u32 = 42162;
/// UnderlyingProvisionOptionMinimumNumber(42163).
pub const UNDERLYING_PROVISION_OPTION_MINIMUM_NUMBER: u32 = 42163;
/// UnderlyingProvisionOptionMaximumNumber(42164).
pub const UNDERLYING_PROVISION_OPTION_MAXIMUM_NUMBER: u32 = 42164;
/// UnderlyingProvisionOptionExerciseConfirmation(42165).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_CONFIRMATION: u32 = 42165;
/// UnderlyingProvisionCashSettlMethod(42166).
pub const UNDERLYING_PROVISION_CASH_SETTL_METHOD: u32 = 42166;
/// UnderlyingProvisionCashSettlCurrency(42167).
pub const UNDERLYING_PROVISION_CASH_SETTL_CURRENCY: u32 = 42167;
/// UnderlyingProvisionCashSettlCurrency2(42168).
pub const UNDERLYING_PROVISION_CASH_SETTL_CURRENCY2: u32 = 42168;
/// UnderlyingProvisionCashSettlQuoteType(42169).
pub const UNDERLYING_PROVISION_CASH_SETTL_QUOTE_TYPE: u32 = 42169;
/// UnderlyingProvisionText(42170).
pub const UNDERLYING_PROVISION_TEXT: u32 = 42170;
/// EncodedUnderlyingProvisionTextLen(42171).
pub const ENCODED_UNDERLYING_PROVISION_TEXT_LEN: u32 = 42171;
/// EncodedUnderlyingProvisionText(42172).
pub const ENCODED_UNDERLYING_PROVISION_TEXT: u32 = 42172;
/// NoUnderlyingProvisionPartyIDs(42173).
pub const NO_UNDERLYING_PROVISION_PARTY_IDS: u32 = 42173;
/// UnderlyingProvisionPartyID(42174).
pub const UNDERLYING_PROVISION_PARTY_ID: u32 = 42174;
/// UnderlyingProvisionPartyIDSource(42175).
pub const UNDERLYING_PROVISION_PARTY_ID_SOURCE: u32 = 42175;
/// UnderlyingProvisionPartyRole(42176).
pub const UNDERLYING_PROVISION_PARTY_ROLE: u32 = 42176;
/// NoUnderlyingProvisionPartySubIDs(42177).
pub const NO_UNDERLYING_PROVISION_PARTY_SUB_IDS: u32 = 42177;
/// UnderlyingProvisionPartySubID(42178).
pub const UNDERLYING_PROVISION_PARTY_SUB_ID: u32 = 42178;
/// UnderlyingProvisionPartySubIDType(42179).
pub const UNDERLYING_PROVISION_PARTY_SUB_ID_TYPE: u32 = 42179;
/// NoUnderlyingProvisionCashSettlPaymentDateBusinessCenters(42180).
pub const NO_UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_BUSINESS_CENTERS: u32 = 42180;
/// UnderlyingProvisionCashSettlPaymentDateBusinessCenter(42181).
pub const UNDERLYING_PROVISION_CASH_SETTL_PAYMENT_DATE_BUSINESS_CENTER: u32 = 42181;
/// NoUnderlyingProvisionCashSettlValueDateBusinessCenters(42182).
pub const NO_UNDERLYING_PROVISION_CASH_SETTL_VALUE_DATE_BUSINESS_CENTERS: u32 = 42182;
/// UnderlyingProvisionCashSettlValueDateBusinessCenter(42183).
pub const UNDERLYING_PROVISION_CASH_SETTL_VALUE_DATE_BUSINESS_CENTER: u32 = 42183;
/// NoUnderlyingProvisionOptionExerciseBusinessCenters(42184).
pub const NO_UNDERLYING_PROVISION_OPTION_EXERCISE_BUSINESS_CENTERS: u32 = 42184;
/// UnderlyingProvisionOptionExerciseBusinessCenter(42185).
pub const UNDERLYING_PROVISION_OPTION_EXERCISE_BUSINESS_CENTER: u32 = 42185;
/// NoUnderlyingProvisionOptionExpirationDateBusinessCenters(42186).
pub const NO_UNDERLYING_PROVISION_OPTION_EXPIRATION_DATE_BUSINESS_CENTERS: u32 = 42186;
/// UnderlyingProvisionOptionExpirationDateBusinessCenter(42187).
pub const UNDERLYING_PROVISION_OPTION_EXPIRATION_DATE_BUSINESS_CENTER: u32 = 42187;
/// NoUnderlyingProvisionOptionRelevantUnderlyingDateBusinessCenters(42188).
pub const NO_UNDERLYING_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_BUSINESS_CENTERS: u32 = 42188;
/// UnderlyingProvisionOptionRelevantUnderlyingDateBusinessCenter(42189).
pub const UNDERLYING_PROVISION_OPTION_RELEVANT_UNDERLYING_DATE_BUSINESS_CENTER: u32 = 42189;
/// NoUnderlyingProvisionDateBusinessCenters(42190).
pub const NO_UNDERLYING_PROVISION_DATE_BUSINESS_CENTERS: u32 = 42190;
/// UnderlyingProvisionDateBusinessCenter(42191).
pub const UNDERLYING_PROVISION_DATE_BUSINESS_CENTER: u32 = 42191;
/// DeliveryStreamDeliveryPointSource(42192).
pub const DELIVERY_STREAM_DELIVERY_POINT_SOURCE: u32 = 42192;
/// DeliveryStreamDeliveryPointDesc(42193).
pub const DELIVERY_STREAM_DELIVERY_POINT_DESC: u32 = 42193;
/// LegDeliveryStreamDeliveryPointSource(42194).
pub const LEG_DELIVERY_STREAM_DELIVERY_POINT_SOURCE: u32 = 42194;
/// LegDeliveryStreamDeliveryPointDesc(42195).
pub const LEG_DELIVERY_STREAM_DELIVERY_POINT_DESC: u32 = 42195;
/// UnderlyingDeliveryStreamDeliveryPointSource(42196).
pub const UNDERLYING_DELIVERY_STREAM_DELIVERY_POINT_SOURCE: u32 = 42196;
/// UnderlyingDeliveryStreamDeliveryPointDesc(42197).
pub const UNDERLYING_DELIVERY_STREAM_DELIVERY_POINT_DESC: u32 = 42197;
/// NoLegContractualDefinitions(42198).
pub const NO_LEG_CONTRACTUAL_DEFINITIONS: u32 = 42198;
/// LegContractualDefinition(42199).
pub const LEG_CONTRACTUAL_DEFINITION: u32 = 42199;
/// NoLegFinancingTermSupplements(42200).
pub const NO_LEG_FINANCING_TERM_SUPPLEMENTS: u32 = 42200;
/// LegFinancingTermSupplementDesc(42201).
pub const LEG_FINANCING_TERM_SUPPLEMENT_DESC: u32 = 42201;
/// LegFinancingTermSupplementDate(42202).
pub const LEG_FINANCING_TERM_SUPPLEMENT_DATE: u32 = 42202;
/// NoLegContractualMatrices(42203).
pub const NO_LEG_CONTRACTUAL_MATRICES: u32 = 42203;
/// LegContractualMatrixSource(42204).
pub const LEG_CONTRACTUAL_MATRIX_SOURCE: u32 = 42204;
/// LegContractualMatrixDate(42205).
pub const LEG_CONTRACTUAL_MATRIX_DATE: u32 = 42205;
/// LegContractualMatrixTerm(42206).
pub const LEG_CONTRACTUAL_MATRIX_TERM: u32 = 42206;
/// CashSettlDateUnadjusted(42207).
pub const CASH_SETTL_DATE_UNADJUSTED: u32 = 42207;
/// CashSettlDateBusinessDayConvention(42208).
pub const CASH_SETTL_DATE_BUSINESS_DAY_CONVENTION: u32 = 42208;
/// CashSettlDateRelativeTo(42209).
pub const CASH_SETTL_DATE_RELATIVE_TO: u32 = 42209;
/// CashSettlDateOffsetPeriod(42210).
pub const CASH_SETTL_DATE_OFFSET_PERIOD: u32 = 42210;
/// CashSettlDateOffsetUnit(42211).
pub const CASH_SETTL_DATE_OFFSET_UNIT: u32 = 42211;
/// CashSettlDateOffsetDayType(42212).
pub const CASH_SETTL_DATE_OFFSET_DAY_TYPE: u32 = 42212;
/// CashSettlDateAdjusted(42213).
pub const CASH_SETTL_DATE_ADJUSTED: u32 = 42213;
/// NoCashSettlDateBusinessCenters(42214).
pub const NO_CASH_SETTL_DATE_BUSINESS_CENTERS: u32 = 42214;
/// CashSettlDateBusinessCenter(42215).
pub const CASH_SETTL_DATE_BUSINESS_CENTER: u32 = 42215;
/// CashSettlPriceSource(42216).
pub const CASH_SETTL_PRICE_SOURCE: u32 = 42216;
/// CashSettlPriceDefault(42217).
pub const CASH_SETTL_PRICE_DEFAULT: u32 = 42217;
/// DividendFloatingRateIndex(42218).
pub const DIVIDEND_FLOATING_RATE_INDEX: u32 = 42218;
/// DividendFloatingRateIndexCurvePeriod(42219).
pub const DIVIDEND_FLOATING_RATE_INDEX_CURVE_PERIOD: u32 = 42219;
/// DividendFloatingRateIndexCurveUnit(42220).
pub const DIVIDEND_FLOATING_RATE_INDEX_CURVE_UNIT: u32 = 42220;
/// DividendFloatingRateMultiplier(42221).
pub const DIVIDEND_FLOATING_RATE_MULTIPLIER: u32 = 42221;
/// DividendFloatingRateSpread(42222).
pub const DIVIDEND_FLOATING_RATE_SPREAD: u32 = 42222;
/// DividendFloatingRateSpreadPositionType(42223).
pub const DIVIDEND_FLOATING_RATE_SPREAD_POSITION_TYPE: u32 = 42223;
/// DividendFloatingRateTreatment(42224).
pub const DIVIDEND_FLOATING_RATE_TREATMENT: u32 = 42224;
/// DividendCapRate(42225).
pub const DIVIDEND_CAP_RATE: u32 = 42225;
/// DividendCapRateBuySide(42226).
pub const DIVIDEND_CAP_RATE_BUY_SIDE: u32 = 42226;
/// DividendCapRateSellSide(42227).
pub const DIVIDEND_CAP_RATE_SELL_SIDE: u32 = 42227;
/// DividendFloorRate(42228).
pub const DIVIDEND_FLOOR_RATE: u32 = 42228;
/// DividendFloorRateBuySide(42229).
pub const DIVIDEND_FLOOR_RATE_BUY_SIDE: u32 = 42229;
/// DividendFloorRateSellSide(42230).
pub const DIVIDEND_FLOOR_RATE_SELL_SIDE: u32 = 42230;
/// DividendInitialRate(42231).
pub const DIVIDEND_INITIAL_RATE: u32 = 42231;
/// DividendFinalRateRoundingDirection(42232).
pub const DIVIDEND_FINAL_RATE_ROUNDING_DIRECTION: u32 = 42232;
/// DividendFinalRatePrecision(42233).
pub const DIVIDEND_FINAL_RATE_PRECISION: u32 = 42233;
/// DividendAveragingMethod(42234).
pub const DIVIDEND_AVERAGING_METHOD: u32 = 42234;
/// DividendNegativeRateTreatment(42235).
pub const DIVIDEND_NEGATIVE_RATE_TREATMENT: u32 = 42235;
/// NoDividendAccrualPaymentDateBusinessCenters(42236).
pub const NO_DIVIDEND_ACCRUAL_PAYMENT_DATE_BUSINESS_CENTERS: u32 = 42236;
/// DividendAccrualPaymentDateBusinessCenter(42237).
pub const DIVIDEND_ACCRUAL_PAYMENT_DATE_BUSINESS_CENTER: u32 = 42237;
/// DividendAccrualPaymentDateRelativeTo(42238).
pub const DIVIDEND_ACCRUAL_PAYMENT_DATE_RELATIVE_TO: u32 = 42238;
/// DividendAccrualPaymentDateOffsetPeriod(42239).
pub const DIVIDEND_ACCRUAL_PAYMENT_DATE_OFFSET_PERIOD: u32 = 42239;
/// DividendAccrualPaymentDateOffsetUnit(42240).
pub const DIVIDEND_ACCRUAL_PAYMENT_DATE_OFFSET_UNIT: u32 = 42240;
/// DividendAccrualPaymentDateOffsetDayType(42241).
pub const DIVIDEND_ACCRUAL_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42241;
/// DividendAccrualPaymentDateUnadjusted(42242).
pub const DIVIDEND_ACCRUAL_PAYMENT_DATE_UNADJUSTED: u32 = 42242;
/// DividendAccrualPaymeentDateBusinessDayConvention(42243).
pub const DIVIDEND_ACCRUAL_PAYMEENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 42243;
/// DividendAccrualPaymentDateAdjusted(42244).
pub const DIVIDEND_ACCRUAL_PAYMENT_DATE_ADJUSTED: u32 = 42244;
/// DividendReinvestmentIndicator(42245).
pub const DIVIDEND_REINVESTMENT_INDICATOR: u32 = 42245;
/// DividendEntitlementEvent(42246).
pub const DIVIDEND_ENTITLEMENT_EVENT: u32 = 42246;
/// DividendAmountType(42247).
pub const DIVIDEND_AMOUNT_TYPE: u32 = 42247;
/// DividendUnderlierRefID(42248).
pub const DIVIDEND_UNDERLIER_REF_ID: u32 = 42248;
/// ExtraordinaryDividendPartySide(42249).
pub const EXTRAORDINARY_DIVIDEND_PARTY_SIDE: u32 = 42249;
/// ExtraordinaryDividendAmountType(42250).
pub const EXTRAORDINARY_DIVIDEND_AMOUNT_TYPE: u32 = 42250;
/// ExtraordinaryDividendCurrency(42251).
pub const EXTRAORDINARY_DIVIDEND_CURRENCY: u32 = 42251;
/// ExtraordinaryDividendDeterminationMethod(42252).
pub const EXTRAORDINARY_DIVIDEND_DETERMINATION_METHOD: u32 = 42252;
/// DividendAccrualFixedRate(42253).
pub const DIVIDEND_ACCRUAL_FIXED_RATE: u32 = 42253;
/// DividendCompoundingMethod(42254).
pub const DIVIDEND_COMPOUNDING_METHOD: u32 = 42254;
/// DividendNumOfIndexUnits(42255).
pub const DIVIDEND_NUM_OF_INDEX_UNITS: u32 = 42255;
/// DividendCashPercentage(42256).
pub const DIVIDEND_CASH_PERCENTAGE: u32 = 42256;
/// DividendCashEquivalentPercentage(42257).
pub const DIVIDEND_CASH_EQUIVALENT_PERCENTAGE: u32 = 42257;
/// NonCashDividendTreatment(42258).
pub const NON_CASH_DIVIDEND_TREATMENT: u32 = 42258;
/// DividendComposition(42259).
pub const DIVIDEND_COMPOSITION: u32 = 42259;
/// SpecialDividendsIndicator(42260).
pub const SPECIAL_DIVIDENDS_INDICATOR: u32 = 42260;
/// MaterialDividendsIndicator(42261).
pub const MATERIAL_DIVIDENDS_INDICATOR: u32 = 42261;
/// OptionsExchangeDividendsIndicator(42262).
pub const OPTIONS_EXCHANGE_DIVIDENDS_INDICATOR: u32 = 42262;
/// AdditionalDividendsIndicator(42263).
pub const ADDITIONAL_DIVIDENDS_INDICATOR: u32 = 42263;
/// AllDividendsIndicator(42264).
pub const ALL_DIVIDENDS_INDICATOR: u32 = 42264;
/// DividendFXTriggerDateRelativeTo(42265).
pub const DIVIDEND_FX_TRIGGER_DATE_RELATIVE_TO: u32 = 42265;
/// DividendFXTriggerDateOffsetPeriod(42266).
pub const DIVIDEND_FX_TRIGGER_DATE_OFFSET_PERIOD: u32 = 42266;
/// DividendFXTriggerDateOffsetUnit(42267).
pub const DIVIDEND_FX_TRIGGER_DATE_OFFSET_UNIT: u32 = 42267;
/// DividendFXTriggerDateOffsetDayType(42268).
pub const DIVIDEND_FX_TRIGGER_DATE_OFFSET_DAY_TYPE: u32 = 42268;
/// DividendFXTriggerDateUnadjusted(42269).
pub const DIVIDEND_FX_TRIGGER_DATE_UNADJUSTED: u32 = 42269;
/// DividendFXTriggerDateBusinessDayConvention(42270).
pub const DIVIDEND_FX_TRIGGER_DATE_BUSINESS_DAY_CONVENTION: u32 = 42270;
/// DividendFXTriggerDateAdjusted(42271).
pub const DIVIDEND_FX_TRIGGER_DATE_ADJUSTED: u32 = 42271;
/// NoDividendFXTriggerDateBusinessCenters(42272).
pub const NO_DIVIDEND_FX_TRIGGER_DATE_BUSINESS_CENTERS: u32 = 42272;
/// DividendFXTriggerDateBusinessCenter(42273).
pub const DIVIDEND_FX_TRIGGER_DATE_BUSINESS_CENTER: u32 = 42273;
/// NoDividendPeriods(42274).
pub const NO_DIVIDEND_PERIODS: u32 = 42274;
/// DividendPeriodSequence(42275).
pub const DIVIDEND_PERIOD_SEQUENCE: u32 = 42275;
/// DividendPeriodStartDateUnadjusted(42276).
pub const DIVIDEND_PERIOD_START_DATE_UNADJUSTED: u32 = 42276;
/// DividendPeriodEndDateUnadjusted(42277).
pub const DIVIDEND_PERIOD_END_DATE_UNADJUSTED: u32 = 42277;
/// DividendPeriodUnderlierRefID(42278).
pub const DIVIDEND_PERIOD_UNDERLIER_REF_ID: u32 = 42278;
/// DividendPeriodStrikePrice(42279).
pub const DIVIDEND_PERIOD_STRIKE_PRICE: u32 = 42279;
/// DividendPeriodBusinessDayConvention(42280).
pub const DIVIDEND_PERIOD_BUSINESS_DAY_CONVENTION: u32 = 42280;
/// DividendPeriodValuationDateUnadjusted(42281).
pub const DIVIDEND_PERIOD_VALUATION_DATE_UNADJUSTED: u32 = 42281;
/// DividendPeriodValuationDateRelativeTo(42282).
pub const DIVIDEND_PERIOD_VALUATION_DATE_RELATIVE_TO: u32 = 42282;
/// DividendPeriodValuationDateOffsetPeriod(42283).
pub const DIVIDEND_PERIOD_VALUATION_DATE_OFFSET_PERIOD: u32 = 42283;
/// DividendPeriodValuationDateOffsetUnit(42284).
pub const DIVIDEND_PERIOD_VALUATION_DATE_OFFSET_UNIT: u32 = 42284;
/// DividendPeriodValuationDateOffsetDayType(42285).
pub const DIVIDEND_PERIOD_VALUATION_DATE_OFFSET_DAY_TYPE: u32 = 42285;
/// DividendPeriodValuationDateAdjusted(42286).
pub const DIVIDEND_PERIOD_VALUATION_DATE_ADJUSTED: u32 = 42286;
/// DividendPeriodPaymentDateUnadjusted(42287).
pub const DIVIDEND_PERIOD_PAYMENT_DATE_UNADJUSTED: u32 = 42287;
/// DividendPeriodPaymentDateRelativeTo(42288).
pub const DIVIDEND_PERIOD_PAYMENT_DATE_RELATIVE_TO: u32 = 42288;
/// DividendPeriodPaymentDateOffsetPeriod(42289).
pub const DIVIDEND_PERIOD_PAYMENT_DATE_OFFSET_PERIOD: u32 = 42289;
/// DividendPeriodPaymentDateOffsetUnit(42290).
pub const DIVIDEND_PERIOD_PAYMENT_DATE_OFFSET_UNIT: u32 = 42290;
/// DividendPeriodPaymentDateOffsetDayType(42291).
pub const DIVIDEND_PERIOD_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42291;
/// DividendPeriodPaymentDateAdjusted(42292).
pub const DIVIDEND_PERIOD_PAYMENT_DATE_ADJUSTED: u32 = 42292;
/// DividendPeriodXID(42293).
pub const DIVIDEND_PERIOD_X_ID: u32 = 42293;
/// NoDividendPeriodBusinessCenters(42294).
pub const NO_DIVIDEND_PERIOD_BUSINESS_CENTERS: u32 = 42294;
/// DividendPeriodBusinessCenter(42295).
pub const DIVIDEND_PERIOD_BUSINESS_CENTER: u32 = 42295;
/// NoExtraordinaryEvents(42296).
pub const NO_EXTRAORDINARY_EVENTS: u32 = 42296;
/// ExtraordinaryEventType(42297).
pub const EXTRAORDINARY_EVENT_TYPE: u32 = 42297;
/// ExtraordinaryEventValue(42298).
pub const EXTRAORDINARY_EVENT_VALUE: u32 = 42298;
/// LegCashSettlDateUnadjusted(42299).
pub const LEG_CASH_SETTL_DATE_UNADJUSTED: u32 = 42299;
/// LegCashSettlDateBusinessDayConvention(42300).
pub const LEG_CASH_SETTL_DATE_BUSINESS_DAY_CONVENTION: u32 = 42300;
/// LegCashSettlDateRelativeTo(42301).
pub const LEG_CASH_SETTL_DATE_RELATIVE_TO: u32 = 42301;
/// LegCashSettlDateOffsetPeriod(42302).
pub const LEG_CASH_SETTL_DATE_OFFSET_PERIOD: u32 = 42302;
/// LegCashSettlDateOffsetUnit(42303).
pub const LEG_CASH_SETTL_DATE_OFFSET_UNIT: u32 = 42303;
/// LegCashSettlDateOffsetDayType(42304).
pub const LEG_CASH_SETTL_DATE_OFFSET_DAY_TYPE: u32 = 42304;
/// LegCashSettlDateAdjusted(42305).
pub const LEG_CASH_SETTL_DATE_ADJUSTED: u32 = 42305;
/// NoLegCashSettlDateBusinessCenters(42306).
pub const NO_LEG_CASH_SETTL_DATE_BUSINESS_CENTERS: u32 = 42306;
/// LegCashSettlDateBusinessCenter(42307).
pub const LEG_CASH_SETTL_DATE_BUSINESS_CENTER: u32 = 42307;
/// LegCashSettlPriceSource(42308).
pub const LEG_CASH_SETTL_PRICE_SOURCE: u32 = 42308;
/// LegCashSettlPriceDefault(42309).
pub const LEG_CASH_SETTL_PRICE_DEFAULT: u32 = 42309;
/// NoLegDividendAccrualPaymentDateBusinessCenters(42310).
pub const NO_LEG_DIVIDEND_ACCRUAL_PAYMENT_DATE_BUSINESS_CENTERS: u32 = 42310;
/// LegDividendAccrualPaymentDateBusinessCenter(42311).
pub const LEG_DIVIDEND_ACCRUAL_PAYMENT_DATE_BUSINESS_CENTER: u32 = 42311;
/// LegDividendFloatingRateIndex(42312).
pub const LEG_DIVIDEND_FLOATING_RATE_INDEX: u32 = 42312;
/// LegDividendFloatingRateIndexCurvePeriod(42313).
pub const LEG_DIVIDEND_FLOATING_RATE_INDEX_CURVE_PERIOD: u32 = 42313;
/// LegDividendFloatingRateIndexCurveUnit(42314).
pub const LEG_DIVIDEND_FLOATING_RATE_INDEX_CURVE_UNIT: u32 = 42314;
/// LegDividendFloatingRateMultiplier(42315).
pub const LEG_DIVIDEND_FLOATING_RATE_MULTIPLIER: u32 = 42315;
/// LegDividendFloatingRateSpread(42316).
pub const LEG_DIVIDEND_FLOATING_RATE_SPREAD: u32 = 42316;
/// LegDividendFloatingRateSpreadPositionType(42317).
pub const LEG_DIVIDEND_FLOATING_RATE_SPREAD_POSITION_TYPE: u32 = 42317;
/// LegDividendFloatingRateTreatment(42318).
pub const LEG_DIVIDEND_FLOATING_RATE_TREATMENT: u32 = 42318;
/// LegDividendCapRate(42319).
pub const LEG_DIVIDEND_CAP_RATE: u32 = 42319;
/// LegDividendCapRateBuySide(42320).
pub const LEG_DIVIDEND_CAP_RATE_BUY_SIDE: u32 = 42320;
/// LegDividendCapRateSellSide(42321).
pub const LEG_DIVIDEND_CAP_RATE_SELL_SIDE: u32 = 42321;
/// LegDividendFloorRate(42322).
pub const LEG_DIVIDEND_FLOOR_RATE: u32 = 42322;
/// LegDividendFloorRateBuySide(42323).
pub const LEG_DIVIDEND_FLOOR_RATE_BUY_SIDE: u32 = 42323;
/// LegDividendFloorRateSellSide(42324).
pub const LEG_DIVIDEND_FLOOR_RATE_SELL_SIDE: u32 = 42324;
/// LegDividendInitialRate(42325).
pub const LEG_DIVIDEND_INITIAL_RATE: u32 = 42325;
/// LegDividendFinalRateRoundingDirection(42326).
pub const LEG_DIVIDEND_FINAL_RATE_ROUNDING_DIRECTION: u32 = 42326;
/// LegDividendFinalRatePrecision(42327).
pub const LEG_DIVIDEND_FINAL_RATE_PRECISION: u32 = 42327;
/// LegDividendAveragingMethod(42328).
pub const LEG_DIVIDEND_AVERAGING_METHOD: u32 = 42328;
/// LegDividendNegativeRateTreatment(42329).
pub const LEG_DIVIDEND_NEGATIVE_RATE_TREATMENT: u32 = 42329;
/// LegDividendAccrualPaymentDateRelativeTo(42330).
pub const LEG_DIVIDEND_ACCRUAL_PAYMENT_DATE_RELATIVE_TO: u32 = 42330;
/// LegDividendAccrualPaymentDateOffsetPeriod(42331).
pub const LEG_DIVIDEND_ACCRUAL_PAYMENT_DATE_OFFSET_PERIOD: u32 = 42331;
/// LegDividendAccrualPaymentDateOffsetUnit(42332).
pub const LEG_DIVIDEND_ACCRUAL_PAYMENT_DATE_OFFSET_UNIT: u32 = 42332;
/// LegDividendAccrualPaymentDateOffsetDayType(42333).
pub const LEG_DIVIDEND_ACCRUAL_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42333;
/// LegDividendAccrualPaymentDateUnadjusted(42334).
pub const LEG_DIVIDEND_ACCRUAL_PAYMENT_DATE_UNADJUSTED: u32 = 42334;
/// LegDividendAccrualPaymentDateBusinessDayConvention(42335).
pub const LEG_DIVIDEND_ACCRUAL_PAYMENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 42335;
/// LegDividendAccrualPaymentDateAdjusted(42336).
pub const LEG_DIVIDEND_ACCRUAL_PAYMENT_DATE_ADJUSTED: u32 = 42336;
/// LegDividendReinvestmentIndicator(42337).
pub const LEG_DIVIDEND_REINVESTMENT_INDICATOR: u32 = 42337;
/// LegDividendEntitlementEvent(42338).
pub const LEG_DIVIDEND_ENTITLEMENT_EVENT: u32 = 42338;
/// LegDividendAmountType(42339).
pub const LEG_DIVIDEND_AMOUNT_TYPE: u32 = 42339;
/// LegDividendUnderlierRefID(42340).
pub const LEG_DIVIDEND_UNDERLIER_REF_ID: u32 = 42340;
/// LegExtraordinaryDividendPartySide(42341).
pub const LEG_EXTRAORDINARY_DIVIDEND_PARTY_SIDE: u32 = 42341;
/// LegExtraordinaryDividendAmountType(42342).
pub const LEG_EXTRAORDINARY_DIVIDEND_AMOUNT_TYPE: u32 = 42342;
/// LegExtraordinaryDividendCurrency(42343).
pub const LEG_EXTRAORDINARY_DIVIDEND_CURRENCY: u32 = 42343;
/// LegExtraordinaryDividendDeterminationMethod(42344).
pub const LEG_EXTRAORDINARY_DIVIDEND_DETERMINATION_METHOD: u32 = 42344;
/// LegDividendAccrualFixedRate(42345).
pub const LEG_DIVIDEND_ACCRUAL_FIXED_RATE: u32 = 42345;
/// LegDividendCompoundingMethod(42346).
pub const LEG_DIVIDEND_COMPOUNDING_METHOD: u32 = 42346;
/// LegDividendNumOfIndexUnits(42347).
pub const LEG_DIVIDEND_NUM_OF_INDEX_UNITS: u32 = 42347;
/// LegDividendCashPercentage(42348).
pub const LEG_DIVIDEND_CASH_PERCENTAGE: u32 = 42348;
/// LegDividendCashEquivalentPercentage(42349).
pub const LEG_DIVIDEND_CASH_EQUIVALENT_PERCENTAGE: u32 = 42349;
/// LegNonCashDividendTreatment(42350).
pub const LEG_NON_CASH_DIVIDEND_TREATMENT: u32 = 42350;
/// LegDividendComposition(42351).
pub const LEG_DIVIDEND_COMPOSITION: u32 = 42351;
/// LegSpecialDividendsIndicator(42352).
pub const LEG_SPECIAL_DIVIDENDS_INDICATOR: u32 = 42352;
/// LegMaterialDividendsIndicator(42353).
pub const LEG_MATERIAL_DIVIDENDS_INDICATOR: u32 = 42353;
/// LegOptionsExchangeDividendsIndicator(42354).
pub const LEG_OPTIONS_EXCHANGE_DIVIDENDS_INDICATOR: u32 = 42354;
/// LegAdditionalDividendsIndicator(42355).
pub const LEG_ADDITIONAL_DIVIDENDS_INDICATOR: u32 = 42355;
/// LegAllDividendsIndicator(42356).
pub const LEG_ALL_DIVIDENDS_INDICATOR: u32 = 42356;
/// LegDividendFXTriggerDateRelativeTo(42357).
pub const LEG_DIVIDEND_FX_TRIGGER_DATE_RELATIVE_TO: u32 = 42357;
/// LegDividendFXTriggerDateOffsetPeriod(42358).
pub const LEG_DIVIDEND_FX_TRIGGER_DATE_OFFSET_PERIOD: u32 = 42358;
/// LegDividendFXTriggerDateOffsetUnit(42359).
pub const LEG_DIVIDEND_FX_TRIGGER_DATE_OFFSET_UNIT: u32 = 42359;
/// LegDividendFXTriggerDateOffsetDayType(42360).
pub const LEG_DIVIDEND_FX_TRIGGER_DATE_OFFSET_DAY_TYPE: u32 = 42360;
/// LegDividendFXTriggerDateUnadjusted(42361).
pub const LEG_DIVIDEND_FX_TRIGGER_DATE_UNADJUSTED: u32 = 42361;
/// LegDividendFXTriggerDateBusinessDayConvention(42362).
pub const LEG_DIVIDEND_FX_TRIGGER_DATE_BUSINESS_DAY_CONVENTION: u32 = 42362;
/// LegDividendFXTriggerDateAdjusted(42363).
pub const LEG_DIVIDEND_FX_TRIGGER_DATE_ADJUSTED: u32 = 42363;
/// NoLegDividendFXTriggerDateBusinessCenters(42364).
pub const NO_LEG_DIVIDEND_FX_TRIGGER_DATE_BUSINESS_CENTERS: u32 = 42364;
/// LegDividendFXTriggerDateBusinessCenter(42365).
pub const LEG_DIVIDEND_FX_TRIGGER_DATE_BUSINESS_CENTER: u32 = 42365;
/// NoLegDividendPeriods(42366).
pub const NO_LEG_DIVIDEND_PERIODS: u32 = 42366;
/// LegDividendPeriodSequence(42367).
pub const LEG_DIVIDEND_PERIOD_SEQUENCE: u32 = 42367;
/// LegDividendPeriodStartDateUnadjusted(42368).
pub const LEG_DIVIDEND_PERIOD_START_DATE_UNADJUSTED: u32 = 42368;
/// LegDividendPeriodEndDateUnadjusted(42369).
pub const LEG_DIVIDEND_PERIOD_END_DATE_UNADJUSTED: u32 = 42369;
/// LegDividendPeriodUnderlierRefID(42370).
pub const LEG_DIVIDEND_PERIOD_UNDERLIER_REF_ID: u32 = 42370;
/// LegDividendPeriodStrikePrice(42371).
pub const LEG_DIVIDEND_PERIOD_STRIKE_PRICE: u32 = 42371;
/// LegDividendPeriodBusinessDayConvention(42372).
pub const LEG_DIVIDEND_PERIOD_BUSINESS_DAY_CONVENTION: u32 = 42372;
/// LegDividendPeriodValuationDateUnadjusted(42373).
pub const LEG_DIVIDEND_PERIOD_VALUATION_DATE_UNADJUSTED: u32 = 42373;
/// LegDividendPeriodValuationDateRelativeTo(42374).
pub const LEG_DIVIDEND_PERIOD_VALUATION_DATE_RELATIVE_TO: u32 = 42374;
/// LegDividendPeriodValuationDateOffsetPeriod(42375).
pub const LEG_DIVIDEND_PERIOD_VALUATION_DATE_OFFSET_PERIOD: u32 = 42375;
/// LegDividendPeriodValuationDateOffsetUnit(42376).
pub const LEG_DIVIDEND_PERIOD_VALUATION_DATE_OFFSET_UNIT: u32 = 42376;
/// LegDividendPeriodValuationDateOffsetDayType(42377).
pub const LEG_DIVIDEND_PERIOD_VALUATION_DATE_OFFSET_DAY_TYPE: u32 = 42377;
/// LegDividendPeriodValuationDateAdjusted(42378).
pub const LEG_DIVIDEND_PERIOD_VALUATION_DATE_ADJUSTED: u32 = 42378;
/// LegDividendPeriodPaymentDateUnadjusted(42379).
pub const LEG_DIVIDEND_PERIOD_PAYMENT_DATE_UNADJUSTED: u32 = 42379;
/// LegDividendPeriodPaymentDateRelativeTo(42380).
pub const LEG_DIVIDEND_PERIOD_PAYMENT_DATE_RELATIVE_TO: u32 = 42380;
/// LegDividendPeriodPaymentDateOffsetPeriod(42381).
pub const LEG_DIVIDEND_PERIOD_PAYMENT_DATE_OFFSET_PERIOD: u32 = 42381;
/// LegDividendPeriodPaymentDateOffsetUnit(42382).
pub const LEG_DIVIDEND_PERIOD_PAYMENT_DATE_OFFSET_UNIT: u32 = 42382;
/// LegDividendPeriodPaymentDateOffsetDayType(42383).
pub const LEG_DIVIDEND_PERIOD_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42383;
/// LegDividendPeriodPaymentDateAdjusted(42384).
pub const LEG_DIVIDEND_PERIOD_PAYMENT_DATE_ADJUSTED: u32 = 42384;
/// LegDividendPeriodXID(42385).
pub const LEG_DIVIDEND_PERIOD_X_ID: u32 = 42385;
/// NoLegDividendPeriodBusinessCenters(42386).
pub const NO_LEG_DIVIDEND_PERIOD_BUSINESS_CENTERS: u32 = 42386;
/// LegDividendPeriodBusinessCenter(42387).
pub const LEG_DIVIDEND_PERIOD_BUSINESS_CENTER: u32 = 42387;
/// NoLegExtraordinaryEvents(42388).
pub const NO_LEG_EXTRAORDINARY_EVENTS: u32 = 42388;
/// LegExtraordinaryEventType(42389).
pub const LEG_EXTRAORDINARY_EVENT_TYPE: u32 = 42389;
/// LegExtraordinaryEventValue(42390).
pub const LEG_EXTRAORDINARY_EVENT_VALUE: u32 = 42390;
/// LegSettlMethodElectingPartySide(42391).
pub const LEG_SETTL_METHOD_ELECTING_PARTY_SIDE: u32 = 42391;
/// LegMakeWholeDate(42392).
pub const LEG_MAKE_WHOLE_DATE: u32 = 42392;
/// LegMakeWholeAmount(42393).
pub const LEG_MAKE_WHOLE_AMOUNT: u32 = 42393;
/// LegMakeWholeBenchmarkCurveName(42394).
pub const LEG_MAKE_WHOLE_BENCHMARK_CURVE_NAME: u32 = 42394;
/// LegMakeWholeBenchmarkCurvePoint(42395).
pub const LEG_MAKE_WHOLE_BENCHMARK_CURVE_POINT: u32 = 42395;
/// LegMakeWholeRecallSpread(42396).
pub const LEG_MAKE_WHOLE_RECALL_SPREAD: u32 = 42396;
/// LegMakeWholeBenchmarkQuote(42397).
pub const LEG_MAKE_WHOLE_BENCHMARK_QUOTE: u32 = 42397;
/// LegMakeWholeInterpolationMethod(42398).
pub const LEG_MAKE_WHOLE_INTERPOLATION_METHOD: u32 = 42398;
/// LegPaymentStreamCashSettlIndicator(42399).
pub const LEG_PAYMENT_STREAM_CASH_SETTL_INDICATOR: u32 = 42399;
/// LegPaymentStreamCompoundingXIDRef(42400).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_X_ID_REF: u32 = 42400;
/// LegPaymentStreamCompoundingSpread(42401).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_SPREAD: u32 = 42401;
/// LegPaymentStreamInterpolationMethod(42402).
pub const LEG_PAYMENT_STREAM_INTERPOLATION_METHOD: u32 = 42402;
/// LegPaymentStreamInterpolationPeriod(42403).
pub const LEG_PAYMENT_STREAM_INTERPOLATION_PERIOD: u32 = 42403;
/// LegPaymentStreamCompoundingFixedRate(42404).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_FIXED_RATE: u32 = 42404;
/// NoLegPaymentStreamCompoundingDates(42405).
pub const NO_LEG_PAYMENT_STREAM_COMPOUNDING_DATES: u32 = 42405;
/// LegPaymentStreamCompoundingDate(42406).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_DATE: u32 = 42406;
/// LegPaymentStreamCompoundingDateType(42407).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_DATE_TYPE: u32 = 42407;
/// LegPaymentStreamCompoundingDatesBusinessDayConvention(42408).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_DATES_BUSINESS_DAY_CONVENTION: u32 = 42408;
/// LegPaymentStreamCompoundingDatesRelativeTo(42409).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_DATES_RELATIVE_TO: u32 = 42409;
/// LegPaymentStreamCompoundingDatesOffsetPeriod(42410).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_DATES_OFFSET_PERIOD: u32 = 42410;
/// LegPaymentStreamCompoundingDatesOffsetUnit(42411).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_DATES_OFFSET_UNIT: u32 = 42411;
/// LegPaymentStreamCompoundingDatesOffsetDayType(42412).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_DATES_OFFSET_DAY_TYPE: u32 = 42412;
/// LegPaymentStreamCompoundingPeriodSkip(42413).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_PERIOD_SKIP: u32 = 42413;
/// LegPaymentStreamCompoundingFrequencyPeriod(42414).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_FREQUENCY_PERIOD: u32 = 42414;
/// LegPaymentStreamCompoundingFrequencyUnit(42415).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_FREQUENCY_UNIT: u32 = 42415;
/// LegPaymentStreamCompoundingRollConvention(42416).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_ROLL_CONVENTION: u32 = 42416;
/// LegPaymentStreamBoundsFirstDateUnadjusted(42417).
pub const LEG_PAYMENT_STREAM_BOUNDS_FIRST_DATE_UNADJUSTED: u32 = 42417;
/// LegPaymentStreamBoundsLastDateUnadjusted(42418).
pub const LEG_PAYMENT_STREAM_BOUNDS_LAST_DATE_UNADJUSTED: u32 = 42418;
/// NoLegPaymentStreamCompoundingDatesBusinessCenters(42419).
pub const NO_LEG_PAYMENT_STREAM_COMPOUNDING_DATES_BUSINESS_CENTERS: u32 = 42419;
/// LegPaymentStreamCompoundingDatesBusinessCenter(42420).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_DATES_BUSINESS_CENTER: u32 = 42420;
/// LegPaymentStreamCompoundingEndDateUnadjusted(42421).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_END_DATE_UNADJUSTED: u32 = 42421;
/// LegPaymentStreamCompoundingEndDateRelativeTo(42422).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_END_DATE_RELATIVE_TO: u32 = 42422;
/// LegPaymentStreamCompoundingEndDateOffsetPeriod(42423).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_END_DATE_OFFSET_PERIOD: u32 = 42423;
/// LegPaymentStreamCompoundingEndDateOffsetUnit(42424).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_END_DATE_OFFSET_UNIT: u32 = 42424;
/// LegPaymentStreamCompoundingEndDateOffsetDayType(42425).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_END_DATE_OFFSET_DAY_TYPE: u32 = 42425;
/// LegPaymentStreamCompoundingEndDateAdjusted(42426).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_END_DATE_ADJUSTED: u32 = 42426;
/// LegPaymentStreamCompoundingRateIndex(42427).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_RATE_INDEX: u32 = 42427;
/// LegPaymentStreamCompoundingRateIndexCurvePeriod(42428).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_RATE_INDEX_CURVE_PERIOD: u32 = 42428;
/// LegPaymentStreamCompoundingRateIndexCurveUnit(42429).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_RATE_INDEX_CURVE_UNIT: u32 = 42429;
/// LegPaymentStreamCompoundingRateMultiplier(42430).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_RATE_MULTIPLIER: u32 = 42430;
/// LegPaymentStreamCompoundingRateSpread(42431).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_RATE_SPREAD: u32 = 42431;
/// LegPaymentStreamCompoundingRateSpreadPositionType(42432).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_RATE_SPREAD_POSITION_TYPE: u32 = 42432;
/// LegPaymentStreamCompoundingRateTreatment(42433).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_RATE_TREATMENT: u32 = 42433;
/// LegPaymentStreamCompoundingCapRate(42434).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_CAP_RATE: u32 = 42434;
/// LegPaymentStreamCompoundingCapRateBuySide(42435).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_CAP_RATE_BUY_SIDE: u32 = 42435;
/// LegPaymentStreamCompoundingCapRateSellSide(42436).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_CAP_RATE_SELL_SIDE: u32 = 42436;
/// LegPaymentStreamCompoundingFloorRate(42437).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_FLOOR_RATE: u32 = 42437;
/// LegPaymentStreamCompoundingFloorRateBuySide(42438).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_FLOOR_RATE_BUY_SIDE: u32 = 42438;
/// LegPaymentStreamCompoundingFloorRateSellSide(42439).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_FLOOR_RATE_SELL_SIDE: u32 = 42439;
/// LegPaymentStreamCompoundingInitialRate(42440).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_INITIAL_RATE: u32 = 42440;
/// LegPaymentStreamCompoundingFinalRateRoundingDirection(42441).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_FINAL_RATE_ROUNDING_DIRECTION: u32 = 42441;
/// LegPaymentStreamCompoundingFinalRatePrecision(42442).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_FINAL_RATE_PRECISION: u32 = 42442;
/// LegPaymentStreamCompoundingAveragingMethod(42443).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_AVERAGING_METHOD: u32 = 42443;
/// LegPaymentStreamCompoundingNegativeRateTreatment(42444).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_NEGATIVE_RATE_TREATMENT: u32 = 42444;
/// LegPaymentStreamCompoundingStartDateUnadjusted(42445).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_START_DATE_UNADJUSTED: u32 = 42445;
/// LegPaymentStreamCompoundingStartDateRelativeTo(42446).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_START_DATE_RELATIVE_TO: u32 = 42446;
/// LegPaymentStreamCompoundingStartDateOffsetPeriod(42447).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_START_DATE_OFFSET_PERIOD: u32 = 42447;
/// LegPaymentStreamCompoundingStartDateOffsetUnit(42448).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_START_DATE_OFFSET_UNIT: u32 = 42448;
/// LegPaymentStreamCompoundingStartDateOffsetDayType(42449).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_START_DATE_OFFSET_DAY_TYPE: u32 = 42449;
/// LegPaymentStreamCompoundingStartDateAdjusted(42450).
pub const LEG_PAYMENT_STREAM_COMPOUNDING_START_DATE_ADJUSTED: u32 = 42450;
/// LegPaymentStreamFormulaImageLength(42451).
pub const LEG_PAYMENT_STREAM_FORMULA_IMAGE_LENGTH: u32 = 42451;
/// LegPaymentStreamFormulaImage(42452).
pub const LEG_PAYMENT_STREAM_FORMULA_IMAGE: u32 = 42452;
/// LegPaymentStreamFinalPricePaymentDateUnadjusted(42453).
pub const LEG_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_UNADJUSTED: u32 = 42453;
/// LegPaymentStreamFinalPricePaymentDateRelativeTo(42454).
pub const LEG_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_RELATIVE_TO: u32 = 42454;
/// LegPaymentStreamFinalPricePaymentDateOffsetPeriod(42455).
pub const LEG_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_OFFSET_PERIOD: u32 = 42455;
/// LegPaymentStreamFinalPricePaymentDateOffsetUnit(42456).
pub const LEG_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_OFFSET_UNIT: u32 = 42456;
/// LegPaymentStreamFinalPricePaymentDateOffsetDayType(42457).
pub const LEG_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42457;
/// LegPaymentStreamFinalPricePaymentDateAdjusted(42458).
pub const LEG_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_ADJUSTED: u32 = 42458;
/// NoLegPaymentStreamFixingDates(42459).
pub const NO_LEG_PAYMENT_STREAM_FIXING_DATES: u32 = 42459;
/// LegPaymentStreamFixingDate(42460).
pub const LEG_PAYMENT_STREAM_FIXING_DATE: u32 = 42460;
/// LegPaymentStreamFixingDateType(42461).
pub const LEG_PAYMENT_STREAM_FIXING_DATE_TYPE: u32 = 42461;
/// LegPaymentStreamFirstObservationDateUnadjusted(42462).
pub const LEG_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_UNADJUSTED: u32 = 42462;
/// LegPaymentStreamFirstObservationDateRelativeTo(42463).
pub const LEG_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_RELATIVE_TO: u32 = 42463;
/// LegPaymentStreamFirstObservationDateOffsetDayType(42464).
pub const LEG_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_OFFSET_DAY_TYPE: u32 = 42464;
/// LegPaymentStreamFirstObservationDateAdjusted(42465).
pub const LEG_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_ADJUSTED: u32 = 42465;
/// LegPaymentStreamUnderlierRefID(42466).
pub const LEG_PAYMENT_STREAM_UNDERLIER_REF_ID: u32 = 42466;
/// LegReturnRateNotionalReset(42467).
pub const LEG_RETURN_RATE_NOTIONAL_RESET: u32 = 42467;
/// LegPaymentStreamLinkInitialLevel(42468).
pub const LEG_PAYMENT_STREAM_LINK_INITIAL_LEVEL: u32 = 42468;
/// LegPaymentStreamLinkClosingLevelIndicator(42469).
pub const LEG_PAYMENT_STREAM_LINK_CLOSING_LEVEL_INDICATOR: u32 = 42469;
/// LegPaymentStreamLinkExpiringLevelIndicator(42470).
pub const LEG_PAYMENT_STREAM_LINK_EXPIRING_LEVEL_INDICATOR: u32 = 42470;
/// LegPaymentStreamLinkEstimatedTradingDays(42471).
pub const LEG_PAYMENT_STREAM_LINK_ESTIMATED_TRADING_DAYS: u32 = 42471;
/// LegPaymentStreamLinkStrikePrice(42472).
pub const LEG_PAYMENT_STREAM_LINK_STRIKE_PRICE: u32 = 42472;
/// LegPaymentStreamLinkStrikePriceType(42473).
pub const LEG_PAYMENT_STREAM_LINK_STRIKE_PRICE_TYPE: u32 = 42473;
/// LegPaymentStreamLinkMaximumBoundary(42474).
pub const LEG_PAYMENT_STREAM_LINK_MAXIMUM_BOUNDARY: u32 = 42474;
/// LegPaymentStreamLinkMinimumBoundary(42475).
pub const LEG_PAYMENT_STREAM_LINK_MINIMUM_BOUNDARY: u32 = 42475;
/// LegPaymentStreamLinkNumberOfDataSeries(42476).
pub const LEG_PAYMENT_STREAM_LINK_NUMBER_OF_DATA_SERIES: u32 = 42476;
/// LegPaymentStreamVarianceUnadjustedCap(42477).
pub const LEG_PAYMENT_STREAM_VARIANCE_UNADJUSTED_CAP: u32 = 42477;
/// LegPaymentStreamRealizedVarianceMethod(42478).
pub const LEG_PAYMENT_STREAM_REALIZED_VARIANCE_METHOD: u32 = 42478;
/// LegPaymentStreamDaysAdjustmentIndicator(42479).
pub const LEG_PAYMENT_STREAM_DAYS_ADJUSTMENT_INDICATOR: u32 = 42479;
/// LegPaymentStreamNearestExchangeContractRefID(42480).
pub const LEG_PAYMENT_STREAM_NEAREST_EXCHANGE_CONTRACT_REF_ID: u32 = 42480;
/// LegPaymentStreamVegaNotionalAmount(42481).
pub const LEG_PAYMENT_STREAM_VEGA_NOTIONAL_AMOUNT: u32 = 42481;
/// LegPaymentStreamFormulaCurrency(42482).
pub const LEG_PAYMENT_STREAM_FORMULA_CURRENCY: u32 = 42482;
/// LegPaymentStreamFormulaCurrencyDeterminationMethod(42483).
pub const LEG_PAYMENT_STREAM_FORMULA_CURRENCY_DETERMINATION_METHOD: u32 = 42483;
/// LegPaymentStreamFormulaReferenceAmount(42484).
pub const LEG_PAYMENT_STREAM_FORMULA_REFERENCE_AMOUNT: u32 = 42484;
/// NoLegPaymentStreamFormulas(42485).
pub const NO_LEG_PAYMENT_STREAM_FORMULAS: u32 = 42485;
/// LegPaymentStreamFormula(42486).
pub const LEG_PAYMENT_STREAM_FORMULA: u32 = 42486;
/// LegPaymentStreamFormulaDesc(42487).
pub const LEG_PAYMENT_STREAM_FORMULA_DESC: u32 = 42487;
/// LegPaymentStubEndDateUnadjusted(42488).
pub const LEG_PAYMENT_STUB_END_DATE_UNADJUSTED: u32 = 42488;
/// LegPaymentStubEndDateBusinessDayConvention(42489).
pub const LEG_PAYMENT_STUB_END_DATE_BUSINESS_DAY_CONVENTION: u32 = 42489;
/// LegPaymentStubEndDateRelativeTo(42490).
pub const LEG_PAYMENT_STUB_END_DATE_RELATIVE_TO: u32 = 42490;
/// LegPaymentStubEndDateOffsetPeriod(42491).
pub const LEG_PAYMENT_STUB_END_DATE_OFFSET_PERIOD: u32 = 42491;
/// LegPaymentStubEndDateOffsetUnit(42492).
pub const LEG_PAYMENT_STUB_END_DATE_OFFSET_UNIT: u32 = 42492;
/// LegPaymentStubEndDateOffsetDayType(42493).
pub const LEG_PAYMENT_STUB_END_DATE_OFFSET_DAY_TYPE: u32 = 42493;
/// LegPaymentStubEndDateAdjusted(42494).
pub const LEG_PAYMENT_STUB_END_DATE_ADJUSTED: u32 = 42494;
/// NoLegPaymentStubEndDateBusinessCenters(42495).
pub const NO_LEG_PAYMENT_STUB_END_DATE_BUSINESS_CENTERS: u32 = 42495;
/// LegPaymentStubEndDateBusinessCenter(42496).
pub const LEG_PAYMENT_STUB_END_DATE_BUSINESS_CENTER: u32 = 42496;
/// LegPaymentStubStartDateUnadjusted(42497).
pub const LEG_PAYMENT_STUB_START_DATE_UNADJUSTED: u32 = 42497;
/// LegPaymentStubStartDateBusinessDayConvention(42498).
pub const LEG_PAYMENT_STUB_START_DATE_BUSINESS_DAY_CONVENTION: u32 = 42498;
/// LegPaymentStubStartDateRelativeTo(42499).
pub const LEG_PAYMENT_STUB_START_DATE_RELATIVE_TO: u32 = 42499;
/// LegPaymentStubStartDateOffsetPeriod(42500).
pub const LEG_PAYMENT_STUB_START_DATE_OFFSET_PERIOD: u32 = 42500;
/// LegPaymentStubStartDateOffsetUnit(42501).
pub const LEG_PAYMENT_STUB_START_DATE_OFFSET_UNIT: u32 = 42501;
/// LegPaymentStubStartDateOffsetDayType(42502).
pub const LEG_PAYMENT_STUB_START_DATE_OFFSET_DAY_TYPE: u32 = 42502;
/// LegPaymentStubStartDateAdjusted(42503).
pub const LEG_PAYMENT_STUB_START_DATE_ADJUSTED: u32 = 42503;
/// NoLegPaymentStubStartDateBusinessCenters(42504).
pub const NO_LEG_PAYMENT_STUB_START_DATE_BUSINESS_CENTERS: u32 = 42504;
/// LegPaymentStubStartDateBusinessCenter(42505).
pub const LEG_PAYMENT_STUB_START_DATE_BUSINESS_CENTER: u32 = 42505;
/// LegProvisionBreakFeeElection(42506).
pub const LEG_PROVISION_BREAK_FEE_ELECTION: u32 = 42506;
/// LegProvisionBreakFeeRate(42507).
pub const LEG_PROVISION_BREAK_FEE_RATE: u32 = 42507;
/// NoLegReturnRateDates(42508).
pub const NO_LEG_RETURN_RATE_DATES: u32 = 42508;
/// LegReturnRateDateMode(42509).
pub const LEG_RETURN_RATE_DATE_MODE: u32 = 42509;
/// LegReturnRateValuationDateRelativeTo(42510).
pub const LEG_RETURN_RATE_VALUATION_DATE_RELATIVE_TO: u32 = 42510;
/// LegReturnRateValuationDateOffsetPeriod(42511).
pub const LEG_RETURN_RATE_VALUATION_DATE_OFFSET_PERIOD: u32 = 42511;
/// LegReturnRateValuationDateOffsetUnit(42512).
pub const LEG_RETURN_RATE_VALUATION_DATE_OFFSET_UNIT: u32 = 42512;
/// LegReturnRateValuationDateOffsetDayType(42513).
pub const LEG_RETURN_RATE_VALUATION_DATE_OFFSET_DAY_TYPE: u32 = 42513;
/// LegReturnRateValuationStartDateUnadjusted(42514).
pub const LEG_RETURN_RATE_VALUATION_START_DATE_UNADJUSTED: u32 = 42514;
/// LegReturnRateValuationStartDateRelativeTo(42515).
pub const LEG_RETURN_RATE_VALUATION_START_DATE_RELATIVE_TO: u32 = 42515;
/// LegReturnRateValuationStartDateOffsetPeriod(42516).
pub const LEG_RETURN_RATE_VALUATION_START_DATE_OFFSET_PERIOD: u32 = 42516;
/// LegReturnRateValuationStartDateOffsetUnit(42517).
pub const LEG_RETURN_RATE_VALUATION_START_DATE_OFFSET_UNIT: u32 = 42517;
/// LegReturnRateValuationStartDateOffsetDayType(42518).
pub const LEG_RETURN_RATE_VALUATION_START_DATE_OFFSET_DAY_TYPE: u32 = 42518;
/// LegReturnRateValuationStartDateAdjusted(42519).
pub const LEG_RETURN_RATE_VALUATION_START_DATE_ADJUSTED: u32 = 42519;
/// LegReturnRateValuationEndDateUnadjusted(42520).
pub const LEG_RETURN_RATE_VALUATION_END_DATE_UNADJUSTED: u32 = 42520;
/// LegReturnRateValuationEndDateRelativeTo(42521).
pub const LEG_RETURN_RATE_VALUATION_END_DATE_RELATIVE_TO: u32 = 42521;
/// LegReturnRateValuationEndDateOffsetPeriod(42522).
pub const LEG_RETURN_RATE_VALUATION_END_DATE_OFFSET_PERIOD: u32 = 42522;
/// LegReturnRateValuationEndDateOffsetUnit(42523).
pub const LEG_RETURN_RATE_VALUATION_END_DATE_OFFSET_UNIT: u32 = 42523;
/// LegReturnRateValuationEndDateOffsetDayType(42524).
pub const LEG_RETURN_RATE_VALUATION_END_DATE_OFFSET_DAY_TYPE: u32 = 42524;
/// LegReturnRateValuationEndDateAdjusted(42525).
pub const LEG_RETURN_RATE_VALUATION_END_DATE_ADJUSTED: u32 = 42525;
/// LegReturnRateValuationFrequencyPeriod(42526).
pub const LEG_RETURN_RATE_VALUATION_FREQUENCY_PERIOD: u32 = 42526;
/// LegReturnRateValuationFrequencyUnit(42527).
pub const LEG_RETURN_RATE_VALUATION_FREQUENCY_UNIT: u32 = 42527;
/// LegReturnRateValuationFrequencyRollConvention(42528).
pub const LEG_RETURN_RATE_VALUATION_FREQUENCY_ROLL_CONVENTION: u32 = 42528;
/// LegReturnRateValuationDateBusinessDayConvention(42529).
pub const LEG_RETURN_RATE_VALUATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 42529;
/// NoLegReturnRateFXConversions(42530).
pub const NO_LEG_RETURN_RATE_FX_CONVERSIONS: u32 = 42530;
/// LegReturnRateFXCurrencySymbol(42531).
pub const LEG_RETURN_RATE_FX_CURRENCY_SYMBOL: u32 = 42531;
/// LegReturnRateFXRate(42532).
pub const LEG_RETURN_RATE_FX_RATE: u32 = 42532;
/// LegReturnRateFXRateCalc(42533).
pub const LEG_RETURN_RATE_FX_RATE_CALC: u32 = 42533;
/// NoLegReturnRates(42534).
pub const NO_LEG_RETURN_RATES: u32 = 42534;
/// LegReturnRatePriceSequence(42535).
pub const LEG_RETURN_RATE_PRICE_SEQUENCE: u32 = 42535;
/// LegReturnRateCommissionBasis(42536).
pub const LEG_RETURN_RATE_COMMISSION_BASIS: u32 = 42536;
/// LegReturnRateCommissionAmount(42537).
pub const LEG_RETURN_RATE_COMMISSION_AMOUNT: u32 = 42537;
/// LegReturnRateCommissionCurrency(42538).
pub const LEG_RETURN_RATE_COMMISSION_CURRENCY: u32 = 42538;
/// LegReturnRateTotalCommissionPerTrade(42539).
pub const LEG_RETURN_RATE_TOTAL_COMMISSION_PER_TRADE: u32 = 42539;
/// LegReturnRateDeterminationMethod(42540).
pub const LEG_RETURN_RATE_DETERMINATION_METHOD: u32 = 42540;
/// LegReturnRateAmountRelativeTo(42541).
pub const LEG_RETURN_RATE_AMOUNT_RELATIVE_TO: u32 = 42541;
/// LegReturnRateQuoteMeasureType(42542).
pub const LEG_RETURN_RATE_QUOTE_MEASURE_TYPE: u32 = 42542;
/// LegReturnRateQuoteUnits(42543).
pub const LEG_RETURN_RATE_QUOTE_UNITS: u32 = 42543;
/// LegReturnRateQuoteMethod(42544).
pub const LEG_RETURN_RATE_QUOTE_METHOD: u32 = 42544;
/// LegReturnRateQuoteCurrency(42545).
pub const LEG_RETURN_RATE_QUOTE_CURRENCY: u32 = 42545;
/// LegReturnRateQuoteCurrencyType(42546).
pub const LEG_RETURN_RATE_QUOTE_CURRENCY_TYPE: u32 = 42546;
/// LegReturnRateQuoteTimeType(42547).
pub const LEG_RETURN_RATE_QUOTE_TIME_TYPE: u32 = 42547;
/// LegReturnRateQuoteTime(42548).
pub const LEG_RETURN_RATE_QUOTE_TIME: u32 = 42548;
/// LegReturnRateQuoteDate(42549).
pub const LEG_RETURN_RATE_QUOTE_DATE: u32 = 42549;
/// LegReturnRateQuoteExpirationTime(42550).
pub const LEG_RETURN_RATE_QUOTE_EXPIRATION_TIME: u32 = 42550;
/// LegReturnRateQuoteBusinessCenter(42551).
pub const LEG_RETURN_RATE_QUOTE_BUSINESS_CENTER: u32 = 42551;
/// LegReturnRateQuoteExchange(42552).
pub const LEG_RETURN_RATE_QUOTE_EXCHANGE: u32 = 42552;
/// LegReturnRateQuotePricingModel(42553).
pub const LEG_RETURN_RATE_QUOTE_PRICING_MODEL: u32 = 42553;
/// LegReturnRateCashFlowType(42554).
pub const LEG_RETURN_RATE_CASH_FLOW_TYPE: u32 = 42554;
/// LegReturnRateValuationTimeType(42555).
pub const LEG_RETURN_RATE_VALUATION_TIME_TYPE: u32 = 42555;
/// LegReturnRateValuationTime(42556).
pub const LEG_RETURN_RATE_VALUATION_TIME: u32 = 42556;
/// LegReturnRateValuationTimeBusinessCenter(42557).
pub const LEG_RETURN_RATE_VALUATION_TIME_BUSINESS_CENTER: u32 = 42557;
/// LegReturnRateValuationPriceOption(42558).
pub const LEG_RETURN_RATE_VALUATION_PRICE_OPTION: u32 = 42558;
/// LegReturnRateFinalPriceFallback(42559).
pub const LEG_RETURN_RATE_FINAL_PRICE_FALLBACK: u32 = 42559;
/// NoLegReturnRateInformationSources(42560).
pub const NO_LEG_RETURN_RATE_INFORMATION_SOURCES: u32 = 42560;
/// LegReturnRateInformationSource(42561).
pub const LEG_RETURN_RATE_INFORMATION_SOURCE: u32 = 42561;
/// LegReturnRateReferencePage(42562).
pub const LEG_RETURN_RATE_REFERENCE_PAGE: u32 = 42562;
/// LegReturnRateReferencePageHeading(42563).
pub const LEG_RETURN_RATE_REFERENCE_PAGE_HEADING: u32 = 42563;
/// NoLegReturnRatePrices(42564).
pub const NO_LEG_RETURN_RATE_PRICES: u32 = 42564;
/// LegReturnRatePriceBasis(42565).
pub const LEG_RETURN_RATE_PRICE_BASIS: u32 = 42565;
/// LegReturnRatePrice(42566).
pub const LEG_RETURN_RATE_PRICE: u32 = 42566;
/// LegReturnRatePriceCurrency(42567).
pub const LEG_RETURN_RATE_PRICE_CURRENCY: u32 = 42567;
/// LegReturnRatePriceType(42568).
pub const LEG_RETURN_RATE_PRICE_TYPE: u32 = 42568;
/// NoLegReturnRateValuationDateBusinessCenters(42569).
pub const NO_LEG_RETURN_RATE_VALUATION_DATE_BUSINESS_CENTERS: u32 = 42569;
/// LegReturnRateValuationDateBusinessCenter(42570).
pub const LEG_RETURN_RATE_VALUATION_DATE_BUSINESS_CENTER: u32 = 42570;
/// NoLegReturnRateValuationDates(42571).
pub const NO_LEG_RETURN_RATE_VALUATION_DATES: u32 = 42571;
/// LegReturnRateValuationDate(42572).
pub const LEG_RETURN_RATE_VALUATION_DATE: u32 = 42572;
/// LegReturnRateValuationDateType(42573).
pub const LEG_RETURN_RATE_VALUATION_DATE_TYPE: u32 = 42573;
/// LegSettlMethodElectionDateUnadjusted(42574).
pub const LEG_SETTL_METHOD_ELECTION_DATE_UNADJUSTED: u32 = 42574;
/// LegSettlMethodElectionDateBusinessDayConvention(42575).
pub const LEG_SETTL_METHOD_ELECTION_DATE_BUSINESS_DAY_CONVENTION: u32 = 42575;
/// LegSettlMethodElectionDateRelativeTo(42576).
pub const LEG_SETTL_METHOD_ELECTION_DATE_RELATIVE_TO: u32 = 42576;
/// LegSettlMethodElectionDateOffsetPeriod(42577).
pub const LEG_SETTL_METHOD_ELECTION_DATE_OFFSET_PERIOD: u32 = 42577;
/// LegSettlMethodElectionDateOffsetUnit(42578).
pub const LEG_SETTL_METHOD_ELECTION_DATE_OFFSET_UNIT: u32 = 42578;
/// LegSettlMethodElectionDateOffsetDayType(42579).
pub const LEG_SETTL_METHOD_ELECTION_DATE_OFFSET_DAY_TYPE: u32 = 42579;
/// LegSettlMethodElectionDateAdjusted(42580).
pub const LEG_SETTL_METHOD_ELECTION_DATE_ADJUSTED: u32 = 42580;
/// NoLegSettlMethodElectionDateBusinessCenters(42581).
pub const NO_LEG_SETTL_METHOD_ELECTION_DATE_BUSINESS_CENTERS: u32 = 42581;
/// LegSettlMethodElectionDateBusinessCenter(42582).
pub const LEG_SETTL_METHOD_ELECTION_DATE_BUSINESS_CENTER: u32 = 42582;
/// LegStreamVersion(42583).
pub const LEG_STREAM_VERSION: u32 = 42583;
/// LegStreamVersionEffectiveDate(42584).
pub const LEG_STREAM_VERSION_EFFECTIVE_DATE: u32 = 42584;
/// LegStreamNotionalDeterminationMethod(42585).
pub const LEG_STREAM_NOTIONAL_DETERMINATION_METHOD: u32 = 42585;
/// LegStreamNotionalAdjustments(42586).
pub const LEG_STREAM_NOTIONAL_ADJUSTMENTS: u32 = 42586;
/// StreamCommodityDeliveryPricingRegion(42587).
pub const STREAM_COMMODITY_DELIVERY_PRICING_REGION: u32 = 42587;
/// LegStreamCommodityDeliveryPricingRegion(42588).
pub const LEG_STREAM_COMMODITY_DELIVERY_PRICING_REGION: u32 = 42588;
/// UnderlyingStreamCommodityDeliveryPricingRegion(42589).
pub const UNDERLYING_STREAM_COMMODITY_DELIVERY_PRICING_REGION: u32 = 42589;
/// SettlMethodElectingPartySide(42590).
pub const SETTL_METHOD_ELECTING_PARTY_SIDE: u32 = 42590;
/// MakeWholeDate(42591).
pub const MAKE_WHOLE_DATE: u32 = 42591;
/// MakeWholeAmount(42592).
pub const MAKE_WHOLE_AMOUNT: u32 = 42592;
/// MakeWholeBenchmarkCurveName(42593).
pub const MAKE_WHOLE_BENCHMARK_CURVE_NAME: u32 = 42593;
/// MakeWholeBenchmarkCurvePoint(42594).
pub const MAKE_WHOLE_BENCHMARK_CURVE_POINT: u32 = 42594;
/// MakeWholeRecallSpread(42595).
pub const MAKE_WHOLE_RECALL_SPREAD: u32 = 42595;
/// MakeWholeBenchmarkQuote(42596).
pub const MAKE_WHOLE_BENCHMARK_QUOTE: u32 = 42596;
/// MakeWholeInterpolationMethod(42597).
pub const MAKE_WHOLE_INTERPOLATION_METHOD: u32 = 42597;
/// PaymentAmountRelativeTo(42598).
pub const PAYMENT_AMOUNT_RELATIVE_TO: u32 = 42598;
/// PaymentAmountDeterminationMethod(42599).
pub const PAYMENT_AMOUNT_DETERMINATION_METHOD: u32 = 42599;
/// PaymentStreamCashSettlIndicator(42600).
pub const PAYMENT_STREAM_CASH_SETTL_INDICATOR: u32 = 42600;
/// PaymentStreamCompoundingXIDRef(42601).
pub const PAYMENT_STREAM_COMPOUNDING_X_ID_REF: u32 = 42601;
/// PaymentStreamCompoundingSpread(42602).
pub const PAYMENT_STREAM_COMPOUNDING_SPREAD: u32 = 42602;
/// PaymentStreamInterpolationMethod(42603).
pub const PAYMENT_STREAM_INTERPOLATION_METHOD: u32 = 42603;
/// PaymentStreamInterpolationPeriod(42604).
pub const PAYMENT_STREAM_INTERPOLATION_PERIOD: u32 = 42604;
/// PaymentStreamCompoundingFixedRate(42605).
pub const PAYMENT_STREAM_COMPOUNDING_FIXED_RATE: u32 = 42605;
/// NoPaymentStreamCompoundingDates(42606).
pub const NO_PAYMENT_STREAM_COMPOUNDING_DATES: u32 = 42606;
/// PaymentStreamCompoundingDate(42607).
pub const PAYMENT_STREAM_COMPOUNDING_DATE: u32 = 42607;
/// PaymentStreamCompoundingDateType(42608).
pub const PAYMENT_STREAM_COMPOUNDING_DATE_TYPE: u32 = 42608;
/// PaymentStreamCompoundingDatesBusinessDayConvention(42609).
pub const PAYMENT_STREAM_COMPOUNDING_DATES_BUSINESS_DAY_CONVENTION: u32 = 42609;
/// PaymentStreamCompoundingDatesRelativeTo(42610).
pub const PAYMENT_STREAM_COMPOUNDING_DATES_RELATIVE_TO: u32 = 42610;
/// PaymentStreamCompoundingDatesOffsetPeriod(42611).
pub const PAYMENT_STREAM_COMPOUNDING_DATES_OFFSET_PERIOD: u32 = 42611;
/// PaymentStreamCompoundingDatesOffsetUnit(42612).
pub const PAYMENT_STREAM_COMPOUNDING_DATES_OFFSET_UNIT: u32 = 42612;
/// PaymentStreamCompoundingDatesOffsetDayType(42613).
pub const PAYMENT_STREAM_COMPOUNDING_DATES_OFFSET_DAY_TYPE: u32 = 42613;
/// PaymentStreamCompoundingPeriodSkip(42614).
pub const PAYMENT_STREAM_COMPOUNDING_PERIOD_SKIP: u32 = 42614;
/// PaymentStreamCompoundingFrequencyPeriod(42615).
pub const PAYMENT_STREAM_COMPOUNDING_FREQUENCY_PERIOD: u32 = 42615;
/// PaymentStreamCompoundingFrequencyUnit(42616).
pub const PAYMENT_STREAM_COMPOUNDING_FREQUENCY_UNIT: u32 = 42616;
/// PaymentStreamCompoundingRollConvention(42617).
pub const PAYMENT_STREAM_COMPOUNDING_ROLL_CONVENTION: u32 = 42617;
/// PaymentStreamBoundsFirstDateUnadjusted(42618).
pub const PAYMENT_STREAM_BOUNDS_FIRST_DATE_UNADJUSTED: u32 = 42618;
/// PaymentStreamBoundsLastDateUnadjusted(42619).
pub const PAYMENT_STREAM_BOUNDS_LAST_DATE_UNADJUSTED: u32 = 42619;
/// NoPaymentStreamCompoundingDatesBusinessCenters(42620).
pub const NO_PAYMENT_STREAM_COMPOUNDING_DATES_BUSINESS_CENTERS: u32 = 42620;
/// PaymentStreamCompoundingDatesBusinessCenter(42621).
pub const PAYMENT_STREAM_COMPOUNDING_DATES_BUSINESS_CENTER: u32 = 42621;
/// PaymentStreamCompoundingEndDateUnadjusted(42622).
pub const PAYMENT_STREAM_COMPOUNDING_END_DATE_UNADJUSTED: u32 = 42622;
/// PaymentStreamCompoundingEndDateRelativeTo(42623).
pub const PAYMENT_STREAM_COMPOUNDING_END_DATE_RELATIVE_TO: u32 = 42623;
/// PaymentStreamCompoundingEndDateOffsetPeriod(42624).
pub const PAYMENT_STREAM_COMPOUNDING_END_DATE_OFFSET_PERIOD: u32 = 42624;
/// PaymentStreamCompoundingEndDateOffsetUnit(42625).
pub const PAYMENT_STREAM_COMPOUNDING_END_DATE_OFFSET_UNIT: u32 = 42625;
/// PaymentStreamCompoundingEndDateOffsetDayType(42626).
pub const PAYMENT_STREAM_COMPOUNDING_END_DATE_OFFSET_DAY_TYPE: u32 = 42626;
/// PaymentStreamCompoundingEndDateAdjusted(42627).
pub const PAYMENT_STREAM_COMPOUNDING_END_DATE_ADJUSTED: u32 = 42627;
/// PaymentStreamCompoundingRateIndex(42628).
pub const PAYMENT_STREAM_COMPOUNDING_RATE_INDEX: u32 = 42628;
/// PaymentStreamCompoundingRateIndexCurvePeriod(42629).
pub const PAYMENT_STREAM_COMPOUNDING_RATE_INDEX_CURVE_PERIOD: u32 = 42629;
/// PaymentStreamCompoundingRateIndexCurveUnit(42630).
pub const PAYMENT_STREAM_COMPOUNDING_RATE_INDEX_CURVE_UNIT: u32 = 42630;
/// PaymentStreamCompoundingRateMultiplier(42631).
pub const PAYMENT_STREAM_COMPOUNDING_RATE_MULTIPLIER: u32 = 42631;
/// PaymentStreamCompoundingRateSpread(42632).
pub const PAYMENT_STREAM_COMPOUNDING_RATE_SPREAD: u32 = 42632;
/// PaymentStreamCompoundingRateSpreadPositionType(42633).
pub const PAYMENT_STREAM_COMPOUNDING_RATE_SPREAD_POSITION_TYPE: u32 = 42633;
/// PaymentStreamCompoundingRateTreatment(42634).
pub const PAYMENT_STREAM_COMPOUNDING_RATE_TREATMENT: u32 = 42634;
/// PaymentStreamCompoundingCapRate(42635).
pub const PAYMENT_STREAM_COMPOUNDING_CAP_RATE: u32 = 42635;
/// PaymentStreamCompoundingCapRateBuySide(42636).
pub const PAYMENT_STREAM_COMPOUNDING_CAP_RATE_BUY_SIDE: u32 = 42636;
/// PaymentStreamCompoundingCapRateSellSide(42637).
pub const PAYMENT_STREAM_COMPOUNDING_CAP_RATE_SELL_SIDE: u32 = 42637;
/// PaymentStreamCompoundingFloorRate(42638).
pub const PAYMENT_STREAM_COMPOUNDING_FLOOR_RATE: u32 = 42638;
/// PaymentStreamCompoundingFloorRateBuySide(42639).
pub const PAYMENT_STREAM_COMPOUNDING_FLOOR_RATE_BUY_SIDE: u32 = 42639;
/// PaymentStreamCompoundingFloorRateSellSide(42640).
pub const PAYMENT_STREAM_COMPOUNDING_FLOOR_RATE_SELL_SIDE: u32 = 42640;
/// PaymentStreamCompoundingInitialRate(42641).
pub const PAYMENT_STREAM_COMPOUNDING_INITIAL_RATE: u32 = 42641;
/// PaymentStreamCompoundingFinalRateRoundingDirection(42642).
pub const PAYMENT_STREAM_COMPOUNDING_FINAL_RATE_ROUNDING_DIRECTION: u32 = 42642;
/// PaymentStreamCompoundingFinalRatePrecision(42643).
pub const PAYMENT_STREAM_COMPOUNDING_FINAL_RATE_PRECISION: u32 = 42643;
/// PaymentStreamCompoundingAveragingMethod(42644).
pub const PAYMENT_STREAM_COMPOUNDING_AVERAGING_METHOD: u32 = 42644;
/// PaymentStreamCompoundingNegativeRateTreatment(42645).
pub const PAYMENT_STREAM_COMPOUNDING_NEGATIVE_RATE_TREATMENT: u32 = 42645;
/// PaymentStreamCompoundingStartDateUnadjusted(42646).
pub const PAYMENT_STREAM_COMPOUNDING_START_DATE_UNADJUSTED: u32 = 42646;
/// PaymentStreamCompoundingStartDateRelativeTo(42647).
pub const PAYMENT_STREAM_COMPOUNDING_START_DATE_RELATIVE_TO: u32 = 42647;
/// PaymentStreamCompoundingStartDateOffsetPeriod(42648).
pub const PAYMENT_STREAM_COMPOUNDING_START_DATE_OFFSET_PERIOD: u32 = 42648;
/// PaymentStreamCompoundingStartDateOffsetUnit(42649).
pub const PAYMENT_STREAM_COMPOUNDING_START_DATE_OFFSET_UNIT: u32 = 42649;
/// PaymentStreamCompoundingStartDateOffsetDayType(42650).
pub const PAYMENT_STREAM_COMPOUNDING_START_DATE_OFFSET_DAY_TYPE: u32 = 42650;
/// PaymentStreamCompoundingStartDateAdjusted(42651).
pub const PAYMENT_STREAM_COMPOUNDING_START_DATE_ADJUSTED: u32 = 42651;
/// PaymentStreamFormulaImageLength(42652).
pub const PAYMENT_STREAM_FORMULA_IMAGE_LENGTH: u32 = 42652;
/// PaymentStreamFormulaImage(42653).
pub const PAYMENT_STREAM_FORMULA_IMAGE: u32 = 42653;
/// PaymentStreamFinalPricePaymentDateUnadjusted(42654).
pub const PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_UNADJUSTED: u32 = 42654;
/// PaymentStreamFinalPricePaymentDateRelativeTo(42655).
pub const PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_RELATIVE_TO: u32 = 42655;
/// PaymentStreamFinalPricePaymentDateOffsetfPeriod(42656).
pub const PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_OFFSETF_PERIOD: u32 = 42656;
/// PaymentStreamFinalPricePaymentDateOffsetUnit(42657).
pub const PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_OFFSET_UNIT: u32 = 42657;
/// PaymentStreamFinalPricePaymentDateOffsetDayType(42658).
pub const PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42658;
/// PaymentStreamFinalPricePaymentDateAdjusted(42659).
pub const PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_ADJUSTED: u32 = 42659;
/// NoPaymentStreamFixingDates(42660).
pub const NO_PAYMENT_STREAM_FIXING_DATES: u32 = 42660;
/// PaymentStreamFixingDate(42661).
pub const PAYMENT_STREAM_FIXING_DATE: u32 = 42661;
/// PaymentStreamFixingDateType(42662).
pub const PAYMENT_STREAM_FIXING_DATE_TYPE: u32 = 42662;
/// PaymentStreamFirstObservationDateUnadjusted(42663).
pub const PAYMENT_STREAM_FIRST_OBSERVATION_DATE_UNADJUSTED: u32 = 42663;
/// PaymentStreamFirstObservationDateRelativeTo(42664).
pub const PAYMENT_STREAM_FIRST_OBSERVATION_DATE_RELATIVE_TO: u32 = 42664;
/// PaymentStreamFirstObservationDateOffsetDayType(42665).
pub const PAYMENT_STREAM_FIRST_OBSERVATION_DATE_OFFSET_DAY_TYPE: u32 = 42665;
/// PaymentStreamFirstObservationDateAdjusted(42666).
pub const PAYMENT_STREAM_FIRST_OBSERVATION_DATE_ADJUSTED: u32 = 42666;
/// PaymentStreamUnderlierRefID(42667).
pub const PAYMENT_STREAM_UNDERLIER_REF_ID: u32 = 42667;
/// ReturnRateNotionalReset(42668).
pub const RETURN_RATE_NOTIONAL_RESET: u32 = 42668;
/// PaymentStreamLinkInitialLevel(42669).
pub const PAYMENT_STREAM_LINK_INITIAL_LEVEL: u32 = 42669;
/// PaymentStreamLinkClosingLevelIndicator(42670).
pub const PAYMENT_STREAM_LINK_CLOSING_LEVEL_INDICATOR: u32 = 42670;
/// PaymentStreamLinkExpiringLevelIndicator(42671).
pub const PAYMENT_STREAM_LINK_EXPIRING_LEVEL_INDICATOR: u32 = 42671;
/// PaymentStreamLinkEstimatedTradingDays(42672).
pub const PAYMENT_STREAM_LINK_ESTIMATED_TRADING_DAYS: u32 = 42672;
/// PaymentStreamLinkStrikePrice(42673).
pub const PAYMENT_STREAM_LINK_STRIKE_PRICE: u32 = 42673;
/// PaymentStreamLinkStrikePriceType(42674).
pub const PAYMENT_STREAM_LINK_STRIKE_PRICE_TYPE: u32 = 42674;
/// PaymentStreamLinkMaximumBoundary(42675).
pub const PAYMENT_STREAM_LINK_MAXIMUM_BOUNDARY: u32 = 42675;
/// PaymentStreamLinkMinimumBoundary(42676).
pub const PAYMENT_STREAM_LINK_MINIMUM_BOUNDARY: u32 = 42676;
/// PaymentStreamLinkNumberOfDataSeries(42677).
pub const PAYMENT_STREAM_LINK_NUMBER_OF_DATA_SERIES: u32 = 42677;
/// PaymentStreamVarianceUnadjustedCap(42678).
pub const PAYMENT_STREAM_VARIANCE_UNADJUSTED_CAP: u32 = 42678;
/// PaymentStreamRealizedVarianceMethod(42679).
pub const PAYMENT_STREAM_REALIZED_VARIANCE_METHOD: u32 = 42679;
/// PaymentStreamDaysAdjustmentIndicator(42680).
pub const PAYMENT_STREAM_DAYS_ADJUSTMENT_INDICATOR: u32 = 42680;
/// PaymentStreamNearestExchangeContractRefID(42681).
pub const PAYMENT_STREAM_NEAREST_EXCHANGE_CONTRACT_REF_ID: u32 = 42681;
/// PaymentStreamVegaNotionalAmount(42682).
pub const PAYMENT_STREAM_VEGA_NOTIONAL_AMOUNT: u32 = 42682;
/// NoPaymentStreamFormulas(42683).
pub const NO_PAYMENT_STREAM_FORMULAS: u32 = 42683;
/// PaymentStreamFormula(42684).
pub const PAYMENT_STREAM_FORMULA: u32 = 42684;
/// PaymentStreamFormulaDesc(42685).
pub const PAYMENT_STREAM_FORMULA_DESC: u32 = 42685;
/// PaymentStreamFormulaCurrency(42686).
pub const PAYMENT_STREAM_FORMULA_CURRENCY: u32 = 42686;
/// PaymentStreamFormulaCurrencyDeterminationMethod(42687).
pub const PAYMENT_STREAM_FORMULA_CURRENCY_DETERMINATION_METHOD: u32 = 42687;
/// PaymentStreamFormulaReferenceAmount(42688).
pub const PAYMENT_STREAM_FORMULA_REFERENCE_AMOUNT: u32 = 42688;
/// PaymentStubEndDateUnadjusted(42689).
pub const PAYMENT_STUB_END_DATE_UNADJUSTED: u32 = 42689;
/// PaymentStubEndDateBusinessDayConvention(42690).
pub const PAYMENT_STUB_END_DATE_BUSINESS_DAY_CONVENTION: u32 = 42690;
/// PaymentStubEndDateRelativeTo(42691).
pub const PAYMENT_STUB_END_DATE_RELATIVE_TO: u32 = 42691;
/// PaymentStubEndDateOffsetPeriod(42692).
pub const PAYMENT_STUB_END_DATE_OFFSET_PERIOD: u32 = 42692;
/// PaymentStubEndDateOffsetUnit(42693).
pub const PAYMENT_STUB_END_DATE_OFFSET_UNIT: u32 = 42693;
/// PaymentStubEndDateOffsetDayType(42694).
pub const PAYMENT_STUB_END_DATE_OFFSET_DAY_TYPE: u32 = 42694;
/// PaymentStubEndDateAdjusted(42695).
pub const PAYMENT_STUB_END_DATE_ADJUSTED: u32 = 42695;
/// NoPaymentStubEndDateBusinessCenters(42696).
pub const NO_PAYMENT_STUB_END_DATE_BUSINESS_CENTERS: u32 = 42696;
/// PaymentStubEndDateBusinessCenter(42697).
pub const PAYMENT_STUB_END_DATE_BUSINESS_CENTER: u32 = 42697;
/// PaymentStubStartDateUnadjusted(42698).
pub const PAYMENT_STUB_START_DATE_UNADJUSTED: u32 = 42698;
/// PaymentStubStartDateBusinessDayConvention(42699).
pub const PAYMENT_STUB_START_DATE_BUSINESS_DAY_CONVENTION: u32 = 42699;
/// PaymentStubStartDateRelativeTo(42700).
pub const PAYMENT_STUB_START_DATE_RELATIVE_TO: u32 = 42700;
/// PaymentStubStartDateOffsetPeriod(42701).
pub const PAYMENT_STUB_START_DATE_OFFSET_PERIOD: u32 = 42701;
/// PaymentStubStartDateOffsetUnit(42702).
pub const PAYMENT_STUB_START_DATE_OFFSET_UNIT: u32 = 42702;
/// PaymentStubStartDateOffsetDayType(42703).
pub const PAYMENT_STUB_START_DATE_OFFSET_DAY_TYPE: u32 = 42703;
/// PaymentStubStartDateAdjusted(42704).
pub const PAYMENT_STUB_START_DATE_ADJUSTED: u32 = 42704;
/// NoPaymentStubStartDateBusinessCenters(42705).
pub const NO_PAYMENT_STUB_START_DATE_BUSINESS_CENTERS: u32 = 42705;
/// PaymentStubStartDateBusinessCenter(42706).
pub const PAYMENT_STUB_START_DATE_BUSINESS_CENTER: u32 = 42706;
/// ProvisionBreakFeeElection(42707).
pub const PROVISION_BREAK_FEE_ELECTION: u32 = 42707;
/// ProvisionBreakFeeRate(42708).
pub const PROVISION_BREAK_FEE_RATE: u32 = 42708;
/// NoReturnRateDates(42709).
pub const NO_RETURN_RATE_DATES: u32 = 42709;
/// ReturnRateDateMode(42710).
pub const RETURN_RATE_DATE_MODE: u32 = 42710;
/// ReturnRateValuationDateRelativeTo(42711).
pub const RETURN_RATE_VALUATION_DATE_RELATIVE_TO: u32 = 42711;
/// ReturnRateValuationDateOffsetPeriod(42712).
pub const RETURN_RATE_VALUATION_DATE_OFFSET_PERIOD: u32 = 42712;
/// ReturnRateValuationDateOffsetUnit(42713).
pub const RETURN_RATE_VALUATION_DATE_OFFSET_UNIT: u32 = 42713;
/// ReturnRateValuationDateOffsetDayType(42714).
pub const RETURN_RATE_VALUATION_DATE_OFFSET_DAY_TYPE: u32 = 42714;
/// ReturnRateValuationStartDateUnadjusted(42715).
pub const RETURN_RATE_VALUATION_START_DATE_UNADJUSTED: u32 = 42715;
/// ReturnRateValuationStartDateRelativeTo(42716).
pub const RETURN_RATE_VALUATION_START_DATE_RELATIVE_TO: u32 = 42716;
/// ReturnRateValuationStartDateOffsetPeriod(42717).
pub const RETURN_RATE_VALUATION_START_DATE_OFFSET_PERIOD: u32 = 42717;
/// ReturnRateValuationStartDateOffsetUnit(42718).
pub const RETURN_RATE_VALUATION_START_DATE_OFFSET_UNIT: u32 = 42718;
/// ReturnRateValuationStartDateOffsetDayType(42719).
pub const RETURN_RATE_VALUATION_START_DATE_OFFSET_DAY_TYPE: u32 = 42719;
/// ReturnRateValuationStartDateAdjusted(42720).
pub const RETURN_RATE_VALUATION_START_DATE_ADJUSTED: u32 = 42720;
/// ReturnRateValuationEndDateUnadjusted(42721).
pub const RETURN_RATE_VALUATION_END_DATE_UNADJUSTED: u32 = 42721;
/// ReturnRateValuationEndDateRelativeTo(42722).
pub const RETURN_RATE_VALUATION_END_DATE_RELATIVE_TO: u32 = 42722;
/// ReturnRateValuationEndDateOffsetPeriod(42723).
pub const RETURN_RATE_VALUATION_END_DATE_OFFSET_PERIOD: u32 = 42723;
/// ReturnRateValuationEndDateOffsetUnit(42724).
pub const RETURN_RATE_VALUATION_END_DATE_OFFSET_UNIT: u32 = 42724;
/// ReturnRateValuationEndDateOffsetDayType(42725).
pub const RETURN_RATE_VALUATION_END_DATE_OFFSET_DAY_TYPE: u32 = 42725;
/// ReturnRateValuationEndDateAdjusted(42726).
pub const RETURN_RATE_VALUATION_END_DATE_ADJUSTED: u32 = 42726;
/// ReturnRateValuationFrequencyPeriod(42727).
pub const RETURN_RATE_VALUATION_FREQUENCY_PERIOD: u32 = 42727;
/// ReturnRateValuationFrequencyUnit(42728).
pub const RETURN_RATE_VALUATION_FREQUENCY_UNIT: u32 = 42728;
/// ReturnRateValuationFrequencyRollConvention(42729).
pub const RETURN_RATE_VALUATION_FREQUENCY_ROLL_CONVENTION: u32 = 42729;
/// ReturnRateValuationDateBusinessDayConvention(42730).
pub const RETURN_RATE_VALUATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 42730;
/// NoReturnRateFXConversions(42731).
pub const NO_RETURN_RATE_FX_CONVERSIONS: u32 = 42731;
/// ReturnRateFXCurrencySymbol(42732).
pub const RETURN_RATE_FX_CURRENCY_SYMBOL: u32 = 42732;
/// ReturnRateFXRate(42733).
pub const RETURN_RATE_FX_RATE: u32 = 42733;
/// ReturnRateFXRateCalc(42734).
pub const RETURN_RATE_FX_RATE_CALC: u32 = 42734;
/// NoReturnRates(42735).
pub const NO_RETURN_RATES: u32 = 42735;
/// ReturnRatePriceSequence(42736).
pub const RETURN_RATE_PRICE_SEQUENCE: u32 = 42736;
/// ReturnRateCommissionBasis(42737).
pub const RETURN_RATE_COMMISSION_BASIS: u32 = 42737;
/// ReturnRateCommissionAmount(42738).
pub const RETURN_RATE_COMMISSION_AMOUNT: u32 = 42738;
/// ReturnRateCommissionCurrency(42739).
pub const RETURN_RATE_COMMISSION_CURRENCY: u32 = 42739;
/// ReturnRateTotalCommissionPerTrade(42740).
pub const RETURN_RATE_TOTAL_COMMISSION_PER_TRADE: u32 = 42740;
/// ReturnRateDeterminationMethod(42741).
pub const RETURN_RATE_DETERMINATION_METHOD: u32 = 42741;
/// ReturnRateAmountRelativeTo(42742).
pub const RETURN_RATE_AMOUNT_RELATIVE_TO: u32 = 42742;
/// ReturnRateQuoteMeasureType(42743).
pub const RETURN_RATE_QUOTE_MEASURE_TYPE: u32 = 42743;
/// ReturnRateQuoteUnits(42744).
pub const RETURN_RATE_QUOTE_UNITS: u32 = 42744;
/// ReturnRateQuoteMethod(42745).
pub const RETURN_RATE_QUOTE_METHOD: u32 = 42745;
/// ReturnRateQuoteCurrency(42746).
pub const RETURN_RATE_QUOTE_CURRENCY: u32 = 42746;
/// ReturnRateQuoteCurrencyType(42747).
pub const RETURN_RATE_QUOTE_CURRENCY_TYPE: u32 = 42747;
/// ReturnRateQuoteTimeType(42748).
pub const RETURN_RATE_QUOTE_TIME_TYPE: u32 = 42748;
/// ReturnRateQuoteTime(42749).
pub const RETURN_RATE_QUOTE_TIME: u32 = 42749;
/// ReturnRateQuoteDate(42750).
pub const RETURN_RATE_QUOTE_DATE: u32 = 42750;
/// ReturnRateQuoteExpirationTime(42751).
pub const RETURN_RATE_QUOTE_EXPIRATION_TIME: u32 = 42751;
/// ReturnRateQuoteBusinessCenter(42752).
pub const RETURN_RATE_QUOTE_BUSINESS_CENTER: u32 = 42752;
/// ReturnRateQuoteExchange(42753).
pub const RETURN_RATE_QUOTE_EXCHANGE: u32 = 42753;
/// ReturnRateQuotePricingModel(42754).
pub const RETURN_RATE_QUOTE_PRICING_MODEL: u32 = 42754;
/// ReturnRateCashFlowType(42755).
pub const RETURN_RATE_CASH_FLOW_TYPE: u32 = 42755;
/// ReturnRateValuationTimeType(42756).
pub const RETURN_RATE_VALUATION_TIME_TYPE: u32 = 42756;
/// ReturnRateValuationTime(42757).
pub const RETURN_RATE_VALUATION_TIME: u32 = 42757;
/// ReturnRateValuationTimeBusinessCenter(42758).
pub const RETURN_RATE_VALUATION_TIME_BUSINESS_CENTER: u32 = 42758;
/// ReturnRateValuationPriceOption(42759).
pub const RETURN_RATE_VALUATION_PRICE_OPTION: u32 = 42759;
/// ReturnRateFinalPriceFallback(42760).
pub const RETURN_RATE_FINAL_PRICE_FALLBACK: u32 = 42760;
/// NoReturnRateInformationSources(42761).
pub const NO_RETURN_RATE_INFORMATION_SOURCES: u32 = 42761;
/// ReturnRateInformationSource(42762).
pub const RETURN_RATE_INFORMATION_SOURCE: u32 = 42762;
/// ReturnRateReferencePage(42763).
pub const RETURN_RATE_REFERENCE_PAGE: u32 = 42763;
/// ReturnRateReferencePageHeading(42764).
pub const RETURN_RATE_REFERENCE_PAGE_HEADING: u32 = 42764;
/// NoReturnRatePrices(42765).
pub const NO_RETURN_RATE_PRICES: u32 = 42765;
/// ReturnRatePriceBasis(42766).
pub const RETURN_RATE_PRICE_BASIS: u32 = 42766;
/// ReturnRatePrice(42767).
pub const RETURN_RATE_PRICE: u32 = 42767;
/// ReturnRatePriceCurrency(42768).
pub const RETURN_RATE_PRICE_CURRENCY: u32 = 42768;
/// ReturnRatePriceType(42769).
pub const RETURN_RATE_PRICE_TYPE: u32 = 42769;
/// NoReturnRateValuationDateBusinessCenters(42770).
pub const NO_RETURN_RATE_VALUATION_DATE_BUSINESS_CENTERS: u32 = 42770;
/// ReturnRateValuationDateBusinessCenter(42771).
pub const RETURN_RATE_VALUATION_DATE_BUSINESS_CENTER: u32 = 42771;
/// NoReturnRateValuationDates(42772).
pub const NO_RETURN_RATE_VALUATION_DATES: u32 = 42772;
/// ReturnRateValuationDate(42773).
pub const RETURN_RATE_VALUATION_DATE: u32 = 42773;
/// ReturnRateValuationDateType(42774).
pub const RETURN_RATE_VALUATION_DATE_TYPE: u32 = 42774;
/// NoSettlMethodElectionDateBusinessCenters(42775).
pub const NO_SETTL_METHOD_ELECTION_DATE_BUSINESS_CENTERS: u32 = 42775;
/// SettlMethodElectionDateBusinessCenter(42776).
pub const SETTL_METHOD_ELECTION_DATE_BUSINESS_CENTER: u32 = 42776;
/// SettlMethodElectionDateUnadjusted(42777).
pub const SETTL_METHOD_ELECTION_DATE_UNADJUSTED: u32 = 42777;
/// SettlMethodElectionDateBusinessDayConvention(42778).
pub const SETTL_METHOD_ELECTION_DATE_BUSINESS_DAY_CONVENTION: u32 = 42778;
/// SettlMethodElectionDateRelativeTo(42779).
pub const SETTL_METHOD_ELECTION_DATE_RELATIVE_TO: u32 = 42779;
/// SettlMethodElectionDateOffsetPeriod(42780).
pub const SETTL_METHOD_ELECTION_DATE_OFFSET_PERIOD: u32 = 42780;
/// SettlMethodElectionDateOffsetUnit(42781).
pub const SETTL_METHOD_ELECTION_DATE_OFFSET_UNIT: u32 = 42781;
/// SettlMethodElectionDateOffsetDayType(42782).
pub const SETTL_METHOD_ELECTION_DATE_OFFSET_DAY_TYPE: u32 = 42782;
/// SettlMethodElectionDateAdjusted(42783).
pub const SETTL_METHOD_ELECTION_DATE_ADJUSTED: u32 = 42783;
/// StreamVersion(42784).
pub const STREAM_VERSION: u32 = 42784;
/// StreamVersionEffectiveDate(42785).
pub const STREAM_VERSION_EFFECTIVE_DATE: u32 = 42785;
/// StreamNotionalDeterminationMethod(42786).
pub const STREAM_NOTIONAL_DETERMINATION_METHOD: u32 = 42786;
/// StreamNotionalAdjustments(42787).
pub const STREAM_NOTIONAL_ADJUSTMENTS: u32 = 42787;
/// NoUnderlyingCashSettlDateBusinessCenters(42788).
pub const NO_UNDERLYING_CASH_SETTL_DATE_BUSINESS_CENTERS: u32 = 42788;
/// UnderlyingCashSettlDateBusinessCenter(42789).
pub const UNDERLYING_CASH_SETTL_DATE_BUSINESS_CENTER: u32 = 42789;
/// UnderlyingCashSettlDateUnadjusted(42790).
pub const UNDERLYING_CASH_SETTL_DATE_UNADJUSTED: u32 = 42790;
/// UnderlyingCashSettlDateBusinessDayConvention(42791).
pub const UNDERLYING_CASH_SETTL_DATE_BUSINESS_DAY_CONVENTION: u32 = 42791;
/// UnderlyingCashSettlDateRelativeTo(42792).
pub const UNDERLYING_CASH_SETTL_DATE_RELATIVE_TO: u32 = 42792;
/// UnderlyingCashSettlDateOffsetPeriod(42793).
pub const UNDERLYING_CASH_SETTL_DATE_OFFSET_PERIOD: u32 = 42793;
/// UnderlyingCashSettlDateOffsetUnit(42794).
pub const UNDERLYING_CASH_SETTL_DATE_OFFSET_UNIT: u32 = 42794;
/// UnderlyingCashSettlDateOffsetDayType(42795).
pub const UNDERLYING_CASH_SETTL_DATE_OFFSET_DAY_TYPE: u32 = 42795;
/// UnderlyingCashSettlDateAdjusted(42796).
pub const UNDERLYING_CASH_SETTL_DATE_ADJUSTED: u32 = 42796;
/// UnderlyingCashSettlPriceSource(42797).
pub const UNDERLYING_CASH_SETTL_PRICE_SOURCE: u32 = 42797;
/// UnderlyingCashSettlPriceDefault(42798).
pub const UNDERLYING_CASH_SETTL_PRICE_DEFAULT: u32 = 42798;
/// NoUnderlyingDividendAccrualPaymentDateBusinessCenters(42799).
pub const NO_UNDERLYING_DIVIDEND_ACCRUAL_PAYMENT_DATE_BUSINESS_CENTERS: u32 = 42799;
/// UnderlyingDividendAccrualPaymentDateBusinessCenter(42800).
pub const UNDERLYING_DIVIDEND_ACCRUAL_PAYMENT_DATE_BUSINESS_CENTER: u32 = 42800;
/// UnderlyingDividendFloatingRateIndex(42801).
pub const UNDERLYING_DIVIDEND_FLOATING_RATE_INDEX: u32 = 42801;
/// UnderlyingDividendFloatingRateIndexCurvePeriod(42802).
pub const UNDERLYING_DIVIDEND_FLOATING_RATE_INDEX_CURVE_PERIOD: u32 = 42802;
/// UnderlyingDividendFloatingRateIndexCurveUnit(42803).
pub const UNDERLYING_DIVIDEND_FLOATING_RATE_INDEX_CURVE_UNIT: u32 = 42803;
/// UnderlyingDividendFloatingRateMultiplier(42804).
pub const UNDERLYING_DIVIDEND_FLOATING_RATE_MULTIPLIER: u32 = 42804;
/// UnderlyingDividendFloatingRateSpread(42805).
pub const UNDERLYING_DIVIDEND_FLOATING_RATE_SPREAD: u32 = 42805;
/// UnderlyingDividendFloatingRateSpreadPositionType(42806).
pub const UNDERLYING_DIVIDEND_FLOATING_RATE_SPREAD_POSITION_TYPE: u32 = 42806;
/// UnderlyingDividendFloatingRateTreatment(42807).
pub const UNDERLYING_DIVIDEND_FLOATING_RATE_TREATMENT: u32 = 42807;
/// UnderlyingDividendCapRate(42808).
pub const UNDERLYING_DIVIDEND_CAP_RATE: u32 = 42808;
/// UnderlyingDividendCapRateBuySide(42809).
pub const UNDERLYING_DIVIDEND_CAP_RATE_BUY_SIDE: u32 = 42809;
/// UnderlyingDividendCapRateSellSide(42810).
pub const UNDERLYING_DIVIDEND_CAP_RATE_SELL_SIDE: u32 = 42810;
/// UnderlyingDividendFloorRate(42811).
pub const UNDERLYING_DIVIDEND_FLOOR_RATE: u32 = 42811;
/// UnderlyingDividendFloorRateBuySide(42812).
pub const UNDERLYING_DIVIDEND_FLOOR_RATE_BUY_SIDE: u32 = 42812;
/// UnderlyingDividendFloorRateSellSide(42813).
pub const UNDERLYING_DIVIDEND_FLOOR_RATE_SELL_SIDE: u32 = 42813;
/// UnderlyingDividendInitialRate(42814).
pub const UNDERLYING_DIVIDEND_INITIAL_RATE: u32 = 42814;
/// UnderlyingDividendFinalRateRoundingDirection(42815).
pub const UNDERLYING_DIVIDEND_FINAL_RATE_ROUNDING_DIRECTION: u32 = 42815;
/// UnderlyingDividendFinalRatePrecision(42816).
pub const UNDERLYING_DIVIDEND_FINAL_RATE_PRECISION: u32 = 42816;
/// UnderlyingDividendAveragingMethod(42817).
pub const UNDERLYING_DIVIDEND_AVERAGING_METHOD: u32 = 42817;
/// UnderlyingDividendNegativeRateTreatment(42818).
pub const UNDERLYING_DIVIDEND_NEGATIVE_RATE_TREATMENT: u32 = 42818;
/// UnderlyingDividendAccrualPaymentDateRelativeTo(42819).
pub const UNDERLYING_DIVIDEND_ACCRUAL_PAYMENT_DATE_RELATIVE_TO: u32 = 42819;
/// UnderlyingDividendAccrualPaymentDateOffsetPeriod(42820).
pub const UNDERLYING_DIVIDEND_ACCRUAL_PAYMENT_DATE_OFFSET_PERIOD: u32 = 42820;
/// UnderlyingDividendAccrualPaymentDateOffsetUnit(42821).
pub const UNDERLYING_DIVIDEND_ACCRUAL_PAYMENT_DATE_OFFSET_UNIT: u32 = 42821;
/// UnderlyingDividendAccrualPaymentDateOffsetDayType(42822).
pub const UNDERLYING_DIVIDEND_ACCRUAL_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42822;
/// UnderlyingDividendAccrualPaymentDateUnadjusted(42823).
pub const UNDERLYING_DIVIDEND_ACCRUAL_PAYMENT_DATE_UNADJUSTED: u32 = 42823;
/// UnderlyingDividendAccrualPaymentDateBusinessDayConvention(42824).
pub const UNDERLYING_DIVIDEND_ACCRUAL_PAYMENT_DATE_BUSINESS_DAY_CONVENTION: u32 = 42824;
/// UnderlyingDividendAccrualPaymentDateAdjusted(42825).
pub const UNDERLYING_DIVIDEND_ACCRUAL_PAYMENT_DATE_ADJUSTED: u32 = 42825;
/// UnderlyingDividendReinvestmentIndicator(42826).
pub const UNDERLYING_DIVIDEND_REINVESTMENT_INDICATOR: u32 = 42826;
/// UnderlyingDividendEntitlementEvent(42827).
pub const UNDERLYING_DIVIDEND_ENTITLEMENT_EVENT: u32 = 42827;
/// UnderlyingDividendAmountType(42828).
pub const UNDERLYING_DIVIDEND_AMOUNT_TYPE: u32 = 42828;
/// UnderlyingDividendUnderlierRefID(42829).
pub const UNDERLYING_DIVIDEND_UNDERLIER_REF_ID: u32 = 42829;
/// UnderlyingExtraordinaryDividendPartySide(42830).
pub const UNDERLYING_EXTRAORDINARY_DIVIDEND_PARTY_SIDE: u32 = 42830;
/// UnderlyingExtraordinaryDividendAmountType(42831).
pub const UNDERLYING_EXTRAORDINARY_DIVIDEND_AMOUNT_TYPE: u32 = 42831;
/// UnderlyingExtraordinaryDividendCurrency(42832).
pub const UNDERLYING_EXTRAORDINARY_DIVIDEND_CURRENCY: u32 = 42832;
/// UnderlyingExtraordinaryDividendDeterminationMethod(42833).
pub const UNDERLYING_EXTRAORDINARY_DIVIDEND_DETERMINATION_METHOD: u32 = 42833;
/// UnderlyingDividendAccrualFixedRate(42834).
pub const UNDERLYING_DIVIDEND_ACCRUAL_FIXED_RATE: u32 = 42834;
/// UnderlyingDividendCompoundingMethod(42835).
pub const UNDERLYING_DIVIDEND_COMPOUNDING_METHOD: u32 = 42835;
/// UnderlyingDividendNumOfIndexUnits(42836).
pub const UNDERLYING_DIVIDEND_NUM_OF_INDEX_UNITS: u32 = 42836;
/// UnderlyingDividendCashPercentage(42837).
pub const UNDERLYING_DIVIDEND_CASH_PERCENTAGE: u32 = 42837;
/// UnderlyingDividendCashEquivalentPercentage(42838).
pub const UNDERLYING_DIVIDEND_CASH_EQUIVALENT_PERCENTAGE: u32 = 42838;
/// UnderlyingNonCashDividendTreatment(42839).
pub const UNDERLYING_NON_CASH_DIVIDEND_TREATMENT: u32 = 42839;
/// UnderlyingDividendComposition(42840).
pub const UNDERLYING_DIVIDEND_COMPOSITION: u32 = 42840;
/// UnderlyingSpecialDividendsIndicator(42841).
pub const UNDERLYING_SPECIAL_DIVIDENDS_INDICATOR: u32 = 42841;
/// UnderlyingMaterialDividendsIndicator(42842).
pub const UNDERLYING_MATERIAL_DIVIDENDS_INDICATOR: u32 = 42842;
/// UnderlyingOptionsExchangeDividendsIndicator(42843).
pub const UNDERLYING_OPTIONS_EXCHANGE_DIVIDENDS_INDICATOR: u32 = 42843;
/// UnderlyingAdditionalDividendsIndicator(42844).
pub const UNDERLYING_ADDITIONAL_DIVIDENDS_INDICATOR: u32 = 42844;
/// UnderlyingAllDividendsIndicator(42845).
pub const UNDERLYING_ALL_DIVIDENDS_INDICATOR: u32 = 42845;
/// UnderlyingDividendFXTriggerDateRelativeTo(42846).
pub const UNDERLYING_DIVIDEND_FX_TRIGGER_DATE_RELATIVE_TO: u32 = 42846;
/// UnderlyingDividendFXTriggerDateOffsetPeriod(42847).
pub const UNDERLYING_DIVIDEND_FX_TRIGGER_DATE_OFFSET_PERIOD: u32 = 42847;
/// UnderlyingDividendFXTriggerDateOffsetUnit(42848).
pub const UNDERLYING_DIVIDEND_FX_TRIGGER_DATE_OFFSET_UNIT: u32 = 42848;
/// UnderlyingDividendFXTriggerDateOffsetDayType(42849).
pub const UNDERLYING_DIVIDEND_FX_TRIGGER_DATE_OFFSET_DAY_TYPE: u32 = 42849;
/// UnderlyingDividendFXTriggerDateUnadjusted(42850).
pub const UNDERLYING_DIVIDEND_FX_TRIGGER_DATE_UNADJUSTED: u32 = 42850;
/// UnderlyingDividendFXTriggerDateBusinessDayConvention(42851).
pub const UNDERLYING_DIVIDEND_FX_TRIGGER_DATE_BUSINESS_DAY_CONVENTION: u32 = 42851;
/// UnderlyingDividendFXTriggerDateAdjusted(42852).
pub const UNDERLYING_DIVIDEND_FX_TRIGGER_DATE_ADJUSTED: u32 = 42852;
/// NoUnderlyingDividendFXTriggerDateBusinessCenters(42853).
pub const NO_UNDERLYING_DIVIDEND_FX_TRIGGER_DATE_BUSINESS_CENTERS: u32 = 42853;
/// UnderlyingDividendFXTriggerDateBusinessCenter(42854).
pub const UNDERLYING_DIVIDEND_FX_TRIGGER_DATE_BUSINESS_CENTER: u32 = 42854;
/// NoUnderlyingDividendPayments(42855).
pub const NO_UNDERLYING_DIVIDEND_PAYMENTS: u32 = 42855;
/// UnderlyingDividendPaymentDate(42856).
pub const UNDERLYING_DIVIDEND_PAYMENT_DATE: u32 = 42856;
/// UnderlyingDividendPaymentAmount(42857).
pub const UNDERLYING_DIVIDEND_PAYMENT_AMOUNT: u32 = 42857;
/// UnderlyingDividendPaymentCurrency(42858).
pub const UNDERLYING_DIVIDEND_PAYMENT_CURRENCY: u32 = 42858;
/// UnderlyingDividendAccruedInterest(42859).
pub const UNDERLYING_DIVIDEND_ACCRUED_INTEREST: u32 = 42859;
/// UnderlyingDividendPayoutRatio(42860).
pub const UNDERLYING_DIVIDEND_PAYOUT_RATIO: u32 = 42860;
/// UnderlyingDividendPayoutConditions(42861).
pub const UNDERLYING_DIVIDEND_PAYOUT_CONDITIONS: u32 = 42861;
/// NoUnderlyingDividendPeriods(42862).
pub const NO_UNDERLYING_DIVIDEND_PERIODS: u32 = 42862;
/// UnderlyingDividendPeriodSequence(42863).
pub const UNDERLYING_DIVIDEND_PERIOD_SEQUENCE: u32 = 42863;
/// UnderlyingDividendPeriodStartDateUnadjusted(42864).
pub const UNDERLYING_DIVIDEND_PERIOD_START_DATE_UNADJUSTED: u32 = 42864;
/// UnderlyingDividendPeriodEndDateUnadjusted(42865).
pub const UNDERLYING_DIVIDEND_PERIOD_END_DATE_UNADJUSTED: u32 = 42865;
/// UnderlyingDividendPeriodUnderlierRefID(42866).
pub const UNDERLYING_DIVIDEND_PERIOD_UNDERLIER_REF_ID: u32 = 42866;
/// UnderlyingDividendPeriodStrikePrice(42867).
pub const UNDERLYING_DIVIDEND_PERIOD_STRIKE_PRICE: u32 = 42867;
/// UnderlyingDividendPeriodBusinessDayConvention(42868).
pub const UNDERLYING_DIVIDEND_PERIOD_BUSINESS_DAY_CONVENTION: u32 = 42868;
/// UnderlyingDividendPeriodValuationDateUnadjusted(42869).
pub const UNDERLYING_DIVIDEND_PERIOD_VALUATION_DATE_UNADJUSTED: u32 = 42869;
/// UnderlyingDividendPeriodValuationDateRelativeTo(42870).
pub const UNDERLYING_DIVIDEND_PERIOD_VALUATION_DATE_RELATIVE_TO: u32 = 42870;
/// UnderlyingDividendPeriodValuationDateOffsetPeriod(42871).
pub const UNDERLYING_DIVIDEND_PERIOD_VALUATION_DATE_OFFSET_PERIOD: u32 = 42871;
/// UnderlyingDividendPeriodValuationDateOffsetUnit(42872).
pub const UNDERLYING_DIVIDEND_PERIOD_VALUATION_DATE_OFFSET_UNIT: u32 = 42872;
/// UnderlyingDividendPeriodValuationDateOffsetDayType(42873).
pub const UNDERLYING_DIVIDEND_PERIOD_VALUATION_DATE_OFFSET_DAY_TYPE: u32 = 42873;
/// UnderlyingDividendPeriodValuationDateAdjusted(42874).
pub const UNDERLYING_DIVIDEND_PERIOD_VALUATION_DATE_ADJUSTED: u32 = 42874;
/// UnderlyingDividendPeriodPaymentDateUnadjusted(42875).
pub const UNDERLYING_DIVIDEND_PERIOD_PAYMENT_DATE_UNADJUSTED: u32 = 42875;
/// UnderlyingDividendPeriodPaymentDateRelativeTo(42876).
pub const UNDERLYING_DIVIDEND_PERIOD_PAYMENT_DATE_RELATIVE_TO: u32 = 42876;
/// UnderlyingDividendPeriodPaymentDateOffsetPeriod(42877).
pub const UNDERLYING_DIVIDEND_PERIOD_PAYMENT_DATE_OFFSET_PERIOD: u32 = 42877;
/// UnderlyingDividendPeriodPaymentDateOffsetUnit(42878).
pub const UNDERLYING_DIVIDEND_PERIOD_PAYMENT_DATE_OFFSET_UNIT: u32 = 42878;
/// UnderlyingDividendPeriodPaymentDateOffsetDayType(42879).
pub const UNDERLYING_DIVIDEND_PERIOD_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42879;
/// UnderlyingDividendPeriodPaymentDateAdjusted(42880).
pub const UNDERLYING_DIVIDEND_PERIOD_PAYMENT_DATE_ADJUSTED: u32 = 42880;
/// UnderlyingDividendPeriodXID(42881).
pub const UNDERLYING_DIVIDEND_PERIOD_X_ID: u32 = 42881;
/// NoUnderlyingDividendPeriodBusinessCenters(42882).
pub const NO_UNDERLYING_DIVIDEND_PERIOD_BUSINESS_CENTERS: u32 = 42882;
/// UnderlyingDividendPeriodBusinessCenter(42883).
pub const UNDERLYING_DIVIDEND_PERIOD_BUSINESS_CENTER: u32 = 42883;
/// NoUnderlyingExtraordinaryEvents(42884).
pub const NO_UNDERLYING_EXTRAORDINARY_EVENTS: u32 = 42884;
/// UnderlyingExtraordinaryEventType(42885).
pub const UNDERLYING_EXTRAORDINARY_EVENT_TYPE: u32 = 42885;
/// UnderlyingExtraordinaryEventValue(42886).
pub const UNDERLYING_EXTRAORDINARY_EVENT_VALUE: u32 = 42886;
/// UnderlyingSettlMethodElectingPartySide(42887).
pub const UNDERLYING_SETTL_METHOD_ELECTING_PARTY_SIDE: u32 = 42887;
/// UnderlyingMakeWholeDate(42888).
pub const UNDERLYING_MAKE_WHOLE_DATE: u32 = 42888;
/// UnderlyingMakeWholeAmount(42889).
pub const UNDERLYING_MAKE_WHOLE_AMOUNT: u32 = 42889;
/// UnderlyingMakeWholeBenchmarkCurveName(42890).
pub const UNDERLYING_MAKE_WHOLE_BENCHMARK_CURVE_NAME: u32 = 42890;
/// UnderlyingMakeWholeBenchmarkCurvePoint(42891).
pub const UNDERLYING_MAKE_WHOLE_BENCHMARK_CURVE_POINT: u32 = 42891;
/// UnderlyingMakeWholeRecallSpread(42892).
pub const UNDERLYING_MAKE_WHOLE_RECALL_SPREAD: u32 = 42892;
/// UnderlyingMakeWholeBenchmarkQuote(42893).
pub const UNDERLYING_MAKE_WHOLE_BENCHMARK_QUOTE: u32 = 42893;
/// UnderlyingMakeWholeInterpolationMethod(42894).
pub const UNDERLYING_MAKE_WHOLE_INTERPOLATION_METHOD: u32 = 42894;
/// UnderlyingPaymentStreamCashSettlIndicator(42895).
pub const UNDERLYING_PAYMENT_STREAM_CASH_SETTL_INDICATOR: u32 = 42895;
/// UnderlyingPaymentStreamCompoundingXIDRef(42896).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_X_ID_REF: u32 = 42896;
/// UnderlyingPaymentStreamCompoundingSpread(42897).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_SPREAD: u32 = 42897;
/// UnderlyingPaymentStreamInterpolationMethod(42898).
pub const UNDERLYING_PAYMENT_STREAM_INTERPOLATION_METHOD: u32 = 42898;
/// UnderlyingPaymentStreamInterpolationPeriod(42899).
pub const UNDERLYING_PAYMENT_STREAM_INTERPOLATION_PERIOD: u32 = 42899;
/// UnderlyingPaymentStreamCompoundingFixedRate(42900).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_FIXED_RATE: u32 = 42900;
/// NoUnderlyingPaymentStreamCompoundingDates(42901).
pub const NO_UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATES: u32 = 42901;
/// UnderlyingPaymentStreamCompoundingDate(42902).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATE: u32 = 42902;
/// UnderlyingPaymentStreamCompoundingDateType(42903).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATE_TYPE: u32 = 42903;
/// UnderlyingPaymentStreamCompoundingDatesBusinessDayConvention(42904).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATES_BUSINESS_DAY_CONVENTION: u32 = 42904;
/// UnderlyingPaymentStreamCompoundingDatesRelativeTo(42905).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATES_RELATIVE_TO: u32 = 42905;
/// UnderlyingPaymentStreamCompoundingDatesOffsetPeriod(42906).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATES_OFFSET_PERIOD: u32 = 42906;
/// UnderlyingPaymentStreamCompoundingDatesOffsetUnit(42907).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATES_OFFSET_UNIT: u32 = 42907;
/// UnderlyingPaymentStreamCompoundingDatesOffsetDayType(42908).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATES_OFFSET_DAY_TYPE: u32 = 42908;
/// UnderlyingPaymentStreamCompoundingPeriodSkip(42909).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_PERIOD_SKIP: u32 = 42909;
/// UnderlyingPaymentStreamCompoundingFrequencyPeriod(42910).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_FREQUENCY_PERIOD: u32 = 42910;
/// UnderlyingPaymentStreamCompoundingFrequencyUnit(42911).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_FREQUENCY_UNIT: u32 = 42911;
/// UnderlyingPaymentStreamCompoundingRollConvention(42912).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_ROLL_CONVENTION: u32 = 42912;
/// UnderlyingPaymentStreamBoundsFirstDateUnadjusted(42913).
pub const UNDERLYING_PAYMENT_STREAM_BOUNDS_FIRST_DATE_UNADJUSTED: u32 = 42913;
/// UnderlyingPaymentStreamBoundsLastDateUnadjusted(42914).
pub const UNDERLYING_PAYMENT_STREAM_BOUNDS_LAST_DATE_UNADJUSTED: u32 = 42914;
/// NoUnderlyingPaymentStreamCompoundingDatesBusinessCenters(42915).
pub const NO_UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATES_BUSINESS_CENTERS: u32 = 42915;
/// UnderlyingPaymentStreamCompoundingDatesBusinessCenter(42916).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_DATES_BUSINESS_CENTER: u32 = 42916;
/// UnderlyingPaymentStreamCompoundingEndDateUnadjusted(42917).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_END_DATE_UNADJUSTED: u32 = 42917;
/// UnderlyingPaymentStreamCompoundingEndDateRelativeTo(42918).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_END_DATE_RELATIVE_TO: u32 = 42918;
/// UnderlyingPaymentStreamCompoundingEndDateOffsetPeriod(42919).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_END_DATE_OFFSET_PERIOD: u32 = 42919;
/// UnderlyingPaymentStreamCompoundingEndDateOffsetUnit(42920).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_END_DATE_OFFSET_UNIT: u32 = 42920;
/// UnderlyingPaymentStreamCompoundingEndDateOffsetDayType(42921).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_END_DATE_OFFSET_DAY_TYPE: u32 = 42921;
/// UnderlyingPaymentStreamCompoundingEndDateAdjusted(42922).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_END_DATE_ADJUSTED: u32 = 42922;
/// UnderlyingPaymentStreamCompoundingRateIndex(42923).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_RATE_INDEX: u32 = 42923;
/// UnderlyingPaymentStreamCompoundingRateIndexCurvePeriod(42924).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_RATE_INDEX_CURVE_PERIOD: u32 = 42924;
/// UnderlyingPaymentStreamCompoundingRateIndexCurveUnit(42925).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_RATE_INDEX_CURVE_UNIT: u32 = 42925;
/// UnderlyingPaymentStreamCompoundingRateMultiplier(42926).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_RATE_MULTIPLIER: u32 = 42926;
/// UnderlyingPaymentStreamCompoundingRateSpread(42927).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_RATE_SPREAD: u32 = 42927;
/// UnderlyingPaymentStreamCompoundingRateSpreadPositionType(42928).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_RATE_SPREAD_POSITION_TYPE: u32 = 42928;
/// UnderlyingPaymentStreamCompoundingRateTreatment(42929).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_RATE_TREATMENT: u32 = 42929;
/// UnderlyingPaymentStreamCompoundingCapRate(42930).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_CAP_RATE: u32 = 42930;
/// UnderlyingPaymentStreamCompoundingCapRateBuySide(42931).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_CAP_RATE_BUY_SIDE: u32 = 42931;
/// UnderlyingPaymentStreamCompoundingCapRateSellSide(42932).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_CAP_RATE_SELL_SIDE: u32 = 42932;
/// UnderlyingPaymentStreamCompoundingFloorRate(42933).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_FLOOR_RATE: u32 = 42933;
/// UnderlyingPaymentStreamCompoundingFloorRateBuySide(42934).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_FLOOR_RATE_BUY_SIDE: u32 = 42934;
/// UnderlyingPaymentStreamCompoundingFloorRateSellSide(42935).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_FLOOR_RATE_SELL_SIDE: u32 = 42935;
/// UnderlyingPaymentStreamCompoundingInitialRate(42936).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_INITIAL_RATE: u32 = 42936;
/// UnderlyingPaymentStreamCompoundingFinalRateRoundingDirection(42937).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_FINAL_RATE_ROUNDING_DIRECTION: u32 = 42937;
/// UnderlyingPaymentStreamCompoundingFinalRatePrecision(42938).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_FINAL_RATE_PRECISION: u32 = 42938;
/// UnderlyingPaymentStreamCompoundingAveragingMethod(42939).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_AVERAGING_METHOD: u32 = 42939;
/// UnderlyingPaymentStreamCompoundingNegativeRateTreatment(42940).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_NEGATIVE_RATE_TREATMENT: u32 = 42940;
/// UnderlyingPaymentStreamCompoundingStartDateUnadjusted(42941).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_START_DATE_UNADJUSTED: u32 = 42941;
/// UnderlyingPaymentStreamCompoundingStartDateRelativeTo(42942).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_START_DATE_RELATIVE_TO: u32 = 42942;
/// UnderlyingPaymentStreamCompoundingStartDateOffsetPeriod(42943).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_START_DATE_OFFSET_PERIOD: u32 = 42943;
/// UnderlyingPaymentStreamCompoundingStartDateOffsetUnit(42944).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_START_DATE_OFFSET_UNIT: u32 = 42944;
/// UnderlyingPaymentStreamCompoundingStartDateOffsetDayType(42945).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_START_DATE_OFFSET_DAY_TYPE: u32 = 42945;
/// UnderlyingPaymentStreamCompoundingStartDateAdjusted(42946).
pub const UNDERLYING_PAYMENT_STREAM_COMPOUNDING_START_DATE_ADJUSTED: u32 = 42946;
/// UnderlyingPaymentStreamFormulaImageLength(42947).
pub const UNDERLYING_PAYMENT_STREAM_FORMULA_IMAGE_LENGTH: u32 = 42947;
/// UnderlyingPaymentStreamFormulaImage(42948).
pub const UNDERLYING_PAYMENT_STREAM_FORMULA_IMAGE: u32 = 42948;
/// UnderlyingPaymentStreamFinalPricePaymentDateUnadjusted(42949).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_UNADJUSTED: u32 = 42949;
/// UnderlyingPaymentStreamFinalPricePaymentDateRelativeTo(42950).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_RELATIVE_TO: u32 = 42950;
/// UnderlyingPaymentStreamFinalPricePaymentDateOffsetPeriod(42951).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_OFFSET_PERIOD: u32 = 42951;
/// UnderlyingPaymentStreamFinalPricePaymentDateOffsetUnit(42952).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_OFFSET_UNIT: u32 = 42952;
/// UnderlyingPaymentStreamFinalPricePaymentDateOffsetDayType(42953).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_OFFSET_DAY_TYPE: u32 = 42953;
/// UnderlyingPaymentStreamFinalPricePaymentDateAdjusted(42954).
pub const UNDERLYING_PAYMENT_STREAM_FINAL_PRICE_PAYMENT_DATE_ADJUSTED: u32 = 42954;
/// NoUnderlyingPaymentStreamFixingDates(42955).
pub const NO_UNDERLYING_PAYMENT_STREAM_FIXING_DATES: u32 = 42955;
/// UnderlyingPaymentStreamFixingDate(42956).
pub const UNDERLYING_PAYMENT_STREAM_FIXING_DATE: u32 = 42956;
/// UnderlyingPaymentStreamFixingDateType(42957).
pub const UNDERLYING_PAYMENT_STREAM_FIXING_DATE_TYPE: u32 = 42957;
/// UnderlyingPaymentStreamFirstObservationDateUnadjusted(42958).
pub const UNDERLYING_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_UNADJUSTED: u32 = 42958;
/// UnderlyingPaymentStreamFirstObservationDateRelativeTo(42959).
pub const UNDERLYING_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_RELATIVE_TO: u32 = 42959;
/// UnderlyingPaymentStreamFirstObservationDateOffsetDayType(42960).
pub const UNDERLYING_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_OFFSET_DAY_TYPE: u32 = 42960;
/// UnderlyingPaymentStreamFirstObservationDateAdjusted(42961).
pub const UNDERLYING_PAYMENT_STREAM_FIRST_OBSERVATION_DATE_ADJUSTED: u32 = 42961;
/// UnderlyingPaymentStreamUnderlierRefID(42962).
pub const UNDERLYING_PAYMENT_STREAM_UNDERLIER_REF_ID: u32 = 42962;
/// UnderlyingReturnRateNotionalReset(42963).
pub const UNDERLYING_RETURN_RATE_NOTIONAL_RESET: u32 = 42963;
/// UnderlyingPaymentStreamLinkInitialLevel(42964).
pub const UNDERLYING_PAYMENT_STREAM_LINK_INITIAL_LEVEL: u32 = 42964;
/// UnderlyingPaymentStreamLinkClosingLevelIndicator(42965).
pub const UNDERLYING_PAYMENT_STREAM_LINK_CLOSING_LEVEL_INDICATOR: u32 = 42965;
/// UnderlyingPaymentStreamLinkExpiringLevelIndicator(42966).
pub const UNDERLYING_PAYMENT_STREAM_LINK_EXPIRING_LEVEL_INDICATOR: u32 = 42966;
/// UnderlyingPaymentStreamLinkEstimatedTradingDays(42967).
pub const UNDERLYING_PAYMENT_STREAM_LINK_ESTIMATED_TRADING_DAYS: u32 = 42967;
/// UnderlyingPaymentStreamLinkStrikePrice(42968).
pub const UNDERLYING_PAYMENT_STREAM_LINK_STRIKE_PRICE: u32 = 42968;
/// UnderlyingPaymentStreamLinkStrikePriceType(42969).
pub const UNDERLYING_PAYMENT_STREAM_LINK_STRIKE_PRICE_TYPE: u32 = 42969;
/// UnderlyingPaymentStreamLinkMaximumBoundary(42970).
pub const UNDERLYING_PAYMENT_STREAM_LINK_MAXIMUM_BOUNDARY: u32 = 42970;
/// UnderlyingPaymentStreamLinkMinimumBoundary(42971).
pub const UNDERLYING_PAYMENT_STREAM_LINK_MINIMUM_BOUNDARY: u32 = 42971;
/// UnderlyingPaymentStreamLinkNumberOfDataSeries(42972).
pub const UNDERLYING_PAYMENT_STREAM_LINK_NUMBER_OF_DATA_SERIES: u32 = 42972;
/// UnderlyingPaymentStreamVarianceUnadjustedCap(42973).
pub const UNDERLYING_PAYMENT_STREAM_VARIANCE_UNADJUSTED_CAP: u32 = 42973;
/// UnderlyingPaymentStreamRealizedVarianceMethod(42974).
pub const UNDERLYING_PAYMENT_STREAM_REALIZED_VARIANCE_METHOD: u32 = 42974;
/// UnderlyingPaymentStreamDaysAdjustmentIndicator(42975).
pub const UNDERLYING_PAYMENT_STREAM_DAYS_ADJUSTMENT_INDICATOR: u32 = 42975;
/// UnderlyingPaymentStreamNearestExchangeContractRefID(42976).
pub const UNDERLYING_PAYMENT_STREAM_NEAREST_EXCHANGE_CONTRACT_REF_ID: u32 = 42976;
/// UnderlyingPaymentStreamVegaNotionalAmount(42977).
pub const UNDERLYING_PAYMENT_STREAM_VEGA_NOTIONAL_AMOUNT: u32 = 42977;
/// UnderlyingPaymentStreamFormulaCurrency(42978).
pub const UNDERLYING_PAYMENT_STREAM_FORMULA_CURRENCY: u32 = 42978;
/// UnderlyingPaymentStreamFormulaCurrencyDeterminationMethod(42979).
pub const UNDERLYING_PAYMENT_STREAM_FORMULA_CURRENCY_DETERMINATION_METHOD: u32 = 42979;
/// UnderlyingPaymentStreamFormulaReferenceAmount(42980).
pub const UNDERLYING_PAYMENT_STREAM_FORMULA_REFERENCE_AMOUNT: u32 = 42980;
/// NoUnderlyingPaymentStreamFormulas(42981).
pub const NO_UNDERLYING_PAYMENT_STREAM_FORMULAS: u32 = 42981;
/// UnderlyingPaymentStreamFormula(42982).
pub const UNDERLYING_PAYMENT_STREAM_FORMULA: u32 = 42982;
/// UnderlyingPaymentStreamFormulaDesc(42983).
pub const UNDERLYING_PAYMENT_STREAM_FORMULA_DESC: u32 = 42983;
/// UnderlyingPaymentStubEndDateUnadjusted(42984).
pub const UNDERLYING_PAYMENT_STUB_END_DATE_UNADJUSTED: u32 = 42984;
/// UnderlyingPaymentStubEndDateBusinessDayConvention(42985).
pub const UNDERLYING_PAYMENT_STUB_END_DATE_BUSINESS_DAY_CONVENTION: u32 = 42985;
/// UnderlyingPaymentStubEndDateRelativeTo(42986).
pub const UNDERLYING_PAYMENT_STUB_END_DATE_RELATIVE_TO: u32 = 42986;
/// UnderlyingPaymentStubEndDateOffsetPeriod(42987).
pub const UNDERLYING_PAYMENT_STUB_END_DATE_OFFSET_PERIOD: u32 = 42987;
/// UnderlyingPaymentStubEndDateOffsetUnit(42988).
pub const UNDERLYING_PAYMENT_STUB_END_DATE_OFFSET_UNIT: u32 = 42988;
/// UnderlyingPaymentStubEndDateOffsetDayType(42989).
pub const UNDERLYING_PAYMENT_STUB_END_DATE_OFFSET_DAY_TYPE: u32 = 42989;
/// UnderlyingPaymentStubEndDateAdjusted(42990).
pub const UNDERLYING_PAYMENT_STUB_END_DATE_ADJUSTED: u32 = 42990;
/// NoUnderlyingPaymentStubEndDateBusinessCenters(42991).
pub const NO_UNDERLYING_PAYMENT_STUB_END_DATE_BUSINESS_CENTERS: u32 = 42991;
/// UnderlyingPaymentStubEndDateBusinessCenter(42992).
pub const UNDERLYING_PAYMENT_STUB_END_DATE_BUSINESS_CENTER: u32 = 42992;
/// UnderlyingPaymentStubStartDateUnadjusted(42993).
pub const UNDERLYING_PAYMENT_STUB_START_DATE_UNADJUSTED: u32 = 42993;
/// UnderlyingPaymentStubStartDateBusinessDayConvention(42994).
pub const UNDERLYING_PAYMENT_STUB_START_DATE_BUSINESS_DAY_CONVENTION: u32 = 42994;
/// UnderlyingPaymentStubStartDateRelativeTo(42995).
pub const UNDERLYING_PAYMENT_STUB_START_DATE_RELATIVE_TO: u32 = 42995;
/// UnderlyingPaymentStubStartDateOffsetPeriod(42996).
pub const UNDERLYING_PAYMENT_STUB_START_DATE_OFFSET_PERIOD: u32 = 42996;
/// UnderlyingPaymentStubStartDateOffsetUnit(42997).
pub const UNDERLYING_PAYMENT_STUB_START_DATE_OFFSET_UNIT: u32 = 42997;
/// UnderlyingPaymentStubStartDateOffsetDayType(42998).
pub const UNDERLYING_PAYMENT_STUB_START_DATE_OFFSET_DAY_TYPE: u32 = 42998;
/// UnderlyingPaymentStubStartDateAdjusted(42999).
pub const UNDERLYING_PAYMENT_STUB_START_DATE_ADJUSTED: u32 = 42999;
/// NoUnderlyingPaymentStubStartDateBusinessCenters(43000).
pub const NO_UNDERLYING_PAYMENT_STUB_START_DATE_BUSINESS_CENTERS: u32 = 43000;
/// UnderlyingPaymentStubStartDateBusinessCenter(43001).
pub const UNDERLYING_PAYMENT_STUB_START_DATE_BUSINESS_CENTER: u32 = 43001;
/// UnderlyingProvisionBreakFeeElection(43002).
pub const UNDERLYING_PROVISION_BREAK_FEE_ELECTION: u32 = 43002;
/// UnderlyingProvisionBreakFeeRate(43003).
pub const UNDERLYING_PROVISION_BREAK_FEE_RATE: u32 = 43003;
/// UnderlyingRateSpreadInitialValue(43004).
pub const UNDERLYING_RATE_SPREAD_INITIAL_VALUE: u32 = 43004;
/// NoUnderlyingRateSpreadSteps(43005).
pub const NO_UNDERLYING_RATE_SPREAD_STEPS: u32 = 43005;
/// UnderlyingRateSpreadStepDate(43006).
pub const UNDERLYING_RATE_SPREAD_STEP_DATE: u32 = 43006;
/// UnderlyingRateSpreadStepValue(43007).
pub const UNDERLYING_RATE_SPREAD_STEP_VALUE: u32 = 43007;
/// NoUnderlyingReturnRateDates(43008).
pub const NO_UNDERLYING_RETURN_RATE_DATES: u32 = 43008;
/// UnderlyingReturnRateDateMode(43009).
pub const UNDERLYING_RETURN_RATE_DATE_MODE: u32 = 43009;
/// UnderlyingReturnRateValuationDateRelativeTo(43010).
pub const UNDERLYING_RETURN_RATE_VALUATION_DATE_RELATIVE_TO: u32 = 43010;
/// UnderlyingReturnRateValuationDateOffsetPeriod(43011).
pub const UNDERLYING_RETURN_RATE_VALUATION_DATE_OFFSET_PERIOD: u32 = 43011;
/// UnderlyingReturnRateValuationDateOffsetUnit(43012).
pub const UNDERLYING_RETURN_RATE_VALUATION_DATE_OFFSET_UNIT: u32 = 43012;
/// UnderlyingReturnRateValuationDateOffsetDayType(43013).
pub const UNDERLYING_RETURN_RATE_VALUATION_DATE_OFFSET_DAY_TYPE: u32 = 43013;
/// UnderlyingReturnRateValuationStartDateUnadjusted(43014).
pub const UNDERLYING_RETURN_RATE_VALUATION_START_DATE_UNADJUSTED: u32 = 43014;
/// UnderlyingReturnRateValuationStartDateRelativeTo(43015).
pub const UNDERLYING_RETURN_RATE_VALUATION_START_DATE_RELATIVE_TO: u32 = 43015;
/// UnderlyingReturnRateValuationStartDateOffsetPeriod(43016).
pub const UNDERLYING_RETURN_RATE_VALUATION_START_DATE_OFFSET_PERIOD: u32 = 43016;
/// UnderlyingReturnRateValuationStartDateOffsetUnit(43017).
pub const UNDERLYING_RETURN_RATE_VALUATION_START_DATE_OFFSET_UNIT: u32 = 43017;
/// UnderlyingReturnRateValuationStartDateOffsetDayType(43018).
pub const UNDERLYING_RETURN_RATE_VALUATION_START_DATE_OFFSET_DAY_TYPE: u32 = 43018;
/// UnderlyingReturnRateValuationStartDateAdjusted(43019).
pub const UNDERLYING_RETURN_RATE_VALUATION_START_DATE_ADJUSTED: u32 = 43019;
/// UnderlyingReturnRateValuationEndDateUnadjusted(43020).
pub const UNDERLYING_RETURN_RATE_VALUATION_END_DATE_UNADJUSTED: u32 = 43020;
/// UnderlyingReturnRateValuationEndDateRelativeTo(43021).
pub const UNDERLYING_RETURN_RATE_VALUATION_END_DATE_RELATIVE_TO: u32 = 43021;
/// UnderlyingReturnRateValuationEndDateOffsetPeriod(43022).
pub const UNDERLYING_RETURN_RATE_VALUATION_END_DATE_OFFSET_PERIOD: u32 = 43022;
/// UnderlyingReturnRateValuationEndDateOffsetUnit(43023).
pub const UNDERLYING_RETURN_RATE_VALUATION_END_DATE_OFFSET_UNIT: u32 = 43023;
/// UnderlyingReturnRateValuationEndDateOffsetDayType(43024).
pub const UNDERLYING_RETURN_RATE_VALUATION_END_DATE_OFFSET_DAY_TYPE: u32 = 43024;
/// UnderlyingReturnRateValuationEndDateAdjusted(43025).
pub const UNDERLYING_RETURN_RATE_VALUATION_END_DATE_ADJUSTED: u32 = 43025;
/// UnderlyingReturnRateValuationFrequencyPeriod(43026).
pub const UNDERLYING_RETURN_RATE_VALUATION_FREQUENCY_PERIOD: u32 = 43026;
/// UnderlyingReturnRateValuationFrequencyUnit(43027).
pub const UNDERLYING_RETURN_RATE_VALUATION_FREQUENCY_UNIT: u32 = 43027;
/// UnderlyingReturnRateValuationFrequencyRollConvention(43028).
pub const UNDERLYING_RETURN_RATE_VALUATION_FREQUENCY_ROLL_CONVENTION: u32 = 43028;
/// UnderlyingReturnRateValuationDateBusinessDayConvention(43029).
pub const UNDERLYING_RETURN_RATE_VALUATION_DATE_BUSINESS_DAY_CONVENTION: u32 = 43029;
/// NoUnderlyingReturnRateFXConversions(43030).
pub const NO_UNDERLYING_RETURN_RATE_FX_CONVERSIONS: u32 = 43030;
/// UnderlyingReturnRateFXCurrencySymbol(43031).
pub const UNDERLYING_RETURN_RATE_FX_CURRENCY_SYMBOL: u32 = 43031;
/// UnderlyingReturnRateFXRate(43032).
pub const UNDERLYING_RETURN_RATE_FX_RATE: u32 = 43032;
/// UnderlyingReturnRateFXRateCalc(43033).
pub const UNDERLYING_RETURN_RATE_FX_RATE_CALC: u32 = 43033;
/// NoUnderlyingReturnRates(43034).
pub const NO_UNDERLYING_RETURN_RATES: u32 = 43034;
/// UnderlyingReturnRatePriceSequence(43035).
pub const UNDERLYING_RETURN_RATE_PRICE_SEQUENCE: u32 = 43035;
/// UnderlyingReturnRateCommissionBasis(43036).
pub const UNDERLYING_RETURN_RATE_COMMISSION_BASIS: u32 = 43036;
/// UnderlyingReturnRateCommissionAmount(43037).
pub const UNDERLYING_RETURN_RATE_COMMISSION_AMOUNT: u32 = 43037;
/// UnderlyingReturnRateCommissionCurrency(43038).
pub const UNDERLYING_RETURN_RATE_COMMISSION_CURRENCY: u32 = 43038;
/// UnderlyingReturnRateTotalCommissionPerTrade(43039).
pub const UNDERLYING_RETURN_RATE_TOTAL_COMMISSION_PER_TRADE: u32 = 43039;
/// UnderlyingReturnRateDeterminationMethod(43040).
pub const UNDERLYING_RETURN_RATE_DETERMINATION_METHOD: u32 = 43040;
/// UnderlyingReturnRateAmountRelativeTo(43041).
pub const UNDERLYING_RETURN_RATE_AMOUNT_RELATIVE_TO: u32 = 43041;
/// UnderlyingReturnRateQuoteMeasureType(43042).
pub const UNDERLYING_RETURN_RATE_QUOTE_MEASURE_TYPE: u32 = 43042;
/// UnderlyingReturnRateQuoteUnits(43043).
pub const UNDERLYING_RETURN_RATE_QUOTE_UNITS: u32 = 43043;
/// UnderlyingReturnRateQuoteMethod(43044).
pub const UNDERLYING_RETURN_RATE_QUOTE_METHOD: u32 = 43044;
/// UnderlyingReturnRateQuoteCurrency(43045).
pub const UNDERLYING_RETURN_RATE_QUOTE_CURRENCY: u32 = 43045;
/// UnderlyingReturnRateQuoteCurrencyType(43046).
pub const UNDERLYING_RETURN_RATE_QUOTE_CURRENCY_TYPE: u32 = 43046;
/// UnderlyingReturnRateQuoteTimeType(43047).
pub const UNDERLYING_RETURN_RATE_QUOTE_TIME_TYPE: u32 = 43047;
/// UnderlyingReturnRateQuoteTime(43048).
pub const UNDERLYING_RETURN_RATE_QUOTE_TIME: u32 = 43048;
/// UnderlyingReturnRateQuoteDate(43049).
pub const UNDERLYING_RETURN_RATE_QUOTE_DATE: u32 = 43049;
/// UnderlyingReturnRateQuoteExpirationTime(43050).
pub const UNDERLYING_RETURN_RATE_QUOTE_EXPIRATION_TIME: u32 = 43050;
/// UnderlyingReturnRateQuoteBusinessCenter(43051).
pub const UNDERLYING_RETURN_RATE_QUOTE_BUSINESS_CENTER: u32 = 43051;
/// UnderlyingReturnRateQuoteExchange(43052).
pub const UNDERLYING_RETURN_RATE_QUOTE_EXCHANGE: u32 = 43052;
/// UnderlyingReturnRateQuotePricingModel(43053).
pub const UNDERLYING_RETURN_RATE_QUOTE_PRICING_MODEL: u32 = 43053;
/// UnderlyingReturnRateCashFlowType(43054).
pub const UNDERLYING_RETURN_RATE_CASH_FLOW_TYPE: u32 = 43054;
/// UnderlyingReturnRateValuationTimeType(43055).
pub const UNDERLYING_RETURN_RATE_VALUATION_TIME_TYPE: u32 = 43055;
/// UnderlyingReturnRateValuationTime(43056).
pub const UNDERLYING_RETURN_RATE_VALUATION_TIME: u32 = 43056;
/// UnderlyingReturnRateValuationTimeBusinessCenter(43057).
pub const UNDERLYING_RETURN_RATE_VALUATION_TIME_BUSINESS_CENTER: u32 = 43057;
/// UnderlyingReturnRateValuationPriceOption(43058).
pub const UNDERLYING_RETURN_RATE_VALUATION_PRICE_OPTION: u32 = 43058;
/// UnderlyingReturnRateFinalPriceFallback(43059).
pub const UNDERLYING_RETURN_RATE_FINAL_PRICE_FALLBACK: u32 = 43059;
/// NoUnderlyingReturnRateInformationSources(43060).
pub const NO_UNDERLYING_RETURN_RATE_INFORMATION_SOURCES: u32 = 43060;
/// UnderlyingReturnRateInformationSource(43061).
pub const UNDERLYING_RETURN_RATE_INFORMATION_SOURCE: u32 = 43061;
/// UnderlyingReturnRateReferencePage(43062).
pub const UNDERLYING_RETURN_RATE_REFERENCE_PAGE: u32 = 43062;
/// UnderlyingReturnRateReferencePageHeading(43063).
pub const UNDERLYING_RETURN_RATE_REFERENCE_PAGE_HEADING: u32 = 43063;
/// NoUnderlyingReturnRatePrices(43064).
pub const NO_UNDERLYING_RETURN_RATE_PRICES: u32 = 43064;
/// UnderlyingReturnRatePriceBasis(43065).
pub const UNDERLYING_RETURN_RATE_PRICE_BASIS: u32 = 43065;
/// UnderlyingReturnRatePrice(43066).
pub const UNDERLYING_RETURN_RATE_PRICE: u32 = 43066;
/// UnderlyingReturnRatePriceCurrency(43067).
pub const UNDERLYING_RETURN_RATE_PRICE_CURRENCY: u32 = 43067;
/// UnderlyingReturnRatePriceType(43068).
pub const UNDERLYING_RETURN_RATE_PRICE_TYPE: u32 = 43068;
/// NoUnderlyingReturnRateValuationDateBusinessCenters(43069).
pub const NO_UNDERLYING_RETURN_RATE_VALUATION_DATE_BUSINESS_CENTERS: u32 = 43069;
/// UnderlyingReturnRateValuationDateBusinessCenter(43070).
pub const UNDERLYING_RETURN_RATE_VALUATION_DATE_BUSINESS_CENTER: u32 = 43070;
/// NoUnderlyingReturnRateValuationDates(43071).
pub const NO_UNDERLYING_RETURN_RATE_VALUATION_DATES: u32 = 43071;
/// UnderlyingReturnRateValuationDate(43072).
pub const UNDERLYING_RETURN_RATE_VALUATION_DATE: u32 = 43072;
/// UnderlyingReturnRateValuationDateType(43073).
pub const UNDERLYING_RETURN_RATE_VALUATION_DATE_TYPE: u32 = 43073;
/// NoUnderlyingSettlMethodElectionDateBusinessCenters(43074).
pub const NO_UNDERLYING_SETTL_METHOD_ELECTION_DATE_BUSINESS_CENTERS: u32 = 43074;
/// UnderlyingSettlMethodElectionDateBusinessCenter(43075).
pub const UNDERLYING_SETTL_METHOD_ELECTION_DATE_BUSINESS_CENTER: u32 = 43075;
/// UnderlyingSettlMethodElectionDateUnadjusted(43076).
pub const UNDERLYING_SETTL_METHOD_ELECTION_DATE_UNADJUSTED: u32 = 43076;
/// UnderlyingSettlMethodElectionDateBusinessDayConvention(43077).
pub const UNDERLYING_SETTL_METHOD_ELECTION_DATE_BUSINESS_DAY_CONVENTION: u32 = 43077;
/// UnderlyingSettlMethodElectionDateRelativeTo(43078).
pub const UNDERLYING_SETTL_METHOD_ELECTION_DATE_RELATIVE_TO: u32 = 43078;
/// UnderlyingSettlMethodElectionDateOffsetPeriod(43079).
pub const UNDERLYING_SETTL_METHOD_ELECTION_DATE_OFFSET_PERIOD: u32 = 43079;
/// UnderlyingSettlMethodElectionDateOffsetUnit(43080).
pub const UNDERLYING_SETTL_METHOD_ELECTION_DATE_OFFSET_UNIT: u32 = 43080;
/// UnderlyingSettlMethodElectionDateOffsetDayType(43081).
pub const UNDERLYING_SETTL_METHOD_ELECTION_DATE_OFFSET_DAY_TYPE: u32 = 43081;
/// UnderlyingSettlMethodElectionDateAdjusted(43082).
pub const UNDERLYING_SETTL_METHOD_ELECTION_DATE_ADJUSTED: u32 = 43082;
/// UnderlyingStreamVersion(43083).
pub const UNDERLYING_STREAM_VERSION: u32 = 43083;
/// UnderlyingStreamVersionEffectiveDate(43084).
pub const UNDERLYING_STREAM_VERSION_EFFECTIVE_DATE: u32 = 43084;
/// UnderlyingStreamNotionalDeterminationMethod(43085).
pub const UNDERLYING_STREAM_NOTIONAL_DETERMINATION_METHOD: u32 = 43085;
/// UnderlyingStreamNotionalAdjustments(43086).
pub const UNDERLYING_STREAM_NOTIONAL_ADJUSTMENTS: u32 = 43086;
/// PaymentDesc(43087).
pub const PAYMENT_DESC: u32 = 43087;
/// LegPaymentStreamRateIndexID(43088).
pub const LEG_PAYMENT_STREAM_RATE_INDEX_ID: u32 = 43088;
/// LegPaymentStreamRateIndexIDSource(43089).
pub const LEG_PAYMENT_STREAM_RATE_INDEX_ID_SOURCE: u32 = 43089;
/// PaymentStreamRateIndexID(43090).
pub const PAYMENT_STREAM_RATE_INDEX_ID: u32 = 43090;
/// PaymentStreamRateIndexIDSource(43091).
pub const PAYMENT_STREAM_RATE_INDEX_ID_SOURCE: u32 = 43091;
/// UnderlyingPaymentStreamRateIndexID(43092).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX_ID: u32 = 43092;
/// UnderlyingPaymentStreamRateIndexIDSource(43093).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX_ID_SOURCE: u32 = 43093;
/// DeliveryStreamRouteOrCharter(43094).
pub const DELIVERY_STREAM_ROUTE_OR_CHARTER: u32 = 43094;
/// LegDeliveryStreamRouteOrCharter(43095).
pub const LEG_DELIVERY_STREAM_ROUTE_OR_CHARTER: u32 = 43095;
/// UnderlyingDeliveryStreamRouteOrCharter(43096).
pub const UNDERLYING_DELIVERY_STREAM_ROUTE_OR_CHARTER: u32 = 43096;
/// PaymentFixedRate(43097).
pub const PAYMENT_FIXED_RATE: u32 = 43097;
/// PaymentFloatingRateIndex(43098).
pub const PAYMENT_FLOATING_RATE_INDEX: u32 = 43098;
/// PaymentFloatingRateIndexCurvePeriod(43099).
pub const PAYMENT_FLOATING_RATE_INDEX_CURVE_PERIOD: u32 = 43099;
/// PaymentFloatingRateIndexCurveUnit(43100).
pub const PAYMENT_FLOATING_RATE_INDEX_CURVE_UNIT: u32 = 43100;
/// PaymentFloatingRateSpread(43101).
pub const PAYMENT_FLOATING_RATE_SPREAD: u32 = 43101;
/// PaymentFrequencyPeriod(43102).
pub const PAYMENT_FREQUENCY_PERIOD: u32 = 43102;
/// PaymentFrequencyUnit(43103).
pub const PAYMENT_FREQUENCY_UNIT: u32 = 43103;
/// PaymentRateResetFrequencyPeriod(43104).
pub const PAYMENT_RATE_RESET_FREQUENCY_PERIOD: u32 = 43104;
/// PaymentRateResetFrequencyUnit(43105).
pub const PAYMENT_RATE_RESET_FREQUENCY_UNIT: u32 = 43105;
/// PaymentStreamOtherDayCount(43106).
pub const PAYMENT_STREAM_OTHER_DAY_COUNT: u32 = 43106;
/// UnderlyingPaymentStreamOtherDayCount(43107).
pub const UNDERLYING_PAYMENT_STREAM_OTHER_DAY_COUNT: u32 = 43107;
/// LegPaymentStreamOtherDayCount(43108).
pub const LEG_PAYMENT_STREAM_OTHER_DAY_COUNT: u32 = 43108;
/// PaymentStreamFormulaLength(43109).
pub const PAYMENT_STREAM_FORMULA_LENGTH: u32 = 43109;
/// LegPaymentStreamFormulaLength(43110).
pub const LEG_PAYMENT_STREAM_FORMULA_LENGTH: u32 = 43110;
/// UnderlyingPaymentStreamFormulaLength(43111).
pub const UNDERLYING_PAYMENT_STREAM_FORMULA_LENGTH: u32 = 43111;
/// PaymentStreamRateIndex2(43112).
pub const PAYMENT_STREAM_RATE_INDEX2: u32 = 43112;
/// PaymentStreamRateIndex2Source(43113).
pub const PAYMENT_STREAM_RATE_INDEX2_SOURCE: u32 = 43113;
/// PaymentStreamRateIndex2ID(43114).
pub const PAYMENT_STREAM_RATE_INDEX2_ID: u32 = 43114;
/// PaymentStreamRateIndex2IDSource(43115).
pub const PAYMENT_STREAM_RATE_INDEX2_ID_SOURCE: u32 = 43115;
/// LegPaymentStreamRateIndex2(43116).
pub const LEG_PAYMENT_STREAM_RATE_INDEX2: u32 = 43116;
/// LegPaymentStreamRateIndex2Source(43117).
pub const LEG_PAYMENT_STREAM_RATE_INDEX2_SOURCE: u32 = 43117;
/// LegPaymentStreamRateIndex2ID(43118).
pub const LEG_PAYMENT_STREAM_RATE_INDEX2_ID: u32 = 43118;
/// LegPaymentStreamRateIndex2IDSource(43119).
pub const LEG_PAYMENT_STREAM_RATE_INDEX2_ID_SOURCE: u32 = 43119;
/// UnderlyingPaymentStreamRateIndex2(43120).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX2: u32 = 43120;
/// UnderlyingPaymentStreamRateIndex2Source(43121).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX2_SOURCE: u32 = 43121;
/// UnderlyingPaymentStreamRateIndex2ID(43122).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX2_ID: u32 = 43122;
/// UnderlyingPaymentStreamRateIndex2IDSource(43123).
pub const UNDERLYING_PAYMENT_STREAM_RATE_INDEX2_ID_SOURCE: u32 = 43123;
/// BatchID(50000).
pub const BATCH_ID: u32 = 50000;
/// BatchTotalMessages(50001).
pub const BATCH_TOTAL_MESSAGES: u32 = 50001;
/// BatchProcessMode(50002).
pub const BATCH_PROCESS_MODE: u32 = 50002;
