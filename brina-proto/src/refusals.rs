//! What must not compile. Each item has two examples: a twin that compiles, and the case that does
//! not. rustdoc compares the error's code on a nightly compiler only.

/// An `Option` in an `Option`. The format has one null, so it could not tell the two apart.
///
/// ```
/// fn selected<T: brina_proto::shape::Selectable>() {}
/// selected::<Option<u32>>();
/// ```
///
/// ```compile_fail,E0271
/// fn selected<T: brina_proto::shape::Selectable>() {}
/// selected::<Option<Option<u32>>>();
/// ```
pub enum AnOptionInAnOption {}

/// A null behind a reference, inside an `Option`. The reference hides nothing.
///
/// ```
/// fn selected<T: brina_proto::shape::Selectable>() {}
/// selected::<Option<&u32>>();
/// ```
///
/// ```compile_fail,E0271
/// fn selected<T: brina_proto::shape::Selectable>() {}
/// selected::<Option<&Option<u32>>>();
/// ```
pub enum ANullBehindAReference {}

/// A second [`NullMarker`](crate::marker::NullMarker) over one that is nullable already.
///
/// ```
/// use brina_proto::marker::{Marker, NullMarker, StringMarker};
/// fn marker<M: Marker>() {}
/// marker::<NullMarker<StringMarker>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::marker::{Marker, NullMarker, StringMarker};
/// fn marker<M: Marker>() {}
/// marker::<NullMarker<NullMarker<StringMarker>>>();
/// ```
pub enum ADoubleNullMarker {}

/// A nullable-element list shape of a type that is nullable already.
///
/// ```
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// fn list(_: <u32 as Shape<Sheer>>::NullListRef<'static>) {}
/// fn boxed(_: <Box<u32> as Shape<Sheer>>::NullListRef<'static>) {}
/// let _ = (list, boxed);
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// fn list(_: <Option<u32> as Shape<Sheer>>::NullListRef<'static>) {}
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum ANullableListOfNullables {}

/// A nullable-element partial list shape of a type that is nullable already.
///
/// ```
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// fn list(_: <u32 as Shape<Sheer>>::NullPartialListRef<'static>) {}
/// fn boxed(_: <Box<u32> as Shape<Sheer>>::NullPartialListRef<'static>) {}
/// let _ = (list, boxed);
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// fn list(_: <Option<u32> as Shape<Sheer>>::NullPartialListRef<'static>) {}
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum ANullablePartialListOfNullables {}

/// The partial form of a borrow. It has one form, its own.
///
/// ```
/// use brina_proto::shape::OwnedShape;
/// fn part(_: <u32 as OwnedShape>::Partial) {}
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::shape::OwnedShape;
/// fn part(_: <&'static u32 as OwnedShape>::Partial) {}
/// ```
pub enum APartOfABorrow {}

/// Every shape of a borrow.
///
/// ```
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// fn every_shape<T: Shape<Sheer>>() {}
/// every_shape::<String>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// fn every_shape<T: Shape<Sheer>>() {}
/// every_shape::<&str>();
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum EveryShapeOfABorrow {}

/// A reference, where a function reads by borrowing. The input holds no `u32` to point to.
///
/// ```
/// use brina_proto::{codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single>>() {}
/// read::<&str>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single>>() {}
/// read::<&u32>();
/// ```
pub enum ReadingAReference {}

/// An input that is gone before what was borrowed from it.
///
/// ```
/// use brina_proto::{codec::Decode, context::DecodeCx, sheer::{Context, Sheer, Reader}, marker::StringMarker};
/// let context = Context::default();
/// let input = [1, b'a'];
/// let text = <&str as Decode<'_, Sheer, StringMarker>>::decode(
///   &mut Reader::new(&input),
///   &mut DecodeCx::new(&context),
/// );
/// assert_eq!(text, Ok("a"));
/// ```
///
/// ```compile_fail,E0597
/// use brina_proto::{codec::Decode, context::DecodeCx, sheer::{Context, Sheer, Reader}, marker::StringMarker};
/// let context = Context::default();
/// let text;
/// {
///   let input = [1, b'a'];
///   text = <&str as Decode<'_, Sheer, StringMarker>>::decode(
///     &mut Reader::new(&input),
///     &mut DecodeCx::new(&context),
///   );
/// }
/// assert_eq!(text, Ok("a"));
/// ```
pub enum AnInputThatIsGone {}

/// A marker of a user's own. A user names markers and never writes one.
///
/// ```
/// use brina_proto::marker::{Marker, StringMarker};
/// type Mine = StringMarker;
/// fn marker<M: Marker>() {}
/// marker::<Mine>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::marker::Marker;
/// struct Mine;
/// impl Marker for Mine {
///   type Selector = ();
///   const MERGES: bool = false;
/// }
/// ```
pub enum AMarkerOfAUsersOwn {}

/// A type that says of itself that every bit pattern is a value. The trait is sealed.
///
/// ```
/// use brina_proto::numbers::Number;
/// #[derive(Clone, Copy)]
/// struct Mine(u32);
/// impl Number for Mine {
///   type Raw = u32;
///   fn from_raw(raw: u32) -> Option<Self> {
///     Some(Self(raw))
///   }
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::numbers::{Number, Plain};
/// #[derive(Clone, Copy)]
/// struct Mine(u32);
/// impl Number for Mine {
///   type Raw = u32;
///   fn from_raw(raw: u32) -> Option<Self> {
///     Some(Self(raw))
///   }
/// }
/// impl Plain for Mine {}
/// ```
pub enum APlainNumberOfAUsersOwn {}

/// A view of a number whose raw value is wider than its encoding, where it is read.
///
/// ```
/// use brina_proto::{
///   codec::{Decode, Encode},
///   context::{DecodeCx, SizeCx, WriteCx},
///   error::{DecodeError, EncodeError},
///   sheer::{Context, Sheer, Out, Reader, encoding::Fixed32},
///   marker::{ListMarker, ScalarMarker},
///   numbers::{Number, Numbers},
/// };
/// type Element = ScalarMarker<u32, Fixed32>;
/// #[derive(Clone, Copy)]
/// struct Mine(u32);
/// impl Number for Mine {
///   type Raw = u32;
///   fn from_raw(raw: u32) -> Option<Self> {
///     Some(Self(raw))
///   }
/// }
/// impl<'de> Decode<'de, Sheer, Element> for Mine {
///   fn decode(r: &mut Reader<'de>, _: &mut DecodeCx<'_, Sheer>) -> Result<Self, DecodeError> {
///     r.array().map(|bytes| Self(u32::from_le_bytes(bytes)))
///   }
/// }
/// let context = Context::default();
/// let list = <Numbers<'_, Mine> as Decode<'_, Sheer, ListMarker<Element>>>::decode(
///   &mut Reader::new(&[5, 1, 7, 0, 0, 0]),
///   &mut DecodeCx::new(&context),
/// );
/// assert_eq!(list.unwrap().get(0).unwrap().0, 7);
/// ```
///
/// ```compile_fail,E0080
/// use brina_proto::{
///   codec::{Decode, Encode},
///   context::{DecodeCx, SizeCx, WriteCx},
///   error::{DecodeError, EncodeError},
///   sheer::{Context, Sheer, Out, Reader, encoding::Fixed32},
///   marker::{ListMarker, ScalarMarker},
///   numbers::{Number, Numbers},
/// };
/// type Element = ScalarMarker<u32, Fixed32>;
/// #[derive(Clone, Copy)]
/// struct Mine(u32);
/// impl Number for Mine {
///   type Raw = u64;
///   fn from_raw(raw: u64) -> Option<Self> {
///     u32::try_from(raw).ok().map(Self)
///   }
/// }
/// impl<'de> Decode<'de, Sheer, Element> for Mine {
///   fn decode(r: &mut Reader<'de>, _: &mut DecodeCx<'_, Sheer>) -> Result<Self, DecodeError> {
///     r.array().map(|bytes| Self(u32::from_le_bytes(bytes)))
///   }
/// }
/// let context = Context::default();
/// let list = <Numbers<'_, Mine> as Decode<'_, Sheer, ListMarker<Element>>>::decode(
///   &mut Reader::new(&[5, 1, 7, 0, 0, 0]),
///   &mut DecodeCx::new(&context),
/// );
/// assert_eq!(list.unwrap().get(0).unwrap().0, 7);
/// ```
pub enum AViewThatIsReadInAnotherWidth {}

