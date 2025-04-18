use proc_macro::TokenStream;
use proc_macro2::Ident;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{parse_macro_input, Error, Token, Type};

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
