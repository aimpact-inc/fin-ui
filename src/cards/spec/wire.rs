use std::collections::BTreeMap;

use nsh_core::element::{JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes};

/// An object whose keys are declared by the snapshot data.
#[derive(Debug, Clone, PartialEq)]
pub struct Record<T>(
    /// Own enumerable string keys and their values.
    pub BTreeMap<String, T>,
);

impl<T> Default for Record<T> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<T: JsValue> JsValue for Record<T> {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("Record<string, {}>", T::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != JsKind::Object {
            return Err(value.expected("an object"));
        }
        let mut entries = BTreeMap::new();
        for key in value.keys()? {
            let member = value.field(&key)?;
            let entry =
                T::from_js(member.get()).map_err(|error| PropError(format!("`{key}`: {error}")))?;
            entries.insert(key, entry);
        }
        Ok(Self(entries))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(host, host.new_object()?);
        for (key, entry) in &self.0 {
            host.set_field(object.get().raw(), key, entry.to_js(host)?.into_raw())?;
        }
        Ok(object)
    }
}
