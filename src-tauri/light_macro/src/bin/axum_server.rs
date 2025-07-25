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

impl TmpModel {
  pub async fn delete11<C>(self, db: &C) -> Result<sea_orm::DeleteResult, DbErr>
  where
    C: ConnectionTrait,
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
  let db = init_test_env().await;
  light_common::axum_util::DB.set(db).expect("db init err");
  let router = app(None, Some("/api/")).route("/hello", axum::routing::get(|| async { "Hello!" }));
  let router = router.route(
    "/test",
    axum::routing::get(|| async {
      let result = light_common::axum_util::DB
        .get()
        .expect("db err")
        .ping()
        .await;
      if result.is_ok() {
        return "ok";
      }
      return "ping";
    }),
  );

  let url = "0.0.0.0:18989";
  let listener = tokio::net::TcpListener::bind(url).await.unwrap();
  tracing::info!("listen on {}", url);
  axum::serve(
    listener,
    // router.with_state(light_common::axum_util::DB.get().expect("db error")),
    // router.with_state(db),
    router,
  )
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

macro_rules! expend_axum_route {
  (
    $input_route:expr, // input_route 需要是可变的
    $method_path:expr,
    $http_method:ident,
    $handle:expr $(,)?
  ) => {
    tracing::info!(
      "route add method:{:?} path: {:?}",
      stringify!($http_method),
      $method_path
    );
    $input_route = $input_route.route($method_path, axum::routing::$http_method($handle));
  };
}

pub fn app<T>(input: Option<axum::Router<T>>, url_prefix: Option<&str>) -> axum::Router<T>
where
  T: Clone + Send + Sync + 'static,
{
  let mut url_prefix = url_prefix.unwrap_or("").to_owned();
  if !url_prefix.ends_with("/") {
    url_prefix = url_prefix.add("/");
  }
  url_prefix = url_prefix.add(Entity::default().table_name());
  tracing::debug!("url_prefix: {}", url_prefix);
  let mut input = input.unwrap_or_else(|| axum::Router::new());
  expend_axum_route! {
    input,
    url_prefix.clone().add("/create_form").as_str(),
    post,
    create_form
  }
  expend_axum_route! {
    input,
    url_prefix.clone().add("/create").as_str(),
    post,
    create
  }
  expend_axum_route! {
    input,
    url_prefix.clone().add("/query").as_str(),
    get,
    query
  }
  expend_axum_route! {
    input,
    url_prefix.clone().add("/delete").as_str(),
    delete,
    delete
  }
  expend_axum_route! {
    input,
    url_prefix.clone().add("/delete_by_id/{id}").as_str(),
    delete,
    delete_by_id
  }
  expend_axum_route! {
    input,
    url_prefix.clone().add("/update/{id}").as_str(),
    patch,
    update
  }
  input
}

async fn update<'a>(
  axum::extract::Path(id): axum::extract::Path<Uuid>,
  param: axum::extract::Json<TmpModel>,
) -> light_common::axum_util::CommonResponse<'a, Model> {
  tracing::debug!("param: {:?}", id);
  let db = light_common::axum_util::DB.get().expect("db error");
  let mut active_model = param.0.into_active_model();
  if let sea_orm::ActiveValue::NotSet = active_model.id {
    active_model.id = sea_orm::ActiveValue::Set(id);
  }
  light_common::axum_util::CommonResponse::from_result(Entity::update(active_model).exec(db).await)
}
async fn delete_by_id<'a>(
  axum::extract::Path(id): axum::extract::Path<Uuid>,
) -> light_common::axum_util::CommonResponse<'a, u64> {
  tracing::debug!("param: {:?}", id);
  let db = light_common::axum_util::DB.get().expect("db error");
  light_common::axum_util::CommonResponse::from_result(
    Entity::delete_by_id(id)
      .exec(db)
      .await
      .map(|rlt| rlt.rows_affected),
  )
}

async fn delete<'a>(
  param: axum::extract::Json<TmpModel>,
) -> light_common::axum_util::CommonResponse<'a, u64> {
  tracing::debug!("param: {:?}", param);
  let db = light_common::axum_util::DB.get().expect("db error");
  if let Some(id) = param.id {
    return light_common::axum_util::CommonResponse::from_result(
      Entity::delete_by_id(id)
        .exec(db)
        .await
        .map(|rlt| rlt.rows_affected),
    );
  }
  let delete_sts = TmpModel::build_delete_sts(param.0);

  light_common::axum_util::CommonResponse::from_result(
    delete_sts.exec(db).await.map(|rlt| rlt.rows_affected),
  )
}

async fn query<'a>(
  axum::extract::Query(params): axum::extract::Query<TmpModel>,
) -> light_common::axum_util::CommonResponse<'a, Vec<Model>> {
  tracing::debug!("params: {:?}", params);
  let db = light_common::axum_util::DB.get().expect("db error");
  light_common::axum_util::CommonResponse::from_result(params.query(db).await)
}

async fn create<'a>(
  json: axum::extract::Json<TmpModel>,
) -> light_common::axum_util::CommonResponse<'a, Model> {
  tracing::debug!("json: {:?}", json);
  let db = light_common::axum_util::DB.get().expect("db error");
  light_common::axum_util::CommonResponse::from_result(json.0.insert(db).await)
}

async fn create_form<'a>(
  form: axum::extract::Form<TmpModel>,
) -> light_common::axum_util::CommonResponse<'a, Model> {
  tracing::debug!("form: {:?}", form);
  let db = light_common::axum_util::DB.get().expect("db error");
  light_common::axum_util::CommonResponse::from_result(form.0.insert(db).await)
}
