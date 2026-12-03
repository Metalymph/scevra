//! Typed primitive argument access modes.

use crate::reference::ValueReference;
use crate::value::Value;

/// An argument supplied to a primitive call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Argument {
    /// A directly supplied value.
    Literal(Value),
    /// A shared immutable reference.
    Ref(ValueReference),
    /// An exclusive mutable reference.
    InOut(ValueReference),
}

/// A read-only argument supplied to a check predicate.
///
/// Exclusive mutable access is intentionally not representable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadArgument {
    /// A directly supplied value.
    Literal(Value),
    /// A shared immutable reference.
    Ref(ValueReference),
}
