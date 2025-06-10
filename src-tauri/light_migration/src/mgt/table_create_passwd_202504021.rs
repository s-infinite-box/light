use sea_orm_migration::prelude::*;

pub struct Migration;
impl MigrationName for Migration {
  fn name(&self) -> &str {
    "table_create_passwd_202504021" // Make sure this matches with the file name
  }
}


#[derive(Iden)]
pub enum Passwd {
  /// 用户名
  Username,
  /// 密码
  Password,
  /// 分类信息ID
  Category,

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
          .table(Passwd::Table)
          .if_not_exists()
          // 表字段
          .col(ColumnDef::new(Passwd::Username).string().comment("用户名"))
          .col(ColumnDef::new(Passwd::Password).string().not_null().comment("密码"))
          .col(ColumnDef::new(Passwd::Category).string().not_null().comment("分类信息ID"))
          // 公共字段 todo 抽象到公共枚举
          .col(ColumnDef::new(Passwd::Id).uuid().not_null().primary_key().comment("主键"))
          .col(ColumnDef::new(Passwd::CreatedDate).date_time().not_null().comment("创建时间"))
          .col(ColumnDef::new(Passwd::CreatedBy).string().not_null().comment("创建操作所在主机"))
          .col(ColumnDef::new(Passwd::UpdatedDate).date_time().not_null())
          .col(ColumnDef::new(Passwd::UpdatedBy).string().not_null())
          .col(ColumnDef::new(Passwd::IsDelete).integer().not_null())
          .to_owned(),
      )
      .await
  }

  async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    manager
      .drop_table(Table::drop().table(Passwd::Table).to_owned())
      .await
  }
}
