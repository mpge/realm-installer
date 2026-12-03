use crate::generate::{self, CONTROLLER, SCENE};
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{fs, io::Write, path::Path};

const FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        include_str!("../templates/project/Cargo.toml.in"),
    ),
    (
        "README.md",
        include_str!("../templates/project/README.md.in"),
    ),
    ("LICENSE", include_str!("../LICENSE")),
    (".gitignore", include_str!("../templates/project/gitignore")),
    ("build.rs", include_str!("../templates/project/build.rs")),
    ("src/lib.rs", include_str!("../templates/project/lib.rs")),
    ("src/main.rs", include_str!("../templates/project/main.rs")),
    ("src/app.rs", include_str!("../templates/project/app.rs")),
    (
        "src/bin/client.rs",
        include_str!("../templates/project/client.rs"),
    ),
    (
        "src/game/mod.rs",
        include_str!("../templates/project/game_mod.rs"),
    ),
    (
        "src/console/mod.rs",
        include_str!("../templates/project/console.rs"),
    ),
    ("src/routes/mod.rs", "//! Game routes.\npub mod game;\n"),
    (
        "src/routes/game.rs",
        include_str!("../templates/project/game_routes.rs"),
    ),
    (
        "src/models/mod.rs",
        "//! Application models.\nmod user;\npub use user::User;\n",
    ),
    (
        "src/models/user.rs",
        include_str!("../templates/project/user.rs"),
    ),
    (
        "src/testing.rs",
        include_str!("../templates/project/testing.rs"),
    ),
    (
        "database/migrations/2026_01_01_000001_create_users.rs",
        include_str!("../templates/project/users_migration.rs"),
    ),
    (
        "tests/game.rs",
        include_str!("../templates/project/game_test.rs"),
    ),
    (
        "tests/login.rs",
        include_str!("../templates/project/login_test.rs"),
    ),
    (
        "src/game/controllers/mod.rs",
        "//! Game action handlers.\npub mod movement;\n",
    ),
    (
        "src/game/scenes/mod.rs",
        "//! Client views.\npub mod playfield;\n",
    ),
];

const EMPTY_DIRS: &[&str] = &[
    "public",
    "storage/app",
    "storage/logs",
    "resources/worlds",
    "resources/textures",
    "resources/shaders",
    "resources/audio",
];

fn write(root: &Path, path: &str, content: &str) -> Result<()> {
    let path = root.join(path);
    fs::create_dir_all(path.parent().expect("project file has a parent"))?;
    fs::write(&path, content).with_context(|| format!("write {}", path.display()))
}

fn populate(root: &Path, name: &str) -> Result<()> {
    for (path, template) in FILES {
        write(root, path, &template.replace("{{project}}", name))?;
    }
    for dir in EMPTY_DIRS {
        write(root, &format!("{dir}/.gitkeep"), "")?;
    }
    for folder in [
        "components",
        "entities",
        "items",
        "quests",
        "skills",
        "systems",
        "worlds",
    ] {
        write(
            root,
            &format!("src/game/{folder}/mod.rs"),
            &format!("//! Game {folder}.\n"),
        )?;
    }
    write(
        root,
        "src/game/controllers/movement.rs",
        &generate::render(CONTROLLER, "Movement"),
    )?;
    write(
        root,
        "src/game/scenes/playfield.rs",
        &generate::render(SCENE, "Playfield"),
    )?;

    let example = include_str!("../templates/project/env.example").replace("{{project}}", name);
    write(root, ".env.example", &example)?;
    let mut key = [0; 32];
    getrandom::fill(&mut key)?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut env = options.open(root.join(".env"))?;
    env.write_all(
        example
            .replace(
                "APP_KEY=",
                &format!("APP_KEY=base64:{}", STANDARD.encode(key)),
            )
            .as_bytes(),
    )?;
    Ok(())
}

pub(crate) fn create(name: &str) -> Result<()> {
    generate::validate_name(name)?;
    ensure!(
        syn::parse_str::<syn::Ident>(&name.replace('-', "_")).is_ok()
            && !matches!(
                name,
                "gen" | "test" | "build" | "deps" | "examples" | "incremental"
            ),
        "{name} is a reserved package name"
    );
    let root = Path::new(name);
    fs::create_dir(root)
        .with_context(|| format!("create new project directory {}", root.display()))?;
    if let Err(error) = populate(root, name) {
        fs::remove_dir_all(root).context("clean up incomplete project")?;
        return Err(error);
    }
    println!(
        "Created {name}.\n  cd {name}\n  cargo run --bin server -- migrate\n  cargo run --bin server -- player:create <email>\n  realm serve\nSee README.md for client login."
    );
    Ok(())
}
