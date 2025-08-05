use syn::{parse_macro_input, ItemStruct, FieldsNamed};
use quote::{quote, format_ident};
use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn todo_fields(_attr : TokenStream, item : TokenStream) -> TokenStream {
    let mut ast: ItemStruct = parse_macro_input!(item as ItemStruct);

    let FieldsNamed { named, .. } = match &mut ast.fields {
        syn::Fields::Named(fields)=>fields,
        _=> panic!("Only named fields are supported"),
    };

    let mut new_fields = Vec::new();

    for field in named.iter() {
        let old_field_name = field.ident.as_ref().unwrap();

        let field_ty = &field.ty;

        let new_field_name = format_ident!("TodoApp_{}", old_field_name);

        let new_field = quote! {
            #new_field_name : #field_ty
        };

        new_fields.push(new_field);
    };


    let struct_name = &ast.ident;

    let generated = quote! {
        struct #struct_name {
            #(#new_fields, )*
        }
    };

    generated.into()
}