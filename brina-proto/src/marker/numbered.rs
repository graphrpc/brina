//! Markers for a union and for an interface.

use core::marker::PhantomData;

use super::{Marker, NonNullMarker, Wire, sealed::Sealed};
use crate::{
  shape::Selectable,
  sheer::{Sheer, WireType},
};

/// A union, in any of its shapes.
pub struct UnionMarker<T>(PhantomData<fn() -> T>);
/// An interface dispatch value, in any of its shapes.
pub struct InterfaceMarker<T>(PhantomData<fn() -> T>);

impl<T> Sealed for UnionMarker<T> {}
impl<T> Sealed for InterfaceMarker<T> {}
impl<T: Selectable> Marker for UnionMarker<T> {
  type Selector = T::Selector;
  const MERGES: bool = false;
}
impl<T: Selectable> Marker for InterfaceMarker<T> {
  type Selector = T::Selector;
  const MERGES: bool = false;
}
impl<T: Selectable> NonNullMarker for UnionMarker<T> {}
impl<T: Selectable> NonNullMarker for InterfaceMarker<T> {}
impl<T: Selectable> Wire<Sheer> for UnionMarker<T> {
  const WIRE_TYPE: Option<WireType> = Some(WireType::LengthDelimited);
}
impl<T: Selectable> Wire<Sheer> for InterfaceMarker<T> {
  const WIRE_TYPE: Option<WireType> = Some(WireType::LengthDelimited);
}
