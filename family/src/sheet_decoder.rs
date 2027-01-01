//! Field-by-field reading of a marked Sheet.

use super::{Sheet, SheetIndex, SheetSelector, field_of};
use crate::{NonNull, Scope};
use brina_proto::{
  alloc::{Allocator, Global},
  brina::{
    Brina, Context, SingleOf, ValueOf,
    field::cursor::{ChildCursor, Cursor, Opens},
    field_decoder::{List, PartialList, PartialValue, Value},
  },
  error::DecodeError,
  marker::ObjectMarker,
  selector::{Place, Want},
  shape::{EncodeParam, OwnedArg},
};
use core::marker::PhantomData;

type State<'de, 'c, A> = Cursor<'de, 'c, SheetIndex, 1, A>;
type One<'f, 'de, 'c, A, M> = Value<'f, 'de, 'c, SheetIndex, 1, A, M>;
type SomeOne<'f, 'de, 'c, 's, A, M> = PartialValue<'f, 'de, 'c, 's, SheetIndex, 1, A, M>;
type Many<'f, 'de, 'c, A, MC, M> = List<'f, 'de, 'c, SheetIndex, 1, A, MC, M>;
type SomeMany<'f, 'de, 'c, 's, A, MC, M> = PartialList<'f, 'de, 'c, 's, SheetIndex, 1, A, MC, M>;

/// A known field of a whole sheet.
pub enum SheetField<'f, 'de, 'c, T: EncodeParam<Scope, Brina>, A: Allocator + Clone = Global> {
  /// Tag 1, packed or streamed.
  Items(Many<'f, 'de, 'c, A, SingleOf<Vec<T, A>>, SingleOf<T>>),
  /// Tag 2.
  Maybe(One<'f, 'de, 'c, A, SingleOf<T>>),
  /// Tag 3.
  First(One<'f, 'de, 'c, A, SingleOf<NonNull<T>>>),
  /// Tag 4, packed or streamed.
  Feed(Many<'f, 'de, 'c, A, SingleOf<Vec<T, A>>, SingleOf<T>>),
}

/// A selected field, with the selector of each child already bound.
pub enum PartialSheetField<
  'f,
  'de,
  'c,
  's,
  T: EncodeParam<Scope, Brina>,
  A: Allocator + Clone = Global,
> {
  /// Tag 1, packed or streamed.
  Items(SomeMany<'f, 'de, 'c, 's, A, ValueOf<Vec<T, A>>, SingleOf<T>>),
  /// Tag 2.
  Maybe(SomeOne<'f, 'de, 'c, 's, A, ValueOf<T>>),
  /// Tag 3.
  First(SomeOne<'f, 'de, 'c, 's, A, ValueOf<NonNull<T>>>),
  /// Tag 4, packed or streamed.
  Feed(SomeMany<'f, 'de, 'c, 's, A, ValueOf<Vec<T, A>>, SingleOf<T>>),
}

/// A walk of one sheet, owning one call-wide budget.
pub struct SheetDecoder<'de, 'c, T: EncodeParam<Scope, Brina>, A: Allocator + Clone = Global> {
  cursor: State<'de, 'c, A>,
  marker: PhantomData<fn() -> T>,
}
impl<'de, 'c, T: EncodeParam<Scope, Brina>, A: Allocator + Clone> SheetDecoder<'de, 'c, T, A> {
  /// Returns the next known record, skipping a handle left unused.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the message was
  /// sound.
  #[inline]
  #[allow(
    clippy::should_implement_trait,
    reason = "lending cursor borrows &mut self"
  )]
  pub fn next(&mut self) -> Result<Option<SheetField<'_, 'de, 'c, T, A>>, DecodeError> {
    let Some(field) = self.cursor.next(|key| field_of::<T>(key), |_| true)? else {
      return Ok(None);
    };
    Ok(Some(match field {
      SheetIndex::Items => SheetField::Items(self.cursor.list(Sheet::<T>::__ITEMS)),
      SheetIndex::Maybe => SheetField::Maybe(self.cursor.value()),
      SheetIndex::First => SheetField::First(self.cursor.value()),
      SheetIndex::Feed => SheetField::Feed(self.cursor.list(Sheet::<T>::__FEED)),
    }))
  }
}

/// A walk through a selection, whose allocator may differ from the destination's.
pub struct PartialSheetDecoder<
  'de,
  'c,
  's,
  T: EncodeParam<Scope, Brina>,
  A: Allocator + Clone = Global,
  S: Allocator + Clone = Global,
