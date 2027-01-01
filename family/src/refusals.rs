//! What must not compile. Each item has two examples: a twin that compiles, and the case that does
//! not. rustdoc compares the error's code on a nightly compiler only.

/// An `Option` in an `Option` fills no type parameter. The format has one null.
///
/// ```
/// use brina_family::page::Page;
/// use brina_proto::{brina::Brina, shape::Shape};
/// fn every_shape<T: Shape<Brina>>() {}
/// every_shape::<Page<Option<u32>>>();
/// ```
///
/// ```compile_fail,E0271
/// use brina_family::page::Page;
/// use brina_proto::{brina::Brina, shape::Shape};
/// fn every_shape<T: Shape<Brina>>() {}
/// every_shape::<Page<Option<Option<u32>>>>();
/// ```
pub enum AnOptionInAnOption {}

/// A type that no schema has.
///
/// ```
/// use brina_family::{page::Page, user::User};
/// use brina_proto::{brina::Brina, shape::Shape};
/// fn every_shape<T: Shape<Brina>>() {}
/// every_shape::<Page<User>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::page::Page;
/// use brina_proto::{brina::Brina, shape::Shape};
/// struct NotInTheSchema;
/// fn every_shape<T: Shape<Brina>>() {}
/// every_shape::<Page<NotInTheSchema>>();
/// ```
pub enum ATypeThatIsNotInTheSchema {}

/// Every shape of a page of borrows. It is written, and not read.
///
/// ```
/// use brina_family::page::Page;
/// use brina_proto::{brina::Brina, shape::{Encodable, Shape}};
/// fn every_shape<T: Shape<Brina>>() {}
/// fn written<T: Encodable<Brina>>() {}
/// every_shape::<Page<Option<String>>>();
/// written::<Page<&str>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::page::Page;
/// use brina_proto::{brina::Brina, shape::{Encodable, Shape}};
/// fn every_shape<T: Shape<Brina>>() {}
/// every_shape::<Page<&str>>();
/// ```
pub enum EveryShapeOfAPageOfBorrows {}

/// A set of messages. The element of a set is taken whole or not at all, and is a leaf.
///
/// ```
/// use std::collections::BTreeSet;
/// use brina_proto::{brina::Brina, shape::Shape};
/// fn read(_: <BTreeSet<u32> as Shape<Brina>>::Ref<'static>) {}
/// ```
///
/// ```compile_fail,E0271
/// use std::collections::BTreeSet;
/// use brina_family::user::User;
/// use brina_proto::{brina::Brina, shape::Shape};
/// fn read(_: <BTreeSet<User> as Shape<Brina>>::Ref<'static>) {}
/// ```
pub enum ASetOfMessages {}

/// A borrowed shape that somebody else makes. Its fields are private.
///
/// ```
/// use brina_family::user::User;
/// fn renumber(user: User) -> User {
///   User { id: 1, ..user }
/// }
/// ```
///
/// ```compile_fail,E0451
/// use brina_family::user::UserRef;
/// fn renumber(user: UserRef<'_>) -> UserRef<'_> {
///   UserRef { id: 1, ..user }
/// }
/// ```
pub enum ABorrowedShapeThatSomebodyElseMakes {}

/// A `Bookmark` holds a `Global`-only `Url`, so it is read under `Global` alone and refused in an
/// arena.
///
/// ```
/// use brina_family::bookmark::Bookmark;
/// use brina_proto::{alloc::Global, brina::Brina, shape::Shape};
/// fn shapes<T: Shape<Brina, A>, A>() {}
/// shapes::<Bookmark<Global>, Global>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::bookmark::Bookmark;
/// use brina_proto::{alloc::Global, brina::Brina, shape::Shape};
/// fn shapes<T: Shape<Brina, A>, A>() {}
/// shapes::<Bookmark<&'static Global>, &'static Global>();
/// ```
pub enum ABookmarkInAnArena {}

