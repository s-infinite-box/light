use light_macro::DeriveLightModel;
use sea_orm::entity::prelude::*;
use sea_orm::prelude::async_trait::async_trait;
use sea_orm::Set;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Default, Debug, DeriveEntity)]
pub struct Entity;

impl EntityName for Entity {
  fn table_name(&self) -> &str {
    "passwd"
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
  pub name: String,
  pub id: String,
  pub created_date: String,
  pub created_by: String,
  pub updated_date: String,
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

#[async_trait]
impl ActiveModelBehavior for ActiveModel {}

pub struct TestStc {
  pub name: Option<String>,
}

impl TestStc {
  pub fn new() -> Self {
    Self { name: None }
  }
}

#[test]
fn test_init_id() {
  let tmp_m = TmpModel::new();
  let insert_model = TmpModel::new_insert_model("name".into());
  let a_model = insert_model.into_active_model();
  println!("{:?}", a_model);
  println!()
}
