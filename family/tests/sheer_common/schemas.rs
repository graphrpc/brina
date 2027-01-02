//! Schema registry covering all `swan-family` message, union, and interface schemas used by the
//! clean-room reference model.

use super::model::{
  Delivery, FieldMode, FieldSpec, InterfaceId, InterfaceSchema, MessageSchema, ModelVal,
  ScalarKind, ScalarVal, SchemaId, SchemaRegistry, SelTarget, TypeSpec, UnionId, UnionSchema,
};

pub const COLOR_ALLOWED: &[u32] = &[0, 1, 2, 3, 300];
pub const NODE_ALPHA_ID: u32 = 300;
pub const NODE_BETA_ID: u32 = 301;

/// Handles for every schema registered in [`FamilySchemas`].
#[derive(Debug, Clone)]
pub struct FamilySchemas {
  pub reg: SchemaRegistry,
  pub user: SchemaId,
  pub scalars: SchemaId,
  pub sample: SchemaId,
  pub comment: SchemaId,
  pub thread: SchemaId,
  pub page_u32: SchemaId,
  pub page_str: SchemaId,
  pub page_list_str: SchemaId,
  pub page_user: SchemaId,
  pub tree_u32: SchemaId,
  pub event: SchemaId,
  pub orders_args: SchemaId,
  pub price: SchemaId,
  pub patch: SchemaId,
  pub alpha: SchemaId,
  pub beta: SchemaId,
  pub node_fields: SchemaId,
  pub media: UnionId,
  pub closed_media: UnionId,
  pub node: InterfaceId,
}

/// Top-level schema selector enum used across tests and fuzz targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyKind {
  User,
  Scalars,
  Sample,
  Comment,
  Thread,
  PageU32,
  PageStr,
  PageListStr,
  PageUser,
  TreeU32,
  Event,
  OrdersArgs,
  Patch,
  Media,
  ClosedMedia,
  Node,
}

impl FamilyKind {
  pub const ALL: &[Self] = &[
    Self::User,
    Self::Scalars,
    Self::Sample,
    Self::Comment,
    Self::Thread,
    Self::PageU32,
    Self::PageStr,
    Self::PageListStr,
    Self::PageUser,
    Self::TreeU32,
    Self::Event,
    Self::OrdersArgs,
    Self::Patch,
    Self::Media,
    Self::ClosedMedia,
    Self::Node,
  ];

  pub fn name(self) -> &'static str {
    match self {
      Self::User => "User",
      Self::Scalars => "Scalars",
      Self::Sample => "Sample",
      Self::Comment => "Comment",
      Self::Thread => "Thread",
      Self::PageU32 => "Page<Option<u32>>",
      Self::PageStr => "Page<Option<Utf8Bytes>>",
      Self::PageListStr => "Page<Option<Vec<Option<Utf8Bytes>>>>",
      Self::PageUser => "Page<User>",
      Self::TreeU32 => "Tree<Option<u32>>",
      Self::Event => "Event",
      Self::OrdersArgs => "OrdersArgs",
      Self::Patch => "Patch",
      Self::Media => "Media",
      Self::ClosedMedia => "ClosedMedia",
      Self::Node => "NodeDispatch",
    }
  }

  pub fn from_index(idx: usize) -> Self {
    Self::ALL[idx % Self::ALL.len()]
  }

  pub fn sel_target(self, s: &FamilySchemas) -> SelTarget {
    match self {
      Self::User => SelTarget::Message(s.user),
      Self::Scalars => SelTarget::Message(s.scalars),
      Self::Sample => SelTarget::Message(s.sample),
      Self::Comment => SelTarget::Message(s.comment),
      Self::Thread => SelTarget::Message(s.thread),
      Self::PageU32 => SelTarget::Message(s.page_u32),
      Self::PageStr => SelTarget::Message(s.page_str),
      Self::PageListStr => SelTarget::Message(s.page_list_str),
      Self::PageUser => SelTarget::Message(s.page_user),
      Self::TreeU32 => SelTarget::Message(s.tree_u32),
      Self::Event => SelTarget::Message(s.event),
      Self::OrdersArgs => SelTarget::Message(s.orders_args),
      Self::Patch => SelTarget::Message(s.patch),
      Self::Media => SelTarget::Union(s.media),
      Self::ClosedMedia => SelTarget::Union(s.closed_media),
      Self::Node => SelTarget::Interface(s.node),
    }
  }
}