> {
  cursor: State<'de, 'c, A>,
  selector: &'s SheetSelector<T::Selector, S>,
  marker: PhantomData<fn() -> T>,
}
impl<'de, 'c, 's, T: EncodeParam<Scope, Brina>, A: Allocator + Clone, S: Allocator + Clone>
  PartialSheetDecoder<'de, 'c, 's, T, A, S>
{
  /// Returns the next wanted field after classifying the full key.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the message was
  /// sound.
  #[inline]
  #[allow(
    clippy::should_implement_trait,
    reason = "lending cursor borrows &mut self"
  )]
  pub fn next(&mut self) -> Result<Option<PartialSheetField<'_, 'de, 'c, 's, T, A>>, DecodeError> {
    let selector = self.selector;
    let Some(field) = self
      .cursor
      .next(|key| field_of::<T>(key), |field| selector.contains(field))?
    else {
      return Ok(None);
    };
    Ok(Some(match field {
      SheetIndex::Items => PartialSheetField::Items(
        self
          .cursor
          .partial_list(Sheet::<T>::__ITEMS, selector.want_items()),
      ),
      SheetIndex::Maybe => {
        PartialSheetField::Maybe(self.cursor.partial_value(selector.want_maybe()))
      }
      SheetIndex::First => {
        PartialSheetField::First(self.cursor.partial_value(selector.want_first()))
      }
      SheetIndex::Feed => PartialSheetField::Feed(
        self
          .cursor
          .partial_list(Sheet::<T>::__FEED, selector.want_feed()),
      ),
    }))
  }
}

impl<T: EncodeParam<Scope, Brina>> Sheet<T> {
  /// Walks known fields with the default allocator.
  pub fn decoder<'de, 'c>(input: &'de [u8], context: &'c Context) -> SheetDecoder<'de, 'c, T> {
    Self::decoder_in(input, context, Global)
  }
  /// Walks requested fields with the default allocator.
  pub fn partial_decoder<'de, 'c, 's, S: Allocator + Clone>(
    input: &'de [u8],
    selector: &'s SheetSelector<T::Selector, S>,
    context: &'c Context,
  ) -> PartialSheetDecoder<'de, 'c, 's, T, Global, S> {
    Self::partial_decoder_in(input, selector, context, Global)
  }
}
impl<T: EncodeParam<Scope, Brina>, A: Allocator + Clone> Sheet<T, A> {
  /// Walks known fields with the supplied allocator.
  pub fn decoder_in<'de, 'c>(
    input: &'de [u8],
    context: &'c Context,
    alloc: A,
  ) -> SheetDecoder<'de, 'c, T, A> {
    SheetDecoder {
      cursor: Cursor::new_in(input, context, alloc),
      marker: PhantomData,
    }
  }
  /// Walks requested fields with the supplied allocator and an independently allocated selector.
  pub fn partial_decoder_in<'de, 'c, 's, S: Allocator + Clone>(
    input: &'de [u8],
    selector: &'s SheetSelector<T::Selector, S>,
    context: &'c Context,
    alloc: A,
  ) -> PartialSheetDecoder<'de, 'c, 's, T, A, S> {
    PartialSheetDecoder {
      cursor: Cursor::new_in(input, context, alloc),
      selector,
      marker: PhantomData,
    }
  }
}

/// A whole sheet walk borrowed from a parent field.
pub struct SheetChildDecoder<
  'p,
  'de,
  'c,
  T: EncodeParam<Scope, Brina>,
  A: Allocator + Clone = Global,
> {
  cursor: ChildCursor<'p, 'de, 'c, SheetIndex, 1, A>,
  marker: PhantomData<fn() -> T>,
}

impl<'de, 'c, T: EncodeParam<Scope, Brina>, A: Allocator + Clone>
  SheetChildDecoder<'_, 'de, 'c, T, A>
{
  /// Returns the next known sheet field.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the child body was
  /// sound. Stopping early leaves the child's unread tail unchecked.
  #[inline]
  #[allow(
    clippy::should_implement_trait,
    reason = "lending cursor borrows &mut self"
  )]
  pub fn next(&mut self) -> Result<Option<SheetField<'_, 'de, 'c, T, A>>, DecodeError> {
    let Some(field) = self.cursor.next(|key| field_of::<T>(key), |_| true)? else {
      return Ok(None);
    };
    Ok(Some(match field {
      SheetIndex::Items => SheetField::Items(self.cursor.list(Sheet::<T>::__ITEMS)),
      SheetIndex::Maybe => SheetField::Maybe(self.cursor.value()),
      SheetIndex::First => SheetField::First(self.cursor.value()),
      SheetIndex::Feed => SheetField::Feed(self.cursor.list(Sheet::<T>::__FEED)),
    }))
  }
}

