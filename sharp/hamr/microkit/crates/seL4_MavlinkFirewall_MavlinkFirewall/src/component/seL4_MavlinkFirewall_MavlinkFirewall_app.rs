// This file will not be overwritten if HAMR codegen is rerun

use data::*;
use crate::bridge::seL4_MavlinkFirewall_MavlinkFirewall_api::*;
use vstd::prelude::*;

use data::{
    SW::{SW_EthIpUdpHeaders_DIM_0, SW_RawEthernetMessage_DIM_0, SW_UdpPayload_DIM_0},
};

use mavlink_parser_vest::{
    parse_mavlink_msg, parse_validated_mavlink_msg, MavlinkMsg, MavlinkMsgMsg, MessageIdsV1, MessageIdsV2,
};
#[cfg(verus_keep_ghost)]
use mavlink_parser_vest::{spec_mavlink_msg, wire_integrity};
use mavlink_parser_vest::{MavlinkMsgSpec as SpecMavlinkMsg, MavlinkMsgMsgSpec as SpecMavlinkMsgMsg};
use vest_lib::core::spec::SpecParser;
use vstd::slice::slice_subrange;

verus! {
    const REJECTION_LIMIT: u16 = 20;
    const ERROR_THRESHOLD: u16 = 5;
}


// Need an allocator for the vest lib
#[cfg(not(test))]
use one_shot_mutex::sync::RawOneShotMutex;
#[cfg(not(test))]
use sel4_dlmalloc::{StaticDlmalloc, StaticHeap};

extern crate alloc;

#[cfg(not(test))]
const HEAP_SIZE: usize = 16 * 1024;

#[cfg(not(test))]
static HEAP: StaticHeap<HEAP_SIZE> = StaticHeap::new();

#[cfg(not(test))]
#[global_allocator]
static GLOBAL_ALLOCATOR: StaticDlmalloc<RawOneShotMutex> = StaticDlmalloc::new(HEAP.bounds());
// Allocator END

#[verus_verify]
pub struct seL4_MavlinkFirewall_MavlinkFirewall {
  // BEGIN MARKER STATE VARS
  pub rejected_count: u16,
  // END MARKER STATE VARS
  pub recovery_timeout_reported: bool,
}

#[verus_verify]
impl seL4_MavlinkFirewall_MavlinkFirewall {
  pub fn new() -> Self
  {
    Self {
      // BEGIN MARKER STATE VAR INIT
      rejected_count: 0,
      // END MARKER STATE VAR INIT
      recovery_timeout_reported: false,
    }
  }