/// A generic holder of `Bookmark<A>` must carry `where Url: Shape<Brina, A>` (`needs(Url)`).
///
/// ```
/// use brina_family::{Url, bookmark::Bookmark};
/// use brina_proto::{
///   alloc::Allocator,
///   error::DecodeError,
///   brina::{Context, Brina, decode_in},
///   shape::Shape,
/// };
/// fn read_bookmark<A: Allocator + Clone>(
///   input: &[u8],
///   context: &Context,
///   alloc: A,
/// ) -> Result<Bookmark<A>, DecodeError>
/// where
///   Url: Shape<Brina, A>,
/// {
///   decode_in::<Bookmark<A>, _>(input, context, alloc)
/// }
/// let _ = read_bookmark::<brina_proto::alloc::Global>;
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::bookmark::Bookmark;
/// use brina_proto::{alloc::Allocator, error::DecodeError, brina::{Context, decode_in}};
/// fn read_bookmark<A: Allocator + Clone>(
///   input: &[u8],
///   context: &Context,
///   alloc: A,
/// ) -> Result<Bookmark<A>, DecodeError> {
///   decode_in::<Bookmark<A>, _>(input, context, alloc)
/// }
/// ```
pub enum AHolderOfBookmarkWithoutNeeds {}

/// A message whose default allocator does not implement `Default` compiles cleanly, exposes
/// `decode_in`, and leaves `decode` unavailable.
///
/// ```
/// use brina_proto::alloc::{Allocator, DefaultIn, Global};
/// type Named = &'static Global;
/// #[allow(dead_code, reason = "decode cannot be called on a non-Default allocator")]
/// struct Order<A: Allocator = Named>(Vec<u32, A>);
/// #[allow(dead_code, reason = "decode cannot be called on a non-Default allocator")]
/// impl<A: Allocator + Clone> Order<A> {
///   fn decode_in(_input: &[u8], alloc: A) -> Result<Self, ()> {
///     Ok(Self(Vec::new_in(alloc)))
///   }
/// }
/// #[allow(dead_code, reason = "decode cannot be called on a non-Default allocator")]
/// impl Order<Named>
/// where
///   for<'x> Named: DefaultIn<'x>,
/// {
///   fn decode(input: &[u8]) -> Result<Self, ()> {
///     Self::decode_in(input, <Named as Default>::default())
///   }
/// }
/// let _order: Order = Order::decode_in(&[], &Global).unwrap();
/// ```
///
/// ```compile_fail,E0599
/// use brina_proto::alloc::{Allocator, DefaultIn, Global};
/// type Named = &'static Global;
/// #[allow(dead_code, reason = "decode cannot be called on a non-Default allocator")]
/// struct Order<A: Allocator = Named>(Vec<u32, A>);
/// #[allow(dead_code, reason = "decode cannot be called on a non-Default allocator")]
/// impl<A: Allocator + Clone> Order<A> {
///   fn decode_in(_input: &[u8], alloc: A) -> Result<Self, ()> {
///     Ok(Self(Vec::new_in(alloc)))
///   }
/// }
/// #[allow(dead_code, reason = "decode cannot be called on a non-Default allocator")]
/// impl Order<Named>
/// where
///   for<'x> Named: DefaultIn<'x>,
/// {
///   fn decode(input: &[u8]) -> Result<Self, ()> {
///     Self::decode_in(input, <Named as Default>::default())
///   }
/// }
/// let _order: Order = Order::decode(&[]).unwrap();
/// ```
pub enum ANonDefaultAllocatorHasNoDecode {}