/// The same, where it is written.
///
/// ```
/// use brina_proto::{
///   codec::{Decode, Encode},
///   context::{DecodeCx, SizeCx, WriteCx},
///   error::{DecodeError, EncodeError},
///   sheer::{Context, Sheer, Out, Reader, encoding::Fixed32},
///   marker::{ListMarker, ScalarMarker},
///   numbers::{Number, Numbers},
/// };
/// type Element = ScalarMarker<u32, Fixed32>;
/// #[derive(Clone, Copy)]
/// struct Mine(u32);
/// impl Number for Mine {
///   type Raw = u32;
///   fn from_raw(raw: u32) -> Option<Self> {
///     Some(Self(raw))
///   }
/// }
/// impl Encode<Sheer, Element> for Mine {
///   fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
///     4
///   }
///   fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
///     out.put(&self.0.to_le_bytes())
///   }
/// }
/// let context = Context::default();
/// let list = Numbers::from_slice(&[Mine(7)]);
/// let len = <Numbers<'_, Mine> as Encode<Sheer, ListMarker<Element>>>::encoded_len(
///   &list,
///   &mut SizeCx::new(&context),
/// );
/// assert_eq!(len, 6);
/// ```
///
/// ```compile_fail,E0080
/// use brina_proto::{
///   codec::{Decode, Encode},
///   context::{DecodeCx, SizeCx, WriteCx},
///   error::{DecodeError, EncodeError},
///   sheer::{Context, Sheer, Out, Reader, encoding::Fixed32},
///   marker::{ListMarker, ScalarMarker},
///   numbers::{Number, Numbers},
/// };
/// type Element = ScalarMarker<u32, Fixed32>;
/// #[derive(Clone, Copy)]
/// struct Mine(u32);
/// impl Number for Mine {
///   type Raw = u64;
///   fn from_raw(raw: u64) -> Option<Self> {
///     u32::try_from(raw).ok().map(Self)
///   }
/// }
/// impl Encode<Sheer, Element> for Mine {
///   fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
///     4
///   }
///   fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
///     out.put(&self.0.to_le_bytes())
///   }
/// }
/// let context = Context::default();
/// let list = Numbers::from_slice(&[Mine(7)]);
/// let len = <Numbers<'_, Mine> as Encode<Sheer, ListMarker<Element>>>::encoded_len(
///   &list,
///   &mut SizeCx::new(&context),
/// );
/// assert_eq!(len, 6);
/// ```
pub enum AViewThatIsWrittenInAnotherWidth {}

/// An integer under an encoding that another one has. `u8` is one byte in a list.
///
/// ```
/// use brina_proto::{codec::Encode, sheer::{Sheer, encoding::Fixed8}, marker::ScalarMarker};
/// fn written<T: Encode<Sheer, ScalarMarker<u8, Fixed8>>>() {}
/// written::<u8>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{codec::Encode, sheer::{Sheer, encoding::Fixed32}, marker::ScalarMarker};
/// fn written<T: Encode<Sheer, ScalarMarker<u8, Fixed32>>>() {}
/// written::<u8>();
/// ```
pub enum AByteInFourBytes {}

/// The parts of a view. A zero stands for a null there, and a `NonZeroU32` has no zero.
///
/// ```
/// use brina_proto::numbers::Numbers;
/// fn parts(view: &Numbers<'_, Option<u32>>) {
///   let _ = view.parts();
/// }
/// ```
///
/// ```compile_fail,E0599
/// use core::num::NonZeroU32;
/// use brina_proto::numbers::Numbers;
/// fn parts(view: &Numbers<'_, Option<NonZeroU32>>) {
///   let _ = view.parts();
/// }
/// ```
pub enum ThePartsOfAViewWithoutAZero {}

/// An opaque value without its label. Without one an array of bytes is a list of numbers, and a
/// list cannot stand as a map's key or a set's element.
///
/// ```
/// use brina_proto::{sheer::encoding::Fixed128, marker::{ScalarMarker, key}};
/// const _: () = key::<ScalarMarker<[u8; 16], Fixed128>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::Sheer, marker::key, shape::Encodable};
/// const _: () = key::<<[u8; 16] as Encodable<Sheer>>::Element>();
/// ```
pub enum AnArrayWithoutItsLabel {}

/// An enum whose numbers have 64 bits. A number of an enum has 32 at most.
///
/// ```
/// use brina_proto::enumeration::Enum;
/// #[derive(Clone, Copy)]
/// struct Mine(u32);
/// impl Enum for Mine {
///   type Repr = u32;
///   const NAME: &'static str = "Mine";
///   fn number(self) -> u32 {
///     self.0
///   }
///   fn from_number(number: u32) -> Option<Self> {
///     Some(Self(number))
///   }
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::enumeration::Enum;
/// #[derive(Clone, Copy)]
/// struct Mine(u64);
/// impl Enum for Mine {
///   type Repr = u64;
///   const NAME: &'static str = "Mine";
///   fn number(self) -> u64 {
///     self.0
///   }
///   fn from_number(number: u64) -> Option<Self> {
///     Some(Self(number))
///   }
/// }
/// ```
pub enum AnEnumOfSixtyFourBits {}

/// A float in a set, behind a type of a user's own that has an order. The schema says what may be an
/// element, and it says so of the marker.
///
/// ```
/// use brina_proto::{
///   codec::{Encode, PartialEncode},
///   context::{SizeCx, WriteCx},
///   error::EncodeError,
///   sheer::{Sheer, Out, encoding::Fixed32},
///   marker::ScalarMarker,
///   shape::{Encodable, Never, Selectable},
/// };
/// use std::collections::BTreeSet;
/// type Float = ScalarMarker<f32, Fixed32>;
/// #[derive(PartialEq, Eq, PartialOrd, Ord)]
/// struct Ordered(u32);
/// impl Selectable for Ordered {
///   type Selector = ();
///   type Null = Never;
/// }
/// impl Encode<Sheer, Float> for Ordered {
///   fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
///     4
///   }
///   fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
///     out.put(&self.0.to_le_bytes())
///   }
/// }
/// impl PartialEncode<Sheer, Float> for Ordered {
///   fn partial_encoded_len(&self, _: &(), cx: &mut SizeCx<'_, Sheer>) -> usize {
///     self.encoded_len(cx)
///   }
///   fn partial_encode(
///     &self,
///     _: &(),
///     out: &mut Out<'_>,
///     cx: &mut WriteCx<'_, Sheer>,
///   ) -> Result<(), EncodeError> {
///     self.encode(out, cx)
///   }
/// }
/// impl Encodable<Sheer> for Ordered {
///   type Value = Float;
///   type Single = Float;
///   type Element = Float;
///   const STREAM_ELEMENT: Option<brina_proto::sheer::WireType> = None;
/// }
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<Vec<Ordered>>();
/// encodable::<BTreeSet<u32>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   codec::{Encode, PartialEncode},
///   context::{SizeCx, WriteCx},
///   error::EncodeError,
///   sheer::{Sheer, Out, encoding::Fixed32},
///   marker::ScalarMarker,
///   shape::{Encodable, Never, Selectable},
/// };
/// use std::collections::BTreeSet;
/// type Float = ScalarMarker<f32, Fixed32>;
/// #[derive(PartialEq, Eq, PartialOrd, Ord)]
/// struct Ordered(u32);
/// impl Selectable for Ordered {
///   type Selector = ();
///   type Null = Never;
/// }
/// impl Encode<Sheer, Float> for Ordered {
///   fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
///     4
///   }
///   fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
///     out.put(&self.0.to_le_bytes())
///   }
/// }
/// impl PartialEncode<Sheer, Float> for Ordered {
///   fn partial_encoded_len(&self, _: &(), cx: &mut SizeCx<'_, Sheer>) -> usize {
///     self.encoded_len(cx)
///   }
///   fn partial_encode(
///     &self,
///     _: &(),
///     out: &mut Out<'_>,
///     cx: &mut WriteCx<'_, Sheer>,
///   ) -> Result<(), EncodeError> {
///     self.encode(out, cx)
///   }
/// }
/// impl Encodable<Sheer> for Ordered {
///   type Value = Float;
///   type Single = Float;
///   type Element = Float;
///   const STREAM_ELEMENT: Option<brina_proto::sheer::WireType> = None;
/// }
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<BTreeSet<Ordered>>();
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AFloatInASet {}

/// The marker of a float, where a label names the key of a map.
///
/// ```
/// use brina_proto::marker::{StringMarker, key};
/// const _: () = key::<StringMarker>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::encoding::Fixed32, marker::{ScalarMarker, key}};
/// const _: () = key::<ScalarMarker<f32, Fixed32>>();
/// ```
pub enum AFloatAsAKey {}

/// A key that may be null.
///
/// ```
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// use std::collections::BTreeMap;
/// fn every_shape<T: Shape<Sheer>>() {}
/// every_shape::<BTreeMap<u32, Option<u32>>>();
/// ```
///
/// ```compile_fail,E0271
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// use std::collections::BTreeMap;
/// fn every_shape<T: Shape<Sheer>>() {}
/// every_shape::<BTreeMap<Option<u32>, u32>>();
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AKeyThatMayBeNull {}

/// An encoding that has no wire type, in front of a field. `u8` is one byte in a list, and a varint
/// behind an identifier.
///
/// ```
/// use brina_proto::{sheer::{encoding::Varint, field::Head}, marker::ScalarMarker};
/// const HEAD: Head = Head::field::<ScalarMarker<u8, Varint>>(1);
/// assert_eq!(HEAD.as_bytes().len(), 1);
/// ```
///
/// ```compile_fail,E0080
/// use brina_proto::{sheer::{encoding::Fixed8, field::Head}, marker::ScalarMarker};
/// const HEAD: Head = Head::field::<ScalarMarker<u8, Fixed8>>(1);
/// assert_eq!(HEAD.as_bytes().len(), 1);
/// ```
pub enum AFieldOfOneByte {}

/// The tag 0.
///
/// ```
/// use brina_proto::{sheer::field::Head, marker::StringMarker};
/// const HEAD: Head = Head::field::<StringMarker>(1);
/// assert_eq!(HEAD.as_bytes().len(), 1);
/// ```
///
/// ```compile_fail,E0080
/// use brina_proto::{sheer::field::Head, marker::StringMarker};
/// const HEAD: Head = Head::field::<StringMarker>(0);
/// assert_eq!(HEAD.as_bytes().len(), 1);
/// ```
pub enum ATagOfZero {}

