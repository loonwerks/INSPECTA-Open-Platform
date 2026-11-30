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
    crate::seL4_LowLevelEthernetDriver_LowLevelEthernetDriver_initialize();
  }

  #[test]
  #[serial]
  fn test_compute() {
    crate::seL4_LowLevelEthernetDriver_LowLevelEthernetDriver_initialize();
    crate::seL4_LowLevelEthernetDriver_LowLevelEthernetDriver_timeTriggered();
  }
}


#[cfg(feature = "qemu-virtio")]
mod qemu_tx_tests {
  use crate::test::util::test_apis::*;
  use data::SW;
  use serial_test::serial;
  use std::sync::Mutex;

  static SENT: Mutex<Vec<(usize, Vec<u8>)>> = Mutex::new(Vec::new());

  #[no_mangle]
  extern "C" fn qemu_virtio_net_init() {}

  #[no_mangle]
  extern "C" fn qemu_virtio_net_receive(_destination: *mut u8, _capacity: usize) -> usize {
    0
  }

  #[no_mangle]
  extern "C" fn qemu_virtio_net_send(source: *const u8, length: usize) -> bool {
    // Record invalid calls without dereferencing a slice that exceeds the carrier.
    let bytes = if length <= SW::SW_RawEthernetMessage_DIM_0 {
      unsafe { std::slice::from_raw_parts(source, length) }.to_vec()
    } else {
      Vec::new()
    };
    SENT.lock().unwrap().push((length, bytes));
    true
  }

  #[test]
  #[serial]
  fn test_tx_carrier_size_boundaries() {
    let mut frame = [0; SW::SW_RawEthernetMessage_DIM_0];
    for (index, byte) in frame.iter_mut().enumerate() {
      *byte = index as u8;
    }

    crate::seL4_LowLevelEthernetDriver_LowLevelEthernetDriver_initialize();
    for lane in 0..4 {
      for size in [0, 1, 1599, 1600, 1601, u16::MAX] {
        SENT.lock().unwrap().clear();
        let mut inputs = [None; 4];
        inputs[lane] = Some(SW::SizedEthernetMessage_Impl { sz: size, amessage: frame });
        put_concrete_inputs(inputs[0], inputs[1], inputs[2], inputs[3]);
        crate::seL4_LowLevelEthernetDriver_LowLevelEthernetDriver_timeTriggered();

        let sent = SENT.lock().unwrap();
        let length = usize::from(size);
        if (1..=frame.len()).contains(&length) {
          assert_eq!(sent.as_slice(), &[(length, frame[..length].to_vec())]);
        } else {
          assert!(sent.is_empty(), "unexpected send for size {size}");
        }
      }
    }
  }
}