/// `complete()` stands on the default allocator alone; another allocator calls `complete_in`.
///
/// ```
/// use brina_family::trade::PartialTrade;
/// use brina_proto::alloc::Global;
/// let _ = PartialTrade::default().complete();
/// let part: PartialTrade<&'static Global> = PartialTrade {
///   id: Some(1),
///   fills: Some(Vec::new_in(&Global)),
///   marks: Some(Vec::new_in(&Global)),
///   tags: Some(Vec::new_in(&Global)),
///   raw: Some(packvec::Bytes::new_in(&Global)),
///   next: None,
/// };
/// let _ = part.complete_in(&Global).unwrap();
/// ```
///
/// ```compile_fail,E0599
/// use brina_family::trade::PartialTrade;
/// use brina_proto::alloc::Global;
/// let part: PartialTrade<&'static Global> = PartialTrade {
///   id: Some(1),
///   fills: Some(Vec::new_in(&Global)),
///   marks: Some(Vec::new_in(&Global)),
///   tags: Some(Vec::new_in(&Global)),
///   raw: Some(packvec::Bytes::new_in(&Global)),
///   next: None,
/// };
/// let _ = part.complete();
/// ```
pub enum APartialTradeInAnArenaHasNoComplete {}

/// `Default` on a partial shape stands on the default allocator alone, so `PartialTrade::default()`
/// infers `Global` without ambiguity.
///
/// ```
/// use brina_family::trade::PartialTrade;
/// fn empty<T: Default>() -> T {
///   T::default()
/// }
/// let _: PartialTrade = empty();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::trade::PartialTrade;
/// use brina_proto::alloc::Global;
/// fn empty<T: Default>() -> T {
///   T::default()
/// }
/// let _: PartialTrade<&'static Global> = empty();
/// ```
pub enum ADefaultTradeInAnArena {}

/// `vitrina::Presence<T>` stands at a field and cannot fill a generic parameter of `Page<T>`.
///
/// ```
/// use brina_family::page::Page;
/// use brina_proto::{brina::Brina, shape::Shape};
/// fn every_shape<T: Shape<Brina>>() {}
/// every_shape::<Page<Option<u32>>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::page::Page;
/// use brina_proto::{brina::Brina, shape::Shape};
/// fn every_shape<T: Shape<Brina>>() {}
/// every_shape::<Page<vitrina::Presence<u32>>>();
/// ```
pub enum APageOfPresences {}

/// A part of a message where a whole message asks for the whole of it. Every loan and pointer goes in.
///
/// ```
/// use brina_family::{sheet::Sheet, user::{User, UserRef}};
/// use brina_proto::{brina::Context, source::each};
/// fn whole(user: &User, loan: &UserRef<'_>, context: &Context) -> Option<()> {
///   Sheet::<User>::encoder(Vec::new(), context)
///     .encode_items([loan, loan]).ok()?
///     .encode_maybe(Box::new(user)).ok()?
///     .encode_first(loan).ok()?
///     .encode_feed(each([user])).ok()?
///     .finish().ok()?;
///   Some(())
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::{sheet::Sheet, user::{PartialUser, User}};
/// let context = brina_proto::brina::Context::default();
/// let _ = Sheet::<User>::encoder(Vec::new(), &context).encode_first(PartialUser::default());
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::{sheet::Sheet, user::{PartialUserRef, User}};
/// use brina_proto::{brina::Context, source::each};
/// fn feed(part: &PartialUserRef<'_>, context: &Context) {
///   let _ = Sheet::<User>::encoder(Vec::new(), context).encode_feed(each([part]));
/// }
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::{sheet::Sheet, user::{PartialUser, User}};
/// let context = brina_proto::brina::Context::default();
/// let _ = Sheet::<User>::encoder(Vec::new(), &context).encode_items(vec![Box::new(PartialUser::default())]);
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::trade::{PartialTrade, Trade};
/// let context = brina_proto::brina::Context::default();
/// let _ = Trade::encoder(Vec::new(), &context).encode_next(Some(PartialTrade::default()));
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::{sheet::Sheet, user::{PartialUser, User}};
/// let context = brina_proto::brina::Context::default();
/// let _ = Sheet::<User>::encoder(Vec::new(), &context)
///   .fetch_first(async { Ok::<_, brina_proto::error::EncodeError>(PartialUser::default()) });
/// ```
pub enum APartWhereTheWholeIsAskedFor {}

