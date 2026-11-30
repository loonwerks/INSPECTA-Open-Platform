// This file will not be overwritten if HAMR codegen is rerun

mod tests {
  // NOTE: need to run tests sequentially to prevent race conditions
  //       on the app and the testing apis which are static
  use serial_test::serial;

  use crate::test::util::*;
  use data::*;

  #[test]
  #[serial]
  fn test_initialization() {
    crate::seL4_MavlinkFirewall_MavlinkFirewall_initialize();
  }

  #[test]
  #[serial]
  fn test_compute() {
    crate::seL4_MavlinkFirewall_MavlinkFirewall_initialize();
    test_apis::put_Mode(SW::OperatingMode::Normal);
    crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
  }

  #[test]
  #[serial]
  fn test_normal_counts_all_lanes_and_publishes_post_count_status() {
    use test_apis::*;

    let malformed = SW::MAVLinkUDPMessage_Impl::default();
    crate::seL4_MavlinkFirewall_MavlinkFirewall_initialize();
    assert_eq!(get_rejected_count(), 0);
    assert!(!get_ErrorStatus());

    put_concrete_inputs(SW::OperatingMode::Normal, Some(malformed), Some(malformed), Some(malformed), Some(malformed));
    crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
    assert_eq!(get_rejected_count(), 4);
    assert!(!get_ErrorStatus());
    assert!([get_Out0(), get_Out1(), get_Out2(), get_Out3()].iter().all(Option::is_none));

    put_concrete_inputs(SW::OperatingMode::Normal, None, None, None, Some(malformed));
    crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
    assert_eq!(get_rejected_count(), 5);
    assert!(get_ErrorStatus());

    put_concrete_inputs_wGSV(19, SW::OperatingMode::Normal, Some(malformed), Some(malformed), Some(malformed), Some(malformed));
    crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
    assert_eq!(get_rejected_count(), 20);
    assert!(get_ErrorStatus());

    put_concrete_inputs(SW::OperatingMode::Normal, None, None, None, None);
    crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
    assert_eq!(get_rejected_count(), 20);
    assert!(get_ErrorStatus());
  }

  #[test]
  #[serial]
  fn test_recovery_retains_count_and_publishes_status_with_input() {
    use test_apis::*;

    let malformed = SW::MAVLinkUDPMessage_Impl::default();
    for count in [0, 4, 5, 19, 20] {
      crate::seL4_MavlinkFirewall_MavlinkFirewall_initialize();
      put_concrete_inputs_wGSV(
        count, SW::OperatingMode::Recovery,
        Some(malformed), Some(malformed), Some(malformed), Some(malformed),
      );
      crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
      assert_eq!(get_rejected_count(), count);
      assert_eq!(get_ErrorStatus(), count >= 5);
      assert!([get_Out0(), get_Out1(), get_Out2(), get_Out3()].iter().all(Option::is_none));
    }
  }

  #[test]
  #[serial]
  fn test_valid_file_transfer_is_preserved_only_in_normal() {
    use test_apis::*;

    // Legally truncated MAVLink 2 FILE_TRANSFER_PROTOCOL frame.
    let payload = [253, 1, 0, 0, 0, 1, 1, 110, 0, 0, 0, 238, 234];
    let mut carrier = SW::MAVLinkUDPMessage_Impl::default();
    carrier.payload_offset = 42;
    carrier.payload_length = payload.len() as u16;
    carrier.ethernet_frame[42..42 + payload.len()].copy_from_slice(&payload);

    for mode in [SW::OperatingMode::Normal, SW::OperatingMode::Recovery] {
      crate::seL4_MavlinkFirewall_MavlinkFirewall_initialize();
      put_concrete_inputs(mode, Some(carrier), Some(carrier), Some(carrier), Some(carrier));
      crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
      let expected = if matches!(mode, SW::OperatingMode::Normal) { Some(carrier) } else { None };
      assert_eq!([get_Out0(), get_Out1(), get_Out2(), get_Out3()], [expected; 4]);
      assert_eq!(get_rejected_count(), 0);
      assert!(!get_ErrorStatus());
      let result = cb_apis::testComputeCB(Some(carrier), Some(carrier), Some(carrier), Some(carrier), mode);
      assert!(matches!(result, cb_apis::HarnessResult::Passed));
    }
  }

  #[test]
  #[serial]
  fn test_generated_recovery_deadline_on_d2_and_reset_on_reboot() {
    use test_apis::*;

    fn timeout_reported() -> bool {
      unsafe { crate::app.as_ref().unwrap().recovery_timeout_reported }
    }

    let normal = SW::OperatingMode::Normal;
    let recovery = SW::OperatingMode::Recovery;
    for recovery_at in [Some(1), Some(2), Some(3), None] {
      crate::seL4_MavlinkFirewall_MavlinkFirewall_initialize();
      assert!(!timeout_reported());

      let malformed = SW::MAVLinkUDPMessage_Impl::default();
      put_concrete_inputs_wGSV(4, normal, Some(malformed), None, None, None);
      crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
      assert!(get_ErrorStatus());
      assert!(!timeout_reported(), "D0");

      for dispatch in 1..=4 {
        let mode = if recovery_at.is_some_and(|at| dispatch >= at) { recovery } else { normal };
        put_concrete_inputs(mode, None, None, None, None);
        crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
        let missed_deadline = recovery_at.is_none_or(|at| at > 2);
        assert_eq!(timeout_reported(), missed_deadline && dispatch >= 2, "D{dispatch}, recovery at {recovery_at:?}");
        assert!(get_ErrorStatus());
        assert_eq!(get_rejected_count(), 5);
      }
    }

    crate::seL4_MavlinkFirewall_MavlinkFirewall_initialize();
    assert!(!timeout_reported());
  }
}

mod GUMBOX_tests {
  use serial_test::serial;
  use proptest::prelude::*;

  use crate::test::util::*;
  use crate::testInitializeCB_macro;
  use crate::testComputeCB_macro;

  // number of valid (i.e., non-rejected) test cases that must be executed for the compute method.
  const numValidComputeTestCases: u32 = 100;

  // how many total test cases (valid + rejected) that may be attempted.
  //   0 means all inputs must satisfy the precondition (if present),
  //   5 means at most 5 rejected inputs are allowed per valid test case
  const computeRejectRatio: u32 = 5;

  const verbosity: u32 = 2;

  testInitializeCB_macro! {
    prop_testInitializeCB_macro, // test name
    config: ProptestConfig { // proptest configuration, built by overriding fields from default config
      cases: numValidComputeTestCases,
      max_global_rejects: numValidComputeTestCases * computeRejectRatio,
      verbose: verbosity,
      ..ProptestConfig::default()
    }
  }

  testComputeCB_macro! {
    prop_testComputeCB_macro, // test name
    config: ProptestConfig { // proptest configuration, built by overriding fields from default config
      cases: numValidComputeTestCases,
      max_global_rejects: numValidComputeTestCases * computeRejectRatio,
      verbose: verbosity,
      ..ProptestConfig::default()
    },
    // strategies for generating each component input
    api_In0: generators::option_strategy_default(generators::SW_MAVLinkUDPMessage_Impl_strategy_default()),
    api_In1: generators::option_strategy_default(generators::SW_MAVLinkUDPMessage_Impl_strategy_default()),
    api_In2: generators::option_strategy_default(generators::SW_MAVLinkUDPMessage_Impl_strategy_default()),
    api_In3: generators::option_strategy_default(generators::SW_MAVLinkUDPMessage_Impl_strategy_default()),
    api_Mode: generators::SW_OperatingMode_strategy_default()
  }
}
