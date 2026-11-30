#![cfg_attr(not(test), no_std)]

use vstd::prelude::*;
use vstd::slice::slice_subrange;

mod net;
pub use net::{Address, ArpOp, HardwareType, Ipv4Address};
pub use net::{Arp, EtherType, EthernetRepr, IpProtocol, Ipv4Repr, TcpRepr, UdpRepr};

verus! {

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug)]
pub enum PacketType {
    Arp(Arp),
    Ipv4(Ipv4Packet),
    Ipv6,
}

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug)]
pub enum Ipv4ProtoPacket {
    Tcp(TcpRepr),
    Udp(ProtoUdp),
    HopByHop,
    Icmp,
    Igmp,
    Ipv6Route,
    Ipv6Frag,
    Icmpv6,
    Ipv6NoNxt,
    Ipv6Opts,
}

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug)]
pub struct ProtoUdp {
    pub repr: UdpRepr,
    pub payload_bounds: PayloadBounds,
}

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug)]
pub struct Ipv4Packet {
    pub header: Ipv4Repr,
    pub protocol: Ipv4ProtoPacket,
}

/// Validated byte range relative to the original Ethernet frame, not a borrow
/// or a copy of its bytes. EthFrame::parse establishes validity for its input frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayloadBounds {
    pub offset: u16,
    pub length: u16,
}

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug)]
pub struct EthFrame {
    pub header: EthernetRepr,
    pub eth_type: PacketType,
}

pub const ARP_TOTAL: usize = EthernetRepr::SIZE + Arp::SIZE;
pub const IPV4_TOTAL: usize = EthernetRepr::SIZE + Ipv4Repr::SIZE;
pub const TCP_TOTAL: usize = EthernetRepr::SIZE + Ipv4Repr::SIZE + TcpRepr::SIZE;
pub const UDP_TOTAL: usize = EthernetRepr::SIZE + Ipv4Repr::SIZE + UdpRepr::SIZE;

impl EthFrame {
    pub fn parse(frame: &[u8]) -> (r: Option<EthFrame>)
        requires
            frame@.len() >= TCP_TOTAL,
            frame@.len() >= UDP_TOTAL,
            frame@.len() >= ARP_TOTAL
        ensures
            valid_arp_frame(frame) == res_is_arp(r),
            valid_ipv4_frame(frame) == res_is_ipv4(r),
            valid_ipv6_frame(frame) == res_is_ipv6(r),
            valid_tcp_frame(frame) == res_is_tcp(r),
            valid_udp_frame(frame) == res_is_udp(r),
            valid_tcp_frame(frame) ==> tcp_port_bytes_match(frame, r),
            valid_udp_frame(frame) ==> udp_port_bytes_match(frame, r),
            valid_ipv4_frame(frame) ==> ipv4_length_bytes_match(frame, r),
            valid_udp_payload(frame) ==> udp_payload_bounds_match(frame, r),
    {
        let header = EthernetRepr::parse(slice_subrange(frame, 0, EthernetRepr::SIZE))?;
        let eth_type = match header.ethertype {
             EtherType::Arp => {
                 let a = Arp::parse(slice_subrange(frame, EthernetRepr::SIZE, ARP_TOTAL))?;
                 PacketType::Arp(a)
             }
            EtherType::Ipv4 => {
                let ip = Ipv4Repr::parse(slice_subrange(frame, EthernetRepr::SIZE, IPV4_TOTAL))?;
                if ip.length as usize > frame.len() - EthernetRepr::SIZE {
                    return None;
                }
                let protocol = match ip.protocol {
                    IpProtocol::Tcp => Ipv4ProtoPacket::Tcp(TcpRepr::parse(
                        slice_subrange(frame, IPV4_TOTAL, TCP_TOTAL),
                    )),
                    IpProtocol::Udp => {
                        // The declared IPv4 payload must contain the UDP header.
                        if ip.length < (Ipv4Repr::SIZE + UdpRepr::SIZE) as u16 {
                            return None;
                        }
                        let udp = UdpRepr::parse(slice_subrange(frame, IPV4_TOTAL, UDP_TOTAL));
                        if udp.length != ip.length - Ipv4Repr::SIZE as u16 {
                            return None;
                        }
                        Ipv4ProtoPacket::Udp(ProtoUdp {
                            payload_bounds: PayloadBounds {
                                offset: UDP_TOTAL as u16,
                                length: udp.length - UdpRepr::SIZE as u16,
                            },
                            repr: udp,
                        })
                    },
                    IpProtocol::HopByHop => Ipv4ProtoPacket::HopByHop,
                    IpProtocol::Icmp => Ipv4ProtoPacket::Icmp,
                    IpProtocol::Igmp => Ipv4ProtoPacket::Igmp,
                    IpProtocol::Ipv6Route => Ipv4ProtoPacket::Ipv6Route,
                    IpProtocol::Ipv6Frag => Ipv4ProtoPacket::Ipv6Frag,
                    IpProtocol::Icmpv6 => Ipv4ProtoPacket::Icmpv6,
                    IpProtocol::Ipv6NoNxt => Ipv4ProtoPacket::Ipv6NoNxt,
                    IpProtocol::Ipv6Opts => Ipv4ProtoPacket::Ipv6Opts,
                };

                PacketType::Ipv4(Ipv4Packet {
                    header: ip,
                    protocol,
                })
            }
            EtherType::Ipv6 => PacketType::Ipv6,
        };

        Some(EthFrame { header, eth_type })
    }

