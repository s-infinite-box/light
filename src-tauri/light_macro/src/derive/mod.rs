use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

pub(crate) fn enhanced_model(input: TokenStream) -> TokenStream {
  let DeriveInput {
    attrs,
    generics,
    vis,
    ident,
    data,
  } = parse_macro_input!(input);

  todo!()
}
