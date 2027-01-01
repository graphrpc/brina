//! Field-by-field reading of a User.

use brina_proto::{
  alloc::Global,
  brina::{
    Context, SingleOf, ValueOf,
    field::cursor::{ChildCursor, Cursor, Opens},
    field_decoder::{PartialValue, Value},
  },
  error::DecodeError,
  marker::ObjectMarker,
  selector::{Place, Want},
};
use packvec::Utf8Bytes;

use super::{User, UserIndex, UserSelector, field_of};

type State<'de, 'c, A> = Cursor<'de, 'c, UserIndex, 1, A>;
type Whole<'f, 'de, 'c, A, M> = Value<'f, 'de, 'c, UserIndex, 1, A, M>;
type Part<'f, 'de, 'c, 's, A, M> = PartialValue<'f, 'de, 'c, 's, UserIndex, 1, A, M>;

/// A whole user field, with one consuming decision.
pub enum UserField<'f, 'de, 'c, A = Global> {
  /// Tag 1.
  Id(Whole<'f, 'de, 'c, A, SingleOf<u32>>),
  /// Tag 2.
  Name(Whole<'f, 'de, 'c, A, SingleOf<Utf8Bytes>>),
  /// Tag 3; a present record is read under the nullable marker.
  Nick(Whole<'f, 'de, 'c, A, SingleOf<Option<Utf8Bytes>>>),
  /// Tag 4.
  Admin(Whole<'f, 'de, 'c, A, SingleOf<bool>>),
}

/// A selected user field, with its own selection bound into the handle.
pub enum PartialUserField<'f, 'de, 'c, 's, A = Global> {
  /// Tag 1.
  Id(Part<'f, 'de, 'c, 's, A, ValueOf<u32>>),
  /// Tag 2.
  Name(Part<'f, 'de, 'c, 's, A, ValueOf<Utf8Bytes>>),
  /// Tag 3; the selected read yields its present value.
  Nick(Part<'f, 'de, 'c, 's, A, ValueOf<Option<Utf8Bytes>>>),
  /// Tag 4.
  Admin(Part<'f, 'de, 'c, 's, A, ValueOf<bool>>),
}

/// A walk of the known records of one user.
pub struct UserDecoder<'de, 'c, A = Global> {
  cursor: State<'de, 'c, A>,
}
impl<'de, 'c, A> UserDecoder<'de, 'c, A> {
  /// Yields a known field, skipping any previous handle that was not used.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the message was
  /// sound.
  #[inline]
  #[allow(
    clippy::should_implement_trait,
    reason = "lending cursor borrows &mut self"
  )]
  pub fn next(&mut self) -> Result<Option<UserField<'_, 'de, 'c, A>>, DecodeError> {
    let Some(field) = self.cursor.next(|key| field_of(key), |_| true)? else {
      return Ok(None);
    };
    Ok(Some(match field {
      UserIndex::Id => UserField::Id(self.cursor.value()),
      UserIndex::Name => UserField::Name(self.cursor.value()),
      UserIndex::Nick => UserField::Nick(self.cursor.value()),
      UserIndex::Admin => UserField::Admin(self.cursor.value()),
    }))
  }
}

/// A walk of the wanted records of one user.
pub struct PartialUserDecoder<'de, 'c, 's, A = Global> {
  cursor: State<'de, 'c, A>,
  selector: &'s UserSelector,
}
impl<'de, 'c, 's, A> PartialUserDecoder<'de, 'c, 's, A> {
  /// Yields one wanted field. Other known fields are skipped by frame.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the message was
  /// sound.
  #[inline]
  #[allow(
    clippy::should_implement_trait,
    reason = "lending cursor borrows &mut self"
  )]
  pub fn next(&mut self) -> Result<Option<PartialUserField<'_, 'de, 'c, 's, A>>, DecodeError> {
    let selector = self.selector;
    let Some(field) = self
      .cursor
      .next(|key| field_of(key), |field| selector.contains(field))?
    else {
      return Ok(None);
    };
    Ok(Some(match field {
      UserIndex::Id => PartialUserField::Id(self.cursor.partial_value(selector.want_id())),
      UserIndex::Name => PartialUserField::Name(self.cursor.partial_value(selector.want_name())),
      UserIndex::Nick => PartialUserField::Nick(self.cursor.partial_value(selector.want_nick())),
      UserIndex::Admin => PartialUserField::Admin(self.cursor.partial_value(selector.want_admin())),
    }))
  }
}

