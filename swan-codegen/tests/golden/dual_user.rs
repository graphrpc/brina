::swan_proto::message_selector! {
    #[doc = " Field selector for `User`."] #[allow(non_camel_case_types)] tagged
    UserSelector[] UserIndex 1 { id want_id set_id : < u32 as
    ::swan_proto::shape::Selectable > ::Selector = Id 0, name want_name set_name : <
    packvec::Utf8Bytes as ::swan_proto::shape::Selectable > ::Selector = Name 1, nick
    want_nick set_nick : < Option < packvec::Utf8Bytes > as
    ::swan_proto::shape::Selectable > ::Selector = Nick 2, admin want_admin set_admin : <
    bool as ::swan_proto::shape::Selectable > ::Selector = Admin 3, }
}
#[allow(deprecated)]
const _: () = {
    impl ::swan_proto::shape::Selectable for User {
        type Selector = UserSelector;
        type Null = ::swan_proto::shape::Never;
    }
    impl ::swan_proto::shape::Message for User {
        type Index = UserIndex;
        const NAME: &'static ::core::primitive::str = "User";
        const TAGS: &'static [::core::primitive::u32] = ::swan_proto::shape::ascending(
            &[1u32, 2u32, 3u32, 4u32],
        );
        fn selects(
            __swan_selector: &Self::Selector,
            __swan_field: UserIndex,
        ) -> ::core::primitive::bool {
            __swan_selector.contains(__swan_field)
        }
    }
};
/// Partial form of `User`.
#[allow(non_camel_case_types, non_snake_case, deprecated)]
#[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::cmp::PartialEq)]
struct PartialUser {
    /// Field `id`.
    id: ::core::option::Option<<u32 as ::swan_proto::shape::OwnedShape>::PartialValue>,
    /// Field `name`.
    name: ::core::option::Option<
        <packvec::Utf8Bytes as ::swan_proto::shape::OwnedShape>::PartialValue,
    >,
    /// Field `nick`.
    nick: ::core::option::Option<
        <Option<packvec::Utf8Bytes> as ::swan_proto::shape::OwnedShape>::PartialValue,
    >,
    /// Field `admin`.
    admin: ::core::option::Option<
        <bool as ::swan_proto::shape::OwnedShape>::PartialValue,
    >,
}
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
/// Partial borrowed form of `User`.
#[allow(non_camel_case_types, non_snake_case, deprecated)]
struct PartialUserRef<'a> {
    id: ::core::option::Option<
        <u32 as ::swan_proto::shape::Shape<
            ::swan_proto::sheer::Sheer,
        >>::PartialRefValue<'a>,
    >,
    name: ::core::option::Option<
        <packvec::Utf8Bytes as ::swan_proto::shape::Shape<
            ::swan_proto::sheer::Sheer,
        >>::PartialRefValue<'a>,
    >,
    nick: ::core::option::Option<
        <Option<
            packvec::Utf8Bytes,
        > as ::swan_proto::shape::Shape<::swan_proto::sheer::Sheer>>::PartialRefValue<'a>,
    >,
    admin: ::core::option::Option<
        <bool as ::swan_proto::shape::Shape<
            ::swan_proto::sheer::Sheer,
        >>::PartialRefValue<'a>,
    >,
    __swan_meta: ::swan_proto::sheer::Meta<'a>,
}
/// Asynchronous selector filter builder for `User`.
#[must_use]
#[allow(dead_code, non_camel_case_types)]
struct UserRetain<__SwanP = ::swan_proto::sheer::fetch::Nil> {
    selector: UserSelector,
    pending: __SwanP,
}
#[allow(deprecated)]
const _: () = {
    impl ::swan_proto::shape::OwnedShape for User {
        type Partial = PartialUser;
        type PartialValue = PartialUser;
    }
    impl ::swan_proto::shape::Complete<::swan_proto::alloc::Global> for User {
        fn into_partial(
            self,
            __swan_budget: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
        ) -> ::core::result::Result<PartialUser, ::swan_proto::error::CompleteError> {
            ::core::result::Result::Ok(PartialUser {
                id: ::swan_proto::shape::Complete::into_partial_value(
                    self.id,
                    __swan_budget,
                )?,
                name: ::swan_proto::shape::Complete::into_partial_value(
                    self.name,
                    __swan_budget,
                )?,
                nick: ::swan_proto::shape::Complete::into_partial_value(
                    self.nick,
                    __swan_budget,
                )?,
                admin: ::swan_proto::shape::Complete::into_partial_value(
                    self.admin,
                    __swan_budget,
                )?,
            })
        }
        fn into_partial_value(
            self,
            __swan_budget: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
        ) -> ::core::result::Result<
            ::core::option::Option<PartialUser>,
            ::swan_proto::error::CompleteError,
        > {
            ::swan_proto::shape::Complete::into_partial(self, __swan_budget)
                .map(::core::option::Option::Some)
        }
        fn complete(
            __swan_partial: PartialUser,
            __swan_budget: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
        ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
            ::core::result::Result::Ok(Self {
                id: ::swan_proto::narrow::complete_field::<
                    u32,
                    _,
                >(__swan_partial.id, "User.id", __swan_budget)?,
                name: ::swan_proto::narrow::complete_field::<
                    packvec::Utf8Bytes,
                    _,
                >(__swan_partial.name, "User.name", __swan_budget)?,
                nick: ::swan_proto::narrow::complete_field::<
                    Option<packvec::Utf8Bytes>,
                    _,
                >(__swan_partial.nick, "User.nick", __swan_budget)?,
                admin: ::swan_proto::narrow::complete_field::<
                    bool,
                    _,
                >(__swan_partial.admin, "User.admin", __swan_budget)?,
            })
        }
        fn complete_value(
            __swan_partial: PartialUser,
            __swan_budget: &mut ::swan_proto::limits::Budget<::swan_proto::alloc::Global>,
        ) -> ::core::result::Result<Self, ::swan_proto::error::CompleteError> {
            <Self as ::swan_proto::shape::Complete<
                ::swan_proto::alloc::Global,
            >>::complete(__swan_partial, __swan_budget)
        }
    }
    ::swan_proto::message_parts! {
        [] User, PartialUser { id, name, nick, admin }
    }
    impl ::swan_proto::shape::Keep<UserSelector> for PartialUser {
        fn keep(
            &mut self,
            __swan_selector: &UserSelector,
            __swan_budget: &mut ::swan_proto::limits::Budget,
        ) -> ::core::result::Result<(), ::swan_proto::error::KeepError> {
            ::swan_proto::narrow::keep_field(
                &mut self.id,
                __swan_selector.want_id(),
                __swan_budget,
            )?;
            ::swan_proto::narrow::keep_field(
                &mut self.name,
                __swan_selector.want_name(),
                __swan_budget,
            )?;
            ::swan_proto::narrow::keep_field(
                &mut self.nick,
                __swan_selector.want_nick(),
                __swan_budget,
            )?;
            ::swan_proto::narrow::keep_field(
                &mut self.admin,
                __swan_selector.want_admin(),
                __swan_budget,
            )?;
            ::core::result::Result::Ok(())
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
    #[allow(dead_code, non_snake_case)]
    impl<'a> PartialUserRef<'a> {
        /// Returns a copy of `id`.
        pub fn id(
            &self,
        ) -> ::core::option::Option<
            <u32 as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        > {
            self.id
        }
        /// Returns `id` by value, consuming `self`.
        pub fn into_id(
            self,
        ) -> ::core::option::Option<
            <u32 as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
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
            <packvec::Utf8Bytes as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        > {
            self.name
        }
        /// Returns `name` by value, consuming `self`.
        pub fn into_name(
            self,
        ) -> ::core::option::Option<
            <packvec::Utf8Bytes as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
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
            > as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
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
            > as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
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
            <bool as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
            >>::PartialRefValue<'a>,
        > {
            self.admin
        }
        /// Returns `admin` by value, consuming `self`.
        pub fn into_admin(
            self,
        ) -> ::core::option::Option<
            <bool as ::swan_proto::shape::Shape<
                ::swan_proto::sheer::Sheer,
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
                __swan_meta: ::core::clone::Clone::clone(&self.__swan_meta),
            }
        }
    }
    impl ::core::fmt::Debug for PartialUserRef<'_> {
        fn fmt(&self, __swan_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut __swan_d = __swan_f.debug_struct("PartialUserRef");
            __swan_d.field("id", &self.id);
            __swan_d.field("name", &self.name);
            __swan_d.field("nick", &self.nick);
            __swan_d.field("admin", &self.admin);
            __swan_d.finish()
        }
    }
    impl ::swan_proto::shape::Keep<UserSelector> for PartialUserRef<'_> {
        fn keep(
            &mut self,
            __swan_selector: &UserSelector,
            __swan_budget: &mut ::swan_proto::limits::Budget,
        ) -> ::core::result::Result<(), ::swan_proto::error::KeepError> {
            ::swan_proto::narrow::keep_field(
                &mut self.id,
                __swan_selector.want_id(),
                __swan_budget,
            )?;
            ::swan_proto::narrow::keep_field(
                &mut self.name,
                __swan_selector.want_name(),
                __swan_budget,
            )?;
            ::swan_proto::narrow::keep_field(
                &mut self.nick,
                __swan_selector.want_nick(),
                __swan_budget,
            )?;
            ::swan_proto::narrow::keep_field(
                &mut self.admin,
                __swan_selector.want_admin(),
                __swan_budget,
            )?;
            ::core::result::Result::Ok(())
        }
    }
    impl ::swan_proto::shape::IntoOwnedShape<::swan_proto::sheer::Sheer, PartialUser>
    for PartialUserRef<'_> {
        fn to_owned_shape(
            &self,
            __swan_cx: &mut ::swan_proto::context::DecodeCx<
                '_,
                ::swan_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<PartialUser, ::swan_proto::error::DecodeError> {
            ::core::result::Result::Ok(PartialUser {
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
        pub const __swan_equiv_shapes: ::core::primitive::bool = true;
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
                    __swan_sel.want_name(),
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
                    __swan_sel.want_nick(),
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
                    __swan_sel.want_admin(),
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
    ) -> ::core::option::Option<(UserIndex, ::swan_proto::sheer::field::Form)> {
        const __swan_head_value_0: ::core::primitive::u32 = __swan_head_0.identifier();
        const __swan_head_value_1: ::core::primitive::u32 = __swan_head_1.identifier();
        const __swan_head_value_2: ::core::primitive::u32 = __swan_head_2.identifier();
        const __swan_head_value_3: ::core::primitive::u32 = __swan_head_3.identifier();
        match __swan_key.identifier() {
            __swan_head_value_0 => {
                ::core::option::Option::Some((
                    UserIndex::Id,
                    ::swan_proto::sheer::field::Form::Value,
                ))
            }
            __swan_head_value_1 => {
                ::core::option::Option::Some((
                    UserIndex::Name,
                    ::swan_proto::sheer::field::Form::Value,
                ))
            }
            __swan_head_value_2 => {
                ::core::option::Option::Some((
                    UserIndex::Nick,
                    ::swan_proto::sheer::field::Form::Value,
                ))
            }
            __swan_head_value_3 => {
                ::core::option::Option::Some((
                    UserIndex::Admin,
                    ::swan_proto::sheer::field::Form::Value,
                ))
            }
            _ => {
                ::swan_proto::sheer::field::null_element(
                    __swan_key,
                    <User as ::swan_proto::shape::Message>::TAGS,
                    UserIndex::at,
                )
            }
        }
    }
    impl ::swan_proto::sheer::fetch::RetainField<UserSelector> for UserIndex {
        fn remove(&self, __swan_selector: &mut UserSelector) {
            __swan_selector.remove(*self);
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl UserSelector {
        /// Retains `id` when the future resolves to `true`.
        pub fn retain_id<
            __SwanE,
            __SwanF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                >,
        >(
            self,
            __swan_future: __SwanF,
        ) -> UserRetain<
            ::swan_proto::sheer::fetch::More<
                ::swan_proto::sheer::fetch::Nil,
                __SwanF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            UserRetain {
                selector: self,
                pending: ::swan_proto::sheer::fetch::Nil,
            }
                .retain_id(__swan_future)
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl<__SwanP> UserRetain<__SwanP> {
        /// Retains `id` when the future resolves to `true`.
        pub fn retain_id<
            __SwanE,
            __SwanF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                >,
        >(
            self,
            __swan_future: __SwanF,
        ) -> UserRetain<
            ::swan_proto::sheer::fetch::More<
                __SwanP,
                __SwanF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            let __swan_field = UserIndex::Id;
            let __swan_enabled = self.selector.contains(__swan_field);
            UserRetain {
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
    #[allow(dead_code, non_snake_case)]
    impl UserSelector {
        /// Retains `name` when the future resolves to `true`.
        pub fn retain_name<
            __SwanE,
            __SwanF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                >,
        >(
            self,
            __swan_future: __SwanF,
        ) -> UserRetain<
            ::swan_proto::sheer::fetch::More<
                ::swan_proto::sheer::fetch::Nil,
                __SwanF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            UserRetain {
                selector: self,
                pending: ::swan_proto::sheer::fetch::Nil,
            }
                .retain_name(__swan_future)
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl<__SwanP> UserRetain<__SwanP> {
        /// Retains `name` when the future resolves to `true`.
        pub fn retain_name<
            __SwanE,
            __SwanF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                >,
        >(
            self,
            __swan_future: __SwanF,
        ) -> UserRetain<
            ::swan_proto::sheer::fetch::More<
                __SwanP,
                __SwanF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            let __swan_field = UserIndex::Name;
            let __swan_enabled = self.selector.contains(__swan_field);
            UserRetain {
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
    #[allow(dead_code, non_snake_case)]
    impl UserSelector {
        /// Retains `nick` when the future resolves to `true`.
        pub fn retain_nick<
            __SwanE,
            __SwanF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                >,
        >(
            self,
            __swan_future: __SwanF,
        ) -> UserRetain<
            ::swan_proto::sheer::fetch::More<
                ::swan_proto::sheer::fetch::Nil,
                __SwanF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            UserRetain {
                selector: self,
                pending: ::swan_proto::sheer::fetch::Nil,
            }
                .retain_nick(__swan_future)
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl<__SwanP> UserRetain<__SwanP> {
        /// Retains `nick` when the future resolves to `true`.
        pub fn retain_nick<
            __SwanE,
            __SwanF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                >,
        >(
            self,
            __swan_future: __SwanF,
        ) -> UserRetain<
            ::swan_proto::sheer::fetch::More<
                __SwanP,
                __SwanF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            let __swan_field = UserIndex::Nick;
            let __swan_enabled = self.selector.contains(__swan_field);
            UserRetain {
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
    #[allow(dead_code, non_snake_case)]
    impl UserSelector {
        /// Retains `admin` when the future resolves to `true`.
        pub fn retain_admin<
            __SwanE,
            __SwanF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                >,
        >(
            self,
            __swan_future: __SwanF,
        ) -> UserRetain<
            ::swan_proto::sheer::fetch::More<
                ::swan_proto::sheer::fetch::Nil,
                __SwanF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            UserRetain {
                selector: self,
                pending: ::swan_proto::sheer::fetch::Nil,
            }
                .retain_admin(__swan_future)
        }
    }
    #[allow(dead_code, non_snake_case)]
    impl<__SwanP> UserRetain<__SwanP> {
        /// Retains `admin` when the future resolves to `true`.
        pub fn retain_admin<
            __SwanE,
            __SwanF: ::core::future::Future<
                    Output = ::core::result::Result<::core::primitive::bool, __SwanE>,
                >,
        >(
            self,
            __swan_future: __SwanF,
        ) -> UserRetain<
            ::swan_proto::sheer::fetch::More<
                __SwanP,
                __SwanF,
                ::core::primitive::bool,
                UserIndex,
            >,
        > {
            let __swan_field = UserIndex::Admin;
            let __swan_enabled = self.selector.contains(__swan_field);
            UserRetain {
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
    impl<__SwanP> UserRetain<__SwanP> {
        /// Runs the pending retain checks and returns the resulting selector.
        pub fn join<__SwanE>(
            self,
        ) -> ::swan_proto::sheer::fetch::RetainJoin<UserSelector, __SwanP, __SwanE>
        where
            __SwanP: ::swan_proto::sheer::fetch::Runs<__SwanE>
                + ::swan_proto::sheer::fetch::Retains<UserSelector>,
        {
            ::swan_proto::sheer::fetch::retain_join(self.selector, self.pending)
        }
    }
    impl ::swan_proto::sheer::Whole for User {
        type Selector = UserSelector;
    }
    impl ::swan_proto::sheer::WriteFields<UserSelector> for User {
        fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
            &self,
            __swan_sel: &UserSelector,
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
                    __swan_sel.want_id(),
                )?;
            __swan_to
                .field::<
                    ::swan_proto::marker::StringMarker,
                    _,
                >(
                    &__swan_head_1,
                    ::core::option::Option::Some(__swan_slot_1),
                    __swan_sel.want_name(),
                )?;
            __swan_to
                .field::<
                    ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                    _,
                >(
                    &__swan_head_2,
                    ::core::option::Option::Some(__swan_slot_2),
                    __swan_sel.want_nick(),
                )?;
            __swan_to
                .field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(
                    &__swan_head_3,
                    ::core::option::Option::Some(__swan_slot_3),
                    __swan_sel.want_admin(),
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
                UserIndex::Id => {
                    __swan_record
                        .value::<
                            ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                            _,
                        >(&mut __swan_slot_0)
                }
                UserIndex::Name => {
                    __swan_record
                        .value::<
                            ::swan_proto::marker::StringMarker,
                            _,
                        >(&mut __swan_slot_1)
                }
                UserIndex::Nick => {
                    __swan_record
                        .value::<
                            ::swan_proto::marker::NullMarker<
                                ::swan_proto::marker::StringMarker,
                            >,
                            _,
                        >(&mut __swan_slot_2)
                }
                UserIndex::Admin => {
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
    impl ::swan_proto::sheer::Whole for PartialUser {
        type Selector = UserSelector;
    }
    impl ::swan_proto::sheer::WriteFields<UserSelector> for PartialUser {
        fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
            &self,
            __swan_sel: &UserSelector,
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
                >(&__swan_head_0, __swan_slot_0.as_ref(), __swan_sel.want_id())?;
            __swan_to
                .field::<
                    ::swan_proto::marker::StringMarker,
                    _,
                >(&__swan_head_1, __swan_slot_1.as_ref(), __swan_sel.want_name())?;
            __swan_to
                .field::<
                    ::swan_proto::marker::StringMarker,
                    _,
                >(&__swan_head_2, __swan_slot_2.as_ref(), __swan_sel.want_nick())?;
            __swan_to
                .field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(&__swan_head_3, __swan_slot_3.as_ref(), __swan_sel.want_admin())?;
            ::core::result::Result::Ok(())
        }
    }
    impl<'__swan_de> ::swan_proto::sheer::PartialDecodeBody<'__swan_de, UserSelector>
    for PartialUser {
        fn partial_decode_body(
            __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
            __swan_sel: &UserSelector,
            __swan_cx: &mut ::swan_proto::context::DecodeCx<
                '_,
                ::swan_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
            <Self as ::swan_proto::sheer::PartialDecodeBody<
                '__swan_de,
                UserSelector,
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
            __swan_sel: &UserSelector,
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
                    UserIndex::Id => {
                        __swan_record
                            .value_through::<
                                ::swan_proto::sheer::SingleOf<::core::primitive::u32>,
                                _,
                            >(&mut self.id, __swan_sel.want_id())
                    }
                    UserIndex::Name => {
                        __swan_record
                            .value_through::<
                                ::swan_proto::marker::StringMarker,
                                _,
                            >(&mut self.name, __swan_sel.want_name())
                    }
                    UserIndex::Nick => {
                        __swan_record
                            .value_through::<
                                ::swan_proto::marker::StringMarker,
                                _,
                            >(&mut self.nick, __swan_sel.want_nick())
                    }
                    UserIndex::Admin => {
                        __swan_record
                            .value_through::<
                                ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                                _,
                            >(&mut self.admin, __swan_sel.want_admin())
                    }
                },
            )?;
            ::core::result::Result::Ok(self)
        }
    }
    impl ::swan_proto::sheer::Whole for UserRef<'_> {
        type Selector = UserSelector;
    }
    impl ::swan_proto::sheer::WriteFields<UserSelector> for UserRef<'_> {
        fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
            &self,
            __swan_sel: &UserSelector,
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
                    __swan_sel.want_id(),
                )?;
            __swan_to
                .field::<
                    ::swan_proto::marker::StringMarker,
                    _,
                >(
                    &__swan_head_1,
                    ::core::option::Option::Some(__swan_slot_1),
                    __swan_sel.want_name(),
                )?;
            __swan_to
                .field::<
                    ::swan_proto::marker::NullMarker<::swan_proto::marker::StringMarker>,
                    _,
                >(
                    &__swan_head_2,
                    ::core::option::Option::Some(__swan_slot_2),
                    __swan_sel.want_nick(),
                )?;
            __swan_to
                .field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(
                    &__swan_head_3,
                    ::core::option::Option::Some(__swan_slot_3),
                    __swan_sel.want_admin(),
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
                    UserIndex::Id => __swan_record.value_ref::<u32>(&mut __swan_slot_0),
                    UserIndex::Name => {
                        __swan_record.value_ref::<packvec::Utf8Bytes>(&mut __swan_slot_1)
                    }
                    UserIndex::Nick => {
                        __swan_record
                            .value_ref::<Option<packvec::Utf8Bytes>>(&mut __swan_slot_2)
                    }
                    UserIndex::Admin => {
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
    impl ::swan_proto::sheer::Whole for PartialUserRef<'_> {
        type Selector = UserSelector;
    }
    impl ::swan_proto::sheer::WriteFields<UserSelector> for PartialUserRef<'_> {
        fn write_fields<__SwanP: ::swan_proto::sheer::Pass>(
            &self,
            __swan_sel: &UserSelector,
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
                >(&__swan_head_0, __swan_slot_0.as_ref(), __swan_sel.want_id())?;
            __swan_to
                .field::<
                    ::swan_proto::marker::StringMarker,
                    _,
                >(&__swan_head_1, __swan_slot_1.as_ref(), __swan_sel.want_name())?;
            __swan_to
                .field::<
                    ::swan_proto::marker::StringMarker,
                    _,
                >(&__swan_head_2, __swan_slot_2.as_ref(), __swan_sel.want_nick())?;
            __swan_to
                .field::<
                    ::swan_proto::sheer::SingleOf<::core::primitive::bool>,
                    _,
                >(&__swan_head_3, __swan_slot_3.as_ref(), __swan_sel.want_admin())?;
            ::core::result::Result::Ok(())
        }
    }
    impl<'__swan_de> ::swan_proto::sheer::PartialDecodeBody<'__swan_de, UserSelector>
    for PartialUserRef<'__swan_de> {
        const SINGLE_BODY: ::core::primitive::bool = true;
        #[allow(clippy::redundant_closure)]
        fn partial_decode_body(
            __swan_r: &mut ::swan_proto::sheer::Reader<'__swan_de>,
            __swan_sel: &UserSelector,
            __swan_cx: &mut ::swan_proto::context::DecodeCx<
                '_,
                ::swan_proto::sheer::Sheer,
            >,
        ) -> ::core::result::Result<Self, ::swan_proto::error::DecodeError> {
            let mut __swan_part = Self {
                id: ::core::option::Option::None,
                name: ::core::option::Option::None,
                nick: ::core::option::Option::None,
                admin: ::core::option::Option::None,
                __swan_meta: ::swan_proto::sheer::Meta::new(),
            };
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
                    UserIndex::Id => {
                        __swan_record
                            .value_ref_through::<
                                u32,
                            >(&mut __swan_part.id, __swan_sel.want_id())
                    }
                    UserIndex::Name => {
                        __swan_record
                            .value_ref_through::<
                                packvec::Utf8Bytes,
                            >(&mut __swan_part.name, __swan_sel.want_name())
                    }
                    UserIndex::Nick => {
                        __swan_record
                            .value_ref_through::<
                                Option<packvec::Utf8Bytes>,
                            >(&mut __swan_part.nick, __swan_sel.want_nick())
                    }
                    UserIndex::Admin => {
                        __swan_record
                            .value_ref_through::<
                                bool,
                            >(&mut __swan_part.admin, __swan_sel.want_admin())
                    }
                },
            )?;
            ::core::result::Result::Ok(__swan_part)
        }
    }
    ::swan_proto::sheer_codec! {
        message[] User; shape[] '__swan_a User = PartialUser, UserRef < '__swan_a >,
        PartialUserRef < '__swan_a >; read['__swan_a] '__swan_a User as User; write[]
        PartialUser as User; read_part['__swan_a] '__swan_a PartialUser as User;
        write['__swan_a] UserRef < '__swan_a > as User; read['__swan_a] '__swan_a UserRef
        < '__swan_a > as User; write['__swan_a] PartialUserRef < '__swan_a > as User;
        read_part['__swan_a] '__swan_a PartialUserRef < '__swan_a > as User;
    }
};
impl ::swan_proto::marker::Wire<fixture::Json>
for ::swan_proto::marker::ObjectMarker<User> {
    const WIRE_TYPE: Option<()> = Some(());
}
impl ::swan_proto::codec::Encode<fixture::Json, ::swan_proto::marker::ObjectMarker<User>>
for User {
    fn encoded_len(
        &self,
        cx: &mut ::swan_proto::context::SizeCx<'_, fixture::Json>,
    ) -> usize {
        let mut output = String::new();
        let mut write = ::swan_proto::context::WriteCx::new(cx.context());
        <Self as ::swan_proto::codec::Encode<
            fixture::Json,
            ::swan_proto::marker::ObjectMarker<User>,
        >>::encode(self, &mut output, &mut write)
            .expect("text writer");
        output.len()
    }
    fn encode(
        &self,
        out: &mut String,
        cx: &mut ::swan_proto::context::WriteCx<'_, fixture::Json>,
    ) -> Result<(), ::swan_proto::error::EncodeError> {
        out.push('{');
        out.push_str("\"admin\":");
        out.push_str(if self.admin { "1" } else { "0" });
        out.push_str(",\"nick\":");
        match self.nick.as_ref() {
            Some(value) => {
                <str as ::swan_proto::codec::Encode<
                    fixture::Json,
                    ::swan_proto::marker::StringMarker,
                >>::encode(value.as_str(), out, cx)?
            }
            None => out.push_str("null"),
        }
        out.push_str(",\"name\":");
        <str as ::swan_proto::codec::Encode<
            fixture::Json,
            ::swan_proto::marker::StringMarker,
        >>::encode(self.name.as_str(), out, cx)?;
        out.push_str(",\"id\":");
        <::core::primitive::u32 as ::swan_proto::codec::Encode<
            fixture::Json,
            ::swan_proto::marker::ScalarMarker<::core::primitive::u32, fixture::Number>,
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
impl<'de> ::swan_proto::codec::Entries<'de, fixture::Json> for __TextSinkUser {
    fn begin(
        &mut self,
        _: Option<usize>,
        _: usize,
        _: &mut ::swan_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<(), ::swan_proto::error::DecodeError> {
        Ok(())
    }
    fn key(
        &mut self,
        r: &mut fixture::Reader<'de>,
        cx: &mut ::swan_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<(), ::swan_proto::error::DecodeError> {
        self.at = <fixture::Json as ::swan_proto::flavor::Flavor>::offset(r);
        let key = <&str as ::swan_proto::codec::Decode<
            'de,
            fixture::Json,
            ::swan_proto::marker::StringMarker,
        >>::decode(r, cx)?;
        self.key = match key {
            "id" => Some(0usize),
            "name" => Some(1usize),
            "nick" => Some(2usize),
            "admin" => Some(3usize),
            _ => {
                return Err(
                    ::swan_proto::error::DecodeError::new(
                        ::swan_proto::error::DecodeErrorKind::UnknownField,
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
        cx: &mut ::swan_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<(), ::swan_proto::error::DecodeError> {
        let at = <fixture::Json as ::swan_proto::flavor::Flavor>::offset(r);
        match self.key.take() {
            Some(0usize) => {
                if self.__slot_0.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::swan_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::swan_proto::error::DecodeError::new(
                            ::swan_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_0 = Some(
                    <u32 as ::swan_proto::codec::Decode<
                        'de,
                        fixture::Json,
                        ::swan_proto::marker::ScalarMarker<u32, fixture::Number>,
                    >>::decode(r, cx)?,
                );
                Ok(())
            }
            Some(1usize) => {
                if self.__slot_1.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::swan_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::swan_proto::error::DecodeError::new(
                            ::swan_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_1 = Some({
                    let text = <&str as ::swan_proto::codec::Decode<
                        'de,
                        fixture::Json,
                        ::swan_proto::marker::StringMarker,
                    >>::decode(r, cx)?;
                    <packvec::Utf8Bytes as TestText>::read(text, at, cx)?
                });
                Ok(())
            }
            Some(2usize) => {
                if self.__slot_2.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::swan_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::swan_proto::error::DecodeError::new(
                            ::swan_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_2 = Some({
                    let text = <&str as ::swan_proto::codec::Decode<
                        'de,
                        fixture::Json,
                        ::swan_proto::marker::StringMarker,
                    >>::decode(r, cx)?;
                    <Option<packvec::Utf8Bytes> as TestText>::read(text, at, cx)?
                });
                Ok(())
            }
            Some(3usize) => {
                if self.__slot_3.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::swan_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::swan_proto::error::DecodeError::new(
                            ::swan_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_3 = Some(
                    match <u32 as ::swan_proto::codec::Decode<
                        'de,
                        fixture::Json,
                        ::swan_proto::marker::ScalarMarker<u32, fixture::Number>,
                    >>::decode(r, cx)? {
                        0 => false,
                        1 => true,
                        _ => {
                            return Err(
                                ::swan_proto::error::DecodeError::new(
                                    ::swan_proto::error::DecodeErrorKind::Rejected(
                                        ::swan_proto::error::Rejected::new("boolean"),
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
                    ::swan_proto::error::DecodeError::new(
                        ::swan_proto::error::DecodeErrorKind::UnknownField,
                        self.at,
                    ),
                )
            }
        }
    }
    fn null(
        &mut self,
        _: usize,
        cx: &mut ::swan_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<(), ::swan_proto::error::DecodeError> {
        match self.key.take() {
            Some(0usize) => {
                Err(
                    ::swan_proto::error::DecodeError::new(
                        ::swan_proto::error::DecodeErrorKind::UnexpectedNull,
                        self.at,
                    ),
                )
            }
            Some(1usize) => {
                Err(
                    ::swan_proto::error::DecodeError::new(
                        ::swan_proto::error::DecodeErrorKind::UnexpectedNull,
                        self.at,
                    ),
                )
            }
            Some(2usize) => {
                if self.__slot_2.is_some()
                    && matches!(
                        cx.context().duplicates(),
                        ::swan_proto::context::DuplicateFieldPolicy::Refuse
                    )
                {
                    return Err(
                        ::swan_proto::error::DecodeError::new(
                            ::swan_proto::error::DecodeErrorKind::DuplicateField,
                            self.at,
                        ),
                    );
                }
                self.__slot_2 = Some(None);
                Ok(())
            }
            Some(3usize) => {
                Err(
                    ::swan_proto::error::DecodeError::new(
                        ::swan_proto::error::DecodeErrorKind::UnexpectedNull,
                        self.at,
                    ),
                )
            }
            _ => {
                Err(
                    ::swan_proto::error::DecodeError::new(
                        ::swan_proto::error::DecodeErrorKind::UnknownField,
                        self.at,
                    ),
                )
            }
        }
    }
}
impl<
    'de,
> ::swan_proto::codec::Decode<
    'de,
    fixture::Json,
    ::swan_proto::marker::ObjectMarker<User>,
> for User {
    fn decode(
        r: &mut fixture::Reader<'de>,
        cx: &mut ::swan_proto::context::DecodeCx<'_, fixture::Json>,
    ) -> Result<Self, ::swan_proto::error::DecodeError> {
        let at = <fixture::Json as ::swan_proto::flavor::Flavor>::offset(r);
        let mut sink = __TextSinkUser::default();
        <fixture::Json as ::swan_proto::flavor::Flavor>::read_map::<
            ::swan_proto::marker::StringMarker,
            ::swan_proto::marker::StringMarker,
            _,
            _,
        >(r, &mut sink, cx)?;
        Ok(User {
            id: sink
                .__slot_0
                .ok_or(
                    ::swan_proto::error::DecodeError::new(
                        ::swan_proto::error::DecodeErrorKind::MissingField("User.id"),
                        at,
                    ),
                )?,
            name: sink
                .__slot_1
                .ok_or(
                    ::swan_proto::error::DecodeError::new(
                        ::swan_proto::error::DecodeErrorKind::MissingField("User.name"),
                        at,
                    ),
                )?,
            nick: sink.__slot_2.unwrap_or(None),
            admin: sink
                .__slot_3
                .ok_or(
                    ::swan_proto::error::DecodeError::new(
                        ::swan_proto::error::DecodeErrorKind::MissingField("User.admin"),
                        at,
                    ),
                )?,
        })
    }
}