/// The fields of a selector in another order than that of their places. Its bytes would hold what is
/// wanted of one field in the place of another's.
///
/// ```
/// brina_proto::message_selector! {
///   /// Of a message with two fields.
///   pub MineSelector [] MineIndex 1 {
///     a want_a set_a: () = A 0,
///     b want_b set_b: () = B 1,
///   }
/// }
/// ```
///
/// ```compile_fail,E0080
/// brina_proto::message_selector! {
///   /// Of a message with two fields.
///   pub MineSelector [] MineIndex 1 {
///     b want_b set_b: () = B 1,
///     a want_a set_a: () = A 0,
///   }
/// }
/// ```
pub enum PlacesThatDoNotAscend {}

/// A field at the place that stands for what a later version adds.
///
/// ```
/// brina_proto::message_selector! {
///   /// Of a message whose one field has the seventh place.
///   pub MineSelector [] MineIndex 1 {
///     a want_a set_a: () = A 6,
///   }
/// }
/// ```
///
/// ```compile_fail,E0080
/// brina_proto::message_selector! {
///   /// Of a message whose one field has the eighth place.
///   pub MineSelector [] MineIndex 1 {
///     a want_a set_a: () = A 7,
///   }
/// }
/// ```
pub enum NoBitBehindTheLastPlace {}

/// A set of places without a byte. It has no bit for what a later version adds.
///
/// ```
/// brina_proto::message_selector! {
///   /// Of a message without fields.
///   pub MineSelector [] MineIndex 1 {}
/// }
/// ```
///
/// ```compile_fail,E0080
/// brina_proto::message_selector! {
///   /// Of a message without fields.
///   pub MineSelector [] MineIndex 0 {}
/// }
/// ```
pub enum ASetOfNoPlaces {}

/// A field whose record is left where it stands. The loop would read its value as the records behind it.
///
/// ```
/// use brina_proto::{
///   context::DecodeCx,
///   error::DecodeError,
///   sheer::{Sheer, Reader, field::{Form, read_fields}},
/// };
/// brina_proto::message_selector! {
///   /// Of a message with one field.
///   MineSelector [] MineIndex 1 { a want_a set_a: () = A 0 }
/// }
/// fn read(r: &mut Reader<'_>, cx: &mut DecodeCx<'_, Sheer>) -> Result<(), DecodeError> {
///   read_fields::<1, _, _>(r, cx, |_| Some((MineIndex::A, Form::Value)), |_, record| record.skip())
/// }
/// ```
///
/// ```compile_fail,E0308
/// use brina_proto::{
///   context::DecodeCx,
///   error::DecodeError,
///   sheer::{Sheer, Reader, field::{Form, read_fields}},
/// };
/// brina_proto::message_selector! {
///   /// Of a message with one field.
///   MineSelector [] MineIndex 1 { a want_a set_a: () = A 0 }
/// }
/// fn read(r: &mut Reader<'_>, cx: &mut DecodeCx<'_, Sheer>) -> Result<(), DecodeError> {
///   read_fields::<1, _, _>(r, cx, |_| Some((MineIndex::A, Form::Value)), |_, _| Ok(()))
/// }
/// ```
pub enum ARecordThatNobodyReads {}

/// A container that does not say how a second record adds to it, and would let go of the first.
///
/// ```
/// use brina_proto::{
///   codec::Decode,
///   context::DecodeCx,
///   error::DecodeError,
///   sheer::{Context, Sheer, Reader, encoding::Fixed32},
///   marker::{ListMarker, ScalarMarker},
/// };
/// type Numbers = ListMarker<ScalarMarker<u32, Fixed32>>;
/// struct Mine(Vec<u32>);
/// impl<'de> Decode<'de, Sheer, Numbers> for Mine {
///   fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer>) -> Result<Self, DecodeError> {
///     <Vec<u32> as Decode<'de, Sheer, Numbers>>::decode(r, cx).map(Self)
///   }
///   fn merge(self, r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer>) -> Result<Self, DecodeError> {
///     <Vec<u32> as Decode<'de, Sheer, Numbers>>::merge(self.0, r, cx).map(Self)
///   }
/// }
/// let context = Context::default();
/// let (r, cx) = (&mut Reader::new(&[5, 1, 7, 0, 0, 0]), &mut DecodeCx::new(&context));
/// Mine(vec![1]).merge(r, cx).unwrap();
/// ```
///
/// ```compile_fail,E0080
/// use brina_proto::{
///   codec::Decode,
///   context::DecodeCx,
///   error::DecodeError,
///   sheer::{Context, Sheer, Reader, encoding::Fixed32},
///   marker::{ListMarker, ScalarMarker},
/// };
/// type Numbers = ListMarker<ScalarMarker<u32, Fixed32>>;
/// struct Mine(Vec<u32>);
/// impl<'de> Decode<'de, Sheer, Numbers> for Mine {
///   fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer>) -> Result<Self, DecodeError> {
///     <Vec<u32> as Decode<'de, Sheer, Numbers>>::decode(r, cx).map(Self)
///   }
/// }
/// let context = Context::default();
/// let (r, cx) = (&mut Reader::new(&[5, 1, 7, 0, 0, 0]), &mut DecodeCx::new(&context));
/// Mine(vec![1]).merge(r, cx).unwrap();
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AContainerThatForgetsItsFirstRecord {}

/// Too few words for the places of a message. A container at the last of them would have no bit.
///
/// ```
/// use brina_proto::{
///   context::DecodeCx,
///   error::DecodeError,
///   sheer::{Context, Sheer, Reader, field::{Form, read_fields}},
/// };
/// brina_proto::message_selector! {
///   /// Of a message whose one field has the place 64.
///   MineSelector [] MineIndex 9 { a want_a set_a: () = A 64 }
/// }
/// let context = Context::default();
/// let (r, cx) = (&mut Reader::new(&[]), &mut DecodeCx::<Sheer>::new(&context));
/// read_fields::<2, _, _>(r, cx, |_| Some((MineIndex::A, Form::Value)), |_, record| record.skip())
///   .unwrap();
/// ```
///
/// ```compile_fail,E0080
/// use brina_proto::{
///   context::DecodeCx,
///   error::DecodeError,
///   sheer::{Context, Sheer, Reader, field::{Form, read_fields}},
/// };
/// brina_proto::message_selector! {
///   /// Of a message whose one field has the place 64.
///   MineSelector [] MineIndex 9 { a want_a set_a: () = A 64 }
/// }
/// let context = Context::default();
/// let (r, cx) = (&mut Reader::new(&[]), &mut DecodeCx::<Sheer>::new(&context));
/// read_fields::<1, _, _>(r, cx, |_| Some((MineIndex::A, Form::Value)), |_, record| record.skip())
///   .unwrap();
/// ```
pub enum APlaceWithoutABit {}

/// Tags that do not ascend. A null element would not be found, and a list would be one shorter.
///
/// ```
/// const TAGS: &[u32] = brina_proto::shape::ascending(&[1, 2, 16]);
/// assert_eq!(TAGS.len(), 3);
/// ```
///
/// ```compile_fail,E0080
/// const TAGS: &[u32] = brina_proto::shape::ascending(&[1, 16, 2]);
/// assert_eq!(TAGS.len(), 3);
/// ```
pub enum TagsThatDoNotAscend {}

/// A `String` in somebody's allocator. std has none there, and packvec's text is one under any.
///
/// ```
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, marker::StringMarker};
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<packvec::Utf8Bytes<A>, A>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, marker::StringMarker};
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<String, A>();
/// }
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AStringInAnArena {}

/// A tree in somebody's allocator, in one of its shapes. A list of entries is a map under any.
///
/// ```
/// use brina_proto::{alloc::Allocator, sheer::Sheer, shape::Shape};
/// fn shapes<T: Shape<Sheer, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   shapes::<Vec<u32, A>, A>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, sheer::Sheer, shape::Shape};
/// use std::collections::BTreeSet;
/// fn shapes<T: Shape<Sheer, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   shapes::<BTreeSet<u32>, A>();
/// }
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum ATreeInAnArena {}

/// A list that names no allocator, of texts that name one. Whatever holds a type over an allocator
/// is read under the same one.
///
/// ```
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, marker::{ListMarker, StringMarker}};
/// use packvec::Utf8Bytes;
/// fn read<'de, T: Decode<'de, Sheer, ListMarker<StringMarker>>>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<Vec<Utf8Bytes>>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, marker::{ListMarker, StringMarker}};
/// use packvec::Utf8Bytes;
/// fn read<'de, T: Decode<'de, Sheer, ListMarker<StringMarker>>>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<Vec<Utf8Bytes<A>>>();
/// }
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AHolderThatNamesNoAllocator {}

/// What was read into an arena, when the arena is gone. A box of the default allocator stands for
/// one here.
///
/// ```
/// use brina_proto::{codec::Decode, context::DecodeCx, sheer::{Context, Sheer, Reader}, marker::BytesMarker};
/// use std::alloc::Global;
/// let context = Context::default();
/// let arena = Box::new(Global);
/// let read = <Vec<u8, &Box<Global>> as Decode<'_, Sheer, BytesMarker, _>>::decode(
///   &mut Reader::new(&[1, 7]),
///   &mut DecodeCx::new_in(&context, &arena),
/// );
/// assert_eq!(read.unwrap(), [7]);
/// drop(arena);
/// ```
///
/// ```compile_fail,E0505
/// use brina_proto::{codec::Decode, context::DecodeCx, sheer::{Context, Sheer, Reader}, marker::BytesMarker};
/// use std::alloc::Global;
/// let context = Context::default();
/// let arena = Box::new(Global);
/// let read = <Vec<u8, &Box<Global>> as Decode<'_, Sheer, BytesMarker, _>>::decode(
///   &mut Reader::new(&[1, 7]),
///   &mut DecodeCx::new_in(&context, &arena),
/// );
/// drop(arena);
/// assert_eq!(read.unwrap(), [7]);
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AnArenaThatIsGone {}

