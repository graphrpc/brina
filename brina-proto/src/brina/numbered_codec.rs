//! The value codecs for a numbered choice.

/// Writes the eager value codecs for a union or interface.
///
/// The derive calls it, and the two are released in one step.
#[doc(hidden)]
#[macro_export]
macro_rules! numbered_codec {
  () => {};
  (numbered $($rest:tt)*) => { $crate::numbered_codec! { @line $($rest)* } };
  (@line message [$($generics:tt)*] $message:ty as [$($sel:tt)*] $selector_owner:ty, $marker:ident; $($rest:tt)*) => {
    #[allow(single_use_lifetimes)]
    impl<$($generics)*> $crate::shape::Encodable<$crate::brina::Brina> for $message {
      type Value = $crate::marker::$marker<Self>;
      type Single = $crate::marker::$marker<Self>;
      type Element = $crate::marker::$marker<Self>;
      const STREAM_ELEMENT: ::core::option::Option<$crate::brina::WireType> = ::core::option::Option::None;
    }
    $crate::numbered_codec! {
      @write [$($generics)* $($sel)*] $message as $selector_owner, $marker where [];
      $($rest)*
    }
  };
  (
    @line shapes [$($generics:tt)*] $(for [$($reader:tt)*] $(where [$($reader_where:tt)*])?)? in $alloc:ty: $a:lifetime
      $message:ty = $part:ty, $lent:ty, $lent_part:ty
      as [$($sel:tt)*] $selector_owner:ty, $marker:ident $(where [$($where:tt)*])?;
    $($rest:tt)*
  ) => {
    $crate::brina_codec! {
      shape [$($generics)*] $(for [$($reader)*] $(where [$($reader_where)*])?)? in $alloc: $a
        $message = $part, $lent, $lent_part $(where [$($where)*])?;
    }
    $crate::numbered_codec! {
      @join_where [] [$($($where)*)?] [$($($($reader_where)*)?)?] => {
        @shapes_expanded [$($generics)*] [$($($reader)*)?] in $alloc: $a
          $message = $part, $lent, $lent_part
          as [$($sel)*] $selector_owner, $marker,
          shared [$($($where)*)?],
      };
      $($rest)*
    }
  };
  (
    @line shapes [$($generics:tt)*] $(for [$($reader:tt)*] $(where [$($reader_where:tt)*])?)? borrowed [$($lent_generics:tt)*] in $alloc:ty: $a:lifetime
      $message:ty = $part:ty, $lent:ty, $lent_part:ty
      as [$($sel:tt)*] $selector_owner:ty, $marker:ident $(where [$($where:tt)*])?;
    $($rest:tt)*
  ) => {
    $crate::brina_codec! {
      shape [$($generics)*] $(for [$($reader)*] $(where [$($reader_where)*])?)? in $alloc: $a
        $message = $part, $lent, $lent_part $(where [$($where)*])?;
    }
    $crate::numbered_codec! {
      @join_where [] [$($($where)*)?] [$($($($reader_where)*)?)?] => {
        @shapes_borrowed_expanded [$($generics)*] [$($($reader)*)?] [$($lent_generics)*] in $alloc: $a
          $message = $part, $lent, $lent_part
          as [$($sel)*] $selector_owner, $marker,
          shared [$($($where)*)?],
      };
      $($rest)*
    }
  };
  (
    @join_where [] [$($a:tt)*] [] => { $($head:tt)* };
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! { $($head)* where [$($a)*]; $($rest)* }
  };
  (
    @join_where [] [] [$($b:tt)+] => { $($head:tt)* };
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! { $($head)* where [$($b)+]; $($rest)* }
  };
  (
    @join_where [$($acc:tt)*] [,] [$($b:tt)+] => { $($head:tt)* };
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! { $($head)* where [$($acc)*, $($b)+]; $($rest)* }
  };
  (
    @join_where [$($acc:tt)*] [$last:tt] [$($b:tt)+] => { $($head:tt)* };
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! { $($head)* where [$($acc)* $last, $($b)+]; $($rest)* }
  };
  (
    @join_where [$($acc:tt)*] [$t0:tt $t1:tt $t2:tt $t3:tt $t4:tt $t5:tt $t6:tt $t7:tt $($more:tt)+] [$($b:tt)+] => { $($head:tt)* };
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! {
      @join_where [$($acc)* $t0 $t1 $t2 $t3 $t4 $t5 $t6 $t7] [$($more)+] [$($b)+] => { $($head)* };
      $($rest)*
    }
  };
  (
    @join_where [$($acc:tt)*] [$first:tt $($more:tt)+] [$($b:tt)+] => { $($head:tt)* };
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! {
      @join_where [$($acc)* $first] [$($more)+] [$($b)+] => { $($head)* };
      $($rest)*
    }
  };
  (
    @shapes_expanded [$($generics:tt)*] [$($reader:tt)*] in $alloc:ty: $a:lifetime
      $message:ty = $part:ty, $lent:ty, $lent_part:ty
      as [$($sel:tt)*] $selector_owner:ty, $marker:ident,
      shared [$($shared:tt)*],
      where [$($read_where:tt)*];
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! {
      @read [$a, $($generics)* $($reader)* $($sel)*] in $alloc: $a $message as $selector_owner, $marker where [$($read_where)*];
      @write [$($generics)* $($sel)*] $part as $selector_owner, $marker where [$($shared)*];
      @read_part [$a, $($generics)* $($reader)* $($sel)*] in $alloc: $a $part as $selector_owner, $marker where [$($read_where)*];
      @write [$a, $($sel)*] $lent as $selector_owner, $marker where [];
      @write [$a, $($sel)*] $lent_part as $selector_owner, $marker where [];
      @read [$a, $($generics)* $($reader)* $($sel)*] in $alloc: $a $lent as $selector_owner, $marker where [$($read_where)*];
      @read_part [$a, $($generics)* $($reader)* $($sel)*] in $alloc: $a $lent_part as $selector_owner, $marker where [$($read_where)*];
      $($rest)*
    }
  };
  (
    @shapes_borrowed_expanded [$($generics:tt)*] [$($reader:tt)*] [$($lent_generics:tt)*] in $alloc:ty: $a:lifetime
      $message:ty = $part:ty, $lent:ty, $lent_part:ty
      as [$($sel:tt)*] $selector_owner:ty, $marker:ident,
      shared [$($shared:tt)*],
      where [$($read_where:tt)*];
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! {
      @read [$a, $($generics)* $($reader)* $($sel)*] in $alloc: $a $message as $selector_owner, $marker where [$($read_where)*];
      @write [$($generics)* $($sel)*] $part as $selector_owner, $marker where [$($shared)*];
      @read_part [$a, $($generics)* $($reader)* $($sel)*] in $alloc: $a $part as $selector_owner, $marker where [$($read_where)*];
      @write [$a, $($lent_generics)* $($sel)*] $lent as $selector_owner, $marker where [$($shared)*];
      @write [$a, $($lent_generics)* $($sel)*] $lent_part as $selector_owner, $marker where [$($shared)*];
      @read [$a, $($generics)* $($reader)* $($sel)*] in $alloc: $a $lent as $selector_owner, $marker
        where [$message: $a, $alloc: $a, $($read_where)*];
      @read_part [$a, $($generics)* $($reader)* $($sel)*] in $alloc: $a $lent_part as $selector_owner, $marker
        where [$message: $a, $alloc: $a, $($read_where)*];
      $($rest)*
    }
  };
  (@write [$($generics:tt)*] $shape:ty as $owner:ty, $marker:ident where [$($where:tt)*]; $($rest:tt)*) => {
    #[allow(single_use_lifetimes)]
    impl<$($generics)*> $crate::codec::Encode<$crate::brina::Brina, $crate::marker::$marker<$owner>> for $shape
    where
      $($where)*
    {
      fn encoded_len(&self, cx: &mut $crate::context::SizeCx<'_, $crate::brina::Brina>) -> ::core::primitive::usize {
        cx.delimited(|cx| $crate::brina::Body::body_len(self, cx))
      }
      fn encode(&self, out: &mut $crate::brina::Out<'_>, cx: &mut $crate::context::WriteCx<'_, $crate::brina::Brina>) -> ::core::result::Result<(), $crate::error::EncodeError> {
        cx.delimited(out, |out, cx| $crate::brina::Body::encode_body(self, out, cx))
      }
    }
    #[allow(single_use_lifetimes)]
    impl<$($generics)*> $crate::codec::PartialEncode<$crate::brina::Brina, $crate::marker::$marker<$owner>> for $shape
    where
      $($where)*
    {
      fn partial_encoded_len(&self, sel: &<$owner as $crate::shape::Selectable>::Selector, cx: &mut $crate::context::SizeCx<'_, $crate::brina::Brina>) -> ::core::primitive::usize {
        cx.delimited(|cx| $crate::brina::PartialBody::partial_body_len(self, sel, cx))
      }
      fn partial_encode(&self, sel: &<$owner as $crate::shape::Selectable>::Selector, out: &mut $crate::brina::Out<'_>, cx: &mut $crate::context::WriteCx<'_, $crate::brina::Brina>) -> ::core::result::Result<(), $crate::error::EncodeError> {
        cx.delimited(out, |out, cx| $crate::brina::PartialBody::partial_encode_body(self, sel, out, cx))
      }
    }
    $crate::numbered_codec! { $($rest)* }
  };
  (
    @line read [$($generics:tt)*] $de:lifetime $shape:ty as $owner:ty, $marker:ident $(where [$($where:tt)*])?;
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! {
      @line read [$($generics)*] in $crate::alloc::Global: $de $shape as $owner, $marker $(where [$($where)*])?;
      $($rest)*
    }
  };
  (
    @line read [$($generics:tt)*] $(for [$($reader:tt)*] $(where [$($reader_where:tt)*])?)? in $alloc:ty: $de:lifetime
      $shape:ty as $owner:ty, $marker:ident $(where [$($where:tt)*])?;
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! {
      @join_where [] [$($($where)*)?] [$($($($reader_where)*)?)?] => {
        @read [$($generics)* $($($reader)*)?] in $alloc: $de $shape as $owner, $marker
      };
      $($rest)*
    }
  };
  (
    @line read_part [$($generics:tt)*] $de:lifetime $shape:ty as $owner:ty, $marker:ident $(where [$($where:tt)*])?;
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! {
      @line read_part [$($generics)*] in $crate::alloc::Global: $de $shape as $owner, $marker $(where [$($where)*])?;
      $($rest)*
    }
  };
  (
    @line read_part [$($generics:tt)*] $(for [$($reader:tt)*] $(where [$($reader_where:tt)*])?)? in $alloc:ty: $de:lifetime
      $shape:ty as $owner:ty, $marker:ident $(where [$($where:tt)*])?;
    $($rest:tt)*
  ) => {
    $crate::numbered_codec! {
      @join_where [] [$($($where)*)?] [$($($($reader_where)*)?)?] => {
        @read_part [$($generics)* $($($reader)*)?] in $alloc: $de $shape as $owner, $marker
      };
      $($rest)*
    }
  };
  (@read [$($generics:tt)*] in $alloc:ty: $de:lifetime $shape:ty as $owner:ty, $marker:ident where [$($where:tt)*]; $($rest:tt)*) => {
    #[allow(single_use_lifetimes)]
    impl<$($generics)*> $crate::codec::Decode<$de, $crate::brina::Brina, $crate::marker::$marker<$owner>, $alloc> for $shape
    where
      $($where)*
    {
      fn decode(r: &mut $crate::brina::Reader<$de>, cx: &mut $crate::context::DecodeCx<'_, $crate::brina::Brina, $alloc>) -> ::core::result::Result<Self, $crate::error::DecodeError> {
        cx.nested(r, <Self as $crate::brina::DecodeBody<$de, $alloc>>::decode_body)
      }
    }
    $crate::numbered_codec! { $($rest)* }
  };
  (@read_part [$($generics:tt)*] in $alloc:ty: $de:lifetime $shape:ty as $owner:ty, $marker:ident where [$($where:tt)*]; $($rest:tt)*) => {
    #[allow(single_use_lifetimes)]
    impl<$($generics)*> $crate::codec::PartialDecode<$de, $crate::brina::Brina, $crate::marker::$marker<$owner>, $alloc> for $shape
    where
      $($where)*
    {
      fn partial_decode(r: &mut $crate::brina::Reader<$de>, sel: &<$owner as $crate::shape::Selectable>::Selector, cx: &mut $crate::context::DecodeCx<'_, $crate::brina::Brina, $alloc>) -> ::core::result::Result<Self, $crate::error::DecodeError> {
        cx.nested(r, |r, cx| $crate::brina::PartialDecodeBody::partial_decode_body(r, sel, cx))
      }
    }
    $crate::numbered_codec! { $($rest)* }
  };
  ($line:ident $($rest:tt)*) => { $crate::brina_codec! { $line $($rest)* } };
}