    /// Validated UDP payload range in the frame used to produce this parse result.
    /// None for non-UDP packets.
    pub fn udp_payload_bounds(&self) -> (r: Option<PayloadBounds>)
        ensures
            r.is_some() == (self.eth_type is Ipv4 && self.eth_type->Ipv4_0.protocol is Udp),
            r.is_some() ==> r.unwrap() == parsed_udp_payload_bounds(*self),
    {
        if let PacketType::Ipv4(ip) = &self.eth_type {
            if let Ipv4ProtoPacket::Udp(udp) = &ip.protocol {
                return Some(udp.payload_bounds);
            }
        }
        None
    }
}

pub open spec fn ipv4_valid_length(p: PacketType) -> bool
{
    p->Ipv4_0.header.length <= net::MAX_MTU
}

pub open spec fn valid_arp_frame(frame: &[u8]) -> bool
{
    net::frame_dst_addr_valid(frame@)
    && net::frame_is_wellformed_eth2(frame)
    && net::frame_arp(frame)
    && net::wellformed_arp_frame(frame@)
}

pub open spec fn valid_ipv4_frame(frame: &[u8]) -> bool
{
    net::frame_dst_addr_valid(frame@)
    && net::frame_is_wellformed_eth2(frame)
    && net::frame_ipv4(frame)
    && net::wellformed_ipv4_frame(frame@)
    && (net::ipv4_is_udp(frame@) ==> udp_length_valid(frame))
}

pub open spec fn valid_ipv6_frame(frame: &[u8]) -> bool
{
    net::frame_dst_addr_valid(frame@)
    && net::frame_is_wellformed_eth2(frame)
    && net::frame_ipv6(frame)
}

pub open spec fn valid_tcp_frame(frame: &[u8]) -> bool
{
    valid_ipv4_frame(frame) && net::ipv4_is_tcp(frame@)
}

pub open spec fn valid_udp_frame(frame: &[u8]) -> bool
{
    valid_ipv4_frame(frame) && net::ipv4_is_udp(frame@)
}

/// Network-layer length validity, independent of destination-port policy or MAVLink.
pub open spec fn valid_udp_payload(frame: &[u8]) -> bool {
    valid_udp_frame(frame)
}

/// Total IPv4 packet length in bytes, read at Ethernet frame offsets 16–17.
pub open spec fn ipv4_total_length_bytes(frame: &[u8]) -> u16 {
    net::spec_u16_from_be_bytes(frame@.subrange(16, 18))
}

/// UDP header and payload length in bytes, read at UDP header offsets 4–5.
pub open spec fn udp_length_bytes(frame: &[u8]) -> u16 {
    net::spec_u16_from_be_bytes(frame@.subrange(IPV4_TOTAL + 4, IPV4_TOTAL + 6))
}

