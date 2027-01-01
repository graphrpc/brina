//! Checked alternative representations under a message's Brina marker.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::Path;

use crate::{EmitOptions, MessageForm, Plan, PlanError, PlanItem, Rule, Site, bare_ident};

fn helper(prefix: &str, name: &Ident) -> Ident {
  format_ident!(
    "__brina_equiv_{}_{}",
    prefix,
    bare_ident(name),
    span = name.span()
  )
}

/// Emits target-owned metadata alongside the existing classifier and heads.
pub(crate) fn metadata(plan: &Plan, options: &EmitOptions) -> Result<TokenStream, PlanError> {
  let PlanItem::Message(message) = plan.item() else {
    return Ok(TokenStream::new());
  };
  if !matches!(message.form(), MessageForm::Owned) {
    return Ok(TokenStream::new());
  }
  let target = plan.ident();
  let runtime = options.runtime();
  let classifier = format_ident!("__brina_field_of", span = Span::mixed_site());
  let defaults = plan.default_guards().is_empty();
  let shapes = !plan.atomic();
  let unknown = !plan.deny_unknown_fields();
  let target_text = bare_ident(target);
  let count = u32::try_from(plan.tags().len())
    .map_err(|_| PlanError::new(&target_text, Site::Item, Rule::TooManyFieldPlaces))?;
  let words = plan.reader_words();
  let mut entries = Vec::new();
  let mut required = Vec::new();
  for (i, field) in plan.fields().iter().enumerate() {
    let marker = crate::brina::marker(field, false, options);
    let tag = field.tag();
    let rank = field.rank();
    let head = format_ident!("__brina_head_{i}", span = Span::mixed_site());
    let tag_name = helper("tag", field.ident());
    let rank_name = helper("rank", field.ident());
    let write_name = helper("write", field.ident());
    let read_name = helper("read", field.ident());
    let finish_name = helper("finish", field.ident());
    let qualified = format!("{target_text}.{}", bare_ident(field.ident()));
    let want = match field.want_name() {
      Some(want) => quote_spanned!(field.ident().span()=> __brina_sel.#want()),
      None => quote!(#runtime::selector::Want::All),
    };
    entries.push(quote_spanned! {field.ident().span()=>
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const #tag_name: ::core::primitive::u32 = #tag;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const #rank_name: ::core::primitive::u32 = #rank;
      #[doc(hidden)] #[allow(non_snake_case, private_bounds, private_interfaces)] pub fn #write_name<__BrinaP, __BrinaV>(
        __brina_to: &mut __BrinaP, __brina_value: &__BrinaV, __brina_sel: &<#target as #runtime::shape::Selectable>::Selector,
      ) -> ::core::result::Result<(), __BrinaP::Stop>
      where __BrinaP: #runtime::brina::Pass, __BrinaV: ?::core::marker::Sized + #runtime::codec::PartialEncode<#runtime::brina::Brina, #marker> {
        let _ = __brina_sel;
        __brina_to.field::<#marker, __BrinaV>(&#head, ::core::option::Option::Some(__brina_value), #want)
      }
      #[doc(hidden)] #[allow(non_snake_case, private_bounds, private_interfaces)] pub fn #read_name<'__brina_de, __BrinaA, __BrinaV>(
        __brina_record: #runtime::brina::field::Incoming<'_, '__brina_de, '_, __BrinaA>, __brina_slot: &mut ::core::option::Option<__BrinaV>,
      ) -> ::core::result::Result<#runtime::brina::field::Taken, #runtime::error::DecodeError>
      where __BrinaV: #runtime::codec::Decode<'__brina_de, #runtime::brina::Brina, #marker, __BrinaA> {
        __brina_record.value::<#marker, __BrinaV>(__brina_slot)
      }
      #[doc(hidden)] #[allow(non_snake_case, private_bounds, private_interfaces)] pub fn #finish_name<'__brina_de, __BrinaA, __BrinaV>(
        __brina_slot: ::core::option::Option<__BrinaV>, __brina_at: ::core::primitive::usize, __brina_cx: &mut #runtime::context::DecodeCx<'_, #runtime::brina::Brina, __BrinaA>,
      ) -> ::core::result::Result<__BrinaV, #runtime::error::DecodeError>
      where __BrinaV: #runtime::codec::Decode<'__brina_de, #runtime::brina::Brina, #marker, __BrinaA> {
        #runtime::brina::field::finish_field::<#marker, __BrinaV, __BrinaA>(__brina_slot, #qualified, __brina_at, __brina_cx)
      }
    });
    required.push(
      quote!(<#marker as #runtime::marker::Marker>::NULLABLE || Self::__brina_equiv_has(__brina_tags, #tag)),
    );
  }
  Ok(quote! {
    impl #target {
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __brina_equiv_defaults: ::core::primitive::bool = #defaults;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __brina_equiv_shapes: ::core::primitive::bool = #shapes;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __brina_equiv_unknown: ::core::primitive::bool = #unknown;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __brina_equiv_places: ::core::primitive::u32 = #count;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __brina_equiv_words: ::core::primitive::usize = #words;
      #[doc(hidden)] #[inline(always)] pub fn __brina_equiv_classify(__brina_key: #runtime::brina::Key) -> ::core::option::Option<(::core::primitive::u32, #runtime::brina::field::Form)> {
        #classifier(__brina_key).map(|(__brina_field, __brina_form)| (::core::convert::Into::<::core::primitive::u32>::into(__brina_field), __brina_form))
      }
      const fn __brina_equiv_has(__brina_tags: &[::core::primitive::u32], __brina_tag: ::core::primitive::u32) -> ::core::primitive::bool {
        let mut __brina_i = 0;
        while __brina_i < __brina_tags.len() { if __brina_tags[__brina_i] == __brina_tag { return true; } __brina_i += 1; }
        false
      }
      #[doc(hidden)] pub const fn __brina_equiv_covers(__brina_tags: &[::core::primitive::u32]) -> ::core::primitive::bool {
        Self::__brina_equiv_defaults && Self::__brina_equiv_shapes && Self::__brina_equiv_unknown #(&& (#required))*
      }
      #(#entries)*
    }
  })
}

