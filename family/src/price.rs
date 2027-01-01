//! ```text
//! type Price @allocator { mantissa: i64! = 1   exponent: u32 = 2 }
//! ```

use brina_proto::{
  alloc::Allocator,
  brina::{
    Brina, Context, DecodeBody, Key, Meta, PartialDecodeBody, Pass, Reader, SingleOf, ValueOf,
    Whole, WriteFields,
    field::{Form, Head, finish_field, finish_field_ref, null_element, read_fields},
  },
  context::DecodeCx,
  error::{CompleteError, DecodeError, KeepError},
  limits::Budget,
  narrow::{complete_field, keep_field},
  shape::{Complete, IntoOwnedShape, Keep, Message, Never, OwnedShape, Selectable, ascending},
};

/// A price. It owns no memory, so it has no allocator parameter and is read under every allocator.
#[derive(Debug, Clone, PartialEq)]
pub struct Price {
  /// The scaled integer amount.
  pub mantissa: i64,
  /// The decimal exponent.
  pub exponent: Option<u32>,
}

/// A part of a [`Price`]. A field is `None` where it was not wanted, and where it was not there.
#[derive(Debug, Clone, PartialEq)]
pub struct PartialPrice {
  /// The scaled integer amount.
  pub mantissa: Option<i64>,
  /// The decimal exponent.
  pub exponent: Option<u32>,
}

/// A [`Price`] that borrows from its input.
pub struct PriceRef<'a> {
  mantissa: i64,
  exponent: Option<u32>,
  __meta: Meta<'a>,
}

/// A part of a [`Price`] that borrows from its input.
pub struct PartialPriceRef<'a> {
  mantissa: Option<i64>,
  exponent: Option<u32>,
  __meta: Meta<'a>,
}

brina_proto::borrowed_shape! {
  ['a] PriceRef<'a> as "PriceRef" {
    /// The scaled integer amount.
    mantissa -> i64 = copy,
    /// The decimal exponent.
    exponent -> Option<u32> = copy,
  }
}

brina_proto::borrowed_shape! {
  ['a] PartialPriceRef<'a> as "PartialPriceRef" {
    /// The scaled integer amount. `None` where it was not wanted, and where it was not there.
    mantissa -> Option<i64> = copy,
    /// The decimal exponent. `None` where it was not wanted, and where it was not there.
    exponent -> Option<u32> = copy,
  }
}

brina_proto::message_selector! {
  /// What is wanted of a [`Price`]. Held in place, because `Price` owns no memory.
  tagged inside pub PriceSelector [] PriceIndex 1 {
    mantissa want_mantissa set_mantissa: <i64 as Selectable>::Selector = Mantissa 0,
    exponent want_exponent set_exponent: <Option<u32> as Selectable>::Selector = Exponent 1,
  }
}

impl Selectable for Price {
  type Selector = PriceSelector;
  type Null = Never;
}

impl Message for Price {
  type Index = PriceIndex;
  const NAME: &'static str = "Price";
  const TAGS: &'static [u32] = ascending(&[1, 2]);

  fn selects(sel: &Self::Selector, field: PriceIndex) -> bool {
    sel.contains(field)
  }
}

impl OwnedShape for Price {
  type Partial = PartialPrice;
  type PartialValue = PartialPrice;
}

impl<A: Allocator> Complete<A> for Price {
  fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
    Ok(PartialPrice {
      mantissa: Complete::into_partial_value(self.mantissa, budget)?,
      exponent: Complete::into_partial_value(self.exponent, budget)?,
    })
  }

  fn into_partial_value(
    self,
    budget: &mut Budget<A>,
  ) -> Result<Option<Self::PartialValue>, CompleteError> {
    Complete::into_partial(self, budget).map(Some)
  }

  fn complete(partial: Self::Partial, budget: &mut Budget<A>) -> Result<Self, CompleteError> {
    Ok(Self {
      mantissa: complete_field::<i64, _>(partial.mantissa, "Price.mantissa", budget)?,
      exponent: complete_field::<Option<u32>, _>(partial.exponent, "Price.exponent", budget)?,
    })
  }

  fn complete_value(
    partial: Self::PartialValue,
    budget: &mut Budget<A>,
  ) -> Result<Self, CompleteError> {
    Self::complete(partial, budget)
  }
}

brina_proto::message_parts! {
  [] Price, PartialPrice;
  for [A: Allocator] in A {
    mantissa, exponent,
  }
}

impl Keep<PriceSelector> for PartialPrice {
  #[deny(unused_variables)]
  fn keep(&mut self, sel: &PriceSelector, budget: &mut Budget) -> Result<(), KeepError> {
    let Self { mantissa, exponent } = self;
    keep_field(mantissa, sel.want_mantissa(), budget)?;
    keep_field(exponent, sel.want_exponent(), budget)?;
    Ok(())
  }
}

impl Keep<PriceSelector> for PartialPriceRef<'_> {
  #[deny(unused_variables)]
  fn keep(&mut self, sel: &PriceSelector, budget: &mut Budget) -> Result<(), KeepError> {
    let Self {
      mantissa,
      exponent,
      __meta: _,
    } = self;
    keep_field(mantissa, sel.want_mantissa(), budget)?;
    keep_field(exponent, sel.want_exponent(), budget)?;
    Ok(())
  }
}

