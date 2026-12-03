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