/// A selector over another allocator has no setter that asks the default one. Its constants and
/// `set_*` stand on `Global` alone, so `MineSelector::ALL` names no allocator, and `set_*_in`
/// takes the allocator of the selector.
///
/// ```
/// use brina_proto::selector::Selector;
/// use std::alloc::Global;
/// brina_proto::message_selector! {
///   /// Of a message that holds another of its kind.
///   pub MineSelector [; A] MineIndex 1 {
///     id want_id set_id set_id_in: () = Id 0,
///     next want_next set_next set_next_in: MineSelector<A> = Next 1,
///   }
/// }
/// let all = MineSelector::ALL;
/// let mut default_sel = MineSelector::NONE;
/// default_sel.set_next(MineSelector::of(&[MineIndex::Id])).unwrap();
/// assert!(default_sel.is_subset_of(&all));
///
/// let arena = Box::new(Global);
/// let mut in_arena = MineSelector::<&Box<Global>>::none();
/// let mut part = MineSelector::<&Box<Global>>::none();
/// part.insert(MineIndex::Id);
/// in_arena.set_next_in(part, &arena).unwrap();
/// ```
///
/// ```compile_fail,E0599
/// use std::alloc::Global;
/// brina_proto::message_selector! {
///   /// Of a message that holds another of its kind.
///   pub MineSelector [; A] MineIndex 1 {
///     id want_id set_id set_id_in: () = Id 0,
///     next want_next set_next set_next_in: MineSelector<A> = Next 1,
///   }
/// }
/// let arena = Box::new(Global);
/// let mut in_arena = MineSelector::<&Box<Global>>::none();
/// let part = MineSelector::<&Box<Global>>::none();
/// let _ = in_arena.set_next(part);
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum ASetterForAnotherAllocator {}

/// A shared list of messages has no partial form of its own, because a shared handle cannot be
/// edited in place. Use `Vec<Leg, A>` for a list of messages.
///
/// ```
/// use brina_proto::{
///   alloc::{Allocator, Global},
///   error::KeepError,
///   limits::Budget,
///   shape::{Keep, Never, OwnedShape, Selectable},
/// };
/// brina_proto::message_selector! {
///   /// Selector for `Leg`.
///   pub LegSelector [] LegIndex 1 { id want_id set_id: () = Id 0 }
/// }
/// struct Leg;
/// struct PartialLeg;
/// impl Selectable for Leg {
///   type Selector = LegSelector;
///   type Null = Never;
/// }
/// impl Keep<LegSelector> for PartialLeg {
///   fn keep(&mut self, _: &LegSelector, _: &mut Budget) -> Result<(), KeepError> {
///     Ok(())
///   }
/// }
/// impl OwnedShape for Leg {
///   type Partial = PartialLeg;
///   type PartialValue = PartialLeg;
/// }
/// fn partial<T: OwnedShape>() {}
/// fn order<A: Allocator>() {
///   partial::<Vec<Leg, A>>();
/// }
/// order::<Global>();
/// ```
///
/// ```compile_fail,E0271
/// use brina_proto::{
///   alloc::{Allocator, Global},
///   error::KeepError,
///   limits::Budget,
///   shape::{Keep, Never, OwnedShape, Selectable},
/// };
/// use packvec::DefaultSize;
/// brina_proto::message_selector! {
///   /// Selector for `Leg`.
///   pub LegSelector [] LegIndex 1 { id want_id set_id: () = Id 0 }
/// }
/// struct Leg;
/// struct PartialLeg;
/// impl Selectable for Leg {
///   type Selector = LegSelector;
///   type Null = Never;
/// }
/// impl Keep<LegSelector> for PartialLeg {
///   fn keep(&mut self, _: &LegSelector, _: &mut Budget) -> Result<(), KeepError> {
///     Ok(())
///   }
/// }
/// impl OwnedShape for Leg {
///   type Partial = PartialLeg;
///   type PartialValue = PartialLeg;
/// }
/// fn partial<T: OwnedShape>() {}
/// fn order<A: Allocator>() {
///   partial::<packvec::Vec<Leg, DefaultSize, A>>();
/// }
/// order::<Global>();
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum APackedListOfMessages {}

/// A `packvec::Vec<T, S, A>` under `list(..)` is read under its own allocator alone.
///
/// ```
/// use brina_proto::{
///   alloc::Allocator,
///   codec::Decode,
///   sheer::{Sheer, encoding::Fixed32},
///   marker::{ListMarker, ScalarMarker},
/// };
/// use packvec::DefaultSize;
/// type Numbers = ListMarker<ScalarMarker<u32, Fixed32>>;
/// fn read<'de, T: Decode<'de, Sheer, Numbers, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<packvec::Vec<u32, DefaultSize, A>, A>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   alloc::Allocator,
///   codec::Decode,
///   sheer::{Sheer, encoding::Fixed32},
///   marker::{ListMarker, ScalarMarker},
/// };
/// use packvec::DefaultSize;
/// type Numbers = ListMarker<ScalarMarker<u32, Fixed32>>;
/// fn read<'de, T: Decode<'de, Sheer, Numbers, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<packvec::Vec<u32, DefaultSize>, A>();
/// }
/// ```
#[cfg(all(any(feature = "std", feature = "alloc"), target_has_atomic = "ptr"))]
pub enum APackedListInAnotherAllocator {}

/// Without a label, `packvec::Vec<u8, S, A>` is bytes, so `packvec::Vec<T, S, A>` has no default
/// encoding for other element types: name `list(..)` on the field.
///
/// ```
/// use brina_proto::{sheer::Sheer, shape::Encodable};
/// use packvec::DefaultSize;
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<packvec::Vec<u8, DefaultSize>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::Sheer, shape::Encodable};
/// use packvec::DefaultSize;
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<packvec::Vec<u32, DefaultSize>>();
/// ```
pub enum APackedListWithoutALabel {}

/// `bytes::Bytes` takes its memory from `Global` alone. `packvec::Bytes<A>` is bytes under any
/// allocator.
///
/// ```
/// use brina_proto::{alloc::{Allocator, Global}, codec::Decode, sheer::Sheer, marker::BytesMarker};
/// fn read<'de, T: Decode<'de, Sheer, BytesMarker, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<bytes_1::Bytes, Global>();
///   read::<packvec::Bytes<A>, A>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, marker::BytesMarker};
/// fn read<'de, T: Decode<'de, Sheer, BytesMarker, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<bytes_1::Bytes, A>();
/// }
/// ```
#[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
pub enum ABytesInAnArena {}

/// The same under `list(..)`: `bytes::Bytes` is read under `Global` alone.
///
/// ```
/// use brina_proto::{
///   alloc::{Allocator, Global},
///   codec::Decode,
///   sheer::{Sheer, encoding::Fixed8},
///   marker::{ListMarker, ScalarMarker},
/// };
/// type Octets = ListMarker<ScalarMarker<u8, Fixed8>>;
/// fn read<'de, T: Decode<'de, Sheer, Octets, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<bytes_1::Bytes, Global>();
///   read::<Vec<u8, A>, A>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   alloc::Allocator,
///   codec::Decode,
///   sheer::{Sheer, encoding::Fixed8},
///   marker::{ListMarker, ScalarMarker},
/// };
/// type Octets = ListMarker<ScalarMarker<u8, Fixed8>>;
/// fn read<'de, T: Decode<'de, Sheer, Octets, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<bytes_1::Bytes, A>();
/// }
/// ```
#[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
pub enum ABytesListInAnArena {}

/// `cower::Cow<'_, str, DefaultPolicy>` owns a `String`, so it is read under `Global` alone. A
/// policy whose owned text takes `A` is read under `A`.
///
/// ```
/// use core::marker::PhantomData;
/// use brina_proto::{alloc::{Allocator, Global}, codec::Decode, sheer::Sheer, marker::StringMarker};
/// struct Packed<A>(PhantomData<A>);
/// impl<A: Allocator> cower_0_1::ToOwned<Packed<A>> for str {
///   type Owned = packvec::Utf8Bytes<A>;
///   type Storage<'a> = cower_0_1::CowRepr<'a, Self, Packed<A>>;
/// }
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<cower_0_1::Cow<'static, str>, Global>();
///   read::<cower_0_1::Cow<'static, str, Packed<A>>, A>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, marker::StringMarker};
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<cower_0_1::Cow<'static, str>, A>();
/// }
/// ```
#[cfg(all(feature = "cower_0_1", any(feature = "std", feature = "alloc")))]
pub enum ACowerTextInAnArena {}

/// `cower::Cow<'_, [u8], DefaultPolicy>` owns a `Vec<u8>`, so it is read under `Global` alone.
///
/// ```
/// use core::marker::PhantomData;
/// use brina_proto::{alloc::{Allocator, Global}, codec::Decode, sheer::Sheer, marker::BytesMarker};
/// struct Packed<A>(PhantomData<A>);
/// impl<A: Allocator> cower_0_1::ToOwned<Packed<A>> for [u8] {
///   type Owned = packvec::Bytes<A>;
///   type Storage<'a> = cower_0_1::CowRepr<'a, Self, Packed<A>>;
/// }
/// fn read<'de, T: Decode<'de, Sheer, BytesMarker, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<cower_0_1::Cow<'static, [u8]>, Global>();
///   read::<cower_0_1::Cow<'static, [u8], Packed<A>>, A>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, marker::BytesMarker};
/// fn read<'de, T: Decode<'de, Sheer, BytesMarker, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<cower_0_1::Cow<'static, [u8]>, A>();
/// }
/// ```
#[cfg(all(feature = "cower_0_1", any(feature = "std", feature = "alloc")))]
pub enum ACowerBytesInAnArena {}