  #[verus_spec(
    requires
      // The generated initialization API starts with empty output ports.
      old(api).Out0.is_none(), old(api).Out1.is_none(),
      old(api).Out2.is_none(), old(api).Out3.is_none(),
    ensures
      // BEGIN MARKER INITIALIZATION ENSURES
      // guarantee llr_11_initial_count
      final(self).rejected_count == 0u16,
      // guarantee llr_11_initial_error_status
      final(api).ErrorStatus == false,
      // guarantee hlr_21_initial_output0
      final(api).Out0.is_none(),
      // guarantee hlr_21_initial_output1
      final(api).Out1.is_none(),
      // guarantee hlr_21_initial_output2
      final(api).Out2.is_none(),
      // guarantee hlr_21_initial_output3
      final(api).Out3.is_none(),
      // END MARKER INITIALIZATION ENSURES
  )]
  pub fn initialize<API: seL4_MavlinkFirewall_MavlinkFirewall_Put_Api> (
    &mut self,
    api: &mut seL4_MavlinkFirewall_MavlinkFirewall_Application_Api<API>)
  {
    self.rejected_count = 0;
    self.recovery_timeout_reported = false;
    api.put_ErrorStatus(false);
  }

  #[verus_spec(
    requires
      // BEGIN MARKER TIME TRIGGERED REQUIRES
      // assume AADL_Requirement
      //   All outgoing event ports must be empty
      old(api).Out0.is_none(),
      old(api).Out1.is_none(),
      old(api).Out2.is_none(),
      old(api).Out3.is_none(),
      // assume hlr_31_count_pre_bound
      old(self).rejected_count <= rejection_limit(),
      // END MARKER TIME TRIGGERED REQUIRES
    ensures
      // BEGIN MARKER TIME TRIGGERED ENSURES
      // guarantee hlr_31_count_post_bound
      final(self).rejected_count <= rejection_limit(),
      // guarantee llr_13_count_monotonic
      final(self).rejected_count >= old(self).rejected_count,
      // guarantee hlr_31_llr_13_count_update
      (final(api).Mode == SW::OperatingMode::Normal) ==>
        (final(self).rejected_count == saturated_rejection_count(old(self).rejected_count, rejection_total(final(api).In0.is_some() && !(msg_is_allowed(final(api).In0.unwrap())), final(api).In1.is_some() && !(msg_is_allowed(final(api).In1.unwrap())), final(api).In2.is_some() && !(msg_is_allowed(final(api).In2.unwrap())), final(api).In3.is_some() && !(msg_is_allowed(final(api).In3.unwrap()))))),
      // guarantee llr_13_recovery_retains_count
      (final(api).Mode == SW::OperatingMode::Recovery) ==>
        (final(self).rejected_count == old(self).rejected_count),
      // guarantee hlr_25_llr_12_post_count_status
      final(api).ErrorStatus == (final(self).rejected_count >= error_threshold()),
      // guarantee hlr_22_llr_3_lane0_allow
      (final(api).Mode == SW::OperatingMode::Normal) &&
        final(api).In0.is_some() &&
        msg_is_allowed(final(api).In0.unwrap()) ==>
        final(api).Out0.is_some() &&
          (final(api).Out0.unwrap() == final(api).In0.unwrap()),
      // guarantee hlr_19_20_32_lane0_reject
      (final(api).Mode == SW::OperatingMode::Normal) &&
        final(api).In0.is_some() &&
        !(msg_is_allowed(final(api).In0.unwrap())) ==>
        final(api).Out0.is_none(),
      // guarantee hlr_21_lane0_no_input
      !(final(api).In0.is_some()) ==> final(api).Out0.is_none(),
      // guarantee hlr_28_llr_10_lane0_recovery
      (final(api).Mode == SW::OperatingMode::Recovery) ==>
        final(api).Out0.is_none(),
      // guarantee hlr_22_llr_3_lane1_allow
      (final(api).Mode == SW::OperatingMode::Normal) &&
        final(api).In1.is_some() &&
        msg_is_allowed(final(api).In1.unwrap()) ==>
        final(api).Out1.is_some() &&
          (final(api).Out1.unwrap() == final(api).In1.unwrap()),
      // guarantee hlr_19_20_32_lane1_reject
      (final(api).Mode == SW::OperatingMode::Normal) &&
        final(api).In1.is_some() &&
        !(msg_is_allowed(final(api).In1.unwrap())) ==>
        final(api).Out1.is_none(),
      // guarantee hlr_21_lane1_no_input
      !(final(api).In1.is_some()) ==> final(api).Out1.is_none(),
      // guarantee hlr_28_llr_10_lane1_recovery
      (final(api).Mode == SW::OperatingMode::Recovery) ==>
        final(api).Out1.is_none(),
      // guarantee hlr_22_llr_3_lane2_allow
      (final(api).Mode == SW::OperatingMode::Normal) &&
        final(api).In2.is_some() &&
        msg_is_allowed(final(api).In2.unwrap()) ==>
        final(api).Out2.is_some() &&
          (final(api).Out2.unwrap() == final(api).In2.unwrap()),
      // guarantee hlr_19_20_32_lane2_reject
      (final(api).Mode == SW::OperatingMode::Normal) &&
        final(api).In2.is_some() &&
        !(msg_is_allowed(final(api).In2.unwrap())) ==>
        final(api).Out2.is_none(),
      // guarantee hlr_21_lane2_no_input
      !(final(api).In2.is_some()) ==> final(api).Out2.is_none(),
      // guarantee hlr_28_llr_10_lane2_recovery
      (final(api).Mode == SW::OperatingMode::Recovery) ==>
        final(api).Out2.is_none(),
      // guarantee hlr_22_llr_3_lane3_allow
      (final(api).Mode == SW::OperatingMode::Normal) &&
        final(api).In3.is_some() &&
        msg_is_allowed(final(api).In3.unwrap()) ==>
        final(api).Out3.is_some() &&
          (final(api).Out3.unwrap() == final(api).In3.unwrap()),
      // guarantee hlr_19_20_32_lane3_reject
      (final(api).Mode == SW::OperatingMode::Normal) &&
        final(api).In3.is_some() &&
        !(msg_is_allowed(final(api).In3.unwrap())) ==>
        final(api).Out3.is_none(),
      // guarantee hlr_21_lane3_no_input
      !(final(api).In3.is_some()) ==> final(api).Out3.is_none(),
      // guarantee hlr_28_llr_10_lane3_recovery
      (final(api).Mode == SW::OperatingMode::Recovery) ==>
        final(api).Out3.is_none(),
      // END MARKER TIME TRIGGERED ENSURES
  )]
  pub fn timeTriggered<API: seL4_MavlinkFirewall_MavlinkFirewall_Full_Api> (
    &mut self,
    api: &mut seL4_MavlinkFirewall_MavlinkFirewall_Application_Api<API>)
  {
    if let SW::OperatingMode::Normal = api.get_Mode() {
      if let Some(carrier) = api.get_In0() {
        if accept_input(&mut self.rejected_count, carrier) {
          api.put_Out0(carrier);
        }
      }

      if let Some(carrier) = api.get_In1() {
        if accept_input(&mut self.rejected_count, carrier) {
          api.put_Out1(carrier);
        }
      }

      if let Some(carrier) = api.get_In2() {
        if accept_input(&mut self.rejected_count, carrier) {
          api.put_Out2(carrier);
        }
      }

      if let Some(carrier) = api.get_In3() {
        if accept_input(&mut self.rejected_count, carrier) {
          api.put_Out3(carrier);
        }
      }
    }

    api.put_ErrorStatus(self.rejected_count >= ERROR_THRESHOLD);
  }

  pub fn notify(
    &mut self,
    channel: microkit_channel)
  {
    // this method is called when the monitor does not handle the passed in channel
    match channel {
      _ => {
        log_warn_channel(channel)
      }
    }
  }
}

