<div align="center">

<img alt="swan" src="https://raw.githubusercontent.com/graphrpc/swan/main/art/logo.webp" height="140">

<h1>swan</h1>

<p>
  <a href="https://github.com/graphrpc/swan"><img alt="GitHub" src="https://img.shields.io/badge/github-graphrpc%2Fswan-8E7B96?style=flat&logo=github&logoColor=FADBE4&labelColor=665768" height="24"></a>
  <a href="https://crates.io/crates/swan"><img alt="Crates.io" src="https://img.shields.io/crates/v/swan?style=flat&logo=rust&logoColor=FADBE4&label=crates.io&labelColor=665768&color=D198AE" height="24"></a>
  <a href="https://docs.rs/swan"><img alt="Docs.rs" src="https://img.shields.io/docsrs/swan?style=flat&logo=docsdotrs&logoColor=FADBE4&label=docs.rs&labelColor=665768&color=8FA6C2" height="24"></a>
  <a href="https://github.com/graphrpc/swan/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/graphrpc/swan/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=FADBE4&label=ci&labelColor=665768" height="24"></a>
  <a href="#license"><img alt="License" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-9E8D99?style=flat&labelColor=665768" height="24"></a>
</p>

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