const MANTISSA: Head = Head::field::<SingleOf<i64>>(1);
const EXPONENT: Head = Head::field::<SingleOf<Option<u32>>>(2);

/// Which field a record belongs to, and in which form. `None`: an unknown field.
#[inline(always)]
fn field_of(key: Key) -> Option<(PriceIndex, Form)> {
  const MANTISSA_VALUE: u32 = MANTISSA.identifier();
  const EXPONENT_VALUE: u32 = EXPONENT.identifier();
  match key.identifier() {
    MANTISSA_VALUE => Some((PriceIndex::Mantissa, Form::Value)),
    EXPONENT_VALUE => Some((PriceIndex::Exponent, Form::Value)),
    _ => null_element(key, Price::TAGS, PriceIndex::at),
  }
}

impl Whole for Price {
  type Selector = PriceSelector;
}

impl WriteFields<PriceSelector> for Price {
  #[deny(unused_variables)]
  fn write_fields<P: Pass>(&self, sel: &PriceSelector, to: &mut P) -> Result<(), P::Stop> {
    let Self { mantissa, exponent } = self;
    to.field::<SingleOf<i64>, _>(&MANTISSA, Some(mantissa), sel.want_mantissa())?;
    to.field::<SingleOf<Option<u32>>, _>(&EXPONENT, Some(exponent), sel.want_exponent())?;
    Ok(())
  }
}

impl Whole for PartialPrice {
  type Selector = PriceSelector;
}

impl WriteFields<PriceSelector> for PartialPrice {
  #[deny(unused_variables)]
  fn write_fields<P: Pass>(&self, sel: &PriceSelector, to: &mut P) -> Result<(), P::Stop> {
    let Self { mantissa, exponent } = self;
    to.field::<ValueOf<i64>, _>(&MANTISSA, mantissa.as_ref(), sel.want_mantissa())?;
    to.field::<ValueOf<Option<u32>>, _>(&EXPONENT, exponent.as_ref(), sel.want_exponent())?;
    Ok(())
  }
}

impl Whole for PriceRef<'_> {
  type Selector = PriceSelector;
}

impl WriteFields<PriceSelector> for PriceRef<'_> {
  #[deny(unused_variables)]
  fn write_fields<P: Pass>(&self, sel: &PriceSelector, to: &mut P) -> Result<(), P::Stop> {
    let Self {
      mantissa,
      exponent,
      __meta: _,
    } = self;
    to.field::<SingleOf<i64>, _>(&MANTISSA, Some(mantissa), sel.want_mantissa())?;
    to.field::<SingleOf<Option<u32>>, _>(&EXPONENT, Some(exponent), sel.want_exponent())?;
    Ok(())
  }
}

impl Whole for PartialPriceRef<'_> {
  type Selector = PriceSelector;
}

impl WriteFields<PriceSelector> for PartialPriceRef<'_> {
  #[deny(unused_variables)]
  fn write_fields<P: Pass>(&self, sel: &PriceSelector, to: &mut P) -> Result<(), P::Stop> {
    let Self {
      mantissa,
      exponent,
      __meta: _,
    } = self;
    to.field::<ValueOf<i64>, _>(&MANTISSA, mantissa.as_ref(), sel.want_mantissa())?;
    to.field::<ValueOf<Option<u32>>, _>(&EXPONENT, exponent.as_ref(), sel.want_exponent())?;
    Ok(())
  }
}

impl Price {
  /// `old` is what an earlier body of the message gave.
  #[deny(unused_variables)]
  fn __read<A: Allocator>(
    old: Option<Self>,
    r: &mut Reader<'_>,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    let mut mantissa = None;
    let mut exponent = None;
    if let Some(Self {
      mantissa: old_mantissa,
      exponent: old_exponent,
    }) = old
    {
      mantissa = Some(old_mantissa);
      exponent = Some(old_exponent);
    }
    read_fields::<1, _, _>(
      r,
      cx,
      |key| field_of(key),
      |field, record| match field {
        PriceIndex::Mantissa => record.value::<SingleOf<i64>, _>(&mut mantissa),
        PriceIndex::Exponent => record.value::<SingleOf<Option<u32>>, _>(&mut exponent),
      },
    )?;
    Ok(Self {
      mantissa: finish_field::<SingleOf<i64>, _, _>(mantissa, "Price.mantissa", at, cx)?,
      exponent: finish_field::<SingleOf<Option<u32>>, _, _>(exponent, "Price.exponent", at, cx)?,
    })
  }
}

impl<'de, A: Allocator> DecodeBody<'de, A> for Price {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    Self::__read(None, r, cx)
  }

  fn merge_body(
    self,
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    Self::__read(Some(self), r, cx)
  }
}

