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
        impl ::brina_proto::enumeration::Enum for Color {
            type Repr = ::core::primitive::u8;
            const NAME: &'static ::core::primitive::str = "Color";
            fn number(self) -> ::core::primitive::u8 {
                match self {
                    Color::Red => 1i64 as ::core::primitive::u8,
                }
            }
            fn from_number(
                __brina_number: ::core::primitive::u8,
            ) -> ::core::option::Option<Self> {
                if __brina_number == 1i64 as ::core::primitive::u8 {
                    return ::core::option::Option::Some(Color::Red);
                }
                ::core::option::Option::None
            }
        }
        ::brina_proto::enum_leaf!(Color : Brina);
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
        impl ::brina_proto::shape::Selectable for r#gen {
            type Selector = ();
            type Null = ::brina_proto::shape::Never;
        }
        impl ::brina_proto::shape::Message for r#gen {
            type Index = ::core::primitive::u32;
            const NAME: &'static ::core::primitive::str = "gen";
            const TAGS: &'static [::core::primitive::u32] = ::brina_proto::shape::ascending(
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
        enum __BrinaPrivateIndex {
            __BrinaField0,
        }
        impl ::core::convert::From<__BrinaPrivateIndex> for ::core::primitive::u32 {
            fn from(__brina_value: __BrinaPrivateIndex) -> Self {
                match __brina_value {
                    __BrinaPrivateIndex::__BrinaField0 => 0u32,
                }
            }
        }
        impl ::brina_proto::selector::Place for __BrinaPrivateIndex {
            const PLACES: ::core::primitive::u32 = 1u32;
        }
        impl __BrinaPrivateIndex {
            fn at(
                __brina_place: ::core::primitive::u32,
            ) -> ::core::option::Option<Self> {
                match __brina_place {
                    0u32 => ::core::option::Option::Some(Self::__BrinaField0),
                    _ => ::core::option::Option::None,
                }
            }
        }
        impl ::brina_proto::shape::OwnedShape for r#gen {
            type Partial = Self;
            type PartialValue = Self;
        }
        impl ::brina_proto::shape::Keep<()> for r#gen {
            fn keep(
                &mut self,
                _: &(),
                _: &mut ::brina_proto::limits::Budget,
            ) -> ::core::result::Result<(), ::brina_proto::error::KeepError> {
                ::core::result::Result::Ok(())
            }
        }
        impl ::brina_proto::shape::Complete<::brina_proto::alloc::Global> for r#gen {
            fn into_partial(
                self,
                _: &mut ::brina_proto::limits::Budget<::brina_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                ::core::result::Result::Ok(self)
            }
            fn into_partial_value(
                self,
                _: &mut ::brina_proto::limits::Budget<::brina_proto::alloc::Global>,
            ) -> ::core::result::Result<
                ::core::option::Option<Self>,
                ::brina_proto::error::CompleteError,
            > {
                ::core::result::Result::Ok(::core::option::Option::Some(self))
            }
            fn complete(
                partial: Self,
                _: &mut ::brina_proto::limits::Budget<::brina_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                ::core::result::Result::Ok(partial)
            }
            fn complete_value(
                partial: Self,
                _: &mut ::brina_proto::limits::Budget<::brina_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                ::core::result::Result::Ok(partial)
            }
        }
        impl r#gen {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_defaults: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_shapes: ::core::primitive::bool = false;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_unknown: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_places: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_words: ::core::primitive::usize = 1usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __brina_equiv_classify(
                __brina_key: ::brina_proto::brina::Key,
            ) -> ::core::option::Option<
                (::core::primitive::u32, ::brina_proto::brina::field::Form),
            > {
                __brina_field_of(__brina_key)
                    .map(|(__brina_field, __brina_form)| (
                        ::core::convert::Into::<
                            ::core::primitive::u32,
                        >::into(__brina_field),
                        __brina_form,
                    ))
            }
            const fn __brina_equiv_has(
                __brina_tags: &[::core::primitive::u32],
                __brina_tag: ::core::primitive::u32,
            ) -> ::core::primitive::bool {
                let mut __brina_i = 0;
                while __brina_i < __brina_tags.len() {
                    if __brina_tags[__brina_i] == __brina_tag {
                        return true;
                    }
                    __brina_i += 1;
                }
                false
            }
            #[doc(hidden)]
            pub const fn __brina_equiv_covers(
                __brina_tags: &[::core::primitive::u32],
            ) -> ::core::primitive::bool {
                Self::__brina_equiv_defaults && Self::__brina_equiv_shapes
                    && Self::__brina_equiv_unknown
                    && (<::brina_proto::brina::SingleOf<
                        ::core::primitive::u32,
                    > as ::brina_proto::marker::Marker>::NULLABLE
                        || Self::__brina_equiv_has(__brina_tags, 1u32))
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_tag_gen: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_rank_gen: ::core::primitive::u32 = 0u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_write_gen<__BrinaP, __BrinaV>(
                __brina_to: &mut __BrinaP,
                __brina_value: &__BrinaV,
                __brina_sel: &<r#gen as ::brina_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __BrinaP::Stop>
            where
                __BrinaP: ::brina_proto::brina::Pass,
                __BrinaV: ?::core::marker::Sized
                    + ::brina_proto::codec::PartialEncode<
                        ::brina_proto::brina::Brina,
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    >,
            {
                let _ = __brina_sel;
                __brina_to
                    .field::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        __BrinaV,
                    >(
                        &__brina_head_0,
                        ::core::option::Option::Some(__brina_value),
                        ::brina_proto::selector::Want::All,
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_read_gen<'__brina_de, __BrinaA, __BrinaV>(
                __brina_record: ::brina_proto::brina::field::Incoming<
                    '_,
                    '__brina_de,
                    '_,
                    __BrinaA,
                >,
                __brina_slot: &mut ::core::option::Option<__BrinaV>,
            ) -> ::core::result::Result<
                ::brina_proto::brina::field::Taken,
                ::brina_proto::error::DecodeError,
            >
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaA,
                >,
            {
                __brina_record
                    .value::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        __BrinaV,
                    >(__brina_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_finish_gen<'__brina_de, __BrinaA, __BrinaV>(
                __brina_slot: ::core::option::Option<__BrinaV>,
                __brina_at: ::core::primitive::usize,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                    __BrinaA,
                >,
            ) -> ::core::result::Result<__BrinaV, ::brina_proto::error::DecodeError>
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaA,
                >,
            {
                ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaV,
                    __BrinaA,
                >(__brina_slot, "gen.gen", __brina_at, __brina_cx)
            }
        }
        #[allow(non_upper_case_globals)]
        const __brina_head_0: ::brina_proto::brina::field::Head = ::brina_proto::brina::field::Head::field::<
            ::brina_proto::brina::SingleOf<::core::primitive::u32>,
        >(1u32);
        #[inline(always)]
        #[allow(non_upper_case_globals)]
        fn __brina_field_of(
            __brina_key: ::brina_proto::brina::Key,
        ) -> ::core::option::Option<
            (__BrinaPrivateIndex, ::brina_proto::brina::field::Form),
        > {
            const __brina_head_value_0: ::core::primitive::u32 = __brina_head_0
                .identifier();
            match __brina_key.identifier() {
                __brina_head_value_0 => {
                    ::core::option::Option::Some((
                        __BrinaPrivateIndex::__BrinaField0,
                        ::brina_proto::brina::field::Form::Value,
                    ))
                }
                _ => {
                    ::brina_proto::brina::field::null_element(
                        __brina_key,
                        <r#gen as ::brina_proto::shape::Message>::TAGS,
                        __BrinaPrivateIndex::at,
                    )
                }
            }
        }
        impl ::brina_proto::brina::Whole for r#gen {
            type Selector = ();
        }
        impl ::brina_proto::brina::WriteFields<()> for r#gen {
            fn write_fields<__BrinaP: ::brina_proto::brina::Pass>(
                &self,
                __brina_sel: &(),
                __brina_to: &mut __BrinaP,
            ) -> ::core::result::Result<(), __BrinaP::Stop> {
                let Self { r#gen: __brina_slot_0 } = self;
                __brina_to
                    .field::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        _,
                    >(
                        &__brina_head_0,
                        ::core::option::Option::Some(__brina_slot_0),
                        ::brina_proto::selector::Want::All,
                    )?;
                ::core::result::Result::Ok(())
            }
        }
        #[allow(clippy::redundant_closure)]
        fn __brina_read(
            __brina_old: ::core::option::Option<r#gen>,
            __brina_r: &mut ::brina_proto::brina::Reader<'_>,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::brina::Brina,
            >,
        ) -> ::core::result::Result<r#gen, ::brina_proto::error::DecodeError> {
            let __brina_at = __brina_r.offset();
            let mut __brina_slot_0 = ::core::option::Option::None;
            if let ::core::option::Option::Some(r#gen { r#gen: __brina_old_0 }) = __brina_old {
                __brina_slot_0 = ::core::option::Option::Some(__brina_old_0);
            }
            ::brina_proto::brina::field::read_fields_with_policy::<
                1usize,
                _,
                _,
            >(
                __brina_r,
                __brina_cx,
                false,
                |__brina_key| __brina_field_of(__brina_key),
                |__brina_field, __brina_record| match __brina_field {
                    __BrinaPrivateIndex::__BrinaField0 => {
                        __brina_record
                            .value::<
                                ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut __brina_slot_0)
                    }
                },
            )?;
            ::core::result::Result::Ok(r#gen {
                r#gen: ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    _,
                    _,
                >(__brina_slot_0, "gen.gen", __brina_at, __brina_cx)?,
            })
        }
        impl<'__brina_de> ::brina_proto::brina::DecodeBody<'__brina_de> for r#gen {
            fn decode_body(
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                __brina_read(::core::option::Option::None, __brina_r, __brina_cx)
            }
            fn merge_body(
                self,
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                __brina_read(::core::option::Option::Some(self), __brina_r, __brina_cx)
            }
        }
        impl<'__brina_de> ::brina_proto::brina::PartialDecodeBody<'__brina_de, ()>
        for r#gen {
            fn partial_decode_body(
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                _: &(),
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                <Self as ::brina_proto::brina::DecodeBody<
                    '__brina_de,
                >>::decode_body(__brina_r, __brina_cx)
            }
            fn partial_merge_body(
                self,
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                _: &(),
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                <Self as ::brina_proto::brina::DecodeBody<
                    '__brina_de,
                >>::merge_body(self, __brina_r, __brina_cx)
            }
        }
        ::brina_proto::brina_codec! {
            message[] r#gen; read['__brina_a] '__brina_a r#gen as r#gen;
            read_part['__brina_a] '__brina_a r#gen as r#gen;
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
        impl ::brina_proto::enumeration::Enum for r#gen {
            type Repr = ::core::primitive::u8;
            const NAME: &'static ::core::primitive::str = "gen";
            fn number(self) -> ::core::primitive::u8 {
                match self {
                    r#gen::r#gen => 1i64 as ::core::primitive::u8,
                }
            }
            fn from_number(
                __brina_number: ::core::primitive::u8,
            ) -> ::core::option::Option<Self> {
                if __brina_number == 1i64 as ::core::primitive::u8 {
                    return ::core::option::Option::Some(r#gen::r#gen);
                }
                ::core::option::Option::None
            }
        }
        ::brina_proto::enum_leaf!(r#gen : Brina);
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
        impl ::brina_proto::shape::Selectable for Documented {
            type Selector = ();
            type Null = ::brina_proto::shape::Never;
        }
        impl ::brina_proto::shape::Message for Documented {
            type Index = ::core::primitive::u32;
            const NAME: &'static ::core::primitive::str = "Documented";
            const TAGS: &'static [::core::primitive::u32] = ::brina_proto::shape::ascending(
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
        enum __BrinaPrivateIndex {
            __BrinaField0,
            __BrinaField1,
        }
        impl ::core::convert::From<__BrinaPrivateIndex> for ::core::primitive::u32 {
            fn from(__brina_value: __BrinaPrivateIndex) -> Self {
                match __brina_value {
                    __BrinaPrivateIndex::__BrinaField0 => 0u32,
                    __BrinaPrivateIndex::__BrinaField1 => 1u32,
                }
            }
        }
        impl ::brina_proto::selector::Place for __BrinaPrivateIndex {
            const PLACES: ::core::primitive::u32 = 2u32;
        }
        impl __BrinaPrivateIndex {
            fn at(
                __brina_place: ::core::primitive::u32,
            ) -> ::core::option::Option<Self> {
                match __brina_place {
                    0u32 => ::core::option::Option::Some(Self::__BrinaField0),
                    1u32 => ::core::option::Option::Some(Self::__BrinaField1),
                    _ => ::core::option::Option::None,
                }
            }
        }
        impl ::brina_proto::shape::OwnedShape for Documented {
            type Partial = Self;
            type PartialValue = Self;
        }
        impl ::brina_proto::shape::Keep<()> for Documented {
            fn keep(
                &mut self,
                _: &(),
                _: &mut ::brina_proto::limits::Budget,
            ) -> ::core::result::Result<(), ::brina_proto::error::KeepError> {
                ::core::result::Result::Ok(())
            }
        }
        impl ::brina_proto::shape::Complete<::brina_proto::alloc::Global>
        for Documented {
            fn into_partial(
                self,
                _: &mut ::brina_proto::limits::Budget<::brina_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                ::core::result::Result::Ok(self)
            }
            fn into_partial_value(
                self,
                _: &mut ::brina_proto::limits::Budget<::brina_proto::alloc::Global>,
            ) -> ::core::result::Result<
                ::core::option::Option<Self>,
                ::brina_proto::error::CompleteError,
            > {
                ::core::result::Result::Ok(::core::option::Option::Some(self))
            }
            fn complete(
                partial: Self,
                _: &mut ::brina_proto::limits::Budget<::brina_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                ::core::result::Result::Ok(partial)
            }
            fn complete_value(
                partial: Self,
                _: &mut ::brina_proto::limits::Budget<::brina_proto::alloc::Global>,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                ::core::result::Result::Ok(partial)
            }
        }
        impl Documented {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_defaults: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_shapes: ::core::primitive::bool = false;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_unknown: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_places: ::core::primitive::u32 = 2u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_words: ::core::primitive::usize = 1usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __brina_equiv_classify(
                __brina_key: ::brina_proto::brina::Key,
            ) -> ::core::option::Option<
                (::core::primitive::u32, ::brina_proto::brina::field::Form),
            > {
                __brina_field_of(__brina_key)
                    .map(|(__brina_field, __brina_form)| (
                        ::core::convert::Into::<
                            ::core::primitive::u32,
                        >::into(__brina_field),
                        __brina_form,
                    ))
            }
            const fn __brina_equiv_has(
                __brina_tags: &[::core::primitive::u32],
                __brina_tag: ::core::primitive::u32,
            ) -> ::core::primitive::bool {
                let mut __brina_i = 0;
                while __brina_i < __brina_tags.len() {
                    if __brina_tags[__brina_i] == __brina_tag {
                        return true;
                    }
                    __brina_i += 1;
                }
                false
            }
            #[doc(hidden)]
            pub const fn __brina_equiv_covers(
                __brina_tags: &[::core::primitive::u32],
            ) -> ::core::primitive::bool {
                Self::__brina_equiv_defaults && Self::__brina_equiv_shapes
                    && Self::__brina_equiv_unknown
                    && (<::brina_proto::brina::SingleOf<
                        ::core::primitive::u32,
                    > as ::brina_proto::marker::Marker>::NULLABLE
                        || Self::__brina_equiv_has(__brina_tags, 1u32))
                    && (<::brina_proto::brina::SingleOf<
                        ::core::primitive::u32,
                    > as ::brina_proto::marker::Marker>::NULLABLE
                        || Self::__brina_equiv_has(__brina_tags, 2u32))
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_tag_id: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_rank_id: ::core::primitive::u32 = 0u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_write_id<__BrinaP, __BrinaV>(
                __brina_to: &mut __BrinaP,
                __brina_value: &__BrinaV,
                __brina_sel: &<Documented as ::brina_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __BrinaP::Stop>
            where
                __BrinaP: ::brina_proto::brina::Pass,
                __BrinaV: ?::core::marker::Sized
                    + ::brina_proto::codec::PartialEncode<
                        ::brina_proto::brina::Brina,
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    >,
            {
                let _ = __brina_sel;
                __brina_to
                    .field::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        __BrinaV,
                    >(
                        &__brina_head_0,
                        ::core::option::Option::Some(__brina_value),
                        ::brina_proto::selector::Want::All,
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_read_id<'__brina_de, __BrinaA, __BrinaV>(
                __brina_record: ::brina_proto::brina::field::Incoming<
                    '_,
                    '__brina_de,
                    '_,
                    __BrinaA,
                >,
                __brina_slot: &mut ::core::option::Option<__BrinaV>,
            ) -> ::core::result::Result<
                ::brina_proto::brina::field::Taken,
                ::brina_proto::error::DecodeError,
            >
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaA,
                >,
            {
                __brina_record
                    .value::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        __BrinaV,
                    >(__brina_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_finish_id<'__brina_de, __BrinaA, __BrinaV>(
                __brina_slot: ::core::option::Option<__BrinaV>,
                __brina_at: ::core::primitive::usize,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                    __BrinaA,
                >,
            ) -> ::core::result::Result<__BrinaV, ::brina_proto::error::DecodeError>
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaA,
                >,
            {
                ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaV,
                    __BrinaA,
                >(__brina_slot, "Documented.id", __brina_at, __brina_cx)
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_tag_fallback_doc: ::core::primitive::u32 = 2u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_rank_fallback_doc: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_write_fallback_doc<__BrinaP, __BrinaV>(
                __brina_to: &mut __BrinaP,
                __brina_value: &__BrinaV,
                __brina_sel: &<Documented as ::brina_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __BrinaP::Stop>
            where
                __BrinaP: ::brina_proto::brina::Pass,
                __BrinaV: ?::core::marker::Sized
                    + ::brina_proto::codec::PartialEncode<
                        ::brina_proto::brina::Brina,
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    >,
            {
                let _ = __brina_sel;
                __brina_to
                    .field::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        __BrinaV,
                    >(
                        &__brina_head_1,
                        ::core::option::Option::Some(__brina_value),
                        ::brina_proto::selector::Want::All,
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_read_fallback_doc<'__brina_de, __BrinaA, __BrinaV>(
                __brina_record: ::brina_proto::brina::field::Incoming<
                    '_,
                    '__brina_de,
                    '_,
                    __BrinaA,
                >,
                __brina_slot: &mut ::core::option::Option<__BrinaV>,
            ) -> ::core::result::Result<
                ::brina_proto::brina::field::Taken,
                ::brina_proto::error::DecodeError,
            >
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaA,
                >,
            {
                __brina_record
                    .value::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        __BrinaV,
                    >(__brina_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_finish_fallback_doc<'__brina_de, __BrinaA, __BrinaV>(
                __brina_slot: ::core::option::Option<__BrinaV>,
                __brina_at: ::core::primitive::usize,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                    __BrinaA,
                >,
            ) -> ::core::result::Result<__BrinaV, ::brina_proto::error::DecodeError>
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaA,
                >,
            {
                ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaV,
                    __BrinaA,
                >(__brina_slot, "Documented.fallback_doc", __brina_at, __brina_cx)
            }
        }
        #[allow(non_upper_case_globals)]
        const __brina_head_0: ::brina_proto::brina::field::Head = ::brina_proto::brina::field::Head::field::<
            ::brina_proto::brina::SingleOf<::core::primitive::u32>,
        >(1u32);
        #[allow(non_upper_case_globals)]
        const __brina_head_1: ::brina_proto::brina::field::Head = ::brina_proto::brina::field::Head::field::<
            ::brina_proto::brina::SingleOf<::core::primitive::u32>,
        >(2u32);
        #[inline(always)]
        #[allow(non_upper_case_globals)]
        fn __brina_field_of(
            __brina_key: ::brina_proto::brina::Key,
        ) -> ::core::option::Option<
            (__BrinaPrivateIndex, ::brina_proto::brina::field::Form),
        > {
            const __brina_head_value_0: ::core::primitive::u32 = __brina_head_0
                .identifier();
            const __brina_head_value_1: ::core::primitive::u32 = __brina_head_1
                .identifier();
            match __brina_key.identifier() {
                __brina_head_value_0 => {
                    ::core::option::Option::Some((
                        __BrinaPrivateIndex::__BrinaField0,
                        ::brina_proto::brina::field::Form::Value,
                    ))
                }
                __brina_head_value_1 => {
                    ::core::option::Option::Some((
                        __BrinaPrivateIndex::__BrinaField1,
                        ::brina_proto::brina::field::Form::Value,
                    ))
                }
                _ => {
                    ::brina_proto::brina::field::null_element(
                        __brina_key,
                        <Documented as ::brina_proto::shape::Message>::TAGS,
                        __BrinaPrivateIndex::at,
                    )
                }
            }
        }
        impl ::brina_proto::brina::Whole for Documented {
            type Selector = ();
        }
        impl ::brina_proto::brina::WriteFields<()> for Documented {
            fn write_fields<__BrinaP: ::brina_proto::brina::Pass>(
                &self,
                __brina_sel: &(),
                __brina_to: &mut __BrinaP,
            ) -> ::core::result::Result<(), __BrinaP::Stop> {
                let Self { id: __brina_slot_0, fallback_doc: __brina_slot_1 } = self;
                __brina_to
                    .field::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        _,
                    >(
                        &__brina_head_0,
                        ::core::option::Option::Some(__brina_slot_0),
                        ::brina_proto::selector::Want::All,
                    )?;
                __brina_to
                    .field::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        _,
                    >(
                        &__brina_head_1,
                        ::core::option::Option::Some(__brina_slot_1),
                        ::brina_proto::selector::Want::All,
                    )?;
                ::core::result::Result::Ok(())
            }
        }
        #[allow(clippy::redundant_closure)]
        fn __brina_read(
            __brina_old: ::core::option::Option<Documented>,
            __brina_r: &mut ::brina_proto::brina::Reader<'_>,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::brina::Brina,
            >,
        ) -> ::core::result::Result<Documented, ::brina_proto::error::DecodeError> {
            let __brina_at = __brina_r.offset();
            let mut __brina_slot_0 = ::core::option::Option::None;
            let mut __brina_slot_1 = ::core::option::Option::None;
            if let ::core::option::Option::Some(
                Documented { id: __brina_old_0, fallback_doc: __brina_old_1 },
            ) = __brina_old {
                __brina_slot_0 = ::core::option::Option::Some(__brina_old_0);
                __brina_slot_1 = ::core::option::Option::Some(__brina_old_1);
            }
            ::brina_proto::brina::field::read_fields_with_policy::<
                1usize,
                _,
                _,
            >(
                __brina_r,
                __brina_cx,
                false,
                |__brina_key| __brina_field_of(__brina_key),
                |__brina_field, __brina_record| match __brina_field {
                    __BrinaPrivateIndex::__BrinaField0 => {
                        __brina_record
                            .value::<
                                ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut __brina_slot_0)
                    }
                    __BrinaPrivateIndex::__BrinaField1 => {
                        __brina_record
                            .value::<
                                ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut __brina_slot_1)
                    }
                },
            )?;
            ::core::result::Result::Ok(Documented {
                id: ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    _,
                    _,
                >(__brina_slot_0, "Documented.id", __brina_at, __brina_cx)?,
                fallback_doc: ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    _,
                    _,
                >(__brina_slot_1, "Documented.fallback_doc", __brina_at, __brina_cx)?,
            })
        }
        impl<'__brina_de> ::brina_proto::brina::DecodeBody<'__brina_de> for Documented {
            fn decode_body(
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                __brina_read(::core::option::Option::None, __brina_r, __brina_cx)
            }
            fn merge_body(
                self,
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                __brina_read(::core::option::Option::Some(self), __brina_r, __brina_cx)
            }
        }
        impl<'__brina_de> ::brina_proto::brina::PartialDecodeBody<'__brina_de, ()>
        for Documented {
            fn partial_decode_body(
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                _: &(),
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                <Self as ::brina_proto::brina::DecodeBody<
                    '__brina_de,
                >>::decode_body(__brina_r, __brina_cx)
            }
            fn partial_merge_body(
                self,
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                _: &(),
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                <Self as ::brina_proto::brina::DecodeBody<
                    '__brina_de,
                >>::merge_body(self, __brina_r, __brina_cx)
            }
        }
        ::brina_proto::brina_codec! {
            message[] Documented; read['__brina_a] '__brina_a Documented as Documented;
            read_part['__brina_a] '__brina_a Documented as Documented;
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
    ::brina_proto::message_selector! {
        #[doc = " Field selector for `Child`."] #[allow(non_camel_case_types)] tagged
        ChildSelector[] ChildIndex 1 { id want_id set_id : < u32 as
        ::brina_proto::shape::Selectable > ::Selector = Id 0, }
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::brina_proto::shape::Selectable for Child {
            type Selector = ChildSelector;
            type Null = ::brina_proto::shape::Never;
        }
        impl ::brina_proto::shape::Message for Child {
            type Index = ChildIndex;
            const NAME: &'static ::core::primitive::str = "Child";
            const TAGS: &'static [::core::primitive::u32] = ::brina_proto::shape::ascending(
                &[1u32],
            );
            fn selects(
                __brina_selector: &Self::Selector,
                __brina_field: ChildIndex,
            ) -> ::core::primitive::bool {
                __brina_selector.contains(__brina_field)
            }
        }
    };
    /// Partial form of `Child`.
    #[allow(non_camel_case_types, non_snake_case, deprecated)]
    #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::cmp::PartialEq)]
    struct PartialChild {
        /// Field `id`.
        id: ::core::option::Option<
            <u32 as ::brina_proto::shape::OwnedShape>::PartialValue,
        >,
    }
    /// Asynchronous selector filter builder for `Child`.
    #[must_use]
    #[allow(dead_code, non_camel_case_types)]
    struct ChildRetain<__BrinaP = ::brina_proto::brina::fetch::Nil> {
        selector: ChildSelector,
        pending: __BrinaP,
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::brina_proto::shape::OwnedShape for Child {
            type Partial = PartialChild;
            type PartialValue = PartialChild;
        }
        impl ::brina_proto::shape::Complete<::brina_proto::alloc::Global> for Child {
            fn into_partial(
                self,
                __brina_budget: &mut ::brina_proto::limits::Budget<
                    ::brina_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<
                PartialChild,
                ::brina_proto::error::CompleteError,
            > {
                ::core::result::Result::Ok(PartialChild {
                    id: ::brina_proto::shape::Complete::into_partial_value(
                        self.id,
                        __brina_budget,
                    )?,
                })
            }
            fn into_partial_value(
                self,
                __brina_budget: &mut ::brina_proto::limits::Budget<
                    ::brina_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<
                ::core::option::Option<PartialChild>,
                ::brina_proto::error::CompleteError,
            > {
                ::brina_proto::shape::Complete::into_partial(self, __brina_budget)
                    .map(::core::option::Option::Some)
            }
            fn complete(
                __brina_partial: PartialChild,
                __brina_budget: &mut ::brina_proto::limits::Budget<
                    ::brina_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                ::core::result::Result::Ok(Self {
                    id: ::brina_proto::narrow::complete_field::<
                        u32,
                        _,
                    >(__brina_partial.id, "Child.id", __brina_budget)?,
                })
            }
            fn complete_value(
                __brina_partial: PartialChild,
                __brina_budget: &mut ::brina_proto::limits::Budget<
                    ::brina_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                <Self as ::brina_proto::shape::Complete<
                    ::brina_proto::alloc::Global,
                >>::complete(__brina_partial, __brina_budget)
            }
        }
        ::brina_proto::message_parts! {
            [] Child, PartialChild { id }
        }
        impl ::brina_proto::shape::Keep<ChildSelector> for PartialChild {
            fn keep(
                &mut self,
                __brina_selector: &ChildSelector,
                __brina_budget: &mut ::brina_proto::limits::Budget,
            ) -> ::core::result::Result<(), ::brina_proto::error::KeepError> {
                ::brina_proto::narrow::keep_field(
                    &mut self.id,
                    __brina_selector.want_id(),
                    __brina_budget,
                )?;
                ::core::result::Result::Ok(())
            }
        }
        impl Child {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_defaults: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_shapes: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_unknown: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_places: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_words: ::core::primitive::usize = 1usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __brina_equiv_classify(
                __brina_key: ::brina_proto::brina::Key,
            ) -> ::core::option::Option<
                (::core::primitive::u32, ::brina_proto::brina::field::Form),
            > {
                __brina_field_of(__brina_key)
                    .map(|(__brina_field, __brina_form)| (
                        ::core::convert::Into::<
                            ::core::primitive::u32,
                        >::into(__brina_field),
                        __brina_form,
                    ))
            }
            const fn __brina_equiv_has(
                __brina_tags: &[::core::primitive::u32],
                __brina_tag: ::core::primitive::u32,
            ) -> ::core::primitive::bool {
                let mut __brina_i = 0;
                while __brina_i < __brina_tags.len() {
                    if __brina_tags[__brina_i] == __brina_tag {
                        return true;
                    }
                    __brina_i += 1;
                }
                false
            }
            #[doc(hidden)]
            pub const fn __brina_equiv_covers(
                __brina_tags: &[::core::primitive::u32],
            ) -> ::core::primitive::bool {
                Self::__brina_equiv_defaults && Self::__brina_equiv_shapes
                    && Self::__brina_equiv_unknown
                    && (<::brina_proto::brina::SingleOf<
                        ::core::primitive::u32,
                    > as ::brina_proto::marker::Marker>::NULLABLE
                        || Self::__brina_equiv_has(__brina_tags, 1u32))
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_tag_id: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_rank_id: ::core::primitive::u32 = 0u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_write_id<__BrinaP, __BrinaV>(
                __brina_to: &mut __BrinaP,
                __brina_value: &__BrinaV,
                __brina_sel: &<Child as ::brina_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __BrinaP::Stop>
            where
                __BrinaP: ::brina_proto::brina::Pass,
                __BrinaV: ?::core::marker::Sized
                    + ::brina_proto::codec::PartialEncode<
                        ::brina_proto::brina::Brina,
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    >,
            {
                let _ = __brina_sel;
                __brina_to
                    .field::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        __BrinaV,
                    >(
                        &__brina_head_0,
                        ::core::option::Option::Some(__brina_value),
                        __brina_sel.want_id(),
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_read_id<'__brina_de, __BrinaA, __BrinaV>(
                __brina_record: ::brina_proto::brina::field::Incoming<
                    '_,
                    '__brina_de,
                    '_,
                    __BrinaA,
                >,
                __brina_slot: &mut ::core::option::Option<__BrinaV>,
            ) -> ::core::result::Result<
                ::brina_proto::brina::field::Taken,
                ::brina_proto::error::DecodeError,
            >
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaA,
                >,
            {
                __brina_record
                    .value::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        __BrinaV,
                    >(__brina_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_finish_id<'__brina_de, __BrinaA, __BrinaV>(
                __brina_slot: ::core::option::Option<__BrinaV>,
                __brina_at: ::core::primitive::usize,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                    __BrinaA,
                >,
            ) -> ::core::result::Result<__BrinaV, ::brina_proto::error::DecodeError>
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaA,
                >,
            {
                ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    __BrinaV,
                    __BrinaA,
                >(__brina_slot, "Child.id", __brina_at, __brina_cx)
            }
        }
        #[allow(non_upper_case_globals)]
        const __brina_head_0: ::brina_proto::brina::field::Head = ::brina_proto::brina::field::Head::field::<
            ::brina_proto::brina::SingleOf<::core::primitive::u32>,
        >(1u32);
        #[inline(always)]
        #[allow(non_upper_case_globals)]
        fn __brina_field_of(
            __brina_key: ::brina_proto::brina::Key,
        ) -> ::core::option::Option<(ChildIndex, ::brina_proto::brina::field::Form)> {
            const __brina_head_value_0: ::core::primitive::u32 = __brina_head_0
                .identifier();
            match __brina_key.identifier() {
                __brina_head_value_0 => {
                    ::core::option::Option::Some((
                        ChildIndex::Id,
                        ::brina_proto::brina::field::Form::Value,
                    ))
                }
                _ => {
                    ::brina_proto::brina::field::null_element(
                        __brina_key,
                        <Child as ::brina_proto::shape::Message>::TAGS,
                        ChildIndex::at,
                    )
                }
            }
        }
        impl ::brina_proto::brina::fetch::RetainField<ChildSelector> for ChildIndex {
            fn remove(&self, __brina_selector: &mut ChildSelector) {
                __brina_selector.remove(*self);
            }
        }
        #[allow(dead_code, non_snake_case)]
        impl ChildSelector {
            /// Retains `id` when the future resolves to `true`.
            pub fn retain_id<
                __BrinaE,
                __BrinaF: ::core::future::Future<
                        Output = ::core::result::Result<
                            ::core::primitive::bool,
                            __BrinaE,
                        >,
                    >,
            >(
                self,
                __brina_future: __BrinaF,
            ) -> ChildRetain<
                ::brina_proto::brina::fetch::More<
                    ::brina_proto::brina::fetch::Nil,
                    __BrinaF,
                    ::core::primitive::bool,
                    ChildIndex,
                >,
            > {
                ChildRetain {
                    selector: self,
                    pending: ::brina_proto::brina::fetch::Nil,
                }
                    .retain_id(__brina_future)
            }
        }
        #[allow(dead_code, non_snake_case)]
        impl<__BrinaP> ChildRetain<__BrinaP> {
            /// Retains `id` when the future resolves to `true`.
            pub fn retain_id<
                __BrinaE,
                __BrinaF: ::core::future::Future<
                        Output = ::core::result::Result<
                            ::core::primitive::bool,
                            __BrinaE,
                        >,
                    >,
            >(
                self,
                __brina_future: __BrinaF,
            ) -> ChildRetain<
                ::brina_proto::brina::fetch::More<
                    __BrinaP,
                    __BrinaF,
                    ::core::primitive::bool,
                    ChildIndex,
                >,
            > {
                let __brina_field = ChildIndex::Id;
                let __brina_enabled = self.selector.contains(__brina_field);
                ChildRetain {
                    selector: self.selector,
                    pending: ::brina_proto::brina::fetch::more_if(
                        self.pending,
                        __brina_future,
                        __brina_field,
                        __brina_enabled,
                    ),
                }
            }
        }
        #[allow(dead_code)]
        impl<__BrinaP> ChildRetain<__BrinaP> {
            /// Runs the pending retain checks and returns the resulting selector.
            pub fn join<__BrinaE>(
                self,
            ) -> ::brina_proto::brina::fetch::RetainJoin<
                ChildSelector,
                __BrinaP,
                __BrinaE,
            >
            where
                __BrinaP: ::brina_proto::brina::fetch::Runs<__BrinaE>
                    + ::brina_proto::brina::fetch::Retains<ChildSelector>,
            {
                ::brina_proto::brina::fetch::retain_join(self.selector, self.pending)
            }
        }
        impl ::brina_proto::brina::Whole for Child {
            type Selector = ChildSelector;
        }
        impl ::brina_proto::brina::WriteFields<ChildSelector> for Child {
            fn write_fields<__BrinaP: ::brina_proto::brina::Pass>(
                &self,
                __brina_sel: &ChildSelector,
                __brina_to: &mut __BrinaP,
            ) -> ::core::result::Result<(), __BrinaP::Stop> {
                let Self { id: __brina_slot_0 } = self;
                __brina_to
                    .field::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        _,
                    >(
                        &__brina_head_0,
                        ::core::option::Option::Some(__brina_slot_0),
                        __brina_sel.want_id(),
                    )?;
                ::core::result::Result::Ok(())
            }
        }
        #[allow(clippy::redundant_closure)]
        fn __brina_read(
            __brina_old: ::core::option::Option<Child>,
            __brina_r: &mut ::brina_proto::brina::Reader<'_>,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::brina::Brina,
            >,
        ) -> ::core::result::Result<Child, ::brina_proto::error::DecodeError> {
            let __brina_at = __brina_r.offset();
            let mut __brina_slot_0 = ::core::option::Option::None;
            if let ::core::option::Option::Some(Child { id: __brina_old_0 }) = __brina_old {
                __brina_slot_0 = ::core::option::Option::Some(__brina_old_0);
            }
            ::brina_proto::brina::field::read_fields_with_policy::<
                1usize,
                _,
                _,
            >(
                __brina_r,
                __brina_cx,
                false,
                |__brina_key| __brina_field_of(__brina_key),
                |__brina_field, __brina_record| match __brina_field {
                    ChildIndex::Id => {
                        __brina_record
                            .value::<
                                ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut __brina_slot_0)
                    }
                },
            )?;
            ::core::result::Result::Ok(Child {
                id: ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                    _,
                    _,
                >(__brina_slot_0, "Child.id", __brina_at, __brina_cx)?,
            })
        }
        impl<'__brina_de> ::brina_proto::brina::DecodeBody<'__brina_de> for Child {
            fn decode_body(
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                __brina_read(::core::option::Option::None, __brina_r, __brina_cx)
            }
            fn merge_body(
                self,
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                __brina_read(::core::option::Option::Some(self), __brina_r, __brina_cx)
            }
        }
        impl ::brina_proto::brina::Whole for PartialChild {
            type Selector = ChildSelector;
        }
        impl ::brina_proto::brina::WriteFields<ChildSelector> for PartialChild {
            fn write_fields<__BrinaP: ::brina_proto::brina::Pass>(
                &self,
                __brina_sel: &ChildSelector,
                __brina_to: &mut __BrinaP,
            ) -> ::core::result::Result<(), __BrinaP::Stop> {
                let Self { id: __brina_slot_0 } = self;
                __brina_to
                    .field::<
                        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                        _,
                    >(&__brina_head_0, __brina_slot_0.as_ref(), __brina_sel.want_id())?;
                ::core::result::Result::Ok(())
            }
        }
        impl<
            '__brina_de,
        > ::brina_proto::brina::PartialDecodeBody<'__brina_de, ChildSelector>
        for PartialChild {
            fn partial_decode_body(
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_sel: &ChildSelector,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                <Self as ::brina_proto::brina::PartialDecodeBody<
                    '__brina_de,
                    ChildSelector,
                >>::partial_merge_body(
                    <Self as ::core::default::Default>::default(),
                    __brina_r,
                    __brina_sel,
                    __brina_cx,
                )
            }
            #[allow(clippy::redundant_closure)]
            fn partial_merge_body(
                mut self,
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_sel: &ChildSelector,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                ::brina_proto::brina::field::read_selected_fields_with_policy::<
                    1usize,
                    _,
                    _,
                >(
                    __brina_r,
                    __brina_cx,
                    false,
                    |__brina_key| __brina_field_of(__brina_key),
                    |__brina_field| __brina_sel.contains(__brina_field),
                    |__brina_field, __brina_record| match __brina_field {
                        ChildIndex::Id => {
                            __brina_record
                                .value_through::<
                                    ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                                    _,
                                >(&mut self.id, __brina_sel.want_id())
                        }
                    },
                )?;
                ::core::result::Result::Ok(self)
            }
        }
        ::brina_proto::brina_codec! {
            message[] Child; read['__brina_a] '__brina_a Child as Child; write[]
            PartialChild as Child; read_part['__brina_a] '__brina_a PartialChild as
            Child;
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
        impl<
            __BrinaT: ::brina_proto::shape::Encodable<::brina_proto::brina::Brina>,
        > __BrinaFieldEncodable for __BrinaT
        where
            <__BrinaT as ::brina_proto::shape::Encodable<
                ::brina_proto::brina::Brina,
            >>::Single: __BrinaFieldKind<__BrinaT>,
        {
            type __BrinaMarker = <__BrinaT as ::brina_proto::shape::Encodable<
                ::brina_proto::brina::Brina,
            >>::Single;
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
        impl<__BrinaM: ::brina_proto::shape::Message> __BrinaFieldKind<__BrinaM>
        for ::brina_proto::marker::ObjectMarker<__BrinaM> {
            type __BrinaAllowed = __BrinaAllowedField;
        }
        impl<__BrinaE: ::brina_proto::enumeration::Enum> __BrinaFieldKind<__BrinaE>
        for ::brina_proto::marker::EnumMarker<__BrinaE>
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
        impl<__BrinaT: ?::core::marker::Sized> __BrinaNotEnumField<__BrinaT>
        for __BrinaAllowedField {}
        #[allow(dead_code)]
        struct __BrinaFieldAssert<__BrinaT: __BrinaFieldEncodable>(
            ::core::marker::PhantomData<__BrinaT>,
        );
        #[allow(dead_code)]
        struct __BrinaCheck0(__BrinaFieldAssert<Child>);
    };
    ::brina_proto::message_selector! {
        #[doc = " Field selector for `Parent`."] #[allow(non_camel_case_types)] tagged
        pub ParentSelector[] ParentIndex 1 { child want_child set_child : < Child as
        ::brina_proto::shape::Selectable > ::Selector = Child 0, }
    }
    #[allow(deprecated)]
    const _: () = {
        impl ::brina_proto::shape::Selectable for Parent {
            type Selector = ParentSelector;
            type Null = ::brina_proto::shape::Never;
        }
        impl ::brina_proto::shape::Message for Parent {
            type Index = ParentIndex;
            const NAME: &'static ::core::primitive::str = "Parent";
            const TAGS: &'static [::core::primitive::u32] = ::brina_proto::shape::ascending(
                &[1u32],
            );
            fn selects(
                __brina_selector: &Self::Selector,
                __brina_field: ParentIndex,
            ) -> ::core::primitive::bool {
                __brina_selector.contains(__brina_field)
            }
        }
    };
    /// Partial form of `Parent`.
    #[allow(non_camel_case_types, non_snake_case, deprecated)]
    pub struct PartialParent {
        /// Field `child`.
        child: ::core::option::Option<
            <Child as ::brina_proto::shape::OwnedShape>::PartialValue,
        >,
    }
    /// Asynchronous selector filter builder for `Parent`.
    #[must_use]
    #[allow(dead_code, non_camel_case_types)]
    pub struct ParentRetain<__BrinaP = ::brina_proto::brina::fetch::Nil> {
        selector: ParentSelector,
        pending: __BrinaP,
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
        __BrinaS: ::brina_proto::brina::field_encoder::Space,
        __BrinaL: ::brina_proto::brina::field_encoder::LengthMemory
            = ::brina_proto::brina::field_encoder::Unnamed,
        const __BrinaF0: ::core::primitive::bool = false,
        __BrinaP = ::brina_proto::brina::fetch::Nil,
    > {
        writer: ::brina_proto::brina::field_encoder::FieldWriter<'c, __BrinaS, __BrinaL>,
        pending: __BrinaP,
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
    pub enum ParentField<'f, 'de, 'c, __BrinaA = ::brina_proto::alloc::Global> {
        /// Field `child`.
        Child(
            ::brina_proto::brina::field_decoder::Value<
                'f,
                'de,
                'c,
                ParentIndex,
                1usize,
                __BrinaA,
                ::brina_proto::marker::ObjectMarker<Child>,
            >,
        ),
    }
    /// Field-by-field decoder for `Parent`.
    #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds)]
    pub struct ParentDecoder<'de, 'c, __BrinaA = ::brina_proto::alloc::Global> {
        cursor: ::brina_proto::brina::field::cursor::Cursor<
            'de,
            'c,
            ParentIndex,
            1usize,
            __BrinaA,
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
        __BrinaS: ::brina_proto::brina::field_encoder::Space,
        __BrinaL: ::brina_proto::brina::field_encoder::LengthMemory
            = ::brina_proto::brina::field_encoder::Unnamed,
        const __BrinaF0: ::core::primitive::bool = false,
        __BrinaP = ::brina_proto::brina::fetch::Nil,
    > {
        writer: ::brina_proto::brina::field_encoder::FieldWriter<'c, __BrinaS, __BrinaL>,
        selector: &'s ParentSelector,
        pending: __BrinaP,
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
    pub enum PartialParentField<
        'f,
        'de,
        'c,
        's,
        __BrinaA = ::brina_proto::alloc::Global,
    > {
        /// Field `child`.
        Child(
            ::brina_proto::brina::field_decoder::PartialValue<
                'f,
                'de,
                'c,
                's,
                ParentIndex,
                1usize,
                __BrinaA,
                ::brina_proto::marker::ObjectMarker<Child>,
            >,
        ),
    }
    /// Selected field-by-field decoder for `Parent`.
    #[allow(dead_code, non_camel_case_types, private_interfaces, private_bounds)]
    pub struct PartialParentDecoder<
        'de,
        'c,
        's,
        __BrinaA = ::brina_proto::alloc::Global,
    > {
        cursor: ::brina_proto::brina::field::cursor::Cursor<
            'de,
            'c,
            ParentIndex,
            1usize,
            __BrinaA,
        >,
        selector: &'s ParentSelector,
    }
    #[allow(deprecated)]
    const _: () = {
        #[allow(single_use_lifetimes)]
        impl ::core::clone::Clone for PartialParent
        where
            for<'__brina_x> ::core::option::Option<
                <Child as ::brina_proto::shape::OwnedShape>::PartialValue,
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
            for<'__brina_x> ::core::option::Option<
                <Child as ::brina_proto::shape::OwnedShape>::PartialValue,
            >: ::core::cmp::PartialEq,
        {
            fn eq(&self, __brina_other: &Self) -> ::core::primitive::bool {
                true && ::core::cmp::PartialEq::eq(&self.child, &__brina_other.child)
            }
        }
        #[allow(single_use_lifetimes)]
        impl ::core::fmt::Debug for PartialParent
        where
            for<'__brina_x> ::core::option::Option<
                <Child as ::brina_proto::shape::OwnedShape>::PartialValue,
            >: ::core::fmt::Debug,
        {
            fn fmt(
                &self,
                __brina_f: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                let mut __brina_d = __brina_f.debug_struct("PartialParent");
                __brina_d.field("child", &self.child);
                __brina_d.finish()
            }
        }
        impl ::brina_proto::shape::OwnedShape for Parent {
            type Partial = PartialParent;
            type PartialValue = PartialParent;
        }
        impl ::brina_proto::shape::Complete<::brina_proto::alloc::Global> for Parent {
            fn into_partial(
                self,
                __brina_budget: &mut ::brina_proto::limits::Budget<
                    ::brina_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<
                PartialParent,
                ::brina_proto::error::CompleteError,
            > {
                ::core::result::Result::Ok(PartialParent {
                    child: ::brina_proto::shape::Complete::into_partial_value(
                        self.child,
                        __brina_budget,
                    )?,
                })
            }
            fn into_partial_value(
                self,
                __brina_budget: &mut ::brina_proto::limits::Budget<
                    ::brina_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<
                ::core::option::Option<PartialParent>,
                ::brina_proto::error::CompleteError,
            > {
                ::brina_proto::shape::Complete::into_partial(self, __brina_budget)
                    .map(::core::option::Option::Some)
            }
            fn complete(
                __brina_partial: PartialParent,
                __brina_budget: &mut ::brina_proto::limits::Budget<
                    ::brina_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                ::core::result::Result::Ok(Self {
                    child: ::brina_proto::narrow::complete_field::<
                        Child,
                        _,
                    >(__brina_partial.child, "Parent.child", __brina_budget)?,
                })
            }
            fn complete_value(
                __brina_partial: PartialParent,
                __brina_budget: &mut ::brina_proto::limits::Budget<
                    ::brina_proto::alloc::Global,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
                <Self as ::brina_proto::shape::Complete<
                    ::brina_proto::alloc::Global,
                >>::complete(__brina_partial, __brina_budget)
            }
        }
        ::brina_proto::message_parts! {
            [] Parent, PartialParent { child }
        }
        impl ::brina_proto::shape::Keep<ParentSelector> for PartialParent {
            fn keep(
                &mut self,
                __brina_selector: &ParentSelector,
                __brina_budget: &mut ::brina_proto::limits::Budget,
            ) -> ::core::result::Result<(), ::brina_proto::error::KeepError> {
                ::brina_proto::narrow::keep_field(
                    &mut self.child,
                    __brina_selector.want_child(),
                    __brina_budget,
                )?;
                ::core::result::Result::Ok(())
            }
        }
        impl Parent {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_defaults: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_shapes: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_unknown: ::core::primitive::bool = true;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_places: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_words: ::core::primitive::usize = 1usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __brina_equiv_classify(
                __brina_key: ::brina_proto::brina::Key,
            ) -> ::core::option::Option<
                (::core::primitive::u32, ::brina_proto::brina::field::Form),
            > {
                __brina_field_of(__brina_key)
                    .map(|(__brina_field, __brina_form)| (
                        ::core::convert::Into::<
                            ::core::primitive::u32,
                        >::into(__brina_field),
                        __brina_form,
                    ))
            }
            const fn __brina_equiv_has(
                __brina_tags: &[::core::primitive::u32],
                __brina_tag: ::core::primitive::u32,
            ) -> ::core::primitive::bool {
                let mut __brina_i = 0;
                while __brina_i < __brina_tags.len() {
                    if __brina_tags[__brina_i] == __brina_tag {
                        return true;
                    }
                    __brina_i += 1;
                }
                false
            }
            #[doc(hidden)]
            pub const fn __brina_equiv_covers(
                __brina_tags: &[::core::primitive::u32],
            ) -> ::core::primitive::bool {
                Self::__brina_equiv_defaults && Self::__brina_equiv_shapes
                    && Self::__brina_equiv_unknown
                    && (<::brina_proto::marker::ObjectMarker<
                        Child,
                    > as ::brina_proto::marker::Marker>::NULLABLE
                        || Self::__brina_equiv_has(__brina_tags, 1u32))
            }
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_tag_child: ::core::primitive::u32 = 1u32;
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            pub const __brina_equiv_rank_child: ::core::primitive::u32 = 0u32;
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_write_child<__BrinaP, __BrinaV>(
                __brina_to: &mut __BrinaP,
                __brina_value: &__BrinaV,
                __brina_sel: &<Parent as ::brina_proto::shape::Selectable>::Selector,
            ) -> ::core::result::Result<(), __BrinaP::Stop>
            where
                __BrinaP: ::brina_proto::brina::Pass,
                __BrinaV: ?::core::marker::Sized
                    + ::brina_proto::codec::PartialEncode<
                        ::brina_proto::brina::Brina,
                        ::brina_proto::marker::ObjectMarker<Child>,
                    >,
            {
                let _ = __brina_sel;
                __brina_to
                    .field::<
                        ::brina_proto::marker::ObjectMarker<Child>,
                        __BrinaV,
                    >(
                        &__brina_head_0,
                        ::core::option::Option::Some(__brina_value),
                        __brina_sel.want_child(),
                    )
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_read_child<'__brina_de, __BrinaA, __BrinaV>(
                __brina_record: ::brina_proto::brina::field::Incoming<
                    '_,
                    '__brina_de,
                    '_,
                    __BrinaA,
                >,
                __brina_slot: &mut ::core::option::Option<__BrinaV>,
            ) -> ::core::result::Result<
                ::brina_proto::brina::field::Taken,
                ::brina_proto::error::DecodeError,
            >
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::marker::ObjectMarker<Child>,
                    __BrinaA,
                >,
            {
                __brina_record
                    .value::<
                        ::brina_proto::marker::ObjectMarker<Child>,
                        __BrinaV,
                    >(__brina_slot)
            }
            #[doc(hidden)]
            #[allow(non_snake_case, private_bounds, private_interfaces)]
            pub fn __brina_equiv_finish_child<'__brina_de, __BrinaA, __BrinaV>(
                __brina_slot: ::core::option::Option<__BrinaV>,
                __brina_at: ::core::primitive::usize,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                    __BrinaA,
                >,
            ) -> ::core::result::Result<__BrinaV, ::brina_proto::error::DecodeError>
            where
                __BrinaV: ::brina_proto::codec::Decode<
                    '__brina_de,
                    ::brina_proto::brina::Brina,
                    ::brina_proto::marker::ObjectMarker<Child>,
                    __BrinaA,
                >,
            {
                ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::marker::ObjectMarker<Child>,
                    __BrinaV,
                    __BrinaA,
                >(__brina_slot, "Parent.child", __brina_at, __brina_cx)
            }
        }
        #[allow(non_upper_case_globals)]
        const __brina_head_0: ::brina_proto::brina::field::Head = ::brina_proto::brina::field::Head::field::<
            ::brina_proto::marker::ObjectMarker<Child>,
        >(1u32);
        #[inline(always)]
        #[allow(non_upper_case_globals)]
        fn __brina_field_of(
            __brina_key: ::brina_proto::brina::Key,
        ) -> ::core::option::Option<(ParentIndex, ::brina_proto::brina::field::Form)> {
            const __brina_head_value_0: ::core::primitive::u32 = __brina_head_0
                .identifier();
            match __brina_key.identifier() {
                __brina_head_value_0 => {
                    ::core::option::Option::Some((
                        ParentIndex::Child,
                        ::brina_proto::brina::field::Form::Value,
                    ))
                }
                _ => {
                    ::brina_proto::brina::field::null_element(
                        __brina_key,
                        <Parent as ::brina_proto::shape::Message>::TAGS,
                        ParentIndex::at,
                    )
                }
            }
        }
        impl ::brina_proto::brina::fetch::RetainField<ParentSelector> for ParentIndex {
            fn remove(&self, __brina_selector: &mut ParentSelector) {
                __brina_selector.remove(*self);
            }
        }
        #[allow(dead_code, non_snake_case)]
        impl ParentSelector {
            /// Retains `child` when the future resolves to `true`.
            pub fn retain_child<
                __BrinaE,
                __BrinaF: ::core::future::Future<
                        Output = ::core::result::Result<
                            ::core::primitive::bool,
                            __BrinaE,
                        >,
                    >,
            >(
                self,
                __brina_future: __BrinaF,
            ) -> ParentRetain<
                ::brina_proto::brina::fetch::More<
                    ::brina_proto::brina::fetch::Nil,
                    __BrinaF,
                    ::core::primitive::bool,
                    ParentIndex,
                >,
            > {
                ParentRetain {
                    selector: self,
                    pending: ::brina_proto::brina::fetch::Nil,
                }
                    .retain_child(__brina_future)
            }
        }
        #[allow(dead_code, non_snake_case)]
        impl<__BrinaP> ParentRetain<__BrinaP> {
            /// Retains `child` when the future resolves to `true`.
            pub fn retain_child<
                __BrinaE,
                __BrinaF: ::core::future::Future<
                        Output = ::core::result::Result<
                            ::core::primitive::bool,
                            __BrinaE,
                        >,
                    >,
            >(
                self,
                __brina_future: __BrinaF,
            ) -> ParentRetain<
                ::brina_proto::brina::fetch::More<
                    __BrinaP,
                    __BrinaF,
                    ::core::primitive::bool,
                    ParentIndex,
                >,
            > {
                let __brina_field = ParentIndex::Child;
                let __brina_enabled = self.selector.contains(__brina_field);
                ParentRetain {
                    selector: self.selector,
                    pending: ::brina_proto::brina::fetch::more_if(
                        self.pending,
                        __brina_future,
                        __brina_field,
                        __brina_enabled,
                    ),
                }
            }
        }
        #[allow(dead_code)]
        impl<__BrinaP> ParentRetain<__BrinaP> {
            /// Runs the pending retain checks and returns the resulting selector.
            pub fn join<__BrinaE>(
                self,
            ) -> ::brina_proto::brina::fetch::RetainJoin<
                ParentSelector,
                __BrinaP,
                __BrinaE,
            >
            where
                __BrinaP: ::brina_proto::brina::fetch::Runs<__BrinaE>
                    + ::brina_proto::brina::fetch::Retains<ParentSelector>,
            {
                ::brina_proto::brina::fetch::retain_join(self.selector, self.pending)
            }
        }
        #[allow(dead_code, private_interfaces, private_bounds)]
        impl Parent {
            /// Starts a field-by-field encoder.
            pub fn encoder<'c, __BrinaQ: ::brina_proto::brina::field_encoder::Place>(
                __brina_place: __BrinaQ,
                __brina_context: &'c ::brina_proto::brina::Context,
            ) -> ParentEncoder<'c, __BrinaQ::Space> {
                ParentEncoder {
                    writer: ::brina_proto::brina::field_encoder::FieldWriter::new(
                        __brina_place,
                        __brina_context,
                        ::brina_proto::brina::field_encoder::Unnamed,
                    ),
                    pending: ::brina_proto::brina::fetch::Nil,
                }
            }
            /// Starts a field-by-field encoder using the given allocator.
            pub fn encoder_in<
                'c,
                __BrinaQ: ::brina_proto::brina::field_encoder::Place,
                __BrinaA: ::brina_proto::alloc::Allocator,
            >(
                __brina_place: __BrinaQ,
                __brina_context: &'c ::brina_proto::brina::Context,
                __brina_alloc: &'c __BrinaA,
            ) -> ParentEncoder<'c, __BrinaQ::Space, &'c __BrinaA> {
                ParentEncoder {
                    writer: ::brina_proto::brina::field_encoder::FieldWriter::new(
                        __brina_place,
                        __brina_context,
                        __brina_alloc,
                    ),
                    pending: ::brina_proto::brina::fetch::Nil,
                }
            }
            /// Starts a field-by-field decoder.
            pub fn decoder<'de, 'c>(
                __brina_input: &'de [::core::primitive::u8],
                __brina_context: &'c ::brina_proto::brina::Context,
            ) -> ParentDecoder<'de, 'c> {
                Self::decoder_in(
                    __brina_input,
                    __brina_context,
                    ::brina_proto::alloc::global(),
                )
            }
            /// Starts a field-by-field decoder using the given allocator.
            pub fn decoder_in<'de, 'c, __BrinaA>(
                __brina_input: &'de [::core::primitive::u8],
                __brina_context: &'c ::brina_proto::brina::Context,
                __brina_alloc: __BrinaA,
            ) -> ParentDecoder<'de, 'c, __BrinaA> {
                ParentDecoder {
                    cursor: ::brina_proto::brina::field::cursor::Cursor::new_in(
                        __brina_input,
                        __brina_context,
                        __brina_alloc,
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
            __BrinaS: ::brina_proto::brina::field_encoder::Space,
            __BrinaL: ::brina_proto::brina::field_encoder::LengthMemory,
            __BrinaP,
        > ParentEncoder<'c, __BrinaS, __BrinaL, false, __BrinaP> {
            /// Encodes field `child`.
            pub fn encode_child<
                __BrinaV: ::brina_proto::source::Source<
                        ::brina_proto::brina::Brina,
                        ::brina_proto::marker::ObjectMarker<Child>,
                    >,
            >(
                mut self,
                __brina_value: __BrinaV,
            ) -> ::core::result::Result<
                ParentEncoder<'c, __BrinaS, __BrinaL, true, __BrinaP>,
                ::brina_proto::error::EncodeError,
            > {
                self.writer
                    .field::<
                        ::brina_proto::marker::ObjectMarker<Child>,
                        _,
                    >(&__brina_head_0, &__brina_value)?;
                ::core::result::Result::Ok(ParentEncoder {
                    writer: self.writer,
                    pending: self.pending,
                })
            }
            /// Schedules field `child` to be fetched and encoded.
            pub fn fetch_child<
                __BrinaV: ::brina_proto::source::Source<
                        ::brina_proto::brina::Brina,
                        ::brina_proto::marker::ObjectMarker<Child>,
                    >,
                __BrinaE,
                __BrinaF: ::core::future::Future<
                        Output = ::core::result::Result<__BrinaV, __BrinaE>,
                    >,
            >(
                self,
                __brina_future: __BrinaF,
            ) -> ParentEncoder<
                'c,
                __BrinaS,
                __BrinaL,
                true,
                ::brina_proto::brina::fetch::More<
                    __BrinaP,
                    __BrinaF,
                    __BrinaV,
                    ::brina_proto::brina::fetch::Field<
                        ::brina_proto::marker::ObjectMarker<Child>,
                    >,
                >,
            > {
                ParentEncoder {
                    writer: self.writer,
                    pending: ::brina_proto::brina::fetch::more(
                        self.pending,
                        __brina_future,
                        ::brina_proto::brina::fetch::field(__brina_head_0),
                    ),
                }
            }
        }
        #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
        impl<
            'c,
            __BrinaS: ::brina_proto::brina::field_encoder::Space,
            __BrinaL: ::brina_proto::brina::field_encoder::LengthMemory,
            __BrinaP,
            const __BrinaF0: ::core::primitive::bool,
        > ParentEncoder<'c, __BrinaS, __BrinaL, __BrinaF0, __BrinaP> {
            /// Runs the scheduled field fetches and writes their encoded values.
            pub fn join<__BrinaE>(
                self,
            ) -> ::brina_proto::brina::fetch::Join<
                ParentEncoder<
                    'c,
                    __BrinaS,
                    __BrinaL,
                    __BrinaF0,
                    ::brina_proto::brina::fetch::Nil,
                >,
                __BrinaP,
                __BrinaE,
            >
            where
                __BrinaE: ::core::convert::From<::brina_proto::error::EncodeError>,
                __BrinaP: ::brina_proto::brina::fetch::Runs<__BrinaE>
                    + ::brina_proto::brina::fetch::Writes<
                        ::brina_proto::brina::field_encoder::FieldWriter<
                            'c,
                            __BrinaS,
                            __BrinaL,
                        >,
                    >,
            {
                let __brina_end = ParentEncoder {
                    writer: self.writer,
                    pending: ::brina_proto::brina::fetch::Nil,
                };
                ::brina_proto::brina::fetch::join(
                    __brina_end,
                    self.pending,
                    |__brina_end, __brina_pending| ::brina_proto::brina::fetch::Writes::write(
                        __brina_pending,
                        &mut __brina_end.writer,
                    ),
                )
            }
        }
        #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
        impl<
            __BrinaS: ::brina_proto::brina::field_encoder::Space,
            __BrinaL: ::brina_proto::brina::field_encoder::LengthMemory,
        > ParentEncoder<'_, __BrinaS, __BrinaL, true, ::brina_proto::brina::fetch::Nil> {
            /// Finishes encoding and returns the output buffer.
            pub fn finish(
                self,
            ) -> ::core::result::Result<
                __BrinaS::Output,
                ::brina_proto::error::EncodeError,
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
        impl<'de, 'c, __BrinaA> ParentDecoder<'de, 'c, __BrinaA> {
            /// Reads the next field from the input.
            pub fn next(
                &mut self,
            ) -> ::core::result::Result<
                ::core::option::Option<ParentField<'_, 'de, 'c, __BrinaA>>,
                ::brina_proto::error::DecodeError,
            > {
                let ::core::option::Option::Some(__brina_field) = self
                    .cursor
                    .next_with_policy(
                        |__brina_key| __brina_field_of(__brina_key),
                        |_| true,
                        false,
                    )? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                ::core::result::Result::Ok(
                    ::core::option::Option::Some(
                        match __brina_field {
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
                __BrinaQ: ::brina_proto::brina::field_encoder::Place,
            >(
                __brina_place: __BrinaQ,
                __brina_selector: &'s ParentSelector,
                __brina_context: &'c ::brina_proto::brina::Context,
            ) -> PartialParentEncoder<'s, 'c, __BrinaQ::Space> {
                PartialParentEncoder {
                    writer: ::brina_proto::brina::field_encoder::FieldWriter::new(
                        __brina_place,
                        __brina_context,
                        ::brina_proto::brina::field_encoder::Unnamed,
                    ),
                    selector: __brina_selector,
                    pending: ::brina_proto::brina::fetch::Nil,
                }
            }
            /// Starts a selected field-by-field encoder using the given allocator.
            pub fn partial_encoder_in<
                's,
                'c,
                __BrinaQ: ::brina_proto::brina::field_encoder::Place,
                __BrinaA: ::brina_proto::alloc::Allocator,
            >(
                __brina_place: __BrinaQ,
                __brina_selector: &'s ParentSelector,
                __brina_context: &'c ::brina_proto::brina::Context,
                __brina_alloc: &'c __BrinaA,
            ) -> PartialParentEncoder<'s, 'c, __BrinaQ::Space, &'c __BrinaA> {
                PartialParentEncoder {
                    writer: ::brina_proto::brina::field_encoder::FieldWriter::new(
                        __brina_place,
                        __brina_context,
                        __brina_alloc,
                    ),
                    selector: __brina_selector,
                    pending: ::brina_proto::brina::fetch::Nil,
                }
            }
            /// Starts a selected field-by-field decoder.
            pub fn partial_decoder<'de, 'c, 's>(
                __brina_input: &'de [::core::primitive::u8],
                __brina_selector: &'s ParentSelector,
                __brina_context: &'c ::brina_proto::brina::Context,
            ) -> PartialParentDecoder<'de, 'c, 's> {
                Self::partial_decoder_in(
                    __brina_input,
                    __brina_selector,
                    __brina_context,
                    ::brina_proto::alloc::global(),
                )
            }
            /// Starts a selected field-by-field decoder using the given allocator.
            pub fn partial_decoder_in<'de, 'c, 's, __BrinaA>(
                __brina_input: &'de [::core::primitive::u8],
                __brina_selector: &'s ParentSelector,
                __brina_context: &'c ::brina_proto::brina::Context,
                __brina_alloc: __BrinaA,
            ) -> PartialParentDecoder<'de, 'c, 's, __BrinaA> {
                PartialParentDecoder {
                    cursor: ::brina_proto::brina::field::cursor::Cursor::new_in(
                        __brina_input,
                        __brina_context,
                        __brina_alloc,
                    ),
                    selector: __brina_selector,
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
            __BrinaS: ::brina_proto::brina::field_encoder::Space,
            __BrinaL: ::brina_proto::brina::field_encoder::LengthMemory,
            __BrinaP,
        > PartialParentEncoder<'s, 'c, __BrinaS, __BrinaL, false, __BrinaP> {
            /// Encodes field `child` when selected.
            pub fn encode_child<
                __BrinaV: ::brina_proto::codec::PartialEncode<
                        ::brina_proto::brina::Brina,
                        ::brina_proto::marker::ObjectMarker<Child>,
                    >,
            >(
                mut self,
                __brina_value: __BrinaV,
            ) -> ::core::result::Result<
                PartialParentEncoder<'s, 'c, __BrinaS, __BrinaL, true, __BrinaP>,
                ::brina_proto::error::EncodeError,
            > {
                self.writer
                    .selected_field::<
                        ::brina_proto::marker::ObjectMarker<Child>,
                        _,
                    >(&__brina_head_0, &__brina_value, self.selector.want_child())?;
                ::core::result::Result::Ok(PartialParentEncoder {
                    writer: self.writer,
                    selector: self.selector,
                    pending: self.pending,
                })
            }
            /// Schedules field `child` to be fetched and encoded when selected.
            pub fn fetch_child<
                __BrinaV: ::brina_proto::codec::PartialEncode<
                        ::brina_proto::brina::Brina,
                        ::brina_proto::marker::ObjectMarker<Child>,
                    >,
                __BrinaE,
                __BrinaF: ::core::future::Future<
                        Output = ::core::result::Result<__BrinaV, __BrinaE>,
                    >,
            >(
                self,
                __brina_future: __BrinaF,
            ) -> PartialParentEncoder<
                's,
                'c,
                __BrinaS,
                __BrinaL,
                true,
                ::brina_proto::brina::fetch::More<
                    __BrinaP,
                    __BrinaF,
                    __BrinaV,
                    ::brina_proto::brina::fetch::SelectedField<
                        's,
                        ::brina_proto::marker::ObjectMarker<Child>,
                    >,
                >,
            > {
                let __brina_want = self.selector.want_child();
                let __brina_enabled = !::core::matches!(
                    __brina_want, ::brina_proto::selector::Want::None
                );
                PartialParentEncoder {
                    writer: self.writer,
                    selector: self.selector,
                    pending: ::brina_proto::brina::fetch::more_if(
                        self.pending,
                        __brina_future,
                        ::brina_proto::brina::fetch::selected_field(
                            __brina_head_0,
                            __brina_want,
                        ),
                        __brina_enabled,
                    ),
                }
            }
        }
        #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
        impl<
            's,
            'c,
            __BrinaS: ::brina_proto::brina::field_encoder::Space,
            __BrinaL: ::brina_proto::brina::field_encoder::LengthMemory,
            __BrinaP,
            const __BrinaF0: ::core::primitive::bool,
        > PartialParentEncoder<'s, 'c, __BrinaS, __BrinaL, __BrinaF0, __BrinaP> {
            /// Runs the scheduled field fetches and writes their selected values.
            pub fn join<__BrinaE>(
                self,
            ) -> ::brina_proto::brina::fetch::Join<
                PartialParentEncoder<
                    's,
                    'c,
                    __BrinaS,
                    __BrinaL,
                    __BrinaF0,
                    ::brina_proto::brina::fetch::Nil,
                >,
                __BrinaP,
                __BrinaE,
            >
            where
                __BrinaE: ::core::convert::From<::brina_proto::error::EncodeError>,
                __BrinaP: ::brina_proto::brina::fetch::Runs<__BrinaE>
                    + ::brina_proto::brina::fetch::Writes<
                        ::brina_proto::brina::field_encoder::FieldWriter<
                            'c,
                            __BrinaS,
                            __BrinaL,
                        >,
                    >,
            {
                let __brina_end = PartialParentEncoder {
                    writer: self.writer,
                    selector: self.selector,
                    pending: ::brina_proto::brina::fetch::Nil,
                };
                ::brina_proto::brina::fetch::join(
                    __brina_end,
                    self.pending,
                    |__brina_end, __brina_pending| ::brina_proto::brina::fetch::Writes::write(
                        __brina_pending,
                        &mut __brina_end.writer,
                    ),
                )
            }
        }
        #[allow(dead_code, non_upper_case_globals, private_interfaces, private_bounds)]
        impl<
            __BrinaS: ::brina_proto::brina::field_encoder::Space,
            __BrinaL: ::brina_proto::brina::field_encoder::LengthMemory,
            const __BrinaF0: ::core::primitive::bool,
        > PartialParentEncoder<
            '_,
            '_,
            __BrinaS,
            __BrinaL,
            __BrinaF0,
            ::brina_proto::brina::fetch::Nil,
        > {
            /// Finishes encoding and returns the output buffer.
            pub fn finish(
                self,
            ) -> ::core::result::Result<
                __BrinaS::Output,
                ::brina_proto::error::EncodeError,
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
        impl<'de, 'c, 's, __BrinaA> PartialParentDecoder<'de, 'c, 's, __BrinaA> {
            /// Reads the next selected field from the input.
            pub fn next(
                &mut self,
            ) -> ::core::result::Result<
                ::core::option::Option<PartialParentField<'_, 'de, 'c, 's, __BrinaA>>,
                ::brina_proto::error::DecodeError,
            > {
                let __brina_selector = self.selector;
                let ::core::option::Option::Some(__brina_field) = self
                    .cursor
                    .next_with_policy(
                        |__brina_key| __brina_field_of(__brina_key),
                        |__brina_field| __brina_selector.contains(__brina_field),
                        false,
                    )? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                ::core::result::Result::Ok(
                    ::core::option::Option::Some(
                        match __brina_field {
                            ParentIndex::Child => {
                                PartialParentField::Child(
                                    self.cursor.partial_value(__brina_selector.want_child()),
                                )
                            }
                        },
                    ),
                )
            }
        }
        impl ::brina_proto::brina::Whole for Parent {
            type Selector = ParentSelector;
        }
        impl ::brina_proto::brina::WriteFields<ParentSelector> for Parent {
            fn write_fields<__BrinaP: ::brina_proto::brina::Pass>(
                &self,
                __brina_sel: &ParentSelector,
                __brina_to: &mut __BrinaP,
            ) -> ::core::result::Result<(), __BrinaP::Stop> {
                let Self { child: __brina_slot_0 } = self;
                __brina_to
                    .field::<
                        ::brina_proto::marker::ObjectMarker<Child>,
                        _,
                    >(
                        &__brina_head_0,
                        ::core::option::Option::Some(__brina_slot_0),
                        __brina_sel.want_child(),
                    )?;
                ::core::result::Result::Ok(())
            }
        }
        #[allow(clippy::redundant_closure)]
        fn __brina_read(
            __brina_old: ::core::option::Option<Parent>,
            __brina_r: &mut ::brina_proto::brina::Reader<'_>,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::brina::Brina,
            >,
        ) -> ::core::result::Result<Parent, ::brina_proto::error::DecodeError> {
            let __brina_at = __brina_r.offset();
            let mut __brina_slot_0 = ::core::option::Option::None;
            if let ::core::option::Option::Some(Parent { child: __brina_old_0 }) = __brina_old {
                __brina_slot_0 = ::core::option::Option::Some(__brina_old_0);
            }
            ::brina_proto::brina::field::read_fields_with_policy::<
                1usize,
                _,
                _,
            >(
                __brina_r,
                __brina_cx,
                false,
                |__brina_key| __brina_field_of(__brina_key),
                |__brina_field, __brina_record| match __brina_field {
                    ParentIndex::Child => {
                        __brina_record
                            .value::<
                                ::brina_proto::marker::ObjectMarker<Child>,
                                _,
                            >(&mut __brina_slot_0)
                    }
                },
            )?;
            ::core::result::Result::Ok(Parent {
                child: ::brina_proto::brina::field::finish_field::<
                    ::brina_proto::marker::ObjectMarker<Child>,
                    _,
                    _,
                >(__brina_slot_0, "Parent.child", __brina_at, __brina_cx)?,
            })
        }
        impl<'__brina_de> ::brina_proto::brina::DecodeBody<'__brina_de> for Parent {
            fn decode_body(
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                __brina_read(::core::option::Option::None, __brina_r, __brina_cx)
            }
            fn merge_body(
                self,
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                __brina_read(::core::option::Option::Some(self), __brina_r, __brina_cx)
            }
        }
        impl ::brina_proto::brina::Whole for PartialParent {
            type Selector = ParentSelector;
        }
        impl ::brina_proto::brina::WriteFields<ParentSelector> for PartialParent {
            fn write_fields<__BrinaP: ::brina_proto::brina::Pass>(
                &self,
                __brina_sel: &ParentSelector,
                __brina_to: &mut __BrinaP,
            ) -> ::core::result::Result<(), __BrinaP::Stop> {
                let Self { child: __brina_slot_0 } = self;
                __brina_to
                    .field::<
                        ::brina_proto::marker::ObjectMarker<Child>,
                        _,
                    >(
                        &__brina_head_0,
                        __brina_slot_0.as_ref(),
                        __brina_sel.want_child(),
                    )?;
                ::core::result::Result::Ok(())
            }
        }
        impl<
            '__brina_de,
        > ::brina_proto::brina::PartialDecodeBody<'__brina_de, ParentSelector>
        for PartialParent {
            fn partial_decode_body(
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_sel: &ParentSelector,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                <Self as ::brina_proto::brina::PartialDecodeBody<
                    '__brina_de,
                    ParentSelector,
                >>::partial_merge_body(
                    <Self as ::core::default::Default>::default(),
                    __brina_r,
                    __brina_sel,
                    __brina_cx,
                )
            }
            #[allow(clippy::redundant_closure)]
            fn partial_merge_body(
                mut self,
                __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
                __brina_sel: &ParentSelector,
                __brina_cx: &mut ::brina_proto::context::DecodeCx<
                    '_,
                    ::brina_proto::brina::Brina,
                >,
            ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
                ::brina_proto::brina::field::read_selected_fields_with_policy::<
                    1usize,
                    _,
                    _,
                >(
                    __brina_r,
                    __brina_cx,
                    false,
                    |__brina_key| __brina_field_of(__brina_key),
                    |__brina_field| __brina_sel.contains(__brina_field),
                    |__brina_field, __brina_record| match __brina_field {
                        ParentIndex::Child => {
                            __brina_record
                                .value_through::<
                                    ::brina_proto::marker::ObjectMarker<Child>,
                                    _,
                                >(&mut self.child, __brina_sel.want_child())
                        }
                    },
                )?;
                ::core::result::Result::Ok(self)
            }
        }
        ::brina_proto::brina_codec! {
            message[] Parent; read['__brina_a] '__brina_a Parent as Parent; write[]
            PartialParent as Parent; read_part['__brina_a] '__brina_a PartialParent as
            Parent;
        }
    };
    /// Encodes a sample `Parent` through its field-by-field encoder and skips the decoded child.
    pub fn round_trip_private_child(
        cx: &::brina_proto::brina::Context,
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
