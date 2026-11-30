#![no_std]
extern crate alloc;

mod dialect;
mod mavlink;
mod wire;
pub use mavlink::*;

use vest_lib::combinators::{AndThen, Tail};
use vest_lib::core::exec::parser::{Parser, PResult};
#[cfg(verus_keep_ghost)]
use vest_lib::core::exec::parser::parse_matches_spec;
#[cfg(verus_keep_ghost)]
use vest_lib::core::spec::SpecParser;
use vstd::prelude::*;

verus! {
    pub open spec fn spec_mavlink_msg() -> AndThen<Tail, MavlinkMsgFmt> {
        AndThen(Tail, MavlinkMsgFmt)
    }

    /// Parse exactly one MAVLink frame, including its transmitted signature if present.
    pub fn parse_mavlink_msg(input: &[u8]) -> (res: PResult<MavlinkMsg<'_>>)
        ensures parse_matches_spec(res, spec_mavlink_msg().spec_parse(input@)),
    {
        AndThen(Tail, MavlinkMsgFmt).parse(&input)
    }

    pub open spec fn spec_parse_validated_mavlink_msg(input: Seq<u8>) -> Option<MavlinkMsgSpec> {
        match spec_mavlink_msg().spec_parse(input) {
            Some((_, msg)) if wire::parsed_wire_integrity(input, msg) => Some(msg),
            _ => None,
        }
    }

    /// Check dialect membership, version-specific payload lengths, and CRC after parsing.
    pub fn parse_validated_mavlink_msg(input: &[u8]) -> (res: Option<MavlinkMsg<'_>>)
        ensures
            res.is_some() == spec_parse_validated_mavlink_msg(input@).is_some(),
            res.is_some() ==> spec_parse_validated_mavlink_msg(input@) == Some(res.unwrap().deep_view()),
    {
        match parse_mavlink_msg(input) {
            Ok((_, msg)) if wire::valid_parsed_wire_integrity(input, &msg) => Some(msg),
            _ => None,
        }
    }

    pub open spec fn wire_integrity(input: Seq<u8>) -> bool {
        spec_parse_validated_mavlink_msg(input).is_some()
    }

    pub fn valid_wire_integrity(input: &[u8]) -> (valid: bool)
        ensures valid == wire_integrity(input@),
    {
        parse_validated_mavlink_msg(input).is_some()
    }
}
