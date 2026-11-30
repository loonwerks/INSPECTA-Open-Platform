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
    crate::seL4_RxFirewall_RxFirewall_initialize();
  }

  #[test]
  #[serial]
  fn test_compute() {
    crate::seL4_RxFirewall_RxFirewall_initialize();
    test_apis::put_Mode(SW::OperatingMode::Normal);
    crate::seL4_RxFirewall_RxFirewall_timeTriggered();
  }

  fn udp_frame(src: u16, dst: u16, udp_length: u16) -> SW::RawEthernetMessage {
    let mut frame = [0; SW::SW_RawEthernetMessage_DIM_0];
    frame[..6].fill(0xff);
    frame[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
    frame[14] = 0x45;
    frame[16..18].copy_from_slice(&29u16.to_be_bytes());
    frame[23] = 17;
    frame[34..36].copy_from_slice(&src.to_be_bytes());
    frame[36..38].copy_from_slice(&dst.to_be_bytes());
    frame[38..40].copy_from_slice(&udp_length.to_be_bytes());
    frame[42] = 0xa5;
    frame
  }

  #[test]
  #[serial]
  fn test_udp_routes_in_normal_and_recovery() {
    use test_apis::*;

    let direct = udp_frame(67, 68, 9);
    let mavlink = udp_frame(14550, 14562, 9);
    let reserved_source = udp_frame(14550, 68, 9);
    let malformed = udp_frame(14550, 14562, 8);

    crate::seL4_RxFirewall_RxFirewall_initialize();
    put_concrete_inputs(SW::OperatingMode::Normal, Some(direct), Some(mavlink), Some(reserved_source), Some(malformed));
    crate::seL4_RxFirewall_RxFirewall_timeTriggered();

    assert_eq!(get_VmmOut0(), Some(direct));
    assert!(get_MavlinkOut0().is_none());
    assert!(get_VmmOut1().is_none());
    let carrier = get_MavlinkOut1().unwrap();
    assert_eq!(carrier.ethernet_frame, mavlink);
    assert_eq!((carrier.payload_offset, carrier.payload_length), (42, 1));
    assert!(get_VmmOut2().is_none() && get_MavlinkOut2().is_none());
    assert!(get_VmmOut3().is_none() && get_MavlinkOut3().is_none());

    crate::seL4_RxFirewall_RxFirewall_initialize();
    put_concrete_inputs(SW::OperatingMode::Recovery, Some(mavlink), Some(direct), Some(mavlink), Some(direct));
    crate::seL4_RxFirewall_RxFirewall_timeTriggered();

    assert!([get_VmmOut0(), get_VmmOut1(), get_VmmOut2(), get_VmmOut3()].iter().all(Option::is_none));
    assert!([get_MavlinkOut0(), get_MavlinkOut1(), get_MavlinkOut2(), get_MavlinkOut3()].iter().all(Option::is_none));
  }

  #[test]
  #[serial]
  fn test_gumbox_routes_on_every_lane() {
    use cb_apis::{testComputeCB, HarnessResult};

    let mut arp = [0; SW::SW_RawEthernetMessage_DIM_0];
    arp[..6].fill(0xff);
    arp[12..22].copy_from_slice(&[0x08, 0x06, 0, 1, 0x08, 0, 6, 4, 0, 1]);
    let mut tcp = udp_frame(67, 68, 9);
    tcp[16..18].copy_from_slice(&40u16.to_be_bytes());
    tcp[23] = 6;

    for mode in [SW::OperatingMode::Normal, SW::OperatingMode::Recovery] {
      for frame in [
        arp,
        tcp,
        udp_frame(67, 68, 9),
        udp_frame(14550, 14562, 9),
        udp_frame(14550, 68, 9),
        udp_frame(67, 14562, 9),
        udp_frame(14550, 14562, 8),
      ] {
        let result = testComputeCB(Some(frame), Some(frame), Some(frame), Some(frame), mode);
        assert!(matches!(result, HarnessResult::Passed));
      }
    }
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
    api_EthernetFramesRxIn0: generators::option_strategy_default(generators::SW_RawEthernetMessage_strategy_default()),
    api_EthernetFramesRxIn1: generators::option_strategy_default(generators::SW_RawEthernetMessage_strategy_default()),
    api_EthernetFramesRxIn2: generators::option_strategy_default(generators::SW_RawEthernetMessage_strategy_default()),
    api_EthernetFramesRxIn3: generators::option_strategy_default(generators::SW_RawEthernetMessage_strategy_default()),
    api_Mode: generators::SW_OperatingMode_strategy_default()
  }
}
