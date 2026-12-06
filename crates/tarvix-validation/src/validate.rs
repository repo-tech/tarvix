//! Node-by-node validation logic.

use serde_json::Value;
use tarvix_core::TarvixResult;
use tarvix_schema::SchemaNode;

use super::{ValidationError, ValidationOutput, Validator};

impl Validator {
    fn validate_null(value: &Value, path: &str, errors: &mut Vec<ValidationError>) -> Value {
        if value.is_null() {
            value.clone()
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: "expected null".to_string(),
            });
            Value::Null
        }
    }

    fn validate_bool(value: &Value, path: &str, errors: &mut Vec<ValidationError>) -> Value {
        if value.is_boolean() {
            value.clone()
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: "expected boolean".to_string(),
            });
            Value::Bool(false)
        }
    }

    pub(crate) fn validate_integer(
        value: &Value,
        path: &str,
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        if value.is_i64() || value.is_u64() {
            value.clone()
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: "expected integer".to_string(),
            });
            Value::from(0i64)
        }
    }

    pub(crate) fn validate_float(
        value: &Value,
        path: &str,
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        if value.is_number() {
            value.clone()
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: "expected number".to_string(),
            });
            Value::from(0.0f64)
        }
    }

    pub(crate) fn validate_string(
        value: &Value,
        path: &str,
        c: &tarvix_schema::StringConstraints,
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        if let Some(s) = value.as_str() {
            if let Some(min) = c.min_length {
                if s.len() < min {
                    errors.push(ValidationError {
                        path: path.to_string(),
                        message: format!("string too short (min {})", min),
                    });
                }
            }
            if let Some(max) = c.max_length {
                if s.len() > max {
                    errors.push(ValidationError {
                        path: path.to_string(),
                        message: format!("string too long (max {})", max),
                    });
                }
            }
            Value::String(s.to_string())
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: "expected string".to_string(),
            });
            Value::String(String::new())
        }
    }

    pub(crate) fn validate_node(
        node: &SchemaNode,
        value: &Value,
        path: &str,
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        match node {
            SchemaNode::Any => value.clone(),
            SchemaNode::Null => Self::validate_null(value, path, errors),
            SchemaNode::Bool => Self::validate_bool(value, path, errors),
            SchemaNode::Integer => Self::validate_integer(value, path, errors),
            SchemaNode::Float => Self::validate_float(value, path, errors),
            SchemaNode::String(c) => Self::validate_string(value, path, c, errors),
            SchemaNode::List(inner) => Self::validate_list(inner, value, path, errors),
            SchemaNode::Dict(inner) => Self::validate_dict(inner, value, path, errors),
            SchemaNode::Optional(inner) => Self::validate_optional(inner, value, path, errors),
            SchemaNode::Union(options) => Self::validate_union(options, value, path, errors),
            SchemaNode::Enum(allowed) => Self::validate_enum(value, path, allowed, errors),
            SchemaNode::Literal(values) => Self::validate_literal(value, path, values, errors),
            SchemaNode::Object(fields) => Self::validate_object(fields, value, path, errors),
        }
    }

    fn validate_list(
        inner: &SchemaNode,
        value: &Value,
        path: &str,
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        if let Some(arr) = value.as_array() {
            let mut result = Vec::new();
            for (i, item) in arr.iter().enumerate() {
                let item_path = format!("{}[{}]", path, i);
                result.push(Self::validate_node(inner, item, &item_path, errors));
            }
            Value::Array(result)
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: "expected array".to_string(),
            });
            Value::Array(Vec::new())
        }
    }

    fn validate_dict(
        inner: &SchemaNode,
        value: &Value,
        path: &str,
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        if let Some(obj) = value.as_object() {
            let mut result = serde_json::Map::new();
            for (k, v) in obj.iter() {
                let item_path = format!("{}.{}", path, k);
                result.insert(k.clone(), Self::validate_node(inner, v, &item_path, errors));
            }
            Value::Object(result)
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: "expected object".to_string(),
            });
            Value::Object(serde_json::Map::new())
        }
    }

    pub(crate) fn validate_optional(
        inner: &SchemaNode,
        value: &Value,
        path: &str,
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        if value.is_null() {
            Value::Null
        } else {
            Self::validate_node(inner, value, path, errors)
        }
    }

    pub(crate) fn validate_union(
        options: &[SchemaNode],
        value: &Value,
        path: &str,
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        let mut best = None;
        let mut best_err_count = usize::MAX;
        for option in options {
            let mut local_errors = Vec::new();
            let v = Self::validate_node(option, value, path, &mut local_errors);
            if local_errors.len() < best_err_count {
                best_err_count = local_errors.len();
                best = Some((v, local_errors));
            }
        }
        if let Some((v, local_errors)) = best {
            errors.extend(local_errors);
            v
        } else {
            value.clone()
        }
    }

    fn validate_enum(
        value: &Value,
        path: &str,
        allowed: &[String],
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        if let Some(s) = value.as_str() {
            if allowed.contains(&s.to_string()) {
                value.clone()
            } else {
                errors.push(ValidationError {
                    path: path.to_string(),
                    message: format!("expected one of {:?}", allowed),
                });
                Value::String(String::new())
            }
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: "expected string for enum".to_string(),
            });
            Value::String(String::new())
        }
    }

    fn validate_literal(
        value: &Value,
        path: &str,
        values: &[serde_json::Value],
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        if values.contains(value) {
            value.clone()
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: format!("expected one of {:?}", values),
            });
            Value::Null
        }
    }

    fn validate_object(
        fields: &indexmap::IndexMap<String, SchemaNode>,
        value: &Value,
        path: &str,
        errors: &mut Vec<ValidationError>,
    ) -> Value {
        if let Some(obj) = value.as_object() {
            let mut result = serde_json::Map::new();
            for (field_name, field_schema) in fields.iter() {
                let field_path = format!("{}.{}", path, field_name);
                if let Some(field_value) = obj.get(field_name) {
                    result.insert(
                        field_name.clone(),
                        Self::validate_node(field_schema, field_value, &field_path, errors),
                    );
                }
            }
            Value::Object(result)
        } else {
            errors.push(ValidationError {
                path: path.to_string(),
                message: "expected object".to_string(),
            });
            Value::Object(serde_json::Map::new())
        }
    }
}

