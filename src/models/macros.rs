macro_rules! wire_name {
    (#[serde(rename = $name:literal)] $($rest:tt)*) => {
        Some($name)
    };
    (#[$($attr:tt)*] $($rest:tt)*) => {
        wire_name!($($rest)*)
    };
    () => {
        None::<&str>
    };
}

macro_rules! model {
    ($(#[$smeta:meta])* pub struct $name:ident { $($body:tt)* }) => {
        parse_fields! {
            model
            $name
            [$(#[$smeta])*]
            fields {}
            body [$($body)*]
        }
    };
}

macro_rules! response {
    ($(#[$smeta:meta])* pub struct $name:ident { $($body:tt)* }) => {
        parse_fields! {
            response
            $name
            [$(#[$smeta])*]
            fields {}
            body [$($body)*]
        }
    };
}

macro_rules! parse_fields {
    (
        $kind:ident $name:ident [$($smeta:tt)*]
        fields { $($fields:tt)* }
        body [#[$($attr:tt)*] $($rest:tt)*]
    ) => {
        parse_fields! {
            $kind $name [$($smeta)*]
            fields { $($fields)* }
            pending [#[$($attr)*]]
            body [$($rest)*]
        }
    };
    (
        $kind:ident $name:ident [$($smeta:tt)*]
        fields { $($fields:tt)* }
        pending [$($pending:tt)*]
        body [#[$($attr:tt)*] $($rest:tt)*]
    ) => {
        parse_fields! {
            $kind $name [$($smeta)*]
            fields { $($fields)* }
            pending [$($pending)* #[$($attr)*]]
            body [$($rest)*]
        }
    };
    (
        $kind:ident $name:ident [$($smeta:tt)*]
        fields { $($fields:tt)* }
        body [$field:ident : $ty:ty, $($rest:tt)*]
    ) => {
        parse_fields! {
            $kind $name [$($smeta)*]
            fields { $($fields)* { $field, $ty, } }
            body [$($rest)*]
        }
    };
    (
        $kind:ident $name:ident [$($smeta:tt)*]
        fields { $($fields:tt)* }
        body [$field:ident : $ty:ty]
    ) => {
        parse_fields! {
            $kind $name [$($smeta)*]
            fields { $($fields)* { $field, $ty, } }
            body []
        }
    };
    (
        $kind:ident $name:ident [$($smeta:tt)*]
        fields { $($fields:tt)* }
        pending [$($pending:tt)*]
        body [$field:ident : $ty:ty, $($rest:tt)*]
    ) => {
        parse_fields! {
            $kind $name [$($smeta)*]
            fields { $($fields)* { $field, $ty, $($pending)* } }
            body [$($rest)*]
        }
    };
    (
        $kind:ident $name:ident [$($smeta:tt)*]
        fields { $($fields:tt)* }
        pending [$($pending:tt)*]
        body [$field:ident : $ty:ty]
    ) => {
        parse_fields! {
            $kind $name [$($smeta)*]
            fields { $($fields)* { $field, $ty, $($pending)* } }
            body []
        }
    };
    (
        model $name:ident [$($smeta:tt)*]
        fields { $($fields:tt)* }
        body []
    ) => {
        emit_model! { $name [$($smeta)*] $($fields)* }
    };
    (
        response $name:ident [$($smeta:tt)*]
        fields { $($fields:tt)* }
        body []
    ) => {
        emit_response! { $name [$($smeta)*] $($fields)* }
    };
}

macro_rules! emit_model {
    ($name:ident [$($smeta:tt)*] $({ $field:ident, $ty:ty, $($pending:tt)* })*) => {
        $($smeta)*
        #[non_exhaustive]
        #[derive(Debug, Clone, PartialEq, Serialize, Default)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            $(
                $($pending)*
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $field: Option<$ty>,
            )*
            /// Fields the service returned on this object that this crate does not model yet.
            #[serde(flatten, default, skip_serializing_if = "crate::models::map_is_empty")]
            pub extra: crate::models::Map,
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                struct Visitor;
                impl<'de> serde::de::Visitor<'de> for Visitor {
                    type Value = $name;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                        formatter.write_str(concat!("struct ", stringify!($name)))
                    }

                    fn visit_map<A: serde::de::MapAccess<'de>>(
                        self,
                        mut map: A,
                    ) -> Result<Self::Value, A::Error> {
                        $(let mut $field: Option<Option<$ty>> = None;)*
                        let mut extra = crate::models::Map::new();
                        while let Some(key) = map.next_key::<String>()? {
                            let mut known = false;
                            $(
                                if !known
                                    && crate::models::matches_field(
                                        &key,
                                        stringify!($field),
                                        wire_name!($($pending)*),
                                    )
                                {
                                    $field = Some(map.next_value::<Option<$ty>>()?);
                                    known = true;
                                }
                            )*
                            if !known {
                                extra.insert(key, map.next_value::<serde_json::Value>()?);
                            }
                        }
                        Ok(Self::Value {
                            $($field: $field.flatten(),)*
                            extra,
                        })
                    }
                }
                deserializer.deserialize_any(Visitor)
            }
        }
    };
}

macro_rules! emit_response {
    ($name:ident [$($smeta:tt)*] $({ $field:ident, $ty:ty, $($pending:tt)* })*) => {
        $($smeta)*
        #[non_exhaustive]
        #[derive(Debug, Clone, Serialize, Default)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            $(
                $($pending)*
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $field: Option<$ty>,
            )*
            /// Fields the service returned on this object that this crate does not model yet.
            #[serde(flatten, default, skip_serializing_if = "crate::models::map_is_empty")]
            pub extra: crate::models::Map,
            /// JSON this value was decoded from when it was a top-level response.
            ///
            /// Nested copies leave this empty. Unknown nested fields are still in [`Self::extra`],
            /// and the parent response's `raw()` holds the whole document.
            #[serde(skip)]
            raw: Option<Box<serde_json::value::RawValue>>,
        }

        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                $(self.$field == other.$field &&)*
                self.extra == other.extra
                    && match (&self.raw, &other.raw) {
                        (Some(left), Some(right)) => left.get() == right.get(),
                        (None, None) => true,
                        _ => false,
                    }
            }
        }

        impl $name {
            /// Borrow the JSON text captured for a top-level response.
            ///
            /// The text is the body the service sent, so integers above 64 bits stay exact.
            /// Nested values return `null`.
            pub fn raw(&self) -> &serde_json::value::RawValue {
                match self.raw.as_deref() {
                    Some(raw) => raw,
                    None => crate::models::empty_raw(),
                }
            }
        }

        impl crate::models::AttachRaw for $name {
            fn attach_raw(&mut self, raw: Box<serde_json::value::RawValue>) {
                self.raw = Some(raw);
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                struct Visitor;
                impl<'de> serde::de::Visitor<'de> for Visitor {
                    type Value = $name;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                        formatter.write_str(concat!("struct ", stringify!($name)))
                    }

                    fn visit_map<A: serde::de::MapAccess<'de>>(
                        self,
                        mut map: A,
                    ) -> Result<Self::Value, A::Error> {
                        $(let mut $field: Option<Option<$ty>> = None;)*
                        let mut extra = crate::models::Map::new();
                        while let Some(key) = map.next_key::<String>()? {
                            let mut known = false;
                            $(
                                if !known
                                    && crate::models::matches_field(
                                        &key,
                                        stringify!($field),
                                        wire_name!($($pending)*),
                                    )
                                {
                                    $field = Some(map.next_value::<Option<$ty>>()?);
                                    known = true;
                                }
                            )*
                            if !known {
                                extra.insert(key, map.next_value::<serde_json::Value>()?);
                            }
                        }
                        Ok(Self::Value {
                            $($field: $field.flatten(),)*
                            extra,
                            raw: None,
                        })
                    }
                }
                deserializer.deserialize_any(Visitor)
            }
        }
    };
}
