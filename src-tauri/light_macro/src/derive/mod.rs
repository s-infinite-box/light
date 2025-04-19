use proc_macro::TokenStream;
use proc_macro2::Ident;
use quote::{quote, quote_spanned};
use syn::{Data, DataStruct, DeriveInput, Fields, parse_macro_input, Field};
use syn::punctuated::IntoIter;

pub fn expand_light_model(
  ident: Ident,
  data: Data,
) -> syn::Result<proc_macro2::TokenStream> {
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
fn derive_light_model(ident: &Ident, fields: IntoIter<Field>) -> syn::Result<proc_macro2::TokenStream> {

  todo!()
}