impl User {
  /// Walks the known fields of a user.
  pub fn decoder<'de, 'c>(input: &'de [u8], context: &'c Context) -> UserDecoder<'de, 'c> {
    Self::decoder_in(input, context, Global)
  }
  /// Walks the known fields with the caller's allocator and one shared budget.
  pub fn decoder_in<'de, 'c, A>(
    input: &'de [u8],
    context: &'c Context,
    alloc: A,
  ) -> UserDecoder<'de, 'c, A> {
    UserDecoder {
      cursor: Cursor::new_in(input, context, alloc),
    }
  }
  /// Walks only the requested fields.
  pub fn partial_decoder<'de, 'c, 's>(
    input: &'de [u8],
    selector: &'s UserSelector,
    context: &'c Context,
  ) -> PartialUserDecoder<'de, 'c, 's> {
    Self::partial_decoder_in(input, selector, context, Global)
  }
  /// Walks the requested fields with the caller's allocator.
  pub fn partial_decoder_in<'de, 'c, 's, A>(
    input: &'de [u8],
    selector: &'s UserSelector,
    context: &'c Context,
    alloc: A,
  ) -> PartialUserDecoder<'de, 'c, 's, A> {
    PartialUserDecoder {
      cursor: Cursor::new_in(input, context, alloc),
      selector,
    }
  }
}

/// A whole user walk borrowed from a parent field.
pub struct UserChildDecoder<'p, 'de, 'c, A = Global> {
  cursor: ChildCursor<'p, 'de, 'c, UserIndex, 1, A>,
}

impl<'de, 'c, A> UserChildDecoder<'_, 'de, 'c, A> {
  /// Returns the next known user field.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the child body was
  /// sound. Stopping early leaves the child's unread tail unchecked.
  #[inline]
  #[allow(
    clippy::should_implement_trait,
    reason = "lending cursor borrows &mut self"
  )]
  pub fn next(&mut self) -> Result<Option<UserField<'_, 'de, 'c, A>>, DecodeError> {
    let Some(field) = self.cursor.next(|key| field_of(key), |_| true)? else {
      return Ok(None);
    };
    Ok(Some(match field {
      UserIndex::Id => UserField::Id(self.cursor.value()),
      UserIndex::Name => UserField::Name(self.cursor.value()),
      UserIndex::Nick => UserField::Nick(self.cursor.value()),
      UserIndex::Admin => UserField::Admin(self.cursor.value()),
    }))
  }
}

/// A selected user walk borrowed from a parent field.
pub struct PartialUserChildDecoder<'p, 'de, 'c, 's, A = Global> {
  cursor: ChildCursor<'p, 'de, 'c, UserIndex, 1, A>,
  want: Want<'s, UserSelector>,
}

impl<'de, 'c, 's, A> PartialUserChildDecoder<'_, 'de, 'c, 's, A> {
  /// Returns the next requested user field.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the child body was
  /// sound. Stopping early leaves the child's unread tail unchecked.
  #[inline]
  #[allow(
    clippy::should_implement_trait,
    reason = "lending cursor borrows &mut self"
  )]
  pub fn next(&mut self) -> Result<Option<PartialUserField<'_, 'de, 'c, 's, A>>, DecodeError> {
    let want = self.want;
    let Some(field) = self.cursor.next(
      |key| field_of(key),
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
        UserIndex::Id => selector.want_id(),
        UserIndex::Name => selector.want_name(),
        UserIndex::Nick => selector.want_nick(),
        UserIndex::Admin => selector.want_admin(),
      },
      Want::None => unreachable!("a child has a selection"),
    };
    Ok(Some(match field {
      UserIndex::Id => PartialUserField::Id(self.cursor.partial_value(selected)),
      UserIndex::Name => PartialUserField::Name(self.cursor.partial_value(selected)),
      UserIndex::Nick => PartialUserField::Nick(self.cursor.partial_value(selected)),
      UserIndex::Admin => PartialUserField::Admin(self.cursor.partial_value(selected)),
    }))
  }
}

impl<'p, 'de, 'c, I: Place, const WORDS: usize, A>
  Opens<Value<'p, 'de, 'c, I, WORDS, A, ObjectMarker<User>>> for User
{
  type Decoder = UserChildDecoder<'p, 'de, 'c, A>;

  fn open(
    handle: Value<'p, 'de, 'c, I, WORDS, A, ObjectMarker<User>>,
  ) -> Result<Self::Decoder, DecodeError> {
    Ok(UserChildDecoder {
      cursor: handle.child::<1>()?,
    })
  }
}

impl<'p, 'de, 'c, 's, I: Place, const WORDS: usize, A>
  Opens<PartialValue<'p, 'de, 'c, 's, I, WORDS, A, ObjectMarker<User>>> for User
{
  type Decoder = PartialUserChildDecoder<'p, 'de, 'c, 's, A>;

  fn open(
    handle: PartialValue<'p, 'de, 'c, 's, I, WORDS, A, ObjectMarker<User>>,
  ) -> Result<Self::Decoder, DecodeError> {
    let (cursor, want) = handle.child::<1>()?;
    Ok(PartialUserChildDecoder { cursor, want })
  }
}
