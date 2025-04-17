#![recursion_limit = "1024"]

/// ### 宏项目创建
/// 1. 宏需要单独的crate
/// 2. 添加依赖
/// 3. Cargo.toml 的lib 添加 proc-macro = true
/// 4. 在lib.rs创建入口函数
///
/// ### bang宏编写
/// 1. 设计要实现的内容
/// 2. 设计入口token
/// 3. 设计token解析结构体，impl Parse的parse方法
/// 4. 实现宏函数
extern crate proc_macro;
extern crate proc_macro2;
extern crate quote;
extern crate syn;
mod bang;

const COMMON_COLUMN: [&str; 6] = [
  "id",
  "created_date",
  "created_by",
  "updated_date",
  "updated_by",
  "is_delete",
];
use proc_macro::TokenStream;
use proc_macro2::Ident;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Error, Token, Type, parse_macro_input};

/// 实现函数
/// ```rust
/// pub use uuid::Uuid;
/// pub struct Model {
///  pub id: Uuid,
/// }
/// // 宏生成一下代码
/// //impl Model {
/// //  pub fn init_id(&mut self){
/// //      self.id = Uuid::new_v4();
/// //  }
/// //}
/// ```

// bang 宏注解
#[proc_macro]
pub fn init_id(input: TokenStream) -> TokenStream {
  let InitId { model, field } = parse_macro_input!(input as InitId);

  let expanded = quote! {
    impl #model {
      pub fn init_id(&mut self){
          self.#field = Uuid::new_v4();
            println!("hi, bang macro!! ")
      }
    }
  };
  TokenStream::from(expanded)
}
/// 宏语法定义
/// init_id!{ Model::id }
struct InitId {
  pub model: Type,
  pub field: Ident,
}

// 实现Parse
impl Parse for InitId {
  fn parse(input: ParseStream) -> Result<Self, Error> {
    let model: Type = input.parse()?;
    input.parse::<Token![:]>()?;
    let field: Ident = input.parse()?;
    Ok(InitId { model, field })
  }
}
