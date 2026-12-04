//! Validated, lossless JSON contract serialization.

use std::collections::BTreeMap;
use std::fmt;
use std::io::Write;

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::argument::ReadArgument;
use crate::contract::{Contract, Step};
use crate::identity::{Identifier, PrimitiveId};
use crate::reference::ValueReference;
use crate::validation::StructuralError;

/// Failure encountered while serializing a contract.
#[derive(Debug)]
pub enum ContractEncodeError {
    /// The contract violates a structural invariant.
    Structural(StructuralError),

    /// JSON serialization or writer failure.
    Json(serde_json::Error),
}

impl fmt::Display for ContractEncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Structural(error) => {
                write!(f, "invalid contract structure: {error}")
            }

            Self::Json(error) => {
                write!(f, "contract serialization failed: {error}")
            }
        }
    }
}

impl std::error::Error for ContractEncodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Structural(error) => Some(error),
            Self::Json(error) => Some(error),
        }
    }
}

impl From<serde_json::Error> for ContractEncodeError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// Borrowed wire representation of a check predicate.
#[derive(Serialize)]
struct CheckWire<'a> {
    primitive: &'a PrimitiveId,
    args: &'a BTreeMap<Identifier, ReadArgument>,
}

/// Borrowed wire representation of an ordered operation.
struct StepWire<'a>(&'a Step);

impl Serialize for StepWire<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.0 {
            Step::Call(call) => {
                let mut map = serializer.serialize_map(Some(3))?;

                map.serialize_entry("id", &call.id)?;
                map.serialize_entry("primitive", &call.primitive)?;
                map.serialize_entry("args", &call.args)?;

                map.end()
            }

            Step::Check(check) => {
                let mut map = serializer.serialize_map(Some(2))?;

                map.serialize_entry("id", &check.id)?;

                map.serialize_entry(
                    "check",
                    &CheckWire {
                        primitive: &check.primitive,
                        args: &check.args,
                    },
                )?;

                map.end()
            }
        }
    }
}

/// Serializes steps in their original declaration order.
struct StepsWire<'a>(&'a [Step]);

impl Serialize for StepsWire<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.0.iter().map(StepWire))
    }
}

/// Output references use the contract reference record grammar.
#[derive(Serialize)]
struct OutputWire<'a> {
    #[serde(rename = "ref")]
    reference: &'a ValueReference,
}

/// Serializes output references without constructing a new map.
struct OutputsWire<'a>(&'a BTreeMap<Identifier, ValueReference>);

impl Serialize for OutputsWire<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;

        for (id, reference) in self.0 {
            map.serialize_entry(id, &OutputWire { reference })?;
        }

        map.end()
    }
}

/// Private serialization boundary for validated contracts.
struct ContractWire<'a>(&'a Contract);

impl Serialize for ContractWire<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let contract = self.0;

        let count = 6
            + usize::from(contract.permissions.is_some())
            + usize::from(contract.resources.is_some());

        let mut map = serializer.serialize_map(Some(count))?;

        map.serialize_entry("format", "scevra")?;
        map.serialize_entry("version", &contract.version)?;
        map.serialize_entry("id", &contract.id)?;

        if let Some(permissions) = &contract.permissions {
            map.serialize_entry("permissions", permissions)?;
        }

        if let Some(resources) = &contract.resources {
            map.serialize_entry("resources", resources)?;
        }

        map.serialize_entry("inputs", &contract.inputs)?;

        map.serialize_entry("steps", &StepsWire(&contract.steps))?;

        map.serialize_entry("outputs", &OutputsWire(&contract.outputs))?;

        map.end()
    }
}

impl Contract {
    /// Serializes a structurally valid contract as compact JSON.
    ///
    /// Map ordering is deterministic. Step order and floating-point
    /// lexemes are preserved.
    ///
    /// This operation does not establish semantic validity.
    ///
    /// # Errors
    ///
    /// Returns an error if structural validation or serialization
    /// fails.
    pub fn to_json(&self) -> Result<String, ContractEncodeError> {
        self.validate_structure()
            .map_err(ContractEncodeError::Structural)?;

        Ok(serde_json::to_string(&ContractWire(self))?)
    }

    /// Serializes a structurally valid contract as formatted JSON.
    ///
    /// The result preserves the same typed representation as
    /// compact serialization.
    ///
    /// # Errors
    ///
    /// Returns an error if structural validation or serialization
    /// fails.
    pub fn to_json_pretty(&self) -> Result<String, ContractEncodeError> {
        self.validate_structure()
            .map_err(ContractEncodeError::Structural)?;

        Ok(serde_json::to_string_pretty(&ContractWire(self))?)
    }

    /// Writes compact JSON directly to a caller-provided writer.
    ///
    /// Structural validation completes before any bytes are written.
    /// The complete JSON document is not buffered in a String.
    ///
    /// The writer is not flushed by this operation. The caller
    /// controls buffering, output limits and publication.
    ///
    /// # Errors
    ///
    /// Returns an error if validation, serialization or writing
    /// fails. Writer or serialization failures may leave partial
    /// JSON output in the destination.
    pub fn write_json<W: Write>(&self, writer: W) -> Result<(), ContractEncodeError> {
        self.validate_structure()
            .map_err(ContractEncodeError::Structural)?;

        serde_json::to_writer(writer, &ContractWire(self))?;

        Ok(())
    }
}
