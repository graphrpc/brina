#[allow(deprecated)]
const _: () = {
    impl ::brina_proto::shape::Selectable for User {
        type Selector = ();
        type Null = ::brina_proto::shape::Never;
    }
    impl ::brina_proto::shape::Message for User {
        type Index = ::core::primitive::u32;
        const NAME: &'static ::core::primitive::str = "User";
        const TAGS: &'static [::core::primitive::u32] = ::brina_proto::shape::ascending(
            &[1u32, 2u32, 3u32, 4u32],
        );
        fn selects(_: &(), _: Self::Index) -> ::core::primitive::bool {
            true
        }
    }
};
/// Borrowed form of `User`.
#[allow(non_camel_case_types, non_snake_case, deprecated)]
struct UserRef<'a> {
    id: <u32 as ::brina_proto::shape::Shape<::brina_proto::brina::Brina>>::Ref<'a>,
    name: <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
        ::brina_proto::brina::Brina,
    >>::Ref<'a>,
    nick: <Option<
        packvec::Utf8Bytes,
    > as ::brina_proto::shape::Shape<::brina_proto::brina::Brina>>::Ref<'a>,
    admin: <bool as ::brina_proto::shape::Shape<::brina_proto::brina::Brina>>::Ref<'a>,
    __brina_meta: ::brina_proto::brina::Meta<'a>,
}
#[allow(deprecated)]
const _: () = {
    #[derive(::core::clone::Clone, ::core::marker::Copy)]
    enum __BrinaPrivateIndex {
        __BrinaField0,
        __BrinaField1,
        __BrinaField2,
        __BrinaField3,
    }
    impl ::core::convert::From<__BrinaPrivateIndex> for ::core::primitive::u32 {
        fn from(__brina_value: __BrinaPrivateIndex) -> Self {
            match __brina_value {
                __BrinaPrivateIndex::__BrinaField0 => 0u32,
                __BrinaPrivateIndex::__BrinaField1 => 1u32,
                __BrinaPrivateIndex::__BrinaField2 => 2u32,
                __BrinaPrivateIndex::__BrinaField3 => 3u32,
            }
        }
    }
    impl ::brina_proto::selector::Place for __BrinaPrivateIndex {
        const PLACES: ::core::primitive::u32 = 4u32;
    }
    impl __BrinaPrivateIndex {
        fn at(__brina_place: ::core::primitive::u32) -> ::core::option::Option<Self> {
            match __brina_place {
                0u32 => ::core::option::Option::Some(Self::__BrinaField0),
                1u32 => ::core::option::Option::Some(Self::__BrinaField1),
                2u32 => ::core::option::Option::Some(Self::__BrinaField2),
                3u32 => ::core::option::Option::Some(Self::__BrinaField3),
                _ => ::core::option::Option::None,
            }
        }
    }
    impl ::brina_proto::shape::Keep<()> for UserRef<'_> {
        fn keep(
            &mut self,
            _: &(),
            _: &mut ::brina_proto::limits::Budget,
        ) -> ::core::result::Result<(), ::brina_proto::error::KeepError> {
            ::core::result::Result::Ok(())
        }
    }
    impl ::brina_proto::shape::OwnedShape for User {
        type Partial = Self;
        type PartialValue = Self;
    }
    impl ::brina_proto::shape::Keep<()> for User {
        fn keep(
            &mut self,
            _: &(),
            _: &mut ::brina_proto::limits::Budget,
        ) -> ::core::result::Result<(), ::brina_proto::error::KeepError> {
            ::core::result::Result::Ok(())
        }
    }
    impl ::brina_proto::shape::Complete<::brina_proto::alloc::Global> for User {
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
    #[allow(dead_code, non_snake_case)]
    impl<'a> UserRef<'a> {
        /// Returns a copy of `id`.
        pub fn id(
            &self,
        ) -> <u32 as ::brina_proto::shape::Shape<::brina_proto::brina::Brina>>::Ref<'a> {
            self.id
        }
        /// Returns `id` by value, consuming `self`.
        pub fn into_id(
            self,
        ) -> <u32 as ::brina_proto::shape::Shape<::brina_proto::brina::Brina>>::Ref<'a>
        where
            <u32 as ::brina_proto::shape::Shape<
                ::brina_proto::brina::Brina,
            >>::Ref<'a>: ::core::marker::Sized,
            Self: ::core::marker::Sized,
        {
            self.id
        }
        /// Returns a copy of `name`.
        pub fn name(
            &self,
        ) -> <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
            ::brina_proto::brina::Brina,
        >>::Ref<'a> {
            self.name
        }
        /// Returns `name` by value, consuming `self`.
        pub fn into_name(
            self,
        ) -> <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
            ::brina_proto::brina::Brina,
        >>::Ref<'a>
        where
            <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
                ::brina_proto::brina::Brina,
            >>::Ref<'a>: ::core::marker::Sized,
            Self: ::core::marker::Sized,
        {
            self.name
        }
        /// Returns a copy of `nick`.
        pub fn nick(
            &self,
        ) -> <Option<
            packvec::Utf8Bytes,
        > as ::brina_proto::shape::Shape<::brina_proto::brina::Brina>>::Ref<'a> {
            self.nick
        }
        /// Returns `nick` by value, consuming `self`.
        pub fn into_nick(
            self,
        ) -> <Option<
            packvec::Utf8Bytes,
        > as ::brina_proto::shape::Shape<::brina_proto::brina::Brina>>::Ref<'a>
        where
            <Option<
                packvec::Utf8Bytes,
            > as ::brina_proto::shape::Shape<
                ::brina_proto::brina::Brina,
            >>::Ref<'a>: ::core::marker::Sized,
            Self: ::core::marker::Sized,
        {
            self.nick
        }
        /// Returns a copy of `admin`.
        pub fn admin(
            &self,
        ) -> <bool as ::brina_proto::shape::Shape<
            ::brina_proto::brina::Brina,
        >>::Ref<'a> {
            self.admin
        }
        /// Returns `admin` by value, consuming `self`.
        pub fn into_admin(
            self,
        ) -> <bool as ::brina_proto::shape::Shape<::brina_proto::brina::Brina>>::Ref<'a>
        where
            <bool as ::brina_proto::shape::Shape<
                ::brina_proto::brina::Brina,
            >>::Ref<'a>: ::core::marker::Sized,
            Self: ::core::marker::Sized,
        {
            self.admin
        }
    }
    impl ::brina_proto::shape::Selectable for UserRef<'_> {
        type Selector = <User as ::brina_proto::shape::Selectable>::Selector;
        type Null = ::brina_proto::shape::Never;
    }
    #[allow(clippy::clone_on_copy)]
    impl ::core::clone::Clone for UserRef<'_> {
        fn clone(&self) -> Self {
            Self {
                id: ::core::clone::Clone::clone(&self.id),
                name: ::core::clone::Clone::clone(&self.name),
                nick: ::core::clone::Clone::clone(&self.nick),
                admin: ::core::clone::Clone::clone(&self.admin),
                __brina_meta: ::core::clone::Clone::clone(&self.__brina_meta),
            }
        }
    }
    impl ::core::fmt::Debug for UserRef<'_> {
        fn fmt(
            &self,
            __brina_f: &mut ::core::fmt::Formatter<'_>,
        ) -> ::core::fmt::Result {
            let mut __brina_d = __brina_f.debug_struct("UserRef");
            __brina_d.field("id", &self.id);
            __brina_d.field("name", &self.name);
            __brina_d.field("nick", &self.nick);
            __brina_d.field("admin", &self.admin);
            __brina_d.finish()
        }
    }
    impl ::brina_proto::shape::IntoOwnedShape<::brina_proto::brina::Brina, User>
    for UserRef<'_> {
        fn to_owned_shape(
            &self,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::brina::Brina,
            >,
        ) -> ::core::result::Result<User, ::brina_proto::error::DecodeError> {
            ::core::result::Result::Ok(User {
                id: ::brina_proto::shape::IntoOwnedShape::to_owned_shape(
                    &self.id,
                    __brina_cx,
                )?,
                name: ::brina_proto::shape::IntoOwnedShape::to_owned_shape(
                    &self.name,
                    __brina_cx,
                )?,
                nick: ::brina_proto::shape::IntoOwnedShape::to_owned_shape(
                    &self.nick,
                    __brina_cx,
                )?,
                admin: ::brina_proto::shape::IntoOwnedShape::to_owned_shape(
                    &self.admin,
                    __brina_cx,
                )?,
            })
        }
    }
    impl User {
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
        pub const __brina_equiv_places: ::core::primitive::u32 = 4u32;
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
                    ::core::convert::Into::<::core::primitive::u32>::into(__brina_field),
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
                && (<::brina_proto::marker::StringMarker as ::brina_proto::marker::Marker>::NULLABLE
                    || Self::__brina_equiv_has(__brina_tags, 2u32))
                && (<::brina_proto::marker::NullMarker<
                    ::brina_proto::marker::StringMarker,
                > as ::brina_proto::marker::Marker>::NULLABLE
                    || Self::__brina_equiv_has(__brina_tags, 3u32))
                && (<::brina_proto::brina::SingleOf<
                    ::core::primitive::bool,
                > as ::brina_proto::marker::Marker>::NULLABLE
                    || Self::__brina_equiv_has(__brina_tags, 4u32))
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
            __brina_sel: &<User as ::brina_proto::shape::Selectable>::Selector,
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
            >(__brina_slot, "User.id", __brina_at, __brina_cx)
        }
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __brina_equiv_tag_name: ::core::primitive::u32 = 2u32;
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __brina_equiv_rank_name: ::core::primitive::u32 = 1u32;
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_write_name<__BrinaP, __BrinaV>(
            __brina_to: &mut __BrinaP,
            __brina_value: &__BrinaV,
            __brina_sel: &<User as ::brina_proto::shape::Selectable>::Selector,
        ) -> ::core::result::Result<(), __BrinaP::Stop>
        where
            __BrinaP: ::brina_proto::brina::Pass,
            __BrinaV: ?::core::marker::Sized
                + ::brina_proto::codec::PartialEncode<
                    ::brina_proto::brina::Brina,
                    ::brina_proto::marker::StringMarker,
                >,
        {
            let _ = __brina_sel;
            __brina_to
                .field::<
                    ::brina_proto::marker::StringMarker,
                    __BrinaV,
                >(
                    &__brina_head_1,
                    ::core::option::Option::Some(__brina_value),
                    ::brina_proto::selector::Want::All,
                )
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_read_name<'__brina_de, __BrinaA, __BrinaV>(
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
                ::brina_proto::marker::StringMarker,
                __BrinaA,
            >,
        {
            __brina_record
                .value::<::brina_proto::marker::StringMarker, __BrinaV>(__brina_slot)
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_finish_name<'__brina_de, __BrinaA, __BrinaV>(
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
                ::brina_proto::marker::StringMarker,
                __BrinaA,
            >,
        {
            ::brina_proto::brina::field::finish_field::<
                ::brina_proto::marker::StringMarker,
                __BrinaV,
                __BrinaA,
            >(__brina_slot, "User.name", __brina_at, __brina_cx)
        }
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __brina_equiv_tag_nick: ::core::primitive::u32 = 3u32;
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __brina_equiv_rank_nick: ::core::primitive::u32 = 2u32;
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_write_nick<__BrinaP, __BrinaV>(
            __brina_to: &mut __BrinaP,
            __brina_value: &__BrinaV,
            __brina_sel: &<User as ::brina_proto::shape::Selectable>::Selector,
        ) -> ::core::result::Result<(), __BrinaP::Stop>
        where
            __BrinaP: ::brina_proto::brina::Pass,
            __BrinaV: ?::core::marker::Sized
                + ::brina_proto::codec::PartialEncode<
                    ::brina_proto::brina::Brina,
                    ::brina_proto::marker::NullMarker<
                        ::brina_proto::marker::StringMarker,
                    >,
                >,
        {
            let _ = __brina_sel;
            __brina_to
                .field::<
                    ::brina_proto::marker::NullMarker<
                        ::brina_proto::marker::StringMarker,
                    >,
                    __BrinaV,
                >(
                    &__brina_head_2,
                    ::core::option::Option::Some(__brina_value),
                    ::brina_proto::selector::Want::All,
                )
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_read_nick<'__brina_de, __BrinaA, __BrinaV>(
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
                ::brina_proto::marker::NullMarker<::brina_proto::marker::StringMarker>,
                __BrinaA,
            >,
        {
            __brina_record
                .value::<
                    ::brina_proto::marker::NullMarker<
                        ::brina_proto::marker::StringMarker,
                    >,
                    __BrinaV,
                >(__brina_slot)
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_finish_nick<'__brina_de, __BrinaA, __BrinaV>(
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
                ::brina_proto::marker::NullMarker<::brina_proto::marker::StringMarker>,
                __BrinaA,
            >,
        {
            ::brina_proto::brina::field::finish_field::<
                ::brina_proto::marker::NullMarker<::brina_proto::marker::StringMarker>,
                __BrinaV,
                __BrinaA,
            >(__brina_slot, "User.nick", __brina_at, __brina_cx)
        }
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __brina_equiv_tag_admin: ::core::primitive::u32 = 4u32;
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __brina_equiv_rank_admin: ::core::primitive::u32 = 3u32;
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_write_admin<__BrinaP, __BrinaV>(
            __brina_to: &mut __BrinaP,
            __brina_value: &__BrinaV,
            __brina_sel: &<User as ::brina_proto::shape::Selectable>::Selector,
        ) -> ::core::result::Result<(), __BrinaP::Stop>
        where
            __BrinaP: ::brina_proto::brina::Pass,
            __BrinaV: ?::core::marker::Sized
                + ::brina_proto::codec::PartialEncode<
                    ::brina_proto::brina::Brina,
                    ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                >,
        {
            let _ = __brina_sel;
            __brina_to
                .field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                    __BrinaV,
                >(
                    &__brina_head_3,
                    ::core::option::Option::Some(__brina_value),
                    ::brina_proto::selector::Want::All,
                )
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_read_admin<'__brina_de, __BrinaA, __BrinaV>(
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
                ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                __BrinaA,
            >,
        {
            __brina_record
                .value::<
                    ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                    __BrinaV,
                >(__brina_slot)
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_finish_admin<'__brina_de, __BrinaA, __BrinaV>(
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
                ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                __BrinaA,
            >,
        {
            ::brina_proto::brina::field::finish_field::<
                ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                __BrinaV,
                __BrinaA,
            >(__brina_slot, "User.admin", __brina_at, __brina_cx)
        }
    }
    #[allow(non_upper_case_globals)]
    const __brina_head_0: ::brina_proto::brina::field::Head = ::brina_proto::brina::field::Head::field::<
        ::brina_proto::brina::SingleOf<::core::primitive::u32>,
    >(1u32);
    #[allow(non_upper_case_globals)]
    const __brina_head_1: ::brina_proto::brina::field::Head = ::brina_proto::brina::field::Head::field::<
        ::brina_proto::marker::StringMarker,
    >(2u32);
    #[allow(non_upper_case_globals)]
    const __brina_head_2: ::brina_proto::brina::field::Head = ::brina_proto::brina::field::Head::field::<
        ::brina_proto::marker::NullMarker<::brina_proto::marker::StringMarker>,
    >(3u32);
    #[allow(non_upper_case_globals)]
    const __brina_head_3: ::brina_proto::brina::field::Head = ::brina_proto::brina::field::Head::field::<
        ::brina_proto::brina::SingleOf<::core::primitive::bool>,
    >(4u32);
    #[inline(always)]
    #[allow(non_upper_case_globals)]
    fn __brina_field_of(
        __brina_key: ::brina_proto::brina::Key,
    ) -> ::core::option::Option<
        (__BrinaPrivateIndex, ::brina_proto::brina::field::Form),
    > {
        const __brina_head_value_0: ::core::primitive::u32 = __brina_head_0.identifier();
        const __brina_head_value_1: ::core::primitive::u32 = __brina_head_1.identifier();
        const __brina_head_value_2: ::core::primitive::u32 = __brina_head_2.identifier();
        const __brina_head_value_3: ::core::primitive::u32 = __brina_head_3.identifier();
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
            __brina_head_value_2 => {
                ::core::option::Option::Some((
                    __BrinaPrivateIndex::__BrinaField2,
                    ::brina_proto::brina::field::Form::Value,
                ))
            }
            __brina_head_value_3 => {
                ::core::option::Option::Some((
                    __BrinaPrivateIndex::__BrinaField3,
                    ::brina_proto::brina::field::Form::Value,
                ))
            }
            _ => {
                ::brina_proto::brina::field::null_element(
                    __brina_key,
                    <User as ::brina_proto::shape::Message>::TAGS,
                    __BrinaPrivateIndex::at,
                )
            }
        }
    }
    impl ::brina_proto::brina::Whole for User {
        type Selector = ();
    }
    impl ::brina_proto::brina::WriteFields<()> for User {
        fn write_fields<__BrinaP: ::brina_proto::brina::Pass>(
            &self,
            __brina_sel: &(),
            __brina_to: &mut __BrinaP,
        ) -> ::core::result::Result<(), __BrinaP::Stop> {
            let Self {
                id: __brina_slot_0,
                name: __brina_slot_1,
                nick: __brina_slot_2,
                admin: __brina_slot_3,
            } = self;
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
                    ::brina_proto::marker::StringMarker,
                    _,
                >(
                    &__brina_head_1,
                    ::core::option::Option::Some(__brina_slot_1),
                    ::brina_proto::selector::Want::All,
                )?;
            __brina_to
                .field::<
                    ::brina_proto::marker::NullMarker<
                        ::brina_proto::marker::StringMarker,
                    >,
                    _,
                >(
                    &__brina_head_2,
                    ::core::option::Option::Some(__brina_slot_2),
                    ::brina_proto::selector::Want::All,
                )?;
            __brina_to
                .field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                    _,
                >(
                    &__brina_head_3,
                    ::core::option::Option::Some(__brina_slot_3),
                    ::brina_proto::selector::Want::All,
                )?;
            ::core::result::Result::Ok(())
        }
    }
    #[allow(clippy::redundant_closure)]
    fn __brina_read(
        __brina_old: ::core::option::Option<User>,
        __brina_r: &mut ::brina_proto::brina::Reader<'_>,
        __brina_cx: &mut ::brina_proto::context::DecodeCx<
            '_,
            ::brina_proto::brina::Brina,
        >,
    ) -> ::core::result::Result<User, ::brina_proto::error::DecodeError> {
        let __brina_at = __brina_r.offset();
        let mut __brina_slot_0 = ::core::option::Option::None;
        let mut __brina_slot_1 = ::core::option::Option::None;
        let mut __brina_slot_2 = ::core::option::Option::None;
        let mut __brina_slot_3 = ::core::option::Option::None;
        if let ::core::option::Option::Some(
            User {
                id: __brina_old_0,
                name: __brina_old_1,
                nick: __brina_old_2,
                admin: __brina_old_3,
            },
        ) = __brina_old {
            __brina_slot_0 = ::core::option::Option::Some(__brina_old_0);
            __brina_slot_1 = ::core::option::Option::Some(__brina_old_1);
            __brina_slot_2 = ::core::option::Option::Some(__brina_old_2);
            __brina_slot_3 = ::core::option::Option::Some(__brina_old_3);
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
                            ::brina_proto::marker::StringMarker,
                            _,
                        >(&mut __brina_slot_1)
                }
                __BrinaPrivateIndex::__BrinaField2 => {
                    __brina_record
                        .value::<
                            ::brina_proto::marker::NullMarker<
                                ::brina_proto::marker::StringMarker,
                            >,
                            _,
                        >(&mut __brina_slot_2)
                }
                __BrinaPrivateIndex::__BrinaField3 => {
                    __brina_record
                        .value::<
                            ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                            _,
                        >(&mut __brina_slot_3)
                }
            },
        )?;
        ::core::result::Result::Ok(User {
            id: ::brina_proto::brina::field::finish_field::<
                ::brina_proto::brina::SingleOf<::core::primitive::u32>,
                _,
                _,
            >(__brina_slot_0, "User.id", __brina_at, __brina_cx)?,
            name: ::brina_proto::brina::field::finish_field::<
                ::brina_proto::marker::StringMarker,
                _,
                _,
            >(__brina_slot_1, "User.name", __brina_at, __brina_cx)?,
            nick: ::brina_proto::brina::field::finish_field::<
                ::brina_proto::marker::NullMarker<::brina_proto::marker::StringMarker>,
                _,
                _,
            >(__brina_slot_2, "User.nick", __brina_at, __brina_cx)?,
            admin: ::brina_proto::brina::field::finish_field::<
                ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                _,
                _,
            >(__brina_slot_3, "User.admin", __brina_at, __brina_cx)?,
        })
    }
    impl<'__brina_de> ::brina_proto::brina::DecodeBody<'__brina_de> for User {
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
    impl ::brina_proto::brina::Whole for UserRef<'_> {
        type Selector = ();
    }
    impl ::brina_proto::brina::WriteFields<()> for UserRef<'_> {
        fn write_fields<__BrinaP: ::brina_proto::brina::Pass>(
            &self,
            __brina_sel: &(),
            __brina_to: &mut __BrinaP,
        ) -> ::core::result::Result<(), __BrinaP::Stop> {
            let Self {
                id: __brina_slot_0,
                name: __brina_slot_1,
                nick: __brina_slot_2,
                admin: __brina_slot_3,
                __brina_meta: _,
            } = self;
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
                    ::brina_proto::marker::StringMarker,
                    _,
                >(
                    &__brina_head_1,
                    ::core::option::Option::Some(__brina_slot_1),
                    ::brina_proto::selector::Want::All,
                )?;
            __brina_to
                .field::<
                    ::brina_proto::marker::NullMarker<
                        ::brina_proto::marker::StringMarker,
                    >,
                    _,
                >(
                    &__brina_head_2,
                    ::core::option::Option::Some(__brina_slot_2),
                    ::brina_proto::selector::Want::All,
                )?;
            __brina_to
                .field::<
                    ::brina_proto::brina::SingleOf<::core::primitive::bool>,
                    _,
                >(
                    &__brina_head_3,
                    ::core::option::Option::Some(__brina_slot_3),
                    ::brina_proto::selector::Want::All,
                )?;
            ::core::result::Result::Ok(())
        }
    }
    impl<'__brina_de> ::brina_proto::brina::DecodeBody<'__brina_de>
    for UserRef<'__brina_de> {
        const SINGLE_BODY: ::core::primitive::bool = true;
        #[allow(clippy::redundant_closure)]
        fn decode_body(
            __brina_r: &mut ::brina_proto::brina::Reader<'__brina_de>,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::brina::Brina,
            >,
        ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
            let __brina_at = __brina_r.offset();
            let mut __brina_slot_0 = ::core::option::Option::None;
            let mut __brina_slot_1 = ::core::option::Option::None;
            let mut __brina_slot_2 = ::core::option::Option::None;
            let mut __brina_slot_3 = ::core::option::Option::None;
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
                        __brina_record.value_ref::<u32>(&mut __brina_slot_0)
                    }
                    __BrinaPrivateIndex::__BrinaField1 => {
                        __brina_record
                            .value_ref::<packvec::Utf8Bytes>(&mut __brina_slot_1)
                    }
                    __BrinaPrivateIndex::__BrinaField2 => {
                        __brina_record
                            .value_ref::<Option<packvec::Utf8Bytes>>(&mut __brina_slot_2)
                    }
                    __BrinaPrivateIndex::__BrinaField3 => {
                        __brina_record.value_ref::<bool>(&mut __brina_slot_3)
                    }
                },
            )?;
            ::core::result::Result::Ok(Self {
                id: ::brina_proto::brina::field::finish_field_ref::<
                    u32,
                    _,
                >(__brina_slot_0, "User.id", __brina_at, __brina_cx)?,
                name: ::brina_proto::brina::field::finish_field_ref::<
                    packvec::Utf8Bytes,
                    _,
                >(__brina_slot_1, "User.name", __brina_at, __brina_cx)?,
                nick: ::brina_proto::brina::field::finish_field_ref::<
                    Option<packvec::Utf8Bytes>,
                    _,
                >(__brina_slot_2, "User.nick", __brina_at, __brina_cx)?,
                admin: ::brina_proto::brina::field::finish_field_ref::<
                    bool,
                    _,
                >(__brina_slot_3, "User.admin", __brina_at, __brina_cx)?,
                __brina_meta: ::brina_proto::brina::Meta::new(),
            })
        }
    }
    impl<'__brina_de> ::brina_proto::brina::PartialDecodeBody<'__brina_de, ()> for User {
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
    impl<'__brina_de> ::brina_proto::brina::PartialDecodeBody<'__brina_de, ()>
    for UserRef<'__brina_de> {
        const SINGLE_BODY: ::core::primitive::bool = true;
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
    }
    ::brina_proto::brina_codec! {
        message[] User; shape[] '__brina_a User = User, UserRef < '__brina_a >, UserRef <
        '__brina_a >; read['__brina_a] '__brina_a User as User; read_part['__brina_a]
        '__brina_a User as User; write['__brina_a] UserRef < '__brina_a > as User;
        read['__brina_a] '__brina_a UserRef < '__brina_a > as User; read_part['__brina_a]
        '__brina_a UserRef < '__brina_a > as User;
    }
};
