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
/// ```compile_fail,E0277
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
