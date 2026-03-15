//! This module contains constructors for miscellaneous objects, like text or the default block.
//! ## ⚠️ Warning
//! **This file is incomplete. More objects will be added in future releases.**
use base64::{Engine, engine::general_purpose};

use crate::gdobj::{
    GDObject, GDValue,
    ids::{
        objects::{DEFAULT_BLOCK, TEXT_OBJECT},
        properties::{BASE64ENCODED_TEXT, KERNING},
    },
};

/// Returns a default block object pre-seeded with GD editor defaults.
#[inline(always)]
pub fn default_block() -> GDObject {
    GDObject::from_id(DEFAULT_BLOCK)
}

/// Returns a text object.
/// # Arguments
/// * `text`: Text content of the object
/// * `kerning`: Spacing between chars. Default is 0
pub fn text<T: AsRef<str>>(text: T, kerning: i32) -> GDObject {
    let mut obj = GDObject::from_id(TEXT_OBJECT);
    obj.set_property(BASE64ENCODED_TEXT, GDValue::String(
        general_purpose::STANDARD.encode(text.as_ref()),
    ));
    obj.set_property(KERNING, GDValue::Int(kerning));
    obj
}