/// A `cower::Cow` whose policy cannot own decoded bytes, such as `StaticPolicy`, is written and
/// not read.
///
/// ```
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, marker::StringMarker};
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, Global>>() {}
/// read::<cower_0_1::Cow<'static, str>>();
/// ```
///
/// ```compile_fail
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, marker::StringMarker};
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, Global>>() {}
/// read::<cower_0_1::Cow<'static, str, cower_0_1::StaticPolicy>>();
/// ```
#[cfg(all(feature = "cower_0_1", any(feature = "std", feature = "alloc")))]
pub enum ACowerWithAStaticPolicy {}

/// A `cower::Cow` with `BorrowedPolicy` has no owned storage, so it is written and not read.
///
/// ```
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, marker::StringMarker};
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, Global>>() {}
/// read::<cower_0_1::Cow<'static, str>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, marker::StringMarker};
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, Global>>() {}
/// read::<cower_0_1::Cow<'static, str, cower_0_1::BorrowedPolicy>>();
/// ```
#[cfg(all(feature = "cower_0_1", any(feature = "std", feature = "alloc")))]
pub enum ACowerWithABorrowedPolicy {}

/// `cower::Cow<'_, [u8], P>` has no default marker: a field that holds one names `bytes`.
///
/// ```
/// use brina_proto::{sheer::Sheer, shape::Encodable};
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<cower_0_1::Cow<'static, str>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::Sheer, shape::Encodable};
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<cower_0_1::Cow<'static, [u8]>>();
/// ```
#[cfg(feature = "cower_0_1")]
pub enum ACowerOfBytesWithoutALabel {}

/// `VecDeque<T>` is written as a list and not read.
///
/// ```
/// use std::collections::VecDeque;
/// use brina_proto::{sheer::Sheer, shape::Encodable};
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<VecDeque<u32>>();
/// ```
///
/// ```compile_fail,E0277
/// use std::collections::VecDeque;
/// use brina_proto::{codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single>>() {}
/// read::<VecDeque<u32>>();
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AVecDequeThatIsRead {}

/// A fixed-length array `[T; N]` grows through its intermediate slot when streamed, so it
/// implements `Grow` for lists of `T` but not `GrowInPlace`.
///
/// ```
/// use brina_proto::{codec::{Grow, GrowInPlace}, sheer::Sheer, numbers::Numbers};
/// fn grows<'a, C: Grow<'a, Sheer, u32>>() {}
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u32>>() {}
/// grows::<[u32; 4]>();
/// in_place::<Numbers<'_, u32>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{codec::GrowInPlace, sheer::Sheer};
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u32>>() {}
/// in_place::<[u32; 4]>();
/// ```
pub enum AnArrayCannotGrowInPlace {}

/// `HashMap` takes its memory from `Global` alone.
///
/// ```
/// use std::collections::HashMap;
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// read::<HashMap<u32, u32>, Global>();
/// ```
///
/// ```compile_fail,E0277
/// use std::collections::HashMap;
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<HashMap<u32, u32>, A>();
/// }
/// ```
#[cfg(feature = "std")]
pub enum AHashMapInAnArena {}

/// `HashSet` takes its memory from `Global` alone.
///
/// ```
/// use std::collections::HashSet;
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// read::<HashSet<u32>, Global>();
/// ```
///
/// ```compile_fail,E0277
/// use std::collections::HashSet;
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<HashSet<u32>, A>();
/// }
/// ```
#[cfg(feature = "std")]
pub enum AHashSetInAnArena {}

/// `Box<[T], A>` is read under its own allocator `A` alone.
///
/// ```
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<Box<[u32], A>, A>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// fn under<A: Allocator + Clone, B: Allocator + Clone>() {
///   read::<Box<[u32], A>, B>();
/// }
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum ABoxedSliceInTheWrongAllocator {}

/// `Rc<[T]>` takes its memory from `Global` alone.
///
/// ```
/// use std::rc::Rc;
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// read::<Rc<[u32]>, Global>();
/// ```
///
/// ```compile_fail,E0277
/// use std::rc::Rc;
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<Rc<[u32]>, A>();
/// }
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum ASharedSliceInAnArena {}

/// `half::f16` is a float and cannot stand as a map's key or a set's element.
///
/// ```
/// use brina_proto::{sheer::encoding::Fixed16, marker::{ScalarMarker, key}};
/// const _: () = key::<ScalarMarker<u16, Fixed16>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::encoding::Fixed16, marker::{ScalarMarker, key}};
/// const _: () = key::<ScalarMarker<half_2::f16, Fixed16>>();
/// ```
#[cfg(feature = "half_2")]
pub enum AHalfFloatAsAKey {}

/// `SmallVec` takes its spilled heap memory from `Global` alone.
///
/// ```
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// read::<smallvec_1::SmallVec<[u32; 4]>, Global>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<smallvec_1::SmallVec<[u32; 4]>, A>();
/// }
/// ```
#[cfg(all(feature = "smallvec_1", any(feature = "std", feature = "alloc")))]
pub enum ASmallVecInAnArena {}

/// `IndexMap` takes its memory from `Global` alone.
///
/// ```
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// read::<indexmap_2::IndexMap<u32, u32>, Global>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<indexmap_2::IndexMap<u32, u32>, A>();
/// }
/// ```
#[cfg(all(feature = "indexmap_2", feature = "std"))]
pub enum AnIndexMapInAnArena {}

/// `triomphe::Arc` takes its memory from `Global` alone.
///
/// ```
/// use brina_proto::{alloc::Global, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// read::<triomphe_0_1::Arc<u32>, Global>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{alloc::Allocator, codec::Decode, sheer::Sheer, shape::Encodable};
/// fn read<'de, T: Encodable<Sheer> + Decode<'de, Sheer, <T as Encodable<Sheer>>::Single, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<triomphe_0_1::Arc<u32>, A>();
/// }
/// ```
#[cfg(all(
  feature = "triomphe_0_1",
  any(feature = "std", feature = "alloc"),
  target_has_atomic = "ptr"
))]
pub enum ATriompheArcInAnArena {}

/// `vitrina::Presence<T>` stands at an input field with the label `presence(..)` and has no
/// `Shape` of its own.
///
/// ```
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// fn every_shape<T: Shape<Sheer>>() {}
/// every_shape::<Option<u32>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::Sheer, shape::Shape};
/// fn every_shape<T: Shape<Sheer>>() {}
/// every_shape::<vitrina::Presence<u32>>();
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum APresenceHasNoShape {}

/// A list cannot hold `vitrina::Presence<T>` elements: `Presence<T>` stands at a field and
/// nowhere else.
///
/// ```
/// use brina_proto::{sheer::Sheer, shape::Encodable};
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<Vec<Option<u32>>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::Sheer, shape::Encodable};
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<Vec<vitrina::Presence<u32>>>();
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AListOfPresences {}

/// The inner type of a `Presence` field may not be nullable (`Selectable<Null = Never>`), because
/// `Presence::Value(None)` would write no record and collide with `Presence::Absent`.
///
/// ```
/// use brina_proto::{limits::Budget, narrow::complete_presence};
/// use vitrina::Presence;
/// let mut budget = Budget::default();
/// assert_eq!(complete_presence::<u32, _>(Presence::Value(7), &mut budget), Ok(Presence::Value(7)));
/// ```
///
/// ```compile_fail,E0271
/// use brina_proto::{limits::Budget, narrow::complete_presence};
/// use vitrina::Presence;
/// let mut budget = Budget::default();
/// let _ = complete_presence::<Option<u32>, _>(Presence::Null, &mut budget);
/// ```
pub enum APresenceOfAnOption {}

/// A `Presence` field's inner marker may not be a `NullMarker`.
///
/// ```
/// use brina_proto::{
///   codec::Whole,
///   context::SizeCx,
///   sheer::{Context, encoding::Varint, field::{Head, len_presence}},
///   marker::ScalarMarker,
/// };
/// use vitrina::Presence;
/// type M = ScalarMarker<u32, Varint>;
/// const HEAD: Head = Head::field::<M>(3);
/// const CLEAR: Head = Head::null(3);
/// let ctx = Context::default();
/// assert_eq!(len_presence::<M, _, _>(&HEAD, &CLEAR, Presence::<&u32>::Null, &Whole, &mut SizeCx::new(&ctx)), 3);
/// ```
///
/// ```compile_fail,E0080
/// use brina_proto::{
///   codec::Whole,
///   context::SizeCx,
///   sheer::{Context, encoding::Varint, field::{Head, len_presence}},
///   marker::{NullMarker, ScalarMarker},
/// };
/// use vitrina::Presence;
/// type M = NullMarker<ScalarMarker<u32, Varint>>;
/// const HEAD: Head = Head::field::<M>(3);
/// const CLEAR: Head = Head::null(3);
/// let ctx = Context::default();
/// let _ = len_presence::<M, _, _>(&HEAD, &CLEAR, Presence::<&Option<u32>>::Null, &Whole, &mut SizeCx::new(&ctx));
/// ```
pub enum APresenceWithNullMarker {}

/// A foreign type without a newtype has no `Encodable` or `Shape` of its own, so it cannot fill a
/// generic position; use `as = Proxy` at a concrete field or wrap it with `leaf!`.
///
/// ```
/// use brina_proto::{sheer::Sheer, shape::Encodable};
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<u64>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{sheer::Sheer, shape::Encodable};
/// fn encodable<T: Encodable<Sheer>>() {}
/// encodable::<core::time::Duration>();
/// ```
pub enum AForeignTypeAtAGenericPosition {}

