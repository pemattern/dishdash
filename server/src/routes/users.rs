use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    handlers::users::{
        __path_delete_user, __path_get_me, __path_get_user, __path_patch_user, __path_post_user,
        delete_user, get_me, get_user, patch_user, post_user,
    },
    state::AppState,
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(post_user))
        .routes(routes!(get_me))
        .routes(routes!(get_user, patch_user, delete_user))
}
