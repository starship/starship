use proc_macro::TokenStream;
use quote::ToTokens;
use syn::{Data, DeriveInput, Fields, GenericParam, LitStr, parse_macro_input};

struct FieldInfo {
    ident: String,
    ty: String,
    rename: Option<String>,
    aliases: Vec<String>,
    is_flatten: bool,
    is_skip: bool,
    deref_span: Option<proc_macro2::Span>,
}

struct GenericsInfo {
    lifetimes: Vec<String>,
    type_params: Vec<String>,
}

impl GenericsInfo {
    fn ty_generics(&self) -> String {
        let mut params = Vec::new();
        params.extend(self.lifetimes.iter().cloned());
        params.extend(self.type_params.iter().cloned());
        if params.is_empty() {
            String::new()
        } else {
            format!("<{}>", params.join(", "))
        }
    }

    fn plain_impl_generics(&self) -> String {
        self.ty_generics()
    }

    fn de_impl_generics(&self) -> String {
        let mut params = Vec::new();
        if self.lifetimes.is_empty() {
            params.push("'de".to_string());
        } else {
            params.push(format!("'de: {}", self.lifetimes.join(" + ")));
            params.extend(self.lifetimes.iter().cloned());
        }
        params.extend(self.type_params.iter().cloned());
        format!("<{}>", params.join(", "))
    }

    fn static_ty_generics(&self) -> Option<String> {
        if !self.type_params.is_empty() {
            return None;
        }
        if self.lifetimes.is_empty() {
            Some(String::new())
        } else {
            let statics = vec!["'static"; self.lifetimes.len()].join(", ");
            Some(format!("<{statics}>"))
        }
    }
}

#[proc_macro_derive(StarshipConfig, attributes(starship_config))]
pub fn derive_starship_config(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_starship_config(input) {
        Ok(output) => output,
        Err(error) => error.into_compile_error().into(),
    }
}

fn expand_starship_config(input: DeriveInput) -> syn::Result<TokenStream> {
    let struct_name = input.ident.to_string();
    let generics = GenericsInfo {
        lifetimes: input
            .generics
            .lifetimes()
            .map(|p| p.lifetime.to_token_stream().to_string())
            .collect(),
        type_params: input
            .generics
            .params
            .iter()
            .filter_map(|p| match p {
                GenericParam::Type(p) => Some(p.ident.to_string()),
                GenericParam::Const(p) => Some(p.ident.to_string()),
                GenericParam::Lifetime(_) => None,
            })
            .collect(),
    };
    let fields = match input.data {
        Data::Struct(data) => match data.fields {
            Fields::Named(fields) => fields.named,
            _ => {
                return Err(syn::Error::new_spanned(
                    input.ident,
                    "StarshipConfig requires a struct with named fields",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new_spanned(
                input.ident,
                "StarshipConfig can only be derived on structs",
            ));
        }
    };
    let fields = fields
        .into_iter()
        .map(parse_field)
        .collect::<syn::Result<Vec<_>>>()?;
    validate_deref_fields(&fields)?;

    let mut own_field_names = Vec::new();
    let mut flattened_tys = Vec::new();
    let mut match_arms = String::new();
    let mut flatten_delegates = String::new();
    let mut deref_field: Option<(String, String)> = None;

    for field in &fields {
        if field.deref_span.is_some() {
            deref_field = Some((field.ident.clone(), field.ty.clone()));
        }
        if field.is_skip {
            continue;
        }
        if field.is_flatten {
            flattened_tys.push(field.ty.clone());
            flatten_delegates.push_str(&format!(
                "if let Some(__canonical) = crate::utils::serde::ConfigFragment::deserialize_field(&mut self.{ident}, __key, __map)? {{ return Ok(Some(__canonical)); }}\n",
                ident = field.ident
            ));
        } else {
            let primary = field.rename.as_deref().unwrap_or(&field.ident);
            own_field_names.push(format!("{primary:?}"));
            for alias in &field.aliases {
                own_field_names.push(format!("{alias:?}"));
            }

            let mut pat = format!("{primary:?}");
            for alias in &field.aliases {
                pat.push_str(&format!(" | {alias:?}"));
            }

            match_arms.push_str(&format!(
                "{pat} => {{ __map.next_value_seed(crate::utils::serde::InPlaceSeed(&mut self.{ident}))?; Ok(Some({primary:?})) }}\n",
                ident = field.ident
            ));
        }
    }

    let own_fields_slice = own_field_names.join(", ");
    let visit_flattened = flattened_tys
        .iter()
        .map(|ty| {
            format!("<{ty} as crate::utils::serde::ConfigFragment<'de>>::visit_field_names(__f);")
        })
        .collect::<Vec<_>>()
        .join("\n");

    let ty_generics = generics.ty_generics();
    let plain_impl_generics = generics.plain_impl_generics();
    let de_impl_generics = generics.de_impl_generics();

    let deref_impl = if let Some((field_ident, target_ty)) = deref_field {
        format!(
            "
            impl{plain_impl_generics} std::ops::Deref for {struct_name}{ty_generics} {{
                type Target = {target_ty};
                #[inline]
                fn deref(&self) -> &Self::Target {{
                    &self.{field_ident}
                }}
            }}
            impl{plain_impl_generics} std::ops::DerefMut for {struct_name}{ty_generics} {{
                #[inline]
                fn deref_mut(&mut self) -> &mut Self::Target {{
                    &mut self.{field_ident}
                }}
            }}
            "
        )
    } else {
        String::new()
    };

    let static_default_impl = if let Some(static_generics) = generics.static_ty_generics() {
        format!(
            "
            impl crate::utils::serde::StaticDefault for {struct_name}{static_generics} {{
                fn static_default() -> &'static Self {{
                    static DEFAULT: std::sync::LazyLock<{struct_name}{static_generics}> =
                        std::sync::LazyLock::new(<{struct_name}{static_generics}>::default);
                    &DEFAULT
                }}
            }}
            "
        )
    } else {
        String::new()
    };

    let expanded = format!(
        "
        impl{de_impl_generics} crate::utils::serde::ConfigFragment<'de> for {struct_name}{ty_generics} {{
            const STRUCT_NAME: &'static str = {struct_name:?};
            const OWN_FIELDS: &'static [&'static str] = &[{own_fields_slice}];

            fn visit_field_names(__f: &mut dyn FnMut(&'static str)) {{
                for &__field in Self::OWN_FIELDS {{
                    __f(__field);
                }}
                {visit_flattened}
            }}

            fn deserialize_field<__A: serde::de::MapAccess<'de>>(
                &mut self,
                __key: &str,
                __map: &mut __A,
            ) -> Result<Option<&'static str>, __A::Error> {{
                match __key {{
                    {match_arms}
                    _ => {{
                        {flatten_delegates}
                        Ok(None)
                    }}
                }}
            }}
        }}

        impl{de_impl_generics} serde::Deserialize<'de> for {struct_name}{ty_generics} {{
            fn deserialize<__D>(deserializer: __D) -> Result<Self, __D::Error>
            where
                __D: serde::Deserializer<'de>,
            {{
                let mut __val = Self::default();
                <Self as crate::utils::serde::ConfigFragment<'de>>::deserialize_in_place(&mut __val, deserializer)?;
                Ok(__val)
            }}

            fn deserialize_in_place<__D>(deserializer: __D, place: &mut Self) -> Result<(), __D::Error>
            where
                __D: serde::Deserializer<'de>,
            {{
                <Self as crate::utils::serde::ConfigFragment<'de>>::deserialize_in_place(place, deserializer)
            }}
        }}

        {static_default_impl}
        {deref_impl}
        "
    );

    Ok(expanded
        .parse()
        .expect("Failed to parse generated StarshipConfig impl"))
}

