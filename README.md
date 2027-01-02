<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/graphrpc/swan/main/art/logo-dark.webp">
  <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/graphrpc/swan/main/art/logo.webp">
  <img alt="swan" src="https://raw.githubusercontent.com/graphrpc/swan/main/art/logo.webp" height="140">
</picture>

<h1>swan</h1>

<p>
  <a href="https://github.com/graphrpc/swan"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/github-graphrpc%2Fswan-8F77A8?style=flat&logo=github&logoColor=FADBE4&labelColor=362A35"><source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/badge/github-graphrpc%2Fswan-DFD3EC?style=flat&logo=github&logoColor=6E4C5E&labelColor=F5E4EA"><img alt="GitHub" src="https://img.shields.io/badge/github-graphrpc%2Fswan-DFD3EC?style=flat&logo=github&logoColor=6E4C5E&labelColor=F5E4EA" height="24"></picture></a>
  <a href="https://crates.io/crates/swan"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/crates/v/swan?style=flat&logo=rust&logoColor=FADBE4&label=crates.io&labelColor=362A35&color=C87F9B"><source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/crates/v/swan?style=flat&logo=rust&logoColor=6E4C5E&label=crates.io&labelColor=F5E4EA&color=F3C8D7"><img alt="Crates.io" src="https://img.shields.io/crates/v/swan?style=flat&logo=rust&logoColor=6E4C5E&label=crates.io&labelColor=F5E4EA&color=F3C8D7" height="24"></picture></a>
  <a href="https://docs.rs/swan"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/docsrs/swan?style=flat&logo=docsdotrs&logoColor=FADBE4&label=docs.rs&labelColor=362A35&color=6F97BC"><source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/docsrs/swan?style=flat&logo=docsdotrs&logoColor=6E4C5E&label=docs.rs&labelColor=F5E4EA&color=CEE2F2"><img alt="Docs.rs" src="https://img.shields.io/docsrs/swan?style=flat&logo=docsdotrs&logoColor=6E4C5E&label=docs.rs&labelColor=F5E4EA&color=CEE2F2" height="24"></picture></a>
  <a href="https://github.com/graphrpc/swan/actions/workflows/ci.yml"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/actions/workflow/status/graphrpc/swan/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=FADBE4&label=ci&labelColor=362A35"><source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/actions/workflow/status/graphrpc/swan/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=6E4C5E&label=ci&labelColor=F5E4EA"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/graphrpc/swan/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=6E4C5E&label=ci&labelColor=F5E4EA" height="24"></picture></a>
  <a href="#license"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-BC917C?style=flat&labelColor=362A35"><source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-F1DFD2?style=flat&labelColor=F5E4EA"><img alt="License" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-F1DFD2?style=flat&labelColor=F5E4EA" height="24"></picture></a>
</p>

**A serialization framework for GraphQL and Rust.**

Turn Rust values into bytes and back — whole, or only the fields that a selection asks for.

</div>

---

> **Status:** the sheer format is a draft. Its bytes can change with every version, so do not store
> them yet, and use one version at both ends.

## Highlights

- **You describe a message once.** `swan` generates its Rust types: owned, borrowed from the input,
  or read on demand, each of them whole or with only the fields that you ask for.
- **Its own binary format is called sheer.** It is compact and ships with the crate. Another one, such
  as JSON, can carry the same messages.
- **Unknown-field preservation.** A program in the middle can change one field and pass the message
  on — the fields it does not know travel with it intact.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
