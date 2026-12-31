//! ```text
//! type Tree<T> { value: T = 1   kids: [Tree<T>!]! = 2   next: Tree<T> = 3 }    # `value` is a `Box<T>` in Rust
//! ```

use brina_proto::{
  brina::{
    Brina, DecodeBody, Key, Meta, PartialDecodeBody, Pass, Reader, SingleOf, ValueOf, Whole,
    WriteFields,
    field::{
      Filling, Form, Head, close_container, close_list_partial_ref, finish_container, finish_field,
      finish_field_ref, finish_list_ref, list_form, read_fields, require_container,
      require_container_ref, require_field, require_field_ref, value_form,
    },
    stream::StreamIds,
  },
  context::DecodeCx,
  error::{CompleteError, DecodeError, KeepError},
  limits::Budget,
  narrow::{complete_field, keep_field},
  shape::{
    Arg, Complete, CompleteArg, EncodeParam, IntoOwnedShape, Keep, Message, Never, OwnedArg,
    OwnedShape, Param, Selectable, ascending,
  },
};

use crate::Scope;

/// A tree, whatever stands in its nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct Tree<T> {
  /// What stands in the node.
  pub value: Box<T>,
  /// The nodes below it.
  pub kids: Vec<Tree<T>>,
  /// The node beside it.
  pub next: Option<Box<Tree<T>>>,
}

/// A part of a [`Tree`]. A field is `None` where it was not wanted, and where it was not there.
#[derive(Debug, Clone, PartialEq)]
pub struct PartialTree<T: OwnedShape> {
  /// What stands in the node.
  pub value: Option<Box<T::PartialValue>>,
  /// The nodes below it.
  pub kids: Option<Vec<PartialTree<T>>>,
  /// The node beside it.
  pub next: Option<Box<PartialTree<T>>>,
}

/// A [`Tree`] that borrows from its input.
#[allow(explicit_outlives_requirements)]
pub struct TreeRef<'a, T: Param<Scope, Brina> + 'a> {
  value: Box<T::Ref<'a>>,
  kids: Vec<TreeRef<'a, T>>,
  next: Option<Box<TreeRef<'a, T>>>,
  __meta: Meta<'a>,
}

/// A part of a [`Tree`] that borrows from its input.
#[allow(explicit_outlives_requirements)]
pub struct PartialTreeRef<'a, T: Param<Scope, Brina> + 'a> {
  value: Option<Box<T::PartialRefValue<'a>>>,
  kids: Option<Vec<PartialTreeRef<'a, T>>>,
  next: Option<Box<PartialTreeRef<'a, T>>>,
  __meta: Meta<'a>,
}

brina_proto::borrowed_shape! {
  ['a, T: Param<Scope, Brina> + 'a] TreeRef<'a, T> as "TreeRef" {
    /// What stands in the node.
    value -> &T::Ref<'a> = lend,
    /// The nodes below it.
    kids -> &[TreeRef<'a, T>] = lend,
    /// The node beside it.
    next -> Option<&TreeRef<'a, T>> = as_deref,
  }
}

brina_proto::borrowed_shape! {
  ['a, T: Param<Scope, Brina> + 'a] PartialTreeRef<'a, T> as "PartialTreeRef" {
    /// What stands in the node. `None` where it was not wanted, and where it was not there.
    value -> Option<&T::PartialRefValue<'a>> = as_deref,
    /// The nodes below it. `None` where it was not wanted, and where it was not there.
    kids -> Option<&[PartialTreeRef<'a, T>]> = as_deref,
    /// The node beside it. `None` where it was not wanted, and where it was not there.
    next -> Option<&PartialTreeRef<'a, T>> = as_deref,
  }
}

brina_proto::message_selector! {
  /// What is wanted of a [`Tree`].
  tagged pub TreeSelector [S] TreeIndex 1 {
    value want_value set_value: S = Value 0,
    kids want_kids set_kids: TreeSelector<S> = Kids 1,
    next want_next set_next: TreeSelector<S> = Next 2,
  }
}

