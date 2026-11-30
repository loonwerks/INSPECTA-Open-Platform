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

  #[test]
  #[serial]
  fn test_tx_drops_malformed_udp() {
    use test_apis::*;

    fn udp_frame(ip_length: u16, udp_length: u16) -> SW::RawEthernetMessage {
      let mut frame = [0; 1600];
      frame[..6].fill(0xff);
      frame[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
      frame[14] = 0x45;
      frame[16..18].copy_from_slice(&ip_length.to_be_bytes());
      frame[23] = 17;
      frame[38..40].copy_from_slice(&udp_length.to_be_bytes());
      frame
    }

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
