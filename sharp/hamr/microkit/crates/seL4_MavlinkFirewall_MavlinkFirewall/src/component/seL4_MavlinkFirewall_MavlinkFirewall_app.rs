// This file will not be overwritten if HAMR codegen is rerun

use data::*;
use crate::bridge::seL4_MavlinkFirewall_MavlinkFirewall_api::*;
use vstd::prelude::*;

use data::{
    SW::{SW_EthIpUdpHeaders_DIM_0, SW_RawEthernetMessage_DIM_0, SW_UdpPayload_DIM_0},
};

use mavlink_parser_vest::{
    parse_mavlink_msg, MavlinkMsg, MavlinkMsgMsg, MessageIdsV1, MessageIdsV2,
};
#[cfg(verus_keep_ghost)]
use mavlink_parser_vest::spec_mavlink_msg;
use mavlink_parser_vest::{MavlinkMsgSpec as SpecMavlinkMsg, MavlinkMsgMsgSpec as SpecMavlinkMsgMsg};
use vest_lib::core::spec::SpecParser;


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
}

#[verus_verify]
impl seL4_MavlinkFirewall_MavlinkFirewall {
  pub fn new() -> Self
  {
    Self {
      // BEGIN MARKER STATE VAR INIT
      rejected_count: 0,
      // END MARKER STATE VAR INIT
    }
  }

  #[verus_spec(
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
      final(self).rejected_count == saturated_rejection_count(old(self).rejected_count, rejection_total(final(api).In0.is_some() && !(msg_is_allowed(final(api).In0.unwrap())), final(api).In1.is_some() && !(msg_is_allowed(final(api).In1.unwrap())), final(api).In2.is_some() && !(msg_is_allowed(final(api).In2.unwrap())), final(api).In3.is_some() && !(msg_is_allowed(final(api).In3.unwrap())))),
      // guarantee hlr_25_llr_12_post_count_status
      final(api).ErrorStatus == (final(self).rejected_count >= error_threshold()),
      // guarantee hlr_22_llr_3_lane0_allow
      (final(api).Mode == SW::OperatingMode::Normal) &&
        final(api).In0.is_some() &&
        msg_is_allowed(final(api).In0.unwrap()) ==>
        final(api).Out0.is_some() &&
          (final(api).Out0.unwrap() == final(api).In0.unwrap()),
      // guarantee hlr_19_20_32_lane0_reject
      final(api).In0.is_some() && !(msg_is_allowed(final(api).In0.unwrap())) ==>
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
      final(api).In1.is_some() && !(msg_is_allowed(final(api).In1.unwrap())) ==>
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
      final(api).In2.is_some() && !(msg_is_allowed(final(api).In2.unwrap())) ==>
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
      final(api).In3.is_some() && !(msg_is_allowed(final(api).In3.unwrap())) ==>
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
    if let Some(udp_frame) = api.get_In0() {
        if can_send(udp_frame) {
            api.put_Out0(udp_frame);
        }
    }

    if let Some(udp_frame) = api.get_In1() {
        if can_send(udp_frame) {
            api.put_Out1(udp_frame);
        }
    }

    if let Some(udp_frame) = api.get_In2() {
        if can_send(udp_frame) {
            api.put_Out2(udp_frame);
        }
    }

