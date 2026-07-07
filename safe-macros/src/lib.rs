use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Data};

#[proc_macro_attribute]
pub fn safe_props(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let struct_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let fields = if let Data::Struct(data) = &input.data {
        &data.fields
    } else {
        panic!("safe_props only works on structs");
    };

    let builder_name = syn::Ident::new(&format!("{}Builder", struct_name), struct_name.span());
    let mut builder_fields = Vec::new();
    let mut default_assigns = Vec::new();
    let mut field_names = Vec::new();
    let mut field_types = Vec::new();

    for field in fields.iter() {
        let ident = field.ident.as_ref().unwrap();
        let ty = &field.ty;
        let _has_default = field.attrs.iter().any(|attr| attr.path().is_ident("props"));
        builder_fields.push(quote! { #ident: Option<#ty> });
        default_assigns.push(quote! { #ident: None });
        field_names.push(ident);
        field_types.push(ty);
    }

    let expanded = quote! {
        #input

        impl #impl_generics #struct_name #ty_generics #where_clause {
            pub fn builder() -> #builder_name #ty_generics {
                #builder_name::default()
            }
        }

        #[derive(Default)]
        pub struct #builder_name #ty_generics #where_clause {
            #(#builder_fields),*
        }

        impl #impl_generics #builder_name #ty_generics #where_clause {
            #(
                pub fn #field_names(mut self, value: #field_types) -> Self {
                    self.#field_names = Some(value);
                    self
                }
            )*

            pub fn build(self) -> #struct_name #ty_generics {
                #struct_name {
                    #(#field_names: self.#field_names.unwrap_or_default()),*
                }
            }
        }
    };

    TokenStream::from(expanded)
}
