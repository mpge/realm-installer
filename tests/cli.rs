//! CLI tests against fresh game directories.
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use tempfile::TempDir;

const GENERATORS: &[(&str, &str, &str, &str)] = &[
    ("make:entity", "entities", "OakTree", "oak_tree"),
    ("make:item", "items", "Item", "item"),
    (
        "make:controller",
        "controllers",
        "ChatController",
        "chat_controller",
    ),
    ("make:world", "worlds", "Valley", "valley"),
    ("make:scene", "scenes", "Frame", "frame"),
    ("make:skill", "skills", "Skill", "skill"),
    ("make:quest", "quests", "First_Visit", "first_visit"),
];

fn command(dir: &Path, args: &[&str]) -> Command {
    let mut cli = Command::new(env!("CARGO_BIN_EXE_realm"));
    cli.current_dir(dir).args(args);
    cli
}

fn success(output: Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn project() -> (TempDir, PathBuf) {
    // Keep the generated project under the repository so normal ancestor Cargo
    // configuration (including local source patches) applies to the manual check.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&root).unwrap();
    let temp = tempfile::tempdir_in(root).unwrap();
    success(
        command(temp.path(), &["new", "test-game"])
            .output()
            .unwrap(),
    );
    let path = temp.path().join("test-game");
    (temp, path)
}

fn make_all(path: &Path) {
    for &(cmd, _, name, _) in GENERATORS {
        success(command(path, &[cmd, name]).output().unwrap());
    }
}

#[test]
fn new_creates_a_complete_app_and_private_per_project_key() {
    let (temp, path) = project();
    for file in [
        "Cargo.toml",
        "src/main.rs",
        "src/bin/client.rs",
        "src/app.rs",
        "src/lib.rs",
        "build.rs",
        "src/models/user.rs",
        "src/routes/game.rs",
        "src/testing.rs",
        "database/migrations/2026_01_01_000001_create_users.rs",
        "tests/game.rs",
        "tests/login.rs",
    ] {
        assert!(path.join(file).is_file(), "missing {file}");
    }
    for folder in [
        "components",
        "controllers",
        "entities",
        "items",
        "quests",
        "scenes",
        "skills",
        "systems",
        "worlds",
    ] {
        assert!(path.join("src/game").join(folder).join("mod.rs").is_file());
    }
    for folder in ["worlds", "textures", "shaders", "audio"] {
        assert!(path.join("resources").join(folder).is_dir());
    }
    let env = fs::read_to_string(path.join(".env")).unwrap();
    assert!(
        env.lines()
            .any(|line| line.starts_with("APP_KEY=base64:") && line.len() == 59)
    );
    let example = fs::read_to_string(path.join(".env.example")).unwrap();
    assert!(example.lines().any(|line| line == "APP_KEY="));
    success(command(temp.path(), &["new", "another"]).output().unwrap());
    let other = fs::read_to_string(temp.path().join("another/.env")).unwrap();
    let key = |s: &str| {
        s.lines()
            .find(|l| l.starts_with("APP_KEY="))
            .unwrap()
            .to_owned()
    };
    assert_ne!(key(&env), key(&other));
    assert!(
        fs::read_to_string(path.join("Cargo.toml"))
            .unwrap()
            .contains("name = \"test-game\"")
    );
}

#[test]
fn new_rejects_existing_directories_and_nonportable_names() {
    let (temp, path) = project();
    fs::write(path.join("README.md"), "my work").unwrap();
    for name in [
        "test-game",
        "../outside",
        "a/b",
        "bad.name",
        "NUL",
        "com9",
        "fn",
        "gen",
    ] {
        assert!(
            !command(temp.path(), &["new", name])
                .status()
                .unwrap()
                .success()
        );
    }
    assert_eq!(
        fs::read_to_string(path.join("README.md")).unwrap(),
        "my work"
    );
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
}

#[test]
fn each_generator_creates_one_registered_module() {
    let (_temp, path) = project();
    make_all(&path);
    for &(cmd, folder, name, module) in GENERATORS {
        let dir = path.join("src/game").join(folder);
        let file = dir.join(format!("{module}.rs"));
        assert!(file.is_file());
        let registry = fs::read_to_string(dir.join("mod.rs")).unwrap();
        assert_eq!(
            registry
                .lines()
                .filter(|&line| line == format!("pub mod {module};"))
                .count(),
            1
        );
        fs::write(&file, "// custom code").unwrap();
        assert!(
            !command(&path, &[cmd, name])
                .output()
                .unwrap()
                .status
                .success()
        );
        assert_eq!(fs::read_to_string(file).unwrap(), "// custom code");
        assert_eq!(fs::read_to_string(dir.join("mod.rs")).unwrap(), registry);
    }
}

#[test]
fn generator_preserves_inline_modules_unregistered_files_and_user_formatting() {
    let (_temp, path) = project();
    let dir = path.join("src/game/items");
    let index = dir.join("mod.rs");
    let original = "mod existing {}\r\n// My own modules";
    fs::write(&index, original).unwrap();
    fs::write(dir.join("orphan.rs"), "// keep").unwrap();
    for name in [
        "Existing",
        "Orphan",
        "../Escape",
        "Mod",
        "Gen",
        "Self",
        "AUX",
    ] {
        assert!(
            !command(&path, &["make:item", name])
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    assert!(!dir.join("existing.rs").exists());
    assert_eq!(
        fs::read_to_string(dir.join("orphan.rs")).unwrap(),
        "// keep"
    );
    assert_eq!(fs::read_to_string(&index).unwrap(), original);
    success(command(&path, &["make:item", "IronAxe"]).output().unwrap());
    assert_eq!(
        fs::read_to_string(index).unwrap(),
        format!("{original}\r\npub mod iron_axe;\r\n")
    );
}

#[test]
fn concurrent_generators_keep_every_registration() {
    let (_temp, path) = project();
    let names = ["Oak", "Ash", "Elm", "Yew"];
    let children: Vec<_> = names
        .iter()
        .map(|name| command(&path, &["make:item", name]).spawn().unwrap())
        .collect();
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    let registry = fs::read_to_string(path.join("src/game/items/mod.rs")).unwrap();
    for name in names {
        assert!(registry.contains(&format!("pub mod {};", name.to_lowercase())));
    }
}

#[test]
#[ignore = "compiles the generated game and its graphics and server dependencies"]
fn generated_project_compiles() {
    let (_temp, path) = project();
    make_all(&path);
    for args in [
        &["check", "--all-features", "--all-targets"][..],
        &[
            "check",
            "--no-default-features",
            "--features",
            "client",
            "--bin",
            "client",
        ],
    ] {
        assert!(
            Command::new(env!("CARGO"))
                .current_dir(&path)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
}