fn field(tag: u32, place: usize, ty: TypeSpec, mode: FieldMode, delivery: Delivery) -> FieldSpec {
  FieldSpec {
    tag,
    place,
    ty,
    mode,
    delivery,
  }
}

impl FamilySchemas {
  pub fn build() -> Self {
    let mut reg = SchemaRegistry::default();

    let user = reg.add_message(MessageSchema {
      name: "User",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::String),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          3,
          2,
          TypeSpec::Scalar(ScalarKind::String),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        field(
          4,
          3,
          TypeSpec::Scalar(ScalarKind::Bool),
          FieldMode::Required,
          Delivery::Packed,
        ),
      ],
      reserved_places: vec![],
    });

    let scalars = reg.add_message(MessageSchema {
      name: "Scalars",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::U8),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::I32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          3,
          2,
          TypeSpec::Scalar(ScalarKind::I64),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        field(
          4,
          3,
          TypeSpec::Scalar(ScalarKind::U128),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        field(
          5,
          4,
          TypeSpec::Scalar(ScalarKind::F32),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        field(
          6,
          5,
          TypeSpec::Scalar(ScalarKind::F64),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          7,
          6,
          TypeSpec::Scalar(ScalarKind::Char),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        field(
          8,
          7,
          TypeSpec::Scalar(ScalarKind::ClosedEnumU32(COLOR_ALLOWED)),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          9,
          8,
          TypeSpec::Scalar(ScalarKind::OpenEnumI8),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        field(
          10,
          9,
          TypeSpec::Scalar(ScalarKind::Bytes),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          11,
          10,
          TypeSpec::Scalar(ScalarKind::Fixed128),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          12,
          11,
          TypeSpec::Scalar(ScalarKind::Fixed256),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        // Tag 13 is reserved at place 12.
        field(
          16,
          13,
          TypeSpec::Scalar(ScalarKind::FixedU64),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          17,
          14,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Scalar(ScalarKind::I32)),
            elem_nullable: false,
            packed_varint: true,
          },
          FieldMode::Nullable,
          Delivery::Packed,
        ),
      ],
      reserved_places: vec![12],
    });

    let sample = reg.add_message(MessageSchema {
      name: "Sample",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::String),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        field(
          3,
          2,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Scalar(ScalarKind::U32)),
            elem_nullable: false,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          4,
          3,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Scalar(ScalarKind::String)),
            elem_nullable: true,
            packed_varint: false,
          },
          FieldMode::Nullable,
          Delivery::Stream,
        ),
        field(
          5,
          4,
          TypeSpec::Map {
            key: ScalarKind::String,
            val: Box::new(TypeSpec::Scalar(ScalarKind::U32)),
            val_nullable: true,
          },
          FieldMode::Required,
          Delivery::Stream,
        ),
        field(
          6,
          5,
          TypeSpec::Set {
            elem: ScalarKind::U32,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          7,
          6,
          TypeSpec::List {
            elem: Box::new(TypeSpec::List {
              elem: Box::new(TypeSpec::Scalar(ScalarKind::U32)),
              elem_nullable: false,
              packed_varint: false,
            }),
            elem_nullable: false,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Stream,
        ),
        field(
          8,
          7,
          TypeSpec::Scalar(ScalarKind::Bool),
          FieldMode::Required,
          Delivery::Packed,
        ),
      ],
      reserved_places: vec![],
    });

    // Reserve slot for recursive Comment before filling its fields.
    let comment = reg.add_message(MessageSchema {
      name: "Comment",
      fields: vec![],
      reserved_places: vec![],
    });
    reg.messages[comment.0].fields = vec![
      field(
        1,
        0,
        TypeSpec::Scalar(ScalarKind::U32),
        FieldMode::Required,
        Delivery::Packed,
      ),
      field(
        2,
        1,
        TypeSpec::Scalar(ScalarKind::String),
        FieldMode::Required,
        Delivery::Packed,
      ),
      field(
        3,
        2,
        TypeSpec::List {
          elem: Box::new(TypeSpec::Scalar(ScalarKind::U32)),
          elem_nullable: false,
          packed_varint: false,
        },
        FieldMode::Required,
        Delivery::Packed,
      ),
      field(
        4,
        3,
        TypeSpec::List {
          elem: Box::new(TypeSpec::Message(comment)),
          elem_nullable: false,
          packed_varint: false,
        },
        FieldMode::Required,
        Delivery::Packed,
      ),
      field(
        5,
        4,
        TypeSpec::Message(comment),
        FieldMode::Nullable,
        Delivery::Packed,
      ),
    ];

    let thread = reg.add_message(MessageSchema {
      name: "Thread",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Message(user),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          3,
          2,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Message(user)),
            elem_nullable: false,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          4,
          3,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Message(comment)),
            elem_nullable: false,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Stream,
        ),
        field(
          5,
          4,
          TypeSpec::Map {
            key: ScalarKind::String,
            val: Box::new(TypeSpec::Message(user)),
            val_nullable: false,
          },
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          6,
          5,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Message(user)),
            elem_nullable: true,
            packed_varint: false,
          },
          FieldMode::Nullable,
          Delivery::Stream,
        ),
        field(
          7,
          6,
          TypeSpec::Map {
            key: ScalarKind::String,
            val: Box::new(TypeSpec::Message(user)),
            val_nullable: false,
          },
          FieldMode::Nullable,
          Delivery::Stream,
        ),
      ],
      reserved_places: vec![],
    });

    let page_u32 = reg.add_message(MessageSchema {
      name: "Page<Option<u32>>",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Scalar(ScalarKind::U32)),
            elem_nullable: true,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Nullable,
          Delivery::PackedOnly,
        ),
        field(
          3,
          2,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::PackedOnly,
        ),
        field(
          4,
          3,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Scalar(ScalarKind::U32)),
            elem_nullable: true,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Stream,
        ),
      ],
      reserved_places: vec![],
    });

    let page_str = reg.add_message(MessageSchema {
      name: "Page<Option<Utf8Bytes>>",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Scalar(ScalarKind::String)),
            elem_nullable: true,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::String),
          FieldMode::Nullable,
          Delivery::PackedOnly,
        ),
        field(
          3,
          2,
          TypeSpec::Scalar(ScalarKind::String),
          FieldMode::Required,
          Delivery::PackedOnly,
        ),
        field(
          4,
          3,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Scalar(ScalarKind::String)),
            elem_nullable: true,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Stream,
        ),
      ],
      reserved_places: vec![],
    });

    let opt_str_list = TypeSpec::List {
      elem: Box::new(TypeSpec::Scalar(ScalarKind::String)),
      elem_nullable: true,
      packed_varint: false,
    };
    let page_list_str = reg.add_message(MessageSchema {
      name: "Page<Option<Vec<Option<Utf8Bytes>>>>",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::List {
            elem: Box::new(opt_str_list.clone()),
            elem_nullable: true,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          opt_str_list.clone(),
          FieldMode::Nullable,
          Delivery::PackedOnly,
        ),
        field(
          3,
          2,
          opt_str_list.clone(),
          FieldMode::Required,
          Delivery::PackedOnly,
        ),
        field(
          4,
          3,
          TypeSpec::List {
            elem: Box::new(opt_str_list),
            elem_nullable: true,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Stream,
        ),
      ],
      reserved_places: vec![],
    });

    let page_user = reg.add_message(MessageSchema {
      name: "Page<User>",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Message(user)),
            elem_nullable: false,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Message(user),
          FieldMode::Required,
          Delivery::PackedOnly,
        ),
        field(
          3,
          2,
          TypeSpec::Message(user),
          FieldMode::Required,
          Delivery::PackedOnly,
        ),
        field(
          4,
          3,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Message(user)),
            elem_nullable: false,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Stream,
        ),
      ],
      reserved_places: vec![],
    });

    let tree_u32 = reg.add_message(MessageSchema {
      name: "Tree<Option<u32>>",
      fields: vec![],
      reserved_places: vec![],
    });
    reg.messages[tree_u32.0].fields = vec![
      field(
        1,
        0,
        TypeSpec::Scalar(ScalarKind::U32),
        FieldMode::Nullable,
        Delivery::PackedOnly,
      ),
      field(
        2,
        1,
        TypeSpec::List {
          elem: Box::new(TypeSpec::Message(tree_u32)),
          elem_nullable: false,
          packed_varint: false,
        },
        FieldMode::Required,
        Delivery::Packed,
      ),
      field(
        3,
        2,
        TypeSpec::Message(tree_u32),
        FieldMode::Nullable,
        Delivery::Packed,
      ),
    ];

    let event = reg.add_message(MessageSchema {
      name: "Event",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::String),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          3,
          2,
          TypeSpec::Scalar(ScalarKind::Bytes),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          4,
          3,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Scalar(ScalarKind::String)),
            elem_nullable: false,
            packed_varint: false,
          },
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          5,
          4,
          TypeSpec::Scalar(ScalarKind::String),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
      ],
      reserved_places: vec![],
    });

    let orders_args = reg.add_message(MessageSchema {
      name: "OrdersArgs",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::I32),
          FieldMode::DefaultRequired(ModelVal::Scalar(ScalarVal::I32(10))),
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::DefaultNullable(Some(ModelVal::Scalar(ScalarVal::U32(20)))),
          Delivery::Packed,
        ),
      ],
      reserved_places: vec![],
    });

    let price = reg.add_message(MessageSchema {
      name: "Price",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::I64),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
      ],
      reserved_places: vec![],
    });

    let patch = reg.add_message(MessageSchema {
      name: "Patch",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Presence,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::String),
          FieldMode::Presence,
          Delivery::Packed,
        ),
        field(
          3,
          2,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Nullable,
          Delivery::Packed,
        ),
        field(
          4,
          3,
          TypeSpec::Message(price),
          FieldMode::Presence,
          Delivery::Packed,
        ),
        field(
          7,
          4,
          TypeSpec::List {
            elem: Box::new(TypeSpec::Scalar(ScalarKind::U32)),
            elem_nullable: true,
            packed_varint: false,
          },
          FieldMode::Presence,
          Delivery::Stream,
        ),
      ],
      reserved_places: vec![],
    });

    let alpha = reg.add_message(MessageSchema {
      name: "Alpha",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          2,
          1,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          3,
          2,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
      ],
      reserved_places: vec![],
    });

    let beta = reg.add_message(MessageSchema {
      name: "Beta",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          3,
          1,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          5,
          2,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
      ],
      reserved_places: vec![],
    });

    let node_fields = reg.add_message(MessageSchema {
      name: "NodeFields",
      fields: vec![
        field(
          1,
          0,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
        field(
          3,
          1,
          TypeSpec::Scalar(ScalarKind::U32),
          FieldMode::Required,
          Delivery::Packed,
        ),
      ],
      reserved_places: vec![],
    });

    let media = reg.add_union(UnionSchema {
      name: "Media",
      closed: false,
      members: vec![(1, 0, alpha), (2, 1, beta)],
    });

    let closed_media = reg.add_union(UnionSchema {
      name: "ClosedMedia",
      closed: true,
      members: vec![(1, 0, alpha), (2, 1, beta)],
    });

    let node = reg.add_interface(InterfaceSchema {
      name: "Node",
      common: node_fields,
      types: vec![(NODE_ALPHA_ID, alpha), (NODE_BETA_ID, beta)],
    });

    Self {
      reg,
      user,
      scalars,
      sample,
      comment,
      thread,
      page_u32,
      page_str,
      page_list_str,
      page_user,
      tree_u32,
      event,
      orders_args,
      price,
      patch,
      alpha,
      beta,
      node_fields,
      media,
      closed_media,
      node,
    }
  }
}
