// Content between markers will be preserved if codegen is rerun

use crate::bridge::seL4_MavlinkFirewall_MavlinkFirewall_api::*;
use crate::bridge::seL4_MavlinkFirewall_MavlinkFirewall_GUMBOX as GUMBOX;
use data::*;
use super::seL4_MavlinkFirewall_MavlinkFirewall_app::{seL4_MavlinkFirewall_MavlinkFirewall, log_info};
use vstd::prelude::*;

// Instance of the R2U2 monitor.
static mut R2U2_MONITOR: Option<R2U2Monitor> = None;

verus! {
  #[allow(non_camel_case_types)]
  pub enum R2U2Property {
    hlr_30_llr_15_16_recovery_deadline,
  }

  impl seL4_MavlinkFirewall_MavlinkFirewall {
    pub fn handle_r2u2_verdict<API: seL4_MavlinkFirewall_MavlinkFirewall_Full_Api> (
      &mut self,
      api: &mut seL4_MavlinkFirewall_MavlinkFirewall_Application_Api<API>,
      property: R2U2Property,
      verdict: Option<bool>)

    {
      // BEGIN MARKER R2U2 VERDICT HANDLER
      // Optional implementation placeholder for handling R2U2 verdicts.
      match property {
        R2U2Property::hlr_30_llr_15_16_recovery_deadline => {
          match verdict {
            Some(true) => log_info("hlr_30_llr_15_16_recovery_deadline is currently True"),
            Some(false) => log_info("hlr_30_llr_15_16_recovery_deadline is currently False"),
            None => log_info("hlr_30_llr_15_16_recovery_deadline is currently unknown"),
          }
        },
        _ => {}
      }
      // END MARKER R2U2 VERDICT HANDLER
    }
  }
}

struct R2U2Monitor {
  monitor: r2u2_core::Monitor,
  // Cache latest verdict (if applicable) per C2PO specification between monitor steps.
  verdict_cache: [Option<r2u2_core::r2u2_verdict>; 1],
}

impl R2U2Monitor {
  fn new() -> Self {
    Self {
      monitor: r2u2_core::Monitor::default(),
      verdict_cache: [None; 1],
    }
  }
}

impl seL4_MavlinkFirewall_MavlinkFirewall {
  pub fn r2u2_monitor_initialize(&mut self)
  {
    let mut r2u2_monitor = R2U2Monitor::new();
    r2u2_core::update_binary_file(include_bytes!("spec.bin"), &mut r2u2_monitor.monitor);
    unsafe { R2U2_MONITOR = Some(r2u2_monitor); }
  }

  pub fn r2u2_monitor_pre_timeTriggered<API: seL4_MavlinkFirewall_MavlinkFirewall_Full_Api> (
    &mut self,
    api: &seL4_MavlinkFirewall_MavlinkFirewall_Application_Api<API>)
  {
    let Mode = api.peek_Mode();

    let r2u2_monitor = unsafe {
      R2U2_MONITOR.as_mut().expect("R2U2 monitor used before initialization")
    };

    r2u2_core::load_int_signal(&mut r2u2_monitor.monitor, 0, (self.rejected_count) as i32); // Loading signal in_rejected_count into index 0
    r2u2_core::load_int_signal(&mut r2u2_monitor.monitor, 1, (GUMBOX::error_threshold()) as i32); // Loading signal fn_error_threshold into index 1
    r2u2_core::load_int_signal(&mut r2u2_monitor.monitor, 3, Mode as i32); // Loading enum signal api_Mode into index 3
  }

  pub fn r2u2_monitor_post_timeTriggered<API: seL4_MavlinkFirewall_MavlinkFirewall_Full_Api> (
    &mut self,
    api: &mut seL4_MavlinkFirewall_MavlinkFirewall_Application_Api<API>)
  {
    let ErrorStatus = api.peek_ErrorStatus();

    let r2u2_monitor = unsafe {
      R2U2_MONITOR.as_mut().expect("R2U2 monitor used before initialization")
    };

    r2u2_core::load_bool_signal(&mut r2u2_monitor.monitor, 2, ErrorStatus); // Loading signal api_ErrorStatus into index 2

    let r2u2_time_stamp = r2u2_monitor.monitor.time_stamp;
    r2u2_core::monitor_step(&mut r2u2_monitor.monitor);
    // Expire cached verdicts before applying this step's new outputs.
    for verdict in r2u2_monitor.verdict_cache.iter_mut() {
        if verdict.is_some() && r2u2_time_stamp > verdict.unwrap().time {
            *verdict = None;
        }
    }
    // Keep false verdicts visible when a later output replaces the cache entry.
    let output_buffer = r2u2_core::get_output_buffer(&r2u2_monitor.monitor);
    let verdict_cache = &mut r2u2_monitor.verdict_cache;
    let mut false_verdict_seen = [false; 1];
    for out in output_buffer {
        let spec_num = out.spec_num as usize;
        if !out.verdict.truth {
            false_verdict_seen[spec_num] = true;
        }
        verdict_cache[spec_num] = Some(out.verdict);
    }
    // Delegate each current verdict to the preserved policy handler.
    let r2u2_hlr_30_llr_15_16_recovery_deadline_verdict = r2u2_monitor.verdict_cache[0]
        .map(|verdict| verdict.truth && !false_verdict_seen[0]);
    self.handle_r2u2_verdict(
        api,
        R2U2Property::hlr_30_llr_15_16_recovery_deadline,
        r2u2_hlr_30_llr_15_16_recovery_deadline_verdict);
  }
}
