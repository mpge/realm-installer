# Play a generated game

Start in the directory created by `realm new`. It already contains a local `.env` with an application key. Run the migrations, create a player and start both listeners.

```sh
cargo run --bin server -- migrate
cargo run --bin server -- player:create player@example.com
realm serve
```

The account command prompts for a password. Leave the servers running. In a second PowerShell terminal in the same game directory, request a token with that account and launch the client.

```powershell
$account = Get-Credential -UserName 'player@example.com' -Message 'Enter the game account password'
$body = @{ email = $account.UserName; password = $account.GetNetworkCredential().Password } | ConvertTo-Json
$session = Invoke-RestMethod -Method Post -Uri 'http://127.0.0.1:8000/realm/token' -ContentType 'application/json' -Body $body
$env:REALM_TOKEN = $session.token
realm play
```

From another shell, make the same JSON POST with `email` and `password`, then export the returned `token` as `REALM_TOKEN`. The client dials `ws://127.0.0.1:7777` by default. Set `REALM_URL` to change the listener address. [Client code](../templates/project/client.rs)

## Install from a checkout

Install the `realm` command with `cargo install --path .`. Run `realm new <name>` to create a Rust game with a Laravel Rust server and a native Realm client. Inside the project, use `realm serve`, `realm play`, `realm build`, `realm test`, or `realm benchmark`. Run `realm --help` to see the game code generators.

## Add an item

From the generated project, run `realm make:item WillowLog`. Open `src/game/items/willow_log.rs` to edit the definition. The generator adds a module declaration to `src/game/items/mod.rs`. Register the item in your game's item registry when you use it. [Item template](../templates/make/item.rs.in)
