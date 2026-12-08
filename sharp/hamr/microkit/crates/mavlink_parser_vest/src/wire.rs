use crate::dialect::DIALECT;
use crate::{MavlinkMsg, MavlinkMsgMsg, MavlinkMsgMsgSpec, MavlinkMsgSpec, MessageIdsV1, MessageIdsV2};
use vstd::prelude::*;

verus! {

pub open spec fn lookup_message(id: u32, start: usize) -> Option<(u32, u8, u8, u8)>
    decreases DIALECT@.len() - start,
{
    if start >= DIALECT@.len() {
        None
    } else if DIALECT@[start as int].0 == id {
        Some(DIALECT@[start as int])
    } else {
        lookup_message(id, (start + 1) as usize)
    }
}

fn message_metadata(id: u32) -> (result: Option<(u32, u8, u8, u8)>)
    ensures result == lookup_message(id, 0),
{
    let mut index = 0;
    while index < DIALECT.len()
        invariant
            index <= DIALECT@.len(),
            lookup_message(id, 0) == lookup_message(id, index),
        decreases DIALECT@.len() - index,
    {
        let row = DIALECT[index];
        if row.0 == id {
            return Some(row);
        }
        assert(lookup_message(id, index) == lookup_message(id, (index + 1) as usize));
        index += 1;
    }
    None
}

fn crc_accumulate(crc: u16, byte: u8) -> (result: u16)
    ensures result == crc_accumulate_spec(crc, byte),
{
    let mixed = byte ^ (crc as u8);
    let mixed = (mixed ^ (mixed << 4)) as u16;
    (crc >> 8) ^ (mixed << 8) ^ (mixed << 3) ^ (mixed >> 4)
}

pub open spec fn crc_accumulate_spec(crc: u16, byte: u8) -> u16 {
    let mixed = byte ^ (crc as u8);
    let mixed = (mixed ^ (mixed << 4)) as u16;
    (crc >> 8) ^ (mixed << 8) ^ (mixed << 3) ^ (mixed >> 4)
}

pub open spec fn header_and_payload_crc(frame: Seq<u8>, end: int) -> u16
    decreases end,
{
    if end <= 1 {
        0xffff
    } else {
        crc_accumulate_spec(header_and_payload_crc(frame, end - 1), frame[end - 1])
    }
}

pub open spec fn v1_message_id(id: MessageIdsV1) -> u32 {
    match id {
        MessageIdsV1::CommandInt => 75,
        MessageIdsV1::CommandLong => 76,
        MessageIdsV1::CommandAck => 77,
        MessageIdsV1::Unknown(id) => id as u32,
    }
}

pub open spec fn v2_message_id(id: MessageIdsV2) -> u32 {
    match id {
        MessageIdsV2::CommandInt => 75,
        MessageIdsV2::CommandLong => 76,
        MessageIdsV2::CommandAck => 77,
        MessageIdsV2::Reserved => 0x80_0000,
        MessageIdsV2::Unknown(id) => id,
    }
}

fn decode_v1_message_id(id: MessageIdsV1) -> (decoded: u32)
    ensures decoded == v1_message_id(id),
{
    match id {
        MessageIdsV1::CommandInt => 75,
        MessageIdsV1::CommandLong => 76,
        MessageIdsV1::CommandAck => 77,
        MessageIdsV1::Unknown(id) => id as u32,
    }
}

fn decode_v2_message_id(id: MessageIdsV2) -> (decoded: u32)
    ensures decoded == v2_message_id(id),
{
    match id {
        MessageIdsV2::CommandInt => 75,
        MessageIdsV2::CommandLong => 76,
        MessageIdsV2::CommandAck => 77,
        MessageIdsV2::Reserved => 0x80_0000,
        MessageIdsV2::Unknown(id) => id,
    }
}

pub const V1_HEADER_BYTES: usize = 6;
pub const V2_HEADER_BYTES: usize = 10;

pub open spec fn dialect_and_crc_match(
    frame: Seq<u8>,
    id: u32,
    payload_length: u8,
    header_length: usize,
    checksum: u16,
) -> bool {
    let checksum_offset = header_length + payload_length;
    checksum_offset <= frame.len() &&
        match lookup_message(id, 0) {
            None => false,
            Some((_, v1_len, v2_max, extra)) => {
                (if header_length == V2_HEADER_BYTES {
                    payload_length <= v2_max && (payload_length != 0 || v2_max == 0)
                } else {
                    payload_length == v1_len
                }) &&
                crc_accumulate_spec(header_and_payload_crc(frame, checksum_offset), extra) == checksum
            },
        }
}

pub open spec fn parsed_wire_integrity(frame: Seq<u8>, msg: MavlinkMsgSpec) -> bool {
    match msg.msg {
        MavlinkMsgMsgSpec::MavLink1(v1) =>
            dialect_and_crc_match(frame, v1_message_id(v1.msgid), v1.len, V1_HEADER_BYTES, v1.checksum),
        MavlinkMsgMsgSpec::MavLink2(v2) =>
            dialect_and_crc_match(frame, v2_message_id(v2.msgid), v2.len, V2_HEADER_BYTES, v2.checksum),
    }
}

pub(crate) fn valid_parsed_wire_integrity(frame: &[u8], msg: &MavlinkMsg<'_>) -> (valid: bool)
    ensures valid == parsed_wire_integrity(frame@, msg.deep_view()),
{
    proof {
        msg.lemma_deep_view_fields();
        msg.msg.lemma_deep_view_fields();
    }
    match &msg.msg {
        MavlinkMsgMsg::MavLink1(v1) => {
            proof {
                v1.lemma_deep_view_fields();
                v1.msgid.lemma_deep_view();
            }
            validate_dialect_and_crc(frame, decode_v1_message_id(v1.msgid), v1.len, V1_HEADER_BYTES, v1.checksum)
        },
        MavlinkMsgMsg::MavLink2(v2) => {
            proof {
                v2.lemma_deep_view_fields();
                v2.msgid.lemma_deep_view();
            }
            validate_dialect_and_crc(frame, decode_v2_message_id(v2.msgid), v2.len, V2_HEADER_BYTES, v2.checksum)
        },
    }
}

fn validate_dialect_and_crc(
    frame: &[u8],
    id: u32,
    payload_length: u8,
    header_length: usize,
    checksum: u16,
) -> (valid: bool)
    requires header_length == V1_HEADER_BYTES || header_length == V2_HEADER_BYTES,
    ensures valid == dialect_and_crc_match(frame@, id, payload_length, header_length, checksum),
{
    let checksum_offset = header_length + payload_length as usize;
    if checksum_offset > frame.len() {
        return false;
    }
    let Some((_, v1_len, v2_max, extra)) = message_metadata(id) else {
        return false;
    };
    let length_valid = if header_length == V2_HEADER_BYTES {
        payload_length <= v2_max && (payload_length != 0 || v2_max == 0)
    } else {
        payload_length == v1_len
    };
    if !length_valid {
        return false;
    }

    let mut crc = 0xffff;
    let mut index = 1;
    while index < checksum_offset
        invariant
            1 <= index <= checksum_offset,
            checksum_offset <= frame@.len(),
            crc == header_and_payload_crc(frame@, index as int),
        decreases checksum_offset - index,
    {
        crc = crc_accumulate(crc, frame[index]);
        index += 1;
    }
    crc_accumulate(crc, extra) == checksum
}

}

#[cfg(test)]
mod tests {
    use crate::{parse_mavlink_msg, valid_wire_integrity};

    // Reference checksums were computed by the pinned pymavlink x25crc.
    const HEARTBEAT_V1: [u8; 17] = [254, 9, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 67, 72];
    const HEARTBEAT_V2: [u8; 13] = [253, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 213, 44];

    #[test]
    fn accepts_v1_and_zero_truncated_v2() {
        assert!(valid_wire_integrity(&HEARTBEAT_V1));
        assert!(valid_wire_integrity(&HEARTBEAT_V2));
    }

    #[test]
    fn rejects_bad_crc_metadata_flags_and_v1_length() {
        let mut bad_crc = HEARTBEAT_V1;
        bad_crc[15] ^= 1;
        assert!(!valid_wire_integrity(&bad_crc));
        // Correct CRC for the same v2 bytes with zero in place of the dialect extra.
        assert!(!valid_wire_integrity(&[253, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 68, 62]));
        assert!(!valid_wire_integrity(&[254, 1, 0, 1, 1, 0, 0, 52, 233]));
        assert!(!valid_wire_integrity(&[253, 1, 0, 0, 0, 1, 1, 255, 255, 255, 0, 63, 200]));
        assert!(parse_mavlink_msg(&[253, 1, 2, 0, 0, 1, 1, 0, 0, 0, 0, 155, 116]).is_err());
    }

    #[test]
    fn requires_exact_frame_boundaries_and_complete_signature() {
        let mut signed = [0u8; 26];
        signed[..13].copy_from_slice(&[253, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 242, 0]);
        assert!(parse_mavlink_msg(&signed).is_ok());
        assert!(valid_wire_integrity(&signed));
        assert!(parse_mavlink_msg(&signed[..25]).is_err());
        let mut trailing = [0u8; 14];
        trailing[..13].copy_from_slice(&HEARTBEAT_V2);
        assert!(parse_mavlink_msg(&trailing).is_err());
        let mut concatenated = [0u8; 26];
        concatenated[..13].copy_from_slice(&HEARTBEAT_V2);
        concatenated[13..].copy_from_slice(&HEARTBEAT_V2);
        assert!(parse_mavlink_msg(&concatenated).is_err());
    }
}
