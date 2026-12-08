macro_rules! model {
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            $(
                $(#[$fmeta:meta])*
                $field:ident : $ty:ty
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
        #[serde(rename_all = "camelCase", default)]
        pub struct $name {
            $(
                $(#[$fmeta])*
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $field: Option<$ty>,
            )*
            /// Fields the service returned on this object that this crate does not model yet.
            #[serde(flatten, default, skip_serializing_if = "crate::models::map_is_empty")]
            pub extra: crate::models::Map,
        }
    };
}

macro_rules! response {
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            $(
                $(#[$fmeta:meta])*
                $field:ident : $ty:ty
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
        #[serde(rename_all = "camelCase", default)]
        pub struct $name {
            $(
                $(#[$fmeta])*
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $field: Option<$ty>,
            )*
            /// Fields the service returned on this object that this crate does not model yet.
            #[serde(flatten, default, skip_serializing_if = "crate::models::map_is_empty")]
            pub extra: crate::models::Map,
            /// JSON this value was decoded from when it was a top-level response.
            ///
            /// Nested copies leave this null. Unknown nested fields are still in [`Self::extra`],
            /// and the parent response's `raw()` holds the whole document.
            #[serde(skip)]
            raw: serde_json::Value,
        }

        impl $name {
            /// Borrow the JSON object captured for a top-level response.
            pub fn raw(&self) -> &serde_json::Value {
                &self.raw
            }
        }

        impl crate::models::AttachRaw for $name {
            fn attach_raw(&mut self, raw: serde_json::Value) {
                self.raw = raw;
            }
        }
    };
}
