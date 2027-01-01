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
    .map(|i| format_ident!("__BrinaF{i}", span = Span::mixed_site()))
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
          pub fn #method<__BrinaE, __BrinaF: ::core::future::Future<Output = ::core::result::Result<::core::primitive::bool, __BrinaE>>>(self, __brina_future: __BrinaF) -> #retain<#runtime::sheer::fetch::More<#runtime::sheer::fetch::Nil, __BrinaF, ::core::primitive::bool, #index>> {
            #retain { selector: self, pending: #runtime::sheer::fetch::Nil }.#method(__brina_future)
          }
        }
        #[allow(dead_code, non_snake_case)]
        impl<__BrinaP> #retain<__BrinaP> {
          #method_doc
          pub fn #method<__BrinaE, __BrinaF: ::core::future::Future<Output = ::core::result::Result<::core::primitive::bool, __BrinaE>>>(self, __brina_future: __BrinaF) -> #retain<#runtime::sheer::fetch::More<__BrinaP, __BrinaF, ::core::primitive::bool, #index>> {
            let __brina_field = #index::#variant;
            let __brina_enabled = self.selector.contains(__brina_field);
            #retain { selector: self.selector, pending: #runtime::sheer::fetch::more_if(self.pending, __brina_future, __brina_field, __brina_enabled) }
          }
        }
      }
    }).collect();
    outer.extend(quote! { #retain_doc #[must_use] #[allow(dead_code, non_camel_case_types)] #visibility struct #retain<__BrinaP = #runtime::sheer::fetch::Nil> { selector: #selector, pending: __BrinaP } });
    inner.extend(quote! {
      impl #runtime::sheer::fetch::RetainField<#selector> for #index {
        fn remove(&self, __brina_selector: &mut #selector) { __brina_selector.remove(*self); }
      }
      #(#methods)*
      #[allow(dead_code)]
      impl<__BrinaP> #retain<__BrinaP> {
        #[doc = " Runs the pending retain checks and returns the resulting selector."]
        pub fn join<__BrinaE>(self) -> #runtime::sheer::fetch::RetainJoin<#selector, __BrinaP, __BrinaE>
        where __BrinaP: #runtime::sheer::fetch::Runs<__BrinaE> + #runtime::sheer::fetch::Retains<#selector> {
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
    #visibility struct #encoder<'c, __BrinaS: #runtime::sheer::field_encoder::Space, __BrinaL: #runtime::sheer::field_encoder::LengthMemory = #runtime::sheer::field_encoder::Unnamed, #(const #flags: ::core::primitive::bool = false,)* __BrinaP = #runtime::sheer::fetch::Nil> {
      writer: #runtime::sheer::field_encoder::FieldWriter<'c, __BrinaS, __BrinaL>, pending: __BrinaP,
    }
    #field_enum_doc
    #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds, deprecated, clippy::enum_variant_names)]
    #visibility enum #field_enum<'f, 'de, 'c, __BrinaA = #runtime::alloc::Global> {
      #(#variant_docs #variants(#handles::Value<'f, 'de, 'c, #index, #words, __BrinaA, #markers>),)*
    }
    #decoder_doc
    #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds)]
    #visibility struct #decoder<'de, 'c, __BrinaA = #runtime::alloc::Global> { cursor: #cursor::Cursor<'de, 'c, #index, #words, __BrinaA> }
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
      quote!(::core::option::Option<__BrinaV>)
    } else {
      quote!(__BrinaV)
    };
    let value_bound = if field.nullable() {
      quote!(#runtime::source::Source<#runtime::sheer::Sheer, #value_marker, Null = #runtime::shape::Never>)
    } else {
      quote!(#runtime::source::Source<#runtime::sheer::Sheer, #value_marker>)
    };
    transitions.push(quote! {
      #[allow(dead_code, non_snake_case, non_upper_case_globals, private_interfaces, private_bounds, clippy::type_complexity)]
      impl<'c, __BrinaS: #runtime::sheer::field_encoder::Space, __BrinaL: #runtime::sheer::field_encoder::LengthMemory, __BrinaP, #(const #other: ::core::primitive::bool),*> #encoder<'c, __BrinaS, __BrinaL, #(#before,)* __BrinaP> {
        #encode_doc
        pub fn #encode<__BrinaV: #value_bound>(mut self, __brina_value: #arg) -> ::core::result::Result<#encoder<'c, __BrinaS, __BrinaL, #(#after,)* __BrinaP>, #runtime::error::EncodeError> {
          self.writer.field::<#marker, _>(&#head, &__brina_value)?;
          ::core::result::Result::Ok(#encoder { writer: self.writer, pending: self.pending })
        }
        #fetch_doc
        pub fn #fetch<__BrinaV: #value_bound, __BrinaE, __BrinaF: ::core::future::Future<Output = ::core::result::Result<#arg, __BrinaE>>>(self, __brina_future: __BrinaF) -> #encoder<'c, __BrinaS, __BrinaL, #(#after,)* #runtime::sheer::fetch::More<__BrinaP, __BrinaF, #arg, #runtime::sheer::fetch::Field<#marker>>> {
          #encoder { writer: self.writer, pending: #runtime::sheer::fetch::more(self.pending, __brina_future, #runtime::sheer::fetch::field(#head)) }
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
      pub fn encoder<'c, __BrinaQ: #runtime::sheer::field_encoder::Place>(__brina_place: __BrinaQ, __brina_context: &'c #runtime::sheer::Context) -> #encoder<'c, __BrinaQ::Space> {
        #encoder { writer: #runtime::sheer::field_encoder::FieldWriter::new(__brina_place, __brina_context, #runtime::sheer::field_encoder::Unnamed), pending: #runtime::sheer::fetch::Nil }
      }
      #[doc = " Starts a field-by-field encoder using the given allocator."]
      pub fn encoder_in<'c, __BrinaQ: #runtime::sheer::field_encoder::Place, __BrinaA: #runtime::alloc::Allocator>(__brina_place: __BrinaQ, __brina_context: &'c #runtime::sheer::Context, __brina_alloc: &'c __BrinaA) -> #encoder<'c, __BrinaQ::Space, &'c __BrinaA> {
        #encoder { writer: #runtime::sheer::field_encoder::FieldWriter::new(__brina_place, __brina_context, __brina_alloc), pending: #runtime::sheer::fetch::Nil }
      }
      #[doc = " Starts a field-by-field decoder."]
      pub fn decoder<'de, 'c>(__brina_input: &'de [::core::primitive::u8], __brina_context: &'c #runtime::sheer::Context) -> #decoder<'de, 'c> { Self::decoder_in(__brina_input, __brina_context, #runtime::alloc::global()) }
      #[doc = " Starts a field-by-field decoder using the given allocator."]
      pub fn decoder_in<'de, 'c, __BrinaA>(__brina_input: &'de [::core::primitive::u8], __brina_context: &'c #runtime::sheer::Context, __brina_alloc: __BrinaA) -> #decoder<'de, 'c, __BrinaA> { #decoder { cursor: #cursor::Cursor::new_in(__brina_input, __brina_context, __brina_alloc) } }
    }
    #(#transitions)*
    #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
    impl<'c, __BrinaS: #runtime::sheer::field_encoder::Space, __BrinaL: #runtime::sheer::field_encoder::LengthMemory, __BrinaP, #(const #flags: ::core::primitive::bool),*> #encoder<'c, __BrinaS, __BrinaL, #(#flags,)* __BrinaP> {
      #[doc = " Runs the scheduled field fetches and writes their encoded values."]
      pub fn join<__BrinaE>(self) -> #runtime::sheer::fetch::Join<#encoder<'c, __BrinaS, __BrinaL, #(#flags,)* #runtime::sheer::fetch::Nil>, __BrinaP, __BrinaE>
      where __BrinaE: ::core::convert::From<#runtime::error::EncodeError>, __BrinaP: #runtime::sheer::fetch::Runs<__BrinaE> + #runtime::sheer::fetch::Writes<#runtime::sheer::field_encoder::FieldWriter<'c, __BrinaS, __BrinaL>> {
        let __brina_end = #encoder { writer: self.writer, pending: #runtime::sheer::fetch::Nil };
        #runtime::sheer::fetch::join(__brina_end, self.pending, |__brina_end, __brina_pending| #runtime::sheer::fetch::Writes::write(__brina_pending, &mut __brina_end.writer))
      }
    }
    #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
    impl<__BrinaS: #runtime::sheer::field_encoder::Space, __BrinaL: #runtime::sheer::field_encoder::LengthMemory, #(const #optional_flags: ::core::primitive::bool),*> #encoder<'_, __BrinaS, __BrinaL, #(#finish_flags,)* #runtime::sheer::fetch::Nil> {
      #[doc = " Finishes encoding and returns the output buffer."]
      pub fn finish(self) -> ::core::result::Result<__BrinaS::Output, #runtime::error::EncodeError> { self.writer.finish() }
    }
    #[allow(dead_code, private_interfaces, private_bounds, clippy::should_implement_trait, clippy::redundant_closure)]
    impl<'de, 'c, __BrinaA> #decoder<'de, 'c, __BrinaA> {
      #[doc = " Reads the next field from the input."]
      pub fn next(&mut self) -> ::core::result::Result<::core::option::Option<#field_enum<'_, 'de, 'c, __BrinaA>>, #runtime::error::DecodeError> {
        let ::core::option::Option::Some(__brina_field) = self.cursor.next_with_policy(|__brina_key| #classifier(__brina_key), |_| true, #deny_unknown)? else { return ::core::result::Result::Ok(::core::option::Option::None); };
        ::core::result::Result::Ok(::core::option::Option::Some(match __brina_field { #(#index::#index_variants => #field_enum::#variants(self.cursor.value()),)* }))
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
      #visibility struct #partial_encoder<'s, 'c, __BrinaS: #runtime::sheer::field_encoder::Space, __BrinaL: #runtime::sheer::field_encoder::LengthMemory = #runtime::sheer::field_encoder::Unnamed, #(const #flags: ::core::primitive::bool = false,)* __BrinaP = #runtime::sheer::fetch::Nil> {
        writer: #runtime::sheer::field_encoder::FieldWriter<'c, __BrinaS, __BrinaL>, selector: &'s #selector, pending: __BrinaP,
      }
      #partial_field_doc
      #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds, deprecated, clippy::enum_variant_names)]
      #visibility enum #partial_field<'f, 'de, 'c, 's, __BrinaA = #runtime::alloc::Global> {
        #(#variant_docs #partial_variants(#handles::PartialValue<'f, 'de, 'c, 's, #index, #words, __BrinaA, #values>),)*
      }
      #partial_decoder_doc
      #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds)]
      #visibility struct #partial_decoder<'de, 'c, 's, __BrinaA = #runtime::alloc::Global> { cursor: #cursor::Cursor<'de, 'c, #index, #words, __BrinaA>, selector: &'s #selector }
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
        quote!(::core::option::Option<__BrinaV>)
      } else {
        quote!(__BrinaV)
      };
      transitions.push(quote! {
        #[allow(dead_code, non_snake_case, non_upper_case_globals, private_interfaces, private_bounds, clippy::type_complexity)]
        impl<'s, 'c, __BrinaS: #runtime::sheer::field_encoder::Space, __BrinaL: #runtime::sheer::field_encoder::LengthMemory, __BrinaP, #(const #other: ::core::primitive::bool),*> #partial_encoder<'s, 'c, __BrinaS, __BrinaL, #(#before,)* __BrinaP> {
          #encode_doc
          pub fn #encode<__BrinaV: #runtime::codec::PartialEncode<#runtime::sheer::Sheer, #value_marker>>(mut self, __brina_value: #arg) -> ::core::result::Result<#partial_encoder<'s, 'c, __BrinaS, __BrinaL, #(#after,)* __BrinaP>, #runtime::error::EncodeError> {
            self.writer.selected_field::<#marker, _>(&#head, &__brina_value, self.selector.#want())?;
            ::core::result::Result::Ok(#partial_encoder { writer: self.writer, selector: self.selector, pending: self.pending })
          }
          #fetch_doc
          pub fn #fetch<__BrinaV: #runtime::codec::PartialEncode<#runtime::sheer::Sheer, #value_marker>, __BrinaE, __BrinaF: ::core::future::Future<Output = ::core::result::Result<#arg, __BrinaE>>>(self, __brina_future: __BrinaF) -> #partial_encoder<'s, 'c, __BrinaS, __BrinaL, #(#after,)* #runtime::sheer::fetch::More<__BrinaP, __BrinaF, #arg, #runtime::sheer::fetch::SelectedField<'s, #marker>>> {
            let __brina_want = self.selector.#want(); let __brina_enabled = !::core::matches!(__brina_want, #runtime::selector::Want::None);
            #partial_encoder { writer: self.writer, selector: self.selector, pending: #runtime::sheer::fetch::more_if(self.pending, __brina_future, #runtime::sheer::fetch::selected_field(#head, __brina_want), __brina_enabled) }
          }
        }
      });
    }
    inner.extend(quote! {
      #[allow(dead_code, private_interfaces, private_bounds)]
      impl #name {
        #[doc = " Starts a selected field-by-field encoder."]
        pub fn partial_encoder<'s, 'c, __BrinaQ: #runtime::sheer::field_encoder::Place>(__brina_place: __BrinaQ, __brina_selector: &'s #selector, __brina_context: &'c #runtime::sheer::Context) -> #partial_encoder<'s, 'c, __BrinaQ::Space> {
          #partial_encoder { writer: #runtime::sheer::field_encoder::FieldWriter::new(__brina_place, __brina_context, #runtime::sheer::field_encoder::Unnamed), selector: __brina_selector, pending: #runtime::sheer::fetch::Nil }
        }
        #[doc = " Starts a selected field-by-field encoder using the given allocator."]
        pub fn partial_encoder_in<'s, 'c, __BrinaQ: #runtime::sheer::field_encoder::Place, __BrinaA: #runtime::alloc::Allocator>(__brina_place: __BrinaQ, __brina_selector: &'s #selector, __brina_context: &'c #runtime::sheer::Context, __brina_alloc: &'c __BrinaA) -> #partial_encoder<'s, 'c, __BrinaQ::Space, &'c __BrinaA> {
          #partial_encoder { writer: #runtime::sheer::field_encoder::FieldWriter::new(__brina_place, __brina_context, __brina_alloc), selector: __brina_selector, pending: #runtime::sheer::fetch::Nil }
        }
        #[doc = " Starts a selected field-by-field decoder."]
        pub fn partial_decoder<'de, 'c, 's>(__brina_input: &'de [::core::primitive::u8], __brina_selector: &'s #selector, __brina_context: &'c #runtime::sheer::Context) -> #partial_decoder<'de, 'c, 's> { Self::partial_decoder_in(__brina_input, __brina_selector, __brina_context, #runtime::alloc::global()) }
        #[doc = " Starts a selected field-by-field decoder using the given allocator."]
        pub fn partial_decoder_in<'de, 'c, 's, __BrinaA>(__brina_input: &'de [::core::primitive::u8], __brina_selector: &'s #selector, __brina_context: &'c #runtime::sheer::Context, __brina_alloc: __BrinaA) -> #partial_decoder<'de, 'c, 's, __BrinaA> { #partial_decoder { cursor: #cursor::Cursor::new_in(__brina_input, __brina_context, __brina_alloc), selector: __brina_selector } }
      }
      #(#transitions)*
      #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
      impl<'s, 'c, __BrinaS: #runtime::sheer::field_encoder::Space, __BrinaL: #runtime::sheer::field_encoder::LengthMemory, __BrinaP, #(const #flags: ::core::primitive::bool),*> #partial_encoder<'s, 'c, __BrinaS, __BrinaL, #(#flags,)* __BrinaP> {
        #[doc = " Runs the scheduled field fetches and writes their selected values."]
        pub fn join<__BrinaE>(self) -> #runtime::sheer::fetch::Join<#partial_encoder<'s, 'c, __BrinaS, __BrinaL, #(#flags,)* #runtime::sheer::fetch::Nil>, __BrinaP, __BrinaE>
        where __BrinaE: ::core::convert::From<#runtime::error::EncodeError>, __BrinaP: #runtime::sheer::fetch::Runs<__BrinaE> + #runtime::sheer::fetch::Writes<#runtime::sheer::field_encoder::FieldWriter<'c, __BrinaS, __BrinaL>> {
          let __brina_end = #partial_encoder { writer: self.writer, selector: self.selector, pending: #runtime::sheer::fetch::Nil };
          #runtime::sheer::fetch::join(__brina_end, self.pending, |__brina_end, __brina_pending| #runtime::sheer::fetch::Writes::write(__brina_pending, &mut __brina_end.writer))
        }
      }
      #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
      impl<__BrinaS: #runtime::sheer::field_encoder::Space, __BrinaL: #runtime::sheer::field_encoder::LengthMemory, #(const #flags: ::core::primitive::bool),*> #partial_encoder<'_, '_, __BrinaS, __BrinaL, #(#flags,)* #runtime::sheer::fetch::Nil> {
        #[doc = " Finishes encoding and returns the output buffer."]
        pub fn finish(self) -> ::core::result::Result<__BrinaS::Output, #runtime::error::EncodeError> { self.writer.finish() }
      }
      #[allow(dead_code, private_interfaces, private_bounds, clippy::should_implement_trait, clippy::redundant_closure)]
      impl<'de, 'c, 's, __BrinaA> #partial_decoder<'de, 'c, 's, __BrinaA> {
        #[doc = " Reads the next selected field from the input."]
        pub fn next(&mut self) -> ::core::result::Result<::core::option::Option<#partial_field<'_, 'de, 'c, 's, __BrinaA>>, #runtime::error::DecodeError> {
          let __brina_selector = self.selector;
          let ::core::option::Option::Some(__brina_field) = self.cursor.next_with_policy(|__brina_key| #classifier(__brina_key), |__brina_field| __brina_selector.contains(__brina_field), #deny_unknown)? else { return ::core::result::Result::Ok(::core::option::Option::None); };
          ::core::result::Result::Ok(::core::option::Option::Some(match __brina_field { #(#index::#index_variants => #partial_field::#partial_variants(self.cursor.partial_value(__brina_selector.#wants())),)* }))
        }
      }
    });
  }
  (outer, inner)
}
