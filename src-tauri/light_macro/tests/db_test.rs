use light_common::axum_util;
use light_common::axum_util::Pagination;
use light_macro::DeriveLightModel;
use sea_orm::entity::prelude::*;
use sea_orm::{DatabaseBackend, DeleteResult, QueryTrait, Statement, Unchanged};
use serde::{Deserialize, Serialize};

/// ## 测试Derive宏：DeriveLightModel
/// 主要使用此test完成数据交互逻辑的开发\测试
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

pub struct TestStc {
  pub name: Option<String>,
}

impl TestStc {
  pub fn new() -> Self {
    Self { name: None }
  }
}

#[test]
fn test_expand_model_save() {
  let (db, rt) = init_test();
  let tmp_model = LightModel::new();
  rt.block_on(async {
    let active_model = tmp_model.save(&db).await.expect("save failed");
    if let ActiveModel {
      id: Unchanged(id),
      created_date: Unchanged(created_date),
      created_by: Unchanged(created_by),
      is_delete: Unchanged(is_delete),
      ..
    } = active_model
    {
      let new_name = "new_update_model---".to_string();
      let model = LightModel::new_update_model(
        Some(new_name.clone()),
        id,
        created_date,
        created_by,
        is_delete,
      )
      .save(&db)
      .await
      .expect("save failed");
      assert_eq!(model.name, Unchanged(Some(new_name)));
    }
  })
}

#[test]
fn test_expand_model_del() {
  let (db, rt) = init_test();
  let tmp_model = LightModel::new();
  rt.block_on(async {
    let active_model = tmp_model.save(&db).await.expect("save failed");
    if let ActiveModel {
      id: Unchanged(id), ..
    } = active_model
    {
      let delete_rlt: DeleteResult = LightModel {
        id: Some(id),
        ..LightModel::default()
      }
      .delete(&db)
      .await
      .expect("delete failed");
      assert_eq!(delete_rlt.rows_affected, 1);
    }
  });
}

#[test]
fn test_expand_model_build_query() {
  let (db, rt) = init_test();
  let mut a_model = LightModel::new_insert_model(Some("ame".into()));
  a_model.created_by = Some("HT-WIN1".into());
  // a_model.created_date = Some(chrono::Local::now().naive_local());
  let select = a_model.clone().build_find_sts();
  let result = rt.block_on(async { select.all(&db).await.unwrap() });
  println!("len:{}, result:{:?}", result.len(), result);
  a_model.name = Some(None);
  let sql = a_model
    .build_find_sts()
    .build(DatabaseBackend::Sqlite)
    .to_string();
  println!("sql:{}", sql);
}

#[test]
fn test_expand_model_find() {
  let (db, rt) = init_test();
  let a_model = LightModel::new_insert_model(Some("name".into()));

  // 先存一条
  let res = rt.block_on(async {
    a_model
      .clone()
      .into_active_model()
      .insert(&db)
      .await
      .expect("insert failed")
  });
  rt.block_on(async {
    // let rlt = a_model.page(&db, 1, 10).await;
    let mut tmp_model = a_model.clone();
    tmp_model.id = Some(res.id);
    // 分页查
    let result = tmp_model.clone().page(&db, 1, 10).await;
    if let Ok((rlt, totel_page, totel_count)) = result {
      println!("totel_page:{totel_page}, totel_count:{totel_count}");
      println!("{:?}", rlt);
    }
    let (data, totel_page, totel_count) = tmp_model.clone().page(&db, 1, 10).await.expect("");
    axum_util::Pagination::new(data, totel_page, totel_count);
    let result1: Result<Pagination<serde_json::Value>, DbErr> = tmp_model
      .clone()
      .page(&db, 1, 10)
      .await
      .map(|(data, totel_page, totel_count)| {
        axum_util::Pagination::new(data, totel_page, totel_count)
      });
    // 查询所有
    let rr = a_model.clone().query_all(&db).await;
    if let Ok(rr1) = rr {
      println!("query_all: {:?}", rr1);
    }

    let rr = tmp_model.clone().query(&db).await;
    if let Ok(rr1) = rr {
      println!("query rr1: {:?}", rr1);
    }

    //
    println!()
  })
}

#[test]
fn pagenation() {
  let (db, rt) = init_test();
  let test =
    || -> Result<light_common::axum_util::Pagination<serde_json::Value>, sea_orm::DbErr> {
      rt.block_on(async move {
        let a_model = LightModel::new_insert_model(Some("name".into()));
        a_model
          .clone()
          .page(&db, 1, 10)
          .await
          .map(|(data, totel_page, totel_count)| {
            axum_util::Pagination::new(data, totel_page, totel_count)
          })
      })
    };
}

#[test]
fn test_expand_model_into_insert() {
  let (db, rt) = init_test();
  LightModel::new();
  let insert_model = LightModel::new_insert_model(Some("name".into()));
  let a_model = insert_model.into_active_model();
  let res = rt.block_on(async { a_model.clone().insert(&db).await.expect("insert failed") });
  // 验证自动注入字段
  assert_eq!(res.is_delete, 0);
  assert_ne!(res.id.to_string().len(), 0);
}

#[test]
fn test_expand_model_into_save() {
  let (db, rt) = init_test();
  // save入表
  let model = rt.block_on(async {
    let tmp_model = LightModel::new_insert_model(None);
    tmp_model
      .into_active_model()
      .save(&db)
      .await
      .expect("save failed")
  });
  // name 应为None
  assert_eq!(model.name, Unchanged(None));
  // save 更新
  rt.block_on(async {
    if let ActiveModel {
      id: Unchanged(id),
      created_date: Unchanged(created_date),
      created_by: Unchanged(created_by),
      is_delete: Unchanged(is_delete),
      ..
    } = model
    {
      let model = LightModel::new_update_model(
        Some("new_update_model".into()),
        id,
        created_date,
        created_by,
        is_delete,
      )
      .into_active_model()
      .save(&db)
      .await
      .expect("save failed");
      return model;
    }
    panic!("save failed")
  });
  println!()
}

#[test]
fn test_expand_model_into_delete() {
  let (db, rt) = init_test();
  // save入表
  rt.block_on(async {
    let mut tmp_model = LightModel::new_insert_model(None);
    let model = tmp_model
      .clone()
      .into_active_model()
      .save(&db)
      .await
      .expect("save failed");
    if let Unchanged(id) = model.id {
      tmp_model.id = Some(id);
      let delete_result = tmp_model.into_active_model().delete(&db).await;
      println!("delete_result: {:?}", delete_result)
    }
  });
}

fn init_test() -> (DatabaseConnection, &'static tokio::runtime::Runtime) {
  tracing_subscriber::fmt()
    .with_max_level(tracing::Level::TRACE)
    .with_test_writer()
    .init();
  let db = light_common::conf::get_sqlite_conn().expect("connect db failed");
  let rt = &light_common::constants::RUN_TIEM;
  rt.block_on(async {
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

#[test]
fn test() {
  let insert_model = LightModel::new_insert_model(Some("name".into()));
  let mut clone = insert_model.clone();
  clone.id = Some(Uuid::new_v4());
  println!("{:?}", clone);
  println!("{:?}", insert_model)
}