/// A field is written once, every required one is, and nobody finishes while a load waits.
///
/// ```
/// use brina_family::user::User;
/// use brina_proto::{error::EncodeError, brina::Context};
/// async fn ada(context: &Context) -> Result<Vec<u8>, EncodeError> {
///   User::encoder(Vec::new(), context)
///     .encode_id(1)?
///     .fetch_name(async { Ok::<_, EncodeError>("Ada") })
///     .join().await?
///     .encode_admin(true)?
///     .finish()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use brina_family::user::User;
/// let context = brina_proto::brina::Context::default();
/// let _ = User::encoder(Vec::new(), &context).encode_id(1).unwrap().encode_id(2);
/// ```
///
/// ```compile_fail,E0599
/// use brina_family::user::User;
/// let context = brina_proto::brina::Context::default();
/// let _ = User::encoder(Vec::new(), &context)
///   .encode_id(1).unwrap()
///   .encode_admin(true).unwrap()
///   .finish();
/// ```
///
/// ```compile_fail,E0599
/// use brina_family::user::User;
/// use brina_proto::error::EncodeError;
/// let context = brina_proto::brina::Context::default();
/// let _ = User::encoder(Vec::new(), &context)
///   .encode_id(1).unwrap()
///   .encode_admin(true).unwrap()
///   .fetch_name(async { Ok::<_, EncodeError>("Ada") })
///   .finish();
/// ```
pub enum AFieldTwiceNeverOrStillWaiting {}

/// A whole loan of a union or interface satisfies `Source`; its partial shapes do not.
///
/// ```
/// use brina_family::{
///   closed_media::{ClosedMedia, ClosedMediaRef},
///   media::{Media, MediaRef},
///   node::{NodeDispatch, NodeDispatchRef},
/// };
/// use brina_proto::{brina::{Brina, SingleOf}, marker::Wire, source::Source};
/// fn assert_source<M: Wire<Brina>, V: Source<Brina, M>>() {}
/// assert_source::<SingleOf<Media>, MediaRef<'_>>();
/// assert_source::<SingleOf<ClosedMedia>, ClosedMediaRef<'_>>();
/// assert_source::<SingleOf<NodeDispatch>, NodeDispatchRef<'_>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::media::{Media, PartialMedia};
/// use brina_proto::{brina::{Brina, SingleOf}, marker::Wire, source::Source};
/// fn assert_source<M: Wire<Brina>, V: Source<Brina, M>>() {}
/// assert_source::<SingleOf<Media>, PartialMedia>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::media::{Media, PartialMediaRef};
/// use brina_proto::{brina::{Brina, SingleOf}, marker::Wire, source::Source};
/// fn assert_source<M: Wire<Brina>, V: Source<Brina, M>>() {}
/// assert_source::<SingleOf<Media>, PartialMediaRef<'_>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::closed_media::{ClosedMedia, PartialClosedMediaRef};
/// use brina_proto::{brina::{Brina, SingleOf}, marker::Wire, source::Source};
/// fn assert_source<M: Wire<Brina>, V: Source<Brina, M>>() {}
/// assert_source::<SingleOf<ClosedMedia>, PartialClosedMediaRef<'_>>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::node::{NodeDispatch, PartialNodeDispatch};
/// use brina_proto::{brina::{Brina, SingleOf}, marker::Wire, source::Source};
/// fn assert_source<M: Wire<Brina>, V: Source<Brina, M>>() {}
/// assert_source::<SingleOf<NodeDispatch>, PartialNodeDispatch>();
/// ```
///
/// ```compile_fail,E0277
/// use brina_family::node::{NodeDispatch, PartialNodeDispatchRef};
/// use brina_proto::{brina::{Brina, SingleOf}, marker::Wire, source::Source};
/// fn assert_source<M: Wire<Brina>, V: Source<Brina, M>>() {}
/// assert_source::<SingleOf<NodeDispatch>, PartialNodeDispatchRef<'_>>();
/// ```
pub enum ANumberedPartWhereTheWholeIsAskedFor {}
