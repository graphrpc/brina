use crate::{
  AllocatorMode, DefaultGuard, EmitOptions, FieldKind, FlavorPlan, MessageForm, Plan, PlanError,
  PlanItem, bare_ident,
};
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned as _;

/// A backend for one entry in a checked plan's flavor list.
pub(crate) trait FlavorEmitter {
  fn emit(
    &self,
    plan: &Plan,
    flavor: &FlavorPlan,
    options: &EmitOptions,
  ) -> Result<TokenStream, PlanError>;
}

/// Emits the common declarations and the selected flavor implementations.
/// The caller owns the original Rust declaration.
pub fn emit_impls(plan: &Plan, options: &EmitOptions) -> Result<TokenStream, PlanError> {
  plan.require_full()?;
  let mut output = natural_field_checks(plan, options);
  output.extend(common(plan, options));
  for flavor in plan.flavors() {
    output.extend(flavor.backend().emit(plan, flavor, options)?);
  }
  Ok(output)
}

fn natural_field_checks(plan: &Plan, options: &EmitOptions) -> TokenStream {
  let PlanItem::Message(message) = plan.item() else {
    return TokenStream::new();
  };
  if matches!(message.form(), MessageForm::Equivalent { .. }) {
    return TokenStream::new();
  }
  let checks: Vec<_> = plan
    .fields()
    .iter()
    .filter(|field| field.kind() == FieldKind::Natural)
    .enumerate()
    .map(|(i, field)| {
      let ty = field.rust_type();
      let check_struct = format_ident!("__BrinaCheck{i}", span = Span::mixed_site());
      quote_spanned! { ty.span()=>
        #[allow(dead_code)]
        struct #check_struct(__BrinaFieldAssert<#ty>);
      }
    })
    .collect();
  if checks.is_empty() {
    return TokenStream::new();
  }
  let runtime = options.runtime();
  quote_spanned! { Span::mixed_site()=>
    #[allow(deprecated)]
    const _: () = {
      #[allow(dead_code)]
      enum __BrinaAllowedField {}
      #[allow(dead_code)]
      enum __BrinaUnsupportedEnum {}

      #[diagnostic::on_unimplemented(
        message = "`{Self}` does not implement `Message` and cannot be used as an unannotated field",
        label = "expected a message type implementing `Message`, or add a supported field attribute",
        note = "unannotated fields must be `u32`, `i64`, `bool`, `String`/`Utf8Bytes`, `Option<..>`, or a message type"
      )]
      #[allow(dead_code)]
      trait __BrinaFieldEncodable {
        type __BrinaMarker: __BrinaFieldKind<Self>;
      }
      impl<__BrinaT: #runtime::shape::Encodable<#runtime::sheer::Sheer>> __BrinaFieldEncodable for __BrinaT
      where
        <__BrinaT as #runtime::shape::Encodable<#runtime::sheer::Sheer>>::Single: __BrinaFieldKind<__BrinaT>,
      {
        type __BrinaMarker = <__BrinaT as #runtime::shape::Encodable<#runtime::sheer::Sheer>>::Single;
      }

      #[diagnostic::on_unimplemented(
        message = "`{__BrinaT}` does not implement `Message` and cannot be used as an unannotated field",
        label = "expected a message type implementing `Message`, or add a supported field attribute",
        note = "unannotated fields must be `u32`, `i64`, `bool`, `String`/`Utf8Bytes`, `Option<..>`, or a message type"
      )]
      #[allow(dead_code)]
      trait __BrinaFieldKind<__BrinaT: ?::core::marker::Sized> {
        type __BrinaAllowed: __BrinaNotEnumField<__BrinaT>;
      }
      impl<__BrinaM: #runtime::shape::Message> __BrinaFieldKind<__BrinaM> for #runtime::marker::ObjectMarker<__BrinaM> {
        type __BrinaAllowed = __BrinaAllowedField;
      }
      impl<__BrinaE: #runtime::enumeration::Enum> __BrinaFieldKind<__BrinaE> for #runtime::marker::EnumMarker<__BrinaE>
      where
        __BrinaUnsupportedEnum: __BrinaNotEnumField<__BrinaE>,
      {
        type __BrinaAllowed = __BrinaUnsupportedEnum;
      }

      #[diagnostic::on_unimplemented(
        message = "enum `{__BrinaT}` is not supported in a field yet",
        label = "a derived enum is not supported in a message field yet"
      )]
      #[allow(dead_code)]
      trait __BrinaNotEnumField<__BrinaT: ?::core::marker::Sized> {}
      impl<__BrinaT: ?::core::marker::Sized> __BrinaNotEnumField<__BrinaT> for __BrinaAllowedField {}

      #[allow(dead_code)]
      struct __BrinaFieldAssert<__BrinaT: __BrinaFieldEncodable>(::core::marker::PhantomData<__BrinaT>);

      #(#checks)*
    };
  }
}

