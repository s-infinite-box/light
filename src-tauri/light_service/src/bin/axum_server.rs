use light_macro::DeriveLightModel;
use sea_orm::entity::prelude::*;
use sea_orm::prelude::async_trait::async_trait;
use sea_orm::{DatabaseBackend, Statement};
use serde::{Deserialize, Serialize};
use std::convert::Into;
use std::ops::Add;
/// ## 测试Derive宏：DeriveLightModel 中的`axum`相关部分
/// 在此demo中完成原始测试代码，再基于此代码完成 DeriveLightModel 宏中的逻辑
/// ### 查看生成的代码，包括sea-orm宏生成的代码，以及light_macro生成的代码
/// ```bash
/// cargo expand --test  test_expand_model > t.rs
/// ```

#[derive(Copy, Clone, Default, Debug, DeriveEntity)]
pub struct Entity;

impl EntityName for Entity {
  fn table_name(&self) -> &str {
    "macro_test"
  }
}
#[derive(Copy, Clone, Debug, EnumIter, DerivePrimaryKey)]
pub enum PrimaryKey {
  Id,
}

impl PrimaryKeyTrait for PrimaryKey {
  type ValueType = Uuid;
  fn auto_increment() -> bool {
    false
  }
}

#[derive(
  Clone,
  Debug,
  PartialEq,
  DeriveModel,
  DeriveActiveModel,
  DeriveLightModel,
  Eq,
  Serialize,
  Deserialize,
)]
pub struct Model {
  pub name: Option<String>,
  pub id: Uuid,
  pub created_date: DateTime,
  pub created_by: String,
  pub updated_date: DateTime,
  pub updated_by: String,
  pub is_delete: i32,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveColumn)]
pub enum Column {
  Name,
  Id,
  CreatedDate,
  CreatedBy,
  UpdatedDate,
  UpdatedBy,
  IsDelete,
}

impl ColumnTrait for Column {
  type EntityName = Entity;
  fn def(&self) -> ColumnDef {
    match self {
      Self::Name => ColumnType::String(StringLen::None).def().null(),
      Self::Id => ColumnType::Uuid.def(),
      Self::CreatedDate => ColumnType::DateTime.def(),
      Self::CreatedBy => ColumnType::String(StringLen::None).def(),
      Self::UpdatedDate => ColumnType::DateTime.def(),
      Self::UpdatedBy => ColumnType::String(StringLen::None).def(),
      Self::IsDelete => ColumnType::Integer.def(),
    }
  }
}

#[derive(Copy, Clone, Debug, EnumIter)]
pub enum Relation {}
impl RelationTrait for Relation {
  fn def(&self) -> RelationDef {
    panic!("No RelationDef")
  }
}
/// [官方范例](https://github.com/tokio-rs/axum/tree/main/examples)
#[tokio::main]
async fn main() {
  let db = init_test_env().await;

  light_common::axum_util::DB.set(db).expect("db init err");
  let router = app(None, Some("/api/"))
    .route("/hello", axum::routing::get(|| async { "Hello!" }))
    .route(
      "/health",
      axum::routing::get(|| async {
        let result = light_common::axum_util::DB
          .get()
          .expect("db err")
          .ping()
          .await;
        if result.is_ok() {
          return "ok";
        }
        return "db err";
      }),
    );

  let url = "0.0.0.0:18989";
  let listener = tokio::net::TcpListener::bind(url).await.unwrap();
  tracing::info!("listen on {}", url);
  axum::serve(listener, router)
    .await
    .expect("err start web server");
}

async fn init_test_env() -> DatabaseConnection {
  tracing_subscriber::fmt()
    .with_max_level(tracing::Level::TRACE)
    .with_test_writer()
    .init();
  let db: DatabaseConnection = sea_orm::Database::connect("sqlite::memory:")
    .await
    .expect("db connect error");
  db.execute(Statement::from_string(
    DatabaseBackend::Sqlite,
    r"
create table  IF NOT EXISTS macro_test(
    name         varchar,
    id           uuid_text     not null
        primary key,
    created_date datetime_text not null,
    created_by   varchar       ,
    updated_date datetime_text not null,
    updated_by   varchar       ,
    is_delete    integer       not null
);",
  ))
  .await
  .expect("drop db failed");
  db
}