impl<T: Arg<Scope>> Selectable for Tree<T> {
  type Selector = TreeSelector<T::Selector>;
  type Null = Never;
}

impl<T: Arg<Scope>> Message for Tree<T> {
  type Index = TreeIndex;
  const NAME: &'static str = "Tree";
  const TAGS: &'static [u32] = ascending(&[1, 2, 3]);

  fn selects(sel: &Self::Selector, field: TreeIndex) -> bool {
    sel.contains(field)
  }
}

impl<T: OwnedArg<Scope>> OwnedShape for Tree<T> {
  type Partial = PartialTree<T>;
  type PartialValue = PartialTree<T>;
}

impl<T: CompleteArg<Scope>> Complete for Tree<T> {
  fn into_partial(self, budget: &mut Budget) -> Result<Self::Partial, CompleteError> {
    Ok(PartialTree {
      value: Complete::into_partial_value(self.value, budget)?,
      kids: Complete::into_partial_value(self.kids, budget)?,
      next: Complete::into_partial_value(self.next, budget)?,
    })
  }

  fn into_partial_value(
    self,
    budget: &mut Budget,
  ) -> Result<Option<Self::PartialValue>, CompleteError> {
    Complete::into_partial(self, budget).map(Some)
  }

  fn complete(partial: Self::Partial, budget: &mut Budget) -> Result<Self, CompleteError> {
    Ok(Self {
      value: complete_field::<Box<T>, _>(partial.value, "Tree.value", budget)?,
      kids: complete_field::<Vec<Tree<T>>, _>(partial.kids, "Tree.kids", budget)?,
      next: complete_field::<Option<Box<Tree<T>>>, _>(partial.next, "Tree.next", budget)?,
    })
  }

  fn complete_value(
    partial: Self::PartialValue,
    budget: &mut Budget,
  ) -> Result<Self, CompleteError> {
    Self::complete(partial, budget)
  }
}

brina_proto::message_parts! {
  [T: CompleteArg<Scope>] Tree<T>, PartialTree<T> {
    value, kids, next,
  }
}

impl<T: OwnedShape> Keep<TreeSelector<T::Selector>> for PartialTree<T> {
  #[deny(unused_variables)]
  fn keep(
    &mut self,
    sel: &TreeSelector<T::Selector>,
    budget: &mut Budget,
  ) -> Result<(), KeepError> {
    let Self { value, kids, next } = self;
    keep_field(value, sel.want_value(), budget)?;
    keep_field(kids, sel.want_kids(), budget)?;
    keep_field(next, sel.want_next(), budget)?;
    Ok(())
  }
}

impl<'a, T: Param<Scope, Brina> + 'a> Keep<TreeSelector<T::Selector>> for PartialTreeRef<'a, T> {
  #[deny(unused_variables)]
  fn keep(
    &mut self,
    sel: &TreeSelector<T::Selector>,
    budget: &mut Budget,
  ) -> Result<(), KeepError> {
    let Self {
      value,
      kids,
      next,
      __meta: _,
    } = self;
    keep_field(value, sel.want_value(), budget)?;
    keep_field(kids, sel.want_kids(), budget)?;
    keep_field(next, sel.want_next(), budget)?;
    Ok(())
  }
}

// They depend on `T`, so they are no constants of the module.
impl<T: EncodeParam<Scope, Brina>> Tree<T> {
  const __VALUE: Head = Head::field::<SingleOf<Box<T>>>(1);
  const __KIDS: StreamIds = StreamIds::list::<SingleOf<Tree<T>>>(2);
  const __NEXT: Head = Head::field::<SingleOf<Option<Box<Tree<T>>>>>(3);
}

/// Which field a record belongs to, and in which form. `None`: an unknown field.
///
/// It matches the tag, and then compares the wire type: that of a type parameter is no constant that a
/// pattern can hold.
#[inline(always)]
fn field_of<T: EncodeParam<Scope, Brina>>(key: Key) -> Option<(TreeIndex, Form)> {
  let (field, form) = match key.tag() {
    1 => (TreeIndex::Value, value_form::<Box<T>>(key)),
    2 => (TreeIndex::Kids, list_form::<SingleOf<Tree<T>>>(key)),
    3 => (TreeIndex::Next, value_form::<Option<Box<Tree<T>>>>(key)),
    _ => return None,
  };
  form.map(|form| (field, form))
}

