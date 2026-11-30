use tower_http::services::ServeDir;
use utoipa_axum::router::OpenApiRouter;

use crate::{routes::DATA_PATH, state::AppState};

const DATA_DIR: &str = "DATA";

pub fn data_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest_service(DATA_PATH, ServeDir::new(DATA_DIR))
}
