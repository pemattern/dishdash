use lib::Payload;
use serde::Serialize;

pub mod ingredient;
pub mod recipe;
pub mod recipe_ingredient;
pub mod unit;
pub mod user;

#[derive(Serialize)]
#[serde(transparent)]
pub struct Many<P>
where
    P: Payload,
{
    inner: Vec<P>,
}

impl<T, P> From<Vec<T>> for Many<P>
where
    P: From<T> + Payload,
{
    fn from(items: Vec<T>) -> Self {
        Self {
            inner: items.into_iter().map(P::from).collect(),
        }
    }
}

pub fn deserialize_optional_nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    serde::Deserialize::deserialize(deserializer).map(Some)
}

pub fn deserialize_optional_non_nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use lib::Payload;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq, Payload)]
    #[allow(dead_code)]
    struct MockPayload {
        name: Option<String>,
        age: u32,
    }

    #[test]
    fn test_patch_omitted_fields() {
        let patch: UpdateMockRequest = serde_json::from_str("{}").unwrap();

        assert_eq!(patch.name, None);
        assert_eq!(patch.age, None);
    }

    #[test]
    fn test_patch_set_fields() {
        let patch: UpdateMockRequest =
            serde_json::from_str(r#"{"name": "Alice", "age": 30}"#).unwrap();

        assert_eq!(patch.name, Some(Some("Alice".to_string())));
        assert_eq!(patch.age, Some(30));
    }

    #[test]
    fn test_patch_mixed_fields() {
        let patch: UpdateMockRequest =
            serde_json::from_str(r#"{"name": null, "age": 30}"#).unwrap();

        assert_eq!(patch.name, Some(None));
        assert_eq!(patch.age, Some(30));
    }

    #[test]
    fn test_forbidden_nullable() {
        let result: Result<UpdateMockRequest, _> =
            serde_json::from_str(r#"{"name": null, "age": null}"#);
        assert!(result.is_err());
    }
}
