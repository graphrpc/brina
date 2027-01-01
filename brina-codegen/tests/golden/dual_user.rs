::brina_proto::message_selector! {
    #[doc = " Field selector for `User`."] #[allow(non_camel_case_types)] tagged
    UserSelector[] UserIndex 1 { id want_id set_id : < u32 as
    ::brina_proto::shape::Selectable > ::Selector = Id 0, name want_name set_name : <
    packvec::Utf8Bytes as ::brina_proto::shape::Selectable > ::Selector = Name 1, nick
    want_nick set_nick : < Option < packvec::Utf8Bytes > as
    ::brina_proto::shape::Selectable > ::Selector = Nick 2, admin want_admin set_admin :
    < bool as ::brina_proto::shape::Selectable > ::Selector = Admin 3, }
}
#[allow(deprecated)]
const _: () = {
    impl ::brina_proto::shape::Selectable for User {
        type Selector = UserSelector;
        type Null = ::brina_proto::shape::Never;
    }
    impl ::brina_proto::shape::Message for User {
        type Index = UserIndex;
        const NAME: &'static ::core::primitive::str = "User";
        const TAGS: &'static [::core::primitive::u32] = ::brina_proto::shape::ascending(
            &[1u32, 2u32, 3u32, 4u32],
        );
        fn selects(
            __brina_selector: &Self::Selector,
            __brina_field: UserIndex,
        ) -> ::core::primitive::bool {
            __brina_selector.contains(__brina_field)
        }
    }
};
/// Partial form of `User`.
#[allow(non_camel_case_types, non_snake_case, deprecated)]
#[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::cmp::PartialEq)]
struct PartialUser {
    /// Field `id`.
    id: ::core::option::Option<<u32 as ::brina_proto::shape::OwnedShape>::PartialValue>,
    /// Field `name`.
    name: ::core::option::Option<
        <packvec::Utf8Bytes as ::brina_proto::shape::OwnedShape>::PartialValue,
    >,
    /// Field `nick`.
    nick: ::core::option::Option<
        <Option<packvec::Utf8Bytes> as ::brina_proto::shape::OwnedShape>::PartialValue,
    >,
    /// Field `admin`.
    admin: ::core::option::Option<
        <bool as ::brina_proto::shape::OwnedShape>::PartialValue,
    >,
}
/// Borrowed form of `User`.
#[allow(non_camel_case_types, non_snake_case, deprecated)]
struct UserRef<'a> {
    id: <u32 as ::brina_proto::shape::Shape<::brina_proto::sheer::Sheer>>::Ref<'a>,
    name: <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
        ::brina_proto::sheer::Sheer,
    >>::Ref<'a>,
    nick: <Option<
        packvec::Utf8Bytes,
    > as ::brina_proto::shape::Shape<::brina_proto::sheer::Sheer>>::Ref<'a>,
    admin: <bool as ::brina_proto::shape::Shape<::brina_proto::sheer::Sheer>>::Ref<'a>,
    __brina_meta: ::brina_proto::sheer::Meta<'a>,
}
/// Partial borrowed form of `User`.
#[allow(non_camel_case_types, non_snake_case, deprecated)]
struct PartialUserRef<'a> {
    id: ::core::option::Option<
        <u32 as ::brina_proto::shape::Shape<
            ::brina_proto::sheer::Sheer,
        >>::PartialRefValue<'a>,
    >,
    name: ::core::option::Option<
        <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
            ::brina_proto::sheer::Sheer,
        >>::PartialRefValue<'a>,
    >,
    nick: ::core::option::Option<
        <Option<
            packvec::Utf8Bytes,
        > as ::brina_proto::shape::Shape<
            ::brina_proto::sheer::Sheer,
        >>::PartialRefValue<'a>,
    >,
    admin: ::core::option::Option<
        <bool as ::brina_proto::shape::Shape<
            ::brina_proto::sheer::Sheer,
        >>::PartialRefValue<'a>,
    >,
    __brina_meta: ::brina_proto::sheer::Meta<'a>,
}
/// Asynchronous selector filter builder for `User`.
#[must_use]
#[allow(dead_code, non_camel_case_types)]
struct UserRetain<__BrinaP = ::brina_proto::sheer::fetch::Nil> {
    selector: UserSelector,
    pending: __BrinaP,
}
#[allow(deprecated)]
const _: () = {
    impl ::brina_proto::shape::OwnedShape for User {
        type Partial = PartialUser;
        type PartialValue = PartialUser;
    }
    impl ::brina_proto::shape::Complete<::brina_proto::alloc::Global> for User {
        fn into_partial(
            self,
            __brina_budget: &mut ::brina_proto::limits::Budget<
                ::brina_proto::alloc::Global,
            >,
        ) -> ::core::result::Result<PartialUser, ::brina_proto::error::CompleteError> {
            ::core::result::Result::Ok(PartialUser {
                id: ::brina_proto::shape::Complete::into_partial_value(
                    self.id,
                    __brina_budget,
                )?,
                name: ::brina_proto::shape::Complete::into_partial_value(
                    self.name,
                    __brina_budget,
                )?,
                nick: ::brina_proto::shape::Complete::into_partial_value(
                    self.nick,
                    __brina_budget,
                )?,
                admin: ::brina_proto::shape::Complete::into_partial_value(
                    self.admin,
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
            ::core::option::Option<PartialUser>,
            ::brina_proto::error::CompleteError,
        > {
            ::brina_proto::shape::Complete::into_partial(self, __brina_budget)
                .map(::core::option::Option::Some)
        }
        fn complete(
            __brina_partial: PartialUser,
            __brina_budget: &mut ::brina_proto::limits::Budget<
                ::brina_proto::alloc::Global,
            >,
        ) -> ::core::result::Result<Self, ::brina_proto::error::CompleteError> {
            ::core::result::Result::Ok(Self {
                id: ::brina_proto::narrow::complete_field::<
                    u32,
                    _,
                >(__brina_partial.id, "User.id", __brina_budget)?,
                name: ::brina_proto::narrow::complete_field::<
                    packvec::Utf8Bytes,
                    _,
                >(__brina_partial.name, "User.name", __brina_budget)?,
                nick: ::brina_proto::narrow::complete_field::<
                    Option<packvec::Utf8Bytes>,
                    _,
                >(__brina_partial.nick, "User.nick", __brina_budget)?,
                admin: ::brina_proto::narrow::complete_field::<
                    bool,
                    _,
                >(__brina_partial.admin, "User.admin", __brina_budget)?,
            })
        }
        fn complete_value(
            __brina_partial: PartialUser,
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
        [] User, PartialUser { id, name, nick, admin }
    }
    impl ::brina_proto::shape::Keep<UserSelector> for PartialUser {
        fn keep(
            &mut self,
            __brina_selector: &UserSelector,
            __brina_budget: &mut ::brina_proto::limits::Budget,
        ) -> ::core::result::Result<(), ::brina_proto::error::KeepError> {
            ::brina_proto::narrow::keep_field(
                &mut self.id,
                __brina_selector.want_id(),
                __brina_budget,
            )?;
            ::brina_proto::narrow::keep_field(
                &mut self.name,
                __brina_selector.want_name(),
                __brina_budget,
            )?;
            ::brina_proto::narrow::keep_field(
                &mut self.nick,
                __brina_selector.want_nick(),
                __brina_budget,
            )?;
            ::brina_proto::narrow::keep_field(
                &mut self.admin,
                __brina_selector.want_admin(),
                __brina_budget,
            )?;
            ::core::result::Result::Ok(())
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl<'a> UserRef<'a> {
        /// Returns a copy of `id`.
        pub fn id(
            &self,
        ) -> <u32 as ::brina_proto::shape::Shape<::brina_proto::sheer::Sheer>>::Ref<'a> {
            self.id
        }
        /// Returns `id` by value, consuming `self`.
        pub fn into_id(
            self,
        ) -> <u32 as ::brina_proto::shape::Shape<::brina_proto::sheer::Sheer>>::Ref<'a>
        where
            <u32 as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::Ref<'a>: ::core::marker::Sized,
            Self: ::core::marker::Sized,
        {
            self.id
        }
        /// Returns a copy of `name`.
        pub fn name(
            &self,
        ) -> <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
            ::brina_proto::sheer::Sheer,
        >>::Ref<'a> {
            self.name
        }
        /// Returns `name` by value, consuming `self`.
        pub fn into_name(
            self,
        ) -> <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
            ::brina_proto::sheer::Sheer,
        >>::Ref<'a>
        where
            <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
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
        > as ::brina_proto::shape::Shape<::brina_proto::sheer::Sheer>>::Ref<'a> {
            self.nick
        }
        /// Returns `nick` by value, consuming `self`.
        pub fn into_nick(
            self,
        ) -> <Option<
            packvec::Utf8Bytes,
        > as ::brina_proto::shape::Shape<::brina_proto::sheer::Sheer>>::Ref<'a>
        where
            <Option<
                packvec::Utf8Bytes,
            > as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::Ref<'a>: ::core::marker::Sized,
            Self: ::core::marker::Sized,
        {
            self.nick
        }
        /// Returns a copy of `admin`.
        pub fn admin(
            &self,
        ) -> <bool as ::brina_proto::shape::Shape<
            ::brina_proto::sheer::Sheer,
        >>::Ref<'a> {
            self.admin
        }
        /// Returns `admin` by value, consuming `self`.
        pub fn into_admin(
            self,
        ) -> <bool as ::brina_proto::shape::Shape<::brina_proto::sheer::Sheer>>::Ref<'a>
        where
            <bool as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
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
    impl ::brina_proto::shape::IntoOwnedShape<::brina_proto::sheer::Sheer, User>
    for UserRef<'_> {
        fn to_owned_shape(
            &self,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::sheer::Sheer,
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
    #[allow(dead_code, non_snake_case)]
    impl<'a> PartialUserRef<'a> {
        /// Returns a copy of `id`.
        pub fn id(
            &self,
        ) -> ::core::option::Option<
            <u32 as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        > {
            self.id
        }
        /// Returns `id` by value, consuming `self`.
        pub fn into_id(
            self,
        ) -> ::core::option::Option<
            <u32 as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        >
        where
            Self: ::core::marker::Sized,
        {
            self.id
        }
        /// Returns a copy of `name`.
        pub fn name(
            &self,
        ) -> ::core::option::Option<
            <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        > {
            self.name
        }
        /// Returns `name` by value, consuming `self`.
        pub fn into_name(
            self,
        ) -> ::core::option::Option<
            <packvec::Utf8Bytes as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        >
        where
            Self: ::core::marker::Sized,
        {
            self.name
        }
        /// Returns a copy of `nick`.
        pub fn nick(
            &self,
        ) -> ::core::option::Option<
            <Option<
                packvec::Utf8Bytes,
            > as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        > {
            self.nick
        }
        /// Returns `nick` by value, consuming `self`.
        pub fn into_nick(
            self,
        ) -> ::core::option::Option<
            <Option<
                packvec::Utf8Bytes,
            > as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        >
        where
            Self: ::core::marker::Sized,
        {
            self.nick
        }
        /// Returns a copy of `admin`.
        pub fn admin(
            &self,
        ) -> ::core::option::Option<
            <bool as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        > {
            self.admin
        }
        /// Returns `admin` by value, consuming `self`.
        pub fn into_admin(
            self,
        ) -> ::core::option::Option<
            <bool as ::brina_proto::shape::Shape<
                ::brina_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        >
        where
            Self: ::core::marker::Sized,
        {
            self.admin
        }
    }
    #[allow(clippy::clone_on_copy)]
    impl ::core::clone::Clone for PartialUserRef<'_> {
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
    impl ::core::fmt::Debug for PartialUserRef<'_> {
        fn fmt(
            &self,
            __brina_f: &mut ::core::fmt::Formatter<'_>,
        ) -> ::core::fmt::Result {
            let mut __brina_d = __brina_f.debug_struct("PartialUserRef");
            __brina_d.field("id", &self.id);
            __brina_d.field("name", &self.name);
            __brina_d.field("nick", &self.nick);
            __brina_d.field("admin", &self.admin);
            __brina_d.finish()
        }
    }
    impl ::brina_proto::shape::Keep<UserSelector> for PartialUserRef<'_> {
        fn keep(
            &mut self,
            __brina_selector: &UserSelector,
            __brina_budget: &mut ::brina_proto::limits::Budget,
        ) -> ::core::result::Result<(), ::brina_proto::error::KeepError> {
            ::brina_proto::narrow::keep_field(
                &mut self.id,
                __brina_selector.want_id(),
                __brina_budget,
            )?;
            ::brina_proto::narrow::keep_field(
                &mut self.name,
                __brina_selector.want_name(),
                __brina_budget,
            )?;
            ::brina_proto::narrow::keep_field(
                &mut self.nick,
                __brina_selector.want_nick(),
                __brina_budget,
            )?;
            ::brina_proto::narrow::keep_field(
                &mut self.admin,
                __brina_selector.want_admin(),
                __brina_budget,
            )?;
            ::core::result::Result::Ok(())
        }
    }
    impl ::brina_proto::shape::IntoOwnedShape<::brina_proto::sheer::Sheer, PartialUser>
    for PartialUserRef<'_> {
        fn to_owned_shape(
            &self,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<PartialUser, ::brina_proto::error::DecodeError> {
            ::core::result::Result::Ok(PartialUser {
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
        pub const __brina_equiv_shapes: ::core::primitive::bool = true;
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
            __brina_key: ::brina_proto::sheer::Key,
        ) -> ::core::option::Option<
            (::core::primitive::u32, ::brina_proto::sheer::field::Form),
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
                && (<::brina_proto::sheer::SingleOf<
                    ::core::primitive::u32,
                > as ::brina_proto::marker::Marker>::NULLABLE
                    || Self::__brina_equiv_has(__brina_tags, 1u32))
                && (<::brina_proto::marker::StringMarker as ::brina_proto::marker::Marker>::NULLABLE
                    || Self::__brina_equiv_has(__brina_tags, 2u32))
                && (<::brina_proto::marker::NullMarker<
                    ::brina_proto::marker::StringMarker,
                > as ::brina_proto::marker::Marker>::NULLABLE
                    || Self::__brina_equiv_has(__brina_tags, 3u32))
                && (<::brina_proto::sheer::SingleOf<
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
            __BrinaP: ::brina_proto::sheer::Pass,
            __BrinaV: ?::core::marker::Sized
                + ::brina_proto::codec::PartialEncode<
                    ::brina_proto::sheer::Sheer,
                    ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                >,
        {
            let _ = __brina_sel;
            __brina_to
                .field::<
                    ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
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
            __brina_record: ::brina_proto::sheer::field::Incoming<
                '_,
                '__brina_de,
                '_,
                __BrinaA,
            >,
            __brina_slot: &mut ::core::option::Option<__BrinaV>,
        ) -> ::core::result::Result<
            ::brina_proto::sheer::field::Taken,
            ::brina_proto::error::DecodeError,
        >
        where
            __BrinaV: ::brina_proto::codec::Decode<
                '__brina_de,
                ::brina_proto::sheer::Sheer,
                ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                __BrinaA,
            >,
        {
            __brina_record
                .value::<
                    ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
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
                ::brina_proto::sheer::Sheer,
                __BrinaA,
            >,
        ) -> ::core::result::Result<__BrinaV, ::brina_proto::error::DecodeError>
        where
            __BrinaV: ::brina_proto::codec::Decode<
                '__brina_de,
                ::brina_proto::sheer::Sheer,
                ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                __BrinaA,
            >,
        {
            ::brina_proto::sheer::field::finish_field::<
                ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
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
            __BrinaP: ::brina_proto::sheer::Pass,
            __BrinaV: ?::core::marker::Sized
                + ::brina_proto::codec::PartialEncode<
                    ::brina_proto::sheer::Sheer,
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
                    __brina_sel.want_name(),
                )
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_read_name<'__brina_de, __BrinaA, __BrinaV>(
            __brina_record: ::brina_proto::sheer::field::Incoming<
                '_,
                '__brina_de,
                '_,
                __BrinaA,
            >,
            __brina_slot: &mut ::core::option::Option<__BrinaV>,
        ) -> ::core::result::Result<
            ::brina_proto::sheer::field::Taken,
            ::brina_proto::error::DecodeError,
        >
        where
            __BrinaV: ::brina_proto::codec::Decode<
                '__brina_de,
                ::brina_proto::sheer::Sheer,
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
                ::brina_proto::sheer::Sheer,
                __BrinaA,
            >,
        ) -> ::core::result::Result<__BrinaV, ::brina_proto::error::DecodeError>
        where
            __BrinaV: ::brina_proto::codec::Decode<
                '__brina_de,
                ::brina_proto::sheer::Sheer,
                ::brina_proto::marker::StringMarker,
                __BrinaA,
            >,
        {
            ::brina_proto::sheer::field::finish_field::<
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
            __BrinaP: ::brina_proto::sheer::Pass,
            __BrinaV: ?::core::marker::Sized
                + ::brina_proto::codec::PartialEncode<
                    ::brina_proto::sheer::Sheer,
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
                    __brina_sel.want_nick(),
                )
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_read_nick<'__brina_de, __BrinaA, __BrinaV>(
            __brina_record: ::brina_proto::sheer::field::Incoming<
                '_,
                '__brina_de,
                '_,
                __BrinaA,
            >,
            __brina_slot: &mut ::core::option::Option<__BrinaV>,
        ) -> ::core::result::Result<
            ::brina_proto::sheer::field::Taken,
            ::brina_proto::error::DecodeError,
        >
        where
            __BrinaV: ::brina_proto::codec::Decode<
                '__brina_de,
                ::brina_proto::sheer::Sheer,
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
                ::brina_proto::sheer::Sheer,
                __BrinaA,
            >,
        ) -> ::core::result::Result<__BrinaV, ::brina_proto::error::DecodeError>
        where
            __BrinaV: ::brina_proto::codec::Decode<
                '__brina_de,
                ::brina_proto::sheer::Sheer,
                ::brina_proto::marker::NullMarker<::brina_proto::marker::StringMarker>,
                __BrinaA,
            >,
        {
            ::brina_proto::sheer::field::finish_field::<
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
            __BrinaP: ::brina_proto::sheer::Pass,
            __BrinaV: ?::core::marker::Sized
                + ::brina_proto::codec::PartialEncode<
                    ::brina_proto::sheer::Sheer,
                    ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                >,
        {
            let _ = __brina_sel;
            __brina_to
                .field::<
                    ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                    __BrinaV,
                >(
                    &__brina_head_3,
                    ::core::option::Option::Some(__brina_value),
                    __brina_sel.want_admin(),
                )
        }
        #[doc(hidden)]
        #[allow(non_snake_case, private_bounds, private_interfaces)]
        pub fn __brina_equiv_read_admin<'__brina_de, __BrinaA, __BrinaV>(
            __brina_record: ::brina_proto::sheer::field::Incoming<
                '_,
                '__brina_de,
                '_,
                __BrinaA,
            >,
            __brina_slot: &mut ::core::option::Option<__BrinaV>,
        ) -> ::core::result::Result<
            ::brina_proto::sheer::field::Taken,
            ::brina_proto::error::DecodeError,
        >
        where
            __BrinaV: ::brina_proto::codec::Decode<
                '__brina_de,
                ::brina_proto::sheer::Sheer,
                ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                __BrinaA,
            >,
        {
            __brina_record
                .value::<
                    ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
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
                ::brina_proto::sheer::Sheer,
                __BrinaA,
            >,
        ) -> ::core::result::Result<__BrinaV, ::brina_proto::error::DecodeError>
        where
            __BrinaV: ::brina_proto::codec::Decode<
                '__brina_de,
                ::brina_proto::sheer::Sheer,
                ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                __BrinaA,
            >,
        {
            ::brina_proto::sheer::field::finish_field::<
                ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                __BrinaV,
                __BrinaA,
            >(__brina_slot, "User.admin", __brina_at, __brina_cx)
        }
    }
    #[allow(non_upper_case_globals)]
    const __brina_head_0: ::brina_proto::sheer::field::Head = ::brina_proto::sheer::field::Head::field::<
        ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
    >(1u32);
    #[allow(non_upper_case_globals)]
    const __brina_head_1: ::brina_proto::sheer::field::Head = ::brina_proto::sheer::field::Head::field::<
        ::brina_proto::marker::StringMarker,
    >(2u32);
    #[allow(non_upper_case_globals)]
    const __brina_head_2: ::brina_proto::sheer::field::Head = ::brina_proto::sheer::field::Head::field::<
        ::brina_proto::marker::NullMarker<::brina_proto::marker::StringMarker>,
    >(3u32);
    #[allow(non_upper_case_globals)]
    const __brina_head_3: ::brina_proto::sheer::field::Head = ::brina_proto::sheer::field::Head::field::<
        ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
    >(4u32);
    #[inline(always)]
    #[allow(non_upper_case_globals)]
    fn __brina_field_of(
        __brina_key: ::brina_proto::sheer::Key,
    ) -> ::core::option::Option<(UserIndex, ::brina_proto::sheer::field::Form)> {
        const __brina_head_value_0: ::core::primitive::u32 = __brina_head_0.identifier();
        const __brina_head_value_1: ::core::primitive::u32 = __brina_head_1.identifier();
        const __brina_head_value_2: ::core::primitive::u32 = __brina_head_2.identifier();
        const __brina_head_value_3: ::core::primitive::u32 = __brina_head_3.identifier();
        match __brina_key.identifier() {
            __brina_head_value_0 => {
                ::core::option::Option::Some((
                    UserIndex::Id,
                    ::brina_proto::sheer::field::Form::Value,
                ))
            }
            __brina_head_value_1 => {
                ::core::option::Option::Some((
                    UserIndex::Name,
                    ::brina_proto::sheer::field::Form::Value,
                ))
            }
            __brina_head_value_2 => {
                ::core::option::Option::Some((
                    UserIndex::Nick,
                    ::brina_proto::sheer::field::Form::Value,
                ))
            }
            __brina_head_value_3 => {
                ::core::option::Option::Some((
                    UserIndex::Admin,
                    ::brina_proto::sheer::field::Form::Value,
                ))
            }
            _ => {
                ::brina_proto::sheer::field::null_element(
                    __brina_key,
                    <User as ::brina_proto::shape::Message>::TAGS,
                    UserIndex::at,
                )
            }
        }
    }
    impl ::brina_proto::sheer::fetch::RetainField<UserSelector> for UserIndex {
        fn remove(&self, __brina_selector: &mut UserSelector) {
            __brina_selector.remove(*self);
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl UserSelector {
        /// Retains `id` when the future resolves to `true`.
        pub fn retain_id<
            __BrinaE,
            __BrinaF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __BrinaE>,
                >,
        >(
            self,
            __brina_future: __BrinaF,
        ) -> UserRetain<
            ::brina_proto::sheer::fetch::More<
                ::brina_proto::sheer::fetch::Nil,
                __BrinaF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            UserRetain {
                selector: self,
                pending: ::brina_proto::sheer::fetch::Nil,
            }
                .retain_id(__brina_future)
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl<__BrinaP> UserRetain<__BrinaP> {
        /// Retains `id` when the future resolves to `true`.
        pub fn retain_id<
            __BrinaE,
            __BrinaF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __BrinaE>,
                >,
        >(
            self,
            __brina_future: __BrinaF,
        ) -> UserRetain<
            ::brina_proto::sheer::fetch::More<
                __BrinaP,
                __BrinaF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            let __brina_field = UserIndex::Id;
            let __brina_enabled = self.selector.contains(__brina_field);
            UserRetain {
                selector: self.selector,
                pending: ::brina_proto::sheer::fetch::more_if(
                    self.pending,
                    __brina_future,
                    __brina_field,
                    __brina_enabled,
                ),
            }
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl UserSelector {
        /// Retains `name` when the future resolves to `true`.
        pub fn retain_name<
            __BrinaE,
            __BrinaF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __BrinaE>,
                >,
        >(
            self,
            __brina_future: __BrinaF,
        ) -> UserRetain<
            ::brina_proto::sheer::fetch::More<
                ::brina_proto::sheer::fetch::Nil,
                __BrinaF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            UserRetain {
                selector: self,
                pending: ::brina_proto::sheer::fetch::Nil,
            }
                .retain_name(__brina_future)
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl<__BrinaP> UserRetain<__BrinaP> {
        /// Retains `name` when the future resolves to `true`.
        pub fn retain_name<
            __BrinaE,
            __BrinaF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __BrinaE>,
                >,
        >(
            self,
            __brina_future: __BrinaF,
        ) -> UserRetain<
            ::brina_proto::sheer::fetch::More<
                __BrinaP,
                __BrinaF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            let __brina_field = UserIndex::Name;
            let __brina_enabled = self.selector.contains(__brina_field);
            UserRetain {
                selector: self.selector,
                pending: ::brina_proto::sheer::fetch::more_if(
                    self.pending,
                    __brina_future,
                    __brina_field,
                    __brina_enabled,
                ),
            }
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl UserSelector {
        /// Retains `nick` when the future resolves to `true`.
        pub fn retain_nick<
            __BrinaE,
            __BrinaF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __BrinaE>,
                >,
        >(
            self,
            __brina_future: __BrinaF,
        ) -> UserRetain<
            ::brina_proto::sheer::fetch::More<
                ::brina_proto::sheer::fetch::Nil,
                __BrinaF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            UserRetain {
                selector: self,
                pending: ::brina_proto::sheer::fetch::Nil,
            }
                .retain_nick(__brina_future)
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl<__BrinaP> UserRetain<__BrinaP> {
        /// Retains `nick` when the future resolves to `true`.
        pub fn retain_nick<
            __BrinaE,
            __BrinaF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __BrinaE>,
                >,
        >(
            self,
            __brina_future: __BrinaF,
        ) -> UserRetain<
            ::brina_proto::sheer::fetch::More<
                __BrinaP,
                __BrinaF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            let __brina_field = UserIndex::Nick;
            let __brina_enabled = self.selector.contains(__brina_field);
            UserRetain {
                selector: self.selector,
                pending: ::brina_proto::sheer::fetch::more_if(
                    self.pending,
                    __brina_future,
                    __brina_field,
                    __brina_enabled,
                ),
            }
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl UserSelector {
        /// Retains `admin` when the future resolves to `true`.
        pub fn retain_admin<
            __BrinaE,
            __BrinaF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __BrinaE>,
                >,
        >(
            self,
            __brina_future: __BrinaF,
        ) -> UserRetain<
            ::brina_proto::sheer::fetch::More<
                ::brina_proto::sheer::fetch::Nil,
                __BrinaF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            UserRetain {
                selector: self,
                pending: ::brina_proto::sheer::fetch::Nil,
            }
                .retain_admin(__brina_future)
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl<__BrinaP> UserRetain<__BrinaP> {
        /// Retains `admin` when the future resolves to `true`.
        pub fn retain_admin<
            __BrinaE,
            __BrinaF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __BrinaE>,
                >,
        >(
            self,
            __brina_future: __BrinaF,
        ) -> UserRetain<
            ::brina_proto::sheer::fetch::More<
                __BrinaP,
                __BrinaF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            let __brina_field = UserIndex::Admin;
            let __brina_enabled = self.selector.contains(__brina_field);
            UserRetain {
                selector: self.selector,
                pending: ::brina_proto::sheer::fetch::more_if(
                    self.pending,
                    __brina_future,
                    __brina_field,
                    __brina_enabled,
                ),
            }
        }
    }
    #[allow(dead_code)]
    impl<__BrinaP> UserRetain<__BrinaP> {
        /// Runs the pending retain checks and returns the resulting selector.
        pub fn join<__BrinaE>(
            self,
        ) -> ::brina_proto::sheer::fetch::RetainJoin<UserSelector, __BrinaP, __BrinaE>
        where
            __BrinaP: ::brina_proto::sheer::fetch::Runs<__BrinaE>
                + ::brina_proto::sheer::fetch::Retains<UserSelector>,
        {
            ::brina_proto::sheer::fetch::retain_join(self.selector, self.pending)
        }
    }
    impl ::brina_proto::sheer::Whole for User {
        type Selector = UserSelector;
    }
    impl ::brina_proto::sheer::WriteFields<UserSelector> for User {
        fn write_fields<__BrinaP: ::brina_proto::sheer::Pass>(
            &self,
            __brina_sel: &UserSelector,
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
                    ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                    _,
                >(
                    &__brina_head_0,
                    ::core::option::Option::Some(__brina_slot_0),
                    __brina_sel.want_id(),
                )?;
            __brina_to
                .field::<
                    ::brina_proto::marker::StringMarker,
                    _,
                >(
                    &__brina_head_1,
                    ::core::option::Option::Some(__brina_slot_1),
                    __brina_sel.want_name(),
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
                    __brina_sel.want_nick(),
                )?;
            __brina_to
                .field::<
                    ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(
                    &__brina_head_3,
                    ::core::option::Option::Some(__brina_slot_3),
                    __brina_sel.want_admin(),
                )?;
            ::core::result::Result::Ok(())
        }
    }
    #[allow(clippy::redundant_closure)]
    fn __brina_read(
        __brina_old: ::core::option::Option<User>,
        __brina_r: &mut ::brina_proto::sheer::Reader<'_>,
        __brina_cx: &mut ::brina_proto::context::DecodeCx<
            '_,
            ::brina_proto::sheer::Sheer,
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
        ::brina_proto::sheer::field::read_fields_with_policy::<
            1usize,
            _,
            _,
        >(
            __brina_r,
            __brina_cx,
            false,
            |__brina_key| __brina_field_of(__brina_key),
            |__brina_field, __brina_record| match __brina_field {
                UserIndex::Id => {
                    __brina_record
                        .value::<
                            ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                            _,
                        >(&mut __brina_slot_0)
                }
                UserIndex::Name => {
                    __brina_record
                        .value::<
                            ::brina_proto::marker::StringMarker,
                            _,
                        >(&mut __brina_slot_1)
                }
                UserIndex::Nick => {
                    __brina_record
                        .value::<
                            ::brina_proto::marker::NullMarker<
                                ::brina_proto::marker::StringMarker,
                            >,
                            _,
                        >(&mut __brina_slot_2)
                }
                UserIndex::Admin => {
                    __brina_record
                        .value::<
                            ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                            _,
                        >(&mut __brina_slot_3)
                }
            },
        )?;
        ::core::result::Result::Ok(User {
            id: ::brina_proto::sheer::field::finish_field::<
                ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                _,
                _,
            >(__brina_slot_0, "User.id", __brina_at, __brina_cx)?,
            name: ::brina_proto::sheer::field::finish_field::<
                ::brina_proto::marker::StringMarker,
                _,
                _,
            >(__brina_slot_1, "User.name", __brina_at, __brina_cx)?,
            nick: ::brina_proto::sheer::field::finish_field::<
                ::brina_proto::marker::NullMarker<::brina_proto::marker::StringMarker>,
                _,
                _,
            >(__brina_slot_2, "User.nick", __brina_at, __brina_cx)?,
            admin: ::brina_proto::sheer::field::finish_field::<
                ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                _,
                _,
            >(__brina_slot_3, "User.admin", __brina_at, __brina_cx)?,
        })
    }
    impl<'__brina_de> ::brina_proto::sheer::DecodeBody<'__brina_de> for User {
        fn decode_body(
            __brina_r: &mut ::brina_proto::sheer::Reader<'__brina_de>,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
            __brina_read(::core::option::Option::None, __brina_r, __brina_cx)
        }
        fn merge_body(
            self,
            __brina_r: &mut ::brina_proto::sheer::Reader<'__brina_de>,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
            __brina_read(::core::option::Option::Some(self), __brina_r, __brina_cx)
        }
    }
    impl ::brina_proto::sheer::Whole for PartialUser {
        type Selector = UserSelector;
    }
    impl ::brina_proto::sheer::WriteFields<UserSelector> for PartialUser {
        fn write_fields<__BrinaP: ::brina_proto::sheer::Pass>(
            &self,
            __brina_sel: &UserSelector,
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
                    ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                    _,
                >(&__brina_head_0, __brina_slot_0.as_ref(), __brina_sel.want_id())?;
            __brina_to
                .field::<
                    ::brina_proto::marker::StringMarker,
                    _,
                >(&__brina_head_1, __brina_slot_1.as_ref(), __brina_sel.want_name())?;
            __brina_to
                .field::<
                    ::brina_proto::marker::StringMarker,
                    _,
                >(&__brina_head_2, __brina_slot_2.as_ref(), __brina_sel.want_nick())?;
            __brina_to
                .field::<
                    ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(&__brina_head_3, __brina_slot_3.as_ref(), __brina_sel.want_admin())?;
            ::core::result::Result::Ok(())
        }
    }
    impl<'__brina_de> ::brina_proto::sheer::PartialDecodeBody<'__brina_de, UserSelector>
    for PartialUser {
        fn partial_decode_body(
            __brina_r: &mut ::brina_proto::sheer::Reader<'__brina_de>,
            __brina_sel: &UserSelector,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
            <Self as ::brina_proto::sheer::PartialDecodeBody<
                '__brina_de,
                UserSelector,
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
            __brina_r: &mut ::brina_proto::sheer::Reader<'__brina_de>,
            __brina_sel: &UserSelector,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
            ::brina_proto::sheer::field::read_selected_fields_with_policy::<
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
                    UserIndex::Id => {
                        __brina_record
                            .value_through::<
                                ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut self.id, __brina_sel.want_id())
                    }
                    UserIndex::Name => {
                        __brina_record
                            .value_through::<
                                ::brina_proto::marker::StringMarker,
                                _,
                            >(&mut self.name, __brina_sel.want_name())
                    }
                    UserIndex::Nick => {
                        __brina_record
                            .value_through::<
                                ::brina_proto::marker::StringMarker,
                                _,
                            >(&mut self.nick, __brina_sel.want_nick())
                    }
                    UserIndex::Admin => {
                        __brina_record
                            .value_through::<
                                ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                                _,
                            >(&mut self.admin, __brina_sel.want_admin())
                    }
                },
            )?;
            ::core::result::Result::Ok(self)
        }
    }
    impl ::brina_proto::sheer::Whole for UserRef<'_> {
        type Selector = UserSelector;
    }
    impl ::brina_proto::sheer::WriteFields<UserSelector> for UserRef<'_> {
        fn write_fields<__BrinaP: ::brina_proto::sheer::Pass>(
            &self,
            __brina_sel: &UserSelector,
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
                    ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                    _,
                >(
                    &__brina_head_0,
                    ::core::option::Option::Some(__brina_slot_0),
                    __brina_sel.want_id(),
                )?;
            __brina_to
                .field::<
                    ::brina_proto::marker::StringMarker,
                    _,
                >(
                    &__brina_head_1,
                    ::core::option::Option::Some(__brina_slot_1),
                    __brina_sel.want_name(),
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
                    __brina_sel.want_nick(),
                )?;
            __brina_to
                .field::<
                    ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(
                    &__brina_head_3,
                    ::core::option::Option::Some(__brina_slot_3),
                    __brina_sel.want_admin(),
                )?;
            ::core::result::Result::Ok(())
        }
    }
    impl<'__brina_de> ::brina_proto::sheer::DecodeBody<'__brina_de>
    for UserRef<'__brina_de> {
        const SINGLE_BODY: ::core::primitive::bool = true;
        #[allow(clippy::redundant_closure)]
        fn decode_body(
            __brina_r: &mut ::brina_proto::sheer::Reader<'__brina_de>,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
            let __brina_at = __brina_r.offset();
            let mut __brina_slot_0 = ::core::option::Option::None;
            let mut __brina_slot_1 = ::core::option::Option::None;
            let mut __brina_slot_2 = ::core::option::Option::None;
            let mut __brina_slot_3 = ::core::option::Option::None;
            ::brina_proto::sheer::field::read_fields_with_policy::<
                1usize,
                _,
                _,
            >(
                __brina_r,
                __brina_cx,
                false,
                |__brina_key| __brina_field_of(__brina_key),
                |__brina_field, __brina_record| match __brina_field {
                    UserIndex::Id => __brina_record.value_ref::<u32>(&mut __brina_slot_0),
                    UserIndex::Name => {
                        __brina_record
                            .value_ref::<packvec::Utf8Bytes>(&mut __brina_slot_1)
                    }
                    UserIndex::Nick => {
                        __brina_record
                            .value_ref::<Option<packvec::Utf8Bytes>>(&mut __brina_slot_2)
                    }
                    UserIndex::Admin => {
                        __brina_record.value_ref::<bool>(&mut __brina_slot_3)
                    }
                },
            )?;
            ::core::result::Result::Ok(Self {
                id: ::brina_proto::sheer::field::finish_field_ref::<
                    u32,
                    _,
                >(__brina_slot_0, "User.id", __brina_at, __brina_cx)?,
                name: ::brina_proto::sheer::field::finish_field_ref::<
                    packvec::Utf8Bytes,
                    _,
                >(__brina_slot_1, "User.name", __brina_at, __brina_cx)?,
                nick: ::brina_proto::sheer::field::finish_field_ref::<
                    Option<packvec::Utf8Bytes>,
                    _,
                >(__brina_slot_2, "User.nick", __brina_at, __brina_cx)?,
                admin: ::brina_proto::sheer::field::finish_field_ref::<
                    bool,
                    _,
                >(__brina_slot_3, "User.admin", __brina_at, __brina_cx)?,
                __brina_meta: ::brina_proto::sheer::Meta::new(),
            })
        }
    }
    impl ::brina_proto::sheer::Whole for PartialUserRef<'_> {
        type Selector = UserSelector;
    }
    impl ::brina_proto::sheer::WriteFields<UserSelector> for PartialUserRef<'_> {
        fn write_fields<__BrinaP: ::brina_proto::sheer::Pass>(
            &self,
            __brina_sel: &UserSelector,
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
                    ::brina_proto::sheer::SingleOf<::core::primitive::u32>,
                    _,
                >(&__brina_head_0, __brina_slot_0.as_ref(), __brina_sel.want_id())?;
            __brina_to
                .field::<
                    ::brina_proto::marker::StringMarker,
                    _,
                >(&__brina_head_1, __brina_slot_1.as_ref(), __brina_sel.want_name())?;
            __brina_to
                .field::<
                    ::brina_proto::marker::StringMarker,
                    _,
                >(&__brina_head_2, __brina_slot_2.as_ref(), __brina_sel.want_nick())?;
            __brina_to
                .field::<
                    ::brina_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(&__brina_head_3, __brina_slot_3.as_ref(), __brina_sel.want_admin())?;
            ::core::result::Result::Ok(())
        }
    }
    impl<'__brina_de> ::brina_proto::sheer::PartialDecodeBody<'__brina_de, UserSelector>
    for PartialUserRef<'__brina_de> {
        const SINGLE_BODY: ::core::primitive::bool = true;
        #[allow(clippy::redundant_closure)]
        fn partial_decode_body(
            __brina_r: &mut ::brina_proto::sheer::Reader<'__brina_de>,
            __brina_sel: &UserSelector,
            __brina_cx: &mut ::brina_proto::context::DecodeCx<
                '_,
                ::brina_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Self, ::brina_proto::error::DecodeError> {
            let mut __brina_part = Self {
                id: ::core::option::Option::None,
                name: ::core::option::Option::None,
                nick: ::core::option::Option::None,
                admin: ::core::option::Option::None,
                __brina_meta: ::brina_proto::sheer::Meta::new(),
            };
            ::brina_proto::sheer::field::read_selected_fields_with_policy::<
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
                    UserIndex::Id => {
                        __brina_record
                            .value_ref_through::<
                                u32,
                            >(&mut __brina_part.id, __brina_sel.want_id())
                    }
                    UserIndex::Name => {
                        __brina_record
                            .value_ref_through::<
                                packvec::Utf8Bytes,
                            >(&mut __brina_part.name, __brina_sel.want_name())
                    }
                    UserIndex::Nick => {
                        __brina_record
                            .value_ref_through::<
                                Option<packvec::Utf8Bytes>,
                            >(&mut __brina_part.nick, __brina_sel.want_nick())
                    }
                    UserIndex::Admin => {
                        __brina_record
                            .value_ref_through::<
                                bool,
                            >(&mut __brina_part.admin, __brina_sel.want_admin())
                    }
                },
            )?;
            ::core::result::Result::Ok(__brina_part)
        }
    }
    ::brina_proto::sheer_codec! {
        message[] User; shape[] '__brina_a User = PartialUser, UserRef < '__brina_a >,
        PartialUserRef < '__brina_a >; read['__brina_a] '__brina_a User as User; write[]
        PartialUser as User; read_part['__brina_a] '__brina_a PartialUser as User;
        write['__brina_a] UserRef < '__brina_a > as User; read['__brina_a] '__brina_a
        UserRef < '__brina_a > as User; write['__brina_a] PartialUserRef < '__brina_a >
        as User; read_part['__brina_a] '__brina_a PartialUserRef < '__brina_a > as User;
    }
};
impl ::brina_proto::marker::Wire<fixture::Json>
for ::brina_proto::marker::ObjectMarker<User> {
    const WIRE_TYPE: Option<()> = Some(());
}
impl ::brina_proto::codec::Encode<
    fixture::Json,
    ::brina_proto::marker::ObjectMarker<User>,
> for User {
    fn encoded_len(
        &self,
        cx: &mut ::brina_proto::context::SizeCx<'_, fixture::Json>,
    ) -> usize {
        let mut output = String::new();
        let mut write = ::brina_proto::context::WriteCx::new(cx.context());
        <Self as ::brina_proto::codec::Encode<
            fixture::Json,
            ::brina_proto::marker::ObjectMarker<User>,
        >>::encode(self, &mut output, &mut write)
            .expect("text writer");
        output.len()
    }
    fn encode(
        &self,
        out: &mut String,
        cx: &mut ::brina_proto::context::WriteCx<'_, fixture::Json>,
    ) -> Result<(), ::brina_proto::error::EncodeError> {
        out.push('{');
        out.push_str("\"admin\":");
        out.push_str(if self.admin { "1" } else { "0" });
        out.push_str(",\"nick\":");
        match self.nick.as_ref() {
            Some(value) => {
                <str as ::brina_proto::codec::Encode<
                    fixture::Json,
                    ::brina_proto::marker::StringMarker,
                >>::encode(value.as_str(), out, cx)?
            }
            None => out.push_str("null"),
        }
        out.push_str(",\"name\":");
        <str as ::brina_proto::codec::Encode<
            fixture::Json,
            ::brina_proto::marker::StringMarker,
        >>::encode(self.name.as_str(), out, cx)?;
        out.push_str(",\"id\":");
        <::core::primitive::u32 as ::brina_proto::codec::Encode<
            fixture::Json,
            ::brina_proto::marker::ScalarMarker<::core::primitive::u32, fixture::Number>,
        >>::encode(&self.id, out, cx)?;
        out.push('}');
        Ok(())
    }
}
#[derive(Default)]
struct __TextSinkUser {
    key: Option<usize>,
    at: usize,
    __slot_0: Option<u32>,
    __slot_1: Option<packvec::Utf8Bytes>,
    __slot_2: Option<Option<packvec::Utf8Bytes>>,
    __slot_3: Option<bool>,
}
impl<'de> ::brina_proto::codec::Entries<'de, fixture::Json> for __TextSinkUser {
    fn begin(
        &mut self,
        _: Option<usize>,
        _: usize,
        _: &mut ::brina_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<(), ::brina_proto::error::DecodeError> {
        Ok(())
    }
    fn key(
        &mut self,
        r: &mut fixture::Reader<'de>,
        cx: &mut ::brina_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<(), ::brina_proto::error::DecodeError> {
        self.at = <fixture::Json as ::brina_proto::flavor::Flavor>::offset(r);
        let key = <&str as ::brina_proto::codec::Decode<
            'de,
            fixture::Json,
            ::brina_proto::marker::StringMarker,
        >>::decode(r, cx)?;
        self.key = match key {
            "id" => Some(0usize),
            "name" => Some(1usize),
            "nick" => Some(2usize),
            "admin" => Some(3usize),
            _ => {
                return Err(
                    ::brina_proto::error::DecodeError::new(
                        ::brina_proto::error::DecodeErrorKind::UnknownField,
                        self.at,
                    ),
                );
            }
        };
        Ok(())
    }
    fn value(
        &mut self,
        r: &mut fixture::Reader<'de>,
        cx: &mut ::brina_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<(), ::brina_proto::error::DecodeError> {
        let at = <fixture::Json as ::brina_proto::flavor::Flavor>::offset(r);
        match self.key.take() {
            Some(0usize) => {
                if self.__slot_0.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::brina_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::brina_proto::error::DecodeError::new(
                            ::brina_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_0 = Some(
                    <u32 as ::brina_proto::codec::Decode<
                        'de,
                        fixture::Json,
                        ::brina_proto::marker::ScalarMarker<u32, fixture::Number>,
                    >>::decode(r, cx)?,
                );
                Ok(())
            }
            Some(1usize) => {
                if self.__slot_1.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::brina_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::brina_proto::error::DecodeError::new(
                            ::brina_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_1 = Some({
                    let text = <&str as ::brina_proto::codec::Decode<
                        'de,
                        fixture::Json,
                        ::brina_proto::marker::StringMarker,
                    >>::decode(r, cx)?;
                    <packvec::Utf8Bytes as TestText>::read(text, at, cx)?
                });
                Ok(())
            }
            Some(2usize) => {
                if self.__slot_2.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::brina_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::brina_proto::error::DecodeError::new(
                            ::brina_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_2 = Some({
                    let text = <&str as ::brina_proto::codec::Decode<
                        'de,
                        fixture::Json,
                        ::brina_proto::marker::StringMarker,
                    >>::decode(r, cx)?;
                    <Option<packvec::Utf8Bytes> as TestText>::read(text, at, cx)?
                });
                Ok(())
            }
            Some(3usize) => {
                if self.__slot_3.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::brina_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::brina_proto::error::DecodeError::new(
                            ::brina_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_3 = Some(
                    match <u32 as ::brina_proto::codec::Decode<
                        'de,
                        fixture::Json,
                        ::brina_proto::marker::ScalarMarker<u32, fixture::Number>,
                    >>::decode(r, cx)? {
                        0 => false,
                        1 => true,
                        _ => {
                            return Err(
                                ::brina_proto::error::DecodeError::new(
                                    ::brina_proto::error::DecodeErrorKind::Rejected(
                                        ::brina_proto::error::Rejected::new("boolean"),
                                    ),
                                    at,
                                ),
                            );
                        }
                    },
                );
                Ok(())
            }
            _ => {
                Err(
                    ::brina_proto::error::DecodeError::new(
                        ::brina_proto::error::DecodeErrorKind::UnknownField,
                        self.at,
                    ),
                )
            }
        }
    }
    fn null(
        &mut self,
        _: usize,
        cx: &mut ::brina_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<(), ::brina_proto::error::DecodeError> {
        match self.key.take() {
            Some(0usize) => {
                Err(
                    ::brina_proto::error::DecodeError::new(
                        ::brina_proto::error::DecodeErrorKind::UnexpectedNull,
                        self.at,
                    ),
                )
            }
            Some(1usize) => {
                Err(
                    ::brina_proto::error::DecodeError::new(
                        ::brina_proto::error::DecodeErrorKind::UnexpectedNull,
                        self.at,
                    ),
                )
            }
            Some(2usize) => {
                if self.__slot_2.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::brina_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::brina_proto::error::DecodeError::new(
                            ::brina_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_2 = Some(None);
                Ok(())
            }
            Some(3usize) => {
                Err(
                    ::brina_proto::error::DecodeError::new(
                        ::brina_proto::error::DecodeErrorKind::UnexpectedNull,
                        self.at,
                    ),
                )
            }
            _ => {
                Err(
                    ::brina_proto::error::DecodeError::new(
                        ::brina_proto::error::DecodeErrorKind::UnknownField,
                        self.at,
                    ),
                )
            }
        }
    }
}
impl<
    'de,
> ::brina_proto::codec::Decode<
    'de,
    fixture::Json,
    ::brina_proto::marker::ObjectMarker<User>,
> for User {
    fn decode(
        r: &mut fixture::Reader<'de>,
        cx: &mut ::brina_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<Self, ::brina_proto::error::DecodeError> {
        let at = <fixture::Json as ::brina_proto::flavor::Flavor>::offset(r);
        let mut sink = __TextSinkUser::default();
        <fixture::Json as ::brina_proto::flavor::Flavor>::read_map::<
            ::brina_proto::marker::StringMarker,
            ::brina_proto::marker::StringMarker,
            _,
            _,
        >(r, &mut sink, cx)?;
        Ok(User {
            id: sink
                .__slot_0
                .ok_or(
                    ::brina_proto::error::DecodeError::new(
                        ::brina_proto::error::DecodeErrorKind::MissingField("User.id"),
                        at,
                    ),
                )?,
            name: sink
                .__slot_1
                .ok_or(
                    ::brina_proto::error::DecodeError::new(
                        ::brina_proto::error::DecodeErrorKind::MissingField("User.name"),
                        at,
                    ),
                )?,
            nick: sink.__slot_2.unwrap_or(None),
            admin: sink
                .__slot_3
                .ok_or(
                    ::brina_proto::error::DecodeError::new(
                        ::brina_proto::error::DecodeErrorKind::MissingField(
                            "User.admin",
                        ),
                        at,
                    ),
                )?,
        })
    }
}