pub open spec fn udp_length_valid(frame: &[u8]) -> bool {
    let ipv4_total_length = ipv4_total_length_bytes(frame);
    let udp_length = udp_length_bytes(frame);
    ipv4_total_length >= Ipv4Repr::SIZE + UdpRepr::SIZE &&
    udp_length >= UdpRepr::SIZE &&
    udp_length == ipv4_total_length - Ipv4Repr::SIZE
}

/// Selects the UDP payload range from a parsed IPv4 UDP frame.
pub open spec fn parsed_udp_payload_bounds(parsed: EthFrame) -> PayloadBounds {
    parsed.eth_type->Ipv4_0.protocol->Udp_0.payload_bounds
}

/// The parsed UDP payload starts after the headers, matches the declared length,
/// and fits in the supplied Ethernet frame.
pub open spec fn udp_payload_bounds_match(frame: &[u8], parsed: Option<EthFrame>) -> bool {
    let bounds = parsed_udp_payload_bounds(parsed.unwrap());
    bounds.offset == UDP_TOTAL &&
    bounds.length == udp_length_bytes(frame) - UdpRepr::SIZE &&
    bounds.offset as int + bounds.length as int <= frame@.len()
}

/// TCP and UDP store the destination port at transport header offsets 2–3.
pub open spec fn transport_dst_port_bytes(frame: &[u8]) -> u16 {
    net::spec_u16_from_be_bytes(frame@.subrange(36, 38))
}

/// UDP source port at UDP header offsets 0–1.
pub open spec fn udp_src_port_bytes(frame: &[u8]) -> u16 {
    net::spec_u16_from_be_bytes(frame@.subrange(34, 36))
}

pub open spec fn res_is_arp(r: Option<EthFrame>) -> bool
{
    r.is_some() && r.unwrap().eth_type is Arp
}

pub open spec fn res_is_ipv4(r: Option<EthFrame>) -> bool
{
    r.is_some() && r.unwrap().eth_type is Ipv4
}

pub open spec fn res_is_ipv6(r: Option<EthFrame>) -> bool
{
    r.is_some() && r.unwrap().eth_type is Ipv6
}

pub open spec fn res_is_tcp(r: Option<EthFrame>) -> bool
{
    r.is_some() && r.unwrap().eth_type is Ipv4 &&
        r.unwrap().eth_type->Ipv4_0.protocol is Tcp
}

pub open spec fn res_is_udp(r: Option<EthFrame>) -> bool
{
    r.is_some() && r.unwrap().eth_type is Ipv4 &&
        r.unwrap().eth_type->Ipv4_0.protocol is Udp
}

pub open spec fn tcp_port_bytes_match(frame: &[u8], r: Option<EthFrame>) -> bool
{
    transport_dst_port_bytes(frame) ==
        r.unwrap().eth_type->Ipv4_0.protocol->Tcp_0.dst_port
}

pub open spec fn udp_port_bytes_match(frame: &[u8], r: Option<EthFrame>) -> bool
{
    let udp_header = r.unwrap().eth_type->Ipv4_0.protocol->Udp_0.repr;
    transport_dst_port_bytes(frame) == udp_header.dst_port &&
    udp_src_port_bytes(frame) == udp_header.src_port
}

pub open spec fn ipv4_length_bytes_match(frame: &[u8], r: Option<EthFrame>) -> bool
{
    ipv4_total_length_bytes(frame) ==
        r.unwrap().eth_type->Ipv4_0.header.length
}

}

#[cfg(test)]
mod eth_frame_tests {
    use super::*;

    #[test]
    fn dest_mac_empty() {
        let mut frame = [0u8; 128];
        let pkt = [0u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x08, 0];
        frame[0..14].copy_from_slice(&pkt);
        let res = EthFrame::parse(&frame);
        assert!(res.is_none());
    }

    #[test]
    fn malformed_eth_header() {
        let mut frame = [0u8; 128];
        let pkt = [
            0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x02, 0xC2,
        ];
        frame[0..14].copy_from_slice(&pkt);
        let res = EthFrame::parse(&frame);
        assert!(res.is_none());
    }

    #[test]
    fn eth_type_ipv6() {
        let mut frame = [0u8; 128];
        let pkt = [
            0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x86, 0xDD,
        ];
        frame[0..14].copy_from_slice(&pkt);
        let res = EthFrame::parse(&frame);
        assert_eq!(
            res,
            Some(EthFrame {
                header: EthernetRepr {
                    src_addr: Address([0x2, 0x3, 0x4, 0x5, 0x6, 0x7]),
                    dst_addr: Address([0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff]),
                    ethertype: EtherType::Ipv6
                },
                eth_type: PacketType::Ipv6,
            })
        );
    }

