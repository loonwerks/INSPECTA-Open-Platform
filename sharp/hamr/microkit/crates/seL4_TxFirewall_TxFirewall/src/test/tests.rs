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
    crate::seL4_TxFirewall_TxFirewall_initialize();
  }

  #[test]
  #[serial]
  fn test_compute() {
    crate::seL4_TxFirewall_TxFirewall_initialize();
    crate::seL4_TxFirewall_TxFirewall_timeTriggered();
  }

  fn udp_frame(ip_length: u16, udp_length: u16) -> SW::RawEthernetMessage {
    let mut frame = [0; SW::SW_RawEthernetMessage_DIM_0];
    frame[..6].fill(0xff);
    frame[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
    frame[14] = 0x45;
    frame[16..18].copy_from_slice(&ip_length.to_be_bytes());
    frame[23] = 17;
    frame[38..40].copy_from_slice(&udp_length.to_be_bytes());
    frame
  }

  #[test]
  #[serial]
  fn test_tx_drops_malformed_udp() {
    use test_apis::*;

    crate::seL4_TxFirewall_TxFirewall_initialize();
    put_EthernetFramesTxIn0(Some(udp_frame(27, 8)));
    put_EthernetFramesTxIn1(Some(udp_frame(28, 7)));
    put_EthernetFramesTxIn2(Some(udp_frame(28, 9)));
    let valid = udp_frame(28, 8);
    put_EthernetFramesTxIn3(Some(valid));
    crate::seL4_TxFirewall_TxFirewall_timeTriggered();

    assert!(get_EthernetFramesTxOut0().is_none());
    assert!(get_EthernetFramesTxOut1().is_none());
    assert!(get_EthernetFramesTxOut2().is_none());
    assert_eq!(get_EthernetFramesTxOut3().unwrap().amessage, valid);
  }

  #[test]
  #[serial]
  fn test_tx_ipv4_carrier_boundary() {
    use test_apis::*;

    let maximum = udp_frame(1586, 1566);
    crate::seL4_TxFirewall_TxFirewall_initialize();
    put_concrete_inputs(
      Some(maximum), Some(udp_frame(1587, 1567)),
      Some(udp_frame(9000, 8980)), Some(udp_frame(65535, 65515)),
    );
    crate::seL4_TxFirewall_TxFirewall_timeTriggered();

    let output = get_EthernetFramesTxOut0().unwrap();
    assert_eq!(output.sz, 1600);
    assert_eq!(output.amessage, maximum);
    assert!([get_EthernetFramesTxOut1(), get_EthernetFramesTxOut2(), get_EthernetFramesTxOut3()].iter().all(Option::is_none));
  }

  fn arp_request() -> SW::RawEthernetMessage {
    let mut arp = [0; SW::SW_RawEthernetMessage_DIM_0];
    arp[..6].fill(0xff);
    arp[12..22].copy_from_slice(&[0x08, 0x06, 0, 1, 0x08, 0, 6, 4, 0, 1]);
    arp
  }

  #[test]
  #[serial]
  fn test_tx_arp_size_and_non_ipv4_rejection() {
    use test_apis::*;

    let arp = arp_request();
    let mut ipv6 = arp;
    ipv6[12..14].copy_from_slice(&0x86ddu16.to_be_bytes());

    crate::seL4_TxFirewall_TxFirewall_initialize();
    put_concrete_inputs(Some(arp), Some(ipv6), None, None);
    crate::seL4_TxFirewall_TxFirewall_timeTriggered();

    let output = get_EthernetFramesTxOut0().unwrap();
    assert_eq!(output.sz, 64);
    assert_eq!(output.amessage, arp);
    assert!(get_EthernetFramesTxOut1().is_none());
  }

  #[test]
  #[serial]
  fn test_gumbox_tx_decisions_on_every_lane() {
    use cb_apis::{testComputeCB, HarnessResult};

    let mut ipv6 = arp_request();
    ipv6[12..14].copy_from_slice(&0x86ddu16.to_be_bytes());
    for frame in [
      None,
      Some(arp_request()),
      Some(udp_frame(1586, 1566)),
      Some(udp_frame(28, 7)),
      Some(ipv6),
    ] {
      assert!(matches!(testComputeCB(frame, frame, frame, frame), HarnessResult::Passed));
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
    api_EthernetFramesTxIn0: generators::option_strategy_default(generators::SW_RawEthernetMessage_strategy_default()),
    api_EthernetFramesTxIn1: generators::option_strategy_default(generators::SW_RawEthernetMessage_strategy_default()),
    api_EthernetFramesTxIn2: generators::option_strategy_default(generators::SW_RawEthernetMessage_strategy_default()),
    api_EthernetFramesTxIn3: generators::option_strategy_default(generators::SW_RawEthernetMessage_strategy_default())
  }
}
