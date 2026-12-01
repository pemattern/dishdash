use utoipa::{
    Modify, PartialSchema,
    openapi::{
        ContactBuilder, OpenApi,
        security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme},
    },
};

use crate::requests::constants::LocaleCode;

pub fn modify_open_api(open_api: &mut OpenApi) {
    open_api.info.title = "dishdash REST API".into();
    open_api.info.description = Some("REST API documentation for dishdash clients.".into());
    open_api.info.version = "0.1.0".into();
    open_api.info.contact = Some(
        ContactBuilder::new()
            .name(Some(String::from("Paul Mattern")))
            .email(None::<String>)
            .url(None::<String>)
            .extensions(None)
            .build(),
    );
    Mods.modify(open_api);
    let json = open_api.to_pretty_json().unwrap();
    let _ = std::fs::write("data/openapi.json", json);
}

pub struct Mods;

impl Modify for Mods {
    fn modify(&self, open_api: &mut utoipa::openapi::OpenApi) {
        let components = open_api.components.get_or_insert_default();
        components
            .schemas
            .insert("LocaleCode".into(), LocaleCode::schema());

        components.add_security_scheme(
            "basic_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Basic)
                    .description(Some("Username and password"))
                    .build(),
            ),
        );
        components.add_security_scheme(
            "access_token",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
        components.add_security_scheme(
            "refresh_token",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new("refresh_token"))),
        )
    }
}