impl<T: EncodeParam<Scope, Brina>> Whole for Tree<T> {
  type Selector = TreeSelector<T::Selector>;
}

impl<T: EncodeParam<Scope, Brina>> WriteFields<TreeSelector<T::Selector>> for Tree<T> {
  #[deny(unused_variables)]
  fn write_fields<P: Pass>(
    &self,
    sel: &TreeSelector<T::Selector>,
    to: &mut P,
  ) -> Result<(), P::Stop> {
    let Self { value, kids, next } = self;
    to.field::<SingleOf<Box<T>>, _>(&Tree::<T>::__VALUE, Some(value), sel.want_value())?;
    to.field::<SingleOf<Vec<Tree<T>>>, _>(Tree::<T>::__KIDS.packed(), Some(kids), sel.want_kids())?;
    to.field::<SingleOf<Option<Box<Tree<T>>>>, _>(&Tree::<T>::__NEXT, Some(next), sel.want_next())?;
    Ok(())
  }
}

impl<T: Param<Scope, Brina>> Whole for PartialTree<T> {
  type Selector = TreeSelector<T::Selector>;
}

impl<T: Param<Scope, Brina>> WriteFields<TreeSelector<T::Selector>> for PartialTree<T> {
  #[deny(unused_variables)]
  fn write_fields<P: Pass>(
    &self,
    sel: &TreeSelector<T::Selector>,
    to: &mut P,
  ) -> Result<(), P::Stop> {
    let Self { value, kids, next } = self;
    to.field::<ValueOf<Box<T>>, _>(&Tree::<T>::__VALUE, value.as_ref(), sel.want_value())?;
    to.field::<ValueOf<Vec<Tree<T>>>, _>(
      Tree::<T>::__KIDS.packed(),
      kids.as_ref(),
      sel.want_kids(),
    )?;
    to.field::<ValueOf<Option<Box<Tree<T>>>>, _>(
      &Tree::<T>::__NEXT,
      next.as_ref(),
      sel.want_next(),
    )?;
    Ok(())
  }
}

impl<'a, T: Param<Scope, Brina> + 'a> Whole for TreeRef<'a, T> {
  type Selector = TreeSelector<T::Selector>;
}

impl<'a, T: Param<Scope, Brina> + 'a> WriteFields<TreeSelector<T::Selector>> for TreeRef<'a, T> {
  #[deny(unused_variables)]
  fn write_fields<P: Pass>(
    &self,
    sel: &TreeSelector<T::Selector>,
    to: &mut P,
  ) -> Result<(), P::Stop> {
    let Self {
      value,
      kids,
      next,
      __meta: _,
    } = self;
    to.field::<SingleOf<Box<T>>, _>(&Tree::<T>::__VALUE, Some(value), sel.want_value())?;
    to.field::<SingleOf<Vec<Tree<T>>>, _>(Tree::<T>::__KIDS.packed(), Some(kids), sel.want_kids())?;
    to.field::<SingleOf<Option<Box<Tree<T>>>>, _>(&Tree::<T>::__NEXT, Some(next), sel.want_next())?;
    Ok(())
  }
}

impl<'a, T: Param<Scope, Brina> + 'a> Whole for PartialTreeRef<'a, T> {
  type Selector = TreeSelector<T::Selector>;
}

impl<'a, T: Param<Scope, Brina> + 'a> WriteFields<TreeSelector<T::Selector>>
  for PartialTreeRef<'a, T>
{
  #[deny(unused_variables)]
  fn write_fields<P: Pass>(
    &self,
    sel: &TreeSelector<T::Selector>,
    to: &mut P,
  ) -> Result<(), P::Stop> {
    let Self {
      value,
      kids,
      next,
      __meta: _,
    } = self;
    to.field::<ValueOf<Box<T>>, _>(&Tree::<T>::__VALUE, value.as_ref(), sel.want_value())?;
    to.field::<ValueOf<Vec<Tree<T>>>, _>(
      Tree::<T>::__KIDS.packed(),
      kids.as_ref(),
      sel.want_kids(),
    )?;
    to.field::<ValueOf<Option<Box<Tree<T>>>>, _>(
      &Tree::<T>::__NEXT,
      next.as_ref(),
      sel.want_next(),
    )?;
    Ok(())
  }
}

