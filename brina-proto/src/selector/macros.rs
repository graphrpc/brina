/// Writes the index and the selector of a message.
///
/// ```ignore
/// brina_proto::message_selector! {
///   /// What is wanted of a [`User`].
///   pub UserSelector [] UserIndex 1 {
///     id want_id set_id: <u32 as Selectable>::Selector = Id 0,
///     address want_address set_address: <Address as Selectable>::Selector = Address 4,
///   }
/// }
/// ```
///
/// - `[S]` stands there for a message with a type parameter, and `S` is the selector of that. `[S, R]`
///   is for two. Give it each parameter, also one that no line names. Without `; A`, a generic
///   selector reads under `Global` alone, even when every type argument is `()`. An allocator-generic
///   message takes all of its memory from its allocator, so any generic field message it holds must
///   carry `; A` as well.
/// - `[; A]` or `[S; A]` adds an allocator parameter `A: Allocator + Clone = Global` for the boxes of
///   nested parts. Each field line then names both `set_*` (over `Global`) and `set_*_in` (over `A`).
///   Leave `; A` out when no field holds a boxed part. Every concrete field selector in a `[; A]` or
///   `[S; A]` message must take `A` or hold no `Global`-only boxes (a leaf, an `inside` selector, or
///   a non-generic selector whose fields hold none); a `Global`-only selector (including an
///   allocator-free `[S]` selector) cannot stand inside an allocator-generic selector.
/// - `inside` in front of the visibility holds this selector in place inside its holder
///   ([`InPlace`](crate::selector::InPlace)) rather than behind a pointer
///   ([`Part`](crate::selector::Part)). It takes `[]` alone (no type parameters and no allocator
///   parameter): only a concrete message that owns no memory may say so, and a message with a type
///   parameter goes the ordinary way.
/// - The number behind the index is that of the bytes in the set of places: `n / 8 + 1` for `n`
///   places, the reserved ones counted.
/// - Each line has the name of a field, those of its methods, the selector of its type, and its
///   variant and its place. The places ascend, because the bytes of a selector follow them. In
///   another order this does not compile.
///
/// Nobody has to say which field is a leaf.
///
/// The word `tagged` in front of the visibility (or `inside`) says that the message has declared its
/// tags, and writes what is needed to send and receive the selector. Leave it out for a message whose
/// tags nobody declared: a place is only a position in the source there, so nobody may send it. The
/// word names no flavor, because the bytes of a selector are the same under each.
///
/// The derive calls it, and the two are released in one step. So it can change in any release.
#[doc(hidden)]
#[macro_export]
macro_rules! message_selector {
  (
    $(#[$meta:meta])*
    tagged inside $vis:vis $name:ident [] $index:ident $bytes:literal { $($fields:tt)* }
  ) => {
    $crate::message_selector! {
      @no_alloc $(#[$meta])* inside $vis $name [] $index $bytes { $($fields)* }
    }
    $crate::message_selector! { @in_place { $($fields)* } }
    $crate::message_selector! {
      @wire_no_alloc $name [] $index $bytes { $($fields)* }
    }
  };
  (
    $(#[$meta:meta])*
    tagged $vis:vis $name:ident [$($s:ident),* $(,)?; $a:ident] $index:ident $bytes:literal { $($fields:tt)* }
  ) => {
    $crate::message_selector! {
      @with_alloc $(#[$meta])* behind $vis $name [$($s),*; $a] $index $bytes { $($fields)* }
    }
    $crate::message_selector! {
      @wire_with_alloc $name [$($s),*; $a] $index $bytes { $($fields)* }
    }
  };
  (
    $(#[$meta:meta])*
    tagged $vis:vis $name:ident [$($s:ident),* $(,)?] $index:ident $bytes:literal { $($fields:tt)* }
  ) => {
    $crate::message_selector! {
      @no_alloc $(#[$meta])* behind $vis $name [$($s),*] $index $bytes { $($fields)* }
    }
    $crate::message_selector! {
      @wire_no_alloc $name [$($s),*] $index $bytes { $($fields)* }
    }
  };
  (
    $(#[$meta:meta])*
    inside $vis:vis $name:ident [] $index:ident $bytes:literal { $($fields:tt)* }
  ) => {
    $crate::message_selector! {
      @no_alloc $(#[$meta])* inside $vis $name [] $index $bytes { $($fields)* }
    }
    $crate::message_selector! { @in_place { $($fields)* } }
  };
  (
    $(#[$meta:meta])*
    $vis:vis $name:ident [$($s:ident),* $(,)?; $a:ident] $index:ident $bytes:literal { $($fields:tt)* }
  ) => {
    $crate::message_selector! {
      @with_alloc $(#[$meta])* behind $vis $name [$($s),*; $a] $index $bytes { $($fields)* }
    }
  };
  (
    $(#[$meta:meta])*
    $vis:vis $name:ident [$($s:ident),* $(,)?] $index:ident $bytes:literal { $($fields:tt)* }
  ) => {
    $crate::message_selector! {
      @no_alloc $(#[$meta])* behind $vis $name [$($s),*] $index $bytes { $($fields)* }
    }
  };
  (
    @in_place {
      $($field:ident $want:ident $set:ident: $part:ty = $variant:ident $place:literal),* $(,)?
    }
  ) => {
    // A selector that stands in place takes no box, so each of its fields stands in place too.
    #[allow(deprecated)]
    const _: () = {
      fn __brina_in_place<__BrinaS, __BrinaA>()
      where
        __BrinaS: $crate::selector::Selector,
        __BrinaA: $crate::alloc::Allocator + ::core::clone::Clone,
        <__BrinaS as $crate::selector::Selector>::Held<$crate::alloc::Global>:
          $crate::selector::Hold<__BrinaS, __BrinaA>,
      {
      }

      #[allow(dead_code)]
      fn __brina_each<__BrinaA: $crate::alloc::Allocator + ::core::clone::Clone>() {
        $(__brina_in_place::<$part, __BrinaA>();)*
      }
    };
  };
  (@held behind) => {
    type Held<__BrinaHeldAlloc: $crate::alloc::Allocator + ::core::clone::Clone> =
      $crate::selector::Part<Self, __BrinaHeldAlloc>;
  };
  (@held inside) => {
    type Held<__BrinaHeldAlloc: $crate::alloc::Allocator + ::core::clone::Clone> =
      $crate::selector::InPlace<Self>;
  };
  (
    @index $vis:vis $name:ident $index:ident $bytes:literal {
      $($field:ident $variant:ident $place:literal),*
    }
  ) => {
    #[doc = ::core::concat!("A field that a [`", ::core::stringify!($name), "`] can name, by its place.")]
    #[allow(non_camel_case_types, clippy::enum_variant_names)]
    #[derive(
      ::core::fmt::Debug,
      ::core::clone::Clone,
      ::core::marker::Copy,
      ::core::cmp::PartialEq,
      ::core::cmp::Eq,
      ::core::cmp::PartialOrd,
      ::core::cmp::Ord,
      ::core::hash::Hash,
    )]
    $vis enum $index {
      $(
        #[doc = ::core::concat!("The field `", ::core::stringify!($field), "`.")]
        $variant = $place,
      )*
    }

    // A message can be private, and then nobody else can use what it does not.
    #[allow(dead_code)]
    impl $index {
      /// Its place: the rank of its tag among all the tags of the message, from 0.
      #[inline]
      pub const fn place(self) -> ::core::primitive::u32 {
        match self {
          $(Self::$variant => $place,)*
        }
      }

      /// The field at this place.
      #[inline]
      pub const fn at(place: ::core::primitive::u32) -> ::core::option::Option<Self> {
        match place {
          $($place => ::core::option::Option::Some(Self::$variant),)*
          _ => ::core::option::Option::None,
        }
      }
    }

    impl ::core::convert::From<$index> for ::core::primitive::u32 {
      #[inline]
      fn from(__brina_field: $index) -> Self {
        __brina_field.place()
      }
    }

    impl $crate::selector::Place for $index {
      const PLACES: ::core::primitive::u32 = $crate::selector::behind_the_last(&[$($place),*]);
    }

    const _: () = $crate::selector::check_places(&[$($place),*], $bytes);
  };
  (
    @wire_no_alloc $name:ident [$($s:ident),*] $index:ident $bytes:literal {
      $($field:ident $want:ident $set:ident: $part:ty = $variant:ident $place:literal),* $(,)?
    }
  ) => {
    impl<$($s: $crate::sheer::selector::WireSelector),*> $crate::sheer::selector::WireSelector
      for $name<$($s),*>
    {
      #[inline]
      fn encoded_len(&self) -> ::core::primitive::usize {
        $crate::sheer::selector::message_len::<$bytes, Self>(self)
      }

      #[inline]
      fn write(
        &self,
        out: &mut $crate::sheer::Out<'_>,
      ) -> ::core::result::Result<(), $crate::error::EncodeError> {
        $crate::sheer::selector::write_message::<$bytes, Self>(self, out)
      }

      #[inline]
      fn says_nothing(&self) -> ::core::primitive::bool {
        $crate::sheer::selector::message_says_nothing::<$bytes, Self>(self)
      }
    }

    impl<$($s: $crate::sheer::selector::WireSelector),*> $crate::sheer::selector::Fields<$bytes>
      for $name<$($s),*>
    {
      #[inline]
      fn places(&self) -> impl ::core::iter::Iterator<Item = ::core::primitive::u32> {
        self.__places.iter()
      }

      fn each<__BrinaV: $crate::sheer::selector::Visit>(
        &self,
        visit: &mut __BrinaV,
      ) -> ::core::result::Result<(), __BrinaV::Stop> {
        $(visit.field(self.$want())?;)*
        let _ = visit;
        ::core::result::Result::Ok(())
      }
    }

    $crate::message_selector! {
      @wire_read_no_alloc $name [$($s),*] $index $bytes {
        $($field $want $set: $part = $variant $place),*
      }
    }
  };
  (
    @wire_read_no_alloc $name:ident [] $index:ident $bytes:literal {
      $($field:ident $want:ident $set:ident: $part:ty = $variant:ident $place:literal),* $(,)?
    }
  ) => {
    #[allow(deprecated)]
    impl<__BrinaHeldAlloc: $crate::alloc::Allocator + ::core::clone::Clone>
      $crate::sheer::selector::ReadSelector<__BrinaHeldAlloc> for $name
    where
      $(
        <$part as $crate::selector::Selector>::Held<$crate::alloc::Global>:
          $crate::selector::Hold<$part, __BrinaHeldAlloc>,
        __BrinaHeldAlloc: $crate::sheer::selector::SameAlloc<
          <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
            as $crate::selector::ReadAlloc>::Target<__BrinaHeldAlloc>,
        >,
      )*
    {
      #[inline]
      fn read(
        &mut self,
        __brina_r: &mut $crate::sheer::Reader<'_>,
        unknown: &mut $crate::sheer::selector::UnknownPart<__BrinaHeldAlloc>,
        __brina_cx: &mut $crate::context::DecodeCx<'_, $crate::sheer::Sheer, __BrinaHeldAlloc>,
      ) -> ::core::result::Result<(), $crate::error::DecodeError> {
        $crate::sheer::selector::read_message::<$bytes, Self, __BrinaHeldAlloc>(
          self, __brina_r, unknown, __brina_cx,
        )
      }
    }

    #[allow(deprecated)]
    impl<__BrinaHeldAlloc: $crate::alloc::Allocator + ::core::clone::Clone>
      $crate::sheer::selector::ReadFields<$bytes, __BrinaHeldAlloc> for $name
    where
      $(
        <$part as $crate::selector::Selector>::Held<$crate::alloc::Global>:
          $crate::selector::Hold<$part, __BrinaHeldAlloc>,
        __BrinaHeldAlloc: $crate::sheer::selector::SameAlloc<
          <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
            as $crate::selector::ReadAlloc>::Target<__BrinaHeldAlloc>,
        >,
      )*
    {
      #[inline]
      fn knows(place: ::core::primitive::u32) -> ::core::primitive::bool {
        let _ = place;
        false $(|| place == $place)*
      }

      fn clear(&mut self) {
        self.__places = $crate::selector::Places::NONE;
        $(self.$field = <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
          as $crate::selector::Held<$part>>::WHOLE;)*
      }

      fn insert_place(&mut self, place: ::core::primitive::u32) -> ::core::primitive::bool {
        $(if place == $place {
          self.insert($index::$variant);
          return true;
        })*
        let _ = place;
        false
      }

      // The part is read where it stays. One in which nothing is known is held as it is, and the field
      // stays wanted.
      fn read_part(
        &mut self,
        place: ::core::primitive::u32,
        __brina_r: &mut $crate::sheer::Reader<'_>,
        unknown: &mut $crate::sheer::selector::UnknownPart<__BrinaHeldAlloc>,
        __brina_cx: &mut $crate::context::DecodeCx<'_, $crate::sheer::Sheer, __BrinaHeldAlloc>,
      ) -> ::core::result::Result<::core::primitive::bool, $crate::error::DecodeError> {
        $(if place == $place {
          <__BrinaHeldAlloc as $crate::sheer::selector::SameAlloc<
            <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
              as $crate::selector::ReadAlloc>::Target<__BrinaHeldAlloc>,
          >>::read_held::<$part, _>(&mut self.$field, __brina_r, unknown, __brina_cx)?;
          self.__places = self.__places.with($place);
          return ::core::result::Result::Ok(true);
        })*
        let _ = (place, __brina_r, unknown, __brina_cx);
        ::core::result::Result::Ok(false)
      }
    }
  };
  (
    @wire_read_no_alloc $name:ident [$($s:ident),+] $index:ident $bytes:literal {
      $($field:ident $want:ident $set:ident: $part:ty = $variant:ident $place:literal),* $(,)?
    }
  ) => {
    impl<$($s: $crate::sheer::selector::ReadSelector<$crate::alloc::Global>),+>
      $crate::sheer::selector::ReadSelector<$crate::alloc::Global> for $name<$($s),+>
    {
      #[inline]
      fn read(
        &mut self,
        __brina_r: &mut $crate::sheer::Reader<'_>,
        unknown: &mut $crate::sheer::selector::UnknownPart<$crate::alloc::Global>,
        __brina_cx: &mut $crate::context::DecodeCx<'_, $crate::sheer::Sheer, $crate::alloc::Global>,
      ) -> ::core::result::Result<(), $crate::error::DecodeError> {
        $crate::sheer::selector::read_message::<$bytes, Self, $crate::alloc::Global>(
          self, __brina_r, unknown, __brina_cx,
        )
      }
    }

    #[allow(deprecated)]
    impl<$($s: $crate::sheer::selector::ReadSelector<$crate::alloc::Global>),+>
      $crate::sheer::selector::ReadFields<$bytes, $crate::alloc::Global> for $name<$($s),+>
    {
      #[inline]
      fn knows(place: ::core::primitive::u32) -> ::core::primitive::bool {
        let _ = place;
        false $(|| place == $place)*
      }

      fn clear(&mut self) {
        self.__places = $crate::selector::Places::NONE;
        $(self.$field = <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
          as $crate::selector::Held<$part>>::WHOLE;)*
      }

      fn insert_place(&mut self, place: ::core::primitive::u32) -> ::core::primitive::bool {
        $(if place == $place {
          self.insert($index::$variant);
          return true;
        })*
        let _ = place;
        false
      }

      // The part is read where it stays. One in which nothing is known is held as it is, and the field
      // stays wanted.
      fn read_part(
        &mut self,
        place: ::core::primitive::u32,
        __brina_r: &mut $crate::sheer::Reader<'_>,
        unknown: &mut $crate::sheer::selector::UnknownPart<$crate::alloc::Global>,
        __brina_cx: &mut $crate::context::DecodeCx<'_, $crate::sheer::Sheer, $crate::alloc::Global>,
      ) -> ::core::result::Result<::core::primitive::bool, $crate::error::DecodeError> {
        $(if place == $place {
          <$part as $crate::sheer::selector::ReadSelector<$crate::alloc::Global>>::read_own(
            &mut self.$field,
            __brina_r,
            unknown,
            __brina_cx,
          )?;
          self.__places = self.__places.with($place);
          return ::core::result::Result::Ok(true);
        })*
        let _ = (place, __brina_r, unknown, __brina_cx);
        ::core::result::Result::Ok(false)
      }
    }
  };
  (
    @wire_with_alloc $name:ident [$($s:ident),*; $a:ident] $index:ident $bytes:literal {
      $($field:ident $want:ident $set:ident $set_in:ident: $part:ty = $variant:ident $place:literal),* $(,)?
    }
  ) => {
    impl<
      $($s: $crate::sheer::selector::WireSelector,)*
      $a: $crate::alloc::Allocator + ::core::clone::Clone,
    > $crate::sheer::selector::WireSelector for $name<$($s,)* $a> {
      #[inline]
      fn encoded_len(&self) -> ::core::primitive::usize {
        $crate::sheer::selector::message_len::<$bytes, Self>(self)
      }

      #[inline]
      fn write(
        &self,
        out: &mut $crate::sheer::Out<'_>,
      ) -> ::core::result::Result<(), $crate::error::EncodeError> {
        $crate::sheer::selector::write_message::<$bytes, Self>(self, out)
      }

      #[inline]
      fn says_nothing(&self) -> ::core::primitive::bool {
        $crate::sheer::selector::message_says_nothing::<$bytes, Self>(self)
      }
    }

    impl<
      $($s: $crate::sheer::selector::WireSelector,)*
      $a: $crate::alloc::Allocator + ::core::clone::Clone,
    > $crate::sheer::selector::Fields<$bytes> for $name<$($s,)* $a> {
      #[inline]
      fn places(&self) -> impl ::core::iter::Iterator<Item = ::core::primitive::u32> {
        self.__places.iter()
      }

      fn each<__BrinaV: $crate::sheer::selector::Visit>(
        &self,
        visit: &mut __BrinaV,
      ) -> ::core::result::Result<(), __BrinaV::Stop> {
        $(visit.field(self.$want())?;)*
        let _ = visit;
        ::core::result::Result::Ok(())
      }
    }

    impl<
      $($s: $crate::sheer::selector::ReadSelector<$a>,)*
      $a: $crate::alloc::Allocator + ::core::clone::Clone,
    > $crate::sheer::selector::ReadSelector<$a> for $name<$($s,)* $a> {
      #[inline]
      fn read(
        &mut self,
        __brina_r: &mut $crate::sheer::Reader<'_>,
        unknown: &mut $crate::sheer::selector::UnknownPart<$a>,
        __brina_cx: &mut $crate::context::DecodeCx<'_, $crate::sheer::Sheer, $a>,
      ) -> ::core::result::Result<(), $crate::error::DecodeError> {
        $crate::sheer::selector::read_message::<$bytes, Self, $a>(self, __brina_r, unknown, __brina_cx)
      }
    }

    #[allow(deprecated)]
    impl<
      $($s: $crate::sheer::selector::ReadSelector<$a>,)*
      $a: $crate::alloc::Allocator + ::core::clone::Clone,
    > $crate::sheer::selector::ReadFields<$bytes, $a> for $name<$($s,)* $a> {
      #[inline]
      fn knows(place: ::core::primitive::u32) -> ::core::primitive::bool {
        let _ = place;
        false $(|| place == $place)*
      }

      fn clear(&mut self) {
        self.__places = $crate::selector::Places::NONE;
        $(self.$field = <<$part as $crate::selector::Selector>::Held<$a>
          as $crate::selector::Held<$part>>::WHOLE;)*
      }

      fn insert_place(&mut self, place: ::core::primitive::u32) -> ::core::primitive::bool {
        $(if place == $place {
          self.insert($index::$variant);
          return true;
        })*
        let _ = place;
        false
      }

      // The part is read where it stays. One in which nothing is known is held as it is, and the field
      // stays wanted.
      fn read_part(
        &mut self,
        place: ::core::primitive::u32,
        __brina_r: &mut $crate::sheer::Reader<'_>,
        unknown: &mut $crate::sheer::selector::UnknownPart<$a>,
        __brina_cx: &mut $crate::context::DecodeCx<'_, $crate::sheer::Sheer, $a>,
      ) -> ::core::result::Result<::core::primitive::bool, $crate::error::DecodeError> {
        $(if place == $place {
          <$part as $crate::sheer::selector::ReadSelector<$a>>::read_own(
            &mut self.$field,
            __brina_r,
            unknown,
            __brina_cx,
          )?;
          self.__places = self.__places.with($place);
          return ::core::result::Result::Ok(true);
        })*
        let _ = (place, __brina_r, unknown, __brina_cx);
        ::core::result::Result::Ok(false)
      }
    }
  };
  (
    @no_alloc $(#[$meta:meta])* $held:ident $vis:vis $name:ident [$($s:ident),*] $index:ident $bytes:literal {
      $($field:ident $want:ident $set:ident: $part:ty = $variant:ident $place:literal),* $(,)?
    }
  ) => {
    $crate::message_selector! {
      @index $vis $name $index $bytes { $($field $variant $place),* }
    }

    $(#[$meta])*
    #[allow(non_snake_case, deprecated)]
    // Beside a bit that is not set, and beside a field that is wanted whole, stands `WHOLE`. Every
    // road keeps it so, and so `PartialEq`, `Eq` and `Hash` are right.
    $vis struct $name<$($s: $crate::selector::Selector),*> {
      __places: $crate::selector::Places<$bytes>,
      $($field: <$part as $crate::selector::Selector>::Held<$crate::alloc::Global>,)*
      // A message has parameters that no field of its selector names.
      __of: ::core::marker::PhantomData<fn() -> ($($s,)*)>,
    }

    $crate::message_selector! {
      @traits $held $name [$($s),*] [$($s: $crate::selector::Selector),*] $bytes {
        $($field $want: $part = $place),*
      }
    }

    $crate::message_selector! {
      @ops_no_alloc $held $name [$($s),*] {
        $($field: $part = $place),*
      }
    }

    #[allow(dead_code, non_snake_case, deprecated)]
    impl<$($s: $crate::selector::Selector),*> $name<$($s),*> {
      /// Everything, what a later version of the message adds included.
      pub const ALL: Self = Self::__whole($crate::selector::Places::ALL);

      /// Nothing.
      pub const NONE: Self = Self::__whole($crate::selector::Places::NONE);

      const __KNOWN: $crate::selector::Places<$bytes> = $crate::selector::Places::of(&[$($place),*]);

      const fn __whole(places: $crate::selector::Places<$bytes>) -> Self {
        Self {
          __places: places,
          $($field: <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
            as $crate::selector::Held<$part>>::WHOLE,)*
          __of: ::core::marker::PhantomData,
        }
      }

      /// Nothing.
      pub const fn none() -> Self {
        Self::__whole($crate::selector::Places::NONE)
      }

      /// These fields, each of them whole.
      pub const fn of(fields: &[$index]) -> Self {
        let (mut places, mut i) = ($crate::selector::Places::NONE, 0);
        while i < fields.len() {
          places = places.with(fields[i].place());
          i += 1;
        }
        Self::__whole(places)
      }

      /// Whether anything of the field is wanted.
      #[inline]
      pub const fn contains(&self, __brina_field: $index) -> ::core::primitive::bool {
        self.__places.has(__brina_field.place())
      }

      /// Adds the whole field.
      pub fn insert(&mut self, __brina_field: $index) {
        self.__places = self.__places.with(__brina_field.place());
        self.__widen(__brina_field)
      }

      /// Takes the whole field out. *Everything* without one field is each other field of this version,
      /// by its name.
      pub fn remove(&mut self, __brina_field: $index) {
        self.__places = self.__named().without(__brina_field.place());
        self.__widen(__brina_field)
      }

      /// The fields by their names, where everything is wanted.
      fn __named(&self) -> $crate::selector::Places<$bytes> {
        if self.__places.is_all() {
          Self::__KNOWN
        } else {
          self.__places
        }
      }

      /// Lets go of the part that stands beside the bit of the field.
      fn __widen(&mut self, __brina_field: $index) {
        match __brina_field {
          $($index::$variant => {
            self.$field = <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
              as $crate::selector::Held<$part>>::WHOLE
          })*
        }
      }

      $(
        #[doc = ::core::concat!("What is wanted of `", ::core::stringify!($field), "`.")]
        #[inline]
        pub fn $want(&self) -> $crate::selector::Want<'_, $part> {
          $crate::selector::Want::of(self.__places.has($place), &self.$field)
        }

        #[doc = ::core::concat!(
          "Wants exactly `part` of `", ::core::stringify!($field), "`, and no more. A part that is \
           everything wants the whole field, and one that is nothing takes it out.\n\n# Errors\n\n\
           `AllocError` when the default allocator gives no memory, leaving this selector unchanged."
        )]
        pub fn $set(
          &mut self,
          part: $part,
        ) -> ::core::result::Result<(), $crate::alloc::AllocError> {
          if <$part as $crate::selector::Selector>::is_all(&part) {
            self.insert($index::$variant);
            ::core::result::Result::Ok(())
          } else if <$part as $crate::selector::Selector>::is_none(&part) {
            self.remove($index::$variant);
            ::core::result::Result::Ok(())
          } else {
            let held = <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
              as $crate::selector::Hold<$part, $crate::alloc::Global>>::hold(
              part,
              $crate::alloc::global(),
            )?;
            self.__places = self.__named().with($place);
            self.$field = held;
            ::core::result::Result::Ok(())
          }
        }
      )*
    }
  };
  (
    @with_alloc $(#[$meta:meta])* $held:ident $vis:vis $name:ident [$($s:ident),*; $a:ident] $index:ident $bytes:literal {
      $($field:ident $want:ident $set:ident $set_in:ident: $part:ty = $variant:ident $place:literal),* $(,)?
    }
  ) => {
    $crate::message_selector! {
      @index $vis $name $index $bytes { $($field $variant $place),* }
    }

    $(#[$meta])*
    #[allow(non_snake_case, deprecated)]
    // Beside a bit that is not set, and beside a field that is wanted whole, stands `WHOLE`. Every
    // road keeps it so, and so `PartialEq`, `Eq` and `Hash` are right.
    $vis struct $name<
      $($s: $crate::selector::Selector,)*
      $a: $crate::alloc::Allocator + ::core::clone::Clone = $crate::alloc::Global,
    > {
      __places: $crate::selector::Places<$bytes>,
      $($field: <$part as $crate::selector::Selector>::Held<$a>,)*
      // A message has parameters that no field of its selector names.
      __of: ::core::marker::PhantomData<fn() -> ($($s,)* $a,)>,
    }

    $crate::message_selector! {
      @traits $held $name [$($s,)* $a] [
        $($s: $crate::selector::Selector,)*
        $a: $crate::alloc::Allocator + ::core::clone::Clone
      ] $bytes {
        $($field $want: $part = $place),*
      }
    }

    $crate::message_selector! {
      @ops_with_alloc $name [$($s),*; $a] {
        $($field: $part = $place),*
      }
    }

    #[allow(dead_code, non_snake_case, deprecated)]
    impl<
      $($s: $crate::selector::Selector,)*
      $a: $crate::alloc::Allocator + ::core::clone::Clone,
    > $name<$($s,)* $a> {
      const __KNOWN: $crate::selector::Places<$bytes> = $crate::selector::Places::of(&[$($place),*]);

      const fn __whole(places: $crate::selector::Places<$bytes>) -> Self {
        Self {
          __places: places,
          $($field: <<$part as $crate::selector::Selector>::Held<$a>
            as $crate::selector::Held<$part>>::WHOLE,)*
          __of: ::core::marker::PhantomData,
        }
      }

      /// Nothing.
      pub const fn none() -> Self {
        Self::__whole($crate::selector::Places::NONE)
      }

      /// Whether anything of the field is wanted.
      #[inline]
      pub const fn contains(&self, __brina_field: $index) -> ::core::primitive::bool {
        self.__places.has(__brina_field.place())
      }

      /// Adds the whole field.
      pub fn insert(&mut self, __brina_field: $index) {
        self.__places = self.__places.with(__brina_field.place());
        self.__widen(__brina_field)
      }

      /// Takes the whole field out. *Everything* without one field is each other field of this version,
      /// by its name.
      pub fn remove(&mut self, __brina_field: $index) {
        self.__places = self.__named().without(__brina_field.place());
        self.__widen(__brina_field)
      }

      /// The fields by their names, where everything is wanted.
      fn __named(&self) -> $crate::selector::Places<$bytes> {
        if self.__places.is_all() {
          Self::__KNOWN
        } else {
          self.__places
        }
      }

      /// Lets go of the part that stands beside the bit of the field.
      fn __widen(&mut self, __brina_field: $index) {
        match __brina_field {
          $($index::$variant => {
            self.$field = <<$part as $crate::selector::Selector>::Held<$a>
              as $crate::selector::Held<$part>>::WHOLE
          })*
        }
      }

      $(
        #[doc = ::core::concat!("What is wanted of `", ::core::stringify!($field), "`.")]
        #[inline]
        pub fn $want(&self) -> $crate::selector::Want<'_, $part> {
          $crate::selector::Want::of(self.__places.has($place), &self.$field)
        }

        #[doc = ::core::concat!(
          "Wants exactly `part` of `", ::core::stringify!($field), "`, and no more, taking memory \
           from `alloc` where it needs any. A part that is everything wants the whole field, and \
           one that is nothing takes it out.\n\n# Errors\n\n`AllocError` when `alloc` gives no \
           memory, leaving this selector unchanged."
        )]
        pub fn $set_in(
          &mut self,
          part: $part,
          alloc: $a,
        ) -> ::core::result::Result<(), $crate::alloc::AllocError> {
          if <$part as $crate::selector::Selector>::is_all(&part) {
            self.insert($index::$variant);
            ::core::result::Result::Ok(())
          } else if <$part as $crate::selector::Selector>::is_none(&part) {
            self.remove($index::$variant);
            ::core::result::Result::Ok(())
          } else {
            let held = <<$part as $crate::selector::Selector>::Held<$a>
              as $crate::selector::Hold<$part, $a>>::hold(part, alloc)?;
            self.__places = self.__named().with($place);
            self.$field = held;
            ::core::result::Result::Ok(())
          }
        }
      )*
    }

    #[allow(deprecated)]
    const _: () = {
      #[allow(dead_code)]
      type $a = $crate::alloc::Global;

      #[allow(dead_code, non_snake_case)]
      impl<$($s: $crate::selector::Selector),*> $name<$($s,)* $a> {
        /// Everything, what a later version of the message adds included.
        pub const ALL: Self = Self::__whole($crate::selector::Places::ALL);

        /// Nothing.
        pub const NONE: Self = Self::__whole($crate::selector::Places::NONE);

        /// These fields, each of them whole.
        pub const fn of(fields: &[$index]) -> Self {
          let (mut places, mut i) = ($crate::selector::Places::NONE, 0);
          while i < fields.len() {
            places = places.with(fields[i].place());
            i += 1;
          }
          Self::__whole(places)
        }

        $(
          #[doc = ::core::concat!(
            "Wants exactly `part` of `", ::core::stringify!($field), "`, and no more. A part that \
             is everything wants the whole field, and one that is nothing takes it out.\n\n\
             # Errors\n\n`AllocError` when the default allocator gives no memory, leaving this \
             selector unchanged."
          )]
          pub fn $set(
            &mut self,
            part: $part,
          ) -> ::core::result::Result<(), $crate::alloc::AllocError> {
            self.$set_in(part, $crate::alloc::global())
          }
        )*
      }
    };
  };
  (
    @traits $held:ident $name:ident [$($arg:tt)*] [$($g:tt)*] $bytes:literal {
      $($field:ident $want:ident: $part:ty = $place:literal),*
    }
  ) => {
    impl<$($g)*> ::core::clone::Clone for $name<$($arg)*> {
      fn clone(&self) -> Self {
        Self {
          __places: self.__places,
          $($field: ::core::clone::Clone::clone(&self.$field),)*
          __of: ::core::marker::PhantomData,
        }
      }
    }

    impl<$($g)*> ::core::cmp::PartialEq for $name<$($arg)*> {
      #[inline]
      fn eq(&self, other: &Self) -> ::core::primitive::bool {
        self.__places == other.__places $(&& self.$field == other.$field)*
      }
    }

    impl<$($g)*> ::core::cmp::Eq for $name<$($arg)*> {}

    impl<$($g)*> ::core::hash::Hash for $name<$($arg)*> {
      fn hash<__BrinaH: ::core::hash::Hasher>(&self, state: &mut __BrinaH) {
        ::core::hash::Hash::hash(&self.__places, state);
        $(::core::hash::Hash::hash(&self.$field, state);)*
      }
    }

    #[allow(deprecated)]
    impl<$($g)*> $crate::selector::Selector for $name<$($arg)*> {
      const ALL: Self = Self::__whole($crate::selector::Places::ALL);

      $crate::message_selector!(@held $held);

      #[inline]
      fn is_all(&self) -> ::core::primitive::bool {
        self.__places.is_all()
      }

      #[inline]
      fn is_none(&self) -> ::core::primitive::bool {
        self.__places.is_none()
      }

      fn flip(&mut self) {
        if self.__places.is_all() {
          *self = Self::none();
          return;
        }
        $(
          let wanted = self.__places.has($place);
          self.__places = if $crate::selector::flip_field::<$part, _>(wanted, &mut self.$field) {
            self.__places.with($place)
          } else {
            self.__places.without($place)
          };
        )*
      }

      fn is_subset_of(&self, wider: &Self) -> ::core::primitive::bool {
        wider.__places.is_all()
          || (self.__places.is_subset_of(wider.__places)
            $(&& $crate::selector::within(self.$want(), wider.$want()))*)
      }
    }

    /// Prints the names of the fields, and behind a name the part of it that is wanted.
    impl<$($g)*> ::core::fmt::Debug for $name<$($arg)*> {
      fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        if self.__places.is_all() {
          return f.write_str("everything");
        }
        let mut fields = f.debug_set();
        $($crate::selector::show_field(&mut fields, ::core::stringify!($field), self.$want());)*
        fields.finish()
      }
    }
  };
  (
    @ops_no_alloc inside $name:ident [] { $($field:ident: $part:ty = $place:literal),* }
  ) => {
    $crate::message_selector! { @merge_impl
      [__BrinaBudget: $crate::alloc::Allocator + ::core::clone::Clone] [$name] [__BrinaBudget]
      { $($field: $part = $place),* }
    }
    $crate::message_selector! { @clone_impl
      [__BrinaBudget: $crate::alloc::Allocator + ::core::clone::Clone] [$name] [$name] [__BrinaBudget]
      { $($field: $part = $place),* }
    }
    $crate::message_selector! { @merge_ref_impl
      [__BrinaBudget: $crate::alloc::Allocator + ::core::clone::Clone] [$name] [__BrinaBudget]
      { $($field: $part = $place),* }
    }
  };
  (
    @ops_no_alloc behind $name:ident [] { $($field:ident: $part:ty = $place:literal),* }
  ) => {
    #[allow(deprecated)]
    impl<__BrinaBudget: $crate::alloc::Allocator + ::core::clone::Clone> $crate::selector::Merge<__BrinaBudget> for $name
    where
      $(
        <$part as $crate::selector::Selector>::Held<$crate::alloc::Global>:
          $crate::selector::Hold<$part, __BrinaBudget>,
        __BrinaBudget: $crate::sheer::selector::SameAlloc<
          <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
            as $crate::selector::ReadAlloc>::Target<__BrinaBudget>,
        >,
      )*
    {
      fn merge(&mut self, other: Self, budget: &mut $crate::limits::Budget<__BrinaBudget>)
        -> ::core::result::Result<(), $crate::error::MergeError>
      {
        let _ = &budget;
        if self.__places.is_all() { return ::core::result::Result::Ok(()); }
        if other.__places.is_all() {
          *self = <Self as $crate::selector::Selector>::ALL;
          return ::core::result::Result::Ok(());
        }
        $(
          let wanted = other.__places.has($place);
          let field_budget = <__BrinaBudget as $crate::sheer::selector::SameAlloc<
            <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
              as $crate::selector::ReadAlloc>::Target<__BrinaBudget>,
          >>::budget(budget);
          $crate::selector::merge_field::<$part, _,
            <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
              as $crate::selector::ReadAlloc>::Target<__BrinaBudget>,
          >(
            self.__places.has($place), &mut self.$field, wanted, other.$field, field_budget,
          )?;
          if wanted { self.__places = self.__places.with($place); }
        )*
        self.__places = self.__places.or(other.__places);
        ::core::result::Result::Ok(())
      }
    }

    #[allow(deprecated)]
    impl<__BrinaBudget: $crate::alloc::Allocator + ::core::clone::Clone> $crate::selector::TryCloneIn<__BrinaBudget> for $name
    where
      $(
        <$part as $crate::selector::Selector>::Held<$crate::alloc::Global>:
          $crate::selector::Hold<$part, __BrinaBudget>,
        __BrinaBudget: $crate::sheer::selector::SameAlloc<
          <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
            as $crate::selector::ReadAlloc>::Target<__BrinaBudget>,
        >,
      )*
    {
      type Output = Self;
      fn try_clone_into(&self, output: &mut Self, budget: &mut $crate::limits::Budget<__BrinaBudget>)
        -> ::core::result::Result<(), $crate::error::MergeError>
      {
        let _ = &budget;
        *output = <Self as $crate::selector::Selector>::ALL;
        if self.__places.is_all() { return ::core::result::Result::Ok(()); }
        output.__places = $crate::selector::Places::NONE;
        $(
          if self.__places.has($place) {
            let field_budget = <__BrinaBudget as $crate::sheer::selector::SameAlloc<
              <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
                as $crate::selector::ReadAlloc>::Target<__BrinaBudget>,
            >>::budget(budget);
            $crate::selector::clone_field::<$part, _, _,
              <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
                as $crate::selector::ReadAlloc>::Target<__BrinaBudget>,
            >(&self.$field, &mut output.$field, field_budget)?;
            output.__places = output.__places.with($place);
          }
        )*
        output.__places = self.__places;
        ::core::result::Result::Ok(())
      }
    }

    #[allow(deprecated)]
    impl<__BrinaBudget: $crate::alloc::Allocator + ::core::clone::Clone> $crate::selector::MergeRef<__BrinaBudget> for $name
    where
      $(
        <$part as $crate::selector::Selector>::Held<$crate::alloc::Global>:
          $crate::selector::Hold<$part, __BrinaBudget>,
        __BrinaBudget: $crate::sheer::selector::SameAlloc<
          <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
            as $crate::selector::ReadAlloc>::Target<__BrinaBudget>,
        >,
      )*
    {
      fn merge_ref(&mut self, other: &Self, budget: &mut $crate::limits::Budget<__BrinaBudget>)
        -> ::core::result::Result<(), $crate::error::MergeError>
      {
        let _ = &budget;
        if self.__places.is_all() { return ::core::result::Result::Ok(()); }
        if other.__places.is_all() {
          *self = <Self as $crate::selector::Selector>::ALL;
          return ::core::result::Result::Ok(());
        }
        $(
          let wanted = other.__places.has($place);
          let field_budget = <__BrinaBudget as $crate::sheer::selector::SameAlloc<
            <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
              as $crate::selector::ReadAlloc>::Target<__BrinaBudget>,
          >>::budget(budget);
          $crate::selector::merge_ref_field::<$part, _,
            <<$part as $crate::selector::Selector>::Held<$crate::alloc::Global>
              as $crate::selector::ReadAlloc>::Target<__BrinaBudget>,
          >(self.__places.has($place), &mut self.$field, wanted, &other.$field, field_budget)?;
          if wanted { self.__places = self.__places.with($place); }
        )*
        self.__places = self.__places.or(other.__places);
        ::core::result::Result::Ok(())
      }
    }
  };
  (
    @ops_no_alloc behind $name:ident [$($s:ident),+] { $($field:ident: $part:ty = $place:literal),* }
  ) => {
    $crate::message_selector! { @merge_impl
      [$($s: $crate::selector::Merge<$crate::alloc::Global>),*] [$name<$($s),*>] [$crate::alloc::Global]
      { $($field: $part = $place),* }
    }
    $crate::message_selector! { @clone_impl
      [$($s: $crate::selector::TryCloneIn<$crate::alloc::Global>),*]
      [$name<$($s),*>] [$name<$(<$s as $crate::selector::TryCloneIn<$crate::alloc::Global>>::Output),*>]
      [$crate::alloc::Global] { $($field: $part = $place),* }
    }
    $crate::message_selector! { @merge_ref_impl
      [$($s: $crate::selector::MergeRef<$crate::alloc::Global> + $crate::selector::TryCloneIn<$crate::alloc::Global, Output = $s>),*]
      [$name<$($s),*>] [$crate::alloc::Global] { $($field: $part = $place),* }
    }
  };
  (
    @ops_with_alloc $name:ident [$($s:ident),*; $a:ident] { $($field:ident: $part:ty = $place:literal),* }
  ) => {
    $crate::message_selector! { @merge_impl
      [$($s: $crate::selector::Merge<$a>,)* $a: $crate::alloc::Allocator + ::core::clone::Clone]
      [$name<$($s,)* $a>] [$a] { $($field: $part = $place),* }
    }
    $crate::message_selector! { @clone_impl
      [$($s: $crate::selector::TryCloneIn<__BrinaBudget>,)* $a: $crate::alloc::Allocator + ::core::clone::Clone, __BrinaBudget: $crate::alloc::Allocator + ::core::clone::Clone]
      [$name<$($s,)* $a>] [$name<$(<$s as $crate::selector::TryCloneIn<__BrinaBudget>>::Output,)* __BrinaBudget>]
      [__BrinaBudget] { $($field: $part = $place),* }
    }
    $crate::message_selector! { @merge_ref_impl
      [$($s: $crate::selector::MergeRef<$a> + $crate::selector::TryCloneIn<$a, Output = $s>,)* $a: $crate::alloc::Allocator + ::core::clone::Clone]
      [$name<$($s,)* $a>] [$a] { $($field: $part = $place),* }
    }
  };
  (
    @merge_impl [$($generics:tt)*] [$source:ty] [$alloc:ty] { $($field:ident: $part:ty = $place:literal),* }
  ) => {
    #[allow(deprecated)]
    impl<$($generics)*> $crate::selector::Merge<$alloc> for $source {
      fn merge(
        &mut self,
        other: Self,
        budget: &mut $crate::limits::Budget<$alloc>,
      ) -> ::core::result::Result<(), $crate::error::MergeError> {
        let _ = &budget;
        if self.__places.is_all() { return ::core::result::Result::Ok(()); }
        if other.__places.is_all() {
          *self = <Self as $crate::selector::Selector>::ALL;
          return ::core::result::Result::Ok(());
        }
        $(
          let wanted = other.__places.has($place);
          $crate::selector::merge_field::<$part, _, $alloc>(
            self.__places.has($place), &mut self.$field, wanted, other.$field, budget,
          )?;
          if wanted { self.__places = self.__places.with($place); }
        )*
        self.__places = self.__places.or(other.__places);
        ::core::result::Result::Ok(())
      }
    }
  };
  (
    @clone_impl [$($generics:tt)*] [$source:ty] [$dest:ty] [$alloc:ty] { $($field:ident: $part:ty = $place:literal),* }
  ) => {
    #[allow(deprecated)]
    impl<$($generics)*> $crate::selector::TryCloneIn<$alloc> for $source {
      type Output = $dest;

      fn try_clone_into(
        &self,
        output: &mut Self::Output,
        budget: &mut $crate::limits::Budget<$alloc>,
      ) -> ::core::result::Result<(), $crate::error::MergeError> {
        let _ = &budget;
        *output = <Self::Output as $crate::selector::Selector>::ALL;
        if self.__places.is_all() { return ::core::result::Result::Ok(()); }
        output.__places = $crate::selector::Places::NONE;
        $(
          if self.__places.has($place) {
            $crate::selector::clone_field::<$part, _, _, $alloc>(&self.$field, &mut output.$field, budget)?;
            output.__places = output.__places.with($place);
          }
        )*
        output.__places = self.__places;
        ::core::result::Result::Ok(())
      }
    }
  };
  (
    @merge_ref_impl [$($generics:tt)*] [$source:ty] [$alloc:ty] { $($field:ident: $part:ty = $place:literal),* }
  ) => {
    #[allow(deprecated)]
    impl<$($generics)*> $crate::selector::MergeRef<$alloc> for $source {
      fn merge_ref(&mut self, other: &Self, budget: &mut $crate::limits::Budget<$alloc>)
        -> ::core::result::Result<(), $crate::error::MergeError>
      {
        let _ = &budget;
        if self.__places.is_all() { return ::core::result::Result::Ok(()); }
        if other.__places.is_all() {
          *self = <Self as $crate::selector::Selector>::ALL;
          return ::core::result::Result::Ok(());
        }
        $(
          let wanted = other.__places.has($place);
          $crate::selector::merge_ref_field::<$part, _, $alloc>(
            self.__places.has($place), &mut self.$field, wanted, &other.$field, budget,
          )?;
          if wanted { self.__places = self.__places.with($place); }
        )*
        self.__places = self.__places.or(other.__places);
        ::core::result::Result::Ok(())
      }
    }
  };
}
