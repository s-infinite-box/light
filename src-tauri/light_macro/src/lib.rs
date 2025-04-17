#![recursion_limit = "1024"]

/// ### 宏项目创建
/// 1. 宏需要单独的crate
/// 2. 添加依赖
/// 3. Cargo.toml 的lib 添加 proc-macro = true
/// 4. 在lib.rs创建入口函数
///
/// ### 宏编写
/// 1. 设计要实现的内容
/// 2. 设计入口token
/// 3. 设计token解析结构体
/// 4. 编写解析函数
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

// bang 宏注解
#[proc_macro]
pub fn entity_exp(input: TokenStream) -> TokenStream {
  bang::entity_exp(input)
}
