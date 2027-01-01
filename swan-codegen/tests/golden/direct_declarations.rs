#[deny(missing_docs)]
pub mod enum_decl {
    /// Enum `Color`.
    #[derive(
        ::core::fmt::Debug,
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq
    )]
    pub enum Color {
        /// Variant `Red`.
        Red,
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::swan_proto::enumeration::Enum for Color {
            type Repr = ::core::primitive::u8;
            const NAME: &'static ::core::primitive::str = "Color";
            fn number(self) -> ::core::primitive::u8 {
                match self {
                    Color::Red => 1i64 as ::core::primitive::u8,
                }
            }
            fn from_number(
                __swan_number: ::core::primitive::u8,
            ) -> ::core::option::Option<Self> {
                if __swan_number == 1i64 as ::core::primitive::u8 {
                    return ::core::option::Option::Some(Color::Red);
                }
                ::core::option::Option::None
            }
        }
        ::swan_proto::enum_leaf!(Color : Sheer);
    };
}
#[deny(missing_docs)]
#[allow(non_camel_case_types)]
pub mod gen_msg_decl {
    /// Message `gen`.
    pub struct r#gen {
        /// Field `gen`.
        pub r#gen: u32,
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::swan_proto::shape::Selectable for r#gen {
            type Selector = ();
            type Null = ::swan_proto::shape::Never;
        }
        impl ::swan_proto::shape::Message for r#gen {
            type Index = ::core::primitive::u32;
            const NAME: &'static ::core::primitive::str = "gen";
            const TAGS: &'static [::core::primitive::u32] = ::swan_proto::shape::ascending(
                &[1u32],
            );
            fn selects(_: &(), _: Self::Index) -> ::core::primitive::bool {
                true
            }
        }
    };
    #[allow(deprecated)]
    const _: () = {
        #[derive(::core::clone::Clone, ::core::marker::Copy)]
        enum __SwanPrivateIndex {
            __SwanField0,
        }
        impl ::core::convert::From<__SwanPrivateIndex> for ::core::primitive::u32 {
            fn from(__swan_value: __SwanPrivateIndex) -> Self {
                match __swan_value {
                    __SwanPrivateIndex::__SwanField0 => 0u32,
                }
            }
        }
        impl ::swan_proto::selector::Place for __SwanPrivateIndex {
            const PLACES: ::core::primitive::u32 = 1u32;
        }
        impl __SwanPrivateIndex {
            fn at(__swan_place: ::core::primitive::u32) -> ::core::option::Option<Self> {
                match __swan_place {
                    0u32 => ::core::option::Option::Some(Self::__SwanField0),
                    _ => ::core::option::Option::None,
                }
            }
        }
        impl ::swan_proto::shape::OwnedShape for r#gen {
            type Partial = Self;
            type PartialValue = Self;
        }
        impl ::swan_proto::shape::Keep<()> for r#gen {
            fn keep(
                &mut self,
                _: &(),
                _: &mut ::swan_proto::limits::Budget,
            ) -> ::core::result::Result<(), ::swan_proto::error::KeepError> {
                ::core::result::Result::Ok(())
            }
        }
        impl ::swan_proto::shape::Complete<::swan_proto::alloc::Global> for r#gen {
            fn into_partial(
                self,
                _: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                ::core::result::Result::Ok(self)
            }
            fn into_partial_value(
                self,
                _: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
            ) -> ::core::result::Result<
                ::core::option::Option<Self>,
                ::swan_proto::error::CompleteError,
            > {
                ::core::result::Result::Ok(::core::option::Option::Some(self))
            }
            fn complete(
                partial: Self,
                _: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                ::core::result::Result::Ok(partial)
            }
            fn complete_value(
                partial: Self,
                _: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                ::core::result::Result::Ok(partial)
            }
        }
        impl r#gen {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_defaults: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_shapes: ::core::primitive::bool = false;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_unknown: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_places: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_words: ::core::primitive::usize = 1usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __swan_equiv_classify(
                __swan_key: ::swan_proto::sheer::Key,
            ) -> ::core::option::Option<
                (::core::primitive::u32, ::swan_proto::sheer::field::Form),
            > {
                __swan_field_of(__swan_key)
                    .map(|(__swan_field, __swan_form)| (
                        ::core::convert::Into::<
                            ::core::primitive::u32,
                        >::into(__swan_field),
                        __swan_form,
                    ))
            }
            const fn __swan_equiv_has(
                __swan_tags: &[::core::primitive::u32],
                __swan_tag: ::core::primitive::u32,
            ) -> ::core::primitive::bool {
                let mut __swan_i = 0;
                while __swan_i < __swan_tags.len() {
                    if __swan_tags[__swan_i] == __swan_tag {
                        return true;
                    }
                    __swan_i += 1;
                }
                false
            }
            #[doc(hidden)]
            pub const fn __swan_equiv_covers(
                __swan_tags: &[::core::primitive::u32],
            ) -> ::core::primitive::bool {
                Self::__swan_equiv_defaults && Self::__swan_equiv_shapes
                    && Self::__swan_equiv_unknown
                    && (<::swan_proto::sheer::SingleOf<
                        ::core::primitive::u32,
                    > as ::swan_proto::marker::Marker>::NULLABLE
                        || Self::__swan_equiv_has(__swan_tags, 1u32))
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_tag_gen: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_rank_gen: ::core::primitive::u32 = 0u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_write_gen<__SwanP, __SwanV>(
                __swan_to: &mut __SwanP,
                __swan_value: &__SwanV,
                __swan_sel: &<r#gen as ::swan_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __SwanP::Stop>
            where
                __SwanP: ::swan_proto::sheer::Pass,
                __SwanV: ?::core::marker::Sized
                    + ::swan_proto::codec::PartialEncode<
                        ::swan_proto::sheer::Sheer,
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    >,
            {
                let _ = __swan_sel;
                __swan_to
                    .field::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        __SwanV,
                    >(
                        &__swan_head_0,
                        ::core::option::Option::Some(__swan_value),
                        ::swan_proto::selector::Want::All,
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_read_gen<'__swan_de, __SwanA, __SwanV>(
                __swan_record: ::swan_proto::sheer::field::Incoming<
                    '_,
                    '__swan_de,
                    '_,
                    __SwanA,
                >,
                __swan_slot: &mut ::core::option::Option<__SwanV>,
            ) -> ::core::result::Result<
                ::swan_proto::sheer::field::Taken,
                ::swan_proto::error::DecodeError,
            >
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanA,
                >,
            {
                __swan_record
                    .value::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        __SwanV,
                    >(__swan_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_finish_gen<'__swan_de, __SwanA, __SwanV>(
                __swan_slot: ::core::option::Option<__SwanV>,
                __swan_at: ::core::primitive::usize,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                    __SwanA,
                >,
            ) -> ::core::result::Result<__SwanV, ::swan_proto::error::DecodeError>
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanA,
                >,
            {
                ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanV,
                    __SwanA,
                >(__swan_slot, "gen.gen", __swan_at, __swan_cx)
            }
        }
        #[allow(non_upper_case_globals)]
        const __swan_head_0: ::swan_proto::sheer::field::Head = ::swan_proto::sheer::field::Head::field::<
            ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
        >(1u32);
        #[inline(always)]
        #[allow(non_upper_case_globals)]
        fn __swan_field_of(
            __swan_key: ::swan_proto::sheer::Key,
        ) -> ::core::option::Option<
            (__SwanPrivateIndex, ::swan_proto::sheer::field::Form),
        > {
            const __swan_head_value_0: ::core::primitive::u32 = __swan_head_0
                .identifier();
            match __swan_key.identifier() {
                __swan_head_value_0 => {
                    ::core::option::Option::Some((
                        __SwanPrivateIndex::__SwanField0,
                        ::swan_proto::sheer::field::Form::Value,
                    ))
                }
                _ => {
                    ::swan_proto::sheer::field::null_element(
                        __swan_key,
                        <r#gen as ::swan_proto::shape::Message>::TAGS,
                        __SwanPrivateIndex::at,
                    )
                }
            }
        }
        impl ::swan_proto::sheer::Whole for r#gen {
            type Selector = ();
        }
        impl ::swan_proto::sheer::WriteFields<()> for r#gen {
            fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
                &self,
                __swan_sel: &(),
                __swan_to: &mut __SwanP,
            ) -> ::core::result::Result<(), __SwanP::Stop> {
                let Self { r#gen: __swan_slot_0 } = self;
                __swan_to
                    .field::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        _,
                    >(
                        &__swan_head_0,
                        ::core::option::Option::Some(__swan_slot_0),
                        ::swan_proto::selector::Want::All,
                    )?;
                ::core::result::Result::Ok(())
            }
        }
        #[allow(clippy::redundant_closure)]
        fn __swan_read(
            __swan_old: ::core::option::Option<r#gen>,
            __swan_r: &mut ::swan_proto::sheer::Reader<'_>,
            __swan_cx: &mut ::swan_proto::context::DecodeCx<
                '_,
                ::swan_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<r#gen, ::swan_proto::error::DecodeError> {
            let __swan_at = __swan_r.offset();
            let mut __swan_slot_0 = ::core::option::Option::None;
            if let ::core::option::Option::Some(r#gen { r#gen: __swan_old_0 }) = __swan_old {
                __swan_slot_0 = ::core::option::Option::Some(__swan_old_0);
            }
            ::swan_proto::sheer::field::read_fields_with_policy::<
                1usize,
                _,
                _,
            >(
                __swan_r,
                __swan_cx,
                false,
                |__swan_key| __swan_field_of(__swan_key),
                |__swan_field, __swan_record| match __swan_field {
                    __SwanPrivateIndex::__SwanField0 => {
                        __swan_record
                            .value::<
                                ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut __swan_slot_0)
                    }
                },
            )?;
            ::core::result::Result::Ok(r#gen {
                r#gen: ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    _,
                    _,
                >(__swan_slot_0, "gen.gen", __swan_at, __swan_cx)?,
            })
        }
        impl<'__swan_de> ::swan_proto::sheer::DecodeBody<'__swan_de> for r#gen {
            fn decode_body(
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                __swan_read(::core::option::Option::None, __swan_r, __swan_cx)
            }
            fn merge_body(
                self,
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                __swan_read(::core::option::Option::Some(self), __swan_r, __swan_cx)
            }
        }
        impl<'__swan_de> ::swan_proto::sheer::PartialDecodeBody<'__swan_de, ()>
        for r#gen {
            fn partial_decode_body(
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                _: &(),
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                <Self as ::swan_proto::sheer::DecodeBody<
                    '__swan_de,
                >>::decode_body(__swan_r, __swan_cx)
            }
            fn partial_merge_body(
                self,
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                _: &(),
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                <Self as ::swan_proto::sheer::DecodeBody<
                    '__swan_de,
                >>::merge_body(self, __swan_r, __swan_cx)
            }
        }
        ::swan_proto::sheer_codec! {
            message[] r#gen; read['__swan_a] '__swan_a r#gen as r#gen;
            read_part['__swan_a] '__swan_a r#gen as r#gen;
        }
    };
}
#[deny(missing_docs)]
#[allow(non_camel_case_types)]
pub mod gen_enum_decl {
    /// Enum `gen`.
    #[derive(
        ::core::fmt::Debug,
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq
    )]
    pub enum r#gen {
        /// Variant `gen`.
        r#gen,
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::swan_proto::enumeration::Enum for r#gen {
            type Repr = ::core::primitive::u8;
            const NAME: &'static ::core::primitive::str = "gen";
            fn number(self) -> ::core::primitive::u8 {
                match self {
                    r#gen::r#gen => 1i64 as ::core::primitive::u8,
                }
            }
            fn from_number(
                __swan_number: ::core::primitive::u8,
            ) -> ::core::option::Option<Self> {
                if __swan_number == 1i64 as ::core::primitive::u8 {
                    return ::core::option::Option::Some(r#gen::r#gen);
                }
                ::core::option::Option::None
            }
        }
        ::swan_proto::enum_leaf!(r#gen : Sheer);
    };
}
#[deny(missing_docs)]
pub mod documented_decl {
    /// Message `Documented`.
    pub struct Documented {
        /// Identifier.
        pub id: u32,
        /// Field `fallback_doc`.
        pub fallback_doc: u32,
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::swan_proto::shape::Selectable for Documented {
            type Selector = ();
            type Null = ::swan_proto::shape::Never;
        }
        impl ::swan_proto::shape::Message for Documented {
            type Index = ::core::primitive::u32;
            const NAME: &'static ::core::primitive::str = "Documented";
            const TAGS: &'static [::core::primitive::u32] = ::swan_proto::shape::ascending(
                &[1u32, 2u32],
            );
            fn selects(_: &(), _: Self::Index) -> ::core::primitive::bool {
                true
            }
        }
    };
    #[allow(deprecated)]
    const _: () = {
        #[derive(::core::clone::Clone, ::core::marker::Copy)]
        enum __SwanPrivateIndex {
            __SwanField0,
            __SwanField1,
        }
        impl ::core::convert::From<__SwanPrivateIndex> for ::core::primitive::u32 {
            fn from(__swan_value: __SwanPrivateIndex) -> Self {
                match __swan_value {
                    __SwanPrivateIndex::__SwanField0 => 0u32,
                    __SwanPrivateIndex::__SwanField1 => 1u32,
                }
            }
        }
        impl ::swan_proto::selector::Place for __SwanPrivateIndex {
            const PLACES: ::core::primitive::u32 = 2u32;
        }
        impl __SwanPrivateIndex {
            fn at(__swan_place: ::core::primitive::u32) -> ::core::option::Option<Self> {
                match __swan_place {
                    0u32 => ::core::option::Option::Some(Self::__SwanField0),
                    1u32 => ::core::option::Option::Some(Self::__SwanField1),
                    _ => ::core::option::Option::None,
                }
            }
        }
        impl ::swan_proto::shape::OwnedShape for Documented {
            type Partial = Self;
            type PartialValue = Self;
        }
        impl ::swan_proto::shape::Keep<()> for Documented {
            fn keep(
                &mut self,
                _: &(),
                _: &mut ::swan_proto::limits::Budget,
            ) -> ::core::result::Result<(), ::swan_proto::error::KeepError> {
                ::core::result::Result::Ok(())
            }
        }
        impl ::swan_proto::shape::Complete<::swan_proto::alloc::Global> for Documented {
            fn into_partial(
                self,
                _: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                ::core::result::Result::Ok(self)
            }
            fn into_partial_value(
                self,
                _: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
            ) -> ::core::result::Result<
                ::core::option::Option<Self>,
                ::swan_proto::error::CompleteError,
            > {
                ::core::result::Result::Ok(::core::option::Option::Some(self))
            }
            fn complete(
                partial: Self,
                _: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                ::core::result::Result::Ok(partial)
            }
            fn complete_value(
                partial: Self,
                _: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                ::core::result::Result::Ok(partial)
            }
        }
        impl Documented {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_defaults: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_shapes: ::core::primitive::bool = false;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_unknown: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_places: ::core::primitive::u32 = 2u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_words: ::core::primitive::usize = 1usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __swan_equiv_classify(
                __swan_key: ::swan_proto::sheer::Key,
            ) -> ::core::option::Option<
                (::core::primitive::u32, ::swan_proto::sheer::field::Form),
            > {
                __swan_field_of(__swan_key)
                    .map(|(__swan_field, __swan_form)| (
                        ::core::convert::Into::<
                            ::core::primitive::u32,
                        >::into(__swan_field),
                        __swan_form,
                    ))
            }
            const fn __swan_equiv_has(
                __swan_tags: &[::core::primitive::u32],
                __swan_tag: ::core::primitive::u32,
            ) -> ::core::primitive::bool {
                let mut __swan_i = 0;
                while __swan_i < __swan_tags.len() {
                    if __swan_tags[__swan_i] == __swan_tag {
                        return true;
                    }
                    __swan_i += 1;
                }
                false
            }
            #[doc(hidden)]
            pub const fn __swan_equiv_covers(
                __swan_tags: &[::core::primitive::u32],
            ) -> ::core::primitive::bool {
                Self::__swan_equiv_defaults && Self::__swan_equiv_shapes
                    && Self::__swan_equiv_unknown
                    && (<::swan_proto::sheer::SingleOf<
                        ::core::primitive::u32,
                    > as ::swan_proto::marker::Marker>::NULLABLE
                        || Self::__swan_equiv_has(__swan_tags, 1u32))
                    && (<::swan_proto::sheer::SingleOf<
                        ::core::primitive::u32,
                    > as ::swan_proto::marker::Marker>::NULLABLE
                        || Self::__swan_equiv_has(__swan_tags, 2u32))
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_tag_id: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_rank_id: ::core::primitive::u32 = 0u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_write_id<__SwanP, __SwanV>(
                __swan_to: &mut __SwanP,
                __swan_value: &__SwanV,
                __swan_sel: &<Documented as ::swan_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __SwanP::Stop>
            where
                __SwanP: ::swan_proto::sheer::Pass,
                __SwanV: ?::core::marker::Sized
                    + ::swan_proto::codec::PartialEncode<
                        ::swan_proto::sheer::Sheer,
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    >,
            {
                let _ = __swan_sel;
                __swan_to
                    .field::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        __SwanV,
                    >(
                        &__swan_head_0,
                        ::core::option::Option::Some(__swan_value),
                        ::swan_proto::selector::Want::All,
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_read_id<'__swan_de, __SwanA, __SwanV>(
                __swan_record: ::swan_proto::sheer::field::Incoming<
                    '_,
                    '__swan_de,
                    '_,
                    __SwanA,
                >,
                __swan_slot: &mut ::core::option::Option<__SwanV>,
            ) -> ::core::result::Result<
                ::swan_proto::sheer::field::Taken,
                ::swan_proto::error::DecodeError,
            >
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanA,
                >,
            {
                __swan_record
                    .value::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        __SwanV,
                    >(__swan_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_finish_id<'__swan_de, __SwanA, __SwanV>(
                __swan_slot: ::core::option::Option<__SwanV>,
                __swan_at: ::core::primitive::usize,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                    __SwanA,
                >,
            ) -> ::core::result::Result<__SwanV, ::swan_proto::error::DecodeError>
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanA,
                >,
            {
                ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanV,
                    __SwanA,
                >(__swan_slot, "Documented.id", __swan_at, __swan_cx)
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_tag_fallback_doc: ::core::primitive::u32 = 2u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_rank_fallback_doc: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_write_fallback_doc<__SwanP, __SwanV>(
                __swan_to: &mut __SwanP,
                __swan_value: &__SwanV,
                __swan_sel: &<Documented as ::swan_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __SwanP::Stop>
            where
                __SwanP: ::swan_proto::sheer::Pass,
                __SwanV: ?::core::marker::Sized
                    + ::swan_proto::codec::PartialEncode<
                        ::swan_proto::sheer::Sheer,
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    >,
            {
                let _ = __swan_sel;
                __swan_to
                    .field::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        __SwanV,
                    >(
                        &__swan_head_1,
                        ::core::option::Option::Some(__swan_value),
                        ::swan_proto::selector::Want::All,
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_read_fallback_doc<'__swan_de, __SwanA, __SwanV>(
                __swan_record: ::swan_proto::sheer::field::Incoming<
                    '_,
                    '__swan_de,
                    '_,
                    __SwanA,
                >,
                __swan_slot: &mut ::core::option::Option<__SwanV>,
            ) -> ::core::result::Result<
                ::swan_proto::sheer::field::Taken,
                ::swan_proto::error::DecodeError,
            >
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanA,
                >,
            {
                __swan_record
                    .value::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        __SwanV,
                    >(__swan_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_finish_fallback_doc<'__swan_de, __SwanA, __SwanV>(
                __swan_slot: ::core::option::Option<__SwanV>,
                __swan_at: ::core::primitive::usize,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                    __SwanA,
                >,
            ) -> ::core::result::Result<__SwanV, ::swan_proto::error::DecodeError>
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanA,
                >,
            {
                ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanV,
                    __SwanA,
                >(__swan_slot, "Documented.fallback_doc", __swan_at, __swan_cx)
            }
        }
        #[allow(non_upper_case_globals)]
        const __swan_head_0: ::swan_proto::sheer::field::Head = ::swan_proto::sheer::field::Head::field::<
            ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
        >(1u32);
        #[allow(non_upper_case_globals)]
        const __swan_head_1: ::swan_proto::sheer::field::Head = ::swan_proto::sheer::field::Head::field::<
            ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
        >(2u32);
        #[inline(always)]
        #[allow(non_upper_case_globals)]
        fn __swan_field_of(
            __swan_key: ::swan_proto::sheer::Key,
        ) -> ::core::option::Option<
            (__SwanPrivateIndex, ::swan_proto::sheer::field::Form),
        > {
            const __swan_head_value_0: ::core::primitive::u32 = __swan_head_0
                .identifier();
            const __swan_head_value_1: ::core::primitive::u32 = __swan_head_1
                .identifier();
            match __swan_key.identifier() {
                __swan_head_value_0 => {
                    ::core::option::Option::Some((
                        __SwanPrivateIndex::__SwanField0,
                        ::swan_proto::sheer::field::Form::Value,
                    ))
                }
                __swan_head_value_1 => {
                    ::core::option::Option::Some((
                        __SwanPrivateIndex::__SwanField1,
                        ::swan_proto::sheer::field::Form::Value,
                    ))
                }
                _ => {
                    ::swan_proto::sheer::field::null_element(
                        __swan_key,
                        <Documented as ::swan_proto::shape::Message>::TAGS,
                        __SwanPrivateIndex::at,
                    )
                }
            }
        }
        impl ::swan_proto::sheer::Whole for Documented {
            type Selector = ();
        }
        impl ::swan_proto::sheer::WriteFields<()> for Documented {
            fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
                &self,
                __swan_sel: &(),
                __swan_to: &mut __SwanP,
            ) -> ::core::result::Result<(), __SwanP::Stop> {
                let Self { id: __swan_slot_0, fallback_doc: __swan_slot_1 } = self;
                __swan_to
                    .field::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        _,
                    >(
                        &__swan_head_0,
                        ::core::option::Option::Some(__swan_slot_0),
                        ::swan_proto::selector::Want::All,
                    )?;
                __swan_to
                    .field::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        _,
                    >(
                        &__swan_head_1,
                        ::core::option::Option::Some(__swan_slot_1),
                        ::swan_proto::selector::Want::All,
                    )?;
                ::core::result::Result::Ok(())
            }
        }
        #[allow(clippy::redundant_closure)]
        fn __swan_read(
            __swan_old: ::core::option::Option<Documented>,
            __swan_r: &mut ::swan_proto::sheer::Reader<'_>,
            __swan_cx: &mut ::swan_proto::context::DecodeCx<
                '_,
                ::swan_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Documented, ::swan_proto::error::DecodeError> {
            let __swan_at = __swan_r.offset();
            let mut __swan_slot_0 = ::core::option::Option::None;
            let mut __swan_slot_1 = ::core::option::Option::None;
            if let ::core::option::Option::Some(
                Documented { id: __swan_old_0, fallback_doc: __swan_old_1 },
            ) = __swan_old {
                __swan_slot_0 = ::core::option::Option::Some(__swan_old_0);
                __swan_slot_1 = ::core::option::Option::Some(__swan_old_1);
            }
            ::swan_proto::sheer::field::read_fields_with_policy::<
                1usize,
                _,
                _,
            >(
                __swan_r,
                __swan_cx,
                false,
                |__swan_key| __swan_field_of(__swan_key),
                |__swan_field, __swan_record| match __swan_field {
                    __SwanPrivateIndex::__SwanField0 => {
                        __swan_record
                            .value::<
                                ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut __swan_slot_0)
                    }
                    __SwanPrivateIndex::__SwanField1 => {
                        __swan_record
                            .value::<
                                ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut __swan_slot_1)
                    }
                },
            )?;
            ::core::result::Result::Ok(Documented {
                id: ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    _,
                    _,
                >(__swan_slot_0, "Documented.id", __swan_at, __swan_cx)?,
                fallback_doc: ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    _,
                    _,
                >(__swan_slot_1, "Documented.fallback_doc", __swan_at, __swan_cx)?,
            })
        }
        impl<'__swan_de> ::swan_proto::sheer::DecodeBody<'__swan_de> for Documented {
            fn decode_body(
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                __swan_read(::core::option::Option::None, __swan_r, __swan_cx)
            }
            fn merge_body(
                self,
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                __swan_read(::core::option::Option::Some(self), __swan_r, __swan_cx)
            }
        }
        impl<'__swan_de> ::swan_proto::sheer::PartialDecodeBody<'__swan_de, ()>
        for Documented {
            fn partial_decode_body(
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                _: &(),
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                <Self as ::swan_proto::sheer::DecodeBody<
                    '__swan_de,
                >>::decode_body(__swan_r, __swan_cx)
            }
            fn partial_merge_body(
                self,
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                _: &(),
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                <Self as ::swan_proto::sheer::DecodeBody<
                    '__swan_de,
                >>::merge_body(self, __swan_r, __swan_cx)
            }
        }
        ::swan_proto::sheer_codec! {
            message[] Documented; read['__swan_a] '__swan_a Documented as Documented;
            read_part['__swan_a] '__swan_a Documented as Documented;
        }
    };
}
#[deny(warnings)]
pub mod private_field_codecs {
    /// Message `Child`.
    struct Child {
        /// Field `id`.
        id: u32,
    }
    ::swan_proto::message_selector! {
        #[doc = " Field selector for `Child`."] #[allow(non_camel_case_types)] tagged
        ChildSelector[] ChildIndex 1 { id want_id set_id : < u32 as
        ::swan_proto::shape::Selectable > ::Selector = Id 0, }
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::swan_proto::shape::Selectable for Child {
            type Selector = ChildSelector;
            type Null = ::swan_proto::shape::Never;
        }
        impl ::swan_proto::shape::Message for Child {
            type Index = ChildIndex;
            const NAME: &'static ::core::primitive::str = "Child";
            const TAGS: &'static [::core::primitive::u32] = ::swan_proto::shape::ascending(
                &[1u32],
            );
            fn selects(
                __swan_selector: &Self::Selector,
                __swan_field: ChildIndex,
            ) -> ::core::primitive::bool {
                __swan_selector.contains(__swan_field)
            }
        }
    };
    /// Partial form of `Child`.
    #[allow(non_camel_case_types, non_snake_case, deprecated)]
    #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::cmp::PartialEq)]
    struct PartialChild {
        /// Field `id`.
        id: ::core::option::Option<
            <u32 as ::swan_proto::shape::OwnedShape>::PartialValue,
        >,
    }
    /// Asynchronous selector filter builder for `Child`.
    #[must_use]
    #[allow(dead_code, non_camel_case_types)]
    struct ChildRetain<__SwanP = ::swan_proto::sheer::fetch::Nil> {
        selector: ChildSelector,
        pending: __SwanP,
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::swan_proto::shape::OwnedShape for Child {
            type Partial = PartialChild;
            type PartialValue = PartialChild;
        }
        impl ::swan_proto::shape::Complete<::swan_proto::alloc::Global> for Child {
            fn into_partial(
                self,
                __swan_budget: &mut ::swan_proto::limits::Budget<
                    ::swan_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<
                PartialChild,
                ::swan_proto::error::CompleteError,
            > {
                ::core::result::Result::Ok(PartialChild {
                    id: ::swan_proto::shape::Complete::into_partial_value(
                        self.id,
                        __swan_budget,
                    )?,
                })
            }
            fn into_partial_value(
                self,
                __swan_budget: &mut ::swan_proto::limits::Budget<
                    ::swan_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<
                ::core::option::Option<PartialChild>,
                ::swan_proto::error::CompleteError,
            > {
                ::swan_proto::shape::Complete::into_partial(self, __swan_budget)
                    .map(::core::option::Option::Some)
            }
            fn complete(
                __swan_partial: PartialChild,
                __swan_budget: &mut ::swan_proto::limits::Budget<
                    ::swan_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                ::core::result::Result::Ok(Self {
                    id: ::swan_proto::narrow::complete_field::<
                        u32,
                        _,
                    >(__swan_partial.id, "Child.id", __swan_budget)?,
                })
            }
            fn complete_value(
                __swan_partial: PartialChild,
                __swan_budget: &mut ::swan_proto::limits::Budget<
                    ::swan_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                <Self as ::swan_proto::shape::Complete<
                    ::swan_proto::alloc::Global,
                >>::complete(__swan_partial, __swan_budget)
            }
        }
        ::swan_proto::message_parts! {
            [] Child, PartialChild { id }
        }
        impl ::swan_proto::shape::Keep<ChildSelector> for PartialChild {
            fn keep(
                &mut self,
                __swan_selector: &ChildSelector,
                __swan_budget: &mut ::swan_proto::limits::Budget,
            ) -> ::core::result::Result<(), ::swan_proto::error::KeepError> {
                ::swan_proto::narrow::keep_field(
                    &mut self.id,
                    __swan_selector.want_id(),
                    __swan_budget,
                )?;
                ::core::result::Result::Ok(())
            }
        }
        impl Child {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_defaults: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_shapes: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_unknown: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_places: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_words: ::core::primitive::usize = 1usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __swan_equiv_classify(
                __swan_key: ::swan_proto::sheer::Key,
            ) -> ::core::option::Option<
                (::core::primitive::u32, ::swan_proto::sheer::field::Form),
            > {
                __swan_field_of(__swan_key)
                    .map(|(__swan_field, __swan_form)| (
                        ::core::convert::Into::<
                            ::core::primitive::u32,
                        >::into(__swan_field),
                        __swan_form,
                    ))
            }
            const fn __swan_equiv_has(
                __swan_tags: &[::core::primitive::u32],
                __swan_tag: ::core::primitive::u32,
            ) -> ::core::primitive::bool {
                let mut __swan_i = 0;
                while __swan_i < __swan_tags.len() {
                    if __swan_tags[__swan_i] == __swan_tag {
                        return true;
                    }
                    __swan_i += 1;
                }
                false
            }
            #[doc(hidden)]
            pub const fn __swan_equiv_covers(
                __swan_tags: &[::core::primitive::u32],
            ) -> ::core::primitive::bool {
                Self::__swan_equiv_defaults && Self::__swan_equiv_shapes
                    && Self::__swan_equiv_unknown
                    && (<::swan_proto::sheer::SingleOf<
                        ::core::primitive::u32,
                    > as ::swan_proto::marker::Marker>::NULLABLE
                        || Self::__swan_equiv_has(__swan_tags, 1u32))
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_tag_id: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_rank_id: ::core::primitive::u32 = 0u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_write_id<__SwanP, __SwanV>(
                __swan_to: &mut __SwanP,
                __swan_value: &__SwanV,
                __swan_sel: &<Child as ::swan_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __SwanP::Stop>
            where
                __SwanP: ::swan_proto::sheer::Pass,
                __SwanV: ?::core::marker::Sized
                    + ::swan_proto::codec::PartialEncode<
                        ::swan_proto::sheer::Sheer,
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    >,
            {
                let _ = __swan_sel;
                __swan_to
                    .field::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        __SwanV,
                    >(
                        &__swan_head_0,
                        ::core::option::Option::Some(__swan_value),
                        __swan_sel.want_id(),
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_read_id<'__swan_de, __SwanA, __SwanV>(
                __swan_record: ::swan_proto::sheer::field::Incoming<
                    '_,
                    '__swan_de,
                    '_,
                    __SwanA,
                >,
                __swan_slot: &mut ::core::option::Option<__SwanV>,
            ) -> ::core::result::Result<
                ::swan_proto::sheer::field::Taken,
                ::swan_proto::error::DecodeError,
            >
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanA,
                >,
            {
                __swan_record
                    .value::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        __SwanV,
                    >(__swan_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_finish_id<'__swan_de, __SwanA, __SwanV>(
                __swan_slot: ::core::option::Option<__SwanV>,
                __swan_at: ::core::primitive::usize,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                    __SwanA,
                >,
            ) -> ::core::result::Result<__SwanV, ::swan_proto::error::DecodeError>
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanA,
                >,
            {
                ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    __SwanV,
                    __SwanA,
                >(__swan_slot, "Child.id", __swan_at, __swan_cx)
            }
        }
        #[allow(non_upper_case_globals)]
        const __swan_head_0: ::swan_proto::sheer::field::Head = ::swan_proto::sheer::field::Head::field::<
            ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
        >(1u32);
        #[inline(always)]
        #[allow(non_upper_case_globals)]
        fn __swan_field_of(
            __swan_key: ::swan_proto::sheer::Key,
        ) -> ::core::option::Option<(ChildIndex, ::swan_proto::sheer::field::Form)> {
            const __swan_head_value_0: ::core::primitive::u32 = __swan_head_0
                .identifier();
            match __swan_key.identifier() {
                __swan_head_value_0 => {
                    ::core::option::Option::Some((
                        ChildIndex::Id,
                        ::swan_proto::sheer::field::Form::Value,
                    ))
                }
                _ => {
                    ::swan_proto::sheer::field::null_element(
                        __swan_key,
                        <Child as ::swan_proto::shape::Message>::TAGS,
                        ChildIndex::at,
                    )
                }
            }
        }
        impl ::swan_proto::sheer::fetch::RetainField<ChildSelector> for ChildIndex {
            fn remove(&self, __swan_selector: &mut ChildSelector) {
                __swan_selector.remove(*self);
            }
        }
        #[allow(dead_code, non_snake_case)]
        impl ChildSelector {
            /// Retains `id` when the future resolves to `true`.
            pub fn retain_id<
                __SwanE,
                __SwanF: ::core::future::Future<
                        Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                    >,
            >(
                self,
                __swan_future: __SwanF,
            ) -> ChildRetain<
                ::swan_proto::sheer::fetch::More<
                    ::swan_proto::sheer::fetch::Nil,
                    __SwanF,
                    ::core::primitive::bool,
                    ChildIndex,
                >,
            > {
                ChildRetain {
                    selector: self,
                    pending: ::swan_proto::sheer::fetch::Nil,
                }
                    .retain_id(__swan_future)
            }
        }
        #[allow(dead_code, non_snake_case)]
        impl<__SwanP> ChildRetain<__SwanP> {
            /// Retains `id` when the future resolves to `true`.
            pub fn retain_id<
                __SwanE,
                __SwanF: ::core::future::Future<
                        Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                    >,
            >(
                self,
                __swan_future: __SwanF,
            ) -> ChildRetain<
                ::swan_proto::sheer::fetch::More<
                    __SwanP,
                    __SwanF,
                    ::core::primitive::bool,
                    ChildIndex,
                >,
            > {
                let __swan_field = ChildIndex::Id;
                let __swan_enabled = self.selector.contains(__swan_field);
                ChildRetain {
                    selector: self.selector,
                    pending: ::swan_proto::sheer::fetch::more_if(
                        self.pending,
                        __swan_future,
                        __swan_field,
                        __swan_enabled,
                    ),
                }
            }
        }
        #[allow(dead_code)]
        impl<__SwanP> ChildRetain<__SwanP> {
            /// Runs the pending retain checks and returns the resulting selector.
            pub fn join<__SwanE>(
                self,
            ) -> ::swan_proto::sheer::fetch::RetainJoin<ChildSelector, __SwanP, __SwanE>
            where
                __SwanP: ::swan_proto::sheer::fetch::Runs<__SwanE>
                    + ::swan_proto::sheer::fetch::Retains<ChildSelector>,
            {
                ::swan_proto::sheer::fetch::retain_join(self.selector, self.pending)
            }
        }
        impl ::swan_proto::sheer::Whole for Child {
            type Selector = ChildSelector;
        }
        impl ::swan_proto::sheer::WriteFields<ChildSelector> for Child {
            fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
                &self,
                __swan_sel: &ChildSelector,
                __swan_to: &mut __SwanP,
            ) -> ::core::result::Result<(), __SwanP::Stop> {
                let Self { id: __swan_slot_0 } = self;
                __swan_to
                    .field::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        _,
                    >(
                        &__swan_head_0,
                        ::core::option::Option::Some(__swan_slot_0),
                        __swan_sel.want_id(),
                    )?;
                ::core::result::Result::Ok(())
            }
        }
        #[allow(clippy::redundant_closure)]
        fn __swan_read(
            __swan_old: ::core::option::Option<Child>,
            __swan_r: &mut ::swan_proto::sheer::Reader<'_>,
            __swan_cx: &mut ::swan_proto::context::DecodeCx<
                '_,
                ::swan_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Child, ::swan_proto::error::DecodeError> {
            let __swan_at = __swan_r.offset();
            let mut __swan_slot_0 = ::core::option::Option::None;
            if let ::core::option::Option::Some(Child { id: __swan_old_0 }) = __swan_old {
                __swan_slot_0 = ::core::option::Option::Some(__swan_old_0);
            }
            ::swan_proto::sheer::field::read_fields_with_policy::<
                1usize,
                _,
                _,
            >(
                __swan_r,
                __swan_cx,
                false,
                |__swan_key| __swan_field_of(__swan_key),
                |__swan_field, __swan_record| match __swan_field {
                    ChildIndex::Id => {
                        __swan_record
                            .value::<
                                ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut __swan_slot_0)
                    }
                },
            )?;
            ::core::result::Result::Ok(Child {
                id: ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                    _,
                    _,
                >(__swan_slot_0, "Child.id", __swan_at, __swan_cx)?,
            })
        }
        impl<'__swan_de> ::swan_proto::sheer::DecodeBody<'__swan_de> for Child {
            fn decode_body(
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                __swan_read(::core::option::Option::None, __swan_r, __swan_cx)
            }
            fn merge_body(
                self,
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                __swan_read(::core::option::Option::Some(self), __swan_r, __swan_cx)
            }
        }
        impl ::swan_proto::sheer::Whole for PartialChild {
            type Selector = ChildSelector;
        }
        impl ::swan_proto::sheer::WriteFields<ChildSelector> for PartialChild {
            fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
                &self,
                __swan_sel: &ChildSelector,
                __swan_to: &mut __SwanP,
            ) -> ::core::result::Result<(), __SwanP::Stop> {
                let Self { id: __swan_slot_0 } = self;
                __swan_to
                    .field::<
                        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                        _,
                    >(&__swan_head_0, __swan_slot_0.as_ref(), __swan_sel.want_id())?;
                ::core::result::Result::Ok(())
            }
        }
        impl<
            '__swan_de,
        > ::swan_proto::sheer::PartialDecodeBody<'__swan_de, ChildSelector>
        for PartialChild {
            fn partial_decode_body(
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_sel: &ChildSelector,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                <Self as ::swan_proto::sheer::PartialDecodeBody<
                    '__swan_de,
                    ChildSelector,
                >>::partial_merge_body(
                    <Self as ::core::default::Default>::default(),
                    __swan_r,
                    __swan_sel,
                    __swan_cx,
                )
            }
            #[allow(clippy::redundant_closure)]
            fn partial_merge_body(
                mut self,
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_sel: &ChildSelector,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                ::swan_proto::sheer::field::read_selected_fields_with_policy::<
                    1usize,
                    _,
                    _,
                >(
                    __swan_r,
                    __swan_cx,
                    false,
                    |__swan_key| __swan_field_of(__swan_key),
                    |__swan_field| __swan_sel.contains(__swan_field),
                    |__swan_field, __swan_record| match __swan_field {
                        ChildIndex::Id => {
                            __swan_record
                                .value_through::<
                                    ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                                    _,
                                >(&mut self.id, __swan_sel.want_id())
                        }
                    },
                )?;
                ::core::result::Result::Ok(self)
            }
        }
        ::swan_proto::sheer_codec! {
            message[] Child; read['__swan_a] '__swan_a Child as Child; write[]
            PartialChild as Child; read_part['__swan_a] '__swan_a PartialChild as Child;
        }
    };
    /// Message `Parent`.
    pub struct Parent {
        /// Field `child`.
        child: Child,
    }
    #[allow(deprecated)]
    const _: () = {
        #[allow(dead_code)]
        enum __SwanAllowedField {}
        #[allow(dead_code)]
        enum __SwanUnsupportedEnum {}
        #[diagnostic::on_unimplemented(
            message = "`{Self}` does not implement `Message` and cannot be used as an unannotated field",
            label = "expected a message type implementing `Message`, or add a supported field attribute",
            note = "unannotated fields must be `u32`, `i64`, `bool`, `String`/`Utf8Bytes`, `Option<..>`, or a message type"
        )]
        #[allow(dead_code)]
        trait __SwanFieldEncodable {
            type __SwanMarker: __SwanFieldKind<Self>;
        }
        impl<
            __SwanT: ::swan_proto::shape::Encodable<::swan_proto::sheer::Sheer>,
        > __SwanFieldEncodable for __SwanT
        where
            <__SwanT as ::swan_proto::shape::Encodable<
                ::swan_proto::sheer::Sheer,
            >>::Single: __SwanFieldKind<__SwanT>,
        {
            type __SwanMarker = <__SwanT as ::swan_proto::shape::Encodable<
                ::swan_proto::sheer::Sheer,
            >>::Single;
        }
        #[diagnostic::on_unimplemented(
            message = "`{__SwanT}` does not implement `Message` and cannot be used as an unannotated field",
            label = "expected a message type implementing `Message`, or add a supported field attribute",
            note = "unannotated fields must be `u32`, `i64`, `bool`, `String`/`Utf8Bytes`, `Option<..>`, or a message type"
        )]
        #[allow(dead_code)]
        trait __SwanFieldKind<__SwanT: ?::core::marker::Sized> {
            type __SwanAllowed: __SwanNotEnumField<__SwanT>;
        }
        impl<__SwanM: ::swan_proto::shape::Message> __SwanFieldKind<__SwanM>
        for ::swan_proto::marker::ObjectMarker<__SwanM> {
            type __SwanAllowed = __SwanAllowedField;
        }
        impl<__SwanE: ::swan_proto::enumeration::Enum> __SwanFieldKind<__SwanE>
        for ::swan_proto::marker::EnumMarker<__SwanE>
        where
            __SwanUnsupportedEnum: __SwanNotEnumField<__SwanE>,
        {
            type __SwanAllowed = __SwanUnsupportedEnum;
        }
        #[diagnostic::on_unimplemented(
            message = "enum `{__SwanT}` is not supported in a field yet",
            label = "a derived enum is not supported in a message field yet"
        )]
        #[allow(dead_code)]
        trait __SwanNotEnumField<__SwanT: ?::core::marker::Sized> {}
        impl<__SwanT: ?::core::marker::Sized> __SwanNotEnumField<__SwanT>
        for __SwanAllowedField {}
        #[allow(dead_code)]
        struct __SwanFieldAssert<__SwanT: __SwanFieldEncodable>(
            ::core::marker::PhantomData<__SwanT>,
        );
        #[allow(dead_code)]
        struct __SwanCheck0(__SwanFieldAssert<Child>);
    };
    ::swan_proto::message_selector! {
        #[doc = " Field selector for `Parent`."] #[allow(non_camel_case_types)] tagged
        pub ParentSelector[] ParentIndex 1 { child want_child set_child : < Child as
        ::swan_proto::shape::Selectable > ::Selector = Child 0, }
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::swan_proto::shape::Selectable for Parent {
            type Selector = ParentSelector;
            type Null = ::swan_proto::shape::Never;
        }
        impl ::swan_proto::shape::Message for Parent {
            type Index = ParentIndex;
            const NAME: &'static ::core::primitive::str = "Parent";
            const TAGS: &'static [::core::primitive::u32] = ::swan_proto::shape::ascending(
                &[1u32],
            );
            fn selects(
                __swan_selector: &Self::Selector,
                __swan_field: ParentIndex,
            ) -> ::core::primitive::bool {
                __swan_selector.contains(__swan_field)
            }
        }
    };
    /// Partial form of `Parent`.
    #[allow(non_camel_case_types, non_snake_case, deprecated)]
    pub struct PartialParent {
        /// Field `child`.
        child: ::core::option::Option<
            <Child as ::swan_proto::shape::OwnedShape>::PartialValue,
        >,
    }
    /// Asynchronous selector filter builder for `Parent`.
    #[must_use]
    #[allow(dead_code, non_camel_case_types)]
    pub struct ParentRetain<__SwanP = ::swan_proto::sheer::fetch::Nil> {
        selector: ParentSelector,
        pending: __SwanP,
    }
    /// Field-by-field encoder for `Parent`.
    #[must_use]
    #[allow(
        dead_code,
        non_camel_case_types,
        non_upper_case_globals,
        private_interfaces,
        private_bounds
    )]
    pub struct ParentEncoder<
        'c,
        __SwanS: ::swan_proto::sheer::field_encoder::Space,
        __SwanL: ::swan_proto::sheer::field_encoder::LengthMemory
            = ::swan_proto::sheer::field_encoder::Unnamed,
        const __SwanF0: ::core::primitive::bool = false,
        __SwanP = ::swan_proto::sheer::fetch::Nil,
    > {
        writer: ::swan_proto::sheer::field_encoder::FieldWriter<'c, __SwanS, __SwanL>,
        pending: __SwanP,
    }
    /// A field yielded by `ParentDecoder`.
    #[allow(
        dead_code,
        non_camel_case_types,
        private_interfaces,
        private_bounds,
        deprecated,
        clippy::enum_variant_names
    )]
    pub enum ParentField<'f, 'de, 'c, __SwanA = ::swan_proto::alloc::Global> {
        /// Field `child`.
        Child(
            ::swan_proto::sheer::field_decoder::Value<
                'f,
                'de,
                'c,
                ParentIndex,
                1usize,
                __SwanA,
                ::swan_proto::marker::ObjectMarker<Child>,
            >,
        ),
    }
    /// Field-by-field decoder for `Parent`.
    #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds)]
    pub struct ParentDecoder<'de, 'c, __SwanA = ::swan_proto::alloc::Global> {
        cursor: ::swan_proto::sheer::field::cursor::Cursor<
            'de,
            'c,
            ParentIndex,
            1usize,
            __SwanA,
        >,
    }
    /// Selected field-by-field encoder for `Parent`.
    #[must_use]
    #[allow(
        dead_code,
        non_camel_case_types,
        non_upper_case_globals,
        private_interfaces,
        private_bounds
    )]
    pub struct PartialParentEncoder<
        's,
        'c,
        __SwanS: ::swan_proto::sheer::field_encoder::Space,
        __SwanL: ::swan_proto::sheer::field_encoder::LengthMemory
            = ::swan_proto::sheer::field_encoder::Unnamed,
        const __SwanF0: ::core::primitive::bool = false,
        __SwanP = ::swan_proto::sheer::fetch::Nil,
    > {
        writer: ::swan_proto::sheer::field_encoder::FieldWriter<'c, __SwanS, __SwanL>,
        selector: &'s ParentSelector,
        pending: __SwanP,
    }
    /// A selected field yielded by `PartialParentDecoder`.
    #[allow(
        dead_code,
        non_camel_case_types,
        private_interfaces,
        private_bounds,
        deprecated,
        clippy::enum_variant_names
    )]
    pub enum PartialParentField<'f, 'de, 'c, 's, __SwanA = ::swan_proto::alloc::Global> {
        /// Field `child`.
        Child(
            ::swan_proto::sheer::field_decoder::PartialValue<
                'f,
                'de,
                'c,
                's,
                ParentIndex,
                1usize,
                __SwanA,
                ::swan_proto::marker::ObjectMarker<Child>,
            >,
        ),
    }
    /// Selected field-by-field decoder for `Parent`.
    #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds)]
    pub struct PartialParentDecoder<'de, 'c, 's, __SwanA = ::swan_proto::alloc::Global> {
        cursor: ::swan_proto::sheer::field::cursor::Cursor<
            'de,
            'c,
            ParentIndex,
            1usize,
            __SwanA,
        >,
        selector: &'s ParentSelector,
    }
    #[allow(deprecated)]
    const _: () = {
        #[allow(single_use_lifetimes)]
        impl ::core::clone::Clone for PartialParent
        where
            for<'__swan_x> ::core::option::Option<
                <Child as ::swan_proto::shape::OwnedShape>::PartialValue,
            >: ::core::clone::Clone,
        {
            fn clone(&self) -> Self {
                Self {
                    child: ::core::clone::Clone::clone(&self.child),
                }
            }
        }
        #[allow(single_use_lifetimes)]
        impl ::core::cmp::PartialEq for PartialParent
        where
            for<'__swan_x> ::core::option::Option<
                <Child as ::swan_proto::shape::OwnedShape>::PartialValue,
            >: ::core::cmp::PartialEq,
        {
            fn eq(&self, __swan_other: &Self) -> ::core::primitive::bool {
                true && ::core::cmp::PartialEq::eq(&self.child, &__swan_other.child)
            }
        }
        #[allow(single_use_lifetimes)]
        impl ::core::fmt::Debug for PartialParent
        where
            for<'__swan_x> ::core::option::Option<
                <Child as ::swan_proto::shape::OwnedShape>::PartialValue,
            >: ::core::fmt::Debug,
        {
            fn fmt(
                &self,
                __swan_f: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                let mut __swan_d = __swan_f.debug_struct("PartialParent");
                __swan_d.field("child", &self.child);
                __swan_d.finish()
            }
        }
        impl ::swan_proto::shape::OwnedShape for Parent {
            type Partial = PartialParent;
            type PartialValue = PartialParent;
        }
        impl ::swan_proto::shape::Complete<::swan_proto::alloc::Global> for Parent {
            fn into_partial(
                self,
                __swan_budget: &mut ::swan_proto::limits::Budget<
                    ::swan_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<
                PartialParent,
                ::swan_proto::error::CompleteError,
            > {
                ::core::result::Result::Ok(PartialParent {
                    child: ::swan_proto::shape::Complete::into_partial_value(
                        self.child,
                        __swan_budget,
                    )?,
                })
            }
            fn into_partial_value(
                self,
                __swan_budget: &mut ::swan_proto::limits::Budget<
                    ::swan_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<
                ::core::option::Option<PartialParent>,
                ::swan_proto::error::CompleteError,
            > {
                ::swan_proto::shape::Complete::into_partial(self, __swan_budget)
                    .map(::core::option::Option::Some)
            }
            fn complete(
                __swan_partial: PartialParent,
                __swan_budget: &mut ::swan_proto::limits::Budget<
                    ::swan_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                ::core::result::Result::Ok(Self {
                    child: ::swan_proto::narrow::complete_field::<
                        Child,
                        _,
                    >(__swan_partial.child, "Parent.child", __swan_budget)?,
                })
            }
            fn complete_value(
                __swan_partial: PartialParent,
                __swan_budget: &mut ::swan_proto::limits::Budget<
                    ::swan_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
                <Self as ::swan_proto::shape::Complete<
                    ::swan_proto::alloc::Global,
                >>::complete(__swan_partial, __swan_budget)
            }
        }
        ::swan_proto::message_parts! {
            [] Parent, PartialParent { child }
        }
        impl ::swan_proto::shape::Keep<ParentSelector> for PartialParent {
            fn keep(
                &mut self,
                __swan_selector: &ParentSelector,
                __swan_budget: &mut ::swan_proto::limits::Budget,
            ) -> ::core::result::Result<(), ::swan_proto::error::KeepError> {
                ::swan_proto::narrow::keep_field(
                    &mut self.child,
                    __swan_selector.want_child(),
                    __swan_budget,
                )?;
                ::core::result::Result::Ok(())
            }
        }
        impl Parent {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_defaults: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_shapes: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_unknown: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_places: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_words: ::core::primitive::usize = 1usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __swan_equiv_classify(
                __swan_key: ::swan_proto::sheer::Key,
            ) -> ::core::option::Option<
                (::core::primitive::u32, ::swan_proto::sheer::field::Form),
            > {
                __swan_field_of(__swan_key)
                    .map(|(__swan_field, __swan_form)| (
                        ::core::convert::Into::<
                            ::core::primitive::u32,
                        >::into(__swan_field),
                        __swan_form,
                    ))
            }
            const fn __swan_equiv_has(
                __swan_tags: &[::core::primitive::u32],
                __swan_tag: ::core::primitive::u32,
            ) -> ::core::primitive::bool {
                let mut __swan_i = 0;
                while __swan_i < __swan_tags.len() {
                    if __swan_tags[__swan_i] == __swan_tag {
                        return true;
                    }
                    __swan_i += 1;
                }
                false
            }
            #[doc(hidden)]
            pub const fn __swan_equiv_covers(
                __swan_tags: &[::core::primitive::u32],
            ) -> ::core::primitive::bool {
                Self::__swan_equiv_defaults && Self::__swan_equiv_shapes
                    && Self::__swan_equiv_unknown
                    && (<::swan_proto::marker::ObjectMarker<
                        Child,
                    > as ::swan_proto::marker::Marker>::NULLABLE
                        || Self::__swan_equiv_has(__swan_tags, 1u32))
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_tag_child: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __swan_equiv_rank_child: ::core::primitive::u32 = 0u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_write_child<__SwanP, __SwanV>(
                __swan_to: &mut __SwanP,
                __swan_value: &__SwanV,
                __swan_sel: &<Parent as ::swan_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __SwanP::Stop>
            where
                __SwanP: ::swan_proto::sheer::Pass,
                __SwanV: ?::core::marker::Sized
                    + ::swan_proto::codec::PartialEncode<
                        ::swan_proto::sheer::Sheer,
                        ::swan_proto::marker::ObjectMarker<Child>,
                    >,
            {
                let _ = __swan_sel;
                __swan_to
                    .field::<
                        ::swan_proto::marker::ObjectMarker<Child>,
                        __SwanV,
                    >(
                        &__swan_head_0,
                        ::core::option::Option::Some(__swan_value),
                        __swan_sel.want_child(),
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_read_child<'__swan_de, __SwanA, __SwanV>(
                __swan_record: ::swan_proto::sheer::field::Incoming<
                    '_,
                    '__swan_de,
                    '_,
                    __SwanA,
                >,
                __swan_slot: &mut ::core::option::Option<__SwanV>,
            ) -> ::core::result::Result<
                ::swan_proto::sheer::field::Taken,
                ::swan_proto::error::DecodeError,
            >
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::marker::ObjectMarker<Child>,
                    __SwanA,
                >,
            {
                __swan_record
                    .value::<
                        ::swan_proto::marker::ObjectMarker<Child>,
                        __SwanV,
                    >(__swan_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __swan_equiv_finish_child<'__swan_de, __SwanA, __SwanV>(
                __swan_slot: ::core::option::Option<__SwanV>,
                __swan_at: ::core::primitive::usize,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                    __SwanA,
                >,
            ) -> ::core::result::Result<__SwanV, ::swan_proto::error::DecodeError>
            where
                __SwanV: ::swan_proto::codec::Decode<
                    '__swan_de,
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::marker::ObjectMarker<Child>,
                    __SwanA,
                >,
            {
                ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::marker::ObjectMarker<Child>,
                    __SwanV,
                    __SwanA,
                >(__swan_slot, "Parent.child", __swan_at, __swan_cx)
            }
        }
        #[allow(non_upper_case_globals)]
        const __swan_head_0: ::swan_proto::sheer::field::Head = ::swan_proto::sheer::field::Head::field::<
            ::swan_proto::marker::ObjectMarker<Child>,
        >(1u32);
        #[inline(always)]
        #[allow(non_upper_case_globals)]
        fn __swan_field_of(
            __swan_key: ::swan_proto::sheer::Key,
        ) -> ::core::option::Option<(ParentIndex, ::swan_proto::sheer::field::Form)> {
            const __swan_head_value_0: ::core::primitive::u32 = __swan_head_0
                .identifier();
            match __swan_key.identifier() {
                __swan_head_value_0 => {
                    ::core::option::Option::Some((
                        ParentIndex::Child,
                        ::swan_proto::sheer::field::Form::Value,
                    ))
                }
                _ => {
                    ::swan_proto::sheer::field::null_element(
                        __swan_key,
                        <Parent as ::swan_proto::shape::Message>::TAGS,
                        ParentIndex::at,
                    )
                }
            }
        }
        impl ::swan_proto::sheer::fetch::RetainField<ParentSelector> for ParentIndex {
            fn remove(&self, __swan_selector: &mut ParentSelector) {
                __swan_selector.remove(*self);
            }
        }
        #[allow(dead_code, non_snake_case)]
        impl ParentSelector {
            /// Retains `child` when the future resolves to `true`.
            pub fn retain_child<
                __SwanE,
                __SwanF: ::core::future::Future<
                        Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                    >,
            >(
                self,
                __swan_future: __SwanF,
            ) -> ParentRetain<
                ::swan_proto::sheer::fetch::More<
                    ::swan_proto::sheer::fetch::Nil,
                    __SwanF,
                    ::core::primitive::bool,
                    ParentIndex,
                >,
            > {
                ParentRetain {
                    selector: self,
                    pending: ::swan_proto::sheer::fetch::Nil,
                }
                    .retain_child(__swan_future)
            }
        }
        #[allow(dead_code, non_snake_case)]
        impl<__SwanP> ParentRetain<__SwanP> {
            /// Retains `child` when the future resolves to `true`.
            pub fn retain_child<
                __SwanE,
                __SwanF: ::core::future::Future<
                        Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                    >,
            >(
                self,
                __swan_future: __SwanF,
            ) -> ParentRetain<
                ::swan_proto::sheer::fetch::More<
                    __SwanP,
                    __SwanF,
                    ::core::primitive::bool,
                    ParentIndex,
                >,
            > {
                let __swan_field = ParentIndex::Child;
                let __swan_enabled = self.selector.contains(__swan_field);
                ParentRetain {
                    selector: self.selector,
                    pending: ::swan_proto::sheer::fetch::more_if(
                        self.pending,
                        __swan_future,
                        __swan_field,
                        __swan_enabled,
                    ),
                }
            }
        }
        #[allow(dead_code)]
        impl<__SwanP> ParentRetain<__SwanP> {
            /// Runs the pending retain checks and returns the resulting selector.
            pub fn join<__SwanE>(
                self,
            ) -> ::swan_proto::sheer::fetch::RetainJoin<ParentSelector, __SwanP, __SwanE>
            where
                __SwanP: ::swan_proto::sheer::fetch::Runs<__SwanE>
                    + ::swan_proto::sheer::fetch::Retains<ParentSelector>,
            {
                ::swan_proto::sheer::fetch::retain_join(self.selector, self.pending)
            }
        }
        #[allow(dead_code, private_interfaces, private_bounds)]
        impl Parent {
            /// Starts a field-by-field encoder.
            pub fn encoder<'c, __SwanQ: ::swan_proto::sheer::field_encoder::Place>(
                __swan_place: __SwanQ,
                __swan_context: &'c ::swan_proto::sheer::Context,
            ) -> ParentEncoder<'c, __SwanQ::Space> {
                ParentEncoder {
                    writer: ::swan_proto::sheer::field_encoder::FieldWriter::new(
                        __swan_place,
                        __swan_context,
                        ::swan_proto::sheer::field_encoder::Unnamed,
                    ),
                    pending: ::swan_proto::sheer::fetch::Nil,
                }
            }
            /// Starts a field-by-field encoder using the given allocator.
            pub fn encoder_in<
                'c,
                __SwanQ: ::swan_proto::sheer::field_encoder::Place,
                __SwanA: ::swan_proto::alloc::Allocator,
            >(
                __swan_place: __SwanQ,
                __swan_context: &'c ::swan_proto::sheer::Context,
                __swan_alloc: &'c __SwanA,
            ) -> ParentEncoder<'c, __SwanQ::Space, &'c __SwanA> {
                ParentEncoder {
                    writer: ::swan_proto::sheer::field_encoder::FieldWriter::new(
                        __swan_place,
                        __swan_context,
                        __swan_alloc,
                    ),
                    pending: ::swan_proto::sheer::fetch::Nil,
                }
            }
            /// Starts a field-by-field decoder.
            pub fn decoder<'de, 'c>(
                __swan_input: &'de [::core::primitive::u8],
                __swan_context: &'c ::swan_proto::sheer::Context,
            ) -> ParentDecoder<'de, 'c> {
                Self::decoder_in(
                    __swan_input,
                    __swan_context,
                    ::swan_proto::alloc::global(),
                )
            }
            /// Starts a field-by-field decoder using the given allocator.
            pub fn decoder_in<'de, 'c, __SwanA>(
                __swan_input: &'de [::core::primitive::u8],
                __swan_context: &'c ::swan_proto::sheer::Context,
                __swan_alloc: __SwanA,
            ) -> ParentDecoder<'de, 'c, __SwanA> {
                ParentDecoder {
                    cursor: ::swan_proto::sheer::field::cursor::Cursor::new_in(
                        __swan_input,
                        __swan_context,
                        __swan_alloc,
                    ),
                }
            }
        }
        #[allow(
            dead_code,
            non_snake_case,
            non_upper_case_globals,
            private_interfaces,
            private_bounds,
            clippy::type_complexity
        )]
        impl<
            'c,
            __SwanS: ::swan_proto::sheer::field_encoder::Space,
            __SwanL: ::swan_proto::sheer::field_encoder::LengthMemory,
            __SwanP,
        > ParentEncoder<'c, __SwanS, __SwanL, false, __SwanP> {
            /// Encodes field `child`.
            pub fn encode_child<
                __SwanV: ::swan_proto::source::Source<
                        ::swan_proto::sheer::Sheer,
                        ::swan_proto::marker::ObjectMarker<Child>,
                    >,
            >(
                mut self,
                __swan_value: __SwanV,
            ) -> ::core::result::Result<
                ParentEncoder<'c, __SwanS, __SwanL, true, __SwanP>,
                ::swan_proto::error::EncodeError,
            > {
                self.writer
                    .field::<
                        ::swan_proto::marker::ObjectMarker<Child>,
                        _,
                    >(&__swan_head_0, &__swan_value)?;
                ::core::result::Result::Ok(ParentEncoder {
                    writer: self.writer,
                    pending: self.pending,
                })
            }
            /// Schedules field `child` to be fetched and encoded.
            pub fn fetch_child<
                __SwanV: ::swan_proto::source::Source<
                        ::swan_proto::sheer::Sheer,
                        ::swan_proto::marker::ObjectMarker<Child>,
                    >,
                __SwanE,
                __SwanF: ::core::future::Future<
                        Output = ::core::result::Result<__SwanV, __SwanE>,
                    >,
            >(
                self,
                __swan_future: __SwanF,
            ) -> ParentEncoder<
                'c,
                __SwanS,
                __SwanL,
                true,
                ::swan_proto::sheer::fetch::More<
                    __SwanP,
                    __SwanF,
                    __SwanV,
                    ::swan_proto::sheer::fetch::Field<
                        ::swan_proto::marker::ObjectMarker<Child>,
                    >,
                >,
            > {
                ParentEncoder {
                    writer: self.writer,
                    pending: ::swan_proto::sheer::fetch::more(
                        self.pending,
                        __swan_future,
                        ::swan_proto::sheer::fetch::field(__swan_head_0),
                    ),
                }
            }
        }
        #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
        impl<
            'c,
            __SwanS: ::swan_proto::sheer::field_encoder::Space,
            __SwanL: ::swan_proto::sheer::field_encoder::LengthMemory,
            __SwanP,
            const __SwanF0: ::core::primitive::bool,
        > ParentEncoder<'c, __SwanS, __SwanL, __SwanF0, __SwanP> {
            /// Runs the scheduled field fetches and writes their encoded values.
            pub fn join<__SwanE>(
                self,
            ) -> ::swan_proto::sheer::fetch::Join<
                ParentEncoder<
                    'c,
                    __SwanS,
                    __SwanL,
                    __SwanF0,
                    ::swan_proto::sheer::fetch::Nil,
                >,
                __SwanP,
                __SwanE,
            >
            where
                __SwanE: ::core::convert::From<::swan_proto::error::EncodeError>,
                __SwanP: ::swan_proto::sheer::fetch::Runs<__SwanE>
                    + ::swan_proto::sheer::fetch::Writes<
                        ::swan_proto::sheer::field_encoder::FieldWriter<
                            'c,
                            __SwanS,
                            __SwanL,
                        >,
                    >,
            {
                let __swan_end = ParentEncoder {
                    writer: self.writer,
                    pending: ::swan_proto::sheer::fetch::Nil,
                };
                ::swan_proto::sheer::fetch::join(
                    __swan_end,
                    self.pending,
                    |__swan_end, __swan_pending| ::swan_proto::sheer::fetch::Writes::write(
                        __swan_pending,
                        &mut __swan_end.writer,
                    ),
                )
            }
        }
        #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
        impl<
            __SwanS: ::swan_proto::sheer::field_encoder::Space,
            __SwanL: ::swan_proto::sheer::field_encoder::LengthMemory,
        > ParentEncoder<'_, __SwanS, __SwanL, true, ::swan_proto::sheer::fetch::Nil> {
            /// Finishes encoding and returns the output buffer.
            pub fn finish(
                self,
            ) -> ::core::result::Result<
                __SwanS::Output,
                ::swan_proto::error::EncodeError,
            > {
                self.writer.finish()
            }
        }
        #[allow(
            dead_code,
            private_interfaces,
            private_bounds,
            clippy::should_implement_trait,
            clippy::redundant_closure
        )]
        impl<'de, 'c, __SwanA> ParentDecoder<'de, 'c, __SwanA> {
            /// Reads the next field from the input.
            pub fn next(
                &mut self,
            ) -> ::core::result::Result<
                ::core::option::Option<ParentField<'_, 'de, 'c, __SwanA>>,
                ::swan_proto::error::DecodeError,
            > {
                let ::core::option::Option::Some(__swan_field) = self
                    .cursor
                    .next_with_policy(
                        |__swan_key| __swan_field_of(__swan_key),
                        |_| true,
                        false,
                    )? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                ::core::result::Result::Ok(
                    ::core::option::Option::Some(
                        match __swan_field {
                            ParentIndex::Child => ParentField::Child(self.cursor.value()),
                        },
                    ),
                )
            }
        }
        #[allow(dead_code, private_interfaces, private_bounds)]
        impl Parent {
            /// Starts a selected field-by-field encoder.
            pub fn partial_encoder<
                's,
                'c,
                __SwanQ: ::swan_proto::sheer::field_encoder::Place,
            >(
                __swan_place: __SwanQ,
                __swan_selector: &'s ParentSelector,
                __swan_context: &'c ::swan_proto::sheer::Context,
            ) -> PartialParentEncoder<'s, 'c, __SwanQ::Space> {
                PartialParentEncoder {
                    writer: ::swan_proto::sheer::field_encoder::FieldWriter::new(
                        __swan_place,
                        __swan_context,
                        ::swan_proto::sheer::field_encoder::Unnamed,
                    ),
                    selector: __swan_selector,
                    pending: ::swan_proto::sheer::fetch::Nil,
                }
            }
            /// Starts a selected field-by-field encoder using the given allocator.
            pub fn partial_encoder_in<
                's,
                'c,
                __SwanQ: ::swan_proto::sheer::field_encoder::Place,
                __SwanA: ::swan_proto::alloc::Allocator,
            >(
                __swan_place: __SwanQ,
                __swan_selector: &'s ParentSelector,
                __swan_context: &'c ::swan_proto::sheer::Context,
                __swan_alloc: &'c __SwanA,
            ) -> PartialParentEncoder<'s, 'c, __SwanQ::Space, &'c __SwanA> {
                PartialParentEncoder {
                    writer: ::swan_proto::sheer::field_encoder::FieldWriter::new(
                        __swan_place,
                        __swan_context,
                        __swan_alloc,
                    ),
                    selector: __swan_selector,
                    pending: ::swan_proto::sheer::fetch::Nil,
                }
            }
            /// Starts a selected field-by-field decoder.
            pub fn partial_decoder<'de, 'c, 's>(
                __swan_input: &'de [::core::primitive::u8],
                __swan_selector: &'s ParentSelector,
                __swan_context: &'c ::swan_proto::sheer::Context,
            ) -> PartialParentDecoder<'de, 'c, 's> {
                Self::partial_decoder_in(
                    __swan_input,
                    __swan_selector,
                    __swan_context,
                    ::swan_proto::alloc::global(),
                )
            }
            /// Starts a selected field-by-field decoder using the given allocator.
            pub fn partial_decoder_in<'de, 'c, 's, __SwanA>(
                __swan_input: &'de [::core::primitive::u8],
                __swan_selector: &'s ParentSelector,
                __swan_context: &'c ::swan_proto::sheer::Context,
                __swan_alloc: __SwanA,
            ) -> PartialParentDecoder<'de, 'c, 's, __SwanA> {
                PartialParentDecoder {
                    cursor: ::swan_proto::sheer::field::cursor::Cursor::new_in(
                        __swan_input,
                        __swan_context,
                        __swan_alloc,
                    ),
                    selector: __swan_selector,
                }
            }
        }
        #[allow(
            dead_code,
            non_snake_case,
            non_upper_case_globals,
            private_interfaces,
            private_bounds,
            clippy::type_complexity
        )]
        impl<
            's,
            'c,
            __SwanS: ::swan_proto::sheer::field_encoder::Space,
            __SwanL: ::swan_proto::sheer::field_encoder::LengthMemory,
            __SwanP,
        > PartialParentEncoder<'s, 'c, __SwanS, __SwanL, false, __SwanP> {
            /// Encodes field `child` when selected.
            pub fn encode_child<
                __SwanV: ::swan_proto::codec::PartialEncode<
                        ::swan_proto::sheer::Sheer,
                        ::swan_proto::marker::ObjectMarker<Child>,
                    >,
            >(
                mut self,
                __swan_value: __SwanV,
            ) -> ::core::result::Result<
                PartialParentEncoder<'s, 'c, __SwanS, __SwanL, true, __SwanP>,
                ::swan_proto::error::EncodeError,
            > {
                self.writer
                    .selected_field::<
                        ::swan_proto::marker::ObjectMarker<Child>,
                        _,
                    >(&__swan_head_0, &__swan_value, self.selector.want_child())?;
                ::core::result::Result::Ok(PartialParentEncoder {
                    writer: self.writer,
                    selector: self.selector,
                    pending: self.pending,
                })
            }
            /// Schedules field `child` to be fetched and encoded when selected.
            pub fn fetch_child<
                __SwanV: ::swan_proto::codec::PartialEncode<
                        ::swan_proto::sheer::Sheer,
                        ::swan_proto::marker::ObjectMarker<Child>,
                    >,
                __SwanE,
                __SwanF: ::core::future::Future<
                        Output = ::core::result::Result<__SwanV, __SwanE>,
                    >,
            >(
                self,
                __swan_future: __SwanF,
            ) -> PartialParentEncoder<
                's,
                'c,
                __SwanS,
                __SwanL,
                true,
                ::swan_proto::sheer::fetch::More<
                    __SwanP,
                    __SwanF,
                    __SwanV,
                    ::swan_proto::sheer::fetch::SelectedField<
                        's,
                        ::swan_proto::marker::ObjectMarker<Child>,
                    >,
                >,
            > {
                let __swan_want = self.selector.want_child();
                let __swan_enabled = !::core::matches!(
                    __swan_want, ::swan_proto::selector::Want::None
                );
                PartialParentEncoder {
                    writer: self.writer,
                    selector: self.selector,
                    pending: ::swan_proto::sheer::fetch::more_if(
                        self.pending,
                        __swan_future,
                        ::swan_proto::sheer::fetch::selected_field(
                            __swan_head_0,
                            __swan_want,
                        ),
                        __swan_enabled,
                    ),
                }
            }
        }
        #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
        impl<
            's,
            'c,
            __SwanS: ::swan_proto::sheer::field_encoder::Space,
            __SwanL: ::swan_proto::sheer::field_encoder::LengthMemory,
            __SwanP,
            const __SwanF0: ::core::primitive::bool,
        > PartialParentEncoder<'s, 'c, __SwanS, __SwanL, __SwanF0, __SwanP> {
            /// Runs the scheduled field fetches and writes their selected values.
            pub fn join<__SwanE>(
                self,
            ) -> ::swan_proto::sheer::fetch::Join<
                PartialParentEncoder<
                    's,
                    'c,
                    __SwanS,
                    __SwanL,
                    __SwanF0,
                    ::swan_proto::sheer::fetch::Nil,
                >,
                __SwanP,
                __SwanE,
            >
            where
                __SwanE: ::core::convert::From<::swan_proto::error::EncodeError>,
                __SwanP: ::swan_proto::sheer::fetch::Runs<__SwanE>
                    + ::swan_proto::sheer::fetch::Writes<
                        ::swan_proto::sheer::field_encoder::FieldWriter<
                            'c,
                            __SwanS,
                            __SwanL,
                        >,
                    >,
            {
                let __swan_end = PartialParentEncoder {
                    writer: self.writer,
                    selector: self.selector,
                    pending: ::swan_proto::sheer::fetch::Nil,
                };
                ::swan_proto::sheer::fetch::join(
                    __swan_end,
                    self.pending,
                    |__swan_end, __swan_pending| ::swan_proto::sheer::fetch::Writes::write(
                        __swan_pending,
                        &mut __swan_end.writer,
                    ),
                )
            }
        }
        #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
        impl<
            __SwanS: ::swan_proto::sheer::field_encoder::Space,
            __SwanL: ::swan_proto::sheer::field_encoder::LengthMemory,
            const __SwanF0: ::core::primitive::bool,
        > PartialParentEncoder<
            '_,
            '_,
            __SwanS,
            __SwanL,
            __SwanF0,
            ::swan_proto::sheer::fetch::Nil,
        > {
            /// Finishes encoding and returns the output buffer.
            pub fn finish(
                self,
            ) -> ::core::result::Result<
                __SwanS::Output,
                ::swan_proto::error::EncodeError,
            > {
                self.writer.finish()
            }
        }
        #[allow(
            dead_code,
            private_interfaces,
            private_bounds,
            clippy::should_implement_trait,
            clippy::redundant_closure
        )]
        impl<'de, 'c, 's, __SwanA> PartialParentDecoder<'de, 'c, 's, __SwanA> {
            /// Reads the next selected field from the input.
            pub fn next(
                &mut self,
            ) -> ::core::result::Result<
                ::core::option::Option<PartialParentField<'_, 'de, 'c, 's, __SwanA>>,
                ::swan_proto::error::DecodeError,
            > {
                let __swan_selector = self.selector;
                let ::core::option::Option::Some(__swan_field) = self
                    .cursor
                    .next_with_policy(
                        |__swan_key| __swan_field_of(__swan_key),
                        |__swan_field| __swan_selector.contains(__swan_field),
                        false,
                    )? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                ::core::result::Result::Ok(
                    ::core::option::Option::Some(
                        match __swan_field {
                            ParentIndex::Child => {
                                PartialParentField::Child(
                                    self.cursor.partial_value(__swan_selector.want_child()),
                                )
                            }
                        },
                    ),
                )
            }
        }
        impl ::swan_proto::sheer::Whole for Parent {
            type Selector = ParentSelector;
        }
        impl ::swan_proto::sheer::WriteFields<ParentSelector> for Parent {
            fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
                &self,
                __swan_sel: &ParentSelector,
                __swan_to: &mut __SwanP,
            ) -> ::core::result::Result<(), __SwanP::Stop> {
                let Self { child: __swan_slot_0 } = self;
                __swan_to
                    .field::<
                        ::swan_proto::marker::ObjectMarker<Child>,
                        _,
                    >(
                        &__swan_head_0,
                        ::core::option::Option::Some(__swan_slot_0),
                        __swan_sel.want_child(),
                    )?;
                ::core::result::Result::Ok(())
            }
        }
        #[allow(clippy::redundant_closure)]
        fn __swan_read(
            __swan_old: ::core::option::Option<Parent>,
            __swan_r: &mut ::swan_proto::sheer::Reader<'_>,
            __swan_cx: &mut ::swan_proto::context::DecodeCx<
                '_,
                ::swan_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Parent, ::swan_proto::error::DecodeError> {
            let __swan_at = __swan_r.offset();
            let mut __swan_slot_0 = ::core::option::Option::None;
            if let ::core::option::Option::Some(Parent { child: __swan_old_0 }) = __swan_old {
                __swan_slot_0 = ::core::option::Option::Some(__swan_old_0);
            }
            ::swan_proto::sheer::field::read_fields_with_policy::<
                1usize,
                _,
                _,
            >(
                __swan_r,
                __swan_cx,
                false,
                |__swan_key| __swan_field_of(__swan_key),
                |__swan_field, __swan_record| match __swan_field {
                    ParentIndex::Child => {
                        __swan_record
                            .value::<
                                ::swan_proto::marker::ObjectMarker<Child>,
                                _,
                            >(&mut __swan_slot_0)
                    }
                },
            )?;
            ::core::result::Result::Ok(Parent {
                child: ::swan_proto::sheer::field::finish_field::<
                    ::swan_proto::marker::ObjectMarker<Child>,
                    _,
                    _,
                >(__swan_slot_0, "Parent.child", __swan_at, __swan_cx)?,
            })
        }
        impl<'__swan_de> ::swan_proto::sheer::DecodeBody<'__swan_de> for Parent {
            fn decode_body(
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                __swan_read(::core::option::Option::None, __swan_r, __swan_cx)
            }
            fn merge_body(
                self,
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                __swan_read(::core::option::Option::Some(self), __swan_r, __swan_cx)
            }
        }
        impl ::swan_proto::sheer::Whole for PartialParent {
            type Selector = ParentSelector;
        }
        impl ::swan_proto::sheer::WriteFields<ParentSelector> for PartialParent {
            fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
                &self,
                __swan_sel: &ParentSelector,
                __swan_to: &mut __SwanP,
            ) -> ::core::result::Result<(), __SwanP::Stop> {
                let Self { child: __swan_slot_0 } = self;
                __swan_to
                    .field::<
                        ::swan_proto::marker::ObjectMarker<Child>,
                        _,
                    >(&__swan_head_0, __swan_slot_0.as_ref(), __swan_sel.want_child())?;
                ::core::result::Result::Ok(())
            }
        }
        impl<
            '__swan_de,
        > ::swan_proto::sheer::PartialDecodeBody<'__swan_de, ParentSelector>
        for PartialParent {
            fn partial_decode_body(
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_sel: &ParentSelector,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                <Self as ::swan_proto::sheer::PartialDecodeBody<
                    '__swan_de,
                    ParentSelector,
                >>::partial_merge_body(
                    <Self as ::core::default::Default>::default(),
                    __swan_r,
                    __swan_sel,
                    __swan_cx,
                )
            }
            #[allow(clippy::redundant_closure)]
            fn partial_merge_body(
                mut self,
                __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
                __swan_sel: &ParentSelector,
                __swan_cx: &mut ::swan_proto::context::DecodeCx<
                    '_,
                    ::swan_proto::sheer::Sheer,
                >,
            ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
                ::swan_proto::sheer::field::read_selected_fields_with_policy::<
                    1usize,
                    _,
                    _,
                >(
                    __swan_r,
                    __swan_cx,
                    false,
                    |__swan_key| __swan_field_of(__swan_key),
                    |__swan_field| __swan_sel.contains(__swan_field),
                    |__swan_field, __swan_record| match __swan_field {
                        ParentIndex::Child => {
                            __swan_record
                                .value_through::<
                                    ::swan_proto::marker::ObjectMarker<Child>,
                                    _,
                                >(&mut self.child, __swan_sel.want_child())
                        }
                    },
                )?;
                ::core::result::Result::Ok(self)
            }
        }
        ::swan_proto::sheer_codec! {
            message[] Parent; read['__swan_a] '__swan_a Parent as Parent; write[]
            PartialParent as Parent; read_part['__swan_a] '__swan_a PartialParent as
            Parent;
        }
    };
    /// Encodes a sample `Parent` through its field-by-field encoder and skips the decoded child.
    pub fn round_trip_private_child(
        cx: &::swan_proto::sheer::Context,
    ) -> ::core::primitive::bool {
        let bytes = Parent::encoder(::std::vec::Vec::new(), cx)
            .encode_child(Child { id: 5 })
            .unwrap()
            .finish()
            .unwrap();
        let mut dec = Parent::decoder(&bytes, cx);
        let mut saw_child = false;
        while let ::core::option::Option::Some(field) = dec.next().unwrap() {
            match field {
                ParentField::Child(v) => {
                    let child: Child = v.decode().unwrap();
                    ::core::assert_eq!(child.id, 5);
                    saw_child = true;
                }
            }
        }
        saw_child
    }
}
