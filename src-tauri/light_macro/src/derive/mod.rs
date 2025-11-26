pub mod util;

use crate::derive::util::{escape_rust_keyword, trim_starting_raw_identifier};
use crate::{INSERT_COLUMN, UPDATE_COLUMN};
use heck::ToUpperCamelCase;
use light_common::constants::EXPAND_MODEL_NAME;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::PathArguments::AngleBracketed;
use syn::punctuated::{IntoIter, Punctuated};
use syn::token::Comma;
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
    use std::ops::Add;
    use sea_orm::IntoActiveModel;

    #[automatically_derived]
    impl axum::response::IntoResponse for Model {
      fn into_response(self) -> axum::response::Response {
          serde_json::to_string(&self).unwrap().into_response()
      }
    }

    /// ### expand model common api:
    ///     {url_prefix}{mode_name}/create_form      post
    ///     {url_prefix}{mode_name}/create           post
    ///     {url_prefix}{mode_name}/query            get
    ///     {url_prefix}{mode_name}/page             get
    ///     {url_prefix}{mode_name}/delete           delete
    ///     {url_prefix}{mode_name}/delete_by_id{id} delete
    ///     {url_prefix}{mode_name}/update_by_id{id} patch
    #[automatically_derived]
    pub fn app<T>(input: Option<axum::Router<T>>, url_prefix: Option<&str>) -> axum::Router<T>
    where
      T: Clone + Send + Sync + 'static,
    {
      let mut url_prefix: String = url_prefix.unwrap_or("").to_owned();
      if !url_prefix.ends_with("/") {
        url_prefix = url_prefix.add("/");
      }
      url_prefix = url_prefix.add(Entity::default().table_name());
      tracing::debug!("url_prefix: {}", url_prefix);
      let mut input = input.unwrap_or_else(|| axum::Router::new());
      light_common::expend_axum_route! {
        input,
        url_prefix.clone().add("/create_form").as_str(),
        post,
        create_form
      }
      light_common::expend_axum_route! {
        input,
        url_prefix.clone().add("/create").as_str(),
        post,
        create
      }
      light_common::expend_axum_route! {
        input,
        url_prefix.clone().add("/query").as_str(),
        get,
        query
      }
      light_common::expend_axum_route! {
        input,
        url_prefix.clone().add("/page").as_str(),
        get,
        page
      }
      light_common::expend_axum_route! {
        input,
        url_prefix.clone().add("/delete").as_str(),
        delete,
        delete
      }
      light_common::expend_axum_route! {
        input,
        url_prefix.clone().add("/delete_by_id/{id}").as_str(),
        delete,
        delete_by_id
      }
      light_common::expend_axum_route! {
        input,
        url_prefix.clone().add("/update_by_id/{id}").as_str(),
        patch,
        update
      }
      input
    }

    pub async fn update<'a>(
      axum::extract::Path(id): axum::extract::Path<Uuid>,
      param: axum::extract::Json<#expand_model_name>,
    ) -> light_common::axum_util::CommonResponse<'a, Model> {
      tracing::debug!("param: {:?}", id);
      let db = light_common::axum_util::DB.get().expect("db error");
      let mut active_model = param.0.into_active_model();
      if let sea_orm::ActiveValue::NotSet = active_model.id {
        active_model.id = sea_orm::ActiveValue::Set(id);
      }
      light_common::axum_util::CommonResponse::from_result(Entity::update(active_model).exec(db).await)
    }

    #[automatically_derived]
    pub async fn delete_by_id<'a>(
      axum::extract::Path(id): axum::extract::Path<Uuid>,
    ) -> light_common::axum_util::CommonResponse<'a, u64> {
      tracing::debug!("param: {:?}", id);
      let db = light_common::axum_util::DB.get().expect("db error");
      light_common::axum_util::CommonResponse::from_result(
        Entity::delete_by_id(id)
          .exec(db)
          .await
          .map(|rlt| rlt.rows_affected),
      )
    }

    #[automatically_derived]
    pub async fn delete<'a>(
      param: axum::extract::Json<#expand_model_name>,
    ) -> light_common::axum_util::CommonResponse<'a, u64> {
      tracing::debug!("param: {:?}", param);
      let db = light_common::axum_util::DB.get().expect("db error");
      if let Some(id) = param.id {
        return light_common::axum_util::CommonResponse::from_result(
          Entity::delete_by_id(id)
            .exec(db)
            .await
            .map(|rlt| rlt.rows_affected),
        );
      }
      let delete_sts = #expand_model_name::build_delete_sts(param.0);

      light_common::axum_util::CommonResponse::from_result(
        delete_sts.exec(db).await.map(|rlt| rlt.rows_affected),
      )
    }

    #[automatically_derived]
    pub async fn page<'a>(
      axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
    ) -> light_common::axum_util::CommonResponse<'a, light_common::axum_util::Pagination<serde_json::Value>> {
      tracing::debug!("params: {:?}", params);
      let mut current_page = 1u64;
      if let Some(current_page_str) = params.get("current_page") {
        current_page = current_page_str.parse().unwrap();
      }
      let mut page_count = 10u64;
      if let Some(page_count_str) = params.get("page_count") {
        page_count = page_count_str.parse().unwrap();
      }
      let db = light_common::axum_util::DB.get().expect("db error");

      let tmp: #expand_model_name = light_common::axum_util::parse(params).unwrap_or_else(|e| {
        tracing::warn!("parse params err, build def; err: {}", e);
        #expand_model_name::default()
      });
      light_common::axum_util::CommonResponse::from_result(
        tmp.page(db, current_page, page_count).await.map(|(data, totel_page, totel_count)| {
          light_common::axum_util::Pagination::new(data, totel_page, totel_count)
        })
      )
    }

    #[automatically_derived]
    pub async fn query<'a>(
      axum::extract::Query(params): axum::extract::Query<#expand_model_name>,
    ) -> light_common::axum_util::CommonResponse<'a, Vec<Model>> {
      tracing::debug!("params: {:?}", params);
      let db = light_common::axum_util::DB.get().expect("db error");
      light_common::axum_util::CommonResponse::from_result(params.query(db).await)
    }

    #[automatically_derived]
    pub async fn create<'a>(
      json: axum::extract::Json<#expand_model_name>,
    ) -> light_common::axum_util::CommonResponse<'a, Model> {
      tracing::debug!("json: {:?}", json);
      let db = light_common::axum_util::DB.get().expect("db error");
      light_common::axum_util::CommonResponse::from_result(json.0.insert(db).await)
    }

    #[automatically_derived]
    pub async fn create_form<'a>(
      form: axum::extract::Form<#expand_model_name>,
    ) -> light_common::axum_util::CommonResponse<'a, Model> {
      tracing::debug!("form: {:?}", form);
      let db = light_common::axum_util::DB.get().expect("db error");
      light_common::axum_util::CommonResponse::from_result(form.0.insert(db).await)
    }


  ) // quote end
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
      根据TMP的字段值构建删除条件，注意，删除语句全部为精确匹配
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
        // 非Option字段 string字段，精确匹配
        #(
          if let Some(vv) = self.#no_option_string_fields {
            sts = sts.filter(Column::#no_option_string_fields_colum_name.eq(vv));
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
                sts = sts.filter(Column::#option_string_fields_colum_name.eq(vvv));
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
          return Entity::delete_by_id(id).exec(db).await
        }
        #expand_model_name::build_delete_sts(self).exec(db).await
      }
    }

    #[automatically_derived]
    impl std::default::Default for #expand_model_name {
      fn default() -> Self {
          #expand_model_name::new()
      }
    }

  )) // quote END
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
    #[sea_orm::prelude::async_trait::async_trait]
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
