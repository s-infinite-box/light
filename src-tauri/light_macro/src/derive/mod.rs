mod util;

use crate::derive::util::{escape_rust_keyword, trim_starting_raw_identifier};
use crate::{INSERT_COLUMN, UPDATE_COLUMN};
use heck::ToUpperCamelCase;
use light_common::constants::EXPAND_MODEL_NAME;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::punctuated::{IntoIter, Punctuated};
use syn::token::Comma;
use syn::PathArguments::AngleBracketed;
use syn::{
  Data, DataStruct, Expr, Field, Fields, GenericArgument, LitStr, Meta, PathSegment, Type, TypePath,
};

/// ### 实现功能
/// 1. 创建拓展结构体，可以直接作为
/// 2. 创建更新结构体，没有update相关公共字段
/// 3. 实现方法
///     - new方法
///     - 序列化/反序列化，string,json
///     - model转换
/// 4. 为ActiveModel，实现ActiveModelBehavior，可以添加一些公共的更新前后缀方法
/// 是否可以公用DeriveActiveModel宏
///
pub fn expand_light_model(ident: Ident, data: Data) -> syn::Result<TokenStream> {
  // including ignored fields
  let all_fields = match data {
    Data::Struct(DataStruct {
      fields: Fields::Named(named),
      ..
    }) => named.named,
    _ => {
      return Ok(quote_spanned! {
          ident.span() => compile_error!("you can only derive DeriveActiveModel on structs");
      });
    }
  }
  .into_iter();

  let mut rlt = quote!();
  let expand_model_name = format_ident!("{}", EXPAND_MODEL_NAME.to_string());
  // 生成拓展结构体代码
  rlt = expand_model(rlt, all_fields.clone(), expand_model_name.clone())?;
  // ActiveModelBehavior 公共实现，
  rlt = common_proc(rlt);
  // axum
  rlt = axum_expand(rlt, expand_model_name.clone());
  Ok(rlt)
}

fn axum_expand(input: TokenStream, expand_model_name: Ident) -> TokenStream {
  quote!(
    #input

    use sea_orm::IntoActiveModel;

    impl axum::response::IntoResponse for Model {
      fn into_response(self) -> axum::response::Response {
          serde_json::to_string(&self).unwrap().into_response()
      }
    }

    pub fn add_route(r: axum::Router<sea_orm::DatabaseConnection>, path: &str) -> axum::Router<sea_orm::DatabaseConnection>{
      if path.is_empty(){
        panic!("path is empty")
      }
      r.route(path,axum::routing::post(create_by_form))
    }

    pub async fn create_by_form(
      state: axum::extract::State<sea_orm::DatabaseConnection>,
      form: axum::extract::Form<#expand_model_name>,
    ) -> Result<Model, (axum::http::StatusCode, String)> {
      let db: &DatabaseConnection = &state;
      let rlt = form.0.into_active_model().insert(db).await;
      match rlt {
        Ok(rlt) => Ok(rlt),
        Err(e) => {
          tracing::error!("create_by_form err; err:{:?}", e);
          Err((axum::http::StatusCode::FORBIDDEN, "创建失败:".into()))
        }
      }
    }
  )
}

