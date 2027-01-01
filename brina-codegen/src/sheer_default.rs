//! Sheer marker resolution for defaults.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Path, Type};

use crate::{
  DefaultGuard, EmitOptions, FieldSitePart, LayerKind, LayerPlan, LeafKind, PlanError, Rule, Site,
  WireEncoding, bare_ident,
};

impl DefaultGuard {
  /// Builds the effective Sheer marker under the emitter's runtime path.
  ///
  /// # Errors
  ///
  /// The selected layer cannot yet be represented by the marker resolver.
  pub fn marker_type(&self, options: &EmitOptions) -> Result<Type, PlanError> {
    let field_site = || Site::Field {
      name: bare_ident(self.field_name()),
      part: FieldSitePart::Default,
    };
    if self.generic_dependent() {
      return Err(PlanError::new(
        self.type_name(),
        field_site(),
        Rule::GenericDependentDefault,
      ));
    }
    let runtime = options.runtime();
    let ty = self.rust_type();
    let layer = self.layer();
    let representation = layer
      .proxy()
      .map(|proxy| quote!(<#proxy as #runtime::proxy::Proxy>::Repr))
      .unwrap_or_else(|| quote!(#ty));
    let (mut marker, already_nullable) = match layer.kind() {
      LayerKind::Open => (quote!(#runtime::sheer::SingleOf<#representation>), true),
      LayerKind::Nullable(inner) if unchanged(inner) => {
        (quote!(#runtime::sheer::SingleOf<#representation>), true)
      }
      LayerKind::List(inner) | LayerKind::Set(inner) if unchanged(inner) => {
        (quote!(#runtime::sheer::SingleOf<#representation>), true)
      }
      LayerKind::Map(key, value) if unchanged(key) && unchanged(value) => {
        (quote!(#runtime::sheer::SingleOf<#representation>), true)
      }
      LayerKind::Leaf(leaf) => (leaf_marker(*leaf, runtime), false),
      LayerKind::Nullable(inner)
        if matches!(inner.kind(), LayerKind::Leaf(_))
          && inner.wire().is_none()
          && !inner.is_packed()
          && inner.proxy().is_none() =>
      {
        let LayerKind::Leaf(leaf) = inner.kind() else {
          unreachable!()
        };
        let leaf = leaf_marker(*leaf, runtime);
        (quote!(#runtime::marker::NullMarker<#leaf>), true)
      }
      _ => {
        return Err(PlanError::new(
          self.type_name(),
          field_site(),
          Rule::UnresolvedDefaultMarker,
        ));
      }
    };
    if self.nullable() && !already_nullable {
      marker = quote!(#runtime::marker::NullMarker<#marker>);
    }
    if let Some(wire) = layer.wire() {
      let encoding = match wire {
        WireEncoding::Varint => quote!(#runtime::sheer::encoding::Varint),
        WireEncoding::Fixed32 => quote!(#runtime::sheer::encoding::Fixed32),
        WireEncoding::Fixed64 => quote!(#runtime::sheer::encoding::Fixed64),
      };
      marker = quote!(<#marker as #runtime::marker::WithWire<#encoding>>::Out);
    }
    if layer.is_packed() {
      marker =
        quote!(<#marker as #runtime::marker::Repacked<#runtime::sheer::encoding::Varint>>::Out);
    }
    syn::parse2(marker).map_err(|_| {
      PlanError::new(
        self.type_name(),
        field_site(),
        Rule::UnresolvedDefaultMarker,
      )
    })
  }
}

fn leaf_marker(leaf: LeafKind, runtime: &Path) -> TokenStream {
  match leaf {
    LeafKind::String => quote!(#runtime::marker::StringMarker),
    LeafKind::Bytes => quote!(#runtime::marker::BytesMarker),
    LeafKind::Fixed128 => {
      quote!(#runtime::marker::ScalarMarker<[::core::primitive::u8; 16], #runtime::sheer::encoding::Fixed128>)
    }
    LeafKind::Fixed256 => {
      quote!(#runtime::marker::ScalarMarker<[::core::primitive::u8; 32], #runtime::sheer::encoding::Fixed256>)
    }
  }
}

fn unchanged(layer: &LayerPlan) -> bool {
  if layer.wire().is_some() || layer.is_packed() || layer.proxy().is_some() {
    return false;
  }
  match layer.kind() {
    LayerKind::Open => true,
    LayerKind::Nullable(inner) | LayerKind::List(inner) | LayerKind::Set(inner) => unchanged(inner),
    LayerKind::Map(key, value) => unchanged(key) && unchanged(value),
    LayerKind::Leaf(_) => false,
  }
}
