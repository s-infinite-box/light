use proc_macro2::Ident;
use quote::{quote, quote_spanned};
use syn::punctuated::{IntoIter, Punctuated};
use syn::token::Comma;
use syn::{Data, DataStruct, Field, Fields, Meta};

pub fn expand_light_model(ident: Ident, data: Data) -> syn::Result<proc_macro2::TokenStream> {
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

  let derive_light_model = derive_light_model(&ident, all_fields.clone())?;

  Ok(quote!(
      #derive_light_model
  ))
}

/// ### 实现功能
/// 1. 创建insert结构体，没有所有公共字段
/// 2. 创建更新结构体，没有update相关公共字段
/// 3. 实现方法
///   - new方法
///   - 序列化/反序列化，string,json
///   - model转换
/// 4. 为ActiveModel，实现ActiveModelBehavior，可以添加一些公共的更新前后缀方法
/// 是否可以公用DeriveActiveModel宏
fn derive_light_model(
  ident: &Ident,
  fields: IntoIter<Field>,
) -> syn::Result<proc_macro2::TokenStream> {
  todo!()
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
pub(crate) fn field_not_ignored(field: &Field) -> bool {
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