#[verus_verify(external_body)]
pub fn log_info(msg: &str)
{
  log::info!("{0}", msg);
}

#[verus_verify(external_body)]
pub(super) fn log_recovery_timeout() {
  log::error!("MAVLink firewall mode-transition timeout");
}

#[verus_verify(external_body)]
pub fn log_warn_channel(channel: u32)
{
  log::warn!("Unexpected channel: {0}", channel);
}

verus! {

  // BEGIN MARKER GUMBO METHODS
  /// Verus wrapper for the GUMBO spec function `test` that delegates to the developer-supplied Verus
  /// specification function that must have the following signature:
  /// 
  ///   pub open spec fn msg_is_wellformed__developer_verus(msg: SW::MAVLinkUDPMessage_Impl) -> (res: bool) { ... }
  /// 
  /// The semantics of the GUMBO spec function are entirely defined by the developer-supplied implementation.
  pub open spec fn msg_is_wellformed(msg: SW::MAVLinkUDPMessage_Impl) -> bool
  {
    msg_is_wellformed__developer_verus(msg)
  }

  /// Verus wrapper for the GUMBO spec function `test` that delegates to the developer-supplied Verus
  /// specification function that must have the following signature:
  /// 
  ///   pub open spec fn msg_is_mav_cmd_flash_bootloader__developer_verus(msg: SW::MAVLinkUDPMessage_Impl) -> (res: bool) { ... }
  /// 
  /// The semantics of the GUMBO spec function are entirely defined by the developer-supplied implementation.
  pub open spec fn msg_is_mav_cmd_flash_bootloader(msg: SW::MAVLinkUDPMessage_Impl) -> bool
  {
    msg_is_mav_cmd_flash_bootloader__developer_verus(msg)
  }

  /// Verus wrapper for the GUMBO spec function `test` that delegates to the developer-supplied Verus
  /// specification function that must have the following signature:
  /// 
  ///   pub open spec fn msg_is_secure_command_flash_bootloader__developer_verus(msg: SW::MAVLinkUDPMessage_Impl) -> (res: bool) { ... }
  /// 
  /// The semantics of the GUMBO spec function are entirely defined by the developer-supplied implementation.
  pub open spec fn msg_is_secure_command_flash_bootloader(msg: SW::MAVLinkUDPMessage_Impl) -> bool
  {
    msg_is_secure_command_flash_bootloader__developer_verus(msg)
  }

  pub open spec fn payload_fits_carrier(msg: SW::MAVLinkUDPMessage_Impl) -> bool
  {
    (msg.ethernet_frame.len() == 1600) &&
      (msg.payload_offset <= 1600u16) &&
      (msg.payload_length <= 1600u16 - msg.payload_offset)
  }

  pub open spec fn msg_is_blacklisted(msg: SW::MAVLinkUDPMessage_Impl) -> bool
  {
    msg_is_mav_cmd_flash_bootloader(msg) || msg_is_secure_command_flash_bootloader(msg)
  }

  pub open spec fn msg_is_allowed(msg: SW::MAVLinkUDPMessage_Impl) -> bool
  {
    payload_fits_carrier(msg) && msg_is_wellformed(msg) &&
      !(msg_is_blacklisted(msg))
  }

  pub open spec fn rejection_limit() -> u16
  {
    20u16
  }

  pub open spec fn error_threshold() -> u16
  {
    5u16
  }

  pub open spec fn rejection_total(
    lane0: bool,
    lane1: bool,
    lane2: bool,
    lane3: bool) -> u16
  {
    ((if (lane0) {
      1u16
    } else {
      0u16
    }) +
      (if (lane1) {
        1u16
      } else {
        0u16
      }) +
      (if (lane2) {
        1u16
      } else {
        0u16
      }) +
      (if (lane3) {
        1u16
      } else {
        0u16
      })) as u16
  }

  pub open spec fn saturated_rejection_count(
    count: u16,
    increment: u16) -> u16
  {
    if (count >= rejection_limit()) {
      rejection_limit()
    } else {
      if (increment >= rejection_limit() - count) {
        rejection_limit()
      } else {
        (count + increment) as u16
      }
    }
  }
  // END MARKER GUMBO METHODS

  /// Developer-supplied Verus realization of the GUMBO spec function `test`.
  /// 
  /// This function may be freely refined as long as it remains a pure Verus `spec fn`.
  pub open spec fn msg_is_wellformed__developer_verus(msg: SW::MAVLinkUDPMessage_Impl) -> (res: bool)
  {
    payload_fits_carrier(msg) && wire_integrity(spec_carrier_payload(msg))
  }

  /// Developer-supplied Verus realization of the GUMBO spec function `test`.
  /// 
  /// This function may be freely refined as long as it remains a pure Verus `spec fn`.
  pub open spec fn msg_is_mav_cmd_flash_bootloader__developer_verus(msg: SW::MAVLinkUDPMessage_Impl) -> (res: bool)
  {
    if payload_fits_carrier(msg) {
        match spec_mavlink_msg().spec_parse(spec_carrier_payload(msg)) {
            Some((_, msg)) => spec_msg_is_flash_bootloader(msg),
            None => false,
        }
    } else {
        false
    }
  }

}

