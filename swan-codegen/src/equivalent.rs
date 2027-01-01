//! Checked alternative representations under a message's Sheer marker.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::Path;

use crate::{EmitOptions, MessageForm, Plan, PlanError, PlanItem, Rule, Site, bare_ident};

fn helper(prefix: &str, name: &Ident) -> Ident {
  format_ident!(
    "__swan_equiv_{}_{}",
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
  let classifier = format_ident!("__swan_field_of", span = Span::mixed_site());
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
    let marker = crate::sheer::marker(field, false, options);
    let tag = field.tag();
    let rank = field.rank();
    let head = format_ident!("__swan_head_{i}", span = Span::mixed_site());
    let tag_name = helper("tag", field.ident());
    let rank_name = helper("rank", field.ident());
    let write_name = helper("write", field.ident());
    let read_name = helper("read", field.ident());
    let finish_name = helper("finish", field.ident());
    let qualified = format!("{target_text}.{}", bare_ident(field.ident()));
    let want = match field.want_name() {
      Some(want) => quote_spanned!(field.ident().span()=> __swan_sel.#want()),
      None => quote!(#runtime::selector::Want::All),
    };
    entries.push(quote_spanned! {field.ident().span()=>
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const #tag_name: ::core::primitive::u32 = #tag;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const #rank_name: ::core::primitive::u32 = #rank;
      #[doc(hidden)] #[allow(non_snake_case, private_bounds, private_interfaces)] pub fn #write_name<__SwanP, __SwanV>(
        __swan_to: &mut __SwanP, __swan_value: &__SwanV, __swan_sel: &<#target as #runtime::shape::Selectable>::Selector,
      ) -> ::core::result::Result<(), __SwanP::Stop>
      where __SwanP: #runtime::sheer::Pass, __SwanV: ?::core::marker::Sized + #runtime::codec::PartialEncode<#runtime::sheer::Sheer, #marker> {
        let _ = __swan_sel;
        __swan_to.field::<#marker, __SwanV>(&#head, ::core::option::Option::Some(__swan_value), #want)
      }
      #[doc(hidden)] #[allow(non_snake_case, private_bounds, private_interfaces)] pub fn #read_name<'__swan_de, __SwanA, __SwanV>(
        __swan_record: #runtime::sheer::field::Incoming<'_, '__swan_de, '_, __SwanA>, __swan_slot: &mut ::core::option::Option<__SwanV>,
      ) -> ::core::result::Result<#runtime::sheer::field::Taken, #runtime::error::DecodeError>
      where __SwanV: #runtime::codec::Decode<'__swan_de, #runtime::sheer::Sheer, #marker, __SwanA> {
        __swan_record.value::<#marker, __SwanV>(__swan_slot)
      }
      #[doc(hidden)] #[allow(non_snake_case, private_bounds, private_interfaces)] pub fn #finish_name<'__swan_de, __SwanA, __SwanV>(
        __swan_slot: ::core::option::Option<__SwanV>, __swan_at: ::core::primitive::usize, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer, __SwanA>,
      ) -> ::core::result::Result<__SwanV, #runtime::error::DecodeError>
      where __SwanV: #runtime::codec::Decode<'__swan_de, #runtime::sheer::Sheer, #marker, __SwanA> {
        #runtime::sheer::field::finish_field::<#marker, __SwanV, __SwanA>(__swan_slot, #qualified, __swan_at, __swan_cx)
      }
    });
    required.push(
      quote!(<#marker as #runtime::marker::Marker>::NULLABLE || Self::__swan_equiv_has(__swan_tags, #tag)),
    );
  }
  Ok(quote! {
    impl #target {
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __swan_equiv_defaults: ::core::primitive::bool = #defaults;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __swan_equiv_shapes: ::core::primitive::bool = #shapes;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __swan_equiv_unknown: ::core::primitive::bool = #unknown;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __swan_equiv_places: ::core::primitive::u32 = #count;
      #[doc(hidden)] #[allow(non_upper_case_globals)] pub const __swan_equiv_words: ::core::primitive::usize = #words;
      #[doc(hidden)] #[inline(always)] pub fn __swan_equiv_classify(__swan_key: #runtime::sheer::Key) -> ::core::option::Option<(::core::primitive::u32, #runtime::sheer::field::Form)> {
        #classifier(__swan_key).map(|(__swan_field, __swan_form)| (::core::convert::Into::<::core::primitive::u32>::into(__swan_field), __swan_form))
      }
      const fn __swan_equiv_has(__swan_tags: &[::core::primitive::u32], __swan_tag: ::core::primitive::u32) -> ::core::primitive::bool {
        let mut __swan_i = 0;
        while __swan_i < __swan_tags.len() { if __swan_tags[__swan_i] == __swan_tag { return true; } __swan_i += 1; }
        false
      }
      #[doc(hidden)] pub const fn __swan_equiv_covers(__swan_tags: &[::core::primitive::u32]) -> ::core::primitive::bool {
        Self::__swan_equiv_defaults && Self::__swan_equiv_shapes && Self::__swan_equiv_unknown #(&& (#required))*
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
  let de = fresh_lifetime(generics, "'__swan_de");
  let writer = fresh_lifetime(generics, "'__swan_writer");
  let lent = message.lent_lifetimes();
  let de_decl = if lent.is_empty() {
    quote!(#de)
  } else {
    quote!(#de: #(#lent)+*)
  };
  let wrapper = if lifetimes.is_empty() {
    quote!(__SwanWriter<#writer>)
  } else {
    quote!(__SwanWriter<#writer, #(#lifetimes),*>)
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
    .map(|(i, _)| format_ident!("__SwanField{i}", span = Span::mixed_site()))
    .collect();
  let slots: Vec<_> = plan
    .fields()
    .iter()
    .enumerate()
    .map(|(i, _)| format_ident!("__swan_slot_{i}", span = Span::mixed_site()))
    .collect();
  let tag_checks: Vec<_> = plan.fields().iter().zip(&tags).map(|(field, tag)| {
    let method = helper("tag", field.ident());
    quote_spanned! {field.tag_span()=> const _: () = ::core::assert!(#target::#method == #tag, "equivalent field tag differs from target"); }
  }).collect();
  ::core::result::Result::Ok(quote_spanned! {Span::mixed_site()=>
    #[allow(single_use_lifetimes, deprecated)]
    const _: () = {
      const _: () = ::core::assert!(#target::__swan_equiv_defaults, "equivalent targets with defaults are not yet supported");
      const _: () = ::core::assert!(#target::__swan_equiv_shapes, "equivalent targets without partial shapes are not yet supported");
      const _: () = ::core::assert!(#target::__swan_equiv_unknown, "equivalent targets with forced unknown refusal are not yet supported");
      #(#tag_checks)*

      #[derive(::core::clone::Clone, ::core::marker::Copy)]
      enum __SwanField { #(#variants,)* __SwanUnheld(::core::primitive::u32) }
      impl ::core::convert::From<__SwanField> for ::core::primitive::u32 {
        fn from(__swan_value: __SwanField) -> ::core::primitive::u32 {
          match __swan_value {
            #(__SwanField::#variants => #target::#rank_names,)*
            __SwanField::__SwanUnheld(__swan_rank) => __swan_rank,
          }
        }
      }
      impl #runtime::selector::Place for __SwanField { const PLACES: ::core::primitive::u32 = #target::__swan_equiv_places; }
      #[inline(always)]
      fn __swan_classify(__swan_key: #runtime::sheer::Key) -> ::core::option::Option<(__SwanField, #runtime::sheer::field::Form)> {
        let (__swan_rank, __swan_form) = #target::__swan_equiv_classify(__swan_key)?;
        #(if __swan_rank == #target::#rank_names { return ::core::option::Option::Some((__SwanField::#variants, __swan_form)); })*
        ::core::option::Option::Some((__SwanField::__SwanUnheld(__swan_rank), __swan_form))
      }

      #[allow(clippy::redundant_closure)]
      fn __swan_read<#de_decl, #(#params),*>(__swan_old: ::core::option::Option<#shape>, __swan_r: &mut #runtime::sheer::Reader<#de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<#shape, #runtime::error::DecodeError> {
        let __swan_at = __swan_r.offset();
        #(let mut #slots: ::core::option::Option<#types> = ::core::option::Option::None;)*
        if let ::core::option::Option::Some(__swan_old) = __swan_old { #(#slots = ::core::option::Option::Some(__swan_old.#names);)* }
        #runtime::sheer::field::read_selected_fields::<{ #target::__swan_equiv_words }, __SwanField, _>(
          __swan_r,
          __swan_cx,
          |__swan_key| __swan_classify(__swan_key),
          |__swan_field| !::core::matches!(__swan_field, __SwanField::__SwanUnheld(_)),
          |__swan_field, __swan_record| match __swan_field {
            #(__SwanField::#variants => #target::#reads(__swan_record, &mut #slots),)*
            __SwanField::__SwanUnheld(_) => ::core::unreachable!(),
          },
        )?;
        ::core::result::Result::Ok(#name { #(#names: #target::#finishes(#slots, __swan_at, __swan_cx)?,)* })
      }
      impl<#de_decl, #(#params),*> #runtime::sheer::DecodeBody<#de> for #shape {
        fn decode_body(__swan_r: &mut #runtime::sheer::Reader<#de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<Self, #runtime::error::DecodeError> { __swan_read(::core::option::Option::None, __swan_r, __swan_cx) }
        fn merge_body(self, __swan_r: &mut #runtime::sheer::Reader<#de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<Self, #runtime::error::DecodeError> { __swan_read(::core::option::Option::Some(self), __swan_r, __swan_cx) }
      }
      impl<#de_decl, #(#params),*> #runtime::codec::Decode<#de, #runtime::sheer::Sheer, #runtime::marker::ObjectMarker<#target>> for #shape {
        fn decode(__swan_r: &mut #runtime::sheer::Reader<#de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          __swan_cx.nested(__swan_r, |__swan_r, __swan_cx| <Self as #runtime::sheer::DecodeBody<#de>>::decode_body(__swan_r, __swan_cx))
        }
        fn merge(self, __swan_r: &mut #runtime::sheer::Reader<#de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          __swan_cx.nested(__swan_r, |__swan_r, __swan_cx| <Self as #runtime::sheer::DecodeBody<#de>>::merge_body(self, __swan_r, __swan_cx))
        }
      }

      impl<#(#params),*> #runtime::shape::Selectable for #shape { type Selector = <#target as #runtime::shape::Selectable>::Selector; type Null = #runtime::shape::Never; }
      struct __SwanWriter<#writer, #(#params),*>(&#writer #shape);
      impl<#writer, #(#params),*> #runtime::sheer::Whole for #wrapper { type Selector = <#target as #runtime::shape::Selectable>::Selector; }
      impl<#writer, #(#params),*> #runtime::sheer::WriteFields<<#target as #runtime::shape::Selectable>::Selector> for #wrapper {
        fn write_fields<__SwanP: #runtime::sheer::Pass>(&self, __swan_sel: &<#target as #runtime::shape::Selectable>::Selector, __swan_to: &mut __SwanP) -> ::core::result::Result<(), __SwanP::Stop> {
          #(#target::#writes(__swan_to, &self.0.#names, __swan_sel)?;)*
          ::core::result::Result::Ok(())
        }
      }
      trait __SwanCovered {}
      impl __SwanCovered for [(); 1] {}
      trait __SwanTarget { type __SwanCoverage; }
      impl __SwanTarget for #target { type __SwanCoverage = [(); #target::__swan_equiv_covers(&[#(#tags),*]) as ::core::primitive::usize]; }
      impl<#(#params,)* __SwanM> #runtime::codec::Encode<#runtime::sheer::Sheer, #runtime::marker::ObjectMarker<__SwanM>> for #shape
      where __SwanM: #runtime::shape::Message + __SwanTarget, <__SwanM as __SwanTarget>::__SwanCoverage: __SwanCovered
      {
        fn encoded_len(&self, __swan_cx: &mut #runtime::context::SizeCx<'_, #runtime::sheer::Sheer>) -> ::core::primitive::usize {
          __swan_cx.delimited(|__swan_cx| #runtime::sheer::Body::body_len(&__SwanWriter(self), __swan_cx))
        }
        fn encode(&self, __swan_out: &mut #runtime::sheer::Out<'_>, __swan_cx: &mut #runtime::context::WriteCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<(), #runtime::error::EncodeError> {
          __swan_cx.delimited(__swan_out, |__swan_out, __swan_cx| #runtime::sheer::Body::encode_body(&__SwanWriter(self), __swan_out, __swan_cx))
        }
      }
      impl<#(#params,)* __SwanM> #runtime::codec::PartialEncode<#runtime::sheer::Sheer, #runtime::marker::ObjectMarker<__SwanM>> for #shape
      where
        __SwanM: #runtime::shape::Message + __SwanTarget + #runtime::shape::Selectable<Selector = <#target as #runtime::shape::Selectable>::Selector>,
        <__SwanM as __SwanTarget>::__SwanCoverage: __SwanCovered,
      {
        fn partial_encoded_len(&self, __swan_sel: &<__SwanM as #runtime::shape::Selectable>::Selector, __swan_cx: &mut #runtime::context::SizeCx<'_, #runtime::sheer::Sheer>) -> ::core::primitive::usize {
          __swan_cx.delimited(|__swan_cx| #runtime::sheer::PartialBody::partial_body_len(&__SwanWriter(self), __swan_sel, __swan_cx))
        }
        fn partial_encode(&self, __swan_sel: &<__SwanM as #runtime::shape::Selectable>::Selector, __swan_out: &mut #runtime::sheer::Out<'_>, __swan_cx: &mut #runtime::context::WriteCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<(), #runtime::error::EncodeError> {
          __swan_cx.delimited(__swan_out, |__swan_out, __swan_cx| #runtime::sheer::PartialBody::partial_encode_body(&__SwanWriter(self), __swan_sel, __swan_out, __swan_cx))
        }
      }
    };
  })
}
