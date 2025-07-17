use axum::extract::Query;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::routing::{get, post};
use axum::Router;
use light_macro::DeriveLightModel;
use sea_orm::entity::prelude::*;
use sea_orm::prelude::async_trait::async_trait;
use sea_orm::{DatabaseBackend, DeleteResult, Statement};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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

fn init_test() -> (DatabaseConnection, &'static tokio::runtime::Runtime) {
  tracing_subscriber::fmt()
    .with_max_level(tracing::Level::TRACE)
    .with_test_writer()
    .init();
  let db = light_common::conf::get_sqlite_conn().expect("connect db failed");
  let rt = &light_common::constants::RUN_TIEM;
  futures::executor::block_on(async {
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
    .expect("drop db failed")
  });
  (db, rt)
}

#[derive(Copy, Clone, Debug, EnumIter)]
pub enum Relation {}
impl RelationTrait for Relation {
  fn def(&self) -> RelationDef {
    panic!("No RelationDef")
  }
}

#[tokio::main]
async fn main() {
  let (db, _) = init_test();

  let app = Router::new();
  // let app: Router<DatabaseConnection> = add_route(app, None);
  let app: Router<DatabaseConnection> = add_route(app, "/api/macro")
    .route("/", get(|| async { "Hello, this is axum!" }))
    .route(
      "/api/create_form",
      post(
        /*
        curl --location --request POST 'http://127.0.0.1:8989/api/macro' \
          --data-urlencode 'name=ttt' \
          --data-urlencode 'id=ead0f477-0000-1111-2222-fe7d15892058'
        */
        async |_: axum::extract::State<DatabaseConnection>,
               form: axum::extract::Form<TmpModel>|
               -> Result<axum::extract::Json<TmpModel>, (axum::http::StatusCode, String)> {
          println!("{:?}", form);
          Ok(axum::extract::Json(form.0))
        },
      ),
    )
    .route(
      /*
      curl --location --request POST 'http://127.0.0.1:8989/api/create_json' \
        --header 'Content-Type: application/json' \
        --data-raw '{
            "name": "123"
        }'
      */
      "/api/create_json",
      post(
        async |_: axum::extract::State<DatabaseConnection>,
               json: axum::extract::Json<TmpModel>|
               -> Result<axum::extract::Json<TmpModel>, (axum::http::StatusCode, String)> {
          println!("{:?}", json);
          Ok(axum::extract::Json(json.0))
        },
      ),
    )
    .route(
      /*
      curl --location --request GET 'http://127.0.0.1:8989/api/query_map?a=1&b=2&c=3&d=true'
      */
      "/api/query_map",
      get(
        async |_: axum::extract::State<DatabaseConnection>,
               Query(params): Query<HashMap<String, String>>|
               -> Result<axum::extract::Json<HashMap<String, String>>, (StatusCode, ())> {
          tracing::trace!("params: {:?}", params);
          Ok(axum::extract::Json(params))
        },
      ),
    )
    .route(
      "/api/query_struct",
      get(
        /*
        curl --location --request GET 'http://127.0.0.1:8989/api/query_struct?d=true&name=123123123'
        */
        async |_: axum::extract::State<DatabaseConnection>,
               Query(params): Query<TmpModel>|
               -> Result<axum::extract::Json<TmpModel>, (StatusCode, ())> {
          tracing::trace!("params: {:?}", params);
          Ok(axum::extract::Json(params))
        },
      ),
    )
    .route(
      /*

      */
      "/api/redirect",
      get(
        /*
        curl --location --request GET 'http://127.0.0.1:8989/api/redirect' --header 'a: 1'
        */
        async |mut headers: HeaderMap| -> (StatusCode, HeaderMap, ()) {
          tracing::trace!("headers: {:?}", headers);
          //设置cookie，blog_url为cookie的key
          headers.insert(
            axum::http::header::SET_COOKIE,
            HeaderValue::from_str("cookie-key=cookie-value").unwrap(),
          );

          //重设LOCATION，跳到新页面
          headers.insert(
            axum::http::header::LOCATION,
            HeaderValue::from_str("https://www.bing.com/").unwrap(),
          );
          (StatusCode::FOUND, headers, ())
        },
      ),
    );

  tracing::trace!("route: {:?}", app);
  let url = "0.0.0.0:8989";
  let listener = tokio::net::TcpListener::bind(url).await.unwrap();
  tracing::debug!("listen on {}", url);
  axum::serve(listener, app.with_state(db))
    .await
    .expect("err start web server");
}