verus! {

  /// Developer-supplied GUMBOX realization of the GUMBO spec function `test`.
  /// 
  /// This function may be freely refined.
  pub exec fn msg_is_wellformed__developer_gumbox(msg: SW::MAVLinkUDPMessage_Impl) -> (res: bool)
    ensures
      res == msg_is_wellformed__developer_verus(msg),
  {
    match carrier_payload(&msg) {
        Some(payload) => parse_validated_mavlink_msg(payload).is_some(),
        None => false,
    }
  }

  /// Developer-supplied GUMBOX realization of the GUMBO spec function `test`.
  /// 
  /// This function may be freely refined.
  pub exec fn msg_is_mav_cmd_flash_bootloader__developer_gumbox(msg: SW::MAVLinkUDPMessage_Impl) -> (res: bool)
    ensures
      res == msg_is_mav_cmd_flash_bootloader__developer_verus(msg),
  {
    let payload = match carrier_payload(&msg) {
        Some(payload) => payload,
        None => return false,
    };
    match parse_mavlink_msg(payload) {
        Ok((_, msg)) => msg_is_flash_bootloader(&msg),
        Err(_) => false,
    }
  }

}

// Application helpers
verus! {
// Spec Helpers
    pub open spec fn spec_msg_is_flash_bootloader(msg: SpecMavlinkMsg) -> bool
    {
        spec_msg_v1_is_flash_bootloader(msg) || spec_msg_v2_is_flash_bootloader(msg)
    }

    pub open spec fn spec_msg_v1_is_flash_bootloader(msg: SpecMavlinkMsg) -> bool
    {
        msg.msg matches SpecMavlinkMsgMsg::MavLink1(mv1) &&
            (mv1.msgid == MessageIdsV1::CommandInt || mv1.msgid == MessageIdsV1::CommandLong) &&
            (spec_payload_get_cmd(mv1.payload) matches Some(cmd) && cmd == 42650)
    }

    pub open spec fn spec_msg_v2_is_flash_bootloader(msg: SpecMavlinkMsg) -> bool
    {
        msg.msg matches SpecMavlinkMsgMsg::MavLink2(mv2) &&
            (mv2.msgid == MessageIdsV2::CommandInt || mv2.msgid == MessageIdsV2::CommandLong) &&
            (spec_payload_get_cmd(mv2.payload) matches Some(cmd) && cmd == 42650)
    }

    pub open spec fn spec_payload_get_cmd(payload: Seq<u8>) -> Option<u16>
    {
        if payload.len() >= 30 {
            Some((payload[28] as u16) | ((payload[29] as u16) << 8))
        } else {
            None
        }
    }

    fn accept_input(count: &mut u16, carrier: SW::MAVLinkUDPMessage_Impl) -> (allowed: bool)
        requires
            *old(count) <= rejection_limit(),
        ensures
            allowed == msg_is_allowed(carrier),
            *final(count) == saturated_rejection_count(*old(count), if allowed { 0 } else { 1 }),
            *old(count) <= *final(count) <= rejection_limit(),
    {
        let allowed = can_send(carrier);
        if !allowed && *count < REJECTION_LIMIT {
            *count += 1;
        }
        allowed
    }

    fn can_send(carrier: SW::MAVLinkUDPMessage_Impl) -> (allowed: bool)
        ensures allowed == msg_is_allowed(carrier),
    {
        let Some(payload) = carrier_payload(&carrier) else {
            log_info("Throw away out-of-bounds MAVLink carrier");
            return false;
        };
        match parse_validated_mavlink_msg(payload) {
            Some(msg) => {
                if msg_is_flash_bootloader(&msg) || msg_is_secure_flash_bootloader(&msg) {
                    log_info("Throw away flash bootloader command");
                    false
                } else {
                    true
                }
            },
            _ => {
                log_info("Throw away malformed MAVLink");
                false
            }
        }
    }

    fn msg_is_flash_bootloader(msg: &MavlinkMsg) -> (r: bool)
        ensures
             r == spec_msg_is_flash_bootloader(msg.deep_view())
    {
        // Upstream Vest makes deep views opaque; expose the generated field
        // relationships before relating executable values to the specification.
        proof {
            msg.lemma_deep_view_fields();
            msg.msg.lemma_deep_view_fields();
            match &msg.msg {
                MavlinkMsgMsg::MavLink1(v1) => {
                    v1.lemma_deep_view_fields();
                    v1.msgid.lemma_deep_view();
                },
                MavlinkMsgMsg::MavLink2(v2) => {
                    v2.lemma_deep_view_fields();
                    v2.msgid.lemma_deep_view();
                },
            }
        }
        let command = match &msg.msg {
            MavlinkMsgMsg::MavLink1(v1_msg) =>
                match v1_msg.msgid {
                    MessageIdsV1::CommandInt | MessageIdsV1::CommandLong =>
                    payload_get_cmd(v1_msg.payload),
                    _ => None,
                }
            MavlinkMsgMsg::MavLink2(v2_msg) => {
                let msgid = v2_msg.msgid;
                match msgid {
                MessageIdsV2::CommandInt | MessageIdsV2::CommandLong =>
                    payload_get_cmd(v2_msg.payload),
                    _ => None
                }
            },
        };

        match command {
            Some(cmd) => cmd == 42650,
            None => false,
        }

    }

    /// Gets the command for a CommandInt or CommandLong payload
    ///
    /// Workaround for current vest deficiency
    fn payload_get_cmd(payload: &[u8]) -> (o: Option<u16>)
        ensures
            o == spec_payload_get_cmd(payload@),
    {
        if payload.len() >= 30 {
            Some((payload[28] as u16) | ((payload[29] as u16) << 8))
        } else {
            None
        }
    }

#[verifier::external_body]
pub fn log_trace(msg: &str) {
    log::trace!("{0}", msg);
}

}

