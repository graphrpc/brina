# brina

brina is a binary format for GraphQL, and turns Rust values into bytes and back: whole, or only the fields that a selection asks for.

It has its name from the Italian word for frost: a layer so thin that it weighs nothing, and crystals throughout when you look closely.

- **You describe a message once.** brina generates its Rust types: owned, borrowed from the input, or read on demand, each of them whole or with only the fields that you ask for.
- **The binary format has the same name.** Another one, such as JSON, can carry the same messages.
- **A program in the middle can change one field and pass the message on.** The fields that it does not know go with it.

> **The format is a draft.** Its bytes can change with every version, so do not store them yet, and use one version at both ends.