/// [`expand_model`]
/// - fields 新结构字段信息
/// - s_name 新结构体名称
fn expand_model(
  input: TokenStream,
  fields: IntoIter<Field>,
  expand_model_name: Ident,
) -> syn::Result<TokenStream> {
  // 全部字段name
  let (all_field, all_ty) = filter_field(&fields, [].as_slice());
  // INSERT字段
  let (insert_fields, insert_ty) = filter_field(&fields, INSERT_COLUMN.as_slice());
  // UPDATE字段
  let (update_fields, update_ty) = filter_field(&fields, UPDATE_COLUMN.as_slice());
  // 字段类型区分 Option 和 string，用于查询条件构建
  let mut option_string_fields: Vec<Ident> = vec![];
  let mut option_string_fields_colum_name: Vec<Ident> = vec![];
  let mut option_oth_fields: Vec<Ident> = vec![];
  let mut option_oth_fields_colum_name: Vec<Ident> = vec![];
  let mut no_option_string_fields: Vec<Ident> = vec![];
  let mut no_option_string_fields_colum_name: Vec<Ident> = vec![];
  let mut no_option_oth_fields: Vec<Ident> = vec![];
  let mut no_option_oth_fields_colum_name: Vec<Ident> = vec![];
  // 所有字段对应colum枚举的类型名，转为大驼峰，并且处理了字段上的属性宏
  let _: Vec<Ident> = fields
    .clone()
    .map(|field| {
      let ident = field.ident.as_ref().unwrap().to_string();
      let ident = trim_starting_raw_identifier(ident).to_upper_camel_case();
      let ident = escape_rust_keyword(ident);
      let mut ident = format_ident!("{}", &ident);
      // 下面逻辑是sea-orm处理结构体field上属性宏的逻辑，暂时保留
      field
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("sea_orm"))
        .try_for_each(|attr| {
          attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("enum_name") {
              let litstr: LitStr = meta.value()?.parse()?;
              ident = syn::parse_str(&litstr.value()).unwrap();
            } else {
              // Reads the value expression to advance the parse stream.
              // Some parameters, such as `primary_key`, do not have any value,
              // so ignoring an error occurred here.
              let _: Option<Expr> = meta.value().and_then(|v| v.parse()).ok();
            }
            Ok(())
          })
        })?;

      if let Type::Path(p) = &field.ty {
        let (p_segment, idt) = get_type_ident(&p);
        // Option
        if idt == "Option" {
          if let AngleBracketed(sub_type) = &p_segment.arguments
            && let Some(ga) = sub_type.args.get(0)
            && let GenericArgument::Type(ty) = ga
            && let Type::Path(p) = ty
            && let (_, idt) = get_type_ident(&p)
            && idt == "String"
          {
            option_string_fields.push(field.ident.clone().expect("field ident must exist"));
            option_string_fields_colum_name.push(ident.clone())
          } else {
            option_oth_fields.push(field.ident.clone().expect("field ident must exist"));
            option_oth_fields_colum_name.push(ident.clone())
          }
        }
        // 非 Option
        else {
          if idt == "String" {
            no_option_string_fields.push(field.ident.clone().expect("field ident must exist"));
            no_option_string_fields_colum_name.push(ident.clone())
          } else {
            no_option_oth_fields.push(field.ident.clone().expect("field ident must exist"));
            no_option_oth_fields_colum_name.push(ident.clone())
          }
        }
      }
      Ok::<Ident, syn::Error>(ident)
    })
    .collect::<Result<_, _>>()?;

  Ok(quote!(
    #input
    #[doc = " Generated by light_macros"]
    #[derive(Clone, Debug, PartialEq,Eq,Serialize,Deserialize)]
    pub struct #expand_model_name {
        #(
            pub #all_field: Option<#all_ty>
        ),*
    }
    use sea_orm::PaginatorTrait;
    use serde_json::Value;
    #[automatically_derived]
    #[doc = " Generated by light_macros"]
    impl #expand_model_name {
      #[doc = "Get a model with a None Field"]
      pub fn new() -> Self {
        Self {
          #(
            #all_field: None
          ),*
        }
      }

      #[doc = "Get a model with a None Field"]
      pub fn init() -> Self {
        Self::new()
      }

      pub fn from_active_model(active_model: ActiveModel) -> Self {
        let mut em = Self::new();
        #(
          match active_model.#all_field {
            sea_orm::ActiveValue::Set(arg) | sea_orm::ActiveValue::Unchanged(arg) => em.#all_field = Some(arg),
            _ => {}
          }
        )*
        em
      }

      pub fn from_model(model: Model) -> Self {
        let mut em = Self::new();
        #(
          em.#all_field = Some(model.#all_field);
        )*
        em
      }

      #[doc = ""]
      pub fn new_insert_model(#(#insert_fields: #insert_ty),*) -> Self {
        let mut insert_model = #expand_model_name::new();
        #(
          insert_model.#insert_fields = Some(#insert_fields);
        )*
        insert_model
      }

      pub fn new_update_model(#(#update_fields: #update_ty),*) -> Self {
        let mut update_model = #expand_model_name::new();
        #(
          update_model.#update_fields = Some(#update_fields);
        )*
        update_model
      }

      pub fn into_active_model(self) -> ActiveModel {
        let mut active_model = ActiveModel {
            #(#all_field: sea_orm::ActiveValue::NotSet),*
        };
        #(
          if let Some(vv) = self.#all_field{
            active_model.#all_field = sea_orm::ActiveValue::Set(vv.clone());
          }
        )*
        active_model
      }

      pub async fn save<C>(self, db: &C) -> Result<ActiveModel, DbErr>
      where
        C: sea_orm::entity::prelude::ConnectionTrait,
      {
        self.into_active_model()
          .save(db)
          .await
      }

      pub async fn insert<C>(self, db: &C) -> Result<Model, DbErr>
      where
        C: sea_orm::entity::prelude::ConnectionTrait,
      {
        self.into_active_model()
          .insert(db)
          .await
      }

      #[doc = r"
      根据TMP的字段值构建查询条件
      None ==> is Null
      String ==> Like
      other ==> eq"]
      pub fn build_find_sts(self) -> (Select<Entity>) {
        let mut select = Entity::find();
        // 非Option字段 非string字段，精确匹配
        #(
          if let Some(vv) = self.#no_option_oth_fields {
            select = select.filter(Column::#no_option_oth_fields_colum_name.eq(vv));
          }
        )*
        // 非Option字段 string字段，模糊匹配
        #(
          if let Some(vv) = self.#no_option_string_fields {
            select = select.filter(Column::#no_option_string_fields_colum_name.contains(vv));
          }
        )*
        // Option<!String>
        #(
          if let Some(vv) = self.#option_oth_fields {
            match vv {
              Some(vvv) => {
                select = select.filter(Column::#option_oth_fields_colum_name.eq(vvv));
              }
              None => {
                select = select.filter(Column::#option_oth_fields_colum_name.is_null());
              }
            }
          }
        )*
        // Option<String>
        #(
          if let Some(vv) = self.#option_string_fields {
            match vv {
              Some(vvv) => {
                select = select.filter(Column::#option_string_fields_colum_name.contains(vvv));
              }
              None => {
                select = select.filter(Column::#option_string_fields_colum_name.is_null());
              }
            }
          }
        )*
        select
      }

      #[doc = r"
      根据TMP的字段值构建查询条件
      None ==> is Null
      String ==> Like
      other ==> eq"]
      pub fn build_delete_sts(self) -> (sea_orm::DeleteMany<Entity>) {
        let mut sts = sea_orm::Delete::many(Entity);
        // 非Option字段 非string字段，精确匹配
        #(
          if let Some(vv) = self.#no_option_oth_fields {
            sts = sts.filter(Column::#no_option_oth_fields_colum_name.eq(vv));
          }
        )*
        // 非Option字段 string字段，模糊匹配
        #(
          if let Some(vv) = self.#no_option_string_fields {
            sts = sts.filter(Column::#no_option_string_fields_colum_name.contains(vv));
          }
        )*
        // Option<!String>
        #(
          if let Some(vv) = self.#option_oth_fields {
            match vv {
              Some(vvv) => {
                sts = sts.filter(Column::#option_oth_fields_colum_name.eq(vvv));
              }
              None => {
                sts = sts.filter(Column::#option_oth_fields_colum_name.is_null());
              }
            }
          }
        )*
        // Option<String>
        #(
          if let Some(vv) = self.#option_string_fields {
            match vv {
              Some(vvv) => {
                sts = sts.filter(Column::#option_string_fields_colum_name.contains(vvv));
              }
              None => {
                sts = sts.filter(Column::#option_string_fields_colum_name.is_null());
              }
            }
          }
        )*
        sts
      }


      /// 分页查询
      pub async fn page<C>(self,
        db: &C,
        current_page: u64,
        page_count: u64,
      ) -> Result<(Vec<Value>, u64, u64), DbErr>
      where
        C: sea_orm::entity::prelude::ConnectionTrait,
      {
        let select = Self::build_find_sts(self);
        // Setup paginator
        let paginator = select.into_json().paginate(db, page_count);
        // 总页数和总条数
        let pages_and_item = paginator.num_items_and_pages().await?;
        // Fetch paginated posts
        let page_data = paginator.fetch_page(current_page - 1).await?;
        Ok((page_data, pages_and_item.number_of_pages, pages_and_item.number_of_items))
      }

      pub async fn query<C>(self,
        db: &C,
      ) -> Result<Vec<Model>, DbErr>
      where
        C: sea_orm::entity::prelude::ConnectionTrait,
      {
        Self::build_find_sts(self).all(db).await
      }

      pub async fn query_all<C>(self,
        db: &C,
      ) -> Result<Vec<Model>, DbErr>
      where
        C: sea_orm::entity::prelude::ConnectionTrait,
      {
        Entity::find().all(db).await
      }


      pub async fn delete<C>(self, db: &C) -> Result<sea_orm::DeleteResult, DbErr>
      where
        C: sea_orm::entity::prelude::ConnectionTrait,
      {
        if let Some(id) = self.id {
          return light_common::axum_util::CommonResponse::from_result(
            Entity::delete_by_id(id)
              .exec(db)
              .await
          );
        }
        TmpModel::build_delete_sts(self).exec(db).await
      }

    }

    #[automatically_derived]
    impl std::default::Default for #expand_model_name {
        fn default() -> Self {
            #expand_model_name::new()
        }
    }



  ))
}