fn fresh_lifetime(generics: &syn::Generics, initial: &str) -> syn::Lifetime {
  let mut name = initial.strip_prefix('\'').unwrap_or(initial).to_owned();
  while generics
    .lifetimes()
    .any(|param| crate::same_name(&param.lifetime, name.as_str()))
  {
    name.push('_');
  }
  syn::Lifetime::new(&format!("'{name}"), Span::mixed_site())
}

/// Emits an alternative using only checked plan data and target metadata.
pub(crate) fn emit(
  plan: &Plan,
  target: &Path,
  options: &EmitOptions,
) -> Result<TokenStream, PlanError> {
  plan.require_full()?;
  let PlanItem::Message(message) = plan.item() else {
    return Err(PlanError::new(
      &bare_ident(plan.ident()),
      Site::Item,
      Rule::EquivalentMustBeMessage,
    ));
  };
  if target
    .segments
    .iter()
    .any(|segment| !matches!(segment.arguments, syn::PathArguments::None))
  {
    return Err(PlanError::new(
      &bare_ident(plan.ident()),
      Site::Option("equivalent"),
      Rule::UnsupportedGenericEquivalentTarget,
    ));
  }
  let runtime = options.runtime();
  let name = plan.ident();
  let generics = message.generics();
  let lifetimes: Vec<_> = generics.lifetimes().map(|param| &param.lifetime).collect();
  let params: Vec<_> = generics.lifetimes().collect();
  let shape = if lifetimes.is_empty() {
    quote!(#name)
  } else {
    quote!(#name<#(#lifetimes),*>)
  };
  let de = fresh_lifetime(generics, "'__brina_de");
  let writer = fresh_lifetime(generics, "'__brina_writer");
  let lent = message.lent_lifetimes();
  let de_decl = if lent.is_empty() {
    quote!(#de)
  } else {
    quote!(#de: #(#lent)+*)
  };
  let wrapper = if lifetimes.is_empty() {
    quote!(__BrinaWriter<#writer>)
  } else {
    quote!(__BrinaWriter<#writer, #(#lifetimes),*>)
  };
  let names: Vec<_> = plan.fields().iter().map(|field| field.ident()).collect();
  let types: Vec<_> = plan
    .fields()
    .iter()
    .map(|field| field.rust_type())
    .collect();
  let tags: Vec<_> = plan
    .fields()
    .iter()
    .map(|field| syn::LitInt::new(&field.tag().to_string(), field.tag_span()))
    .collect();
  let rank_names: Vec<_> = plan
    .fields()
    .iter()
    .map(|field| helper("rank", field.ident()))
    .collect();
  let writes: Vec<_> = plan
    .fields()
    .iter()
    .map(|field| helper("write", field.ident()))
    .collect();
  let reads: Vec<_> = plan
    .fields()
    .iter()
    .map(|field| helper("read", field.ident()))
    .collect();
  let finishes: Vec<_> = plan
    .fields()
    .iter()
    .map(|field| helper("finish", field.ident()))
    .collect();
  let variants: Vec<_> = plan
    .fields()
    .iter()
    .enumerate()
    .map(|(i, _)| format_ident!("__BrinaField{i}", span = Span::mixed_site()))
    .collect();
  let slots: Vec<_> = plan
    .fields()
    .iter()
    .enumerate()
    .map(|(i, _)| format_ident!("__brina_slot_{i}", span = Span::mixed_site()))
    .collect();
  let tag_checks: Vec<_> = plan.fields().iter().zip(&tags).map(|(field, tag)| {
    let method = helper("tag", field.ident());
    quote_spanned! {field.tag_span()=> const _: () = ::core::assert!(#target::#method == #tag, "equivalent field tag differs from target"); }
  }).collect();
  ::core::result::Result::Ok(quote_spanned! {Span::mixed_site()=>
    #[allow(single_use_lifetimes, deprecated)]
    const _: () = {
      const _: () = ::core::assert!(#target::__brina_equiv_defaults, "equivalent targets with defaults are not yet supported");
      const _: () = ::core::assert!(#target::__brina_equiv_shapes, "equivalent targets without partial shapes are not yet supported");
      const _: () = ::core::assert!(#target::__brina_equiv_unknown, "equivalent targets with forced unknown refusal are not yet supported");
      #(#tag_checks)*

      #[derive(::core::clone::Clone, ::core::marker::Copy)]
      enum __BrinaField { #(#variants,)* __BrinaUnheld(::core::primitive::u32) }
      impl ::core::convert::From<__BrinaField> for ::core::primitive::u32 {
        fn from(__brina_value: __BrinaField) -> ::core::primitive::u32 {
          match __brina_value {
            #(__BrinaField::#variants => #target::#rank_names,)*
            __BrinaField::__BrinaUnheld(__brina_rank) => __brina_rank,
          }
        }
      }
      impl #runtime::selector::Place for __BrinaField { const PLACES: ::core::primitive::u32 = #target::__brina_equiv_places; }
      #[inline(always)]
      fn __brina_classify(__brina_key: #runtime::brina::Key) -> ::core::option::Option<(__BrinaField, #runtime::brina::field::Form)> {
        let (__brina_rank, __brina_form) = #target::__brina_equiv_classify(__brina_key)?;
        #(if __brina_rank == #target::#rank_names { return ::core::option::Option::Some((__BrinaField::#variants, __brina_form)); })*
        ::core::option::Option::Some((__BrinaField::__BrinaUnheld(__brina_rank), __brina_form))
      }

      #[allow(clippy::redundant_closure)]
      fn __brina_read<#de_decl, #(#params),*>(__brina_old: ::core::option::Option<#shape>, __brina_r: &mut #runtime::brina::Reader<#de>, __brina_cx: &mut #runtime::context::DecodeCx<'_, #runtime::brina::Brina>) -> ::core::result::Result<#shape, #runtime::error::DecodeError> {
        let __brina_at = __brina_r.offset();
        #(let mut #slots: ::core::option::Option<#types> = ::core::option::Option::None;)*
        if let ::core::option::Option::Some(__brina_old) = __brina_old { #(#slots = ::core::option::Option::Some(__brina_old.#names);)* }
        #runtime::brina::field::read_selected_fields::<{ #target::__brina_equiv_words }, __BrinaField, _>(
          __brina_r,
          __brina_cx,
          |__brina_key| __brina_classify(__brina_key),
          |__brina_field| !::core::matches!(__brina_field, __BrinaField::__BrinaUnheld(_)),
          |__brina_field, __brina_record| match __brina_field {
            #(__BrinaField::#variants => #target::#reads(__brina_record, &mut #slots),)*
            __BrinaField::__BrinaUnheld(_) => ::core::unreachable!(),
          },
        )?;
        ::core::result::Result::Ok(#name { #(#names: #target::#finishes(#slots, __brina_at, __brina_cx)?,)* })
      }
      impl<#de_decl, #(#params),*> #runtime::brina::DecodeBody<#de> for #shape {
        fn decode_body(__brina_r: &mut #runtime::brina::Reader<#de>, __brina_cx: &mut #runtime::context::DecodeCx<'_, #runtime::brina::Brina>) -> ::core::result::Result<Self, #runtime::error::DecodeError> { __brina_read(::core::option::Option::None, __brina_r, __brina_cx) }
        fn merge_body(self, __brina_r: &mut #runtime::brina::Reader<#de>, __brina_cx: &mut #runtime::context::DecodeCx<'_, #runtime::brina::Brina>) -> ::core::result::Result<Self, #runtime::error::DecodeError> { __brina_read(::core::option::Option::Some(self), __brina_r, __brina_cx) }
      }
      impl<#de_decl, #(#params),*> #runtime::codec::Decode<#de, #runtime::brina::Brina, #runtime::marker::ObjectMarker<#target>> for #shape {
        fn decode(__brina_r: &mut #runtime::brina::Reader<#de>, __brina_cx: &mut #runtime::context::DecodeCx<'_, #runtime::brina::Brina>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          __brina_cx.nested(__brina_r, |__brina_r, __brina_cx| <Self as #runtime::brina::DecodeBody<#de>>::decode_body(__brina_r, __brina_cx))
        }
        fn merge(self, __brina_r: &mut #runtime::brina::Reader<#de>, __brina_cx: &mut #runtime::context::DecodeCx<'_, #runtime::brina::Brina>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          __brina_cx.nested(__brina_r, |__brina_r, __brina_cx| <Self as #runtime::brina::DecodeBody<#de>>::merge_body(self, __brina_r, __brina_cx))
        }
      }

      impl<#(#params),*> #runtime::shape::Selectable for #shape { type Selector = <#target as #runtime::shape::Selectable>::Selector; type Null = #runtime::shape::Never; }
      struct __BrinaWriter<#writer, #(#params),*>(&#writer #shape);
      impl<#writer, #(#params),*> #runtime::brina::Whole for #wrapper { type Selector = <#target as #runtime::shape::Selectable>::Selector; }
      impl<#writer, #(#params),*> #runtime::brina::WriteFields<<#target as #runtime::shape::Selectable>::Selector> for #wrapper {
        fn write_fields<__BrinaP: #runtime::brina::Pass>(&self, __brina_sel: &<#target as #runtime::shape::Selectable>::Selector, __brina_to: &mut __BrinaP) -> ::core::result::Result<(), __BrinaP::Stop> {
          #(#target::#writes(__brina_to, &self.0.#names, __brina_sel)?;)*
          ::core::result::Result::Ok(())
        }
      }
      trait __BrinaCovered {}
      impl __BrinaCovered for [(); 1] {}
      trait __BrinaTarget { type __BrinaCoverage; }
      impl __BrinaTarget for #target { type __BrinaCoverage = [(); #target::__brina_equiv_covers(&[#(#tags),*]) as ::core::primitive::usize]; }
      impl<#(#params,)* __BrinaM> #runtime::codec::Encode<#runtime::brina::Brina, #runtime::marker::ObjectMarker<__BrinaM>> for #shape
      where __BrinaM: #runtime::shape::Message + __BrinaTarget, <__BrinaM as __BrinaTarget>::__BrinaCoverage: __BrinaCovered
      {
        fn encoded_len(&self, __brina_cx: &mut #runtime::context::SizeCx<'_, #runtime::brina::Brina>) -> ::core::primitive::usize {
          __brina_cx.delimited(|__brina_cx| #runtime::brina::Body::body_len(&__BrinaWriter(self), __brina_cx))
        }
        fn encode(&self, __brina_out: &mut #runtime::brina::Out<'_>, __brina_cx: &mut #runtime::context::WriteCx<'_, #runtime::brina::Brina>) -> ::core::result::Result<(), #runtime::error::EncodeError> {
          __brina_cx.delimited(__brina_out, |__brina_out, __brina_cx| #runtime::brina::Body::encode_body(&__BrinaWriter(self), __brina_out, __brina_cx))
        }
      }
      impl<#(#params,)* __BrinaM> #runtime::codec::PartialEncode<#runtime::brina::Brina, #runtime::marker::ObjectMarker<__BrinaM>> for #shape
      where
        __BrinaM: #runtime::shape::Message + __BrinaTarget + #runtime::shape::Selectable<Selector = <#target as #runtime::shape::Selectable>::Selector>,
        <__BrinaM as __BrinaTarget>::__BrinaCoverage: __BrinaCovered,
      {
        fn partial_encoded_len(&self, __brina_sel: &<__BrinaM as #runtime::shape::Selectable>::Selector, __brina_cx: &mut #runtime::context::SizeCx<'_, #runtime::brina::Brina>) -> ::core::primitive::usize {
          __brina_cx.delimited(|__brina_cx| #runtime::brina::PartialBody::partial_body_len(&__BrinaWriter(self), __brina_sel, __brina_cx))
        }
        fn partial_encode(&self, __brina_sel: &<__BrinaM as #runtime::shape::Selectable>::Selector, __brina_out: &mut #runtime::brina::Out<'_>, __brina_cx: &mut #runtime::context::WriteCx<'_, #runtime::brina::Brina>) -> ::core::result::Result<(), #runtime::error::EncodeError> {
          __brina_cx.delimited(__brina_out, |__brina_out, __brina_cx| #runtime::brina::PartialBody::partial_encode_body(&__BrinaWriter(self), __brina_sel, __brina_out, __brina_cx))
        }
      }
    };
  })
}
