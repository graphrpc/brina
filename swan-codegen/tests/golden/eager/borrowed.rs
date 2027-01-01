#[allow(deprecated)]
const _: () = {
    impl ::swan_proto::shape::Selectable for User {
        type Selector = ();
        type Null = ::swan_proto::shape::Never;
    }
    impl ::swan_proto::shape::Message for User {
        type Index = ::core::primitive::u32;
        const NAME: &'static ::core::primitive::str = "User";
        const TAGS: &'static [::core::primitive::u32] = ::swan_proto::shape::ascending(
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
    id: <u32 as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::Ref<'a>,
    name: <packvec::Utf8Bytes as ::swan_proto::shape::Shape<
        ::swan_proto::sheer::Sheer,
    >>::Ref<'a>,
    nick: <Option<
        packvec::Utf8Bytes,
    > as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::Ref<'a>,
    admin: <bool as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::Ref<'a>,
    __swan_meta: ::swan_proto::sheer::Meta<'a>,
}
#[allow(deprecated)]
const _: () = {
    #[derive(::core::clone::Clone, ::core::marker::Copy)]
    enum __SwanPrivateIndex {
        __SwanField0,
        __SwanField1,
        __SwanField2,
        __SwanField3,
    }
    impl ::core::convert::From<__SwanPrivateIndex> for ::core::primitive::u32 {
        fn from(__swan_value: __SwanPrivateIndex) -> Self {
            match __swan_value {
                __SwanPrivateIndex::__SwanField0 => 0u32,
                __SwanPrivateIndex::__SwanField1 => 1u32,
                __SwanPrivateIndex::__SwanField2 => 2u32,
                __SwanPrivateIndex::__SwanField3 => 3u32,
            }
        }
    }
    impl ::swan_proto::selector::Place for __SwanPrivateIndex {
        const PLACES: ::core::primitive::u32 = 4u32;
    }
    impl __SwanPrivateIndex {
        fn at(__swan_place: ::core::primitive::u32) -> ::core::option::Option<Self> {
            match __swan_place {
                0u32 => ::core::option::Option::Some(Self::__SwanField0),
                1u32 => ::core::option::Option::Some(Self::__SwanField1),
                2u32 => ::core::option::Option::Some(Self::__SwanField2),
                3u32 => ::core::option::Option::Some(Self::__SwanField3),
                _ => ::core::option::Option::None,
            }
        }
    }
    impl ::swan_proto::shape::Keep<()> for UserRef<'_> {
        fn keep(
            &mut self,
            _: &(),
            _: &mut ::swan_proto::limits::Budget,
        ) -> ::core::result::Result<(), ::swan_proto::error::KeepError> {
            ::core::result::Result::Ok(())
        }
    }
    impl ::swan_proto::shape::OwnedShape for User {
        type Partial = Self;
        type PartialValue = Self;
    }
    impl ::swan_proto::shape::Keep<()> for User {
        fn keep(
            &mut self,
            _: &(),
            _: &mut ::swan_proto::limits::Budget,
        ) -> ::core::result::Result<(), ::swan_proto::error::KeepError> {
            ::core::result::Result::Ok(())
        }
    }
    impl ::swan_proto::shape::Complete<::swan_proto::alloc::Global> for User {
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
    #[allow(dead_code, non_snake_case)]
    impl<'a> UserRef<'a> {
        /// Returns a copy of `id`.
        pub fn id(
            &self,
        ) -> <u32 as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::Ref<'a> {
            self.id
        }
        /// Returns `id` by value, consuming `self`.
        pub fn into_id(
            self,
        ) -> <u32 as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::Ref<'a>
        where
            <u32 as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
            >>::Ref<'a>: ::core::marker::Sized,
            Self: ::core::marker::Sized,
        {
            self.id
        }
        /// Returns a copy of `name`.
        pub fn name(
            &self,
        ) -> <packvec::Utf8Bytes as ::swan_proto::shape::Shape<
            ::swan_proto::sheer::Sheer,
        >>::Ref<'a> {
            self.name
        }
        /// Returns `name` by value, consuming `self`.
        pub fn into_name(
            self,
        ) -> <packvec::Utf8Bytes as ::swan_proto::shape::Shape<
            ::swan_proto::sheer::Sheer,
        >>::Ref<'a>
        where
            <packvec::Utf8Bytes as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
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
        > as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::Ref<'a> {
            self.nick
        }
        /// Returns `nick` by value, consuming `self`.
        pub fn into_nick(
            self,
        ) -> <Option<
            packvec::Utf8Bytes,
        > as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::Ref<'a>
        where
            <Option<
                packvec::Utf8Bytes,
            > as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
            >>::Ref<'a>: ::core::marker::Sized,
            Self: ::core::marker::Sized,
        {
            self.nick
        }
        /// Returns a copy of `admin`.
        pub fn admin(
            &self,
        ) -> <bool as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::Ref<'a> {
            self.admin
        }
        /// Returns `admin` by value, consuming `self`.
        pub fn into_admin(
            self,
        ) -> <bool as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::Ref<'a>
        where
            <bool as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
            >>::Ref<'a>: ::core::marker::Sized,
            Self: ::core::marker::Sized,
        {
            self.admin
        }
    }
    impl ::swan_proto::shape::Selectable for UserRef<'_> {
        type Selector = <User as ::swan_proto::shape::Selectable>::Selector;
        type Null = ::swan_proto::shape::Never;
    }
    #[allow(clippy::clone_on_copy)]
    impl ::core::clone::Clone for UserRef<'_> {
        fn clone(&self) -> Self {
            Self {
                id: ::core::clone::Clone::clone(&self.id),
                name: ::core::clone::Clone::clone(&self.name),
                nick: ::core::clone::Clone::clone(&self.nick),
                admin: ::core::clone::Clone::clone(&self.admin),
                __swan_meta: ::core::clone::Clone::clone(&self.__swan_meta),
            }
        }
    }
    impl ::core::fmt::Debug for UserRef<'_> {
        fn fmt(&self, __swan_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut __swan_d = __swan_f.debug_struct("UserRef");
            __swan_d.field("id", &self.id);
            __swan_d.field("name", &self.name);
            __swan_d.field("nick", &self.nick);
            __swan_d.field("admin", &self.admin);
            __swan_d.finish()
        }
    }
    impl ::swan_proto::shape::IntoOwnedShape<::swan_proto::sheer::Sheer, User>
    for UserRef<'_> {
        fn to_owned_shape(
            &self,
            __swan_cx: &mut ::swan_proto::context::DecodeCx<
                '_,
                ::swan_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<User, ::swan_proto::error::DecodeError> {
            ::core::result::Result::Ok(User {
                id: ::swan_proto::shape::IntoOwnedShape::to_owned_shape(
                    &self.id,
                    __swan_cx,
                )?,
                name: ::swan_proto::shape::IntoOwnedShape::to_owned_shape(
                    &self.name,
                    __swan_cx,
                )?,
                nick: ::swan_proto::shape::IntoOwnedShape::to_owned_shape(
                    &self.nick,
                    __swan_cx,
                )?,
                admin: ::swan_proto::shape::IntoOwnedShape::to_owned_shape(
                    &self.admin,
                    __swan_cx,
                )?,
            })
        }
    }
    impl User {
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
        pub const __swan_equiv_places: ::core::primitive::u32 = 4u32;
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
                    ::core::convert::Into::<::core::primitive::u32>::into(__swan_field),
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
                && (<::swan_proto::marker::StringMarker as ::swan_proto::marker::Marker>::NULLABLE
                    || Self::__swan_equiv_has(__swan_tags, 2u32))
                && (<::swan_proto::marker::NullMarker<
                    ::swan_proto::marker::StringMarker,
                > as ::swan_proto::marker::Marker>::NULLABLE
                    || Self::__swan_equiv_has(__swan_tags, 3u32))
                && (<::swan_proto::sheer::SingleOf<
                    ::core::primitive::bool,
                > as ::swan_proto::marker::Marker>::NULLABLE
                    || Self::__swan_equiv_has(__swan_tags, 4u32))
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
            __swan_sel: &<User as ::swan_proto::shape::Selectable>::Selector,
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
            >(__swan_slot, "User.id", __swan_at, __swan_cx)
        }
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __swan_equiv_tag_name: ::core::primitive::u32 = 2u32;
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __swan_equiv_rank_name: ::core::primitive::u32 = 1u32;
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __swan_equiv_write_name<__SwanP, __SwanV>(
            __swan_to: &mut __SwanP,
            __swan_value: &__SwanV,
            __swan_sel: &<User as ::swan_proto::shape::Selectable>::Selector,
        ) -> ::core::result::Result<(), __SwanP::Stop>
        where
            __SwanP: ::swan_proto::sheer::Pass,
            __SwanV: ?::core::marker::Sized
                + ::swan_proto::codec::PartialEncode<
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::marker::StringMarker,
                >,
        {
            let _ = __swan_sel;
            __swan_to
                .field::<
                    ::swan_proto::marker::StringMarker,
                    __SwanV,
                >(
                    &__swan_head_1,
                    ::core::option::Option::Some(__swan_value),
                    ::swan_proto::selector::Want::All,
                )
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __swan_equiv_read_name<'__swan_de, __SwanA, __SwanV>(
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
                ::swan_proto::marker::StringMarker,
                __SwanA,
            >,
        {
            __swan_record
                .value::<::swan_proto::marker::StringMarker, __SwanV>(__swan_slot)
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __swan_equiv_finish_name<'__swan_de, __SwanA, __SwanV>(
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
                ::swan_proto::marker::StringMarker,
                __SwanA,
            >,
        {
            ::swan_proto::sheer::field::finish_field::<
                ::swan_proto::marker::StringMarker,
                __SwanV,
                __SwanA,
            >(__swan_slot, "User.name", __swan_at, __swan_cx)
        }
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __swan_equiv_tag_nick: ::core::primitive::u32 = 3u32;
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __swan_equiv_rank_nick: ::core::primitive::u32 = 2u32;
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __swan_equiv_write_nick<__SwanP, __SwanV>(
            __swan_to: &mut __SwanP,
            __swan_value: &__SwanV,
            __swan_sel: &<User as ::swan_proto::shape::Selectable>::Selector,
        ) -> ::core::result::Result<(), __SwanP::Stop>
        where
            __SwanP: ::swan_proto::sheer::Pass,
            __SwanV: ?::core::marker::Sized
                + ::swan_proto::codec::PartialEncode<
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                >,
        {
            let _ = __swan_sel;
            __swan_to
                .field::<
                    ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                    __SwanV,
                >(
                    &__swan_head_2,
                    ::core::option::Option::Some(__swan_value),
                    ::swan_proto::selector::Want::All,
                )
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __swan_equiv_read_nick<'__swan_de, __SwanA, __SwanV>(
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
                ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                __SwanA,
            >,
        {
            __swan_record
                .value::<
                    ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                    __SwanV,
                >(__swan_slot)
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __swan_equiv_finish_nick<'__swan_de, __SwanA, __SwanV>(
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
                ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                __SwanA,
            >,
        {
            ::swan_proto::sheer::field::finish_field::<
                ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                __SwanV,
                __SwanA,
            >(__swan_slot, "User.nick", __swan_at, __swan_cx)
        }
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __swan_equiv_tag_admin: ::core::primitive::u32 = 4u32;
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub const __swan_equiv_rank_admin: ::core::primitive::u32 = 3u32;
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __swan_equiv_write_admin<__SwanP, __SwanV>(
            __swan_to: &mut __SwanP,
            __swan_value: &__SwanV,
            __swan_sel: &<User as ::swan_proto::shape::Selectable>::Selector,
        ) -> ::core::result::Result<(), __SwanP::Stop>
        where
            __SwanP: ::swan_proto::sheer::Pass,
            __SwanV: ?::core::marker::Sized
                + ::swan_proto::codec::PartialEncode<
                    ::swan_proto::sheer::Sheer,
                    ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                >,
        {
            let _ = __swan_sel;
            __swan_to
                .field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                    __SwanV,
                >(
                    &__swan_head_3,
                    ::core::option::Option::Some(__swan_value),
                    ::swan_proto::selector::Want::All,
                )
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __swan_equiv_read_admin<'__swan_de, __SwanA, __SwanV>(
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
                ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                __SwanA,
            >,
        {
            __swan_record
                .value::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                    __SwanV,
                >(__swan_slot)
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __swan_equiv_finish_admin<'__swan_de, __SwanA, __SwanV>(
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
                ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                __SwanA,
            >,
        {
            ::swan_proto::sheer::field::finish_field::<
                ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                __SwanV,
                __SwanA,
            >(__swan_slot, "User.admin", __swan_at, __swan_cx)
        }
    }
    #[allow(non_upper_case_globals)]
    const __swan_head_0: ::swan_proto::sheer::field::Head = ::swan_proto::sheer::field::Head::field::<
        ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
    >(1u32);
    #[allow(non_upper_case_globals)]
    const __swan_head_1: ::swan_proto::sheer::field::Head = ::swan_proto::sheer::field::Head::field::<
        ::swan_proto::marker::StringMarker,
    >(2u32);
    #[allow(non_upper_case_globals)]
    const __swan_head_2: ::swan_proto::sheer::field::Head = ::swan_proto::sheer::field::Head::field::<
        ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
    >(3u32);
    #[allow(non_upper_case_globals)]
    const __swan_head_3: ::swan_proto::sheer::field::Head = ::swan_proto::sheer::field::Head::field::<
        ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
    >(4u32);
    #[inline(always)]
    #[allow(non_upper_case_globals)]
    fn __swan_field_of(
        __swan_key: ::swan_proto::sheer::Key,
    ) -> ::core::option::Option<(__SwanPrivateIndex, ::swan_proto::sheer::field::Form)> {
        const __swan_head_value_0: ::core::primitive::u32 = __swan_head_0.identifier();
        const __swan_head_value_1: ::core::primitive::u32 = __swan_head_1.identifier();
        const __swan_head_value_2: ::core::primitive::u32 = __swan_head_2.identifier();
        const __swan_head_value_3: ::core::primitive::u32 = __swan_head_3.identifier();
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
            __swan_head_value_2 => {
                ::core::option::Option::Some((
                    __SwanPrivateIndex::__SwanField2,
                    ::swan_proto::sheer::field::Form::Value,
                ))
            }
            __swan_head_value_3 => {
                ::core::option::Option::Some((
                    __SwanPrivateIndex::__SwanField3,
                    ::swan_proto::sheer::field::Form::Value,
                ))
            }
            _ => {
                ::swan_proto::sheer::field::null_element(
                    __swan_key,
                    <User as ::swan_proto::shape::Message>::TAGS,
                    __SwanPrivateIndex::at,
                )
            }
        }
    }
    impl ::swan_proto::sheer::Whole for User {
        type Selector = ();
    }
    impl ::swan_proto::sheer::WriteFields<()> for User {
        fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
            &self,
            __swan_sel: &(),
            __swan_to: &mut __SwanP,
        ) -> ::core::result::Result<(), __SwanP::Stop> {
            let Self {
                id: __swan_slot_0,
                name: __swan_slot_1,
                nick: __swan_slot_2,
                admin: __swan_slot_3,
            } = self;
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
                    ::swan_proto::marker::StringMarker,
                    _,
                >(
                    &__swan_head_1,
                    ::core::option::Option::Some(__swan_slot_1),
                    ::swan_proto::selector::Want::All,
                )?;
            __swan_to
                .field::<
                    ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                    _,
                >(
                    &__swan_head_2,
                    ::core::option::Option::Some(__swan_slot_2),
                    ::swan_proto::selector::Want::All,
                )?;
            __swan_to
                .field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(
                    &__swan_head_3,
                    ::core::option::Option::Some(__swan_slot_3),
                    ::swan_proto::selector::Want::All,
                )?;
            ::core::result::Result::Ok(())
        }
    }
    #[allow(clippy::redundant_closure)]
    fn __swan_read(
        __swan_old: ::core::option::Option<User>,
        __swan_r: &mut ::swan_proto::sheer::Reader<'_>,
        __swan_cx: &mut ::swan_proto::context::DecodeCx<'_, ::swan_proto::sheer::Sheer>,
    ) -> ::core::result::Result<User, ::swan_proto::error::DecodeError> {
        let __swan_at = __swan_r.offset();
        let mut __swan_slot_0 = ::core::option::Option::None;
        let mut __swan_slot_1 = ::core::option::Option::None;
        let mut __swan_slot_2 = ::core::option::Option::None;
        let mut __swan_slot_3 = ::core::option::Option::None;
        if let ::core::option::Option::Some(
            User {
                id: __swan_old_0,
                name: __swan_old_1,
                nick: __swan_old_2,
                admin: __swan_old_3,
            },
        ) = __swan_old {
            __swan_slot_0 = ::core::option::Option::Some(__swan_old_0);
            __swan_slot_1 = ::core::option::Option::Some(__swan_old_1);
            __swan_slot_2 = ::core::option::Option::Some(__swan_old_2);
            __swan_slot_3 = ::core::option::Option::Some(__swan_old_3);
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
                            ::swan_proto::marker::StringMarker,
                            _,
                        >(&mut __swan_slot_1)
                }
                __SwanPrivateIndex::__SwanField2 => {
                    __swan_record
                        .value::<
                            ::swan_proto::marker::NullMarker<
                                ::swan_proto::marker::StringMarker,
                            >,
                            _,
                        >(&mut __swan_slot_2)
                }
                __SwanPrivateIndex::__SwanField3 => {
                    __swan_record
                        .value::<
                            ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                            _,
                        >(&mut __swan_slot_3)
                }
            },
        )?;
        ::core::result::Result::Ok(User {
            id: ::swan_proto::sheer::field::finish_field::<
                ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                _,
                _,
            >(__swan_slot_0, "User.id", __swan_at, __swan_cx)?,
            name: ::swan_proto::sheer::field::finish_field::<
                ::swan_proto::marker::StringMarker,
                _,
                _,
            >(__swan_slot_1, "User.name", __swan_at, __swan_cx)?,
            nick: ::swan_proto::sheer::field::finish_field::<
                ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                _,
                _,
            >(__swan_slot_2, "User.nick", __swan_at, __swan_cx)?,
            admin: ::swan_proto::sheer::field::finish_field::<
                ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                _,
                _,
            >(__swan_slot_3, "User.admin", __swan_at, __swan_cx)?,
        })
    }
    impl<'__swan_de> ::swan_proto::sheer::DecodeBody<'__swan_de> for User {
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
    impl ::swan_proto::sheer::Whole for UserRef<'_> {
        type Selector = ();
    }
    impl ::swan_proto::sheer::WriteFields<()> for UserRef<'_> {
        fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
            &self,
            __swan_sel: &(),
            __swan_to: &mut __SwanP,
        ) -> ::core::result::Result<(), __SwanP::Stop> {
            let Self {
                id: __swan_slot_0,
                name: __swan_slot_1,
                nick: __swan_slot_2,
                admin: __swan_slot_3,
                __swan_meta: _,
            } = self;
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
                    ::swan_proto::marker::StringMarker,
                    _,
                >(
                    &__swan_head_1,
                    ::core::option::Option::Some(__swan_slot_1),
                    ::swan_proto::selector::Want::All,
                )?;
            __swan_to
                .field::<
                    ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                    _,
                >(
                    &__swan_head_2,
                    ::core::option::Option::Some(__swan_slot_2),
                    ::swan_proto::selector::Want::All,
                )?;
            __swan_to
                .field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(
                    &__swan_head_3,
                    ::core::option::Option::Some(__swan_slot_3),
                    ::swan_proto::selector::Want::All,
                )?;
            ::core::result::Result::Ok(())
        }
    }
    impl<'__swan_de> ::swan_proto::sheer::DecodeBody<'__swan_de>
    for UserRef<'__swan_de> {
        const SINGLE_BODY: ::core::primitive::bool = true;
        #[allow(clippy::redundant_closure)]
        fn decode_body(
            __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
            __swan_cx: &mut ::swan_proto::context::DecodeCx<
                '_,
                ::swan_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
            let __swan_at = __swan_r.offset();
            let mut __swan_slot_0 = ::core::option::Option::None;
            let mut __swan_slot_1 = ::core::option::Option::None;
            let mut __swan_slot_2 = ::core::option::Option::None;
            let mut __swan_slot_3 = ::core::option::Option::None;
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
                        __swan_record.value_ref::<u32>(&mut __swan_slot_0)
                    }
                    __SwanPrivateIndex::__SwanField1 => {
                        __swan_record.value_ref::<packvec::Utf8Bytes>(&mut __swan_slot_1)
                    }
                    __SwanPrivateIndex::__SwanField2 => {
                        __swan_record
                            .value_ref::<Option<packvec::Utf8Bytes>>(&mut __swan_slot_2)
                    }
                    __SwanPrivateIndex::__SwanField3 => {
                        __swan_record.value_ref::<bool>(&mut __swan_slot_3)
                    }
                },
            )?;
            ::core::result::Result::Ok(Self {
                id: ::swan_proto::sheer::field::finish_field_ref::<
                    u32,
                    _,
                >(__swan_slot_0, "User.id", __swan_at, __swan_cx)?,
                name: ::swan_proto::sheer::field::finish_field_ref::<
                    packvec::Utf8Bytes,
                    _,
                >(__swan_slot_1, "User.name", __swan_at, __swan_cx)?,
                nick: ::swan_proto::sheer::field::finish_field_ref::<
                    Option<packvec::Utf8Bytes>,
                    _,
                >(__swan_slot_2, "User.nick", __swan_at, __swan_cx)?,
                admin: ::swan_proto::sheer::field::finish_field_ref::<
                    bool,
                    _,
                >(__swan_slot_3, "User.admin", __swan_at, __swan_cx)?,
                __swan_meta: ::swan_proto::sheer::Meta::new(),
            })
        }
    }
    impl<'__swan_de> ::swan_proto::sheer::PartialDecodeBody<'__swan_de, ()> for User {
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
    impl<'__swan_de> ::swan_proto::sheer::PartialDecodeBody<'__swan_de, ()>
    for UserRef<'__swan_de> {
        const SINGLE_BODY: ::core::primitive::bool = true;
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
    }
    ::swan_proto::sheer_codec! {
        message[] User; shape[] '__swan_a User = User, UserRef < '__swan_a >, UserRef <
        '__swan_a >; read['__swan_a] '__swan_a User as User; read_part['__swan_a]
        '__swan_a User as User; write['__swan_a] UserRef < '__swan_a > as User;
        read['__swan_a] '__swan_a UserRef < '__swan_a > as User; read_part['__swan_a]
        '__swan_a UserRef < '__swan_a > as User;
    }
};
