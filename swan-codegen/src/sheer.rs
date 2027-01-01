use crate::{
  AllocatorMode, EmitOptions, EnumPlan, FieldMarker, FieldPlan, FlavorPlan, MessageForm,
  MessagePlan, Plan, PlanError, PlanItem, bare_ident, emit::FlavorEmitter,
};
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};

pub(crate) struct SheerEmitter;

pub(crate) fn marker(
  field: &FieldPlan,
  value: ::core::primitive::bool,
  options: &EmitOptions,
) -> TokenStream {
  let runtime = options.runtime();
  let kind = if value {
    field.value_marker()
  } else {
    field.marker()
  };
  match kind {
    FieldMarker::U32 => quote!(#runtime::sheer::SingleOf<::core::primitive::u32>),
    FieldMarker::I64 => quote!(#runtime::sheer::SingleOf<::core::primitive::i64>),
    FieldMarker::Bool => quote!(#runtime::sheer::SingleOf<::core::primitive::bool>),
    FieldMarker::Text => quote!(#runtime::marker::StringMarker),
    FieldMarker::Natural => {
      let ty = field.rust_type();
      quote!(#runtime::marker::ObjectMarker<#ty>)
    }
    FieldMarker::Bytes => quote!(#runtime::marker::BytesMarker),
    FieldMarker::NullableText => {
      quote!(#runtime::marker::NullMarker<#runtime::marker::StringMarker>)
    }
    FieldMarker::NullableU32 => {
      quote!(#runtime::marker::NullMarker<#runtime::sheer::SingleOf<::core::primitive::u32>>)
    }
    FieldMarker::NullableBytes => {
      quote!(#runtime::marker::NullMarker<#runtime::marker::BytesMarker>)
    }
    FieldMarker::Structured => unreachable!("a structured marker requires a supported codec"),
  }
}

fn emit_owned(
  plan: &Plan,
  message: &MessagePlan,
  flavor: &FlavorPlan,
  options: &EmitOptions,
) -> ::core::result::Result<TokenStream, PlanError> {
  let runtime = options.runtime();
  let name = plan.ident();
  let fields = plan.fields();
  let selector = plan
    .selector_name()
    .map(|name| quote!(#name))
    .unwrap_or_else(|| quote!(()));
  let index = plan
    .index_name()
    .cloned()
    .unwrap_or_else(|| format_ident!("__SwanPrivateIndex", span = Span::mixed_site()));
  let classifier = format_ident!("__swan_field_of", span = Span::mixed_site());
  let reader = format_ident!("__swan_read", span = Span::mixed_site());
  let words = plan.reader_words();
  let deny_unknown = plan.deny_unknown_fields();
  let names: Vec<_> = fields.iter().map(|field| field.ident()).collect();
  let types: Vec<_> = fields.iter().map(|field| field.rust_type()).collect();
  let markers: Vec<_> = fields
    .iter()
    .map(|field| marker(field, false, options))
    .collect();
  let values: Vec<_> = fields
    .iter()
    .map(|field| marker(field, true, options))
    .collect();
  let tags: Vec<_> = fields.iter().map(|field| field.tag()).collect();
  let ranks: Vec<_> = fields.iter().map(|field| field.rank()).collect();
  let variants: Vec<_> = fields
    .iter()
    .enumerate()
    .map(|(i, field)| {
      field
        .index_variant()
        .cloned()
        .unwrap_or_else(|| format_ident!("__SwanField{i}", span = Span::mixed_site()))
    })
    .collect();
  let wants: Vec<_> = fields
    .iter()
    .map(|field| {
      field
        .want_name()
        .map(|want| quote_spanned!(Span::mixed_site()=> __swan_sel.#want()))
        .unwrap_or_else(|| quote!(#runtime::selector::Want::All))
    })
    .collect();
  let heads: Vec<_> = (0..fields.len())
    .map(|i| format_ident!("__swan_head_{i}", span = Span::mixed_site()))
    .collect();
  let identifiers: Vec<_> = (0..fields.len())
    .map(|i| format_ident!("__swan_head_value_{i}", span = Span::mixed_site()))
    .collect();
  let slots: Vec<_> = (0..fields.len())
    .map(|i| format_ident!("__swan_slot_{i}", span = Span::mixed_site()))
    .collect();
  let olds: Vec<_> = (0..fields.len())
    .map(|i| format_ident!("__swan_old_{i}", span = Span::mixed_site()))
    .collect();
  let name_text = bare_ident(name);
  let qualified: Vec<_> = fields
    .iter()
    .map(|field| format!("{name_text}.{}", bare_ident(field.ident())))
    .collect();
  let any_alloc = matches!(message.allocator(), AllocatorMode::Any);
  let owned_gen = any_alloc.then(|| quote!(, __SwanA: #runtime::alloc::Allocator));
  let loan_gen =
    any_alloc.then(|| quote!(, __SwanA: #runtime::alloc::Allocator + ::core::clone::Clone));
  let alloc_arg = any_alloc.then(|| quote!(, __SwanA));
  let (shape_outer, shape_inner) = crate::sheer_shapes::emit(plan, message, flavor, options)?;
  let (field_outer, field_inner) =
    crate::field_codecs::emit(plan, flavor, options, &heads, &classifier);
  let metadata = crate::equivalent::metadata(plan, options)?;
  let private_index = if plan.index_name().is_none() {
    let places = plan.tags().len() as ::core::primitive::u32;
    quote_spanned! { Span::mixed_site()=>
      #[derive(::core::clone::Clone, ::core::marker::Copy)] enum #index { #(#variants,)* }
      impl ::core::convert::From<#index> for ::core::primitive::u32 { fn from(__swan_value: #index) -> Self { match __swan_value { #(#index::#variants => #ranks,)* } } }
      impl #runtime::selector::Place for #index { const PLACES: ::core::primitive::u32 = #places; }
      impl #index { fn at(__swan_place: ::core::primitive::u32) -> ::core::option::Option<Self> { match __swan_place { #(#ranks => ::core::option::Option::Some(Self::#variants),)* _ => ::core::option::Option::None } } }
    }
  } else {
    TokenStream::new()
  };
  let guards: Vec<_> = fields.iter().zip(&markers).filter_map(|(field, marker)| field.default_span().map(|span| {
    let text = format!("field `{name_text}.{}`: a default on a merging field is incompatible with ProtobufMerge", bare_ident(field.ident()));
    quote_spanned! { span=> #[allow(deprecated)] const _: () = { ::core::assert!(!<#marker as #runtime::marker::Marker>::MERGES, #text); }; }
  })).collect();
  let null_identifiers: Vec<_> = fields
    .iter()
    .enumerate()
    .filter_map(|(i, field)| {
      field.default().map(|_| {
        let ident = format_ident!("__swan_head_null_{i}", span = Span::mixed_site());
        let tag = field.tag();
        quote_spanned!(Span::mixed_site()=> const #ident: ::core::primitive::u32 = #runtime::sheer::field::Head::null(#tag).identifier();)
      })
    })
    .collect();
  let null_arms: Vec<_> = fields
    .iter()
    .enumerate()
    .zip(&variants)
    .filter_map(|((i, field), variant)| {
      field.default().map(|_| {
        let ident = format_ident!("__swan_head_null_{i}", span = Span::mixed_site());
        quote_spanned!(Span::mixed_site()=> #ident if __swan_key.code() == #runtime::sheer::NULL => ::core::option::Option::Some((#index::#variant, #runtime::sheer::field::Form::Null)),)
      })
    })
    .collect();
  let finish: Vec<_> = fields.iter().zip(&slots).zip(&markers).zip(&qualified).map(|(((field, slot), marker), qualified)| {
    let field_name = field.ident();
    match field.default() {
      ::core::option::Option::Some(path) => quote_spanned!(Span::mixed_site()=> #field_name: #slot.unwrap_or_else(#path)),
      ::core::option::Option::None => quote_spanned!(Span::mixed_site()=> #field_name: #runtime::sheer::field::finish_field::<#marker, _, _>(#slot, #qualified, __swan_at, __swan_cx)?),
    }
  }).collect();
  let partial_impl = if let ::core::option::Option::Some(partial) = flavor.partial_shape_name() {
    let read_wants: Vec<_> = fields
      .iter()
      .map(|field| field.want_name().expect("partial selector"))
      .collect();
    let partial_names: Vec<_> = flavor
      .fields()
      .iter()
      .map(|field| field.partial_field_name().expect("partial field name"))
      .collect();
    quote_spanned! { Span::mixed_site()=>
      impl #runtime::sheer::Whole for #partial { type Selector = #selector; }
      impl #runtime::sheer::WriteFields<#selector> for #partial {
        fn write_fields<__SwanP: #runtime::sheer::Pass>(&self, __swan_sel: &#selector, __swan_to: &mut __SwanP) -> ::core::result::Result<(), __SwanP::Stop> {
          let Self { #(#partial_names: #slots),* } = self;
          #(__swan_to.field::<#values, _>(&#heads, #slots.as_ref(), #wants)?;)* ::core::result::Result::Ok(())
        }
      }
      impl<'__swan_de #owned_gen> #runtime::sheer::PartialDecodeBody<'__swan_de, #selector #alloc_arg> for #partial {
        fn partial_decode_body(__swan_r: &mut #runtime::sheer::Reader<'__swan_de>, __swan_sel: &#selector, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          <Self as #runtime::sheer::PartialDecodeBody<'__swan_de, #selector #alloc_arg>>::partial_merge_body(<Self as ::core::default::Default>::default(), __swan_r, __swan_sel, __swan_cx)
        }
        #[allow(clippy::redundant_closure)]
        fn partial_merge_body(mut self, __swan_r: &mut #runtime::sheer::Reader<'__swan_de>, __swan_sel: &#selector, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          #runtime::sheer::field::read_selected_fields_with_policy::<#words, _, _>(__swan_r, __swan_cx, #deny_unknown, |__swan_key| #classifier(__swan_key), |__swan_field| __swan_sel.contains(__swan_field), |__swan_field, __swan_record| match __swan_field {
            #(#index::#variants => __swan_record.value_through::<#values, _>(&mut self.#partial_names, __swan_sel.#read_wants()),)*
          })?;
          ::core::result::Result::Ok(self)
        }
      }
    }
  } else {
    TokenStream::new()
  };
  let meta = crate::sheer_shapes::meta_name(plan);
  let borrowed_impl = if let ::core::option::Option::Some(loan) = flavor.borrowed_shape_name() {
    let loan_writes: Vec<_> = fields.iter().zip(&heads).zip(&slots).zip(&markers).zip(&values).zip(&wants).map(|(((((field, head), slot), marker), value), want)| {
      if field.default().is_some() { quote_spanned!(Span::mixed_site()=> __swan_to.field::<#value, _>(&#head, #slot.as_ref(), #want)?;) }
      else { quote_spanned!(Span::mixed_site()=> __swan_to.field::<#marker, _>(&#head, ::core::option::Option::Some(#slot), #want)?;) }
    }).collect();
    let loan_finish: Vec<_> = fields.iter().zip(&slots).zip(&qualified).map(|((field, slot), qualified)| {
      let field_name=field.ident(); let ty=field.rust_type();
      if field.default().is_some() { quote_spanned!(Span::mixed_site()=> #field_name: #slot) }
      else { quote_spanned!(Span::mixed_site()=> #field_name: #runtime::sheer::field::finish_field_ref::<#ty, _>(#slot, #qualified, __swan_at, __swan_cx)?) }
    }).collect();
    quote_spanned! { Span::mixed_site()=>
      impl #runtime::sheer::Whole for #loan<'_> { type Selector = #selector; }
      impl #runtime::sheer::WriteFields<#selector> for #loan<'_> {
        fn write_fields<__SwanP: #runtime::sheer::Pass>(&self, __swan_sel: &#selector, __swan_to: &mut __SwanP) -> ::core::result::Result<(), __SwanP::Stop> {
          let Self { #(#names: #slots,)* #meta: _ } = self;
          #(#loan_writes)* ::core::result::Result::Ok(())
        }
      }
      impl<'__swan_de #loan_gen> #runtime::sheer::DecodeBody<'__swan_de #alloc_arg> for #loan<'__swan_de> {
        const SINGLE_BODY: ::core::primitive::bool = true;
        #[allow(clippy::redundant_closure)]
        fn decode_body(__swan_r: &mut #runtime::sheer::Reader<'__swan_de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          let __swan_at = __swan_r.offset(); #(let mut #slots = ::core::option::Option::None;)*
          #runtime::sheer::field::read_fields_with_policy::<#words, _, _>(__swan_r, __swan_cx, #deny_unknown, |__swan_key| #classifier(__swan_key), |__swan_field, __swan_record| match __swan_field {
            #(#index::#variants => __swan_record.value_ref::<#types>(&mut #slots),)*
          })?;
          ::core::result::Result::Ok(Self { #(#loan_finish,)* #meta: #runtime::sheer::Meta::new() })
        }
      }
    }
  } else {
    TokenStream::new()
  };
  let partial_borrowed_impl = if let ::core::option::Option::Some(loan) =
    flavor.partial_borrowed_shape_name()
  {
    let read_wants: Vec<_> = fields
      .iter()
      .map(|field| field.want_name().expect("partial selector"))
      .collect();
    quote_spanned! { Span::mixed_site()=>
      impl #runtime::sheer::Whole for #loan<'_> { type Selector = #selector; }
      impl #runtime::sheer::WriteFields<#selector> for #loan<'_> {
        fn write_fields<__SwanP: #runtime::sheer::Pass>(&self, __swan_sel: &#selector, __swan_to: &mut __SwanP) -> ::core::result::Result<(), __SwanP::Stop> {
          let Self { #(#names: #slots,)* #meta: _ } = self;
          #(__swan_to.field::<#values, _>(&#heads, #slots.as_ref(), #wants)?;)* ::core::result::Result::Ok(())
        }
      }
      impl<'__swan_de #loan_gen> #runtime::sheer::PartialDecodeBody<'__swan_de, #selector #alloc_arg> for #loan<'__swan_de> {
        const SINGLE_BODY: ::core::primitive::bool = true;
        #[allow(clippy::redundant_closure)]
        fn partial_decode_body(__swan_r: &mut #runtime::sheer::Reader<'__swan_de>, __swan_sel: &#selector, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          let mut __swan_part = Self { #(#names: ::core::option::Option::None,)* #meta: #runtime::sheer::Meta::new() };
          #runtime::sheer::field::read_selected_fields_with_policy::<#words, _, _>(__swan_r, __swan_cx, #deny_unknown, |__swan_key| #classifier(__swan_key), |__swan_field| __swan_sel.contains(__swan_field), |__swan_field, __swan_record| match __swan_field {
            #(#index::#variants => __swan_record.value_ref_through::<#types>(&mut __swan_part.#names, __swan_sel.#read_wants()),)*
          })?;
          ::core::result::Result::Ok(__swan_part)
        }
      }
    }
  } else {
    TokenStream::new()
  };
  let atomic_partial = if plan.atomic() {
    quote_spanned! { Span::mixed_site()=>
      impl<'__swan_de #owned_gen> #runtime::sheer::PartialDecodeBody<'__swan_de, () #alloc_arg> for #name {
        fn partial_decode_body(__swan_r: &mut #runtime::sheer::Reader<'__swan_de>, _: &(), __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          <Self as #runtime::sheer::DecodeBody<'__swan_de #alloc_arg>>::decode_body(__swan_r, __swan_cx)
        }
        fn partial_merge_body(self, __swan_r: &mut #runtime::sheer::Reader<'__swan_de>, _: &(), __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
          <Self as #runtime::sheer::DecodeBody<'__swan_de #alloc_arg>>::merge_body(self, __swan_r, __swan_cx)
        }
      }
    }
  } else {
    TokenStream::new()
  };
  let atomic_borrowed_partial = if plan.atomic() {
    match flavor.borrowed_shape_name() {
      ::core::option::Option::Some(loan) => quote_spanned! { Span::mixed_site()=>
        impl<'__swan_de #loan_gen> #runtime::sheer::PartialDecodeBody<'__swan_de, () #alloc_arg> for #loan<'__swan_de> {
          const SINGLE_BODY: ::core::primitive::bool = true;
          fn partial_decode_body(__swan_r: &mut #runtime::sheer::Reader<'__swan_de>, _: &(), __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<Self, #runtime::error::DecodeError> {
            <Self as #runtime::sheer::DecodeBody<'__swan_de #alloc_arg>>::decode_body(__swan_r, __swan_cx)
          }
        }
      },
      ::core::option::Option::None => TokenStream::new(),
    }
  } else {
    TokenStream::new()
  };
  let shape_codec = match (
    flavor.partial_shape_name(),
    flavor.borrowed_shape_name(),
    flavor.partial_borrowed_shape_name(),
  ) {
    (
      ::core::option::Option::Some(partial),
      ::core::option::Option::Some(loan),
      ::core::option::Option::Some(partial_loan),
    ) if any_alloc => quote! {
      shape [] for [__SwanA: #runtime::alloc::Allocator + ::core::clone::Clone] in __SwanA: '__swan_a #name = #partial, #loan<'__swan_a>, #partial_loan<'__swan_a>;
    },
    (
      ::core::option::Option::Some(partial),
      ::core::option::Option::Some(loan),
      ::core::option::Option::Some(partial_loan),
    ) => quote! {
      shape [] '__swan_a #name = #partial, #loan<'__swan_a>, #partial_loan<'__swan_a>;
    },
    (
      ::core::option::Option::None,
      ::core::option::Option::Some(loan),
      ::core::option::Option::None,
    ) if any_alloc => {
      quote! {
        shape [] for [__SwanA: #runtime::alloc::Allocator + ::core::clone::Clone] in __SwanA: '__swan_a #name = #name, #loan<'__swan_a>, #loan<'__swan_a>;
      }
    }
    (
      ::core::option::Option::None,
      ::core::option::Option::Some(loan),
      ::core::option::Option::None,
    ) => {
      quote! { shape [] '__swan_a #name = #name, #loan<'__swan_a>, #loan<'__swan_a>; }
    }
    _ => TokenStream::new(),
  };
  let whole_read = if any_alloc {
    quote! { read ['__swan_a,] for [__SwanA: #runtime::alloc::Allocator] in __SwanA: '__swan_a #name as #name; }
  } else {
    quote! { read ['__swan_a] '__swan_a #name as #name; }
  };
  let partial_codec = if let ::core::option::Option::Some(partial) = flavor.partial_shape_name() {
    if any_alloc {
      quote! { write [] #partial as #name; read_part ['__swan_a,] for [__SwanA: #runtime::alloc::Allocator] in __SwanA: '__swan_a #partial as #name; }
    } else {
      quote! { write [] #partial as #name; read_part ['__swan_a] '__swan_a #partial as #name; }
    }
  } else if plan.atomic() {
    if any_alloc {
      quote! { read_part ['__swan_a,] for [__SwanA: #runtime::alloc::Allocator] in __SwanA: '__swan_a #name as #name; }
    } else {
      quote! { read_part ['__swan_a] '__swan_a #name as #name; }
    }
  } else {
    TokenStream::new()
  };
  let loan_codec = if let ::core::option::Option::Some(loan) = flavor.borrowed_shape_name() {
    let partial = if plan.atomic() {
      if any_alloc {
        quote! { read_part ['__swan_a,] for [__SwanA: #runtime::alloc::Allocator + ::core::clone::Clone] in __SwanA: '__swan_a #loan<'__swan_a> as #name; }
      } else {
        quote! { read_part ['__swan_a] '__swan_a #loan<'__swan_a> as #name; }
      }
    } else {
      TokenStream::new()
    };
    if any_alloc {
      quote! { write ['__swan_a] #loan<'__swan_a> as #name; read ['__swan_a,] for [__SwanA: #runtime::alloc::Allocator + ::core::clone::Clone] in __SwanA: '__swan_a #loan<'__swan_a> as #name; #partial }
    } else {
      quote! { write ['__swan_a] #loan<'__swan_a> as #name; read ['__swan_a] '__swan_a #loan<'__swan_a> as #name; #partial }
    }
  } else {
    TokenStream::new()
  };
  let partial_loan_codec = if let ::core::option::Option::Some(loan) =
    flavor.partial_borrowed_shape_name()
  {
    if any_alloc {
      quote! { write ['__swan_a] #loan<'__swan_a> as #name; read_part ['__swan_a,] for [__SwanA: #runtime::alloc::Allocator + ::core::clone::Clone] in __SwanA: '__swan_a #loan<'__swan_a> as #name; }
    } else {
      quote! { write ['__swan_a] #loan<'__swan_a> as #name; read_part ['__swan_a] '__swan_a #loan<'__swan_a> as #name; }
    }
  } else {
    TokenStream::new()
  };
  let helper_gen = any_alloc.then(|| quote!(<__SwanA: #runtime::alloc::Allocator>));
  let inherent_decode = if any_alloc {
    let decode_doc = crate::sheer_shapes::doc_attr(&format!("Decodes `{name_text}` from bytes."));
    let decode_in_doc =
      crate::sheer_shapes::doc_attr(&format!("Decodes `{name_text}` from bytes using `alloc`."));
    quote! {
      impl #name {
        #decode_doc
        pub fn decode(__swan_input: &[::core::primitive::u8], __swan_context: &#runtime::sheer::Context) -> ::core::result::Result<Self, #runtime::error::DecodeError> { #runtime::sheer::decode(__swan_input, __swan_context) }
        #decode_in_doc
        pub fn decode_in<__SwanA: #runtime::alloc::Allocator>(__swan_input: &[::core::primitive::u8], __swan_context: &#runtime::sheer::Context, __swan_alloc: __SwanA) -> ::core::result::Result<Self, #runtime::error::DecodeError> { #runtime::sheer::decode_in(__swan_input, __swan_context, __swan_alloc) }
      }
    }
  } else {
    TokenStream::new()
  };
  ::core::result::Result::Ok(quote_spanned! { Span::mixed_site()=>
    #(#guards)*
    #shape_outer
    #field_outer
    #[allow(deprecated)]
    const _: () = {
      #private_index
      #shape_inner
      #metadata
      #(#[allow(non_upper_case_globals)] const #heads: #runtime::sheer::field::Head = #runtime::sheer::field::Head::field::<#markers>(#tags);)*
      #[inline(always)]
      #[allow(non_upper_case_globals)]
      fn #classifier(__swan_key: #runtime::sheer::Key) -> ::core::option::Option<(#index, #runtime::sheer::field::Form)> {
        #(const #identifiers: ::core::primitive::u32 = #heads.identifier();)*
        #(#null_identifiers)*
        match __swan_key.identifier() {
          #(#identifiers => ::core::option::Option::Some((#index::#variants, #runtime::sheer::field::Form::Value)),)*
          #(#null_arms)*
          _ => #runtime::sheer::field::null_element(__swan_key, <#name as #runtime::shape::Message>::TAGS, #index::at),
        }
      }
      #field_inner
      impl #runtime::sheer::Whole for #name { type Selector = #selector; }
      impl #runtime::sheer::WriteFields<#selector> for #name {
        fn write_fields<__SwanP: #runtime::sheer::Pass>(&self, __swan_sel: &#selector, __swan_to: &mut __SwanP) -> ::core::result::Result<(), __SwanP::Stop> {
          let Self { #(#names: #slots),* } = self;
          #(__swan_to.field::<#markers, _>(&#heads, ::core::option::Option::Some(#slots), #wants)?;)* ::core::result::Result::Ok(())
        }
      }
      #[allow(clippy::redundant_closure)]
      fn #reader #helper_gen (__swan_old: ::core::option::Option<#name>, __swan_r: &mut #runtime::sheer::Reader<'_>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<#name, #runtime::error::DecodeError> {
        let __swan_at = __swan_r.offset(); #(let mut #slots = ::core::option::Option::None;)*
        if let ::core::option::Option::Some(#name { #(#names: #olds),* }) = __swan_old { #(#slots = ::core::option::Option::Some(#olds);)* }
        #runtime::sheer::field::read_fields_with_policy::<#words, _, _>(__swan_r, __swan_cx, #deny_unknown, |__swan_key| #classifier(__swan_key), |__swan_field, __swan_record| match __swan_field {
          #(#index::#variants => __swan_record.value::<#markers, _>(&mut #slots),)*
        })?;
        ::core::result::Result::Ok(#name { #(#finish,)* })
      }
      impl<'__swan_de #owned_gen> #runtime::sheer::DecodeBody<'__swan_de #alloc_arg> for #name {
        fn decode_body(__swan_r: &mut #runtime::sheer::Reader<'__swan_de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<Self, #runtime::error::DecodeError> { #reader(::core::option::Option::None, __swan_r, __swan_cx) }
        fn merge_body(self, __swan_r: &mut #runtime::sheer::Reader<'__swan_de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer #alloc_arg>) -> ::core::result::Result<Self, #runtime::error::DecodeError> { #reader(::core::option::Option::Some(self), __swan_r, __swan_cx) }
      }
      #partial_impl
      #borrowed_impl
      #partial_borrowed_impl
      #atomic_partial
      #atomic_borrowed_partial
      #runtime::sheer_codec! {
        message [] #name;
        #shape_codec
        #whole_read
        #partial_codec
        #loan_codec
        #partial_loan_codec
      }
      #inherent_decode
    };
  })
}

fn emit_borrowed(
  plan: &Plan,
  message: &MessagePlan,
  flavor: &FlavorPlan,
  options: &EmitOptions,
) -> TokenStream {
  let runtime = options.runtime();
  let name = plan.ident();
  let selector = plan.selector_name().expect("borrowed selector");
  let index = plan.index_name().expect("borrowed index");
  let fields = plan.fields();
  let names: Vec<_> = fields.iter().map(|field| field.ident()).collect();
  let markers: Vec<_> = fields
    .iter()
    .map(|field| marker(field, false, options))
    .collect();
  let tags: Vec<_> = fields.iter().map(|field| field.tag()).collect();
  let variants: Vec<_> = fields
    .iter()
    .map(|field| field.index_variant().expect("field index"))
    .collect();
  let wants: Vec<_> = fields
    .iter()
    .map(|field| field.want_name().expect("field selector"))
    .collect();
  let heads: Vec<_> = (0..fields.len())
    .map(|i| format_ident!("__swan_head_{i}", span = Span::mixed_site()))
    .collect();
  let identifiers: Vec<_> = (0..fields.len())
    .map(|i| format_ident!("__swan_head_value_{i}", span = Span::mixed_site()))
    .collect();
  let slots: Vec<_> = (0..fields.len())
    .map(|i| format_ident!("__swan_slot_{i}", span = Span::mixed_site()))
    .collect();
  let olds: Vec<_> = (0..fields.len())
    .map(|i| format_ident!("__swan_old_{i}", span = Span::mixed_site()))
    .collect();
  let name_text = bare_ident(name);
  let qualified: Vec<_> = fields
    .iter()
    .map(|field| format!("{name_text}.{}", bare_ident(field.ident())))
    .collect();
  let classifier = format_ident!("__swan_field_of", span = Span::mixed_site());
  let reader = format_ident!("__swan_read", span = Span::mixed_site());
  let words = plan.reader_words();
  let deny = plan.deny_unknown_fields();
  let lifetimes: Vec<_> = message
    .generics()
    .lifetimes()
    .map(|p| &p.lifetime)
    .collect();
  let static_args: Vec<_> = lifetimes
    .iter()
    .map(|_| syn::Lifetime::new("'static", Span::mixed_site()))
    .collect();
  let mut de_name = "__swan_de".to_string();
  while lifetimes
    .iter()
    .any(|l| crate::same_name(*l, de_name.as_str()))
  {
    de_name.push('_');
  }
  let de = syn::Lifetime::new(&format!("'{de_name}"), Span::mixed_site());
  let lent = message.lent_lifetimes();
  let de_decl = if lent.is_empty() {
    quote!(#de)
  } else {
    quote!(#de: #(#lent)+*)
  };
  let (field_outer, field_inner) =
    crate::field_codecs::emit(plan, flavor, options, &heads, &classifier);
  let reads = if message.unreadable() {
    TokenStream::new()
  } else {
    quote_spanned! { Span::mixed_site()=>
      #[allow(clippy::redundant_closure)]
      fn #reader<#de_decl, #(#lifetimes),*>(__swan_old: ::core::option::Option<#name<#(#lifetimes),*>>, __swan_r: &mut #runtime::sheer::Reader<#de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<#name<#(#lifetimes),*>, #runtime::error::DecodeError> {
        let __swan_at = __swan_r.offset(); #(let mut #slots = ::core::option::Option::None;)*
        if let ::core::option::Option::Some(#name { #(#names: #olds),* }) = __swan_old { #(#slots = ::core::option::Option::Some(#olds);)* }
        #runtime::sheer::field::read_fields_with_policy::<#words, _, _>(__swan_r, __swan_cx, #deny, |__swan_key| #classifier(__swan_key), |__swan_field, __swan_record| match __swan_field {
          #(#index::#variants => __swan_record.value::<#markers, _>(&mut #slots),)*
        })?;
        ::core::result::Result::Ok(#name { #(#names: #runtime::sheer::field::finish_field::<#markers, _, _>(#slots, #qualified, __swan_at, __swan_cx)?,)* })
      }
      impl<#de_decl, #(#lifetimes),*> #runtime::sheer::DecodeBody<#de> for #name<#(#lifetimes),*> {
        fn decode_body(__swan_r: &mut #runtime::sheer::Reader<#de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<Self, #runtime::error::DecodeError> { #reader(::core::option::Option::None, __swan_r, __swan_cx) }
        fn merge_body(self, __swan_r: &mut #runtime::sheer::Reader<#de>, __swan_cx: &mut #runtime::context::DecodeCx<'_, #runtime::sheer::Sheer>) -> ::core::result::Result<Self, #runtime::error::DecodeError> { #reader(::core::option::Option::Some(self), __swan_r, __swan_cx) }
      }
      #runtime::sheer_codec! { read [#de_decl, #(#lifetimes),*] #de #name<#(#lifetimes),*> as #name<#(#lifetimes),*>; }
    }
  };
  quote_spanned! { Span::mixed_site()=>
    #field_outer
    #[allow(single_use_lifetimes, deprecated)]
    const _: () = {
      #(#[allow(non_upper_case_globals)] const #heads: #runtime::sheer::field::Head = #runtime::sheer::field::Head::field::<#markers>(#tags);)*
      #[inline(always)]
      #[allow(non_upper_case_globals)]
      fn #classifier(__swan_key: #runtime::sheer::Key) -> ::core::option::Option<(#index, #runtime::sheer::field::Form)> {
        #(const #identifiers: ::core::primitive::u32 = #heads.identifier();)*
        match __swan_key.identifier() {
          #(#identifiers => ::core::option::Option::Some((#index::#variants, #runtime::sheer::field::Form::Value)),)*
          _ => #runtime::sheer::field::null_element(__swan_key, <#name<#(#static_args),*> as #runtime::shape::Message>::TAGS, #index::at),
        }
      }
      #field_inner
      impl<#(#lifetimes),*> #runtime::sheer::Whole for #name<#(#lifetimes),*> { type Selector = #selector; }
      impl<#(#lifetimes),*> #runtime::sheer::WriteFields<#selector> for #name<#(#lifetimes),*> {
        fn write_fields<__SwanP: #runtime::sheer::Pass>(&self, __swan_sel: &#selector, __swan_to: &mut __SwanP) -> ::core::result::Result<(), __SwanP::Stop> {
          let Self { #(#names: #slots),* } = self;
          #(__swan_to.field::<#markers, _>(&#heads, ::core::option::Option::Some(#slots), __swan_sel.#wants())?;)* ::core::result::Result::Ok(())
        }
      }
      #runtime::sheer_codec! { message [#(#lifetimes),*] #name<#(#lifetimes),*>; }
      #reads
    };
  }
}

fn emit_enum(plan: &Plan, enumeration: &EnumPlan, options: &EmitOptions) -> TokenStream {
  let runtime = options.runtime();
  let name = plan.ident();
  let repr = enumeration.repr().rust_type();
  let known: Vec<_> = enumeration
    .variants()
    .iter()
    .filter(|variant| !variant.unknown())
    .collect();
  let variants: Vec<_> = known.iter().map(|variant| variant.ident()).collect();
  let numbers: Vec<_> = known
    .iter()
    .map(|variant| variant.number().expect("known enum number"))
    .collect();
  let unknown = enumeration.unknown().map(|variant| variant.ident());
  let unknown_arm = unknown.map(
    |variant| quote_spanned!(Span::mixed_site()=> #name::#variant(__swan_number) => __swan_number,),
  );
  let unknown_return = match unknown {
    ::core::option::Option::Some(variant) => {
      quote_spanned!(Span::mixed_site()=> ::core::option::Option::Some(#name::#variant(__swan_number)))
    }
    ::core::option::Option::None => quote!(::core::option::Option::None),
  };
  let unknown_check = unknown.map(|variant| quote!(const _: fn(#repr) -> #name = #name::#variant;));
  let schema_name = bare_ident(name);
  quote_spanned! { Span::mixed_site()=>
    #[allow(deprecated)]
    const _: () = {
      #unknown_check
      impl #runtime::enumeration::Enum for #name {
        type Repr = #repr;
        const NAME: &'static ::core::primitive::str = #schema_name;
        fn number(self) -> #repr { match self { #(#name::#variants => #numbers as #repr,)* #unknown_arm } }
        fn from_number(__swan_number: #repr) -> ::core::option::Option<Self> {
          #(if __swan_number == #numbers as #repr { return ::core::option::Option::Some(#name::#variants); })*
          #unknown_return
        }
      }
      #runtime::enum_leaf!(#name: Sheer);
    };
  }
}

impl FlavorEmitter for SheerEmitter {
  fn emit(
    &self,
    plan: &Plan,
    flavor: &FlavorPlan,
    options: &EmitOptions,
  ) -> Result<TokenStream, PlanError> {
    match plan.item() {
      PlanItem::Message(message) => match message.form() {
        MessageForm::Owned => emit_owned(plan, message, flavor, options),
        MessageForm::Borrowed => Ok(emit_borrowed(plan, message, flavor, options)),
        MessageForm::Equivalent { target, .. } => crate::equivalent::emit(plan, target, options),
      },
      PlanItem::Enum(enumeration) => Ok(emit_enum(plan, enumeration, options)),
      PlanItem::Union(_) | PlanItem::Interface(_) => unreachable!("unsupported full item"),
    }
  }
}
