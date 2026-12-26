//! The graph types (system spec section 3): the typed form of a graph JSON file.
//! Serde only. The identifier patterns and the counts are enforced by the schema and the count step.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Graph {
    pub schema_version: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "graph_version_number"
    )]
    pub version: Option<u64>,
    pub functions: Vec<Function>,
}

/// The largest integer a JSON number holds exactly (2^53 - 1).
const MAX_VERSION: u64 = 9_007_199_254_740_991;

/// Reads `version` as the schema does: an integer-valued JSON number from 1 to 2^53 - 1.
fn graph_version_number<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
    struct V;
    impl serde::de::Visitor<'_> for V {
        type Value = Option<u64>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "an integer from 1 to {MAX_VERSION}")
        }
        fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
            if (1..=MAX_VERSION).contains(&v) {
                Ok(Some(v))
            } else {
                Err(E::custom(format!(
                    "version {v} is outside 1..={MAX_VERSION}"
                )))
            }
        }
        fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
            u64::try_from(v)
                .map_err(|_| E::custom(format!("version {v} is outside 1..={MAX_VERSION}")))
                .and_then(|u| self.visit_u64(u))
        }
        fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Self::Value, E> {
            if v.fract() == 0.0 && v >= 1.0 && v <= MAX_VERSION as f64 {
                self.visit_u64(v as u64)
            } else {
                Err(E::custom(format!(
                    "version {v} is not an integer from 1 to {MAX_VERSION}"
                )))
            }
        }
    }
    d.deserialize_any(V)
}

impl Graph {
    /// The graph version; 1 when `version` is absent.
    pub fn graph_version(&self) -> u64 {
        self.version.unwrap_or(1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Function {
    pub id: String,
    pub params: Vec<Param>,
    pub result: ValueType,
    pub entry: String,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Block {
    pub id: String,
    pub params: Vec<Param>,
    pub ops: Vec<Operation>,
    pub term: Terminator,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Param {
    pub id: String,
    #[serde(rename = "type")]
    pub ty: ValueType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Operation {
    pub id: String,
    #[serde(rename = "type")]
    pub ty: ValueType,
    pub op: OpKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callee: Option<String>,
    pub args: Vec<Operand>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OpKind {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Neg,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Not,
    And,
    Or,
    Xor,
    Call,
}

impl OpKind {
    /// Every operation, in the order of the schema.
    pub const ALL: &'static [OpKind] = &[
        OpKind::Add,
        OpKind::Sub,
        OpKind::Mul,
        OpKind::Div,
        OpKind::Rem,
        OpKind::Neg,
        OpKind::Eq,
        OpKind::Ne,
        OpKind::Lt,
        OpKind::Le,
        OpKind::Gt,
        OpKind::Ge,
        OpKind::Not,
        OpKind::And,
        OpKind::Or,
        OpKind::Xor,
        OpKind::Call,
    ];

    /// The JSON name.
    pub fn name(self) -> &'static str {
        match self {
            OpKind::Add => "add",
            OpKind::Sub => "sub",
            OpKind::Mul => "mul",
            OpKind::Div => "div",
            OpKind::Rem => "rem",
            OpKind::Neg => "neg",
            OpKind::Eq => "eq",
            OpKind::Ne => "ne",
            OpKind::Lt => "lt",
            OpKind::Le => "le",
            OpKind::Gt => "gt",
            OpKind::Ge => "ge",
            OpKind::Not => "not",
            OpKind::And => "and",
            OpKind::Or => "or",
            OpKind::Xor => "xor",
            OpKind::Call => "call",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Terminator {
    Br {
        target: String,
        args: Vec<Operand>,
    },
    Condbr {
        condition: Operand,
        then: Edge,
        #[serde(rename = "else")]
        else_: Edge,
    },
    Ret {
        value: Operand,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub target: String,
    pub args: Vec<Operand>,
}

/// An operand: a value reference `"%x"`, or an i64 or bool constant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Operand {
    Value(String),
    I64(I64Const),
    Bool(BoolConst),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct I64Const {
    #[serde(with = "i64_text")]
    pub i64: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoolConst {
    pub bool: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ValueType {
    I64,
    Bool,
}

/// An i64 as a canonical decimal string (A-03): no `+`, no leading zeros, no `-0`; JSON numbers are rejected.
mod i64_text {
    use super::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &i64, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&v.to_string())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
        let text = String::deserialize(d)?;
        match text.parse::<i64>() {
            Ok(v) if v.to_string() == text => Ok(v),
            _ => Err(serde::de::Error::custom(format!(
                "not a canonical i64 decimal string: {text:?}"
            ))),
        }
    }
}
