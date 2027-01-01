//! Brina field types exposed by the plan.
use crate::{EmitOptions, FlavorFieldNames};
use syn::Type;

impl FlavorFieldNames {
  /// The owned field type, if present in the owned shape.
  pub fn owned_field_type(&self) -> Option<&Type> {
    self.owned_field_name().map(|_| self.source_type())
  }

  /// The partial-owned field type, if that shape is emitted.
  pub fn partial_field_type(&self, options: &EmitOptions) -> Option<Type> {
    self.partial_field_name()?;
    let ty = self.source_type();
    let runtime = options.runtime();
    Some(
      syn::parse_quote!(::core::option::Option<<#ty as #runtime::shape::OwnedShape>::PartialValue>),
    )
  }
}
