use sea_orm_migration::prelude::*;

pub struct Migration;
impl MigrationName for Migration {
  fn name(&self) -> &str {
    "table_create_dict_202504021"
  }
}

#[derive(Iden)]
pub enum Dict {
  /// 类型
  Type,
  /// 名称
  Name,
  /// 内容
  Value,

  /// !--公共字段--!
  Table,
  Id,
  /// 创建时间
  CreatedData,
  /// 创建操作所在主机
  CreatedBy,
  /// 更新时间
  UpdatedData,
  /// 更新操作所在主机
  UpdatedBy,
  /// 1：已删，0：未删
  IsDelete,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
  async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    // https://www.sea-ql.org/SeaORM/docs/migration/writing-migration/#schema-mutation-methods
    manager
      .create_table(
        Table::create()
          .table(Dict::Table)
          .if_not_exists()
          // 表字段
          .col(ColumnDef::new(Dict::Type).string())
          .col(ColumnDef::new(Dict::Name).string().not_null())
          .col(ColumnDef::new(Dict::Value).string())
          // 公共字段
          .col(ColumnDef::new(Dict::Id).uuid().not_null().primary_key())
          .col(ColumnDef::new(Dict::CreatedData).date_time().not_null())
          .col(ColumnDef::new(Dict::CreatedBy).string().not_null())
          .col(ColumnDef::new(Dict::UpdatedData).date_time().not_null())
          .col(ColumnDef::new(Dict::UpdatedBy).string().not_null())
          .col(ColumnDef::new(Dict::IsDelete).integer().not_null())
          .to_owned(),
      )
      .await?;
    Ok(())
  }

  async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    manager
      .drop_table(Table::drop().table(Dict::Table).to_owned())
      .await
  }
}
