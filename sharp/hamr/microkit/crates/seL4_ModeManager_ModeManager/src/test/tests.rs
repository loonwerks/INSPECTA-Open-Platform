// This file will not be overwritten if HAMR codegen is rerun

mod tests {
  // NOTE: need to run tests sequentially to prevent race conditions
  //       on the app and the testing apis which are static
  use serial_test::serial;

  use crate::test::util::*;
  use data::*;

  #[test]
  #[serial]
  fn test_mode_publication_transition_retention_and_reboot() {
    use crate::bridge::extern_c_api::OUT_Mode;
    use test_apis::*;

    let normal = SW::OperatingMode::Normal;
    let recovery = SW::OperatingMode::Recovery;
    crate::seL4_ModeManager_ModeManager_initialize();
    assert_eq!((get_retained_mode(), get_Mode()), (normal, normal));

    for (error_status, expected) in [
      (false, normal),
      (true, recovery),
      (true, recovery),
      (false, recovery),
    ] {
      // Require a fresh publication on every compute dispatch.
      *OUT_Mode.lock().unwrap_or_else(|e| e.into_inner()) = None;
      put_ErrorStatus(error_status);
      crate::seL4_ModeManager_ModeManager_timeTriggered();
      assert_eq!((get_retained_mode(), get_Mode()), (expected, expected));
    }

    crate::seL4_ModeManager_ModeManager_initialize();
    assert_eq!((get_retained_mode(), get_Mode()), (normal, normal));
  }

  #[test]
  fn test_oracles_reject_incorrect_state_or_publication() {
    use crate::bridge::seL4_ModeManager_ModeManager_GUMBOX as gumbo;

    let normal = SW::OperatingMode::Normal;
    let recovery = SW::OperatingMode::Recovery;
    assert!(!gumbo::initialize_IEP_Post(recovery, recovery));
    assert!(!gumbo::initialize_IEP_Post(normal, recovery));
    assert!(!gumbo::compute_CEP_T_Guar(normal, normal, true, normal));
    assert!(!gumbo::compute_CEP_T_Guar(recovery, normal, false, normal));
    assert!(!gumbo::compute_CEP_T_Guar(normal, recovery, true, normal));
  }
}

mod GUMBOX_tests {
  use serial_test::serial;
  use proptest::prelude::*;

  use crate::test::util::*;
  use crate::testInitializeCB_macro;
  use crate::testComputeCB_macro;
    use crate::testComputeCBwGSV_macro;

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
    api_ErrorStatus: generators::bool_strategy_default()
  }

  testComputeCBwGSV_macro! {
    prop_testComputeCBwGSV_macro, // test name
    config: ProptestConfig { // proptest configuration, built by overriding fields from default config
      cases: numValidComputeTestCases,
      max_global_rejects: numValidComputeTestCases * computeRejectRatio,
      verbose: verbosity,
      ..ProptestConfig::default()
    },
    // strategies for generating each component input
    In_retained_mode: generators::SW_OperatingMode_strategy_default(),
    api_ErrorStatus: generators::bool_strategy_default()
  }
}