/// 获取类型
fn get_type_ident(p: &&TypePath) -> (PathSegment, String) {
  let path = &p.path;
  let punctuated = &path.segments;
  let p_segment = punctuated
    .get(0)
    .expect("first path segment must be a raw identifier");
  let idt = p_segment.ident.to_string();
  (p_segment.clone(), idt)
}

fn common_proc(input: TokenStream) -> TokenStream {
  quote!(
    #input
    #[automatically_derived]
    #[async_trait]
    impl sea_orm::entity::prelude::ActiveModelBehavior for ActiveModel {
      fn new() -> Self {
        <Self as ActiveModelTrait>::default()
      }
      async fn before_save<C>(mut self, db: &C, insert: bool) -> Result<Self, DbErr>
      where
        C: ConnectionTrait,
      {
        if let sea_orm::ActiveValue::NotSet = self.updated_date {
          self.updated_date = sea_orm::ActiveValue::Set(chrono::Local::now().naive_local());
        }
        if let sea_orm::ActiveValue::NotSet = self.updated_by {
          self.updated_by = sea_orm::ActiveValue::Set(light_common::constants::HOSTNAME.clone());
        }
        if insert {
          if let sea_orm::ActiveValue::NotSet = self.created_date {
            self.created_date = sea_orm::ActiveValue::Set(chrono::Local::now().naive_local());
          }
          if let sea_orm::ActiveValue::NotSet = self.created_by {
            self.created_by = sea_orm::ActiveValue::Set(light_common::constants::HOSTNAME.clone());
          }
          if let sea_orm::ActiveValue::NotSet = self.id {
            self.id = sea_orm::ActiveValue::Set(Uuid::new_v4());
          }
          if let sea_orm::ActiveValue::NotSet = self.is_delete {
            self.is_delete = sea_orm::ActiveValue::Set(0);
          }
        }

        println!("!!!before_save, ActiveModelTrait: {:?}", self);
        Ok(self)
      }

      async fn after_save<C>(
        model: <Self::Entity as EntityTrait>::Model,
        db: &C,
        insert: bool,
      ) -> Result<<Self::Entity as EntityTrait>::Model, DbErr>
      where
        C: ConnectionTrait,
      {
        println!("###after_save, model: {:?}", model);
        Ok(model)
      }

      async fn before_delete<C>(self, _db: &C) -> Result<Self, DbErr>
      where
        C: ConnectionTrait,
      {
        println!("###before_delete, model: {:?}", self);
        Ok(self)
      }

      async fn after_delete<C>(self, db: &C) -> Result<Self, DbErr>
      where
        C: ConnectionTrait,
      {
        println!("###after_delete, model: {:?}", self);
        Ok(self)
      }
    }
  )
}

