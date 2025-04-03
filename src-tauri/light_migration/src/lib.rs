pub use sea_orm_migration::prelude::*;

pub mod mgt;
pub mod generate;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(mgt::table_create_dict_202504021::Migration),
            Box::new(mgt::table_create_passwd_202504021::Migration),
            Box::new(mgt::table_create_passwd_tag_202504021::Migration),
        ]
    }
}
