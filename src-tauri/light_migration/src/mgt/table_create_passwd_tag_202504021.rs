use sea_orm_migration::prelude::*;

pub struct Migration;
impl MigrationName for Migration {
  fn name(&self) -> &str {
    "table_create_passwd_tag_202504021"
  }
}

#[derive(Iden)]
pub enum PasswdTag {
  /// 密码ID
  PasswdID,
  /// 标签ID
  TagID,

  /// !--公共字段--!
  Table,
  Id,
  /// 创建时间
  CreatedDate,
  /// 创建操作所在主机
  CreatedBy,
  /// 更新时间
  UpdatedDate,
  /// 更新操作所在主机
  UpdatedBy,
  /// 1：已删，0：未删
  IsDelete,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
  async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    manager
      .create_table(
        Table::create()
          .table(PasswdTag::Table)
          .if_not_exists()
          // 表字段
          .col(ColumnDef::new(PasswdTag::TagID).string().not_null())
          .col(ColumnDef::new(PasswdTag::PasswdID).string().not_null())
          // 公共字段
          .col(
            ColumnDef::new(PasswdTag::Id)
              .uuid()
              .not_null()
              .primary_key(),
          )
          .col(
            ColumnDef::new(PasswdTag::CreatedDate)
              .date_time()
              .not_null(),
          )
          .col(ColumnDef::new(PasswdTag::CreatedBy).string().not_null())
          .col(
            ColumnDef::new(PasswdTag::UpdatedDate)
              .date_time()
              .not_null(),
          )
          .col(ColumnDef::new(PasswdTag::UpdatedBy).string().not_null())
          .col(ColumnDef::new(PasswdTag::IsDelete).integer().not_null())
          .to_owned(),
      )
      .await
  }

  async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    manager
      .drop_table(Table::drop().table(PasswdTag::Table).to_owned())
      .await
  }
}