impl<T: Param<Scope, Brina>> Tree<T> {
  /// `old` is what an earlier body of the message gave.
  #[deny(unused_variables)]
  fn __read(
    old: Option<Self>,
    r: &mut Reader<'_>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    let mut value = None;
    let mut kids = Filling::Empty;
    let mut next = None;
    if let Some(Self {
      value: old_value,
      kids: old_kids,
      next: old_next,
    }) = old
    {
      value = Some(old_value);
      kids = Filling::Whole(old_kids);
      next = Some(old_next);
    }
    read_fields::<1, _, _>(
      r,
      cx,
      |key| field_of::<T>(key),
      |field, record| match field {
        TreeIndex::Value => record.value::<SingleOf<Box<T>>, _>(&mut value),
        TreeIndex::Kids => record
          .list::<SingleOf<Vec<Tree<T>>>, SingleOf<Tree<T>>, _, _>(&Tree::<T>::__KIDS, &mut kids),
        TreeIndex::Next => record.value::<SingleOf<Option<Box<Tree<T>>>>, _>(&mut next),
      },
    )?;
    require_field::<SingleOf<Box<T>>, _>(&value, "Tree.value", at)?;
    require_container::<SingleOf<Vec<Tree<T>>>, _, _>(&kids, "Tree.kids", at)?;
    require_field::<SingleOf<Option<Box<Tree<T>>>>, _>(&next, "Tree.next", at)?;
    Ok(Self {
      value: finish_field::<SingleOf<Box<T>>, _, _>(value, "Tree.value", at, cx)?,
      kids: finish_container::<SingleOf<Vec<Tree<T>>>, _, _, _>(kids, "Tree.kids", at, cx)?,
      next: finish_field::<SingleOf<Option<Box<Tree<T>>>>, _, _>(next, "Tree.next", at, cx)?,
    })
  }
}

impl<'de, T: Param<Scope, Brina>> DecodeBody<'de> for Tree<T> {
  fn decode_body(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina>) -> Result<Self, DecodeError> {
    Self::__read(None, r, cx)
  }

  fn merge_body(
    self,
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    Self::__read(Some(self), r, cx)
  }
}

impl<'de, T: Param<Scope, Brina>> PartialDecodeBody<'de, TreeSelector<T::Selector>>
  for PartialTree<T>
{
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &TreeSelector<T::Selector>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    Self::default().partial_merge_body(r, sel, cx)
  }

  fn partial_merge_body(
    mut self,
    r: &mut Reader<'de>,
    sel: &TreeSelector<T::Selector>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    let mut kids = Filling::from_option(self.kids.take());
    brina_proto::brina::field::read_selected_fields::<1, _, _>(
      r,
      cx,
      |key| field_of::<T>(key),
      |field| sel.contains(field),
      |field, record| match field {
        TreeIndex::Value => {
          record.value_through::<ValueOf<Box<T>>, _>(&mut self.value, sel.want_value())
        }
        TreeIndex::Kids => record.list_through::<ValueOf<Vec<Tree<T>>>, SingleOf<Tree<T>>, _, _>(
          &Tree::<T>::__KIDS,
          &mut kids,
          sel.want_kids(),
        ),
        TreeIndex::Next => {
          record.value_through::<ValueOf<Option<Box<Tree<T>>>>, _>(&mut self.next, sel.want_next())
        }
      },
    )?;
    self.kids = close_container(kids, at, cx)?;
    Ok(self)
  }
}

