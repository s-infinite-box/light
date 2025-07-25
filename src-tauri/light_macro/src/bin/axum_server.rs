use light_macro::DeriveLightModel;
use sea_orm::entity::prelude::*;
use sea_orm::prelude::async_trait::async_trait;
use sea_orm::Database;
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
  tracing_subscriber::fmt()
    .with_max_level(tracing::Level::TRACE)
    .with_test_writer()
    .init();
  let db: DatabaseConnection = sea_orm::Database::connect("sqlite::memory:")
    .await
    .expect("db connect error");
  // let db1: &'static DatabaseConnection = Box::leak(Box::new(db));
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

fn expend_route<T>(
  path: String,
  input: axum::Router<T>,
  method_router: axum::routing::MethodRouter<T>,
) -> axum::Router<T>
where
  T: Clone + Send + Sync + 'static,
{
  tracing::info!("route add method path: {}", path);
  input.route(path.as_str(), method_router)
}

macro_rules! test_parse_error {
  (
            $route:expr,
            $method:expr,
            $handle:expr $(,)?
        ) => {
    $route.route()
    let url_params = create_url_params($params);
    let actual_error_kind = <$ty>::deserialize(PathDeserializer::new(&url_params))
      .unwrap_err()
      .kind;
    assert_eq!(actual_error_kind, $expected_error_kind);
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
  input = expend_route(
    url_prefix.clone().add("/create_form"),
    input,
    axum::routing::post(create_form),
  );
  input = expend_route(
    url_prefix.clone().add("/create"),
    input,
    axum::routing::post(create),
  );
  input = expend_route(
    url_prefix.clone().add("/query"),
    input,
    axum::routing::get(query),
  );
  input = expend_route(
    url_prefix.clone().add("/delete"),
    input,
    axum::routing::delete(delete),
  );
  input
}

async fn delete<'a>(
  axum::extract::Path(param): axum::extract::Path<TmpModel>,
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
  let delete_sts = TmpModel::build_delete_sts(param);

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
