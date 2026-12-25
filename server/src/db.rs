use crate::Result;

use diesel::sqlite::SqliteConnection;
use diesel_async::AsyncMigrationHarness;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::sync_connection_wrapper::SyncConnectionWrapper;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

pub type AsyncSqliteConnection = SyncConnectionWrapper<SqliteConnection>;
pub type DbPool = Pool<AsyncSqliteConnection>;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

pub async fn establish_pool(database_url: &str) -> Result<DbPool> {
    let config = AsyncDieselConnectionManager::<AsyncSqliteConnection>::new(database_url);
    let pool = Pool::builder(config).build()?;

    let conn = pool.get().await?;
    let mut migration_harness = AsyncMigrationHarness::new(conn);
    migration_harness.run_pending_migrations(MIGRATIONS)?;

    Ok(pool)
}
