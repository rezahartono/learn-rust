mod m20261202_000001_create_users;
mod m20261202_000002_create_books;

use sea_orm_migration::prelude::*;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261202_000001_create_users::Migration),
            Box::new(m20261202_000002_create_books::Migration),
        ]
    }
}