impl<'de, A: Allocator> PartialDecodeBody<'de, PriceSelector, A> for PartialPrice {
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &PriceSelector,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    Self::default().partial_merge_body(r, sel, cx)
  }

  fn partial_merge_body(
    mut self,
    r: &mut Reader<'de>,
    sel: &PriceSelector,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    brina_proto::brina::field::read_selected_fields::<1, _, _>(
      r,
      cx,
      |key| field_of(key),
      |field| sel.contains(field),
      |field, record| match field {
        PriceIndex::Mantissa => {
          record.value_through::<ValueOf<i64>, _>(&mut self.mantissa, sel.want_mantissa())
        }
        PriceIndex::Exponent => {
          record.value_through::<ValueOf<Option<u32>>, _>(&mut self.exponent, sel.want_exponent())
        }
      },
    )?;
    Ok(self)
  }
}

impl<'a, A: Allocator + Clone> DecodeBody<'a, A> for PriceRef<'a> {
  const SINGLE_BODY: bool = true;

  fn decode_body(r: &mut Reader<'a>, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
    let at = r.offset();
    let mut mantissa = None;
    let mut exponent = None;
    read_fields::<1, _, _>(
      r,
      cx,
      |key| field_of(key),
      |field, record| match field {
        PriceIndex::Mantissa => record.value_ref::<i64>(&mut mantissa),
        PriceIndex::Exponent => record.value_ref::<Option<u32>>(&mut exponent),
      },
    )?;
    Ok(Self {
      mantissa: finish_field_ref::<i64, _>(mantissa, "Price.mantissa", at, cx)?,
      exponent: finish_field_ref::<Option<u32>, _>(exponent, "Price.exponent", at, cx)?,
      __meta: Meta::new(),
    })
  }
}

impl<'a, A: Allocator + Clone> PartialDecodeBody<'a, PriceSelector, A> for PartialPriceRef<'a> {
  const SINGLE_BODY: bool = true;

  fn partial_decode_body(
    r: &mut Reader<'a>,
    sel: &PriceSelector,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    let mut part = Self {
      mantissa: None,
      exponent: None,
      __meta: Meta::new(),
    };
    brina_proto::brina::field::read_selected_fields::<1, _, _>(
      r,
      cx,
      |key| field_of(key),
      |field| sel.contains(field),
      |field, record| match field {
        PriceIndex::Mantissa => {
          record.value_ref_through::<i64>(&mut part.mantissa, sel.want_mantissa())
        }
        PriceIndex::Exponent => {
          record.value_ref_through::<Option<u32>>(&mut part.exponent, sel.want_exponent())
        }
      },
    )?;
    Ok(part)
  }
}

brina_proto::brina_codec! {
  message [] Price;
  shape [] for [A: Allocator + Clone] in A: 'a
    Price = PartialPrice, PriceRef<'a>, PartialPriceRef<'a>;
  read ['a,] for [A: Allocator] in A: 'a Price as Price;
  write [] PartialPrice as Price;
  read_part ['a,] for [A: Allocator] in A: 'a PartialPrice as Price;
  write ['a] PriceRef<'a> as Price;
  write ['a] PartialPriceRef<'a> as Price;
  read ['a,] for [A: Allocator + Clone] in A: 'a PriceRef<'a> as Price;
  read_part ['a,] for [A: Allocator + Clone] in A: 'a PartialPriceRef<'a> as Price;
}

impl Price {
  /// Reads a [`Price`] from `input`, over the default allocator.
  ///
  /// # Errors
  ///
  /// Those of [`brina_proto::brina::decode`].
  pub fn decode(input: &[u8], context: &Context) -> Result<Self, DecodeError> {
    brina_proto::brina::decode(input, context)
  }

  /// Reads a [`Price`] from `input`, under `alloc`.
  ///
  /// # Errors
  ///
  /// Those of [`brina_proto::brina::decode_in`].
  pub fn decode_in<A: Allocator>(
    input: &[u8],
    context: &Context,
    alloc: A,
  ) -> Result<Self, DecodeError> {
    brina_proto::brina::decode_in(input, context, alloc)
  }
}

impl<B> IntoOwnedShape<Brina, Price, B> for PriceRef<'_> {
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Brina, B>) -> Result<Price, DecodeError> {
    Ok(Price {
      mantissa: IntoOwnedShape::to_owned_shape(&self.mantissa, cx)?,
      exponent: IntoOwnedShape::to_owned_shape(&self.exponent, cx)?,
    })
  }
}

impl<B> IntoOwnedShape<Brina, PartialPrice, B> for PartialPriceRef<'_> {
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Brina, B>) -> Result<PartialPrice, DecodeError> {
    Ok(PartialPrice {
      mantissa: IntoOwnedShape::to_owned_shape(&self.mantissa, cx)?,
      exponent: IntoOwnedShape::to_owned_shape(&self.exponent, cx)?,
    })
  }
}