#[cfg(test)]
mod upstream_vest_tests {
    use super::*;

    fn command(version: u8, msgid: u8, cmd: u16, signed: bool) -> SW::UdpPayload {
        let mut bytes = [0; SW_UdpPayload_DIM_0];
        bytes[0] = if version == 1 { 0xfe } else { 0xfd };
        bytes[1] = 30;
        let payload_offset = if version == 1 {
            bytes[3] = 1;
            bytes[4] = 1;
            bytes[5] = msgid;
            6
        } else {
            bytes[2] = u8::from(signed);
            bytes[5] = 1;
            bytes[6] = 1;
            bytes[7] = msgid;
            10
        };
        bytes[payload_offset + 28..payload_offset + 30].copy_from_slice(&cmd.to_le_bytes());
        bytes
    }

    fn carrier(payload: &[u8]) -> SW::MAVLinkUDPMessage_Impl {
        let mut carrier = SW::MAVLinkUDPMessage_Impl::default();
        let start = 42;
        carrier.ethernet_frame[start..start + payload.len()].copy_from_slice(payload);
        carrier.payload_offset = start as u16;
        carrier.payload_length = payload.len() as u16;
        carrier
    }

    fn wire_length(version: u8) -> usize {
        if version == 1 { 38 } else { 42 }
    }