    #[test]
    fn valid_arp_request() {
        let mut frame = [0u8; 128];
        let pkt = [
            0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x08, 0x06, 0x0,
            0x1, 0x8, 0x0, 0x6, 0x4, 0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0xc0, 0xa8, 0x0, 0x1,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xc0, 0xa8, 0x0, 0xce,
        ];
        frame[0..42].copy_from_slice(&pkt);
        let res = EthFrame::parse(&frame);
        assert_eq!(
            res,
            Some(EthFrame {
                header: EthernetRepr {
                    src_addr: Address([0x2, 0x3, 0x4, 0x5, 0x6, 0x7]),
                    dst_addr: Address([0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff]),
                    ethertype: EtherType::Arp
                },
                eth_type: PacketType::Arp(Arp {
                    htype: HardwareType::Ethernet,
                    ptype: EtherType::Ipv4,
                    hsize: 0x6,
                    psize: 0x4,
                    op: ArpOp::Request,
                    src_addr: Address([0x2, 0x3, 0x4, 0x5, 0x6, 0x7]),
                    src_protocol_addr: Ipv4Address([0xc0, 0xa8, 0x00, 0x01]),
                    dest_addr: Address([0x00, 0x00, 0x00, 0x00, 0x00, 0x00]),
                    dest_protocol_addr: Ipv4Address([0xc0, 0xa8, 0x0, 0xce])
                })
            })
        );
    }

    #[test]
    fn valid_arp_reply() {
        let mut frame = [0u8; 128];
        let pkt = [
            0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x18, 0x20, 0x22, 0x24, 0x26, 0x28, 0x8, 0x6, 0x0, 0x1,
            0x8, 0x0, 0x6, 0x4, 0x0, 0x2, 0x18, 0x20, 0x22, 0x24, 0x26, 0x28, 0xc0, 0xa8, 0x0,
            0xce, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0xc0, 0xa8, 0x0, 0x1,
        ];
        frame[0..42].copy_from_slice(&pkt);
        let res = EthFrame::parse(&frame);
        assert_eq!(
            res,
            Some(EthFrame {
                header: EthernetRepr {
                    src_addr: Address([0x18, 0x20, 0x22, 0x24, 0x26, 0x28]),
                    dst_addr: Address([0x2, 0x3, 0x4, 0x5, 0x6, 0x7]),
                    ethertype: EtherType::Arp
                },
                eth_type: PacketType::Arp(Arp {
                    htype: HardwareType::Ethernet,
                    ptype: EtherType::Ipv4,
                    hsize: 0x6,
                    psize: 0x4,
                    op: ArpOp::Reply,
                    src_addr: Address([0x18, 0x20, 0x22, 0x24, 0x26, 0x28]),
                    src_protocol_addr: Ipv4Address([0xc0, 0xa8, 0x00, 0xce]),
                    dest_addr: Address([0x2, 0x3, 0x4, 0x5, 0x6, 0x7]),
                    dest_protocol_addr: Ipv4Address([0xc0, 0xa8, 0x0, 0x01])
                })
            })
        );
    }

    #[test]
    fn malformed_arp() {
        let mut frame = [0u8; 128];
        let pkt = [
            0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x08, 0x06, 0x0,
            0x2, 0x8, 0x0, 0x6, 0x4, 0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0xc0, 0xa8, 0x0, 0x1,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xc0, 0xa8, 0x0, 0xce,
        ];
        frame[0..42].copy_from_slice(&pkt);
        let res = EthFrame::parse(&frame);
        assert!(res.is_none());

        let pkt = [
            0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x08, 0x06, 0x0,
            0x1, 0x9, 0x20, 0x6, 0x4, 0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0xc0, 0xa8, 0x0, 0x1,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xc0, 0xa8, 0x0, 0xce,
        ];
        frame[0..42].copy_from_slice(&pkt);
        let res = EthFrame::parse(&frame);
        assert!(res.is_none());

        let pkt = [
            0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x08, 0x06, 0x0,
            0x1, 0x8, 0x0, 0x6, 0x4, 0x0, 0x6, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0xc0, 0xa8, 0x0, 0x1,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xc0, 0xa8, 0x0, 0xce,
        ];
        frame[0..42].copy_from_slice(&pkt);
        let res = EthFrame::parse(&frame);
        assert!(res.is_none());
    }