impl<'a, T: Param<Scope, Brina> + 'a> DecodeBody<'a> for TreeRef<'a, T> {
  fn decode_body(r: &mut Reader<'a>, cx: &mut DecodeCx<'_, Brina>) -> Result<Self, DecodeError> {
    let at = r.offset();
    let mut value = None;
    let mut kids = Filling::Empty;
    let mut next = None;
    read_fields::<1, _, _>(
      r,
      cx,
      |key| field_of::<T>(key),
      |field, record| match field {
        TreeIndex::Value => record.value_ref::<Box<T>>(&mut value),
        TreeIndex::Kids => record.list_ref::<Vec<Tree<T>>, Tree<T>>(&Tree::<T>::__KIDS, &mut kids),
        TreeIndex::Next => record.value_ref::<Option<Box<Tree<T>>>>(&mut next),
      },
    )?;
    require_field_ref::<Box<T>, _>(&value, "Tree.value", at)?;
    require_container_ref::<Vec<Tree<T>>, _, _>(&kids, "Tree.kids", at)?;
    require_field_ref::<Option<Box<Tree<T>>>, _>(&next, "Tree.next", at)?;
    Ok(Self {
      value: finish_field_ref::<Box<T>, _>(value, "Tree.value", at, cx)?,
      kids: finish_list_ref::<Vec<Tree<T>>, Tree<T>, _>(kids, "Tree.kids", at, cx)?,
      next: finish_field_ref::<Option<Box<Tree<T>>>, _>(next, "Tree.next", at, cx)?,
      __meta: Meta::new(),
    })
  }
}

impl<'a, T: Param<Scope, Brina> + 'a> PartialDecodeBody<'a, TreeSelector<T::Selector>>
  for PartialTreeRef<'a, T>
{
  fn partial_decode_body(
    r: &mut Reader<'a>,
    sel: &TreeSelector<T::Selector>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    let mut part = Self {
      value: None,
      kids: None,
      next: None,
      __meta: Meta::new(),
    };
    let mut kids = Filling::Empty;
    brina_proto::brina::field::read_selected_fields::<1, _, _>(
      r,
      cx,
      |key| field_of::<T>(key),
      |field| sel.contains(field),
      |field, record| match field {
        TreeIndex::Value => record.value_ref_through::<Box<T>>(&mut part.value, sel.want_value()),
        TreeIndex::Kids => record.list_ref_through::<Vec<Tree<T>>, Tree<T>>(
          &Tree::<T>::__KIDS,
          &mut kids,
          sel.want_kids(),
        ),
        TreeIndex::Next => {
          record.value_ref_through::<Option<Box<Tree<T>>>>(&mut part.next, sel.want_next())
        }
      },
    )?;
    part.kids = close_list_partial_ref::<Vec<Tree<T>>, Tree<T>, _>(kids, at, cx)?;
    Ok(part)
  }
}

brina_proto::brina_codec! {
  message [T: EncodeParam<Scope, Brina>] Tree<T>;
  shapes [T: Param<Scope, Brina>] 'a Tree<T> = PartialTree<T>, TreeRef<'a, T>, PartialTreeRef<'a, T>;
}

impl<'a, T: Param<Scope, Brina> + 'a> IntoOwnedShape<Brina, Tree<T>> for TreeRef<'a, T> {
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Brina>) -> Result<Tree<T>, DecodeError> {
    Ok(Tree {
      value: IntoOwnedShape::to_owned_shape(&self.value, cx)?,
      kids: IntoOwnedShape::to_owned_shape(&self.kids, cx)?,
      next: IntoOwnedShape::to_owned_shape(&self.next, cx)?,
    })
  }
}

impl<'a, T: Param<Scope, Brina> + 'a> IntoOwnedShape<Brina, PartialTree<T>>
  for PartialTreeRef<'a, T>
{
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Brina>) -> Result<PartialTree<T>, DecodeError> {
    Ok(PartialTree {
      value: IntoOwnedShape::to_owned_shape(&self.value, cx)?,
      kids: IntoOwnedShape::to_owned_shape(&self.kids, cx)?,
      next: IntoOwnedShape::to_owned_shape(&self.next, cx)?,
    })
  }
}