    #[test]
    fn flash_bootloader_commands_are_blocked_for_both_versions() {
        for version in [1, 2] {
            for msgid in [75, 76] {
                let bytes = command(version, msgid, 42650, false);
                let bytes = carrier(&bytes[..wire_length(version)]);
                assert!(msg_is_mav_cmd_flash_bootloader__developer_gumbox(bytes));
            }
        }
    }

    #[test]
    fn other_commands_are_not_blacklisted() {
        for version in [1, 2] {
            let bytes = command(version, 76, 400, false);
            let (_, parsed) = parse_mavlink_msg(&bytes[..wire_length(version)]).unwrap();
            assert!(!msg_is_flash_bootloader(&parsed));
        }
    }

    #[test]
    fn secure_command_classifies_the_decoded_operation_with_zero_extension() {
        let heartbeat = [253, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 213, 44];
        let (_, mut parsed) = parse_mavlink_msg(&heartbeat).unwrap();
        let MavlinkMsgMsg::MavLink2(ref mut v2) = parsed.msg else { unreachable!() };
        v2.msgid = MessageIdsV2::Unknown(11004);

        for (payload, blocked) in [
            (&[0, 0, 0, 0][..], false),
            (&[0, 0, 0, 0, 1][..], false),
            (&[0, 0, 0, 0, 7][..], true),
            (&[0, 0, 0, 0, 7, 0][..], true),
            (&[0, 0, 0, 0, 7, 0, 0][..], true),
            (&[0, 0, 0, 0, 7, 0, 0, 0][..], true),
            (&[0, 0, 0, 0, 7, 1, 0, 0][..], false),
            (&[0, 0, 0, 0, 7, 0, 1, 0][..], false),
            (&[0, 0, 0, 0, 7, 0, 0, 1][..], false),
        ] {
            let MavlinkMsgMsg::MavLink2(ref mut v2) = parsed.msg else { unreachable!() };
            v2.payload = payload;
            assert_eq!(msg_is_secure_flash_bootloader(&parsed), blocked);
        }
    }

    #[test]
    fn rejects_carrier_overflow_and_invalid_sender_fields() {
        let mut outside_carrier = SW::MAVLinkUDPMessage_Impl::default();
        outside_carrier.payload_offset = 1599;
        outside_carrier.payload_length = 2;
        assert!(!can_send(outside_carrier));
        assert!(!msg_is_wellformed__developer_gumbox(outside_carrier));
        assert!(!msg_is_secure_command_flash_bootloader__developer_gumbox(outside_carrier));

        let valid_v1 = [254, 9, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 67, 72];
        assert!(can_send(carrier(&valid_v1)));
        let sender_id_zero = [253, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 179];
        assert!(parse_mavlink_msg(&sender_id_zero).is_err());
        assert!(!can_send(carrier(&sender_id_zero)));
        assert!(!msg_is_wellformed__developer_gumbox(carrier(&sender_id_zero)));
    }