    #[test]
    fn malformed_ipv4() {
        let mut frame = [0u8; 128];
        let pkt = [
            0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x08, 0x00, 0x45,
            0x0, 0x0, 0x29, 0x15, 0x5f, 0x40, 0x0, 0x80, 0x7, 0xf7, 0x28, 0xc0, 0xa8, 0x0, 0xce,
            0x34, 0x7f, 0xf8, 0x51,
        ];
        frame[0..34].copy_from_slice(&pkt);
        let res = EthFrame::parse(&frame);
        assert!(res.is_none());
    }

    #[test]
    fn valid_ipv4_protocols() {
        let mut frame = [0u8; 128];
        // Hop by Hop
        let pkt = [
            0xffu8, 0xff, 0xff, 0xff, 0xff, 0xff, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x08, 0x00, 0x45,
            0x0, 0x0, 0x29, 0x15, 0x5f, 0x40, 0x0, 0x80, 0x0, 0xf7, 0x28, 0xc0, 0xa8, 0x0, 0xce,
            0x34, 0x7f, 0xf8, 0x51, 0xc4, 0x73, 0x1, 0xbb, 0x21, 0x65, 0x90, 0xfb, 0xe4, 0x98,
            0x7c, 0x9d, 0x50, 0x10, 0x3, 0xff, 0xe3, 0xc7, 0x0, 0x0,
        ];
        frame[0..54].copy_from_slice(&pkt);

        let mut expected = EthFrame {
            header: EthernetRepr {
                src_addr: Address([0x2, 0x3, 0x4, 0x5, 0x6, 0x7]),
                dst_addr: Address([0xff, 0xff, 0xff, 0xff, 0xff, 0xff]),
                ethertype: EtherType::Ipv4,
            },
            eth_type: PacketType::Ipv4(Ipv4Packet {
                header: Ipv4Repr {
                    protocol: IpProtocol::HopByHop,
                    length: 0x29,
                },
                protocol: Ipv4ProtoPacket::HopByHop,
            }),
        };

        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));

        // ICMP
        frame[23] = 0x01;
        if let PacketType::Ipv4(pack) = &mut expected.eth_type {
            pack.header.protocol = IpProtocol::Icmp;
            pack.protocol = Ipv4ProtoPacket::Icmp;
        }
        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));

        // IGMP
        frame[23] = 0x02;
        if let PacketType::Ipv4(pack) = &mut expected.eth_type {
            pack.header.protocol = IpProtocol::Igmp;
            pack.protocol = Ipv4ProtoPacket::Igmp;
        }
        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));

        // Ipv6 Route
        frame[23] = 0x2b;
        if let PacketType::Ipv4(pack) = &mut expected.eth_type {
            pack.header.protocol = IpProtocol::Ipv6Route;
            pack.protocol = Ipv4ProtoPacket::Ipv6Route;
        }
        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));

        // Ipv6 Frag
        frame[23] = 0x2c;
        if let PacketType::Ipv4(pack) = &mut expected.eth_type {
            pack.header.protocol = IpProtocol::Ipv6Frag;
            pack.protocol = Ipv4ProtoPacket::Ipv6Frag;
        }
        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));

        // ICMPv6
        frame[23] = 0x3a;
        if let PacketType::Ipv4(pack) = &mut expected.eth_type {
            pack.header.protocol = IpProtocol::Icmpv6;
            pack.protocol = Ipv4ProtoPacket::Icmpv6;
        }
        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));

        // IPv6 No Nxt
        frame[23] = 0x3b;
        if let PacketType::Ipv4(pack) = &mut expected.eth_type {
            pack.header.protocol = IpProtocol::Ipv6NoNxt;
            pack.protocol = Ipv4ProtoPacket::Ipv6NoNxt;
        }
        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));

        // IPv6 Opts
        frame[23] = 0x3c;
        if let PacketType::Ipv4(pack) = &mut expected.eth_type {
            pack.header.protocol = IpProtocol::Ipv6Opts;
            pack.protocol = Ipv4ProtoPacket::Ipv6Opts;
        }
        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));

        // TCP
        frame[23] = 0x06;
        if let PacketType::Ipv4(pack) = &mut expected.eth_type {
            pack.header.protocol = IpProtocol::Tcp;
            pack.protocol = Ipv4ProtoPacket::Tcp(TcpRepr { dst_port: 443 });
        }
        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));

        // UDP
        frame[23] = 0x11;
        frame[38..40].copy_from_slice(&21u16.to_be_bytes());
        if let PacketType::Ipv4(pack) = &mut expected.eth_type {
            pack.header.protocol = IpProtocol::Udp;
            pack.protocol = Ipv4ProtoPacket::Udp(ProtoUdp {
                repr: UdpRepr { src_port: 50291, dst_port: 443, length: 21 },
                payload_bounds: PayloadBounds { offset: UDP_TOTAL as u16, length: 13 },
            });
        }
        let res = EthFrame::parse(&frame);
        assert_eq!(res.as_ref(), Some(&expected));
    }
}

