//! Checked message plans and their code generation.
#![doc(
  html_logo_url = "https://raw.githubusercontent.com/graphrpc/swan/main/art/logo.webp",
  html_favicon_url = "https://raw.githubusercontent.com/graphrpc/swan/main/art/logo_72x72.png"
)]
#![forbid(unsafe_code)]

use proc_macro2::TokenStream;
use syn::Path;

mod emit;
mod equivalent;
mod error;
mod field_codecs;
mod names;
mod plan;
mod sheer;
mod sheer_default;
mod sheer_shapes;
mod sheer_types;
mod syntax;
mod types;

pub use emit::{emit_declaration, emit_impls};
pub use error::{FieldSitePart, PlanError, Rule, Site};
pub use names::{GeneratedForm, generated_forms};
pub use plan::{
  AllocatorMode, DeclarationField, DefaultGuard, EnumBuilder, EnumPlan, EnumRepr, FieldDraft,
  FieldKind, FieldMarker, FieldNullness, FieldOptions, FieldPlan, FlavorFieldNames, FlavorPlan,
  InterfacePlan, LayerKind, LayerPlan, LeafKind, MessageBuilder, MessageForm, MessagePlan, Plan,
  PlanItem, ShapeError, Shapes, UnionBuilder, UnionPlan, VariantPlan, WireEncoding,
};
pub use syntax::{
  MAX_HANDLE, MAX_TAG, MIN_HANDLE, Name, NumberFault, NumberTable, bare_ident, inline_capacity,
  is_reserved_name, is_valid_member_number, is_valid_tag, peel_type, resolve_self_path, same_name,
  type_mentions_parameter, unwrap_type,
};
pub use types::{TypeFacts, TypeShapeTree, inspect_type, union_member_parameter};

/// Options that control paths in emitted code.
#[derive(Clone)]
pub struct EmitOptions {
  runtime: Path,
}

impl EmitOptions {
  /// Uses `runtime` as the path to the protocol crate in emitted code.
  pub fn new(runtime: Path) -> Self {
    Self { runtime }
  }

  /// Uses the plan's configured runtime path hint, or the default protocol-crate path.
  pub fn for_plan(plan: &Plan) -> Self {
    plan
      .runtime_path_hint()
      .cloned()
      .map(Self::new)
      .unwrap_or_default()
  }

  /// Returns the configured protocol-crate path.
  pub fn runtime(&self) -> &Path {
    &self.runtime
  }
}

impl Default for EmitOptions {
  fn default() -> Self {
    Self::new(syn::parse_quote!(::swan_proto))
  }
}

/// Emits implementations for a checked plan, turning a blocked default into a compile-time
/// marker check.
///
/// # Errors
///
/// Returns the plan or emission refusal when the plan cannot be emitted.
pub fn emit(plan: &Plan, options: &EmitOptions) -> Result<TokenStream, PlanError> {
  match emit_impls(plan, options) {
    Ok(output) => Ok(output),
    Err(error) => match plan.blocking_default() {
      Some(guard) => emit::default_diagnostic(plan, guard, options),
      None => Err(error),
    },
  }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod eager_tests;
