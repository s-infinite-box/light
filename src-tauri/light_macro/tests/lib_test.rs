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

#[test]
fn test_init_id() {
  InsertModel::new();
  UpdateModel::new()
}
