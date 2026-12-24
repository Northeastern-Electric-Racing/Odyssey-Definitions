use proc_macro2::TokenStream;
use quote::quote;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// Classes to represent levels of the CAN hierarchy
// For more specific descriptions, refer to the README
// in Embedded-Base/cangen

// See https://nerdocs.atlassian.net/wiki/spaces/NER/pages/1162018881/Odyssey+Car+Configuration+Framework
#[derive(Serialize, Deserialize, Clone)]
#[serde(untagged, expecting = "CANMsg")]
pub enum OdysseyMsg {
    Can(CANMsg),
    Meta(MetaMsg), // to be indexed, but not recieved - MUST GO LAST
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct MetaMsg {
    pub desc: String,
    pub fields: Vec<DumbNetField>,
}

/**
 *  Class representing a CAN message
 */
#[derive(JsonSchema, Deserialize, Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CANMsg {
    pub id: String,
    pub desc: String,
    pub points: Vec<CANPoint>,
    pub fields: Vec<NetField>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_ext: Option<bool>,
    #[serde(default)]
    pub bidir_mode: BidirMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_freq: Option<f32>,
}

#[derive(JsonSchema, Debug, Deserialize, Serialize, PartialEq, Copy, Clone)]
#[serde(rename_all(deserialize = "lowercase", serialize = "PascalCase"))]
#[derive(Default)]
pub enum BidirMode {
    Oneshot,
    #[default]
    Broadcast
}

impl quote::ToTokens for BidirMode {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let path: TokenStream = match self {
            BidirMode::Broadcast => {
                quote!(::definition_rs::BidirMode::Broadcast)
            }
            BidirMode::Oneshot => quote!(::definition_rs::BidirMode::Oneshot),
        };
        tokens.extend(path);
    }
}

/**
 *  Class representing a `NetField` of a CAN message
 */
#[derive(JsonSchema, Deserialize, Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct NetField {
    pub name: String,
    pub unit: String,
    pub doc: String,
    pub desc: Option<String>,
    pub value: usize,
}

/**
 *  Class representing a `NetField` of a Meta message (there are no values)
 */
#[derive(JsonSchema, Deserialize, Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DumbNetField {
    pub name: String,
    pub unit: String,
    pub doc: String,
    pub desc: Option<String>,
}

/**
 *  Class representing a CAN point of a `NetField`
 */
#[derive(JsonSchema, Deserialize, Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CANPoint {
    pub size: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub c_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endianness: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formatter: Option<Formatter>,
    /// Note this default can be reinterpreted into a i32
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ieee754_f32: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim: Option<Sim>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<Type>,
}

#[derive(JsonSchema, Deserialize, Serialize, Clone, Debug)]
pub struct Formatter {
    pub key: String,
    pub arg: f32,
}

#[derive(JsonSchema, Deserialize, Serialize, Clone, Debug)]
#[serde(untagged, deny_unknown_fields)]
pub enum Sim {
    SimRange {
        min: f32,
        max: f32,
        inc_min: f32,
        inc_max: f32,
        #[serde(skip_serializing_if = "Option::is_none")]
        round: Option<bool>,
    },
    SimDiscrete {
        options: Vec<[f32; 2]>,
    },
}

/// The database type
#[derive(JsonSchema, Deserialize, Serialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    /// 32 bit signed integer
    Int,
    /// IEEE 754 single precision floating point integer
    #[default]
    Float,
}


