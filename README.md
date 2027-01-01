<div align="center">

<img alt="swan" src="https://raw.githubusercontent.com/graphrpc/swan/main/art/logo.png" height="140">

<h1>swan</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![License][license-badge]](#license)

**A compact binary format and partial-projection codec for GraphQL and Rust.**

Turn Rust values into bytes and back — whole, or only the fields that a selection asks for.

</div>

---

> **Status:** draft format. Its bytes can change with every version, so do not store them yet, and
> use one version at both ends.

## Highlights

- **You describe a message once.** `swan` generates its Rust types: owned, borrowed from the input,
  or read on demand, each of them whole or with only the fields that you ask for.
- **Pluggable flavors.** The compact binary format ships with the crate, while other flavors such as
  JSON can carry the same messages.
- **Unknown-field preservation.** A program in the middle can change one field and pass the message
  on — the fields it does not know travel with it intact.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

[github-badge]: https://img.shields.io/badge/github-graphrpc%2Fswan-6E5A78?style=flat-square&logo=github&logoColor=F4B8C8&labelColor=2B222C
[crates-badge]: https://img.shields.io/crates/v/swan?style=flat-square&logo=rust&logoColor=F4B8C8&label=crates.io&labelColor=2B222C&color=C88AA4
[docs-badge]: https://img.shields.io/docsrs/swan?style=flat-square&logo=docsdotrs&logoColor=F4B8C8&label=docs.rs&labelColor=2B222C&color=869BB8
[ci-badge]: https://img.shields.io/github/actions/workflow/status/graphrpc/swan/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=F4B8C8&label=ci&labelColor=2B222C
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-5A4B61?style=flat-square&labelColor=2B222C

[github-url]: https://github.com/graphrpc/swan
[crates-url]: https://crates.io/crates/swan
[docs-url]: https://docs.rs/swan
[ci-url]: https://github.com/graphrpc/swan/actions/workflows/ci.yml
