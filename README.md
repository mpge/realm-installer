# Realm Installer

<h3 align="center">Create a Realm game and run its server, native client and feature tests from one CLI.</h3>

<p align="center">
  <a href="#quick-start"><b>Quick start</b></a> &nbsp;·&nbsp;
  <a href="docs/local-development.md"><b>Local development</b></a> &nbsp;·&nbsp;
  <a href="src/generate.rs"><b>Generators</b></a>
</p>

```sh
realm new mossbank
cd mossbank
realm make:item WillowLog
```

## What does the installer create?

The `realm` binary writes a Rust game project with a Laravel Rust server, a native client and two starter tests. The commands above add `src/game/items/willow_log.rs` and register `pub mod willow_log;` in the items module.

<table>
<tr>
<td width="63%" valign="middle">

### Start with a working game route

The generated server includes movement and a stop action. Its gameplay test moves a player, sends `player.stop` and checks that subsequent ticks leave the player in place. [Generated test](templates/project/game_test.rs)

</td>
<td width="37%" align="center">

<code>player.move → advance</code><br>
<code>player.stop → hold position</code>

</td>
</tr>
<tr>
<td width="37%" align="center">

<code>make:item WillowLog</code><br>
<code>↓</code><br>
<code>items/willow_log.rs</code>

</td>
<td width="63%" valign="middle">

### Generate the next game type

Each `make:*` command writes a Rust module and registers it in the matching game folder. Run it from the project root and wire the generated type into your game where needed. [Generator templates](templates/make)

</td>
</tr>
<tr>
<td width="63%" valign="middle">

### Run HTTP and game traffic together

`realm serve` builds the server binary and starts `serve` and `game:serve` as child processes. Ctrl-C stops both. Start the native client from a second terminal after getting a login token. [Local play guide](docs/local-development.md)

</td>
<td width="37%" align="center">

<code>realm serve</code><br>
<code>├─ serve</code><br>
<code>└─ game:serve</code>

</td>
</tr>
</table>

## Features

<table>
<tr>
<td width="33%" valign="top">

**New projects**

- Server and client binaries
- Generated `.env` with an application key

</td>
<td width="33%" valign="top">

**Structure**

- Game code and routes
- Resource folders and migrations

</td>
<td width="33%" valign="top">

**Game types**

- `make:entity`, `make:item`
- `make:skill`, `make:quest`

</td>
</tr>
<tr>
<td width="33%" valign="top">

**Game behaviour**

- `make:controller`, `make:world`
- `make:scene`

</td>
<td width="33%" valign="top">

**Local play**

- `serve` runs both listeners
- `play` launches the client

</td>
<td width="33%" valign="top">

**Cargo tasks**

- `build` for both binaries
- `test` and `benchmark`

</td>
</tr>
</table>

## Built with

<img src="https://img.shields.io/badge/Rust-294B46?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Rust">

clap parses the commands. The Rust project and generator templates ship inside the binary.

## Quick start

With Rust 1.99 or newer and Cargo, install the CLI, create a project in a new directory and run the generated tests.

```sh
cargo install --git https://github.com/mpge/realm-installer
realm new mossbank
cd mossbank
realm test
```

Follow the [local development guide](docs/local-development.md) to create a player, exchange credentials for a token and launch the client.

## Learn more

| Topic | Reference |
| --- | --- |
| Generated project | [Files and directories](src/project.rs) · [Application manifest](templates/project/Cargo.toml.in) |
| CLI behaviour | [Command dispatch](src/main.rs) · [Generator tests](tests/cli.rs) · [Process tests](tests/processes.rs) |

## License

[MIT License](LICENSE), copyright © 2026 Matthew Gros.

Realm is an independent project and is not affiliated with or endorsed by Laravel Holdings Inc.
