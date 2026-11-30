// This file will not be overwritten if HAMR codegen is rerun

use data::*;
use crate::bridge::seL4_ModeManager_ModeManager_api::*;
use vstd::prelude::*;

#[verus_verify]
pub struct seL4_ModeManager_ModeManager {
  // BEGIN MARKER STATE VARS
  pub retained_mode: SW::OperatingMode,
  // END MARKER STATE VARS
}

#[verus_verify]
impl seL4_ModeManager_ModeManager {
  pub fn new() -> Self
  {
    Self {
      // BEGIN MARKER STATE VAR INIT
      retained_mode: SW::OperatingMode::default(),
      // END MARKER STATE VAR INIT
    }
  }

  #[verus_spec(
    ensures
      // BEGIN MARKER INITIALIZATION ENSURES
      // guarantee hlr_23_llr_11_initial_mode
      final(self).retained_mode == SW::OperatingMode::Normal,
      // guarantee hlr_26_llr_11_initial_publication
      final(api).Mode == final(self).retained_mode,
      // END MARKER INITIALIZATION ENSURES
  )]
  pub fn initialize<API: seL4_ModeManager_ModeManager_Put_Api> (
    &mut self,
    api: &mut seL4_ModeManager_ModeManager_Application_Api<API>)
  {
    self.retained_mode = SW::OperatingMode::Normal;
    api.put_Mode(self.retained_mode);
  }

  #[verus_spec(
    requires
      // PLACEHOLDER MARKER TIME TRIGGERED REQUIRES
    ensures
      // BEGIN MARKER TIME TRIGGERED ENSURES
      // guarantee hlr_27_llr_14_latched_transition
      final(self).retained_mode ==
        (if (final(api).ErrorStatus ||
          (old(self).retained_mode == SW::OperatingMode::Recovery)) {
          SW::OperatingMode::Recovery
        } else {
          SW::OperatingMode::Normal
        }),
      // guarantee hlr_26_27_llr_14_current_publication
      final(api).Mode == final(self).retained_mode,
      // END MARKER TIME TRIGGERED ENSURES
  )]
  pub fn timeTriggered<API: seL4_ModeManager_ModeManager_Full_Api> (
    &mut self,
    api: &mut seL4_ModeManager_ModeManager_Application_Api<API>)
  {
    let error_status = api.get_ErrorStatus();
    if let SW::OperatingMode::Normal = self.retained_mode {
      if error_status {
        self.retained_mode = SW::OperatingMode::Recovery;
        log_info("ModeManager entered Recovery");
      }
    }
    api.put_Mode(self.retained_mode);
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

// PLACEHOLDER MARKER GUMBO METHODS
