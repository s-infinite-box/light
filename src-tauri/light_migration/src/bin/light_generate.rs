use light_common::conf::get_sqlite_db_url;
use light_migration::get_entity_path;
use sea_orm_cli::DateTimeCrate;
use sea_orm_codegen::{EntityTransformer, EntityWriterContext, OutputFile, WithPrelude, WithSerde};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Sqlite, SqlitePool};
use std::error::Error;
use std::{fs, io::Write, path::Path, process::Command, str::FromStr};
use url::Url;

/**
# 根据数据库表生成实体类
## 在 **[`get_entity_path()`]** 方法修改实体类生成路径
*/
#[tokio::main]
async fn main() {
  tracing_subscriber::fmt()
    .with_max_level(tracing::Level::TRACE)
    .with_test_writer()
    .init();
  let url = get_sqlite_db_url().expect("get db url error");
  tracing::info!("{}", url);

  light_run_generate_command().await.unwrap();
}

pub async fn light_run_generate_command() -> Result<(), Box<dyn Error>> {
  //  看源码这个配置貌似没有实际效果
  let compact_format = true;
  //  Generate entity file of expanded format
  let expanded_format = true;
  //  Generate entity file of frontend format
  let frontend_format = false;

  let include_hidden_tables = false;
  // 表名集合 如果为空则生成所有表
  let tables = vec![];
  // 忽略哪些表
  let ignore_tables = vec!["seaql_migrations".to_owned(), "macro_test".to_owned()];
  let max_connections = 15;
  let acquire_timeout = 30;
  // 输出目录
  let output_dir = get_entity_path();
  // 数据库schema，sqlite用不上
  let database_schema = None;
  // 数据库连接
  let database_url = get_sqlite_db_url().expect("get db url error");
  // 生成prelude.rs 简化引用, 类似= pub use super==user==Entity as User;
  let with_prelude = "all".to_owned();
  // 序列化 both：同时添加序列化和反序列化
  let with_serde = "both".to_owned();
  let serde_skip_deserializing_primary_key = false;
  let serde_skip_hidden_column = false;
  let with_copy_enums = true;
  // 时间框架
  let date_time_crate = DateTimeCrate::Chrono;
  // 实体类创建lib.rs or mod.rs
  let lib = false;
  // 拓展derives
  let model_extra_derives = vec!["light_macro::DeriveLightModel".to_owned()];
  let enum_extra_derives = vec![];
  // 拓展attributes
  let model_extra_attributes = vec![];
  let enum_extra_attributes = vec![];
  //  GraphQL
  let seaography = false;
  //  类似拦截器 true会生成一个空实现
  let impl_active_model_behavior = false;

  // ## 参数结束 开始处理 ##

  // The database should be a valid URL that can be parsed
  // protocol://username:password@host/database_name
  let url = Url::parse(&database_url)?;

  // Make sure we have all the required url components
  //
  // Missing scheme will have been caught by the Url::parse() call
  // above
  let is_sqlite = url.scheme() == "sqlite";

  // Closures for filtering tables
  let filter_tables = |table: &String| -> bool { tables.is_empty() || tables.contains(table) };

  let filter_hidden_tables = |table: &str| -> bool {
    if include_hidden_tables {
      true
    } else {
      !table.starts_with('_')
    }
  };

  let filter_skip_tables = |table: &String| -> bool { !ignore_tables.contains(table) };

  let _database_name = if !is_sqlite {
    // The database name should be the first element of the path string
    //
    // Throwing an error if there is no database name since it might be
    // accepted by the database without it, while we're looking to dump
    // information from a particular database
    let database_name = url
      .path_segments()
      .unwrap_or_else(|| {
        panic!(
          "There is no database name as part of the url path: {}",
          url.as_str()
        )
      })
      .next()
      .unwrap();

    // An empty string as the database name is also an error
    if database_name.is_empty() {
      panic!(
        "There is no database name as part of the url path: {}",
        url.as_str()
      );
    }

    database_name
  } else {
    Default::default()
  };

  let (schema_name, table_stmts) = match url.scheme() {
    "mysql" => {
      use sea_schema::mysql::discovery::SchemaDiscovery;
      use sqlx::MySql;

      println!("Connecting to MySQL ...");
      let connection =
        sqlx_connect::<MySql>(max_connections, acquire_timeout, url.as_str(), None).await?;
      println!("Discovering schema ...");
      let schema_discovery = SchemaDiscovery::new(connection, _database_name);
      let schema = schema_discovery.discover().await?;
      let table_stmts = schema
        .tables
        .into_iter()
        .filter(|schema| filter_tables(&schema.info.name))
        .filter(|schema| filter_hidden_tables(&schema.info.name))
        .filter(|schema| filter_skip_tables(&schema.info.name))
        .map(|schema| schema.write())
        .collect();
      (None, table_stmts)
    }
    "sqlite" => {
      use sea_schema::sqlite::discovery::SchemaDiscovery;
      println!("Connecting to SQLite ...");
      // let sqlite_connect_options = url.parse::<SqliteConnectOptions>().expect("");
      // let connection = sqlite_connect_options.connect().await?;
      let options = SqliteConnectOptions::from_str(database_url.as_str())?.create_if_missing(true);
      let connection = SqlitePool::connect_with(options)
        .await
        .expect("sqlite connect error");
      // let connection =
      //   sqlx_connect::<Sqlite>(max_connections, acquire_timeout, url.as_str(), None).await?;
      println!("Discovering schema ...");
      let schema_discovery = SchemaDiscovery::new(connection);
      let schema = schema_discovery
        .discover()
        .await?
        .merge_indexes_into_table();
      let table_stmts = schema
        .tables
        .into_iter()
        .filter(|schema| filter_tables(&schema.name))
        .filter(|schema| filter_hidden_tables(&schema.name))
        .filter(|schema| filter_skip_tables(&schema.name))
        .map(|schema| schema.write())
        .collect();
      (None, table_stmts)
    }
    "postgres" | "postgresql" => {
      use sea_schema::postgres::discovery::SchemaDiscovery;
      use sqlx::Postgres;

      println!("Connecting to Postgres ...");
      let schema = database_schema.as_deref().unwrap_or("public");
      let connection =
        sqlx_connect::<Postgres>(max_connections, acquire_timeout, url.as_str(), Some(schema))
          .await?;
      println!("Discovering schema ...");
      let schema_discovery = SchemaDiscovery::new(connection, schema);
      let schema = schema_discovery.discover().await?;
      let table_stmts = schema
        .tables
        .into_iter()
        .filter(|schema| filter_tables(&schema.info.name))
        .filter(|schema| filter_hidden_tables(&schema.info.name))
        .filter(|schema| filter_skip_tables(&schema.info.name))
        .map(|schema| schema.write())
        .collect();
      (database_schema, table_stmts)
    }
    _ => unimplemented!("{} is not supported", url.scheme()),
  };
  println!("... discovered.");

  let writer_context = EntityWriterContext::new(
    expanded_format,
    frontend_format,
    WithPrelude::from_str(&with_prelude).expect("Invalid prelude option"),
    WithSerde::from_str(&with_serde).expect("Invalid serde derive option"),
    with_copy_enums,
    date_time_crate.into(),
    schema_name,
    lib,
    serde_skip_deserializing_primary_key,
    serde_skip_hidden_column,
    model_extra_derives,
    model_extra_attributes,
    enum_extra_derives,
    enum_extra_attributes,
    seaography,
    impl_active_model_behavior,
  );
  let output = EntityTransformer::transform(table_stmts)?.generate(&writer_context);

  let dir = Path::new(&output_dir);
  fs::create_dir_all(dir)?;

  for OutputFile { name, content } in output.files.iter() {
    let file_path = dir.join(name);
    println!("Writing {}", file_path.display());
    let mut file = fs::File::create(file_path)?;
    file.write_all(content.as_bytes())?;
  }

  // Format each of the files
  for OutputFile { name, .. } in output.files.iter() {
    let exit_status = Command::new("rustfmt").arg(dir.join(name)).status()?; // Get the status code
    if !exit_status.success() {
      // Propagate the error if any
      return Err(format!("Fail to format file `{name}`").into());
    }
  }
  Ok(())
}

async fn sqlx_connect<DB>(
  max_connections: u32,
  acquire_timeout: u64,
  url: &str,
  schema: Option<&str>,
) -> Result<sqlx::Pool<DB>, Box<dyn Error>>
where
  DB: sqlx::Database,
  for<'a> &'a mut <DB as sqlx::Database>::Connection: sqlx::Executor<'a>,
{
  let mut pool_options = sqlx::pool::PoolOptions::<DB>::new()
    .max_connections(max_connections)
    .acquire_timeout(core::time::Duration::from_secs(acquire_timeout));
  // Set search_path for Postgres, E.g. Some("public") by default
  // MySQL & SQLite connection initialize with schema `None`
  if let Some(schema) = schema {
    let sql = format!("SET search_path = '{schema}'");
    pool_options = pool_options.after_connect(move |conn, _| {
      let sql = sql.clone();
      Box::pin(async move {
        sqlx::Executor::execute(conn, sql.as_str())
          .await
          .map(|_| ())
      })
    });
  }
  pool_options.connect(url).await.map_err(Into::into)
}
