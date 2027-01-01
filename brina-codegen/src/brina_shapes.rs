use std::collections::BTreeSet;

use crate::{
  AllocatorMode, EmitOptions, FieldKind, FieldPlan, FieldSitePart, FlavorPlan, MessagePlan, Plan,
  PlanError, Rule, Site, bare_ident,
};
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use vitrina_codegen::{
  Families, Family, FieldIdent, FieldModel, FieldShape, GetterSpec, IntoSpec, OptionShape,
  StructModel, StructShape, Target as VitrinaTarget, ViewImpl, ViewSpec,
};

pub(crate) fn meta_name(plan: &Plan) -> proc_macro2::Ident {
  let mut name = "__brina_meta".to_string();
  while plan
    .fields()
    .iter()
    .any(|field| crate::same_name(field.ident(), name.as_str()))
  {
    name.push('_');
  }
  format_ident!("{}", name, span = Span::mixed_site())
}

pub(crate) fn doc_attr(line: &str) -> TokenStream {
  let text = if line.is_empty() {
    String::new()
  } else {
    format!(" {line}")
  };
  quote!(#[doc = #text])
}

pub(crate) fn field_docs(docs: &[String], summary: &str) -> TokenStream {
  let mut out = TokenStream::new();
  if !docs.is_empty() {
    for line in docs {
      out.extend(doc_attr(line));
    }
    out.extend(doc_attr(""));
  }
  out.extend(doc_attr(summary));
  out
}

fn ref_getters(
  item: &syn::Ident,
  loan: &syn::Ident,
  fields: &[FieldPlan],
  runtime: &syn::Path,
  partial: bool,
) -> Result<TokenStream, PlanError> {
  let field_names: BTreeSet<String> = fields
    .iter()
    .map(|field| bare_ident(field.ident()))
    .collect();
  let mut defaults = Families::new();
  defaults.push_skip(Family::Ref);
  defaults.push_skip(Family::RefMut);
  let mut model = StructModel::new(loan.clone(), StructShape::Named)
    .with_generics(syn::parse_quote!(<'a>))
    .with_vis(syn::parse_quote!(pub))
    .with_crate_path(syn::parse_quote!(#runtime::__private::vitrina))
    .with_view_impl(ViewImpl::None)
    .with_item_attr(syn::parse_quote!(#[allow(dead_code, non_snake_case)]))
    .with_defaults(defaults);
  for field in fields {
    let ident = field.ident().clone();
    let name = bare_ident(&ident);
    let ty = field.rust_type();
    let inner_ty: syn::Type = if partial {
      syn::parse_quote!(<#ty as #runtime::shape::Shape<#runtime::brina::Brina>>::PartialRefValue<'a>)
    } else {
      syn::parse_quote!(<#ty as #runtime::shape::Shape<#runtime::brina::Brina>>::Ref<'a>)
    };
    let optional = partial || field.default().is_some();
    let field_ty: syn::Type = if optional {
      syn::parse_quote!(::core::option::Option<#inner_ty>)
    } else {
      inner_ty.clone()
    };
    let natural = field.kind() == FieldKind::Natural;
    let (shape, view) = match (natural, optional) {
      (true, true) => (
        FieldShape::Option(OptionShape::new().with_inner(inner_ty)),
        ViewSpec::AsRef,
      ),
      (true, false) => (FieldShape::Plain, ViewSpec::ByRef),
      (false, _) => (FieldShape::Plain, ViewSpec::ByCopy),
    };
    let mut families = Families::new();
    families.push_getter(
      GetterSpec::new()
        .with_view(view)
        .with_common(vitrina_codegen::CommonOptions::new().with_rename(ident.clone())),
    );
    if !field_names.contains(&format!("into_{name}")) {
      families.push_into(IntoSpec::new());
    }
    model.push_field(
      FieldModel::new(FieldIdent::Named(ident), field_ty)
        .with_docs(field.docs().to_vec())
        .with_shape(shape)
        .with_families(families),
    );
  }
  model.emit_impls().map_err(|error| {
    let site = match error.site().target() {
      VitrinaTarget::Field(field) => field
        .name()
        .map(|name| Site::Field {
          name: bare_ident(name),
          part: FieldSitePart::Name,
        })
        .or_else(|| {
          fields.get(field.index()).map(|plan_field| Site::Field {
            name: bare_ident(plan_field.ident()),
            part: FieldSitePart::Name,
          })
        })
        .unwrap_or(Site::Item),
      _ => Site::Item,
    };
    PlanError::new(
      &bare_ident(item),
      site,
      Rule::VitrinaEmitter(error.to_string()),
    )
  })
}

pub(crate) fn emit(
  plan: &Plan,
  message: &MessagePlan,
  flavor: &FlavorPlan,
  options: &EmitOptions,
) -> Result<(TokenStream, TokenStream), PlanError> {
  let runtime = options.runtime();
  let name = plan.ident();
  let visibility = plan.visibility();
  let fields = plan.fields();
  let flavor_fields = flavor.fields();
  let names: Vec<_> = fields.iter().map(|field| field.ident()).collect();
  let field_vis: Vec<_> = fields.iter().map(|field| field.visibility()).collect();
  let types: Vec<_> = fields.iter().map(|field| field.rust_type()).collect();
  let name_text = bare_ident(name);
  let field_name_texts: Vec<_> = fields
    .iter()
    .map(|field| bare_ident(field.ident()))
    .collect();
  let qualified: Vec<_> = field_name_texts
    .iter()
    .map(|field| format!("{name_text}.{field}"))
    .collect();
  let any_alloc = matches!(message.allocator(), AllocatorMode::Any);
  let alloc = if any_alloc {
    quote!(__BrinaA)
  } else {
    quote!(#runtime::alloc::Global)
  };
  let complete_gen = any_alloc.then(|| quote!(<__BrinaA: #runtime::alloc::Allocator>));
  let copy_gen = any_alloc.then(|| quote!(<__BrinaA>));
  let copy_arg = any_alloc.then(|| quote!(, __BrinaA));
  let meta = meta_name(plan);
  let mut outer = TokenStream::new();
  let mut inner = TokenStream::new();

  if plan.atomic() {
    if let ::core::option::Option::Some(loan) = flavor.borrowed_shape_name() {
      inner.extend(quote! {
        impl #runtime::shape::Keep<()> for #loan<'_> {
          fn keep(&mut self, _: &(), _: &mut #runtime::limits::Budget) -> ::core::result::Result<(), #runtime::error::KeepError> { ::core::result::Result::Ok(()) }
        }
      });
    }
    inner.extend(quote! {
      impl #runtime::shape::OwnedShape for #name { type Partial = Self; type PartialValue = Self; }
      impl #runtime::shape::Keep<()> for #name {
        fn keep(&mut self, _: &(), _: &mut #runtime::limits::Budget) -> ::core::result::Result<(), #runtime::error::KeepError> { ::core::result::Result::Ok(()) }
      }
      impl #complete_gen #runtime::shape::Complete<#alloc> for #name {
        fn into_partial(self, _: &mut #runtime::limits::Budget<#alloc>) -> ::core::result::Result<Self, #runtime::error::CompleteError> { ::core::result::Result::Ok(self) }
        fn into_partial_value(self, _: &mut #runtime::limits::Budget<#alloc>) -> ::core::result::Result<::core::option::Option<Self>, #runtime::error::CompleteError> { ::core::result::Result::Ok(::core::option::Option::Some(self)) }
        fn complete(partial: Self, _: &mut #runtime::limits::Budget<#alloc>) -> ::core::result::Result<Self, #runtime::error::CompleteError> { ::core::result::Result::Ok(partial) }
        fn complete_value(partial: Self, _: &mut #runtime::limits::Budget<#alloc>) -> ::core::result::Result<Self, #runtime::error::CompleteError> { ::core::result::Result::Ok(partial) }
      }
    });
  } else if let ::core::option::Option::Some(partial) = flavor.partial_shape_name() {
    let selector = plan.selector_name().expect("partial selector");
    let partial_names: Vec<_> = flavor_fields
      .iter()
      .map(|field| field.partial_field_name().expect("partial field name"))
      .collect();
    let wants: Vec<_> = fields
      .iter()
      .map(|field| field.want_name().expect("field selector"))
      .collect();
    let complete: Vec<_> = fields.iter().zip(&partial_names).zip(&qualified).map(|((field, partial_name), qualified)| {
      let field_name = field.ident(); let ty = field.rust_type();
      match field.default() {
        ::core::option::Option::Some(path) => quote_spanned!(Span::mixed_site()=> #field_name: match __brina_partial.#partial_name { ::core::option::Option::Some(__brina_value) => <#ty as #runtime::shape::Complete<#alloc>>::complete_value(__brina_value, __brina_budget)?, ::core::option::Option::None => #path() }),
        ::core::option::Option::None => quote_spanned!(Span::mixed_site()=> #field_name: #runtime::narrow::complete_field::<#ty, _>(__brina_partial.#partial_name, #qualified, __brina_budget)?),
      }
    }).collect();
    let parts = if any_alloc {
      quote! { #runtime::message_parts! { [] #name, #partial; for [__BrinaA: #runtime::alloc::Allocator] in __BrinaA { #(#names),* } } }
    } else {
      quote! { #runtime::message_parts! { [] #name, #partial { #(#names),* } } }
    };
    let optional_traits = fields
      .iter()
      .all(|field| field.kind() != FieldKind::Natural)
      .then(|| {
        quote! {
          #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::cmp::PartialEq)]
        }
      });
    let partial_types: Vec<_> = flavor_fields
      .iter()
      .map(|field| {
        field
          .partial_field_type(options)
          .expect("partial field type")
      })
      .collect();
    let partial_doc = doc_attr(&format!("Partial form of `{name_text}`."));
    let partial_field_docs: Vec<_> = fields
      .iter()
      .zip(&field_name_texts)
      .map(|(field, field_text)| field_docs(field.docs(), &format!("Field `{field_text}`.")))
      .collect();
    outer.extend(quote! {
      #partial_doc
      #[allow(non_camel_case_types, non_snake_case, deprecated)]
      #optional_traits
      #visibility struct #partial { #(#partial_field_docs #field_vis #partial_names: #partial_types,)* }
    });
    let nested: Vec<_> = fields
      .iter()
      .zip(&partial_types)
      .filter(|(field, _)| field.kind() == FieldKind::Natural)
      .map(|(_, ty)| ty)
      .collect();
    if !nested.is_empty() {
      let partial_text = bare_ident(partial);
      let partial_name_texts: Vec<_> = partial_names
        .iter()
        .map(|ident| bare_ident(ident))
        .collect();
      inner.extend(quote_spanned! { Span::mixed_site()=>
        #[allow(single_use_lifetimes)]
        impl ::core::clone::Clone for #partial where #(for<'__brina_x> #nested: ::core::clone::Clone,)* {
          fn clone(&self) -> Self { Self { #(#partial_names: ::core::clone::Clone::clone(&self.#partial_names),)* } }
        }
        #[allow(single_use_lifetimes)]
        impl ::core::cmp::PartialEq for #partial where #(for<'__brina_x> #nested: ::core::cmp::PartialEq,)* {
          fn eq(&self, __brina_other: &Self) -> ::core::primitive::bool { true #(&& ::core::cmp::PartialEq::eq(&self.#partial_names, &__brina_other.#partial_names))* }
        }
        #[allow(single_use_lifetimes)]
        impl ::core::fmt::Debug for #partial where #(for<'__brina_x> #nested: ::core::fmt::Debug,)* {
          fn fmt(&self, __brina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { let mut __brina_d = __brina_f.debug_struct(#partial_text); #(__brina_d.field(#partial_name_texts, &self.#partial_names);)* __brina_d.finish() }
        }
      });
    }
    inner.extend(quote_spanned! { Span::mixed_site()=>
      impl #runtime::shape::OwnedShape for #name { type Partial = #partial; type PartialValue = #partial; }
      impl #complete_gen #runtime::shape::Complete<#alloc> for #name {
        fn into_partial(self, __brina_budget: &mut #runtime::limits::Budget<#alloc>) -> ::core::result::Result<#partial, #runtime::error::CompleteError> {
          ::core::result::Result::Ok(#partial { #(#partial_names: #runtime::shape::Complete::into_partial_value(self.#names, __brina_budget)?),* })
        }
        fn into_partial_value(self, __brina_budget: &mut #runtime::limits::Budget<#alloc>) -> ::core::result::Result<::core::option::Option<#partial>, #runtime::error::CompleteError> {
          #runtime::shape::Complete::into_partial(self, __brina_budget).map(::core::option::Option::Some)
        }
        fn complete(__brina_partial: #partial, __brina_budget: &mut #runtime::limits::Budget<#alloc>) -> ::core::result::Result<Self, #runtime::error::CompleteError> {
          ::core::result::Result::Ok(Self { #(#complete,)* })
        }
        fn complete_value(__brina_partial: #partial, __brina_budget: &mut #runtime::limits::Budget<#alloc>) -> ::core::result::Result<Self, #runtime::error::CompleteError> {
          <Self as #runtime::shape::Complete<#alloc>>::complete(__brina_partial, __brina_budget)
        }
      }
      #parts
      impl #runtime::shape::Keep<#selector> for #partial {
        fn keep(&mut self, __brina_selector: &#selector, __brina_budget: &mut #runtime::limits::Budget) -> ::core::result::Result<(), #runtime::error::KeepError> {
          #(#runtime::narrow::keep_field(&mut self.#partial_names, __brina_selector.#wants(), __brina_budget)?;)* ::core::result::Result::Ok(())
        }
      }
    });
  }
  if let ::core::option::Option::Some(loan) = flavor.borrowed_shape_name() {
    let loan_fields: Vec<_> = fields.iter().map(|field| {
      let field_name = field.ident(); let ty = field.rust_type();
      if field.default().is_some() { quote_spanned!(Span::mixed_site()=> #field_name: ::core::option::Option<<#ty as #runtime::shape::Shape<#runtime::brina::Brina>>::Ref<'a>>) }
      else { quote_spanned!(Span::mixed_site()=> #field_name: <#ty as #runtime::shape::Shape<#runtime::brina::Brina>>::Ref<'a>) }
    }).collect();
    let getters = ref_getters(name, loan, fields, runtime, false)?;
    let whole_loan = quote! { impl #runtime::shape::Selectable for #loan<'_> { type Selector = <#name as #runtime::shape::Selectable>::Selector; type Null = #runtime::shape::Never; } };
    let to_owned: Vec<_> = fields.iter().map(|field| {
      let field_name = field.ident();
      match field.default() {
        ::core::option::Option::Some(path) => quote_spanned!(Span::mixed_site()=> #field_name: match self.#field_name.as_ref() { ::core::option::Option::Some(__brina_value) => #runtime::shape::IntoOwnedShape::to_owned_shape(__brina_value, __brina_cx)?, ::core::option::Option::None => #path() }),
        ::core::option::Option::None => quote_spanned!(Span::mixed_site()=> #field_name: #runtime::shape::IntoOwnedShape::to_owned_shape(&self.#field_name, __brina_cx)?),
      }
    }).collect();
    let loan_text = bare_ident(loan);
    let loan_doc = doc_attr(&format!("Borrowed form of `{name_text}`."));
    outer.extend(
      quote! { #loan_doc #[allow(non_camel_case_types, non_snake_case, deprecated)] #visibility struct #loan<'a> { #(#loan_fields,)* #meta: #runtime::brina::Meta<'a> } },
    );
    inner.extend(quote_spanned! { Span::mixed_site()=>
      #getters
      #whole_loan
      #[allow(clippy::clone_on_copy)]
      impl ::core::clone::Clone for #loan<'_> { fn clone(&self) -> Self { Self { #(#names: ::core::clone::Clone::clone(&self.#names),)* #meta: ::core::clone::Clone::clone(&self.#meta) } } }
      impl ::core::fmt::Debug for #loan<'_> { fn fmt(&self, __brina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { let mut __brina_d=__brina_f.debug_struct(#loan_text); #(__brina_d.field(#field_name_texts, &self.#names);)* __brina_d.finish() } }
      impl #copy_gen #runtime::shape::IntoOwnedShape<#runtime::brina::Brina, #name #copy_arg> for #loan<'_> {
        fn to_owned_shape(&self, __brina_cx: &mut #runtime::context::DecodeCx<'_, #runtime::brina::Brina #copy_arg>) -> ::core::result::Result<#name, #runtime::error::DecodeError> {
          ::core::result::Result::Ok(#name { #(#to_owned,)* })
        }
      }
    });
  }
  if let (::core::option::Option::Some(partial), ::core::option::Option::Some(loan)) = (
    flavor.partial_shape_name(),
    flavor.partial_borrowed_shape_name(),
  ) {
    let selector = plan.selector_name().expect("partial selector");
    let wants: Vec<_> = fields
      .iter()
      .map(|field| field.want_name().expect("field selector"))
      .collect();
    let partial_names: Vec<_> = flavor_fields
      .iter()
      .map(|field| field.partial_field_name().expect("partial field name"))
      .collect();
    let getters = ref_getters(name, loan, fields, runtime, true)?;
    let loan_text = bare_ident(loan);
    let partial_loan_doc = doc_attr(&format!("Partial borrowed form of `{name_text}`."));
    outer.extend(quote! { #partial_loan_doc #[allow(non_camel_case_types, non_snake_case, deprecated)] #visibility struct #loan<'a> { #(#names: ::core::option::Option<<#types as #runtime::shape::Shape<#runtime::brina::Brina>>::PartialRefValue<'a>>,)* #meta: #runtime::brina::Meta<'a> } });
    inner.extend(quote_spanned! { Span::mixed_site()=>
      #getters
      #[allow(clippy::clone_on_copy)]
      impl ::core::clone::Clone for #loan<'_> { fn clone(&self) -> Self { Self { #(#names: ::core::clone::Clone::clone(&self.#names),)* #meta: ::core::clone::Clone::clone(&self.#meta) } } }
      impl ::core::fmt::Debug for #loan<'_> { fn fmt(&self, __brina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { let mut __brina_d=__brina_f.debug_struct(#loan_text); #(__brina_d.field(#field_name_texts, &self.#names);)* __brina_d.finish() } }
      impl #runtime::shape::Keep<#selector> for #loan<'_> {
        fn keep(&mut self, __brina_selector: &#selector, __brina_budget: &mut #runtime::limits::Budget) -> ::core::result::Result<(), #runtime::error::KeepError> { #(#runtime::narrow::keep_field(&mut self.#names, __brina_selector.#wants(), __brina_budget)?;)* ::core::result::Result::Ok(()) }
      }
      impl #copy_gen #runtime::shape::IntoOwnedShape<#runtime::brina::Brina, #partial #copy_arg> for #loan<'_> {
        fn to_owned_shape(&self, __brina_cx: &mut #runtime::context::DecodeCx<'_, #runtime::brina::Brina #copy_arg>) -> ::core::result::Result<#partial, #runtime::error::DecodeError> {
          ::core::result::Result::Ok(#partial { #(#partial_names: #runtime::shape::IntoOwnedShape::to_owned_shape(&self.#names, __brina_cx)?),* })
        }
      }
    });
  }
  Ok((outer, inner))
}
