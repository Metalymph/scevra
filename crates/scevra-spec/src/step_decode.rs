//! Strict decoding of ordered contract operations.

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{DeserializeOwned, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::argument::{Argument, ReadArgument};
use crate::contract::{CallStep, CheckStep, Step};
use crate::identity::{Identifier, PrimitiveId};
use crate::wire::{UniqueMap, read_fields};

fn decode_required<T, E>(raw: Option<&RawValue>, name: &'static str) -> Result<T, E>
where
    T: DeserializeOwned,
    E: serde::de::Error,
{
    let raw = raw.ok_or_else(|| E::missing_field(name))?;

    serde_json::from_str(raw.get()).map_err(E::custom)
}

/// The nested predicate record of a check step.
struct CheckBody {
    primitive: PrimitiveId,
    args: BTreeMap<Identifier, ReadArgument>,
}

struct CheckBodyVisitor;

impl<'de> Visitor<'de> for CheckBodyVisitor {
    type Value = CheckBody;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a check predicate object")
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let [primitive, args] = read_fields(map, &["primitive", "args"])?;

        let primitive = decode_required(primitive, "primitive")?;

        let args: UniqueMap<ReadArgument> = decode_required(args, "args")?;

        Ok(CheckBody {
            primitive,
            args: args.0,
        })
    }
}

impl<'de> Deserialize<'de> for CheckBody {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(CheckBodyVisitor)
    }
}

struct StepVisitor;

impl<'de> Visitor<'de> for StepVisitor {
    type Value = Step;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a primitive call or an ordered check")
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let [id, primitive, args, check] = read_fields(map, &["id", "primitive", "args", "check"])?;

        let id = decode_required(id, "id")?;

        match (primitive, args, check) {
            (Some(primitive), Some(args), None) => {
                let primitive = serde_json::from_str(primitive.get()).map_err(A::Error::custom)?;

                let args: UniqueMap<Argument> =
                    serde_json::from_str(args.get()).map_err(A::Error::custom)?;

                Ok(Step::Call(CallStep {
                    id,
                    primitive,
                    args: args.0,
                }))
            }

            (None, None, Some(check)) => {
                let body: CheckBody =
                    serde_json::from_str(check.get()).map_err(A::Error::custom)?;

                Ok(Step::Check(CheckStep {
                    id,
                    primitive: body.primitive,
                    args: body.args,
                }))
            }

            _ => Err(A::Error::custom(
                "expected exactly one complete step variant",
            )),
        }
    }
}

impl<'de> Deserialize<'de> for Step {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(StepVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::from_str;

    #[test]
    fn decodes_call_steps() {
        let step = from_str::<Step>(
            r#"{
                "id":"compute",
                "primitive":"int.add@1",
                "args":{
                    "right":{"literal":21},
                    "left":{"ref":"inputs.number"}
                }
            }"#,
        )
        .unwrap();

        let Step::Call(call) = step else {
            panic!("expected call step");
        };

        assert_eq!(call.id.as_str(), "compute");
        assert_eq!(call.primitive.name(), "int.add");
        assert_eq!(call.primitive.version(), 1);

        let names: Vec<_> = call.args.keys().map(Identifier::as_str).collect();

        assert_eq!(names, vec!["left", "right"]);

        assert!(matches!(
            call.args.get(&Identifier::new("left").unwrap()),
            Some(Argument::Ref(_)),
        ));

        assert!(matches!(
            call.args.get(&Identifier::new("right").unwrap()),
            Some(Argument::Literal(_)),
        ));
    }

    #[test]
    fn decodes_check_steps() {
        let step = from_str::<Step>(
            r#"{
                "check":{
                    "args":{
                        "left":{"ref":"steps.compute.result"},
                        "right":{"literal":42}
                    },
                    "primitive":"int.eq@1"
                },
                "id":"verify"
            }"#,
        )
        .unwrap();

        let Step::Check(check) = step else {
            panic!("expected check step");
        };

        assert_eq!(check.id.as_str(), "verify");
        assert_eq!(check.primitive.name(), "int.eq");
        assert_eq!(check.args.len(), 2);