    #[test]
    fn signed_v2_requires_the_signature_bytes() {
        let bytes = command(2, 76, 42650, true);
        assert!(parse_mavlink_msg(&bytes[..55]).is_ok());
        assert!(parse_mavlink_msg(&bytes[..54]).is_err());
        assert!(!can_send(carrier(&bytes[..55])));
    }

    #[test]
    fn malformed_magic_and_truncated_payload_are_rejected() {
        let mut bytes = command(1, 76, 400, false);
        assert!(parse_mavlink_msg(&bytes[..35]).is_err());
        assert!(!can_send(carrier(&bytes[..39])));
        bytes[0] = 0;
        let bytes = carrier(&bytes[..38]);
        assert!(!msg_is_wellformed__developer_gumbox(bytes));
        assert!(!can_send(bytes));
    }
}

verus! {
    pub open spec fn spec_secure_flash_bootloader(msg: SpecMavlinkMsg) -> bool {
        msg.msg matches SpecMavlinkMsgMsg::MavLink2(v2) &&
            v2.msgid == MessageIdsV2::Unknown(11004) &&
            operation_is_flash_bootloader(v2.payload)
    }

    // MAVLink 2 omits a trailing zero suffix. An omitted operation byte is zero.
    // The operation is a little-endian u32 at payload offsets 4 through 7.
    pub open spec fn operation_is_flash_bootloader(payload: Seq<u8>) -> bool {
        payload.len() > 4 && payload[4] == 7 &&
            (payload.len() <= 5 || payload[5] == 0) &&
            (payload.len() <= 6 || payload[6] == 0) &&
            (payload.len() <= 7 || payload[7] == 0)
    }

    fn msg_is_secure_flash_bootloader(msg: &MavlinkMsg) -> (blocked: bool)
        ensures blocked == spec_secure_flash_bootloader(msg.deep_view()),
    {
        proof {
            msg.lemma_deep_view_fields();
            msg.msg.lemma_deep_view_fields();
        }
        if let MavlinkMsgMsg::MavLink2(v2) = &msg.msg {
            proof {
                v2.lemma_deep_view_fields();
                v2.msgid.lemma_deep_view();
            }
            let payload = v2.payload;
            matches!(v2.msgid, MessageIdsV2::Unknown(11004)) &&
                payload.len() > 4 && payload[4] == 7 &&
                (payload.len() <= 5 || payload[5] == 0) &&
                (payload.len() <= 6 || payload[6] == 0) &&
                (payload.len() <= 7 || payload[7] == 0)
        } else {
            false
        }
    }

    pub open spec fn msg_is_secure_command_flash_bootloader__developer_verus(
        msg: SW::MAVLinkUDPMessage_Impl,
    ) -> bool {
        if payload_fits_carrier(msg) {
            match spec_mavlink_msg().spec_parse(spec_carrier_payload(msg)) {
                Some((_, parsed)) => spec_secure_flash_bootloader(parsed),
                None => false,
            }
        } else {
            false
        }
    }

    pub exec fn msg_is_secure_command_flash_bootloader__developer_gumbox(
        msg: SW::MAVLinkUDPMessage_Impl,
    ) -> (blocked: bool)
        ensures blocked == msg_is_secure_command_flash_bootloader__developer_verus(msg),
    {
        let Some(payload) = carrier_payload(&msg) else {
            return false;
        };
        match parse_mavlink_msg(payload) {
            Ok((_, parsed)) => msg_is_secure_flash_bootloader(&parsed),
            Err(_) => false,
        }
    }

    pub open spec fn spec_carrier_payload(msg: SW::MAVLinkUDPMessage_Impl) -> Seq<u8> {
        if payload_fits_carrier(msg) {
            msg.ethernet_frame@.subrange(msg.payload_offset as int,
                msg.payload_offset as int + msg.payload_length as int)
        } else { Seq::empty() }
    }

    fn carrier_payload(msg: &SW::MAVLinkUDPMessage_Impl) -> (payload: Option<&[u8]>)
        ensures
            payload.is_some() == payload_fits_carrier(*msg),
            payload.is_some() ==> payload.unwrap()@ == spec_carrier_payload(*msg),
    {
        let start = msg.payload_offset as usize;
        let length = msg.payload_length as usize;
        if start > msg.ethernet_frame.len() || length > msg.ethernet_frame.len() - start {
            None
        } else {
            Some(slice_subrange(&msg.ethernet_frame, start, start + length))
        }
    }
}
