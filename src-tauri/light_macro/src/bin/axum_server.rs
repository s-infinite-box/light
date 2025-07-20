use light_macro::DeriveLightModel;
use sea_orm::entity::prelude::*;
use sea_orm::prelude::async_trait::async_trait;
use sea_orm::{Delete, DeleteMany, DeleteResult};
use serde::{Deserialize, Serialize};
use std::convert::Into;
use std::ops::Add;

/// ## 测试Derive宏：DeriveLightModel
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

impl TmpModel {
  pub async fn delete11<C>(self, db: &C) -> Result<sea_orm::DeleteResult, DbErr>
  where
    C: sea_orm::entity::prelude::ConnectionTrait,
  {
    if let Some(id) = self.id {
      return Entity::delete_by_id(id).exec(db).await;
    }
    TmpModel::build_delete_sts(self).exec(db).await
  }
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
  tracing_subscriber::fmt::init();
  let db: DatabaseConnection = sea_orm::Database::connect("sqlite::memory:")
    .await
    .expect("db connect error");

  let router = app(None, Some("/api/"));

  let url = "0.0.0.0:18989";
  let listener = tokio::net::TcpListener::bind(url).await.unwrap();
  tracing::debug!("listen on {}", url);
  axum::serve(listener, router.with_state(db))
    .await
    .expect("err start web server");
}

pub fn app(
  input: Option<axum::Router<DatabaseConnection>>,
  url_prefix: Option<&str>,
) -> axum::Router<DatabaseConnection> {
  let url_prefix = url_prefix
    .unwrap_or("")
    .to_owned()
    .add("/")
    .add(Entity::default().table_name());
  tracing::debug!("url_prefix: {}", url_prefix);

  input
    .unwrap_or_else(|| axum::Router::new())
    .route(
      &url_prefix.clone().add("/create_form"),
      axum::routing::post(create_form),
    )
    .route(
      &url_prefix.clone().add("/create"),
      axum::routing::post(create),
    )
    .route(
      // curl --location --request GET 'http://127.0.0.1:18989/api/query_struct?d=true&name=123123123'
      &url_prefix.clone().add("/query"),
      axum::routing::get(query),
    )
    .route(
      &url_prefix.clone().add("/delete"),
      axum::routing::delete(delete),
    )
    .route(
      &url_prefix.clone().add("/update"),
      axum::routing::patch(
        async |_: axum::extract::State<DatabaseConnection>,
               axum::extract::Query(params): axum::extract::Query<TmpModel>|
               -> Result<axum::extract::Json<TmpModel>, (axum::http::StatusCode, ())> {
          tracing::trace!("params: {:?}", params);
          Ok(axum::extract::Json(params))
        },
      ),
    )
}

async fn delete<'a>(
  state: axum::extract::State<DatabaseConnection>,
  axum::extract::Path(param): axum::extract::Path<TmpModel>,
) -> light_common::axum_util::CommonResponse<'a, u64> {
  tracing::debug!("param: {:?}", param);
  if let Some(id) = param.id {
    return light_common::axum_util::CommonResponse::from_result(
      Entity::delete_by_id(id)
        .exec(&state.0)
        .await
        .map(|rlt| rlt.rows_affected),
    );
  }
  let delete_sts = TmpModel::build_delete_sts(param);

  light_common::axum_util::CommonResponse::from_result(
    delete_sts.exec(&state.0).await.map(|rlt| rlt.rows_affected),
  )
}

async fn query<'a>(
  state: axum::extract::State<DatabaseConnection>,
  axum::extract::Query(params): axum::extract::Query<TmpModel>,
) -> light_common::axum_util::CommonResponse<'a, Vec<Model>> {
  tracing::debug!("params: {:?}", params);
  light_common::axum_util::CommonResponse::from_result(params.query(&state.0).await)
}

async fn create<'a>(
  state: axum::extract::State<DatabaseConnection>,
  json: axum::extract::Json<TmpModel>,
) -> light_common::axum_util::CommonResponse<'a, Model> {
  tracing::debug!("json: {:?}", json);
  light_common::axum_util::CommonResponse::from_result(json.0.insert(&state.0).await)
}

async fn create_form<'a>(
  state: axum::extract::State<DatabaseConnection>,
  form: axum::extract::Form<TmpModel>,
) -> light_common::axum_util::CommonResponse<'a, Model> {
  tracing::debug!("form: {:?}", form);
  light_common::axum_util::CommonResponse::from_result(form.0.insert(&state.0).await)
}