fn validate_deref_fields(fields: &[FieldInfo]) -> syn::Result<()> {
    let mut seen_deref = false;
    for field in fields {
        if let Some(span) = field.deref_span {
            if seen_deref {
                return Err(syn::Error::new(
                    span,
                    "StarshipConfig: only one field may be marked with #[starship_config(deref)]",
                ));
            }
            seen_deref = true;
        }
    }
    Ok(())
}

fn parse_field(field: syn::Field) -> syn::Result<FieldInfo> {
    let mut info = FieldInfo {
        ident: field.ident.expect("named field").to_string(),
        ty: field.ty.to_token_stream().to_string(),
        rename: None,
        aliases: Vec::new(),
        is_flatten: false,
        is_skip: false,
        deref_span: None,
    };

    for attr in field.attrs {
        if attr.path().is_ident("starship_config") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("deref") {
                    info.deref_span = Some(meta.path.segments[0].ident.span());
                    Ok(())
                } else {
                    Err(meta.error("unknown starship_config attribute"))
                }
            })?;
        } else if attr.path().is_ident("serde") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("flatten") {
                    info.is_flatten = true;
                } else if meta.path.is_ident("skip") {
                    info.is_skip = true;
                } else if meta.path.is_ident("rename") {
                    info.rename = Some(meta.value()?.parse::<LitStr>()?.value());
                } else if meta.path.is_ident("alias") {
                    info.aliases.push(meta.value()?.parse::<LitStr>()?.value());
                } else if meta.input.peek(syn::Token![=]) {
                    let _: syn::Expr = meta.value()?.parse()?;
                } else if meta.input.peek(syn::token::Paren) {
                    let content;
                    syn::parenthesized!(content in meta.input);
                    let _: proc_macro2::TokenStream = content.parse()?;
                }
                Ok(())
            })?;
        }
    }
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_deref_fields_return_an_error() {
        let input: DeriveInput = syn::parse_str(
            "struct Example { #[starship_config(deref)] first: u8, #[starship_config(deref)] second: u8 }",
        )
        .unwrap();
        let Data::Struct(data) = input.data else {
            panic!("expected struct")
        };
        let Fields::Named(fields) = data.fields else {
            panic!("expected named fields")
        };
        let fields = fields
            .named
            .into_iter()
            .map(parse_field)
            .collect::<syn::Result<Vec<_>>>()
            .unwrap();

        let error = validate_deref_fields(&fields).unwrap_err();
        assert_eq!(
            error.to_string(),
            "StarshipConfig: only one field may be marked with #[starship_config(deref)]"
        );
    }
}