/// Emits the Rust declaration represented by a checked plan, without implementations.
pub fn emit_declaration(plan: &Plan) -> TokenStream {
  let name = plan.ident();
  let visibility = plan.visibility();
  let fields: Vec<_> = plan.declaration_fields().collect();
  let field_docs: Vec<TokenStream> = fields
    .iter()
    .map(|field| {
      let mut out = TokenStream::new();
      if field.docs().is_empty() {
        out.extend(crate::sheer_shapes::doc_attr(&format!(
          "Field `{}`.",
          bare_ident(field.ident())
        )));
      } else {
        for line in field.docs() {
          out.extend(crate::sheer_shapes::doc_attr(line));
        }
      }
      out
    })
    .collect();
  let field_names: Vec<_> = fields.iter().map(|field| field.ident()).collect();
  let field_visibilities: Vec<_> = fields.iter().map(|field| field.visibility()).collect();
  let field_types: Vec<_> = fields.iter().map(|field| field.rust_type()).collect();
  match plan.item() {
    PlanItem::Message(message) => {
      let item_doc = crate::sheer_shapes::doc_attr(&format!("Message `{}`.", bare_ident(name)));
      let generics = message.generics();
      let where_clause = &generics.where_clause;
      quote! { #item_doc #visibility struct #name #generics #where_clause { #(#field_docs #field_visibilities #field_names: #field_types,)* } }
    }
    PlanItem::Interface(interface) => {
      let item_doc = crate::sheer_shapes::doc_attr(&format!("Interface `{}`.", bare_ident(name)));
      let generics = interface.generics();
      let where_clause = &generics.where_clause;
      quote! { #item_doc #visibility struct #name #generics #where_clause { #(#field_docs #field_visibilities #field_names: #field_types,)* } }
    }
    PlanItem::Enum(enumeration) => {
      let item_doc = crate::sheer_shapes::doc_attr(&format!("Enum `{}`.", bare_ident(name)));
      let generics = enumeration.generics();
      let where_clause = &generics.where_clause;
      let variants: Vec<_> = enumeration
        .variants()
        .iter()
        .map(variant_declaration)
        .collect();
      let open = enumeration.is_open().then(|| quote!(#[non_exhaustive]));
      quote! {
        #item_doc
        #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::marker::Copy, ::core::cmp::PartialEq, ::core::cmp::Eq)]
        #open #visibility enum #name #generics #where_clause { #(#variants,)* }
      }
    }
    PlanItem::Union(union) => {
      let item_doc = crate::sheer_shapes::doc_attr(&format!("Union `{}`.", bare_ident(name)));
      let generics = union.generics();
      let where_clause = &generics.where_clause;
      let variants: Vec<_> = union.variants().iter().map(variant_declaration).collect();
      let open = union
        .variants()
        .iter()
        .any(|variant| variant.unknown())
        .then(|| quote!(#[non_exhaustive]));
      quote! { #item_doc #open #visibility enum #name #generics #where_clause { #(#variants,)* } }
    }
  }
}

fn variant_declaration(variant: &crate::VariantPlan) -> TokenStream {
  let name = variant.ident();
  let variant_doc = crate::sheer_shapes::doc_attr(&format!("Variant `{}`.", bare_ident(name)));
  let payloads = variant.payloads();
  if payloads.is_empty() {
    quote!(#variant_doc #name)
  } else {
    quote!(#variant_doc #name(#(#payloads),*))
  }
}

pub(crate) fn default_diagnostic(
  plan: &Plan,
  guard: &DefaultGuard,
  options: &EmitOptions,
) -> Result<TokenStream, PlanError> {
  let type_name = bare_ident(plan.ident());
  let field_name = bare_ident(guard.field_name());
  let span = guard.span();
  let marker = guard.marker_type(options)?;
  let runtime = options.runtime();
  let merging = format!(
    "field `{}.{}`: a default on a merging field is incompatible with ProtobufMerge",
    type_name, field_name
  );
  let unsupported = format!(
    "field `{}.{}`: this nonmerging default form is not yet emitted",
    type_name, field_name
  );
  Ok(quote_spanned! { span=> #[allow(deprecated)] const _: () = {
    if <#marker as #runtime::marker::Marker>::MERGES { ::core::panic!(#merging) } else { ::core::panic!(#unsupported) }
  }; })
}

fn common(plan: &Plan, options: &EmitOptions) -> TokenStream {
  let PlanItem::Message(message) = plan.item() else {
    return TokenStream::new();
  };
  if matches!(message.form(), MessageForm::Equivalent { .. }) {
    return TokenStream::new();
  }
  let runtime = options.runtime();
  let name = plan.ident();
  let schema_name = bare_ident(name);
  let visibility = plan.visibility();
  let (impl_generics, type_generics, where_clause) = message.generics().split_for_impl();
  let tags = plan.tags();
  if plan.atomic() {
    let message_index = plan
      .index_name()
      .map(|index| quote!(#index))
      .unwrap_or_else(|| quote!(::core::primitive::u32));
    let index_definition = if let Some(index) = plan.index_name() {
      let fields = plan.fields();
      let variants: Vec<_> = fields
        .iter()
        .map(|field| field.index_variant().expect("field index"))
        .collect();
      let ranks: Vec<_> = fields.iter().map(|field| field.rank()).collect();
      let places = plan.tags().len() as u32;
      quote! {
        #[doc(hidden)]
        #[allow(non_camel_case_types, clippy::enum_variant_names)]
        #[derive(::core::clone::Clone, ::core::marker::Copy, ::core::fmt::Debug, ::core::cmp::Eq, ::core::hash::Hash, ::core::cmp::Ord, ::core::cmp::PartialEq, ::core::cmp::PartialOrd)]
        #visibility enum #index { #(#variants,)* }
        impl ::core::convert::From<#index> for ::core::primitive::u32 {
          fn from(__brina_value: #index) -> Self { match __brina_value { #(#index::#variants => #ranks,)* } }
        }
        impl #runtime::selector::Place for #index { const PLACES: ::core::primitive::u32 = #places; }
        impl #index {
          fn at(__brina_place: ::core::primitive::u32) -> ::core::option::Option<Self> { match __brina_place { #(#ranks => ::core::option::Option::Some(Self::#variants),)* _ => ::core::option::Option::None } }
        }
      }
    } else {
      TokenStream::new()
    };
    return quote! {
      #index_definition
      #[allow(deprecated)]
      const _: () = {
        impl #impl_generics #runtime::shape::Selectable for #name #type_generics #where_clause { type Selector = (); type Null = #runtime::shape::Never; }
        impl #impl_generics #runtime::shape::Message for #name #type_generics #where_clause {
          type Index = #message_index;
          const NAME: &'static ::core::primitive::str = #schema_name;
          const TAGS: &'static [::core::primitive::u32] = #runtime::shape::ascending(&[#(#tags),*]);
          fn selects(_: &(), _: Self::Index) -> ::core::primitive::bool { true }
        }
      };
    };
  }
  let selector = plan.selector_name().expect("projectable selector");
  let index = plan.index_name().expect("projectable index");
  let inside = matches!(message.allocator(), AllocatorMode::Any).then(|| quote!(inside));
  let size = syn::LitInt::new(&plan.selector_bytes().to_string(), name.span());
  let fields = plan.fields();
  let storage: Vec<_> = fields
    .iter()
    .map(|field| field.selector_storage().expect("selector storage"))
    .collect();
  let wants: Vec<_> = fields
    .iter()
    .map(|field| field.want_name().expect("selector query"))
    .collect();
  let sets: Vec<_> = fields
    .iter()
    .map(|field| field.set_name().expect("selector update"))
    .collect();
  let selectors: Vec<_> = fields
    .iter()
    .map(|field| field.selector_type(options).expect("selector type"))
    .collect();
  let variants: Vec<_> = fields
    .iter()
    .map(|field| field.index_variant().expect("selector index"))
    .collect();
  let ranks: Vec<_> = fields
    .iter()
    .map(|field| syn::LitInt::new(&field.rank().to_string(), field.ident().span()))
    .collect();
  let allow_single_use =
    (!message.generics().params.is_empty()).then(|| quote!(#[allow(single_use_lifetimes)]));
  let selector_doc = crate::sheer_shapes::doc_attr(&format!("Field selector for `{schema_name}`."));
  quote! {
    #runtime::message_selector! {
      #selector_doc
      #[allow(non_camel_case_types)]
      tagged #inside #visibility #selector [] #index #size {
        #(#storage #wants #sets: #selectors = #variants #ranks,)*
      }
    }
    #[allow(deprecated)]
    const _: () = {
      #allow_single_use
      impl #impl_generics #runtime::shape::Selectable for #name #type_generics #where_clause {
        type Selector = #selector;
        type Null = #runtime::shape::Never;
      }
      #allow_single_use
      impl #impl_generics #runtime::shape::Message for #name #type_generics #where_clause {
        type Index = #index;
        const NAME: &'static ::core::primitive::str = #schema_name;
        const TAGS: &'static [::core::primitive::u32] = #runtime::shape::ascending(&[#(#tags),*]);
        fn selects(__brina_selector: &Self::Selector, __brina_field: #index) -> ::core::primitive::bool { __brina_selector.contains(__brina_field) }
      }
    };
  }
}
