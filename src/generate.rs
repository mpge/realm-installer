use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use heck::{ToSnakeCase, ToTitleCase, ToUpperCamelCase};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
};

pub(crate) const CONTROLLER: &str = include_str!("../templates/make/controller.rs.in");
pub(crate) const SCENE: &str = include_str!("../templates/make/scene.rs.in");

#[derive(Subcommand)]
pub(crate) enum Kind {
    /// Generate a spawnable entity.
    #[command(name = "make:entity")]
    Entity { name: String },
    /// Generate an inventory item definition.
    #[command(name = "make:item")]
    Item { name: String },
    /// Generate a typed action controller.
    #[command(name = "make:controller")]
    Controller { name: String },
    /// Generate a world setup function.
    #[command(name = "make:world")]
    World { name: String },
    /// Generate a native client scene.
    #[command(name = "make:scene")]
    Scene { name: String },
    /// Generate a skill definition.
    #[command(name = "make:skill")]
    Skill { name: String },
    /// Generate a quest objective.
    #[command(name = "make:quest")]
    Quest { name: String },
}

pub(crate) fn validate_name(name: &str) -> Result<()> {
    ensure!(
        name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-')),
        "use a name starting with a letter and containing only ASCII letters, digits, hyphens or underscores"
    );
    let upper = name.to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            upper
                .strip_prefix(prefix)
                .is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']))
        });
    ensure!(!reserved, "{name} is a reserved filename");
    Ok(())
}

pub(crate) fn render(template: &str, name: &str) -> String {
    template
        .replace("{{type}}", &name.to_upper_camel_case())
        .replace("{{module}}", &name.to_snake_case())
        .replace("{{title}}", &name.to_title_case())
}

impl Kind {
    pub(crate) fn write(&self) -> Result<()> {
        let (name, folder, template) = match self {
            Self::Entity { name } => (
                name,
                "entities",
                include_str!("../templates/make/entity.rs.in"),
            ),
            Self::Item { name } => (name, "items", include_str!("../templates/make/item.rs.in")),
            Self::Controller { name } => (name, "controllers", CONTROLLER),
            Self::World { name } => (
                name,
                "worlds",
                include_str!("../templates/make/world.rs.in"),
            ),
            Self::Scene { name } => (name, "scenes", SCENE),
            Self::Skill { name } => (
                name,
                "skills",
                include_str!("../templates/make/skill.rs.in"),
            ),
            Self::Quest { name } => (
                name,
                "quests",
                include_str!("../templates/make/quest.rs.in"),
            ),
        };
        validate_name(name)?;
        let module = name.to_snake_case();
        validate_name(&module)?;
        ensure!(module != "gen", "gen is a reserved Rust 2024 keyword");
        for ident in [&module, &name.to_upper_camel_case()] {
            syn::parse_str::<syn::Ident>(ident)
                .with_context(|| format!("{ident} is not a usable Rust identifier"))?;
        }

        let dir = Path::new("src/game").join(folder);
        let path = dir.join(format!("{module}.rs"));
        let index = dir.join("mod.rs");
        let mut registry = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&index)
            .with_context(|| format!("open {} from the game project root", index.display()))?;
        registry.lock()?;
        let mut source = String::new();
        registry.read_to_string(&mut source)?;
        let parsed =
            syn::parse_file(&source).with_context(|| format!("parse {}", index.display()))?;
        ensure!(
            !parsed.items.iter().any(|item| matches!(item, syn::Item::Mod(m) if m.ident.to_string().trim_start_matches("r#") == module))
                && !dir.join(&module).join("mod.rs").try_exists()?,
            "module {module} already exists in {}", dir.display()
        );
        let mut file =
            File::create_new(&path).with_context(|| format!("create {}", path.display()))?;
        let ending = if source.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let separator = if source.is_empty() || source.ends_with('\n') {
            ""
        } else {
            ending
        };
        let declaration = format!("{separator}pub mod {module};{ending}");
        let result = file
            .write_all(render(template, name).as_bytes())
            .and_then(|()| registry.write_all(declaration.as_bytes()));
        if let Err(error) = result {
            drop(file);
            registry.set_len(source.len() as u64)?;
            fs::remove_file(&path)?;
            return Err(error).context("write and register module");
        }
        println!("Created {}", path.display());
        Ok(())
    }
}
