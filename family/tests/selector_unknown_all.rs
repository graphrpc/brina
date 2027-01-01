use brina_family::node_selector::NodeSelector;
use brina_proto::brina::{Context, selector};

#[test]
fn unknown_type_all_is_kept_and_not_reported() {
  let wire = [7, 5, 2, 1];
  let (value, report) = selector::decode::<NodeSelector>(&wire, &Context::default()).unwrap();
  assert!(report.is_none());
  assert_eq!(selector::to_vec(&value).unwrap(), wire);
}
