#![recursion_limit = "1024"]

extern crate light_common;
/// ### 宏项目创建
/// 1. 宏需要单独的crate
/// 2. 添加依赖
/// 3. Cargo.toml 的lib 添加 proc-macro = true
/// 4. 在lib.rs创建入口函数
///
/// ### bang宏编写 proc_macro
/// 1. 设计要实现的内容
/// 2. 设计入口token
/// 3. 设计token解析结构体，impl Parse的parse方法
/// 4. 实现宏函数
/// ### derive宏 proc_macro_derive
/// 1. 设计要实现的内容
/// 2. 利用syn库解析被注解的内容
/// 3. 实现宏
///
// 引入宏crate
extern crate proc_macro;
extern crate proc_macro2;
extern crate quote;
extern crate syn;

mod bang;
mod derive;
use crate::derive::expand_light_model;
use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

const INSERT_COLUMN: [&str; 6] = [
  "id",
  "created_date",
  "created_by",
  "is_delete",
  "updated_date",
  "updated_by",
];

const UPDATE_COLUMN: [&str; 2] = ["updated_date", "updated_by"];

// bang 宏注解
#[proc_macro]
pub fn init_id(input: TokenStream) -> TokenStream {
  bang::init_id(input)
}

#[proc_macro_derive(DeriveLightModel)]
pub fn enhanced_model(input: TokenStream) -> TokenStream {
  let DeriveInput {
    attrs: _attrs,
    generics: _generics,
    vis: _vis,
    ident,
    data,
  } = parse_macro_input!(input);
  match expand_light_model(ident, data) {
    Ok(ts) => ts.into(),
    Err(e) => e.to_compile_error().into(),
  }
}