#[cfg(test)]
mod udp_payload_bounds_tests {
    use super::*;

    fn frame(ip_length: u16, udp_length: u16) -> [u8; 1600] {
        let mut bytes = [0u8; 1600];
        bytes[..6].fill(0xff);
        bytes[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
        bytes[14] = 0x45;
        bytes[16..18].copy_from_slice(&ip_length.to_be_bytes());
        bytes[23] = 17;
        bytes[34..36].copy_from_slice(&14550u16.to_be_bytes());
        bytes[36..38].copy_from_slice(&14562u16.to_be_bytes());
        bytes[38..40].copy_from_slice(&udp_length.to_be_bytes());
        bytes
    }

    #[test]
    fn udp_header_is_eight_bytes_and_exposes_declared_length() {
        let udp = UdpRepr::parse(&[0x38, 0xd6, 0x38, 0xe2, 0, 9, 0, 0]);
        assert_eq!((udp.src_port, udp.dst_port, udp.length), (14550, 14562, 9));
    }

    #[test]
    fn bounds_exclude_padding_and_preserve_the_original_frame() {
        for payload_length in [0, 1, 33, 1558] {
            let mut bytes = frame(28 + payload_length, 8 + payload_length);
            bytes[42..].fill(0xa5);
            let original = bytes;
            let parsed = EthFrame::parse(&bytes).unwrap();
            assert_eq!(parsed.udp_payload_bounds(), Some(PayloadBounds {
                offset: 42,
                length: payload_length,
            }));
            assert_eq!(bytes, original);
        }
    }

    #[test]
    fn invalid_udp_lengths_are_rejected() {
        for (ip_length, udp_length) in [(28, 0), (28, 7), (28, 9), (40, 8), (28, 65535)] {
            assert!(EthFrame::parse(&frame(ip_length, udp_length)).is_none());
        }
    }

    #[test]
    fn ipv4_length_must_fit_supported_carrier_and_include_its_header() {
        for ip_length in [0, 19, 1587, 9000, 65535] {
            assert!(EthFrame::parse(&frame(ip_length, 8)).is_none());
        }
        assert!(EthFrame::parse(&frame(1586, 1566)).is_some());
    }

    #[test]
    fn incomplete_udp_header_does_not_parse_padding_as_ports() {
        for ip_length in [20, 27] {
            assert!(EthFrame::parse(&frame(ip_length, 8)).is_none());
        }
    }

    #[test]
    fn declared_packet_cannot_extend_beyond_supplied_frame() {
        let bytes = frame(100, 80);
        assert!(EthFrame::parse(&bytes[..64]).is_none());
    }

    #[test]
    fn non_udp_packets_have_no_udp_bounds() {
        let mut bytes = frame(40, 20);
        bytes[23] = 6;
        assert_eq!(EthFrame::parse(&bytes).unwrap().udp_payload_bounds(), None);
        bytes[12..14].copy_from_slice(&0x86ddu16.to_be_bytes());
        assert_eq!(EthFrame::parse(&bytes).unwrap().udp_payload_bounds(), None);
    }
}
