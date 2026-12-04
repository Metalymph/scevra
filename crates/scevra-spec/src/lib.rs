#![doc = include_str!("api.md")]

//! Scevra specification library.

pub mod identity;

pub mod types;

pub mod numeric;

pub mod argument;
pub mod contract;
pub mod reference;
pub mod value;

pub use argument::{Argument, ReadArgument};
pub use contract::{CallStep, CheckStep, Contract, Step};
pub use identity::{
    ContractVersion, Identifier, IdentifierError, PrimitiveId, PrimitiveIdError, UnsupportedVersion,
};
pub use numeric::{FloatLiteral, FloatLiteralError, NumericValue};
pub use reference::{ReferenceError, ValueReference};
pub use types::{ScalarType, ValueType};
pub use value::{ArrayValue, ScalarValue, Value};

pub mod policy;
pub use numeric::NumericDecodeError;
pub use policy::{PermissionRequirements, ResourceRequirements};

mod value_decode;

mod argument_decode;

mod step_decode;
mod wire;

mod policy_decode;

mod contract_decode;
pub use contract_decode::{ContractDecodeError, DecodeLimits};

mod validation;
pub use validation::{ReferenceProblem, ReferenceSite, StructuralError};

mod serialization;

mod contract_encode;
pub use contract_encode::ContractEncodeError;

mod diagnostics;
pub use diagnostics::SpecErrorCode;
