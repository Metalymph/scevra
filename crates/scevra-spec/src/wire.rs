//! Shared strict JSON decoding utilities.

use std::collections::{BTreeMap, btree_map::Entry};
use std::fmt;
use std::marker::PhantomData;

use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::identity::Identifier;

/// Reads a closed JSON record without constructing a JSON DOM.
///
/// Duplicate keys are detected after JSON string decoding.
/// Missing fields remain distinct from explicit null values.
pub(crate) fn read_fields<'de, A, const N: usize>(
    mut map: A,
    names: &'static [&'static str; N],
) -> Result<[Option<&'de RawValue>; N], A::Error>
where
    A: MapAccess<'de>,
{
    let mut fields = [None; N];

    while let Some(key) = map.next_key::<String>()? {
        let index = names
            .iter()
            .position(|name| *name == key.as_str())
            .ok_or_else(|| A::Error::unknown_field(&key, names))?;

        if fields[index].is_some() {
            return Err(A::Error::duplicate_field(names[index]));
        }

        fields[index] = Some(map.next_value()?);
    }

    Ok(fields)
}

/// A JSON object with validated, unique identifier keys.
///
/// The wrapper exists only at the decoding boundary.
/// The Specification Tree stores the underlying BTreeMap.
pub(crate) struct UniqueMap<T>(pub(crate) BTreeMap<Identifier, T>);

struct UniqueMapVisitor<T>(PhantomData<T>);

impl<'de, T> Visitor<'de> for UniqueMapVisitor<T>
where
    T: Deserialize<'de>,
{
    type Value = UniqueMap<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object with unique identifier keys")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut values = BTreeMap::new();

        while let Some(key) = map.next_key::<Identifier>()? {
            match values.entry(key) {
                Entry::Vacant(entry) => {
                    let value = map.next_value()?;
                    entry.insert(value);
                }

                Entry::Occupied(entry) => {
                    return Err(A::Error::custom(format_args!(
                        "duplicate identifier: {}",
                        entry.key().as_str(),
                    )));
                }
            }
        }

        Ok(UniqueMap(values))
    }
}

impl<'de, T> Deserialize<'de> for UniqueMap<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(UniqueMapVisitor::<T>(PhantomData))
    }
}

/// Decodes a required JSON field using its validated wire type.
///
/// Missing fields and incompatible representations are rejected.
pub(crate) fn decode_required<T, E>(raw: Option<&RawValue>, name: &'static str) -> Result<T, E>
where
    T: serde::de::DeserializeOwned,
    E: serde::de::Error,
{
    let raw = raw.ok_or_else(|| E::missing_field(name))?;

    serde_json::from_str(raw.get()).map_err(E::custom)
}