/// Validate JSON bytes against a schema. Returns the validated value or errors.
pub fn validate_json(
    schema: &tarvix_schema::Schema,
    json: &[u8],
) -> TarvixResult<ValidationOutput> {
    let value: Value = serde_json::from_slice(json)
        .map_err(|e| tarvix_core::TarvixError::Validation(e.to_string()))?;
    Ok(Validator::validate(schema, &value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tarvix_schema::{Schema, SchemaNode, StringConstraints};

    fn make_string_schema(min: Option<usize>, max: Option<usize>) -> Schema {
        Schema {
            id: Default::default(),
            root: SchemaNode::String(StringConstraints {
                min_length: min,
                max_length: max,
                pattern: None,
                format: None,
            }),
        }
    }

    #[test]
    fn test_validate_string_within_constraints() {
        let schema = make_string_schema(Some(1), Some(10));
        let value = serde_json::json!("hello");
        let output = Validator::validate(&schema, &value);
        assert!(output.errors.is_empty());
        assert_eq!(output.value, serde_json::Value::String("hello".to_string()));
    }

    #[test]
    fn test_validate_string_too_short() {
        let schema = make_string_schema(Some(5), None);
        let value = serde_json::json!("hi");
        let output = Validator::validate(&schema, &value);
        assert!(!output.errors.is_empty());
        assert_eq!(output.errors[0].path, "$");
        assert!(output.errors[0].message.contains("too short"));
    }

    #[test]
    fn test_validate_string_too_long() {
        let schema = make_string_schema(None, Some(3));
        let value = serde_json::json!("hello");
        let output = Validator::validate(&schema, &value);
        assert!(!output.errors.is_empty());
        assert!(output.errors[0].message.contains("too long"));
    }

    #[test]
    fn test_validate_integer() {
        let schema = Schema {
            id: Default::default(),
            root: SchemaNode::Integer,
        };
        let value = serde_json::json!(42);
        let output = Validator::validate(&schema, &value);
        assert!(output.errors.is_empty());
    }

    #[test]
    fn test_validate_integer_wrong_type() {
        let schema = Schema {
            id: Default::default(),
            root: SchemaNode::Integer,
        };
        let value = serde_json::json!("not an integer");
        let output = Validator::validate(&schema, &value);
        assert!(!output.errors.is_empty());
    }

    #[test]
    fn test_validate_optional_null() {
        let inner = SchemaNode::String(StringConstraints {
            min_length: None,
            max_length: None,
            pattern: None,
            format: None,
        });
        let schema = Schema {
            id: Default::default(),
            root: SchemaNode::Optional(Box::new(inner)),
        };
        let value = serde_json::Value::Null;
        let output = Validator::validate(&schema, &value);
        assert!(output.errors.is_empty());
    }

    #[test]
    fn test_validate_list() {
        let schema = Schema {
            id: Default::default(),
            root: SchemaNode::List(Box::new(SchemaNode::Integer)),
        };
        let value = serde_json::json!([1, 2, 3]);
        let output = Validator::validate(&schema, &value);
        assert!(output.errors.is_empty());
    }

    #[test]
    fn test_validate_object() {
        use indexmap::IndexMap;
        let mut fields = IndexMap::new();
        fields.insert(
            "name".to_string(),
            SchemaNode::String(StringConstraints {
                min_length: None,
                max_length: None,
                pattern: None,
                format: None,
            }),
        );
        fields.insert("age".to_string(), SchemaNode::Integer);
        let schema = Schema {
            id: Default::default(),
            root: SchemaNode::Object(fields),
        };
        let value = serde_json::json!({"name": "Alice", "age": 30});
        let output = Validator::validate(&schema, &value);
        assert!(output.errors.is_empty());
    }
}
