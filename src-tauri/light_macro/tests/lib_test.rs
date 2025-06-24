use light_macro::DeriveLightModel;
use sea_orm::entity::prelude::*;
use sea_orm::prelude::async_trait::async_trait;
use sea_orm::{DatabaseBackend, ExecResult, IntoActiveModel, NotSet, Set, Statement};
use serde::{Deserialize, Serialize};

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
fn test_macro() {
  let db = light_common::conf::get_sqlite_conn().expect("connect db failed");
  let rt = &light_common::constants::RUN_TIEM;
  let exec_res: ExecResult = rt.block_on(async {
    db.execute(Statement::from_string(
      DatabaseBackend::Sqlite,
      r"
create table  IF NOT EXISTS macro_test(
    name         varchar,
    id           uuid_text     not null
        primary key,
    created_date datetime_text not null,
    created_by   varchar       not null,
    updated_date datetime_text not null,
    updated_by   varchar       not null,
    is_delete    integer       not null
);",
    ))
    .await
    .expect("drop db failed")
  });

  let tmp_m = TmpModel::new();
  let insert_model = TmpModel::new_insert_model(Some("name".into()));
  let a_model = insert_model.into_active_model();
  let res = rt.block_on(async {
    a_model.clone().insert(&db).await.expect("insert failed")
  });
  println!("{:?}", &res);
  let _ = rt.block_on(async {
    let mut a_model_clone = res.into_active_model();
    a_model_clone.name = Set(Some("name_clone".into()));
    let mut model_rlt = a_model_clone.clone().save(&db).await.expect("save failed");
    let mut tmp_model = TmpModel::default();
    tmp_model.id = Some(model_rlt.id.into_value().expect("id is none").expect(""));
    tmp_model.into_active_model().clone().save(&db).await.expect("save failed")
  });
  rt.block_on(async {
    // None 入表测试
    let tmp_model = TmpModel::new_insert_model(None);
    tmp_model.into_active_model().save(&db).await.expect("save failed")
  });
  
  println!()
}

#[test]
fn test() {
  let insert_model = TmpModel::new_insert_model(Some("name".into()));
  let mut  clone = insert_model.clone();
  clone.id = Some(Uuid::new_v4());
  println!("{:?}", clone);
  println!("{:?}", insert_model)
}