    if let Some(udp_frame) = api.get_In3() {
        if can_send(udp_frame) {
            api.put_Out3(udp_frame);
        }
    }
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
    spec_mavlink_msg().spec_parse(spec_carrier_payload(msg)).is_some()
  }

  /// Developer-supplied Verus realization of the GUMBO spec function `test`.
  /// 
  /// This function may be freely refined as long as it remains a pure Verus `spec fn`.
  pub open spec fn msg_is_mav_cmd_flash_bootloader__developer_verus(msg: SW::MAVLinkUDPMessage_Impl) -> (res: bool)
  {
    match spec_mavlink_msg().spec_parse(spec_carrier_payload(msg)) {
        Some((_, msg)) => spec_msg_is_flash_bootloader(msg),
        None => false,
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
        Some(payload) => parse_mavlink_msg(payload).is_ok(),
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

    // Exec Code
    fn can_send(carrier: SW::MAVLinkUDPMessage_Impl) -> bool
    {
        let start = carrier.payload_offset as usize;
        let length = carrier.payload_length as usize;
        if start > carrier.ethernet_frame.len() || length > carrier.ethernet_frame.len() - start {
            log_info("Throw away out-of-bounds MAVLink carrier");
            return false;
        }
        // W1 interface adaptation only: legacy Vest classification remains until
        // W2 supplies full framing/CRC/dialect/blacklist implementations and proofs.
        match parse_mavlink_msg(&carrier.ethernet_frame[start..start + length]) {
            Ok((_, msg)) => !ex_msg_is_blacklisted(&msg),
            Err(_) => {
                log_info("Throw away malformed mavlink");
                false
            }
        }
    }

    fn ex_msg_is_blacklisted(msg: &MavlinkMsg) -> (r: bool)
        ensures
            r == spec_msg_is_flash_bootloader(msg.deep_view()),
    {
        let res = msg_is_flash_bootloader(msg);
        if res {
            log_info("Throw away flash bootloader command");
        }
        res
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

    #[test]
    fn flash_bootloader_commands_are_blocked_for_both_versions() {
        for version in [1, 2] {
            for msgid in [75, 76] {
                let bytes = command(version, msgid, 42650, false);
                assert!(msg_is_wellformed__developer_gumbox(bytes));
                assert!(msg_is_mav_cmd_flash_bootloader__developer_gumbox(bytes));
                assert!(!can_send(bytes));
            }
        }
    }

    #[test]
    fn other_commands_and_unknown_messages_remain_allowed() {
        for version in [1, 2] {
            assert!(can_send(command(version, 76, 400, false)));
            assert!(can_send(command(version, 42, 42650, false)));
        }
    }

    #[test]
    fn signed_v2_requires_the_signature_bytes() {
        let bytes = command(2, 76, 42650, true);
        assert!(parse_mavlink_msg(&bytes[..55]).is_ok());
        assert!(parse_mavlink_msg(&bytes[..54]).is_err());
        assert!(!can_send(bytes));
    }

    #[test]
    fn malformed_magic_and_truncated_payload_are_rejected() {
        let mut bytes = command(1, 76, 400, false);
        assert!(parse_mavlink_msg(&bytes[..35]).is_err());
        bytes[0] = 0;
        assert!(!msg_is_wellformed__developer_gumbox(bytes));
        assert!(!can_send(bytes));
    }
}

// CR-02 W1 scaffolding: W2 must replace this abstract hook and fail-stop oracle
// with the reviewed SECURE_COMMAND classifier before any functional acceptance.
verus! {
    pub uninterp spec fn msg_is_secure_command_flash_bootloader__developer_verus(
        msg: SW::MAVLinkUDPMessage_Impl) -> bool;

    pub exec fn msg_is_secure_command_flash_bootloader__developer_gumbox(
        msg: SW::MAVLinkUDPMessage_Impl) -> bool
    {
        unimplemented!("CR-02 W2: SECURE_COMMAND classification oracle")
    }

    pub open spec fn spec_carrier_payload(msg: SW::MAVLinkUDPMessage_Impl) -> Seq<u8> {
        if msg.payload_offset as int <= msg.ethernet_frame@.len() &&
            msg.payload_length as int <= msg.ethernet_frame@.len() - msg.payload_offset as int {
            msg.ethernet_frame@.subrange(msg.payload_offset as int,
                msg.payload_offset as int + msg.payload_length as int)
        } else { Seq::empty() }
    }
}

fn carrier_payload(msg: &SW::MAVLinkUDPMessage_Impl) -> Option<&[u8]> {
    let start = msg.payload_offset as usize;
    let length = msg.payload_length as usize;
    if start > msg.ethernet_frame.len() || length > msg.ethernet_frame.len() - start {
        None
    } else { Some(&msg.ethernet_frame[start..start + length]) }
}