        assert!(matches!(
            check.args.get(&Identifier::new("left").unwrap()),
            Some(ReadArgument::Ref(_)),
        ));
    }

    #[test]
    fn preserves_step_order() {
        let steps = from_str::<Vec<Step>>(
            r#"[
                {
                    "id":"z-first",
                    "primitive":"example.call@1",
                    "args":{}
                },
                {
                    "id":"a-second",
                    "check":{
                        "primitive":"example.check@1",
                        "args":{}
                    }
                }
            ]"#,
        )
        .unwrap();

        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0].id().as_str(), "z-first");
        assert_eq!(steps[1].id().as_str(), "a-second");

        assert!(steps[0].is_call());
        assert!(steps[1].is_check());

        assert!(from_str::<Vec<Step>>("[]").unwrap().is_empty());
    }

    #[test]
    fn rejects_invalid_step_records() {
        for json in [
            "{}",
            "null",
            "[]",
            "42",
            r#"{"id":"a"}"#,
            r#"{"primitive":"int.add@1","args":{}}"#,
            r#"{"id":"a","primitive":"int.add@1"}"#,
            r#"{"id":"a","args":{}}"#,
            r#"{"id":"a","primitive":null,"args":{}}"#,
            r#"{"id":"a","primitive":"int.add@1","args":null}"#,
            r#"{"id":"a","primitive":"int.add@1","args":[]}"#,
            r#"{"id":"A","primitive":"int.add@1","args":{}}"#,
            r#"{"id":"a","primitive":"int.add@0","args":{}}"#,
            r#"{"id":"a","primitive":"int.add@1","args":{},"extra":true}"#,
            r#"{"id":"a","primitive":"int.add@1","args":{},"check":null}"#,
            r#"{"id":"a","primitive":"int.add@1","args":{},"check":{"primitive":"int.eq@1","args":{}}}"#,
        ] {
            assert!(
                from_str::<Step>(json).is_err(),
                "unexpected valid step: {json}",
            );
        }
    }

    #[test]
    fn rejects_invalid_check_records() {
        for json in [
            r#"{"id":"verify","check":null}"#,
            r#"{"id":"verify","check":[]}"#,
            r#"{"id":"verify","check":{}}"#,
            r#"{"id":"verify","check":{"primitive":"int.eq@1"}}"#,
            r#"{"id":"verify","check":{"args":{}}}"#,
            r#"{"id":"verify","check":{"primitive":"int.eq@1","args":[]}}"#,
            r#"{"id":"verify","check":{"primitive":"int.eq@1","args":null}}"#,
            r#"{"id":"verify","check":{"primitive":"int.eq@1","args":{},"extra":true}}"#,
            r#"{"id":"verify","check":{"primitive":"int.eq@1","args":{"target":{"inout":"inputs.source"}}}}"#,
        ] {
            assert!(
                from_str::<Step>(json).is_err(),
                "unexpected valid check: {json}",
            );
        }
    }

    #[test]
    fn rejects_duplicate_step_fields() {
        for json in [
            r#"{"id":"a","id":"b","primitive":"int.add@1","args":{}}"#,
            r#"{"id":"a","\u0069d":"b","primitive":"int.add@1","args":{}}"#,
            r#"{"id":"a","primitive":"int.add@1","primitive":"int.eq@1","args":{}}"#,
            r#"{"id":"a","primitive":"int.add@1","args":{},"args":{}}"#,
            r#"{"id":"a","check":{"primitive":"int.eq@1","args":{},"args":{}}}"#,
            r#"{"id":"a","check":{"primitive":"int.eq@1","args":{},"\u0061rgs":{}}}"#,
            r#"{"id":"a","check":{},"check":{}}"#,
        ] {
            assert!(
                from_str::<Step>(json).is_err(),
                "unexpected duplicate field acceptance: {json}",
            );
        }
    }

    #[test]
    fn rejects_duplicate_argument_names() {
        for json in [
            r#"{"left":{"literal":10},"left":{"literal":20}}"#,
            r#"{"left":{"literal":10},"\u006ceft":{"literal":20}}"#,
            r#"{"\u006ceft":{"literal":10},"left":{"literal":20}}"#,
        ] {
            let call = format!(r#"{{"id":"a","primitive":"int.add@1","args":{json}}}"#);

            let check = format!(r#"{{"id":"a","check":{{"primitive":"int.eq@1","args":{json}}}}}"#);

            assert!(from_str::<Step>(&call).is_err());
            assert!(from_str::<Step>(&check).is_err());
        }
    }

    #[test]
    fn validates_argument_identifiers_and_shapes() {
        for args in [
            r#"{"Left":{"literal":10}}"#,
            r#"{"1left":{"literal":10}}"#,
            r#"{"left.value":{"literal":10}}"#,
            r#"{"":{"literal":10}}"#,
            r#"{"left":null}"#,
            r#"{"left":42}"#,
            r#"{"left":[]}"#,
            r#"{"left":{"literal":42,"type":null}}"#,
        ] {
            let json = format!(r#"{{"id":"a","primitive":"int.add@1","args":{args}}}"#);

            assert!(
                from_str::<Step>(&json).is_err(),
                "unexpected valid arguments: {args}",
            );
        }
    }
}
