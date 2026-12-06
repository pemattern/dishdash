use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

#[proc_macro_derive(Payload, attributes(payload))]
pub fn generate_payloads(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    if !matches!(input.vis, syn::Visibility::Inherited) {
        return syn::Error::new_spanned(&input.vis, "Payload structs must have private visibility")
            .to_compile_error()
            .into();
    }

    let name_str = name.to_string();
    let Some(base_name) = name_str.strip_suffix("Payload") else {
        return syn::Error::new_spanned(
            name,
            "Payload structs must have a name ending in `Payload`",
        )
        .to_compile_error()
        .into();
    };

    if base_name.is_empty() {
        return syn::Error::new_spanned(
            name,
            "Payload structs must have a name before the `Payload` suffix",
        )
        .to_compile_error()
        .into();
    }

    let base_name = syn::Ident::new(base_name, name.span());

    let mut struct_read_only = false;
    let mut from_model: Option<syn::Path> = None;

    for attr in &input.attrs {
        if !attr.path().is_ident("payload") {
            continue;
        }

        if let Err(error) = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("read_only") {
                struct_read_only = true;
            } else if meta.path.is_ident("from_model") {
                if from_model.is_some() {
                    return Err(meta.error("duplicate `from_model` attribute"));
                }

                from_model = Some(meta.value()?.parse()?);
            }

            Ok(())
        }) {
            return error.to_compile_error().into();
        }
    }

    let fields = match &input.data {
        syn::Data::Struct(data) => match &data.fields {
            syn::Fields::Named(fields) => &fields.named,
            _ => {
                return syn::Error::new_spanned(
                    name,
                    "Payload only supports structs with named fields",
                )
                .to_compile_error()
                .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(
                name,
                "Payload only supports structs with named fields",
            )
            .to_compile_error()
            .into();
        }
    };

    let mut get_fields = Vec::new();
    let mut get_field_names = Vec::new();
    let mut post_fields = Vec::new();
    let mut patch_fields = Vec::new();

    for field in fields {
        let field_name = field.ident.as_ref().unwrap();
        let field_type = &field.ty;

        let mut helper_attrs = Vec::new();

        for attr in &field.attrs {
            if attr.path().is_ident("validate") {
                helper_attrs.push(attr);
            }
        }
        let mut read = true;
        let mut write = true;
        let mut read_rename: Option<syn::LitStr> = None;
        let mut write_rename: Option<syn::LitStr> = None;

        for attr in &field.attrs {
            if !attr.path().is_ident("payload") {
                continue;
            }

            if let Err(error) = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    read = false;
                    write = false;
                } else if meta.path.is_ident("read_only") {
                    read = true;
                    write = false;
                } else if meta.path.is_ident("write_only") {
                    read = false;
                    write = true;
                } else if meta.path.is_ident("read_rename") {
                    read_rename = Some(meta.value()?.parse()?);
                } else if meta.path.is_ident("write_rename") {
                    write_rename = Some(meta.value()?.parse()?);
                } else if meta.path.is_ident("rename") {
                    let rename: syn::LitStr = meta.value()?.parse()?;
                    read_rename = Some(rename.clone());
                    write_rename = Some(rename);
                }

                Ok(())
            }) {
                return error.to_compile_error().into();
            }
        }

        if !read && !write {
            continue;
        }

        if read {
            let read_field_name = read_rename
                .as_ref()
                .map(|name| syn::Ident::new(&name.value(), name.span()))
                .unwrap_or_else(|| field_name.clone());

            let option_attrs = if is_option(field_type) {
                quote! {
                    #[schema(required)]
                }
            } else {
                quote! {}
            };

            get_fields.push(quote! {
                #option_attrs
                pub #read_field_name: #field_type
            });
            get_field_names.push((read_field_name.clone(), field_name.clone()));
        }

        if write {
            let write_field_name = write_rename
                .as_ref()
                .map(|name| syn::Ident::new(&name.value(), name.span()))
                .unwrap_or_else(|| field_name.clone());

            let is_option = is_option(field_type);
            let post_option_attrs = if is_option {
                quote! {
                    #[schema(required)]
                }
            } else {
                quote! {}
            };

            post_fields.push(quote! {
                #post_option_attrs
                #(#helper_attrs)*
                pub #write_field_name: #field_type
            });

            let patch_option_attrs = if is_option {
                quote! {
                    #[serde(default, deserialize_with = "crate::payloads::deserialize_optional_nullable")]
                }
            } else {
                quote! {
                    #[serde(default, deserialize_with = "crate::payloads::deserialize_optional_non_nullable")]
                    #[schema(nullable = false)]
                }
            };

            patch_fields.push(quote! {
                #patch_option_attrs
                #(#helper_attrs)*
                pub #write_field_name: Option<#field_type>
            });
        }
    }

    let get_name = syn::Ident::new(&format!("{}Response", base_name), base_name.span());
    let post_name = syn::Ident::new(&format!("Create{}Request", base_name), base_name.span());
    let patch_name = syn::Ident::new(&format!("Update{}Request", base_name), base_name.span());

    let from_model_impl = if let Some(model) = from_model {
        let mappings = get_field_names.iter().map(|(response_field, model_field)| {
            quote! {
                #response_field: value.#model_field
            }
        });

        quote! {
            impl From<#model> for #get_name {
                fn from(value: #model) -> Self {
                    Self {
                        #(#mappings,)*
                    }
                }
            }
        }
    } else {
        quote! {}
    };

    let write_payloads = if struct_read_only {
        quote! {}
    } else {
        quote! {
            #[derive(Debug, utoipa::ToSchema, serde::Deserialize, validator::Validate)]
            #[serde(rename_all = "camelCase")]
            pub struct #post_name {
                #(#post_fields,)*
            }

            #[derive(Debug, utoipa::ToSchema, serde::Deserialize, validator::Validate)]
            #[serde(rename_all = "camelCase")]
            pub struct #patch_name {
                #(#patch_fields,)*
            }
        }
    };

    quote! {
        impl lib::Payload for #get_name {}

        #[derive(Debug, utoipa::ToSchema, serde::Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct #get_name {
            #(#get_fields,)*
        }

        #write_payloads

        #from_model_impl
    }
    .into()
}

fn is_option(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Path(type_path) => type_path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Option"),
        _ => false,
    }
}
