//! Binary encoding and decoding for C_EncodingUtil. JSON remains in the
//! compatibility surface.
//!
//! Contracts: Forever 70707 EncodingUtil{,Constants}Documentation.lua;
//! formats: RFC 4648, RFC 1951/1950/1952 and RFC 8949.
//! Client measurements of fresh CBOR trees and compression checksums:
//! https://github.com/Questie/QuestieDB/blob/master/docs/client-metadata-probes.md
//! Exact native error text and unsupported-input edge behavior remain unproven.

pub mod cbor;
use base64::Engine;
use base64::alphabet;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};

pub fn base64_engine(variant: u8) -> GeneralPurpose {
    let alphabet = if variant == 0 {
        &alphabet::STANDARD
    } else {
        &alphabet::URL_SAFE
    };
    let padding = if variant == 0 {
        DecodePaddingMode::Indifferent
    } else {
        DecodePaddingMode::RequireCanonical
    };
    GeneralPurpose::new(
        alphabet,
        GeneralPurposeConfig::new().with_decode_padding_mode(padding),
    )
}

/// Write a validated legacy persisted ID → flag-map value in the actual CVar
/// wire format. CVar storage owns detection and validation of legacy data.
pub(crate) fn encode_persisted_id_flag_maps(maps: &[(u32, Vec<u32>)]) -> String {
    base64_engine(0).encode(cbor::encode_id_flag_maps(maps))
}
