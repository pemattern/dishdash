use axum::routing::{get, post};
use utoipa_axum::router::OpenApiRouter;

use crate::{
    handlers::users::{delete_user, get_me, get_user, patch_user, post_user},
    routes::{ME_PATH, USER_ID_PATH, USERS_PATH},
    state::AppState,
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route(USERS_PATH, post(post_user))
        .route(ME_PATH, get(get_me))
        .route(
            USER_ID_PATH,
            get(get_user).patch(patch_user).delete(delete_user),
        )
}
