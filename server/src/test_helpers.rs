use sqlx::{PgPool, postgres::PgPoolOptions};

pub fn dummy_pool() -> PgPool {
    PgPoolOptions::new()
        .connect_lazy("postgres://dummy:dummy@localhost/dummy")
        .unwrap()
}