fn filter_field(fields: &IntoIter<Field>, filter_arr: &[&str]) -> (Vec<Ident>, Vec<Type>) {
  // 过滤
  let vv = fields
    .clone()
    .filter(|field| !filter_arr.contains(&field.clone().ident.unwrap().to_string().as_str()))
    .into_iter();
  // 字段名,类型
  (
    vv.clone()
      .map(|f| format_ident!("{}", f.ident.unwrap().to_string()))
      .collect(),
    vv.map(|Field { ty, .. }| ty).collect(),
  )
}

/// ### 字段属性处理
/// ```rust
/// use sea_orm::entity::prelude::*;
/// use serde::{Deserialize, Serialize};
/// #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
/// #[sea_orm(table_name = "posts")]
/// pub struct Model {
///    #[sea_orm(primary_key)]
///    #[serde(skip_deserializing)]
///    pub id: i32,
///    pub title: String,
///    #[sea_orm(column_type = "Text")]
///    pub text: String,
/// }
/// ```
#[allow(unused_variables)]
pub(crate) fn _field_not_ignored(field: &Field) -> bool {
  // 迭代所有属性
  for attr in field.attrs.iter() {
    // 属性key
    if let Some(ident) = attr.path().get_ident() {
      if ident != "sea_orm" {
        continue;
      }
    }
    // 没有属性
    else {
      continue;
    }
    // 解析属性值
    if let Ok(list) = attr.parse_args_with(Punctuated::<Meta, Comma>::parse_terminated) {
      for meta in list.iter() {
        if let Meta::Path(path) = meta {
          if let Some(name) = path.get_ident() {
            if name == "ignore" {
              return false;
            }
          }
        }
      }
    }
  }
  true
}