/// A selected sheet walk borrowed from a parent field.
pub struct PartialSheetChildDecoder<
  'p,
  'de,
  'c,
  's,
  T: EncodeParam<Scope, Brina>,
  A: Allocator + Clone = Global,
  S: Allocator + Clone = Global,
> {
  cursor: ChildCursor<'p, 'de, 'c, SheetIndex, 1, A>,
  want: Want<'s, SheetSelector<T::Selector, S>>,
  marker: PhantomData<fn() -> T>,
}

impl<'de, 'c, 's, T: EncodeParam<Scope, Brina>, A: Allocator + Clone, S: Allocator + Clone>
  PartialSheetChildDecoder<'_, 'de, 'c, 's, T, A, S>
{
  /// Returns the next requested sheet field.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the child body was
  /// sound. Stopping early leaves the child's unread tail unchecked.
  #[inline]
  #[allow(
    clippy::should_implement_trait,
    reason = "lending cursor borrows &mut self"
  )]
  pub fn next(&mut self) -> Result<Option<PartialSheetField<'_, 'de, 'c, 's, T, A>>, DecodeError> {
    let want = self.want;
    let Some(field) = self.cursor.next(
      |key| field_of::<T>(key),
      |field| match want {
        Want::All => true,
        Want::Part(selector) => selector.contains(field),
        Want::None => false,
      },
    )?
    else {
      return Ok(None);
    };
    let selected = match want {
      Want::All => Want::All,
      Want::Part(selector) => match field {
        SheetIndex::Items => selector.want_items(),
        SheetIndex::Maybe => selector.want_maybe(),
        SheetIndex::First => selector.want_first(),
        SheetIndex::Feed => selector.want_feed(),
      },
      Want::None => unreachable!("a child has a selection"),
    };
    Ok(Some(match field {
      SheetIndex::Items => {
        PartialSheetField::Items(self.cursor.partial_list(Sheet::<T>::__ITEMS, selected))
      }
      SheetIndex::Maybe => PartialSheetField::Maybe(self.cursor.partial_value(selected)),
      SheetIndex::First => PartialSheetField::First(self.cursor.partial_value(selected)),
      SheetIndex::Feed => {
        PartialSheetField::Feed(self.cursor.partial_list(Sheet::<T>::__FEED, selected))
      }
    }))
  }
}

impl<
  'p,
  'de,
  'c,
  I: Place,
  const WORDS: usize,
  T: EncodeParam<Scope, Brina>,
  A: Allocator + Clone,
  B: Allocator + Clone,
> Opens<Value<'p, 'de, 'c, I, WORDS, A, ObjectMarker<Sheet<T, B>>>> for Sheet<T, B>
{
  type Decoder = SheetChildDecoder<'p, 'de, 'c, T, A>;

  fn open(
    handle: Value<'p, 'de, 'c, I, WORDS, A, ObjectMarker<Sheet<T, B>>>,
  ) -> Result<Self::Decoder, DecodeError> {
    Ok(SheetChildDecoder {
      cursor: handle.child::<1>()?,
      marker: PhantomData,
    })
  }
}

impl<
  'p,
  'de,
  'c,
  's,
  I: Place,
  const WORDS: usize,
  T: EncodeParam<Scope, Brina> + OwnedArg<Scope>,
  A: Allocator + Clone,
  S: Allocator + Clone,
> Opens<PartialValue<'p, 'de, 'c, 's, I, WORDS, A, ObjectMarker<Sheet<T, S>>>> for Sheet<T, S>
{
  type Decoder = PartialSheetChildDecoder<'p, 'de, 'c, 's, T, A, S>;

  fn open(
    handle: PartialValue<'p, 'de, 'c, 's, I, WORDS, A, ObjectMarker<Sheet<T, S>>>,
  ) -> Result<Self::Decoder, DecodeError> {
    let (cursor, want) = handle.child::<1>()?;
    Ok(PartialSheetChildDecoder {
      cursor,
      want,
      marker: PhantomData,
    })
  }
}
