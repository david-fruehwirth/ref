//! Project-defined metadata. Storage types stay independent of the current
//! declarations so a schema change never coerces or hides an existing value.
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_yaml::Value;
use std::{collections::BTreeMap, fmt};

pub type Properties = BTreeMap<String, Scalar>;
pub type Fields = BTreeMap<String, Field>;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Scalar {
    String(String),
    Integer(i64),
    Boolean(bool),
}

impl fmt::Display for Scalar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(s) => f.write_str(s),
            Self::Integer(n) => n.fmt(f),
            Self::Boolean(b) => b.fmt(f),
        }
    }
}

impl Scalar {
    fn from_yaml(value: Value) -> Result<Self> {
        match value {
            Value::String(s) => Ok(Self::String(s)),
            Value::Bool(b) => Ok(Self::Boolean(b)),
            Value::Number(n) => n
                .as_i64()
                .map(Self::Integer)
                .context("expected a signed 64-bit integer"),
            _ => bail!("expected a string, signed 64-bit integer or boolean"),
        }
    }

    fn kind(&self) -> Kind {
        match self {
            Self::String(_) => Kind::String,
            Self::Integer(_) => Kind::Integer,
            Self::Boolean(_) => Kind::Boolean,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    String,
    Integer,
    Boolean,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Integer => "integer",
            Self::Boolean => "boolean",
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Field {
    #[serde(rename = "type")]
    kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "enum", skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<Scalar>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum: Option<i64>,
}

impl Field {
    pub fn type_name(&self) -> &'static str {
        self.kind.name()
    }

    fn from_yaml(value: Value) -> Result<Self> {
        let Value::Mapping(mut map) = value else {
            bail!("expected a field definition map");
        };
        let kind = match map.remove("type") {
            Some(Value::String(s)) if s == "string" => Kind::String,
            Some(Value::String(s)) if s == "integer" => Kind::Integer,
            Some(Value::String(s)) if s == "boolean" => Kind::Boolean,
            _ => bail!("expected type string, integer or boolean"),
        };
        let mut field = Self {
            kind,
            description: None,
            choices: None,
            minimum: None,
            maximum: None,
        };
        for (key, value) in map {
            let Value::String(key) = key else {
                bail!("expected a string field keyword, got {key:?}");
            };
            match key.as_str() {
                "description" => {
                    let Value::String(description) = value else {
                        bail!("expected a string description");
                    };
                    field.description = Some(description);
                }
                "enum" => {
                    let Value::Sequence(items) = value else {
                        bail!("expected a nonempty enum list");
                    };
                    ensure!(!items.is_empty(), "expected a nonempty enum list");
                    let mut choices = Vec::new();
                    for item in items {
                        let choice = Scalar::from_yaml(item).context("invalid enum value")?;
                        ensure!(
                            !choices.contains(&choice),
                            "duplicate enum value {choice:?}"
                        );
                        choices.push(choice);
                    }
                    field.choices = Some(choices);
                }
                bound @ ("minimum" | "maximum") => {
                    ensure!(kind == Kind::Integer, "{bound} requires type integer");
                    let Value::Number(value) = value else {
                        bail!("expected integer {bound}");
                    };
                    let n = value
                        .as_i64()
                        .with_context(|| format!("expected integer {bound}"))?;
                    if bound == "minimum" {
                        field.minimum = Some(n);
                    } else {
                        field.maximum = Some(n);
                    }
                }
                _ => bail!("unsupported field keyword {key:?}"),
            }
        }
        if let (Some(min), Some(max)) = (field.minimum, field.maximum) {
            ensure!(min <= max, "minimum must not exceed maximum");
        }
        if let Some(choices) = &field.choices {
            for choice in choices {
                field
                    .validate(choice)
                    .with_context(|| format!("invalid enum value {choice:?}"))?;
            }
        }
        Ok(field)
    }

    pub fn validate(&self, value: &Scalar) -> Result<()> {
        ensure!(value.kind() == self.kind, "expected {}", self.type_name());
        if let Scalar::Integer(n) = value {
            if let Some(min) = self.minimum {
                ensure!(*n >= min, "expected a minimum of {min}");
            }
            if let Some(max) = self.maximum {
                ensure!(*n <= max, "expected a maximum of {max}");
            }
        }
        if let Some(choices) = &self.choices {
            ensure!(
                choices.contains(value),
                "expected one of {}",
                serde_json::to_string(choices)?
            );
        }
        Ok(())
    }

    fn parse(&self, input: &str) -> Result<Scalar> {
        let value = match self.kind {
            Kind::String => Scalar::String(input.to_owned()),
            Kind::Integer => Scalar::Integer(
                input
                    .parse()
                    .context("expected a signed 64-bit decimal integer")?,
            ),
            Kind::Boolean => Scalar::Boolean(input.parse().context("expected true or false")?),
        };
        self.validate(&value)?;
        Ok(value)
    }
}

pub fn validate_key(key: &str) -> Result<()> {
    ensure!(
        key.starts_with(|c: char| c.is_ascii_lowercase())
            && key.split('-').all(|part| !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())),
        "invalid custom property key `{key}`, expected [a-z][a-z0-9]*(?:-[a-z0-9]+)*"
    );
    ensure!(
        !matches!(
            key,
            "type"
                | "title"
                | "authors"
                | "year"
                | "date"
                | "container-title"
                | "publisher"
                | "volume"
                | "issue"
                | "pages"
                | "doi"
                | "url"
                | "urldate"
                | "tags"
                | "notes"
                | "added-at"
                | "pdf-filename"
                | "pdf-sha256"
                | "custom"
                | "citation-key"
        ),
        "reserved custom property key `{key}`"
    );
    Ok(())
}

pub fn parse_input(fields: &Fields, key: &str, input: &str, lenient: bool) -> Result<Scalar> {
    validate_key(key)?;
    match fields.get(key) {
        Some(field) => field
            .parse(input)
            .with_context(|| format!("invalid custom property `{key}`")),
        None if lenient => Ok(Scalar::String(input.to_owned())),
        None => {
            bail!("undeclared property `{key}`, declare it in .ref/config.yaml or use --lenient")
        }
    }
}

pub(crate) fn properties(value: Option<Value>) -> Result<Properties> {
    parse_map("custom", value, Scalar::from_yaml)
}

pub(crate) fn fields(value: Option<Value>) -> Result<Fields> {
    parse_map("custom_fields", value, Field::from_yaml)
}

fn parse_map<T>(
    name: &str,
    value: Option<Value>,
    parse: fn(Value) -> Result<T>,
) -> Result<BTreeMap<String, T>> {
    let Some(value) = value else {
        return Ok(BTreeMap::new());
    };
    let Value::Mapping(map) = value else {
        bail!("expected {name} to be a map");
    };
    let mut result = BTreeMap::new();
    for (key, value) in map {
        let Value::String(key) = key else {
            bail!("expected a string key in {name}, got {key:?}");
        };
        validate_key(&key)?;
        result.insert(
            key.clone(),
            parse(value).with_context(|| format!("{name}.{key}"))?,
        );
    }
    Ok(result)
}