/// `WithWire` refuses an encoding that the scalar does not support (`wire = fixed32` on `u64`,
/// `wire = fixed64` on `String`).
///
/// ```
/// use brina_proto::{
///   sheer::{Sheer, encoding::Fixed64},
///   marker::WithWire,
///   shape::Encodable,
/// };
/// type Ok = <<u64 as Encodable<Sheer>>::Single as WithWire<Fixed64>>::Out;
/// let _ = core::marker::PhantomData::<Ok>;
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{Sheer, encoding::Fixed32},
///   marker::WithWire,
///   shape::Encodable,
/// };
/// type Bad = <<u64 as Encodable<Sheer>>::Single as WithWire<Fixed32>>::Out;
/// let _ = core::marker::PhantomData::<Bad>;
/// ```
pub enum AnUnsupportedWireOption {}

/// `WithPacked` refuses `packed = varint` on scalars outside 16-, 32-, and 64-bit integers.
///
/// ```
/// use brina_proto::{
///   sheer::{Sheer, encoding::Varint},
///   marker::WithPacked,
///   shape::Encodable,
/// };
/// type Ok = <<u32 as Encodable<Sheer>>::Element as WithPacked<Varint>>::Out;
/// let _ = core::marker::PhantomData::<Ok>;
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{Sheer, encoding::Varint},
///   marker::WithPacked,
///   shape::Encodable,
/// };
/// type Bad = <<u8 as Encodable<Sheer>>::Element as WithPacked<Varint>>::Out;
/// let _ = core::marker::PhantomData::<Bad>;
/// ```
pub enum AnUnsupportedPackedOption {}

/// `Repacked` refuses a map marker at the field level because a map has two packed elements (keys
/// and values): write `map(key(packed = varint))` or `map(value(packed = varint))`.
///
/// ```
/// use brina_proto::{
///   sheer::{Sheer, encoding::Varint},
///   marker::Repacked,
///   shape::Encodable,
/// };
/// type Ok = <<Vec<u32> as Encodable<Sheer>>::Single as Repacked<Varint>>::Out;
/// let _ = core::marker::PhantomData::<Ok>;
/// ```
///
/// ```compile_fail,E0277
/// use std::collections::BTreeMap;
/// use brina_proto::{
///   sheer::{Sheer, encoding::Varint},
///   marker::Repacked,
///   shape::Encodable,
/// };
/// type Bad = <<BTreeMap<u32, u64> as Encodable<Sheer>>::Single as Repacked<Varint>>::Out;
/// let _ = core::marker::PhantomData::<Bad>;
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AMapRepackedAtFieldLevel {}

/// A `Proxy` whose `Repr` is read under `Global` alone (such as `String`) cannot decode `Via`
/// under an arena allocator.
///
/// ```
/// use brina_proto::{
///   alloc::Global,
///   codec::Decode,
///   error::Rejected,
///   sheer::Sheer,
///   marker::StringMarker,
///   proxy::{Proxy, Via},
/// };
/// struct Label(String);
/// struct AsText;
/// impl Proxy for AsText {
///   type For = Label;
///   type Repr = String;
///   fn to_repr(value: &Label) -> String { value.0.clone() }
///   fn from_repr(repr: String) -> Result<Label, Rejected> { Ok(Label(repr)) }
/// }
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, A>, A>() {}
/// read::<Via<AsText, Label>, Global>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   alloc::Allocator,
///   codec::Decode,
///   error::Rejected,
///   sheer::Sheer,
///   marker::StringMarker,
///   proxy::{Proxy, Via},
/// };
/// struct Label(String);
/// struct AsText;
/// impl Proxy for AsText {
///   type For = Label;
///   type Repr = String;
///   fn to_repr(value: &Label) -> String { value.0.clone() }
///   fn from_repr(repr: String) -> Result<Label, Rejected> { Ok(Label(repr)) }
/// }
/// fn read<'de, T: Decode<'de, Sheer, StringMarker, A>, A>() {}
/// fn under<A: Allocator + Clone>() {
///   read::<Via<AsText, Label>, A>();
/// }
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AGlobalProxyInAnArena {}

/// `Proxy::Repr` must not be nullable (`Selectable<Null = Never>`): wrap the field in `Option`
/// and use [`NullableOf`](crate::proxy::NullableOf) for nullable foreign values.
///
/// ```
/// use brina_proto::{
///   codec::ItemWriter,
///   error::Rejected,
///   sheer::{Sheer, encoding::Varint},
///   marker::{NullMarker, ScalarMarker},
///   proxy::{NullableOf, Proxy, ViaItem},
/// };
/// struct Wrap(u32);
/// struct AsU32;
/// impl Proxy for AsU32 {
///   type For = Wrap;
///   type Repr = u32;
///   fn to_repr(value: &Wrap) -> u32 { value.0 }
///   fn from_repr(repr: u32) -> Result<Wrap, Rejected> { Ok(Wrap(repr)) }
/// }
/// type M = ScalarMarker<u32, Varint>;
/// let writer: NullableOf<M, ViaItem<AsU32>> = NullableOf::new(ViaItem::new());
/// assert!(!ItemWriter::<Sheer, NullMarker<M>, Option<Wrap>>::present(&writer, &None));
/// assert!(ItemWriter::<Sheer, NullMarker<M>, Option<Wrap>>::present(&writer, &Some(Wrap(7))));
/// ```
///
/// ```compile_fail,E0271
/// use brina_proto::{error::Rejected, proxy::Proxy};
/// struct MaybeNum(Option<u32>);
/// struct AsOption;
/// impl Proxy for AsOption {
///   type For = MaybeNum;
///   type Repr = Option<u32>;
///   fn to_repr(value: &MaybeNum) -> Option<u32> { value.0 }
///   fn from_repr(repr: Option<u32>) -> Result<MaybeNum, Rejected> { Ok(MaybeNum(repr)) }
/// }
/// ```
pub enum ANullableProxyRepr {}

/// `leaf!` refuses byte arrays `[u8; 16]` and `[u8; 32]` because an unlabelled byte array is a
/// list; use `as = P, wire = fixed128` (or `wire = fixed256`) on the field instead.
///
/// ```
/// use brina_proto::{error::Rejected, proxy::Proxy};
/// #[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// struct GoodId(u64);
/// impl Proxy for GoodId {
///   type For = Self;
///   type Repr = u64;
///   fn to_repr(value: &Self) -> u64 { value.0 }
///   fn from_repr(repr: u64) -> Result<Self, Rejected> { Ok(Self(repr)) }
/// }
/// brina_proto::leaf!(GoodId: Sheer);
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{error::Rejected, proxy::Proxy};
/// #[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// struct Digest16([u8; 16]);
/// impl Proxy for Digest16 {
///   type For = Self;
///   type Repr = [u8; 16];
///   fn to_repr(value: &Self) -> [u8; 16] { value.0 }
///   fn from_repr(repr: [u8; 16]) -> Result<Self, Rejected> { Ok(Self(repr)) }
/// }
/// brina_proto::leaf!(Digest16: Sheer);
/// ```
pub enum ALeafOverByteArray {}

/// `Via::merge` and `Via::partial_merge` refuse merging container or message markers: put the
/// proxy on the element (`list(as = P)`) instead.
///
/// ```
/// use brina_proto::{
///   codec::Decode,
///   context::DecodeCx,
///   error::Rejected,
///   sheer::{Context, Sheer, Reader, encoding::Varint},
///   marker::ScalarMarker,
///   proxy::{Proxy, Via},
/// };
/// #[derive(Debug, PartialEq, Eq)]
/// struct Wrap(u32);
/// struct AsU32;
/// impl Proxy for AsU32 {
///   type For = Wrap;
///   type Repr = u32;
///   fn to_repr(value: &Wrap) -> u32 { value.0 }
///   fn from_repr(repr: u32) -> Result<Wrap, Rejected> { Ok(Wrap(repr)) }
/// }
/// type M = ScalarMarker<u32, Varint>;
/// let ctx = Context::default();
/// let merged = <Via<AsU32, Wrap> as Decode<'_, Sheer, M>>::merge(
///   Via::new(Wrap(1)),
///   &mut Reader::new(&[2]),
///   &mut DecodeCx::new(&ctx),
/// ).unwrap();
/// assert_eq!(merged.into_inner(), Wrap(2));
/// ```
///
/// ```compile_fail,E0080
/// use brina_proto::{
///   codec::Decode,
///   context::DecodeCx,
///   error::Rejected,
///   sheer::{Context, Sheer, Reader},
///   proxy::{Proxy, Via},
///   shape::Encodable,
/// };
/// struct Bucket(Vec<u32>);
/// struct AsBucket;
/// impl Proxy for AsBucket {
///   type For = Bucket;
///   type Repr = Vec<u32>;
///   fn to_repr(value: &Bucket) -> Vec<u32> { value.0.clone() }
///   fn from_repr(repr: Vec<u32>) -> Result<Bucket, Rejected> { Ok(Bucket(repr)) }
/// }
/// type BucketList = <Vec<u32> as Encodable<Sheer>>::Single;
/// let ctx = Context::default();
/// let _ = <Via<AsBucket, Bucket> as Decode<'_, Sheer, BucketList>>::merge(
///   Via::new(Bucket(Vec::new())),
///   &mut Reader::new(&[]),
///   &mut DecodeCx::new(&ctx),
/// );
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AViaMergeOnAContainer {}

