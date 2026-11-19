//@ HAMR: --platform Microkit --verus-attribute-syntax --sel4-output-dir ../hamr/microkit
package Platform {
  private import HAMR::*;
  private import SW::*;
  
  part def Proc :> Processor {
    attribute :>> Frame_Period = 1900 [us];
    attribute :>> Clock_Period = 1 [us];
    attribute :>> Max_Domain = 7;
  }
  
  part def ZCU102_Impl :> System {
    part seL4 : SW::seL4;

    attribute :>> Scheduling = MCS;

    // CR-02 approved W1 amendment: contract-level system proofs over the
    // accepted MCS order; physical scheduling and runtime timing remain separate.
    language "GUMBO" /*{
      composition cr02 {
        components
          manager = seL4.ModeManager.ModeManager;
          ap = seL4.ArduPilot.ArduPilot;
          tx = seL4.TxFirewall.TxFirewall;
          driver = seL4.LowLevelEthernetDriver.LowLevelEthernetDriver;
          rx = seL4.RxFirewall.RxFirewall;
          mav = seL4.MavlinkFirewall.MavlinkFirewall;
        ports
          manager_error = manager.ErrorStatus;
          published_mode = manager.Mode;
          rx_mode = rx.Mode;
          mav_mode = mav.Mode;
          mav_in0 = mav.In0;
          mav_out0 = mav.Out0;
          rx_in0 = rx.EthernetFramesRxIn0;
          rx_direct0 = rx.VmmOut0;
          rx_mav0 = rx.MavlinkOut0;
          driver_in0 = driver.EthernetFramesTx0;
          mav_in1 = mav.In1;
          mav_out1 = mav.Out1;
          rx_in1 = rx.EthernetFramesRxIn1;
          rx_direct1 = rx.VmmOut1;
          rx_mav1 = rx.MavlinkOut1;
          driver_in1 = driver.EthernetFramesTx1;
          mav_in2 = mav.In2;
          mav_out2 = mav.Out2;
          rx_in2 = rx.EthernetFramesRxIn2;
          rx_direct2 = rx.VmmOut2;
          rx_mav2 = rx.MavlinkOut2;
          driver_in2 = driver.EthernetFramesTx2;
          mav_in3 = mav.In3;
          mav_out3 = mav.Out3;
          rx_in3 = rx.EthernetFramesRxIn3;
          rx_direct3 = rx.VmmOut3;
          rx_mav3 = rx.MavlinkOut3;
          driver_in3 = driver.EthernetFramesTx3;
        state
          count = mav.rejected_count;
          retained = manager.retained_mode;
        schema { ap; tx; driver; rx; mav; manager }
        property Carrier_Bounds_And_Preservation "LLR-1/3/4: four connected lanes" {
          at START: count <= 20[u16];
          after ap: count <= 20[u16];
          after tx: count <= 20[u16];
          after driver: count <= 20[u16];
          after rx: count <= 20[u16] and
              (HasEvent(mav_in0) implies (GumboLib::GUMBO__Library::valid_mavlink_carrier(mav_in0) and
                HasEvent(rx_in0) and mav_in0.ethernet_frame == rx_in0)) and
              (HasEvent(mav_in1) implies (GumboLib::GUMBO__Library::valid_mavlink_carrier(mav_in1) and
                HasEvent(rx_in1) and mav_in1.ethernet_frame == rx_in1)) and
              (HasEvent(mav_in2) implies (GumboLib::GUMBO__Library::valid_mavlink_carrier(mav_in2) and
                HasEvent(rx_in2) and mav_in2.ethernet_frame == rx_in2)) and
              (HasEvent(mav_in3) implies (GumboLib::GUMBO__Library::valid_mavlink_carrier(mav_in3) and
                HasEvent(rx_in3) and mav_in3.ethernet_frame == rx_in3));
          after mav: count <= 20[u16] and
              (HasEvent(mav_out0) implies (GumboLib::GUMBO__Library::valid_mavlink_carrier(mav_out0) and
                HasEvent(mav_in0) and mav_out0 == mav_in0)) and
              (HasEvent(mav_out1) implies (GumboLib::GUMBO__Library::valid_mavlink_carrier(mav_out1) and
                HasEvent(mav_in1) and mav_out1 == mav_in1)) and
              (HasEvent(mav_out2) implies (GumboLib::GUMBO__Library::valid_mavlink_carrier(mav_out2) and
                HasEvent(mav_in2) and mav_out2 == mav_in2)) and
              (HasEvent(mav_out3) implies (GumboLib::GUMBO__Library::valid_mavlink_carrier(mav_out3) and
                HasEvent(mav_in3) and mav_out3 == mav_in3));
          after manager: count <= 20[u16];
          at END: count <= 20[u16];
        }
        property Tx_To_Driver_Size "LLR-4/19: all four connected driver inputs" {
          after tx: (HasEvent(driver_in0) implies driver_in0.sz <= 1600[u16]) and
              (HasEvent(driver_in1) implies driver_in1.sz <= 1600[u16]) and
              (HasEvent(driver_in2) implies driver_in2.sz <= 1600[u16]) and
              (HasEvent(driver_in3) implies driver_in3.sz <= 1600[u16]);
        }
        property Recovery_Propagation "HLR-26/27/28/29; LLR-10/11/14" {
          // End-of-frame manager publication is carried into the next cycle.
          at START: count <= 20[u16] and published_mode == retained and
              rx_mode == published_mode and mav_mode == published_mode and
              (manager_error implies published_mode == SW::OperatingMode.Recovery);
          after ap: count <= 20[u16] and published_mode == retained and
              rx_mode == published_mode and mav_mode == published_mode and
              (manager_error implies published_mode == SW::OperatingMode.Recovery);
          after tx: count <= 20[u16] and published_mode == retained and
              rx_mode == published_mode and mav_mode == published_mode and
              (manager_error implies published_mode == SW::OperatingMode.Recovery);
          after driver: count <= 20[u16] and published_mode == retained and
              rx_mode == published_mode and mav_mode == published_mode and
              (manager_error implies published_mode == SW::OperatingMode.Recovery);
          after rx: count <= 20[u16] and published_mode == retained and
              rx_mode == published_mode and mav_mode == published_mode and
              (manager_error implies published_mode == SW::OperatingMode.Recovery) and
              (published_mode == SW::OperatingMode.Recovery implies (not HasEvent(rx_direct0) & not HasEvent(rx_mav0) & not HasEvent(rx_direct1) & not HasEvent(rx_mav1) & not HasEvent(rx_direct2) & not HasEvent(rx_mav2) & not HasEvent(rx_direct3) & not HasEvent(rx_mav3)));
          // MAVLink may assert a new error here; manager has not sampled it yet.
          after mav: count <= 20[u16] and published_mode == retained and
              rx_mode == published_mode and mav_mode == published_mode and
              (published_mode == SW::OperatingMode.Recovery implies (not HasEvent(mav_out0) & not HasEvent(mav_out1) & not HasEvent(mav_out2) & not HasEvent(mav_out3)));
          after manager: count <= 20[u16] and published_mode == retained and
              rx_mode == published_mode and mav_mode == published_mode and
              (manager_error implies published_mode == SW::OperatingMode.Recovery);
          at END: count <= 20[u16] and published_mode == retained and
              rx_mode == published_mode and mav_mode == published_mode and
              (manager_error implies published_mode == SW::OperatingMode.Recovery);
        }
      }
    }*/

  }

  part def ZCU102_Impl_MOCK :> ZCU102_Impl {
      part :>> seL4 : SW::seL4_MOCK;
  }
}
