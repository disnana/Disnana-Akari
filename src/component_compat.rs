use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use serde_json::Value;
use twilight_model::channel::Message;

pub(crate) struct MessageResponse(pub(crate) Message);

impl<'de> Deserialize<'de> for MessageResponse {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut message = Value::deserialize(deserializer)?;
        normalize_message(&mut message);
        serde_json::from_value(message)
            .map(Self)
            .map_err(serde::de::Error::custom)
    }
}

// Twilight 0.18 は未知の部品でも items を MediaGalleryItem として読み取る。
// 折りたたみ部分は Unknown(24) として残し、他の部品とメッセージを読めるようにする。
pub(crate) fn normalize_message(message: &mut Value) -> bool {
    let mut changed = false;
    if let Some(components) = message.get_mut("components").and_then(Value::as_array_mut) {
        changed |= normalize_components(components);
    }
    if let Some(reference) = message.get_mut("referenced_message") {
        changed |= normalize_message(reference);
    }
    if let Some(snapshots) = message
        .get_mut("message_snapshots")
        .and_then(Value::as_array_mut)
    {
        for snapshot in snapshots {
            if let Some(message) = snapshot.get_mut("message") {
                changed |= normalize_message(message);
            }
        }
    }
    changed
}

fn normalize_components(components: &mut [Value]) -> bool {
    let mut changed = false;
    for component in components.iter_mut().filter_map(Value::as_object_mut) {
        match component.get("type").and_then(Value::as_u64) {
            Some(24) => changed |= component.remove("items").is_some(),
            Some(17) => {
                if let Some(children) = component
                    .get_mut("components")
                    .and_then(Value::as_array_mut)
                {
                    changed |= normalize_components(children);
                }
            }
            _ => {}
        }
    }
    changed
}

pub(crate) fn decode_message<T: DeserializeOwned>(bytes: &[u8]) -> serde_json::Result<T> {
    serde_json::from_slice(bytes).or_else(|error| {
        let mut message = serde_json::from_slice(bytes)?;
        if normalize_message(&mut message) {
            serde_json::from_value(message)
        } else {
            Err(error)
        }
    })
}
