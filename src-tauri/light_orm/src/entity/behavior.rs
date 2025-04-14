use crate::entity::passwd::ActiveModel as Passwd;
use sea_orm::prelude::async_trait::async_trait;
use sea_orm::{ActiveModelBehavior, ActiveModelTrait, ConnectionTrait, DbErr, EntityTrait};

#[async_trait]
pub trait LightActiveModelBehavior: ActiveModelBehavior {
  /// Create a new ActiveModel with default values. Also used by `Default::default()`.
  fn new() -> Self {
    <Self as ActiveModelTrait>::default()
  }

  /// Will be called before `ActiveModel::insert`, `ActiveModel::update`, and `ActiveModel::save`
  async fn before_save<C>(self, db: &C, insert: bool) -> Result<Self, DbErr>
  where
    C: ConnectionTrait,
  {
    println!("before_save, ActiveModelTrait: {:?}", self);
    Ok(self)
  }

  /// Will be called after `ActiveModel::insert`, `ActiveModel::update`, and `ActiveModel::save`
  async fn after_save<C>(
    model: <Self::Entity as EntityTrait>::Model,
    db: &C,
    insert: bool,
  ) -> Result<<Self::Entity as EntityTrait>::Model, DbErr>
  where
    C: ConnectionTrait,
  {
    println!("before_save, model: {:?}", model);
    Ok(model)
  }

  /// Will be called before `ActiveModel::delete`
  async fn before_delete<C>(self, db: &C) -> Result<Self, DbErr>
  where
    C: ConnectionTrait,
  {
    Ok(self)
  }

  /// Will be called after `ActiveModel::delete`
  async fn after_delete<C>(self, db: &C) -> Result<Self, DbErr>
  where
    C: ConnectionTrait,
  {
    Ok(self)
  }
}

impl LightActiveModelBehavior for Passwd {}
