# Lyre Web

This project consists of a website that serves as my professional portfolio, and it includes all of the data, components, code (including infrastructure code), and other elements necessary to create and maintain the website.

## Documentation

- [Space motion](docs/space_motion.md) — the scroll-driven spacing compaction


## Develop

`nix develop` provides nightly Rust with `wasm32-unknown-unknown`,
`cargo-leptos`, `cargo-make`, `bun` and `sqlite`. Coder agent workspaces load
the same shell, as `.#agent`, on start.

`local.db` is not versioned. Create it with `cargo make local-database`
(alias `db`) before the first build and after any change under
`schema/`: the SQLx macros compile against it. The task recreates it
empty from `schema/*.sql`.
