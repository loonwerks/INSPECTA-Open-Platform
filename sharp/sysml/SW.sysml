package SW {
  
  private import HAMR::*;
  private import SequenceFunctions::*;
  private import ControlFunctions::*;

  part def u16Array :> Array {
    part :>> Base_Type : Unsigned_16;
    attribute :>> Dimensions = 1;
    attribute :>> Data_Size = 2 [byte];
    attribute :>> Array_Size_Kind = Fixed;
  }

  part def RawEthernetMessage :> Array {
    part :>> Base_Type : Unsigned_8;
    attribute :>> Dimensions = 1600;
    attribute :>> Array_Size_Kind = Fixed; 
    attribute :>> Data_Size = 1600[byte];
  }

  part def EthIpUdpHeaders :> Array {
    part :>> Base_Type : Unsigned_8;
    attribute :>> Dimensions = 42;
    attribute :>> Data_Size = 42 [byte];
    attribute :>> Array_Size_Kind = Fixed;
  }
  
  part def UdpPayload :> Array {
    part :>> Base_Type : Unsigned_8;
    attribute :>> Dimensions = 1558;
    attribute :>> Data_Size = 1558 [byte];
    attribute :>> Array_Size_Kind = Fixed;
  }
  
  part def UdpFrame_Impl :> Struct {
    part headers : EthIpUdpHeaders;
    part payload : UdpPayload;
  }
  
  // CR-02 HLR-24/26 and LLR-10/11: Normal is the initial sampled value.
  enum def OperatingMode {
    enum Normal;
    enum Recovery;
  }

  // CR-02 LLR-3/4/19: preserve the frame and its validated active payload bounds.
  part def MAVLinkUDPMessage_Impl :> Struct {
    part ethernet_frame : RawEthernetMessage;
    part payload_offset : Unsigned_16;
    part payload_length : Unsigned_16;
  }

  part def SizedEthernetMessage_Impl :> Struct {
    part amessage : RawEthernetMessage;
    part sz : Unsigned_16;
  }

  part def LowLevelEthernetDriver :> Thread {
    attribute :>> Dispatch_Protocol = AADL_Project::Supported_Dispatch_Protocols::Periodic;
    attribute :>> Period = 1900 [us];
    attribute :>> Compute_Execution_Time = 300[us] .. 300[us];
    attribute :>> Implementation_Language = Rust;
    attribute :>> Stack_Size = 1048576[byte];

    port EthernetFramesRx0: EventDataPort {out :>> type : RawEthernetMessage; }
    port EthernetFramesRx1: EventDataPort {out :>> type : RawEthernetMessage; }
    port EthernetFramesRx2: EventDataPort {out :>> type : RawEthernetMessage; } 
    port EthernetFramesRx3: EventDataPort {out :>> type : RawEthernetMessage; }
    port EthernetFramesTx0: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTx1: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTx2: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTx3: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
  }
  
  part def LowLevelEthernetDriver_seL4 :> Process {
    attribute :>> Domain = 4; 

    part LowLevelEthernetDriver : SW::LowLevelEthernetDriver; 

    port EthernetFramesRx0: EventDataPort {out :>> type : RawEthernetMessage; }
    port EthernetFramesRx1: EventDataPort {out :>> type : RawEthernetMessage; }
    port EthernetFramesRx2: EventDataPort {out :>> type : RawEthernetMessage; } 
    port EthernetFramesRx3: EventDataPort {out :>> type : RawEthernetMessage; }
    port EthernetFramesTx0: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTx1: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTx2: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTx3: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }

    connection c1 : PortConnection 
      connect EthernetFramesTx0 to LowLevelEthernetDriver.EthernetFramesTx0;
    connection c2 : PortConnection 
      connect EthernetFramesTx1 to LowLevelEthernetDriver.EthernetFramesTx1;
    connection c3 : PortConnection 
      connect EthernetFramesTx2 to LowLevelEthernetDriver.EthernetFramesTx2;
    connection c4 : PortConnection 
      connect EthernetFramesTx3 to LowLevelEthernetDriver.EthernetFramesTx3;
      
    connection c5 : PortConnection
      connect LowLevelEthernetDriver.EthernetFramesRx0 to EthernetFramesRx0;
    connection c6 : PortConnection
      connect LowLevelEthernetDriver.EthernetFramesRx1 to EthernetFramesRx1;
    connection c7 : PortConnection
      connect LowLevelEthernetDriver.EthernetFramesRx2 to EthernetFramesRx2;
    connection c8 : PortConnection
      connect LowLevelEthernetDriver.EthernetFramesRx3 to EthernetFramesRx3;
  }
  
  part def RxFirewall :> Thread {
    // CR-02 LLR-10/11: sampled once at the component's dispatch boundary.
    port Mode : DataPort { in :>> type : OperatingMode; }

    port EthernetFramesRxIn0: EventDataPort {in :>> type : RawEthernetMessage; }
    port EthernetFramesRxIn1: EventDataPort {in :>> type : RawEthernetMessage; }
    port EthernetFramesRxIn2: EventDataPort {in :>> type : RawEthernetMessage; } 
    port EthernetFramesRxIn3: EventDataPort {in :>> type : RawEthernetMessage; }
    port VmmOut0 : EventDataPort { out :>> type : RawEthernetMessage; }
    port VmmOut1 : EventDataPort { out :>> type : RawEthernetMessage; }
    port VmmOut2 : EventDataPort { out :>> type : RawEthernetMessage; }
    port VmmOut3 : EventDataPort { out :>> type : RawEthernetMessage; }
    port MavlinkOut0 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkOut1 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkOut2 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkOut3 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }

    attribute :>> Dispatch_Protocol = AADL_Project::Supported_Dispatch_Protocols::Periodic;
    attribute :>> Period = 1900 [us];
    attribute :>> Compute_Execution_Time = 300[us] .. 300[us];
    attribute :>> Stack_Size = 1048576[byte];
    attribute :>> Implementation_Language = Rust;			

    // CR-02: Mode is the dispatch-frozen sampled input (LLR-10/11).
    // No mode/environment assumption excludes Recovery, malformed, or empty inputs.
    language "GUMBO" /*{
      integration
        guarantee llr_2_direct_output_0:
          GumboLib::GUMBO__Library::valid_arp(VmmOut0) | GumboLib::GUMBO__Library::valid_ipv4_udp_port(VmmOut0);
        guarantee llr_3_bounded_mavlink_0:
          GumboLib::GUMBO__Library::valid_mavlink_carrier(MavlinkOut0);
        guarantee llr_2_direct_output_1:
          GumboLib::GUMBO__Library::valid_arp(VmmOut1) | GumboLib::GUMBO__Library::valid_ipv4_udp_port(VmmOut1);
        guarantee llr_3_bounded_mavlink_1:
          GumboLib::GUMBO__Library::valid_mavlink_carrier(MavlinkOut1);
        guarantee llr_2_direct_output_2:
          GumboLib::GUMBO__Library::valid_arp(VmmOut2) | GumboLib::GUMBO__Library::valid_ipv4_udp_port(VmmOut2);
        guarantee llr_3_bounded_mavlink_2:
          GumboLib::GUMBO__Library::valid_mavlink_carrier(MavlinkOut2);
        guarantee llr_2_direct_output_3:
          GumboLib::GUMBO__Library::valid_arp(VmmOut3) | GumboLib::GUMBO__Library::valid_ipv4_udp_port(VmmOut3);
        guarantee llr_3_bounded_mavlink_3:
          GumboLib::GUMBO__Library::valid_mavlink_carrier(MavlinkOut3);
      initialize
        guarantee llr_2_no_initial_frames:
          NoSend(VmmOut0) & NoSend(MavlinkOut0) & NoSend(VmmOut1) & NoSend(MavlinkOut1) & NoSend(VmmOut2) & NoSend(MavlinkOut2) & NoSend(VmmOut3) & NoSend(MavlinkOut3);
      compute
        guarantee hlr_29_rx0_recovery:
          Mode == SW::OperatingMode.Recovery implies (NoSend(VmmOut0) & NoSend(MavlinkOut0));
        guarantee hlr_17_rx0_no_input:
          not HasEvent(EthernetFramesRxIn0) implies (NoSend(VmmOut0) & NoSend(MavlinkOut0));
        guarantee hlr_05_13_rx0_direct:
          (Mode == SW::OperatingMode.Normal and HasEvent(EthernetFramesRxIn0) and
            (GumboLib::GUMBO__Library::valid_arp(EthernetFramesRxIn0) | GumboLib::GUMBO__Library::valid_ipv4_udp_port(EthernetFramesRxIn0))) implies
            (HasEvent(VmmOut0) and VmmOut0 == EthernetFramesRxIn0 and NoSend(MavlinkOut0));
        guarantee hlr_18_llr_3_rx0_mavlink:
          (Mode == SW::OperatingMode.Normal and HasEvent(EthernetFramesRxIn0) and
            GumboLib::GUMBO__Library::valid_ipv4_udp_mavlink(EthernetFramesRxIn0)) implies
            (HasEvent(MavlinkOut0) and GumboLib::GUMBO__Library::input_eq_mav_output(EthernetFramesRxIn0, MavlinkOut0) and NoSend(VmmOut0));
        guarantee hlr_15_rx0_disallow:
          (HasEvent(EthernetFramesRxIn0) and not GumboLib::GUMBO__Library::rx_allow_outbound_frame(EthernetFramesRxIn0)) implies
            (NoSend(VmmOut0) & NoSend(MavlinkOut0));

        guarantee hlr_29_rx1_recovery:
          Mode == SW::OperatingMode.Recovery implies (NoSend(VmmOut1) & NoSend(MavlinkOut1));
        guarantee hlr_17_rx1_no_input:
          not HasEvent(EthernetFramesRxIn1) implies (NoSend(VmmOut1) & NoSend(MavlinkOut1));
        guarantee hlr_05_13_rx1_direct:
          (Mode == SW::OperatingMode.Normal and HasEvent(EthernetFramesRxIn1) and
            (GumboLib::GUMBO__Library::valid_arp(EthernetFramesRxIn1) | GumboLib::GUMBO__Library::valid_ipv4_udp_port(EthernetFramesRxIn1))) implies
            (HasEvent(VmmOut1) and VmmOut1 == EthernetFramesRxIn1 and NoSend(MavlinkOut1));
        guarantee hlr_18_llr_3_rx1_mavlink:
          (Mode == SW::OperatingMode.Normal and HasEvent(EthernetFramesRxIn1) and
            GumboLib::GUMBO__Library::valid_ipv4_udp_mavlink(EthernetFramesRxIn1)) implies
            (HasEvent(MavlinkOut1) and GumboLib::GUMBO__Library::input_eq_mav_output(EthernetFramesRxIn1, MavlinkOut1) and NoSend(VmmOut1));
        guarantee hlr_15_rx1_disallow:
          (HasEvent(EthernetFramesRxIn1) and not GumboLib::GUMBO__Library::rx_allow_outbound_frame(EthernetFramesRxIn1)) implies
            (NoSend(VmmOut1) & NoSend(MavlinkOut1));

        guarantee hlr_29_rx2_recovery:
          Mode == SW::OperatingMode.Recovery implies (NoSend(VmmOut2) & NoSend(MavlinkOut2));
        guarantee hlr_17_rx2_no_input:
          not HasEvent(EthernetFramesRxIn2) implies (NoSend(VmmOut2) & NoSend(MavlinkOut2));
        guarantee hlr_05_13_rx2_direct:
          (Mode == SW::OperatingMode.Normal and HasEvent(EthernetFramesRxIn2) and
            (GumboLib::GUMBO__Library::valid_arp(EthernetFramesRxIn2) | GumboLib::GUMBO__Library::valid_ipv4_udp_port(EthernetFramesRxIn2))) implies
            (HasEvent(VmmOut2) and VmmOut2 == EthernetFramesRxIn2 and NoSend(MavlinkOut2));
        guarantee hlr_18_llr_3_rx2_mavlink:
          (Mode == SW::OperatingMode.Normal and HasEvent(EthernetFramesRxIn2) and
            GumboLib::GUMBO__Library::valid_ipv4_udp_mavlink(EthernetFramesRxIn2)) implies
            (HasEvent(MavlinkOut2) and GumboLib::GUMBO__Library::input_eq_mav_output(EthernetFramesRxIn2, MavlinkOut2) and NoSend(VmmOut2));
        guarantee hlr_15_rx2_disallow:
          (HasEvent(EthernetFramesRxIn2) and not GumboLib::GUMBO__Library::rx_allow_outbound_frame(EthernetFramesRxIn2)) implies
            (NoSend(VmmOut2) & NoSend(MavlinkOut2));

        guarantee hlr_29_rx3_recovery:
          Mode == SW::OperatingMode.Recovery implies (NoSend(VmmOut3) & NoSend(MavlinkOut3));
        guarantee hlr_17_rx3_no_input:
          not HasEvent(EthernetFramesRxIn3) implies (NoSend(VmmOut3) & NoSend(MavlinkOut3));
        guarantee hlr_05_13_rx3_direct:
          (Mode == SW::OperatingMode.Normal and HasEvent(EthernetFramesRxIn3) and
            (GumboLib::GUMBO__Library::valid_arp(EthernetFramesRxIn3) | GumboLib::GUMBO__Library::valid_ipv4_udp_port(EthernetFramesRxIn3))) implies
            (HasEvent(VmmOut3) and VmmOut3 == EthernetFramesRxIn3 and NoSend(MavlinkOut3));
        guarantee hlr_18_llr_3_rx3_mavlink:
          (Mode == SW::OperatingMode.Normal and HasEvent(EthernetFramesRxIn3) and
            GumboLib::GUMBO__Library::valid_ipv4_udp_mavlink(EthernetFramesRxIn3)) implies
            (HasEvent(MavlinkOut3) and GumboLib::GUMBO__Library::input_eq_mav_output(EthernetFramesRxIn3, MavlinkOut3) and NoSend(VmmOut3));
        guarantee hlr_15_rx3_disallow:
          (HasEvent(EthernetFramesRxIn3) and not GumboLib::GUMBO__Library::rx_allow_outbound_frame(EthernetFramesRxIn3)) implies
            (NoSend(VmmOut3) & NoSend(MavlinkOut3));
    }*/
  }
  
  part def RxFirewall_seL4 :> Process {
    // CR-02 LLR-10/11: sampled once at the component's dispatch boundary.
    port Mode : DataPort { in :>> type : OperatingMode; }

    port EthernetFramesRxIn0 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesRxIn1 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesRxIn2 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesRxIn3 : EventDataPort { in :>> type : RawEthernetMessage; }
    port VmmOut0 : EventDataPort { out :>> type : RawEthernetMessage; }
    port VmmOut1 : EventDataPort { out :>> type : RawEthernetMessage; }
    port VmmOut2 : EventDataPort { out :>> type : RawEthernetMessage; }
    port VmmOut3 : EventDataPort { out :>> type : RawEthernetMessage; }
    port MavlinkOut0 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkOut1 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkOut2 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkOut3 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }

    part RxFirewall : SW::RxFirewall;
    connection mode_in : PortConnection connect Mode to RxFirewall.Mode;
    connection c1 : PortConnection 
      connect EthernetFramesRxIn0 to RxFirewall.EthernetFramesRxIn0;
    connection c2 : PortConnection 
      connect EthernetFramesRxIn1 to RxFirewall.EthernetFramesRxIn1;
    connection c3 : PortConnection 
      connect EthernetFramesRxIn2 to RxFirewall.EthernetFramesRxIn2;
    connection c4 : PortConnection 
      connect EthernetFramesRxIn3 to RxFirewall.EthernetFramesRxIn3;	
    connection c5 : PortConnection
      connect RxFirewall.VmmOut0 to VmmOut0;
    connection c6 : PortConnection
      connect RxFirewall.VmmOut1 to VmmOut1;
    connection c7 : PortConnection
      connect RxFirewall.VmmOut2 to VmmOut2;
    connection c8 : PortConnection
      connect RxFirewall.VmmOut3 to VmmOut3;
    connection c9 : PortConnection
      connect RxFirewall.MavlinkOut0 to MavlinkOut0;
    connection c10 : PortConnection
      connect RxFirewall.MavlinkOut1 to MavlinkOut1;
    connection c11 : PortConnection
      connect RxFirewall.MavlinkOut2 to MavlinkOut2;
    connection c12 : PortConnection
      connect RxFirewall.MavlinkOut3 to MavlinkOut3;
      
    attribute :>> Domain = 5;
  }
  
  part def TxFirewall :> Thread {
    port EthernetFramesTxIn0 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesTxIn1 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesTxIn2 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesTxIn3 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesTxOut0 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTxOut1 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTxOut2 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTxOut3 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
  
    attribute :>> Dispatch_Protocol = AADL_Project::Supported_Dispatch_Protocols::Periodic;
    attribute :>> Period = 1900 [us];
    attribute :>> Compute_Execution_Time = 300[us] .. 300[us];
    attribute :>> Stack_Size = 1048576[byte];
    attribute :>> Implementation_Language = Rust;
    
    language "GUMBO" /*{
         
      integration

        guarantee llr_4_tx0_carrier_size_bound:
          EthernetFramesTxOut0.sz <= 1600[u16];
        guarantee llr_4_tx1_carrier_size_bound:
          EthernetFramesTxOut1.sz <= 1600[u16];
        guarantee llr_4_tx2_carrier_size_bound:
          EthernetFramesTxOut2.sz <= 1600[u16];
        guarantee llr_4_tx3_carrier_size_bound:
          EthernetFramesTxOut3.sz <= 1600[u16];

        guarantee valid_tx_out_message_port0 "Only valid ARP and IPV4 size messages transmitted by TxFirewall Port 0":
          (GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxOut0.amessage) & GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut0))
          | (GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxOut0.amessage) & GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxOut0.amessage,EthernetFramesTxOut0));

        guarantee valid_tx_out_message_port1 "Only valid ARP and IPV4 size messages transmitted by TxFirewall Port 1":
          (GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxOut1.amessage) & GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut1))
          | (GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxOut1.amessage) & GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxOut1.amessage,EthernetFramesTxOut1));
        
        guarantee valid_tx_out_message_port2 "Only valid ARP and IPV4 size messages transmitted by TxFirewall Port 2":
          (GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxOut2.amessage) & GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut2))
          | (GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxOut2.amessage) & GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxOut2.amessage,EthernetFramesTxOut2));

        guarantee valid_tx_out_message_port3 "Only valid ARP and IPV4 size messages transmitted by TxFirewall Port 3":
          (GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxOut3.amessage) & GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut3))
          | (GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxOut3.amessage) & GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxOut3.amessage,EthernetFramesTxOut3));
          
      initialize
        guarantee hlr_16_initial_tx0: NoSend(EthernetFramesTxOut0);
        guarantee hlr_16_initial_tx1: NoSend(EthernetFramesTxOut1);
        guarantee hlr_16_initial_tx2: NoSend(EthernetFramesTxOut2);
        guarantee hlr_16_initial_tx3: NoSend(EthernetFramesTxOut3);

      compute
  
        guarantee hlr_07_tx0_can_send_valid_arp "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=5":
          ((HasEvent(EthernetFramesTxIn0) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxIn0)) implies
            (HasEvent(EthernetFramesTxOut0) and (EthernetFramesTxIn0 == EthernetFramesTxOut0.amessage) and GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut0)));
        guarantee hlr_12_tx0_can_send_valid_ipv4 "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=5":
          ((HasEvent(EthernetFramesTxIn0) and GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxIn0)) implies
            (HasEvent(EthernetFramesTxOut0) and (EthernetFramesTxIn0 == EthernetFramesTxOut0.amessage) and GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxIn0, EthernetFramesTxOut0) ));
        guarantee hlr_14_tx0_disallow "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=6":
         (HasEvent(EthernetFramesTxIn0) and not GumboLib::GUMBO__Library::tx_allow_outbound_frame(EthernetFramesTxIn0)) implies
           (NoSend(EthernetFramesTxOut0));
        guarantee hlr_16_tx0_no_input "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=6":
           (HasEvent(EthernetFramesTxIn0) | NoSend(EthernetFramesTxOut0));
  
        guarantee hlr_07_tx1_can_send_valid_arp "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=5":
          ((HasEvent(EthernetFramesTxIn1) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxIn1)) implies
            (HasEvent(EthernetFramesTxOut1) and (EthernetFramesTxIn1 == EthernetFramesTxOut1.amessage) and GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut1) ));
        guarantee hlr_12_tx1_can_send_valid_ipv4 "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=5":
          ((HasEvent(EthernetFramesTxIn1) and GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxIn1)) implies
            (HasEvent(EthernetFramesTxOut1) and (EthernetFramesTxIn1 == EthernetFramesTxOut1.amessage) and GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxIn1, EthernetFramesTxOut1) ));
        guarantee hlr_14_tx1_disallow "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=6":
         (HasEvent(EthernetFramesTxIn1) and not GumboLib::GUMBO__Library::tx_allow_outbound_frame(EthernetFramesTxIn1)) implies
           (NoSend(EthernetFramesTxOut1));
        guarantee hlr_16_tx1_no_input "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=6":
           (HasEvent(EthernetFramesTxIn1) | NoSend(EthernetFramesTxOut1));
  
        guarantee hlr_07_tx2_can_send_valid_arp "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=5":
          ((HasEvent(EthernetFramesTxIn2) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxIn2)) implies
            (HasEvent(EthernetFramesTxOut2) and (EthernetFramesTxIn2 == EthernetFramesTxOut2.amessage) and GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut2) ));
        guarantee hlr_12_tx2_can_send_valid_ipv4 "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=5":
          ((HasEvent(EthernetFramesTxIn2) and GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxIn2)) implies
            (HasEvent(EthernetFramesTxOut2) and (EthernetFramesTxIn2 == EthernetFramesTxOut2.amessage) and GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxIn2, EthernetFramesTxOut2) ));
        guarantee hlr_14_tx2_disallow "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=6":
          (HasEvent(EthernetFramesTxIn2) and not GumboLib::GUMBO__Library::tx_allow_outbound_frame(EthernetFramesTxIn2)) implies
            (NoSend(EthernetFramesTxOut2));
        guarantee hlr_16_tx2_no_input "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=6":
          (HasEvent(EthernetFramesTxIn2) | NoSend(EthernetFramesTxOut2));
  
        guarantee hlr_07_tx3_can_send_valid_arp "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=5":
          ((HasEvent(EthernetFramesTxIn3) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxIn3)) implies
            (HasEvent(EthernetFramesTxOut3) and (EthernetFramesTxIn3 == EthernetFramesTxOut3.amessage) and GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut3) ));
        guarantee hlr_12_tx3_can_send_valid_ipv4 "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=5":
          ((HasEvent(EthernetFramesTxIn3) and GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxIn3)) implies
            (HasEvent(EthernetFramesTxOut3) and (EthernetFramesTxIn3 == EthernetFramesTxOut3.amessage) and GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxIn3, EthernetFramesTxOut3) ));
        guarantee hlr_14_tx3_disallow "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=6":
          (HasEvent(EthernetFramesTxIn3) and not GumboLib::GUMBO__Library::tx_allow_outbound_frame(EthernetFramesTxIn3)) implies
            (NoSend(EthernetFramesTxOut3));
        guarantee hlr_16_tx3_no_input "https://loonwerks.com/INSPECTA-Open-Platform/ardupilot-basic/requirements/Inspecta-HLRs.pdf#page=6":
          (HasEvent(EthernetFramesTxIn3) | NoSend(EthernetFramesTxOut3));
                
    }*/
  }
  
  part def TxFirewall_seL4 :> Process {
    port EthernetFramesTxIn0 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesTxIn1 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesTxIn2 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesTxIn3 : EventDataPort { in :>> type : RawEthernetMessage; }
    port EthernetFramesTxOut0 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTxOut1 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTxOut2 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
    port EthernetFramesTxOut3 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
  
    part TxFirewall : SW::TxFirewall;
    
    connection c1 : PortConnection 
      connect EthernetFramesTxIn0 to TxFirewall.EthernetFramesTxIn0;
    connection c2 : PortConnection 
      connect EthernetFramesTxIn1 to TxFirewall.EthernetFramesTxIn1;
    connection c3 : PortConnection 
      connect EthernetFramesTxIn2 to TxFirewall.EthernetFramesTxIn2;
    connection c4 : PortConnection 
      connect EthernetFramesTxIn3 to TxFirewall.EthernetFramesTxIn3;	
    connection c5 : PortConnection
      connect TxFirewall.EthernetFramesTxOut0 to EthernetFramesTxOut0;
    connection c6 : PortConnection
      connect TxFirewall.EthernetFramesTxOut1 to EthernetFramesTxOut1;
    connection c7 : PortConnection
      connect TxFirewall.EthernetFramesTxOut2 to EthernetFramesTxOut2;
    connection c8 : PortConnection
      connect TxFirewall.EthernetFramesTxOut3 to EthernetFramesTxOut3;
      
    attribute :>> Domain = 3;
  }
  
  part def MavlinkFirewall :> Thread {
    // CR-02 HLR-25/28 and LLR-11/12: sampled mode and final error status.
    port Mode : DataPort { in :>> type : OperatingMode; }
    port ErrorStatus : DataPort { out :>> type : Base_Types::Boolean; }

    port In0 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port In1 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port In2 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port In3 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port Out0 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port Out1 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port Out2 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port Out3 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    
    attribute :>> Dispatch_Protocol = AADL_Project::Supported_Dispatch_Protocols::Periodic;
    attribute :>> Period = 1900 [us];
    attribute :>> Compute_Execution_Time = 300[us] .. 300[us];
    attribute :>> Stack_Size = 1048576[byte];
    attribute :>> Implementation_Language = Rust;

    language "GUMBO" /*{
      state
        rejected_count: Base_Types::Unsigned_16;

      functions
        // LLR-6/7: exactly one complete v1/v2 frame in the bounded payload;
        // pinned dialect metadata, CRC-extra, flags, lengths and signature bounds.
        // Component-owned specification hook: definition and independent executable
        // validation must be supplied and reviewed in W2; not a parser proof here.
        @spec def msg_is_wellformed(msg: MAVLinkUDPMessage_Impl): Base_Types::Boolean;

        // HLR-19: COMMAND_INT/LONG command 42650, with bounded field reads.
        @spec def msg_is_mav_cmd_flash_bootloader(msg: MAVLinkUDPMessage_Impl): Base_Types::Boolean;

        // HLR-32: v2 SECURE_COMMAND 11004, operation 7, with bounded field reads.
        @spec def msg_is_secure_command_flash_bootloader(msg: MAVLinkUDPMessage_Impl): Base_Types::Boolean;

        // LLR-5: check storage bounds here, without repeating Rx network policy.
        def payload_fits_carrier(msg: MAVLinkUDPMessage_Impl): Base_Types::Boolean :=
          size(msg.ethernet_frame) == 1600 and
          msg.payload_offset <= 1600[u16] and
          msg.payload_length <= 1600[u16] - msg.payload_offset;

        def msg_is_blacklisted(msg: MAVLinkUDPMessage_Impl): Base_Types::Boolean :=
          msg_is_mav_cmd_flash_bootloader(msg) or msg_is_secure_command_flash_bootloader(msg);

        def msg_is_allowed(msg: MAVLinkUDPMessage_Impl): Base_Types::Boolean :=
          payload_fits_carrier(msg) and msg_is_wellformed(msg) and not msg_is_blacklisted(msg);

        def rejection_limit(): Base_Types::Unsigned_16 := 20[u16];
        def error_threshold(): Base_Types::Unsigned_16 := 5[u16];

        def rejection_total(lane0: Base_Types::Boolean, lane1: Base_Types::Boolean,
                            lane2: Base_Types::Boolean, lane3: Base_Types::Boolean): Base_Types::Unsigned_16 :=
          (if lane0 ? 1[u16] else 0[u16]) + (if lane1 ? 1[u16] else 0[u16]) +
          (if lane2 ? 1[u16] else 0[u16]) + (if lane3 ? 1[u16] else 0[u16]);

        // Guard subtraction/addition: never overflow, including a corrupted high count.
        def saturated_rejection_count(count: Base_Types::Unsigned_16,
                                      increment: Base_Types::Unsigned_16): Base_Types::Unsigned_16 :=
          if count >= rejection_limit() ? rejection_limit()
          else if increment >= rejection_limit() - count ? rejection_limit()
          else count + increment;

      integration
        guarantee llr_9_output0_allowed:
          msg_is_allowed(Out0);
        guarantee llr_9_output1_allowed:
          msg_is_allowed(Out1);
        guarantee llr_9_output2_allowed:
          msg_is_allowed(Out2);
        guarantee llr_9_output3_allowed:
          msg_is_allowed(Out3);

      initialize
        modifies rejected_count;
        guarantee llr_11_initial_count: rejected_count == 0[u16];
        guarantee llr_11_initial_error_status: ErrorStatus == false;
        guarantee hlr_21_initial_output0: NoSend(Out0);
        guarantee hlr_21_initial_output1: NoSend(Out1);
        guarantee hlr_21_initial_output2: NoSend(Out2);
        guarantee hlr_21_initial_output3: NoSend(Out3);

      compute
        modifies rejected_count;
        // Inductive state assumption, established by initialize and preserved below.
        // This does not exclude any input lane, packet or mode value.
        assume hlr_31_count_pre_bound: rejected_count <= rejection_limit();
        guarantee hlr_31_count_post_bound: rejected_count <= rejection_limit();
        guarantee llr_13_count_monotonic: rejected_count >= In(rejected_count);
        guarantee hlr_31_llr_13_count_update:
          Mode == SW::OperatingMode.Normal implies
            rejected_count == saturated_rejection_count(In(rejected_count), rejection_total(
              HasEvent(In0) and not msg_is_allowed(In0),
              HasEvent(In1) and not msg_is_allowed(In1),
              HasEvent(In2) and not msg_is_allowed(In2),
              HasEvent(In3) and not msg_is_allowed(In3)));
        guarantee llr_13_recovery_retains_count:
          Mode == SW::OperatingMode.Recovery implies rejected_count == In(rejected_count);
        // Final value; last-output-update ordering is an implementation obligation.
        guarantee hlr_25_llr_12_post_count_status:
          ErrorStatus == (rejected_count >= error_threshold());

        guarantee hlr_22_llr_3_lane0_allow:
          (Mode == SW::OperatingMode.Normal and HasEvent(In0) and msg_is_allowed(In0)) implies
            (HasEvent(Out0) and Out0 == In0);
        guarantee hlr_19_20_32_lane0_reject:
          (Mode == SW::OperatingMode.Normal and HasEvent(In0) and not msg_is_allowed(In0)) implies NoSend(Out0);
        guarantee hlr_21_lane0_no_input:
          not HasEvent(In0) implies NoSend(Out0);
        guarantee hlr_28_llr_10_lane0_recovery:
          Mode == SW::OperatingMode.Recovery implies NoSend(Out0);

        guarantee hlr_22_llr_3_lane1_allow:
          (Mode == SW::OperatingMode.Normal and HasEvent(In1) and msg_is_allowed(In1)) implies
            (HasEvent(Out1) and Out1 == In1);
        guarantee hlr_19_20_32_lane1_reject:
          (Mode == SW::OperatingMode.Normal and HasEvent(In1) and not msg_is_allowed(In1)) implies NoSend(Out1);
        guarantee hlr_21_lane1_no_input:
          not HasEvent(In1) implies NoSend(Out1);
        guarantee hlr_28_llr_10_lane1_recovery:
          Mode == SW::OperatingMode.Recovery implies NoSend(Out1);

        guarantee hlr_22_llr_3_lane2_allow:
          (Mode == SW::OperatingMode.Normal and HasEvent(In2) and msg_is_allowed(In2)) implies
            (HasEvent(Out2) and Out2 == In2);
        guarantee hlr_19_20_32_lane2_reject:
          (Mode == SW::OperatingMode.Normal and HasEvent(In2) and not msg_is_allowed(In2)) implies NoSend(Out2);
        guarantee hlr_21_lane2_no_input:
          not HasEvent(In2) implies NoSend(Out2);
        guarantee hlr_28_llr_10_lane2_recovery:
          Mode == SW::OperatingMode.Recovery implies NoSend(Out2);

        guarantee hlr_22_llr_3_lane3_allow:
          (Mode == SW::OperatingMode.Normal and HasEvent(In3) and msg_is_allowed(In3)) implies
            (HasEvent(Out3) and Out3 == In3);
        guarantee hlr_19_20_32_lane3_reject:
          (Mode == SW::OperatingMode.Normal and HasEvent(In3) and not msg_is_allowed(In3)) implies NoSend(Out3);
        guarantee hlr_21_lane3_no_input:
          not HasEvent(In3) implies NoSend(Out3);
        guarantee hlr_28_llr_10_lane3_recovery:
          Mode == SW::OperatingMode.Recovery implies NoSend(Out3);

      monitor
        // Crossing the threshold occurs once per boot under the count contracts.
        // Sample frozen Mode and final ErrorStatus once per MAVLink compute (D0).
        // The generated monitor checks D1/D2; same-D2 one-time logging is a
        // separate reporting obligation, to be exercised with negative traces.
        guarantee hlr_30_llr_15_16_recovery_deadline:
          (In(rejected_count) < error_threshold() and ErrorStatus) implies
            Eventually [1,2] (Mode == SW::OperatingMode.Recovery);
    }*/			
  }
  
  part def MavlinkFirewall_seL4 :> Process {
    // CR-02 HLR-25/28 and LLR-11/12: sampled mode and final error status.
    port Mode : DataPort { in :>> type : OperatingMode; }
    port ErrorStatus : DataPort { out :>> type : Base_Types::Boolean; }

    port In0 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port In1 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port In2 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port In3 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port Out0 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port Out1 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port Out2 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    port Out3 : EventDataPort { out :>> type : MAVLinkUDPMessage_Impl; }
    
    part MavlinkFirewall : SW::MavlinkFirewall;
    connection mode_in : PortConnection connect Mode to MavlinkFirewall.Mode;
    connection error_out : PortConnection connect MavlinkFirewall.ErrorStatus to ErrorStatus;
    
    connection c1 : PortConnection
      connect In0 to MavlinkFirewall.In0;
    connection c2 : PortConnection
      connect In1 to MavlinkFirewall.In1;
    connection c3 : PortConnection
      connect In2 to MavlinkFirewall.In2;
    connection c4 : PortConnection
      connect In3 to MavlinkFirewall.In3;
    connection c5 : PortConnection
      connect MavlinkFirewall.Out0 to Out0;
    connection c6 : PortConnection
      connect MavlinkFirewall.Out1 to Out1;
    connection c7 : PortConnection
      connect MavlinkFirewall.Out2 to Out2;
    connection c8 : PortConnection
      connect MavlinkFirewall.Out3 to Out3;
      
    attribute :>> Domain = 6;
  }
  
  part def ArduPilot :> Thread {
    port FirewallRx0 : EventDataPort { in :>> type : RawEthernetMessage; }
    port FirewallRx1 : EventDataPort { in :>> type : RawEthernetMessage; }
    port FirewallRx2 : EventDataPort { in :>> type : RawEthernetMessage; }
    port FirewallRx3 : EventDataPort { in :>> type : RawEthernetMessage; }
    port MavlinkRx0 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkRx1 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkRx2 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkRx3 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port EthernetFramesTx0 : EventDataPort { out :>> type : RawEthernetMessage; }
    port EthernetFramesTx1 : EventDataPort { out :>> type : RawEthernetMessage; }
    port EthernetFramesTx2 : EventDataPort { out :>> type : RawEthernetMessage; }
    port EthernetFramesTx3 : EventDataPort { out :>> type : RawEthernetMessage; }
  
    attribute :>> Dispatch_Protocol = AADL_Project::Supported_Dispatch_Protocols::Periodic;
    attribute :>> Period = 1900 [us];
    attribute :>> Compute_Execution_Time = 600[us] .. 600[us];
    attribute :>> Stack_Size = 1048576[byte];

    attribute :>> SMC = true;
  }

  part def ArduPilot_MOCK :> ArduPilot {
    attribute :>> SMC = false;
  }

  part def ArduPilot_seL4 :> Process {
    port FirewallRx0 : EventDataPort { in :>> type : RawEthernetMessage; }
    port FirewallRx1 : EventDataPort { in :>> type : RawEthernetMessage; }
    port FirewallRx2 : EventDataPort { in :>> type : RawEthernetMessage; }
    port FirewallRx3 : EventDataPort { in :>> type : RawEthernetMessage; }
    port MavlinkRx0 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkRx1 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkRx2 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port MavlinkRx3 : EventDataPort { in :>> type : MAVLinkUDPMessage_Impl; }
    port EthernetFramesTx0 : EventDataPort { out :>> type : RawEthernetMessage; }
    port EthernetFramesTx1 : EventDataPort { out :>> type : RawEthernetMessage; }
    port EthernetFramesTx2 : EventDataPort { out :>> type : RawEthernetMessage; }
    port EthernetFramesTx3 : EventDataPort { out :>> type : RawEthernetMessage; }

    part ArduPilot : SW::ArduPilot;

    connection c1 : PortConnection 
      connect FirewallRx0 to ArduPilot.FirewallRx0;
    connection c2 : PortConnection 
      connect FirewallRx1 to ArduPilot.FirewallRx1;
    connection c3 : PortConnection 
      connect FirewallRx2 to ArduPilot.FirewallRx2;
    connection c4 : PortConnection 
      connect FirewallRx3 to ArduPilot.FirewallRx3;
    connection c5 : PortConnection
      connect MavlinkRx0 to ArduPilot.MavlinkRx0;
    connection c6 : PortConnection
      connect MavlinkRx1 to ArduPilot.MavlinkRx1;
    connection c7 : PortConnection
      connect MavlinkRx2 to ArduPilot.MavlinkRx2;
    connection c8 : PortConnection
      connect MavlinkRx3 to ArduPilot.MavlinkRx3;
    connection c9 : PortConnection
      connect ArduPilot.EthernetFramesTx0 to EthernetFramesTx0;
    connection c10 : PortConnection
      connect ArduPilot.EthernetFramesTx1 to EthernetFramesTx1;
    connection c11 : PortConnection
      connect ArduPilot.EthernetFramesTx2 to EthernetFramesTx2;
    connection c12 : PortConnection
      connect ArduPilot.EthernetFramesTx3 to EthernetFramesTx3;
      
    attribute :>> Domain = 2;
  }

  part def ArduPilot_seL4_MOCK :> ArduPilot_seL4 {
    part :>> ArduPilot : ArduPilot_MOCK;
  }

  part def ModeManager :> Thread {
    port ErrorStatus : DataPort { in :>> type : Base_Types::Boolean; }
    port Mode : DataPort { out :>> type : OperatingMode; }

    attribute :>> Dispatch_Protocol = AADL_Project::Supported_Dispatch_Protocols::Periodic;
    attribute :>> Period = 1900 [us];
    attribute :>> Compute_Execution_Time = 100[us] .. 100[us];
    attribute :>> Stack_Size = 1048576[byte];
    attribute :>> Implementation_Language = Rust;

    language "GUMBO" /*{
      state
        retained_mode: OperatingMode;

      initialize
        modifies retained_mode;
        guarantee hlr_23_llr_11_initial_mode:
          retained_mode == SW::OperatingMode.Normal;
        guarantee hlr_26_llr_11_initial_publication:
          Mode == retained_mode;

      compute
        modifies retained_mode;
        // ErrorStatus is the sampled value frozen before this dispatch (LLR-11/14).
        // Recovery is latched; a later false ErrorStatus cannot clear it.
        guarantee hlr_27_llr_14_latched_transition:
          retained_mode ==
            (if ErrorStatus or In(retained_mode) == SW::OperatingMode.Recovery
             ? SW::OperatingMode.Recovery else SW::OperatingMode.Normal);
        // Publish the resulting state, not the pre-dispatch state, through the
        // one Mode output connected to RxFirewall.Mode and MavlinkFirewall.Mode.
        guarantee hlr_26_27_llr_14_current_publication:
          Mode == retained_mode;
    }*/
  }

  part def ModeManager_seL4 :> Process {
    port ErrorStatus : DataPort { in :>> type : Base_Types::Boolean; }
    port Mode : DataPort { out :>> type : OperatingMode; }
    part ModeManager : SW::ModeManager;

    connection error_in : PortConnection connect ErrorStatus to ModeManager.ErrorStatus;
    connection mode_out : PortConnection connect ModeManager.Mode to Mode;
    attribute :>> Domain = 7;
  }

  part def seL4 :> System {
    part proc : Platform::Proc;
    part ModeManager : ModeManager_seL4;
    part MavlinkFirewall : MavlinkFirewall_seL4;
    part RxFirewall : RxFirewall_seL4;
    part TxFirewall : TxFirewall_seL4;
    part LowLevelEthernetDriver : LowLevelEthernetDriver_seL4;
    part ArduPilot : ArduPilot_seL4;

    part ardupilot_virt : VirtualProcessor;
    allocation ardupilot_binding : Deployment_Properties::Actual_Processor_Binding
      allocate ArduPilot to ardupilot_virt;

    // Bind each native process and the VM's virtual processor explicitly.
    // A binding on the enclosing system would also accumulate on ArduPilot.
    allocation ardupilot_virt_binding : Deployment_Properties::Actual_Processor_Binding
      allocate ardupilot_virt to proc;
    allocation mavlink_binding : Deployment_Properties::Actual_Processor_Binding
      allocate MavlinkFirewall to proc;
    allocation rx_binding : Deployment_Properties::Actual_Processor_Binding
      allocate RxFirewall to proc;
    allocation tx_binding : Deployment_Properties::Actual_Processor_Binding
      allocate TxFirewall to proc;
    allocation ethernet_binding : Deployment_Properties::Actual_Processor_Binding
      allocate LowLevelEthernetDriver to proc;
    allocation mode_manager_binding : Deployment_Properties::Actual_Processor_Binding
      allocate ModeManager to proc;

    connection mode_to_rx : PortConnection
      connect ModeManager.Mode to RxFirewall.Mode;
    connection mode_to_mavlink : PortConnection
      connect ModeManager.Mode to MavlinkFirewall.Mode;
    connection rejection_feedback : PortConnection
      connect MavlinkFirewall.ErrorStatus to ModeManager.ErrorStatus;

    attribute Domain : CASE_Scheduling::Domain = 2;
    connection c1 : PortConnection
      connect LowLevelEthernetDriver.EthernetFramesRx0 to RxFirewall.EthernetFramesRxIn0;
    connection c2 : PortConnection
      connect LowLevelEthernetDriver.EthernetFramesRx1 to RxFirewall.EthernetFramesRxIn1;
    connection c3 : PortConnection
      connect LowLevelEthernetDriver.EthernetFramesRx2 to RxFirewall.EthernetFramesRxIn2;
    connection c4 : PortConnection
      connect LowLevelEthernetDriver.EthernetFramesRx3 to RxFirewall.EthernetFramesRxIn3;
    
    connection c5 : PortConnection
      connect RxFirewall.VmmOut0 to ArduPilot.FirewallRx0;
    connection c6 : PortConnection
      connect RxFirewall.VmmOut1 to ArduPilot.FirewallRx1;
    connection c7 : PortConnection
      connect RxFirewall.VmmOut2 to ArduPilot.FirewallRx2;
    connection c8 : PortConnection
      connect RxFirewall.VmmOut3 to ArduPilot.FirewallRx3;
      
    connection c9 : PortConnection
      connect RxFirewall.MavlinkOut0 to MavlinkFirewall.In0;
    connection c10 : PortConnection
      connect RxFirewall.MavlinkOut1 to MavlinkFirewall.In1;
    connection c11 : PortConnection
      connect RxFirewall.MavlinkOut2 to MavlinkFirewall.In2;
    connection c12 : PortConnection
      connect RxFirewall.MavlinkOut3 to MavlinkFirewall.In3;
    
    connection c13 : PortConnection
      connect MavlinkFirewall.Out0 to ArduPilot.MavlinkRx0;
    connection c14 : PortConnection
      connect MavlinkFirewall.Out1 to ArduPilot.MavlinkRx1;
    connection c15 : PortConnection
      connect MavlinkFirewall.Out2 to ArduPilot.MavlinkRx2;
    connection c16 : PortConnection
      connect MavlinkFirewall.Out3 to ArduPilot.MavlinkRx3;
    
    connection c17 : PortConnection
      connect ArduPilot.EthernetFramesTx0 to TxFirewall.EthernetFramesTxIn0;
    connection c18 : PortConnection
      connect ArduPilot.EthernetFramesTx1 to TxFirewall.EthernetFramesTxIn1;
    connection c19 : PortConnection
      connect ArduPilot.EthernetFramesTx2 to TxFirewall.EthernetFramesTxIn2;
    connection c20 : PortConnection
      connect ArduPilot.EthernetFramesTx3 to TxFirewall.EthernetFramesTxIn3;
    
    connection c21 : PortConnection
      connect TxFirewall.EthernetFramesTxOut0 to LowLevelEthernetDriver.EthernetFramesTx0;
    connection c22 : PortConnection
      connect TxFirewall.EthernetFramesTxOut1 to LowLevelEthernetDriver.EthernetFramesTx1;
    connection c23 : PortConnection
      connect TxFirewall.EthernetFramesTxOut2 to LowLevelEthernetDriver.EthernetFramesTx2;
    connection c24 : PortConnection
      connect TxFirewall.EthernetFramesTxOut3 to LowLevelEthernetDriver.EthernetFramesTx3;
  }

  part def seL4_MOCK :> seL4 {
    part :>> ArduPilot : ArduPilot_seL4_MOCK;
  }
}
