use sqlx::any::AnyPool;
pub type DbPool = AnyPool;

pub async fn init_pool(database_url: &str) -> Result<DbPool, sqlx::Error> {
    // Try to connect to the provided database URL. Accepts sqlite/postgres connection strings.
    let pool = AnyPool::connect(database_url).await?;
    Ok(pool)
}
