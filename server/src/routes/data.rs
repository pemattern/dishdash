use tower_http::services::ServeDir;
use utoipa_axum::router::OpenApiRouter;

use crate::{repositories::file_system::DATA_PATH, state::AppState};

pub fn data_router() -> OpenApiRouter<AppState> {
    let url = format!("/{}", DATA_PATH);
    OpenApiRouter::new().nest_service(&url, ServeDir::new(DATA_PATH))
}
