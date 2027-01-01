use crate::{
  EmitOptions, FlavorPlan, Plan, bare_ident, sheer,
  sheer_shapes::{doc_attr, field_docs},
};
use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};

pub(crate) fn emit(
  plan: &Plan,
  flavor: &FlavorPlan,
  options: &EmitOptions,
  heads: &[Ident],
  classifier: &Ident,
) -> (TokenStream, TokenStream) {
  let runtime = options.runtime();
  let name = plan.ident();
  let name_text = bare_ident(name);
  let visibility = plan.visibility();
  let fields = plan.fields();
  let flavor_fields = flavor.fields();
  let flags: Vec<_> = (0..fields.len())
    .map(|i| format_ident!("__SwanF{i}", span = Span::mixed_site()))
    .collect();
  let mut outer = TokenStream::new();
  let mut inner = TokenStream::new();

  if let (
    ::core::option::Option::Some(selector),
    ::core::option::Option::Some(index),
    ::core::option::Option::Some(retain),
  ) = (
    plan.selector_name(),
    plan.index_name(),
    flavor.retain_builder_name(),
  ) {
    let retain_doc = doc_attr(&format!(
      "Asynchronous selector filter builder for `{name_text}`."
    ));
    let methods: Vec<_> = fields.iter().map(|field| {
      let method = field.retain_name().expect("retained selector field");
      let variant = field.index_variant().expect("selector index");
      let method_doc = field_docs(
        field.docs(),
        &format!("Retains `{}` when the future resolves to `true`.", bare_ident(field.ident())),
      );
      quote! {
        #[allow(dead_code, non_snake_case)]
        impl #selector {
          #method_doc
          pub fn #method<__SwanE, __SwanF: ::core::future::Future<Output = ::core::result::Result<::core::primitive::bool, __SwanE>>>(self, __swan_future: __SwanF) -> #retain<#runtime::sheer::fetch::More<#runtime::sheer::fetch::Nil, __SwanF, ::core::primitive::bool, #index>> {
            #retain { selector: self, pending: #runtime::sheer::fetch::Nil }.#method(__swan_future)
          }
        }
        #[allow(dead_code, non_snake_case)]
        impl<__SwanP> #retain<__SwanP> {
          #method_doc
          pub fn #method<__SwanE, __SwanF: ::core::future::Future<Output = ::core::result::Result<::core::primitive::bool, __SwanE>>>(self, __swan_future: __SwanF) -> #retain<#runtime::sheer::fetch::More<__SwanP, __SwanF, ::core::primitive::bool, #index>> {
            let __swan_field = #index::#variant;
            let __swan_enabled = self.selector.contains(__swan_field);
            #retain { selector: self.selector, pending: #runtime::sheer::fetch::more_if(self.pending, __swan_future, __swan_field, __swan_enabled) }
          }
        }
      }
    }).collect();
    outer.extend(quote! { #retain_doc #[must_use] #[allow(dead_code, non_camel_case_types)] #visibility struct #retain<__SwanP = #runtime::sheer::fetch::Nil> { selector: #selector, pending: __SwanP } });
    inner.extend(quote! {
      impl #runtime::sheer::fetch::RetainField<#selector> for #index {
        fn remove(&self, __swan_selector: &mut #selector) { __swan_selector.remove(*self); }
      }
      #(#methods)*
      #[allow(dead_code)]
      impl<__SwanP> #retain<__SwanP> {
        #[doc = " Runs the pending retain checks and returns the resulting selector."]
        pub fn join<__SwanE>(self) -> #runtime::sheer::fetch::RetainJoin<#selector, __SwanP, __SwanE>
        where __SwanP: #runtime::sheer::fetch::Runs<__SwanE> + #runtime::sheer::fetch::Retains<#selector> {
          #runtime::sheer::fetch::retain_join(self.selector, self.pending)
        }
      }
    });
  }
  if !plan.field_codecs() {
    return (outer, inner);
  }

  let index = plan.index_name().expect("field index");
  let encoder = flavor.encoder_name().expect("whole encoder");
  let decoder = flavor.decoder_name().expect("whole decoder");
  let field_enum = flavor.field_enum_name().expect("whole field enum");
  let words = plan.reader_words();
  let variants: Vec<_> = flavor_fields
    .iter()
    .map(|field| field.decoder_variant().expect("whole field variant"))
    .collect();
  let index_variants: Vec<_> = fields
    .iter()
    .map(|field| field.index_variant().expect("field index variant"))
    .collect();
  let markers: Vec<_> = fields
    .iter()
    .map(|field| sheer::marker(field, false, options))
    .collect();
  let cursor = quote!(#runtime::sheer::field::cursor);
  let handles = quote!(#runtime::sheer::field_decoder);
  let encoder_doc = doc_attr(&format!("Field-by-field encoder for `{name_text}`."));
  let field_enum_doc = doc_attr(&format!("A field yielded by `{}`.", bare_ident(decoder)));
  let decoder_doc = doc_attr(&format!("Field-by-field decoder for `{name_text}`."));
  let variant_docs: Vec<_> = fields
    .iter()
    .map(|field| {
      field_docs(
        field.docs(),
        &format!("Field `{}`.", bare_ident(field.ident())),
      )
    })
    .collect();
  outer.extend(quote! {
    #encoder_doc
    #[must_use]
    #[allow(dead_code, non_camel_case_types, non_upper_case_globals, private_interfaces, private_bounds)]
    #visibility struct #encoder<'c, __SwanS: #runtime::sheer::field_encoder::Space, __SwanL: #runtime::sheer::field_encoder::LengthMemory = #runtime::sheer::field_encoder::Unnamed, #(const #flags: ::core::primitive::bool = false,)* __SwanP = #runtime::sheer::fetch::Nil> {
      writer: #runtime::sheer::field_encoder::FieldWriter<'c, __SwanS, __SwanL>, pending: __SwanP,
    }
    #field_enum_doc
    #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds, deprecated, clippy::enum_variant_names)]
    #visibility enum #field_enum<'f, 'de, 'c, __SwanA = #runtime::alloc::Global> {
      #(#variant_docs #variants(#handles::Value<'f, 'de, 'c, #index, #words, __SwanA, #markers>),)*
    }
    #decoder_doc
    #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds)]
    #visibility struct #decoder<'de, 'c, __SwanA = #runtime::alloc::Global> { cursor: #cursor::Cursor<'de, 'c, #index, #words, __SwanA> }
  });
  let mut transitions = Vec::new();
  for (i, (field, names)) in fields.iter().zip(flavor_fields).enumerate() {
    let head = &heads[i];
    let encode = names.encode_name().expect("field encoder method");
    let fetch = names.fetch_name().expect("field fetch method");
    let marker = sheer::marker(field, false, options);
    let value_marker = sheer::marker(field, true, options);
    let field_text = bare_ident(field.ident());
    let encode_doc = field_docs(field.docs(), &format!("Encodes field `{field_text}`."));
    let fetch_doc = field_docs(
      field.docs(),
      &format!("Schedules field `{field_text}` to be fetched and encoded."),
    );
    let other: Vec<&Ident> = flags
      .iter()
      .enumerate()
      .filter_map(|(j, flag)| (i != j).then_some(flag))
      .collect();
    let before: Vec<_> = flags
      .iter()
      .enumerate()
      .map(|(j, flag)| if i == j { quote!(false) } else { quote!(#flag) })
      .collect();
    let after: Vec<_> = flags
      .iter()
      .enumerate()
      .map(|(j, flag)| if i == j { quote!(true) } else { quote!(#flag) })
      .collect();
    let arg = if field.nullable() {
      quote!(::core::option::Option<__SwanV>)
    } else {
      quote!(__SwanV)
    };
    let value_bound = if field.nullable() {
      quote!(#runtime::source::Source<#runtime::sheer::Sheer, #value_marker, Null = #runtime::shape::Never>)
    } else {
      quote!(#runtime::source::Source<#runtime::sheer::Sheer, #value_marker>)
    };
    transitions.push(quote! {
      #[allow(dead_code, non_snake_case, non_upper_case_globals, private_interfaces, private_bounds, clippy::type_complexity)]
      impl<'c, __SwanS: #runtime::sheer::field_encoder::Space, __SwanL: #runtime::sheer::field_encoder::LengthMemory, __SwanP, #(const #other: ::core::primitive::bool),*> #encoder<'c, __SwanS, __SwanL, #(#before,)* __SwanP> {
        #encode_doc
        pub fn #encode<__SwanV: #value_bound>(mut self, __swan_value: #arg) -> ::core::result::Result<#encoder<'c, __SwanS, __SwanL, #(#after,)* __SwanP>, #runtime::error::EncodeError> {
          self.writer.field::<#marker, _>(&#head, &__swan_value)?;
          ::core::result::Result::Ok(#encoder { writer: self.writer, pending: self.pending })
        }
        #fetch_doc
        pub fn #fetch<__SwanV: #value_bound, __SwanE, __SwanF: ::core::future::Future<Output = ::core::result::Result<#arg, __SwanE>>>(self, __swan_future: __SwanF) -> #encoder<'c, __SwanS, __SwanL, #(#after,)* #runtime::sheer::fetch::More<__SwanP, __SwanF, #arg, #runtime::sheer::fetch::Field<#marker>>> {
          #encoder { writer: self.writer, pending: #runtime::sheer::fetch::more(self.pending, __swan_future, #runtime::sheer::fetch::field(#head)) }
        }
      }
    });
  }
  let optional_flags: Vec<_> = fields
    .iter()
    .zip(&flags)
    .filter_map(|(field, flag)| (field.nullable() || field.default().is_some()).then_some(flag))
    .collect();
  let finish_flags: Vec<_> = fields
    .iter()
    .zip(&flags)
    .map(|(field, flag)| {
      if field.nullable() || field.default().is_some() {
        quote!(#flag)
      } else {
        quote!(true)
      }
    })
    .collect();
  let deny_unknown = plan.deny_unknown_fields();
  inner.extend(quote! {
    #[allow(dead_code, private_interfaces, private_bounds)]
    impl #name {
      #[doc = " Starts a field-by-field encoder."]
      pub fn encoder<'c, __SwanQ: #runtime::sheer::field_encoder::Place>(__swan_place: __SwanQ, __swan_context: &'c #runtime::sheer::Context) -> #encoder<'c, __SwanQ::Space> {
        #encoder { writer: #runtime::sheer::field_encoder::FieldWriter::new(__swan_place, __swan_context, #runtime::sheer::field_encoder::Unnamed), pending: #runtime::sheer::fetch::Nil }
      }
      #[doc = " Starts a field-by-field encoder using the given allocator."]
      pub fn encoder_in<'c, __SwanQ: #runtime::sheer::field_encoder::Place, __SwanA: #runtime::alloc::Allocator>(__swan_place: __SwanQ, __swan_context: &'c #runtime::sheer::Context, __swan_alloc: &'c __SwanA) -> #encoder<'c, __SwanQ::Space, &'c __SwanA> {
        #encoder { writer: #runtime::sheer::field_encoder::FieldWriter::new(__swan_place, __swan_context, __swan_alloc), pending: #runtime::sheer::fetch::Nil }
      }
      #[doc = " Starts a field-by-field decoder."]
      pub fn decoder<'de, 'c>(__swan_input: &'de [::core::primitive::u8], __swan_context: &'c #runtime::sheer::Context) -> #decoder<'de, 'c> { Self::decoder_in(__swan_input, __swan_context, #runtime::alloc::global()) }
      #[doc = " Starts a field-by-field decoder using the given allocator."]
      pub fn decoder_in<'de, 'c, __SwanA>(__swan_input: &'de [::core::primitive::u8], __swan_context: &'c #runtime::sheer::Context, __swan_alloc: __SwanA) -> #decoder<'de, 'c, __SwanA> { #decoder { cursor: #cursor::Cursor::new_in(__swan_input, __swan_context, __swan_alloc) } }
    }
    #(#transitions)*
    #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
    impl<'c, __SwanS: #runtime::sheer::field_encoder::Space, __SwanL: #runtime::sheer::field_encoder::LengthMemory, __SwanP, #(const #flags: ::core::primitive::bool),*> #encoder<'c, __SwanS, __SwanL, #(#flags,)* __SwanP> {
      #[doc = " Runs the scheduled field fetches and writes their encoded values."]
      pub fn join<__SwanE>(self) -> #runtime::sheer::fetch::Join<#encoder<'c, __SwanS, __SwanL, #(#flags,)* #runtime::sheer::fetch::Nil>, __SwanP, __SwanE>
      where __SwanE: ::core::convert::From<#runtime::error::EncodeError>, __SwanP: #runtime::sheer::fetch::Runs<__SwanE> + #runtime::sheer::fetch::Writes<#runtime::sheer::field_encoder::FieldWriter<'c, __SwanS, __SwanL>> {
        let __swan_end = #encoder { writer: self.writer, pending: #runtime::sheer::fetch::Nil };
        #runtime::sheer::fetch::join(__swan_end, self.pending, |__swan_end, __swan_pending| #runtime::sheer::fetch::Writes::write(__swan_pending, &mut __swan_end.writer))
      }
    }
    #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
    impl<__SwanS: #runtime::sheer::field_encoder::Space, __SwanL: #runtime::sheer::field_encoder::LengthMemory, #(const #optional_flags: ::core::primitive::bool),*> #encoder<'_, __SwanS, __SwanL, #(#finish_flags,)* #runtime::sheer::fetch::Nil> {
      #[doc = " Finishes encoding and returns the output buffer."]
      pub fn finish(self) -> ::core::result::Result<__SwanS::Output, #runtime::error::EncodeError> { self.writer.finish() }
    }
    #[allow(dead_code, private_interfaces, private_bounds, clippy::should_implement_trait, clippy::redundant_closure)]
    impl<'de, 'c, __SwanA> #decoder<'de, 'c, __SwanA> {
      #[doc = " Reads the next field from the input."]
      pub fn next(&mut self) -> ::core::result::Result<::core::option::Option<#field_enum<'_, 'de, 'c, __SwanA>>, #runtime::error::DecodeError> {
        let ::core::option::Option::Some(__swan_field) = self.cursor.next_with_policy(|__swan_key| #classifier(__swan_key), |_| true, #deny_unknown)? else { return ::core::result::Result::Ok(::core::option::Option::None); };
        ::core::result::Result::Ok(::core::option::Option::Some(match __swan_field { #(#index::#index_variants => #field_enum::#variants(self.cursor.value()),)* }))
      }
    }
  });
  if let (
    ::core::option::Option::Some(selector),
    ::core::option::Option::Some(partial_encoder),
    ::core::option::Option::Some(partial_decoder),
    ::core::option::Option::Some(partial_field),
  ) = (
    plan.selector_name(),
    flavor.partial_encoder_name(),
    flavor.partial_decoder_name(),
    flavor.partial_field_enum_name(),
  ) {
    let wants: Vec<_> = fields
      .iter()
      .map(|field| field.want_name().expect("partial field selector"))
      .collect();
    let partial_variants: Vec<_> = flavor_fields
      .iter()
      .map(|field| {
        field
          .partial_decoder_variant()
          .expect("partial field variant")
      })
      .collect();
    let values: Vec<_> = fields
      .iter()
      .map(|field| sheer::marker(field, true, options))
      .collect();
    let partial_encoder_doc = doc_attr(&format!(
      "Selected field-by-field encoder for `{name_text}`."
    ));
    let partial_field_doc = doc_attr(&format!(
      "A selected field yielded by `{}`.",
      bare_ident(partial_decoder)
    ));
    let partial_decoder_doc = doc_attr(&format!(
      "Selected field-by-field decoder for `{name_text}`."
    ));
    outer.extend(quote! {
      #partial_encoder_doc
      #[must_use]
      #[allow(dead_code, non_camel_case_types, non_upper_case_globals, private_interfaces, private_bounds)]
      #visibility struct #partial_encoder<'s, 'c, __SwanS: #runtime::sheer::field_encoder::Space, __SwanL: #runtime::sheer::field_encoder::LengthMemory = #runtime::sheer::field_encoder::Unnamed, #(const #flags: ::core::primitive::bool = false,)* __SwanP = #runtime::sheer::fetch::Nil> {
        writer: #runtime::sheer::field_encoder::FieldWriter<'c, __SwanS, __SwanL>, selector: &'s #selector, pending: __SwanP,
      }
      #partial_field_doc
      #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds, deprecated, clippy::enum_variant_names)]
      #visibility enum #partial_field<'f, 'de, 'c, 's, __SwanA = #runtime::alloc::Global> {
        #(#variant_docs #partial_variants(#handles::PartialValue<'f, 'de, 'c, 's, #index, #words, __SwanA, #values>),)*
      }
      #partial_decoder_doc
      #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds)]
      #visibility struct #partial_decoder<'de, 'c, 's, __SwanA = #runtime::alloc::Global> { cursor: #cursor::Cursor<'de, 'c, #index, #words, __SwanA>, selector: &'s #selector }
    });
    let mut transitions = Vec::new();
    for (i, (field, names)) in fields.iter().zip(flavor_fields).enumerate() {
      let head = &heads[i];
      let want = &wants[i];
      let encode = names.encode_name().expect("partial encoder method");
      let fetch = names.fetch_name().expect("partial fetch method");
      let marker = &markers[i];
      let value_marker = &values[i];
      let field_text = bare_ident(field.ident());
      let encode_doc = field_docs(
        field.docs(),
        &format!("Encodes field `{field_text}` when selected."),
      );
      let fetch_doc = field_docs(
        field.docs(),
        &format!("Schedules field `{field_text}` to be fetched and encoded when selected."),
      );
      let other: Vec<&Ident> = flags
        .iter()
        .enumerate()
        .filter_map(|(j, flag)| (i != j).then_some(flag))
        .collect();
      let before: Vec<_> = flags
        .iter()
        .enumerate()
        .map(|(j, flag)| if i == j { quote!(false) } else { quote!(#flag) })
        .collect();
      let after: Vec<_> = flags
        .iter()
        .enumerate()
        .map(|(j, flag)| if i == j { quote!(true) } else { quote!(#flag) })
        .collect();
      let arg = if field.nullable() {
        quote!(::core::option::Option<__SwanV>)
      } else {
        quote!(__SwanV)
      };
      transitions.push(quote! {
        #[allow(dead_code, non_snake_case, non_upper_case_globals, private_interfaces, private_bounds, clippy::type_complexity)]
        impl<'s, 'c, __SwanS: #runtime::sheer::field_encoder::Space, __SwanL: #runtime::sheer::field_encoder::LengthMemory, __SwanP, #(const #other: ::core::primitive::bool),*> #partial_encoder<'s, 'c, __SwanS, __SwanL, #(#before,)* __SwanP> {
          #encode_doc
          pub fn #encode<__SwanV: #runtime::codec::PartialEncode<#runtime::sheer::Sheer, #value_marker>>(mut self, __swan_value: #arg) -> ::core::result::Result<#partial_encoder<'s, 'c, __SwanS, __SwanL, #(#after,)* __SwanP>, #runtime::error::EncodeError> {
            self.writer.selected_field::<#marker, _>(&#head, &__swan_value, self.selector.#want())?;
            ::core::result::Result::Ok(#partial_encoder { writer: self.writer, selector: self.selector, pending: self.pending })
          }
          #fetch_doc
          pub fn #fetch<__SwanV: #runtime::codec::PartialEncode<#runtime::sheer::Sheer, #value_marker>, __SwanE, __SwanF: ::core::future::Future<Output = ::core::result::Result<#arg, __SwanE>>>(self, __swan_future: __SwanF) -> #partial_encoder<'s, 'c, __SwanS, __SwanL, #(#after,)* #runtime::sheer::fetch::More<__SwanP, __SwanF, #arg, #runtime::sheer::fetch::SelectedField<'s, #marker>>> {
            let __swan_want = self.selector.#want(); let __swan_enabled = !::core::matches!(__swan_want, #runtime::selector::Want::None);
            #partial_encoder { writer: self.writer, selector: self.selector, pending: #runtime::sheer::fetch::more_if(self.pending, __swan_future, #runtime::sheer::fetch::selected_field(#head, __swan_want), __swan_enabled) }
          }
        }
      });
    }
    inner.extend(quote! {
      #[allow(dead_code, private_interfaces, private_bounds)]
      impl #name {
        #[doc = " Starts a selected field-by-field encoder."]
        pub fn partial_encoder<'s, 'c, __SwanQ: #runtime::sheer::field_encoder::Place>(__swan_place: __SwanQ, __swan_selector: &'s #selector, __swan_context: &'c #runtime::sheer::Context) -> #partial_encoder<'s, 'c, __SwanQ::Space> {
          #partial_encoder { writer: #runtime::sheer::field_encoder::FieldWriter::new(__swan_place, __swan_context, #runtime::sheer::field_encoder::Unnamed), selector: __swan_selector, pending: #runtime::sheer::fetch::Nil }
        }
        #[doc = " Starts a selected field-by-field encoder using the given allocator."]
        pub fn partial_encoder_in<'s, 'c, __SwanQ: #runtime::sheer::field_encoder::Place, __SwanA: #runtime::alloc::Allocator>(__swan_place: __SwanQ, __swan_selector: &'s #selector, __swan_context: &'c #runtime::sheer::Context, __swan_alloc: &'c __SwanA) -> #partial_encoder<'s, 'c, __SwanQ::Space, &'c __SwanA> {
          #partial_encoder { writer: #runtime::sheer::field_encoder::FieldWriter::new(__swan_place, __swan_context, __swan_alloc), selector: __swan_selector, pending: #runtime::sheer::fetch::Nil }
        }
        #[doc = " Starts a selected field-by-field decoder."]
        pub fn partial_decoder<'de, 'c, 's>(__swan_input: &'de [::core::primitive::u8], __swan_selector: &'s #selector, __swan_context: &'c #runtime::sheer::Context) -> #partial_decoder<'de, 'c, 's> { Self::partial_decoder_in(__swan_input, __swan_selector, __swan_context, #runtime::alloc::global()) }
        #[doc = " Starts a selected field-by-field decoder using the given allocator."]
        pub fn partial_decoder_in<'de, 'c, 's, __SwanA>(__swan_input: &'de [::core::primitive::u8], __swan_selector: &'s #selector, __swan_context: &'c #runtime::sheer::Context, __swan_alloc: __SwanA) -> #partial_decoder<'de, 'c, 's, __SwanA> { #partial_decoder { cursor: #cursor::Cursor::new_in(__swan_input, __swan_context, __swan_alloc), selector: __swan_selector } }
      }
      #(#transitions)*
      #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
      impl<'s, 'c, __SwanS: #runtime::sheer::field_encoder::Space, __SwanL: #runtime::sheer::field_encoder::LengthMemory, __SwanP, #(const #flags: ::core::primitive::bool),*> #partial_encoder<'s, 'c, __SwanS, __SwanL, #(#flags,)* __SwanP> {
        #[doc = " Runs the scheduled field fetches and writes their selected values."]
        pub fn join<__SwanE>(self) -> #runtime::sheer::fetch::Join<#partial_encoder<'s, 'c, __SwanS, __SwanL, #(#flags,)* #runtime::sheer::fetch::Nil>, __SwanP, __SwanE>
        where __SwanE: ::core::convert::From<#runtime::error::EncodeError>, __SwanP: #runtime::sheer::fetch::Runs<__SwanE> + #runtime::sheer::fetch::Writes<#runtime::sheer::field_encoder::FieldWriter<'c, __SwanS, __SwanL>> {
          let __swan_end = #partial_encoder { writer: self.writer, selector: self.selector, pending: #runtime::sheer::fetch::Nil };
          #runtime::sheer::fetch::join(__swan_end, self.pending, |__swan_end, __swan_pending| #runtime::sheer::fetch::Writes::write(__swan_pending, &mut __swan_end.writer))
        }
      }
      #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
      impl<__SwanS: #runtime::sheer::field_encoder::Space, __SwanL: #runtime::sheer::field_encoder::LengthMemory, #(const #flags: ::core::primitive::bool),*> #partial_encoder<'_, '_, __SwanS, __SwanL, #(#flags,)* #runtime::sheer::fetch::Nil> {
        #[doc = " Finishes encoding and returns the output buffer."]
        pub fn finish(self) -> ::core::result::Result<__SwanS::Output, #runtime::error::EncodeError> { self.writer.finish() }
      }
      #[allow(dead_code, private_interfaces, private_bounds, clippy::should_implement_trait, clippy::redundant_closure)]
      impl<'de, 'c, 's, __SwanA> #partial_decoder<'de, 'c, 's, __SwanA> {
        #[doc = " Reads the next selected field from the input."]
        pub fn next(&mut self) -> ::core::result::Result<::core::option::Option<#partial_field<'_, 'de, 'c, 's, __SwanA>>, #runtime::error::DecodeError> {
          let __swan_selector = self.selector;
          let ::core::option::Option::Some(__swan_field) = self.cursor.next_with_policy(|__swan_key| #classifier(__swan_key), |__swan_field| __swan_selector.contains(__swan_field), #deny_unknown)? else { return ::core::result::Result::Ok(::core::option::Option::None); };
          ::core::result::Result::Ok(::core::option::Option::Some(match __swan_field { #(#index::#index_variants => #partial_field::#partial_variants(self.cursor.partial_value(__swan_selector.#wants())),)* }))
        }
      }
    });
  }
  (outer, inner)
}