/// `SameAlloc` is sealed to the allocator type itself, so no external type can implement it for
/// another allocator.
///
/// ```
/// use brina_proto::{
///   alloc::{Allocator, Global},
///   sheer::selector::SameAlloc,
/// };
/// fn same<A: Allocator + Clone, B: Allocator + Clone>()
/// where
///   A: SameAlloc<B>,
/// {
/// }
/// same::<Global, Global>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   alloc::{Allocator, Global},
///   context::DecodeCx,
///   error::DecodeError,
///   sheer::{
///     Sheer, Reader,
///     selector::{ReadSelector, SameAlloc, UnknownPart},
///   },
///   selector::Hold,
/// };
/// #[derive(Clone)]
/// struct Mine<A>(A);
/// impl<A: Clone> SameAlloc<Global> for Mine<A>
/// where
///   Mine<A>: Allocator,
/// {
///   fn read_held<S, H>(
///     _: &mut H,
///     _: &mut Reader<'_>,
///     _: &mut UnknownPart<Self>,
///     _: &mut DecodeCx<'_, Sheer, Self>,
///   ) -> Result<(), DecodeError>
///   where
///     S: ReadSelector<Global>,
///     H: Hold<S, Self>,
///   {
///     unreachable!()
///   }
/// }
/// ```
pub enum ASameAllocOfAUsersOwn {}

/// An `inside` selector holds no boxes, so every field selector inside it must also stand in place
/// (a leaf or another `inside` selector), checked where it is declared.
///
/// ```
/// brina_proto::message_selector! {
///   /// Stands in place.
///   tagged inside pub InnerSel [] InnerIndex 1 {
///     a want_a set_a: () = A 0,
///   }
/// }
/// brina_proto::message_selector! {
///   /// Holds an `inside` field in place.
///   tagged inside pub OuterSel [] OuterIndex 1 {
///     inner want_inner set_inner: InnerSel = Inner 0,
///   }
/// }
/// let _ = OuterSel::ALL;
/// ```
///
/// ```compile_fail,E0277
/// brina_proto::message_selector! {
///   /// Held behind a pointer (`Part`).
///   tagged pub BoxedSel [] BoxedIndex 1 {
///     a want_a set_a: () = A 0,
///   }
/// }
/// brina_proto::message_selector! {
///   /// Rejected at declaration because `BoxedSel` stands behind a pointer.
///   tagged inside pub BadInside [] BadInsideIndex 1 {
///     boxed want_boxed set_boxed: BoxedSel = Boxed 0,
///   }
/// }
/// ```
pub enum AnInsideSelectorOverABox {}

/// An allocator-generic selector (`[; A]`) cannot hold an unmarked selector whose parts sit behind
/// a `Global` pointer; mark the inner message or hold an `inside` selector instead.
///
/// ```
/// brina_proto::message_selector! {
///   /// Stands in place and takes no allocator.
///   tagged inside pub InnerSel [] InnerIndex 1 {
///     a want_a set_a: () = A 0,
///   }
/// }
/// brina_proto::message_selector! {
///   /// Allocator-generic selector over an `inside` field.
///   tagged pub OuterSel [; A] OuterIndex 1 {
///     inner want_inner set_inner set_inner_in: InnerSel = Inner 0,
///   }
/// }
/// let _ = OuterSel::ALL;
/// ```
///
/// ```compile_fail,E0277
/// brina_proto::message_selector! {
///   /// Unmarked selector holding a boxed sub-selector in `Global`.
///   tagged pub LeafSel [] LeafIndex 1 {
///     a want_a set_a: () = A 0,
///   }
/// }
/// brina_proto::message_selector! {
///   /// Unmarked selector with a `Global` box.
///   tagged pub UnmarkedSel [] UnmarkedIndex 1 {
///     leaf want_leaf set_leaf: LeafSel = Leaf 0,
///   }
/// }
/// brina_proto::message_selector! {
///   /// Rejected because `UnmarkedSel` holds a `Global` box.
///   tagged pub BadOuter [; A] BadOuterIndex 1 {
///     child want_child set_child set_child_in: UnmarkedSel = Child 0,
///   }
/// }
/// ```
pub enum AMarkedSelectorOverAnUnmarkedOne {}

/// Containers whose growing buffer differs from their final form (`Rc<[T]>`, `Arc<[T]>`,
/// `Box<[T]>`, `packvec::Vec<T>`) implement `Grow` but not `GrowInPlace`.
///
/// ```
/// use std::collections::{BTreeMap, BTreeSet};
/// use brina_proto::{codec::GrowInPlace, sheer::Sheer};
/// fn in_place<'a, E, C: GrowInPlace<'a, Sheer, E>>() {}
/// in_place::<u8, Vec<u8>>();
/// in_place::<u8, BTreeSet<u8>>();
/// in_place::<(u8, u8), BTreeMap<u8, u8>>();
/// ```
///
/// ```compile_fail,E0277
/// use std::rc::Rc;
/// use brina_proto::{codec::GrowInPlace, sheer::Sheer};
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u8>>() {}
/// in_place::<Rc<[u8]>>();
/// ```
///
/// ```compile_fail,E0277
/// use std::sync::Arc;
/// use brina_proto::{codec::GrowInPlace, sheer::Sheer};
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u8>>() {}
/// in_place::<Arc<[u8]>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{codec::GrowInPlace, sheer::Sheer};
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u8>>() {}
/// in_place::<Box<[u8]>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{codec::GrowInPlace, sheer::Sheer};
/// use packvec::DefaultSize;
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u8>>() {}
/// in_place::<packvec::Vec<u8, DefaultSize>>();
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
pub enum AContainerThatCannotGrowInPlace {}

/// `bytes::Bytes` grows in a `Vec<u8>` until close, so it implements `Grow` but not `GrowInPlace`.
///
/// ```
/// use brina_proto::{codec::{Grow, GrowInPlace}, sheer::Sheer};
/// fn grows<'a, C: Grow<'a, Sheer, u8>>() {}
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u8>>() {}
/// grows::<bytes_1::Bytes>();
/// in_place::<Vec<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{codec::GrowInPlace, sheer::Sheer};
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u8>>() {}
/// in_place::<bytes_1::Bytes>();
/// ```
#[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
pub enum ABytesThatCannotGrowInPlace {}

/// `triomphe::Arc<[T]>` grows in a `Vec<T>` until close, so it implements `Grow` but not
/// `GrowInPlace`.
///
/// ```
/// use brina_proto::{codec::{Grow, GrowInPlace}, sheer::Sheer};
/// fn grows<'a, C: Grow<'a, Sheer, u8>>() {}
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u8>>() {}
/// grows::<triomphe_0_1::Arc<[u8]>>();
/// in_place::<Vec<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{codec::GrowInPlace, sheer::Sheer};
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u8>>() {}
/// in_place::<triomphe_0_1::Arc<[u8]>>();
/// ```
#[cfg(all(
  feature = "triomphe_0_1",
  any(feature = "std", feature = "alloc"),
  target_has_atomic = "ptr"
))]
pub enum ATriompheSliceThatCannotGrowInPlace {}

/// `GrowInPlace` is sealed to crate-verified containers whose `Grow::close` and `Grow::resume` are
/// the identity; external types cannot implement it even when `Grow::Growing = Self`.
///
/// ```
/// use brina_proto::{sheer::Sheer, codec::GrowInPlace, numbers::Numbers};
/// fn in_place<'a, C: GrowInPlace<'a, Sheer, u32>>() {}
/// in_place::<Numbers<'_, u32>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{Sheer, Record},
///   codec::{Grow, GrowInPlace},
///   context::DecodeCx,
///   error::DecodeError,
/// };
/// struct Mine;
/// impl<'a> Grow<'a, Sheer, u32> for Mine {
///   type Growing = Self;
///   fn begin(_: u32, _: usize, _: Record<'a>, _: &mut DecodeCx<'_, Sheer>) -> Result<Self, DecodeError> {
///     Ok(Self)
///   }
///   fn resume(self, _: usize, _: &mut DecodeCx<'_, Sheer>) -> Result<Self, DecodeError> {
///     Ok(self)
///   }
///   fn grow(_: &mut Self, _: u32, _: usize, _: Record<'a>, _: &mut DecodeCx<'_, Sheer>) -> Result<(), DecodeError> {
///     Ok(())
///   }
///   fn join(_: &mut Self, _: Self, _: usize, _: Record<'a>, _: &mut DecodeCx<'_, Sheer>) -> Result<(), DecodeError> {
///     Ok(())
///   }
///   fn close(growing: Self, _: usize, _: &mut DecodeCx<'_, Sheer>) -> Result<Self, DecodeError> {
///     Ok(growing)
///   }
/// }
/// impl<'a> GrowInPlace<'a, Sheer, u32> for Mine {}
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{Sheer, Record},
///   codec::{Grow, GrowInPlace},
///   context::DecodeCx,
///   error::DecodeError,
/// };
/// struct Buffered;
/// struct Staging;
/// impl<'a> Grow<'a, Sheer, u32> for Buffered {
///   type Growing = Staging;
///   fn begin(_: u32, _: usize, _: Record<'a>, _: &mut DecodeCx<'_, Sheer>) -> Result<Staging, DecodeError> {
///     Ok(Staging)
///   }
///   fn resume(self, _: usize, _: &mut DecodeCx<'_, Sheer>) -> Result<Staging, DecodeError> {
///     Ok(Staging)
///   }
///   fn grow(_: &mut Staging, _: u32, _: usize, _: Record<'a>, _: &mut DecodeCx<'_, Sheer>) -> Result<(), DecodeError> {
///     Ok(())
///   }
///   fn join(_: &mut Staging, _: Self, _: usize, _: Record<'a>, _: &mut DecodeCx<'_, Sheer>) -> Result<(), DecodeError> {
///     Ok(())
///   }
///   fn close(_: Staging, _: usize, _: &mut DecodeCx<'_, Sheer>) -> Result<Self, DecodeError> {
///     Ok(Self)
///   }
/// }
/// impl<'a> GrowInPlace<'a, Sheer, u32> for Buffered {}
/// ```
pub enum AGrowInPlaceIsSealed {}

