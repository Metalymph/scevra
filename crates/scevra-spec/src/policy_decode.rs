//! Strict decoding of contract policy requirements.

use std::fmt;

use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::policy::{PermissionRequirements, ResourceRequirements};
use crate::wire::read_fields;

struct PermissionVisitor;

impl<'de> Visitor<'de> for PermissionVisitor {
    type Value = PermissionRequirements;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an empty permissions object")
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let [] = read_fields(map, &[])?;

        Ok(PermissionRequirements {})
    }
}

impl<'de> Deserialize<'de> for PermissionRequirements {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(PermissionVisitor)
    }
}

struct ResourceVisitor;

impl<'de> Visitor<'de> for ResourceVisitor {
    type Value = ResourceRequirements;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a resource requirements object")
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let [parallelism] = read_fields(map, &["parallelism"])?;

        let parallelism = parallelism
            .map(|raw| serde_json::from_str::<bool>(raw.get()))
            .transpose()
            .map_err(A::Error::custom)?;

        Ok(ResourceRequirements { parallelism })
    }
}

impl<'de> Deserialize<'de> for ResourceRequirements {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(ResourceVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::from_str;

    #[test]
    fn accepts_empty_permission_requirements() {
        assert_eq!(
            from_str::<PermissionRequirements>("{}").unwrap(),
            PermissionRequirements {},
        );
    }

    #[test]
    fn rejects_unsupported_permission_requirements() {
        for json in [
            "null",
            "[]",
            "true",
            "42",
            r#""permissions""#,
            r#"{"allow_fs":true}"#,
            r#"{"allow_net":false}"#,
            r#"{"allow_io":true}"#,
            r#"{"allow_exec":true}"#,
            r#"{"allow_env":false}"#,
            r#"{"allow_clock":false}"#,
            r#"{"allow_random":false}"#,
            r#"{"extra":null}"#,
        ] {
            assert!(
                from_str::<PermissionRequirements>(json).is_err(),
                "unexpected accepted permissions: {json}",
            );
        }
    }

    #[test]
    fn decodes_parallelism_requirements() {
        for (json, expected) in [
            ("{}", None),
            (r#"{"parallelism":true}"#, Some(true)),
            (r#"{"parallelism":false}"#, Some(false)),
            (r#"{"\u0070arallelism":true}"#, Some(true)),
        ] {
            assert_eq!(
                from_str::<ResourceRequirements>(json).unwrap().parallelism,
                expected,
            );
        }
    }

    #[test]
    fn rejects_invalid_resource_requirements() {
        for json in [
            "null",
            "[]",
            "[true]",
            "true",
            "42",
            r#"{"parallelism":null}"#,
            r#"{"parallelism":0}"#,
            r#"{"parallelism":1}"#,
            r#"{"parallelism":"true"}"#,
            r#"{"parallelism":[]}"#,
            r#"{"parallelism":{}}"#,
            r#"{"memory_bytes":1024}"#,
            r#"{"execution_ms":1000}"#,
            r#"{"parallelism":true,"extra":false}"#,
        ] {
            assert!(
                from_str::<ResourceRequirements>(json).is_err(),
                "unexpected accepted resources: {json}",
            );
        }
    }

    #[test]
    fn rejects_duplicate_resource_fields() {
        for json in [
            r#"{"parallelism":true,"parallelism":false}"#,
            r#"{"parallelism":true,"parallelism":true}"#,
            r#"{"parallelism":true,"\u0070arallelism":false}"#,
            r#"{"\u0070arallelism":false,"parallelism":true}"#,
        ] {
            assert!(
                from_str::<ResourceRequirements>(json).is_err(),
                "unexpected duplicate acceptance: {json}",
            );
        }
    }
}
