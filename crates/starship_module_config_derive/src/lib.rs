use proc_macro::{Delimiter, TokenStream, TokenTree};

struct FieldInfo {
    ident: String,
    ty: String,
    rename: Option<String>,
    aliases: Vec<String>,
    is_flatten: bool,
    is_skip: bool,
    is_deref: bool,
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

#[proc_macro_derive(StarshipConfig, attributes(config))]
pub fn derive_starship_config(input: TokenStream) -> TokenStream {
    let tokens: Vec<TokenTree> = input.into_iter().collect();

    // Find `struct <Name>`, optional `<...>`, and the brace-delimited body `{ ... }`.
    let mut i = 0;
    let mut struct_name = None;
    let mut generic_tokens = Vec::new();
    let mut body_stream = None;

    while i < tokens.len() {
        if struct_name.is_none()
            && let TokenTree::Ident(ident) = &tokens[i]
            && ident.to_string() == "struct"
            && let Some(TokenTree::Ident(name)) = tokens.get(i + 1)
        {
            struct_name = Some(name.to_string());
            i += 2;
            continue;
        }
        if struct_name.is_some() {
            if let TokenTree::Group(group) = &tokens[i]
                && group.delimiter() == Delimiter::Brace
            {
                body_stream = Some(group.stream());
                break;
            }
            generic_tokens.push(tokens[i].clone());
        }
        i += 1;
    }

    let struct_name = struct_name.expect("StarshipConfig can only be derived on structs");
    let generics = parse_generics(&generic_tokens);
    let body = body_stream.expect("StarshipConfig requires a brace-delimited struct body");

    let fields = parse_fields(body);

    let mut own_field_names = Vec::new();
    let mut flattened_tys = Vec::new();
    let mut match_arms = String::new();
    let mut flatten_delegates = String::new();
    let mut deref_field: Option<(String, String)> = None;

    for field in &fields {
        if field.is_deref {
            assert!(
                deref_field.is_none(),
                "StarshipConfig: only one field may be marked with #[config(deref)]"
            );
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

    expanded
        .parse()
        .expect("Failed to parse generated StarshipConfig impl")
}

fn parse_generics(tokens: &[TokenTree]) -> GenericsInfo {
    let mut lifetimes = Vec::new();
    let mut type_params = Vec::new();

    let Some(start) = tokens
        .iter()
        .position(|tt| matches!(tt, TokenTree::Punct(p) if p.as_char() == '<'))
    else {
        return GenericsInfo {
            lifetimes,
            type_params,
        };
    };

    let mut depth = 0usize;
    let mut inner = Vec::new();
    for tt in &tokens[start..] {
        match tt {
            TokenTree::Punct(p) if p.as_char() == '<' => {
                depth += 1;
                if depth > 1 {
                    inner.push(tt.clone());
                }
            }
            TokenTree::Punct(p) if p.as_char() == '>' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                inner.push(tt.clone());
            }
            _ if depth >= 1 => inner.push(tt.clone()),
            _ => {}
        }
    }

    let mut depth = 0usize;
    let mut current = Vec::new();
    for tt in inner {
        match &tt {
            TokenTree::Punct(p) if p.as_char() == '<' => {
                depth += 1;
                current.push(tt);
            }
            TokenTree::Punct(p) if p.as_char() == '>' => {
                depth = depth.saturating_sub(1);
                current.push(tt);
            }
            TokenTree::Punct(p) if p.as_char() == ',' && depth == 0 => {
                classify_generic_param(&current, &mut lifetimes, &mut type_params);
                current.clear();
            }
            _ => current.push(tt),
        }
    }
    if !current.is_empty() {
        classify_generic_param(&current, &mut lifetimes, &mut type_params);
    }

    GenericsInfo {
        lifetimes,
        type_params,
    }
}

fn classify_generic_param(
    param: &[TokenTree],
    lifetimes: &mut Vec<String>,
    type_params: &mut Vec<String>,
) {
    if param.len() >= 2
        && matches!(&param[0], TokenTree::Punct(p) if p.as_char() == '\'')
        && let TokenTree::Ident(id) = &param[1]
    {
        lifetimes.push(format!("'{id}"));
    } else if let Some(TokenTree::Ident(id)) = param.first() {
        type_params.push(id.to_string());
    }
}

fn parse_fields(body: TokenStream) -> Vec<FieldInfo> {
    let mut fields = Vec::new();
    let mut current = Vec::new();
    let mut depth = 0usize;

    for tt in body {
        if let TokenTree::Punct(p) = &tt {
            match p.as_char() {
                '<' => depth += 1,
                '>' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        if let TokenTree::Punct(p) = &tt
            && p.as_char() == ','
            && depth == 0
        {
            if let Some(field) = parse_single_field(&current) {
                fields.push(field);
            }
            current.clear();
        } else {
            current.push(tt);
        }
    }
    if !current.is_empty()
        && let Some(field) = parse_single_field(&current)
    {
        fields.push(field);
    }

    fields
}

fn parse_single_field(tokens: &[TokenTree]) -> Option<FieldInfo> {
    let mut rename = None;
    let mut aliases = Vec::new();
    let mut is_flatten = false;
    let mut is_skip = false;
    let mut is_deref = false;

    let mut i = 0;
    while i < tokens.len() {
        if let TokenTree::Punct(p) = &tokens[i]
            && p.as_char() == '#'
            && let Some(TokenTree::Group(attr_group)) = tokens.get(i + 1)
            && attr_group.delimiter() == Delimiter::Bracket
        {
            parse_attr(
                attr_group.stream(),
                &mut rename,
                &mut aliases,
                &mut is_flatten,
                &mut is_skip,
                &mut is_deref,
            );
            i += 2;
            continue;
        }
        break;
    }

    // Find `:` separating field ident and type
    let colon_pos = tokens[i..]
        .iter()
        .position(|tt| matches!(tt, TokenTree::Punct(p) if p.as_char() == ':'))?
        + i;

    if colon_pos == 0 {
        return None;
    }

    let ident = match &tokens[colon_pos - 1] {
        TokenTree::Ident(id) => id.to_string(),
        _ => return None,
    };

    let ty = tokens[colon_pos + 1..]
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ");

    Some(FieldInfo {
        ident,
        ty,
        rename,
        aliases,
        is_flatten,
        is_skip,
        is_deref,
    })
}

fn parse_attr(
    stream: TokenStream,
    rename: &mut Option<String>,
    aliases: &mut Vec<String>,
    is_flatten: &mut bool,
    is_skip: &mut bool,
    is_deref: &mut bool,
) {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let Some(TokenTree::Ident(attr_name)) = tokens.first() else {
        return;
    };
    let Some(TokenTree::Group(group)) = tokens.get(1) else {
        return;
    };
    if group.delimiter() != Delimiter::Parenthesis {
        return;
    }

    let attr_name_str = attr_name.to_string();
    let inner: Vec<TokenTree> = group.stream().into_iter().collect();

    if attr_name_str == "config" {
        for item in inner.split(|tt| matches!(tt, TokenTree::Punct(p) if p.as_char() == ',')) {
            let Some(TokenTree::Ident(key)) = item.first() else {
                continue;
            };
            match key.to_string().as_str() {
                "deref" => *is_deref = true,
                other => panic!("Unknown #[config({other})] attribute"),
            }
        }
        return;
    }

    if attr_name_str != "serde" {
        return;
    }

    for item in inner.split(|tt| matches!(tt, TokenTree::Punct(p) if p.as_char() == ',')) {
        let Some(TokenTree::Ident(key)) = item.first() else {
            continue;
        };
        match key.to_string().as_str() {
            "flatten" => *is_flatten = true,
            "skip" => *is_skip = true,
            "rename" => {
                if let Some(val) = extract_str_value(item) {
                    *rename = Some(val);
                }
            }
            "alias" => {
                if let Some(val) = extract_str_value(item) {
                    aliases.push(val);
                }
            }
            _ => {}
        }
    }
}

fn extract_str_value(item: &[TokenTree]) -> Option<String> {
    if item.len() >= 3
        && matches!(&item[1], TokenTree::Punct(p) if p.as_char() == '=')
        && let TokenTree::Literal(lit) = &item[2]
    {
        let s = lit.to_string();
        if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
            return Some(s[1..s.len() - 1].to_string());
        }
    }
    None
}