/// Streamed map writers (whole, selected, presence, and fetched) require `KeyMarker` on the key
/// marker so nullable and floating-point keys cannot be encoded as map keys.
///
/// ```
/// use brina_proto::{
///   sheer::{
///     Context, SingleOf,
///     fetch::{self, Tag as _},
///     field::Head,
///     field_encoder::{FieldWriter, Unnamed},
///     stream::StreamIds,
///   },
///   codec::EachEntry,
///   selector::Want,
/// };
/// use vitrina::Presence;
///
/// struct Pairs<'a, K, V>(&'a [(K, V)]);
/// impl<K, V> EachEntry<K, V> for Pairs<'_, K, V> {
///   fn each<X>(&self, mut f: impl FnMut(&K, &V) -> Result<(), X>) -> Result<(), X> {
///     for (k, v) in self.0 {
///       f(k, v)?;
///     }
///     Ok(())
///   }
/// }
///
/// type M = SingleOf<u32>;
/// let cx = Context::default();
/// let ids = StreamIds::map(1);
/// let null = Head::null(1);
/// let entries = Pairs(&[(1_u32, 7_u32)]);
/// let mut buf = [0_u8; 64];
/// let mut writer = FieldWriter::new(&mut buf, &cx, Unnamed);
/// writer.map::<M, M, _, _, _>(&ids, &entries).unwrap();
/// writer.selected_map::<M, M, _, _, _>(&ids, &entries, Want::All).unwrap();
/// writer.presence_map::<M, M, _, _, _>(&ids, &null, Presence::Value(&entries)).unwrap();
/// writer
///   .selected_presence_map::<M, M, _, _, _>(&ids, &null, Presence::Value(&entries), Want::All)
///   .unwrap();
/// fetch::map_stream::<M, M, u32, u32>(ids).write(&mut writer, &entries).unwrap();
/// fetch::presence_map_stream::<M, M, u32, u32>(ids, null)
///   .write(&mut writer, &Presence::Value(Pairs(&[(1_u32, 7_u32)])))
///   .unwrap();
/// fetch::selected_map_stream::<M, M, u32, u32>(ids, Want::All)
///   .write(&mut writer, &entries)
///   .unwrap();
/// fetch::selected_presence_map_stream::<M, M, u32, u32>(ids, null, Want::All)
///   .write(&mut writer, &Presence::Value(Pairs(&[(1_u32, 7_u32)])))
///   .unwrap();
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{
///     Context, SingleOf,
///     field_encoder::{FieldWriter, Unnamed},
///     stream::StreamIds,
///   },
///   codec::EachEntry,
///   marker::NullMarker,
/// };
/// struct Pairs<'a, K, V>(&'a [(K, V)]);
/// impl<K, V> EachEntry<K, V> for Pairs<'_, K, V> {
///   fn each<X>(&self, mut f: impl FnMut(&K, &V) -> Result<(), X>) -> Result<(), X> {
///     for (k, v) in self.0 {
///       f(k, v)?;
///     }
///     Ok(())
///   }
/// }
/// type M = SingleOf<u32>;
/// let cx = Context::default();
/// let mut buf = [0_u8; 32];
/// let mut writer = FieldWriter::new(&mut buf, &cx, Unnamed);
/// let entries = Pairs(&[(None::<u32>, 7_u32)]);
/// let _ = writer.map::<NullMarker<M>, M, _, _, _>(&StreamIds::map(1), &entries);
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{
///     Context, SingleOf,
///     field_encoder::{FieldWriter, Unnamed},
///     stream::StreamIds,
///   },
///   codec::EachEntry,
///   marker::NullMarker,
///   selector::Want,
/// };
/// struct Pairs<'a, K, V>(&'a [(K, V)]);
/// impl<K, V> EachEntry<K, V> for Pairs<'_, K, V> {
///   fn each<X>(&self, mut f: impl FnMut(&K, &V) -> Result<(), X>) -> Result<(), X> {
///     for (k, v) in self.0 {
///       f(k, v)?;
///     }
///     Ok(())
///   }
/// }
/// type M = SingleOf<u32>;
/// let cx = Context::default();
/// let mut buf = [0_u8; 32];
/// let mut writer = FieldWriter::new(&mut buf, &cx, Unnamed);
/// let entries = Pairs(&[(None::<u32>, 7_u32)]);
/// let _ = writer.selected_map::<NullMarker<M>, M, _, _, _>(&StreamIds::map(1), &entries, Want::All);
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{
///     Context, SingleOf,
///     field::Head,
///     field_encoder::{FieldWriter, Unnamed},
///     stream::StreamIds,
///   },
///   codec::EachEntry,
///   marker::NullMarker,
/// };
/// use vitrina::Presence;
/// struct Pairs<'a, K, V>(&'a [(K, V)]);
/// impl<K, V> EachEntry<K, V> for Pairs<'_, K, V> {
///   fn each<X>(&self, mut f: impl FnMut(&K, &V) -> Result<(), X>) -> Result<(), X> {
///     for (k, v) in self.0 {
///       f(k, v)?;
///     }
///     Ok(())
///   }
/// }
/// type M = SingleOf<u32>;
/// let cx = Context::default();
/// let mut buf = [0_u8; 32];
/// let mut writer = FieldWriter::new(&mut buf, &cx, Unnamed);
/// let entries = Pairs(&[(None::<u32>, 7_u32)]);
/// let _ = writer.presence_map::<NullMarker<M>, M, _, _, _>(
///   &StreamIds::map(1),
///   &Head::null(1),
///   Presence::Value(&entries),
/// );
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{
///     Context, SingleOf,
///     field::Head,
///     field_encoder::{FieldWriter, Unnamed},
///     stream::StreamIds,
///   },
///   codec::EachEntry,
///   marker::NullMarker,
///   selector::Want,
/// };
/// use vitrina::Presence;
/// struct Pairs<'a, K, V>(&'a [(K, V)]);
/// impl<K, V> EachEntry<K, V> for Pairs<'_, K, V> {
///   fn each<X>(&self, mut f: impl FnMut(&K, &V) -> Result<(), X>) -> Result<(), X> {
///     for (k, v) in self.0 {
///       f(k, v)?;
///     }
///     Ok(())
///   }
/// }
/// type M = SingleOf<u32>;
/// let cx = Context::default();
/// let mut buf = [0_u8; 32];
/// let mut writer = FieldWriter::new(&mut buf, &cx, Unnamed);
/// let entries = Pairs(&[(None::<u32>, 7_u32)]);
/// let _ = writer.selected_presence_map::<NullMarker<M>, M, _, _, _>(
///   &StreamIds::map(1),
///   &Head::null(1),
///   Presence::Value(&entries),
///   Want::All,
/// );
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{SingleOf, fetch, stream::StreamIds},
///   marker::NullMarker,
/// };
/// type M = SingleOf<u32>;
/// let _ = fetch::map_stream::<NullMarker<M>, M, Option<u32>, u32>(StreamIds::map(1));
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{SingleOf, fetch, field::Head, stream::StreamIds},
///   marker::NullMarker,
/// };
/// type M = SingleOf<u32>;
/// let _ = fetch::presence_map_stream::<NullMarker<M>, M, Option<u32>, u32>(
///   StreamIds::map(1),
///   Head::null(1),
/// );
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{SingleOf, fetch, stream::StreamIds},
///   marker::NullMarker,
///   selector::Want,
/// };
/// type M = SingleOf<u32>;
/// let _ = fetch::selected_map_stream::<NullMarker<M>, M, Option<u32>, u32>(
///   StreamIds::map(1),
///   Want::All,
/// );
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{SingleOf, fetch, field::Head, stream::StreamIds},
///   marker::NullMarker,
///   selector::Want,
/// };
/// type M = SingleOf<u32>;
/// let _ = fetch::selected_presence_map_stream::<NullMarker<M>, M, Option<u32>, u32>(
///   StreamIds::map(1),
///   Head::null(1),
///   Want::All,
/// );
/// ```
///
/// ```compile_fail,E0277
/// use brina_proto::{
///   sheer::{
///     Context, SingleOf,
///     field_encoder::{FieldWriter, Unnamed},
///     stream::StreamIds,
///   },
///   codec::EachEntry,
/// };
/// struct Pairs<'a, K, V>(&'a [(K, V)]);
/// impl<K, V> EachEntry<K, V> for Pairs<'_, K, V> {
///   fn each<X>(&self, mut f: impl FnMut(&K, &V) -> Result<(), X>) -> Result<(), X> {
///     for (k, v) in self.0 {
///       f(k, v)?;
///     }
///     Ok(())
///   }
/// }
/// let cx = Context::default();
/// let mut buf = [0_u8; 32];
/// let mut writer = FieldWriter::new(&mut buf, &cx, Unnamed);
/// let entries = Pairs(&[(1.0_f32, 7_u32)]);
/// let _ = writer.map::<SingleOf<f32>, SingleOf<u32>, _, _, _>(&StreamIds::map(1), &entries);
/// ```
pub enum AStreamedMapNeedsAKeyMarker {}
