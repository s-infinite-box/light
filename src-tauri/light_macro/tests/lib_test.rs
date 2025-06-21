use light_macro::DeriveLightModel;

#[derive(Clone, Debug, PartialEq, Eq, DeriveLightModel)]
pub struct Model {
  pub name: String,
  pub id: String,
  pub created_date: String,
  pub created_by: String,
  pub updated_date: String,
  pub updated_by: String,
  pub is_delete: i32,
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
fn test_init_id() {
  let tmp_m = TmpModel::new();
  println!()
}
