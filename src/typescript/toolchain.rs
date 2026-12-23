//! Where TypeScript 7 comes from: **the package the project installed**.
//!
//! ttc drives the same TypeScript twice — as an API server for the checker
//! ([`super::native`]) and as a language server for the editor surface
//! ([`super::service`]). They are two halves of one install, so both are
//! resolved here, from one description, and there is exactly one place they
//! can come from: `node_modules`, walked upwards from the project.
//!
//! **There is deliberately no environment variable and no checkout path.**
//! TypeScript 7 publishes the native executable *and* the API client in its
//! npm packages, so a second way to name a toolchain would only be a second
//! way for the editor and the command line to disagree about which
//! TypeScript a project uses — which is what having one used to cause
//! (TASK-255, TASK-256). A project pins its TypeScript the way it pins
//! every other dependency, and everything that reads this module inherits
//! that one answer.
//!
//! The layout is upstream's, not ours: `getExePath.js` in the published
//! package derives the executable's name from the package's own name
//! (`typescript` ships `tsc`, every other distribution ships `tsgo`) and
//! finds it in `@typescript/<base>-<platform>-<arch>/lib`.

use std::path::{Path, PathBuf};

/// The API client's path inside its package.
const API_IN_PACKAGE: &str = "dist/api/sync/api.js";

/// How to install what is missing — the one sentence every error here ends
/// with, so the fix never depends on which half reported it.
/// The TypeScript the repository's `package.json` pins: the version the
/// install advice names.
macro_rules! pinned_typescript {
    () => {
        "7.1.2"
    };
}
pub(crate) use pinned_typescript;

const INSTALL: &str = concat!(
    "install TypeScript in this project (`npm i -D typescript@",
    pinned_typescript!(),
    "`)"
);

/// One npm distribution of TypeScript 7.
struct Distribution {
    /// The package carrying the JS API client.
    client: &'static str,
    /// The base name the per-platform package is derived from:
    /// `@typescript/<base>-<os>-<arch>`.
    base: &'static str,
    /// The executable's name inside that package's `lib/` (no extension).
    exe: &'static str,
}

/// The distributions ttc resolves, in order. `typescript` is the released
/// package; `@typescript/native-preview` is the preview channel it grew out
/// of, still resolved for a project that has not moved off it.
const DISTRIBUTIONS: [Distribution; 2] = [
    Distribution {
        client: "typescript",
        base: "typescript",
        exe: "tsc",
    },
    Distribution {
        client: "@typescript/native-preview",
        base: "native-preview",
        exe: "tsgo",
    },
];

/// The API client half — the JS module the host imports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Client {
    /// The client module's path (`.../dist/api/sync/api.js`). Absolute: the
    /// host imports it by path and runs in the project's directory, so a
    /// relative path would resolve against neither. The client finds the
    /// executable shipped beside it on its own.
    pub api: PathBuf,
}

/// The first stable release of the 7.1 line. Its prereleases carry earlier,
/// incompatible forms of the API the host drives.
const MINIMUM: &str = "7.1.2";

/// Resolves the API client for a project at `from`.
pub(crate) fn client(from: &Path) -> Result<Client, String> {
    for node_modules in node_modules_from(from) {
        for distribution in &DISTRIBUTIONS {
            let package = node_modules.join(distribution.client);
            let api = package.join(API_IN_PACKAGE);
            if let Some(version) = package_version(&package)
                && precedence(&version).is_some_and(|found| Some(found) < precedence(MINIMUM))
            {
                return Err(format!(
                    "TypeScript {version} is installed, but ttc needs {MINIMUM} or later — {INSTALL}"
                ));
            }
            if api.exists() {
                return Ok(Client { api: absolute(api) });
            }
        }
    }
    Err(format!("no TypeScript compiler found — {INSTALL}"))
}

fn package_version(package: &Path) -> Option<String> {
    let manifest = std::fs::read_to_string(package.join("package.json")).ok()?;
    let manifest: serde_json::Value = serde_json::from_str(&manifest).ok()?;
    manifest["version"].as_str().map(str::to_owned)
}

/// A version's order against a release (Semantic Versioning 2.0.0 §11): its
/// numbers, then a prerelease before the release it leads to.
fn precedence(version: &str) -> Option<([u64; 3], bool)> {
    let version = version.split('+').next()?;
    let (core, released) = match version.split_once('-') {
        Some((core, _)) => (core, false),
        None => (version, true),
    };
    let mut numbers = core.split('.').map(|part| part.parse().ok());
    Some((
        [numbers.next()??, numbers.next()??, numbers.next()??],
        released,
    ))
}

/// Resolves the executable that serves the language service for a project
/// at `from`.
///
/// Always absolute. The server is spawned with its working directory in the
/// *project*, so a relative answer would be resolved against a directory it
/// was never measured from, and the session would fail to start for one
/// project while working for another (TASK-217).
pub(crate) fn service_binary(from: &Path) -> Result<PathBuf, String> {
    for node_modules in node_modules_from(from) {
        for distribution in &DISTRIBUTIONS {
            if let Some(exe) = distribution.executable_in(&node_modules) {
                return Ok(exe);
            }

            // `file:` dependencies and linked package stores expose the client
            // package at the consumer path while its optional platform package
            // remains in the client package's real node_modules. Follow that
            // package identity, then apply the same published-layout lookup.
            let client = node_modules.join(distribution.client);
            if let Ok(real_client) = client.canonicalize()
                && let Some(real_node_modules) = package_parent(&real_client, distribution.client)
                && real_node_modules != node_modules
                && let Some(exe) = distribution.executable_in(&real_node_modules)
            {
                return Ok(exe);
            }
        }
    }
    Err(format!("no TypeScript language server found — {INSTALL}"))
}

impl Distribution {
    /// `@typescript/<base>-<os>-<arch>` — the package carrying the native
    /// executable for this host.
    fn platform_package(&self) -> String {
        format!("@typescript/{}-{}-{}", self.base, os_name(), arch_name())
    }

    fn executable_in(&self, node_modules: &Path) -> Option<PathBuf> {
        let exe = node_modules
            .join(self.platform_package())
            .join("lib")
            .join(exe_file_name(self.exe));
        exe.exists().then(|| absolute(exe))
    }
}

/// The `node_modules` that contains a canonical package path. Package names
/// supply the depth: one component for `typescript`, two for a scoped package.
fn package_parent(package: &Path, package_name: &str) -> Option<PathBuf> {
    let mut parent = package;
    for _ in Path::new(package_name).components() {
        parent = parent.parent()?;
    }
    Some(parent.to_path_buf())
}

/// The executable's file name on this platform.
fn exe_file_name(bin: &str) -> String {
    if cfg!(windows) {
        format!("{bin}.exe")
    } else {
        bin.to_string()
    }
}

/// Every `node_modules` directory from `from` upwards, nearest first — how
/// Node itself resolves a package, and therefore how a project's own
/// TypeScript is found rather than some other project's.
fn node_modules_from(from: &Path) -> impl Iterator<Item = PathBuf> {
    let mut dir = Some(from.canonicalize().unwrap_or_else(|_| from.to_path_buf()));
    std::iter::from_fn(move || {
        let current = dir.take()?;
        let node_modules = current.join("node_modules");
        dir = current.parent().map(Path::to_path_buf);
        Some(node_modules)
    })
}

/// The path as a process started elsewhere will see it.
fn absolute(path: PathBuf) -> PathBuf {
    path.canonicalize().unwrap_or(path)
}

fn os_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    }
}

fn arch_name() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `node_modules` holding one distribution's published layout: the API
    /// client in the client package, the executable in the platform package.
    fn install(dir: &Path, distribution: &Distribution) -> PathBuf {
        let node_modules = dir.join("node_modules");
        let api = node_modules.join(distribution.client).join(API_IN_PACKAGE);
        std::fs::create_dir_all(api.parent().unwrap()).unwrap();
        std::fs::write(&api, "").unwrap();
        let exe = node_modules
            .join(distribution.platform_package())
            .join("lib")
            .join(exe_file_name(distribution.exe));
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, "").unwrap();
        node_modules
    }

    fn scratch(name: &str) -> crate::test_workspace::Workspace {
        crate::test_workspace::Workspace::new(&format!("toolchain-{name}"))
    }

    /// Both halves of a published install are found — the checker's API
    /// client *and* the language server's executable. Finding only one is
    /// the failure this module exists to prevent: the command line then
    /// type-checks while the editor answers nothing (TASK-255).
    #[test]
    fn both_halves_of_every_published_distribution_resolve() {
        for distribution in &DISTRIBUTIONS {
            let dir = scratch(distribution.base);
            install(&dir, distribution);
            assert!(client(&dir).is_ok(), "no client for {}", distribution.base);
            let exe = service_binary(&dir)
                .unwrap_or_else(|e| panic!("no executable for {}: {e}", distribution.base));
            assert_eq!(
                exe.file_name().unwrap(),
                exe_file_name(distribution.exe).as_str()
            );
        }
    }

    /// Upstream's rule (`getExePath.js`): the `typescript` package ships
    /// `tsc`, every other distribution ships `tsgo`. The preview package
    /// named `tsc` here is what silenced the editor.
    #[test]
    fn executable_name_follows_the_package_name() {
        for distribution in &DISTRIBUTIONS {
            let expected = if distribution.base == "typescript" {
                "tsc"
            } else {
                "tsgo"
            };
            assert_eq!(distribution.exe, expected);
        }
    }

    /// A package installed at the workspace root serves a file nested
    /// anywhere below it — Node's own rule, and what makes one install at a
    /// monorepo root enough.
    #[test]
    fn resolution_walks_up_to_the_installing_root() {
        let dir = scratch("walk");
        install(&dir, &DISTRIBUTIONS[0]);
        let nested = dir.join("packages/app/src");
        std::fs::create_dir_all(&nested).unwrap();
        assert!(client(&nested).is_ok());
        assert!(service_binary(&nested).is_ok());
    }

    /// A local `file:` install may link only the JS client package into the
    /// consumer. The native optional dependency stays beside the real package,
    /// and the language service must follow the link just as the client API does.
    #[cfg(unix)]
    #[test]
    fn service_binary_follows_a_linked_client_package() {
        use std::os::unix::fs::symlink;

        let source = scratch("linked-source");
        let consumer = scratch("linked-consumer");
        for distribution in &DISTRIBUTIONS {
            let source_modules = install(&source, distribution);
            let consumer_client = consumer.join("node_modules").join(distribution.client);
            std::fs::create_dir_all(consumer_client.parent().unwrap()).unwrap();
            symlink(source_modules.join(distribution.client), &consumer_client).unwrap();

            let exe = service_binary(&consumer).unwrap();
            assert_eq!(
                exe,
                absolute(
                    source_modules
                        .join(distribution.platform_package())
                        .join("lib")
                        .join(exe_file_name(distribution.exe))
                )
            );

            std::fs::remove_dir_all(consumer.join("node_modules")).unwrap();
            std::fs::remove_dir_all(source.join("node_modules")).unwrap();
        }
    }

    #[test]
    fn the_install_advice_names_the_typescript_the_repository_pins() {
        let manifest: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/package.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            manifest["devDependencies"]["typescript"],
            pinned_typescript!()
        );
    }

    #[test]
    fn a_typescript_older_than_the_api_ttc_drives_is_told_how_to_upgrade() {
        for (version, accepted) in [
            ("7.0.2", false),
            ("7.0.0-dev.20260707.2", false),
            ("7.1.0-dev.20260826.1", false),
            ("7.1.0-beta", false),
            ("7.1.1-rc", false),
            ("7.1.2-dev.20261217.1", false),
            ("7.1.2", true),
            ("7.1.10", true),
            ("7.2.0-dev.20261217.1", true),
            ("8.0.0", true),
        ] {
            let dir = scratch(&format!("version-{version}"));
            let node_modules = install(&dir, &DISTRIBUTIONS[0]);
            std::fs::write(
                node_modules
                    .join(DISTRIBUTIONS[0].client)
                    .join("package.json"),
                format!("{{ \"version\": \"{version}\" }}"),
            )
            .unwrap();
            match client(&dir) {
                Ok(_) => assert!(accepted, "{version} was accepted"),
                Err(message) => {
                    assert!(!accepted, "{version} was refused: {message}");
                    assert!(
                        message.contains(version) && message.contains(INSTALL),
                        "unhelpful message: {message}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_typescript_without_the_api_is_named_by_its_version() {
        let dir = scratch("version-5");
        let package = dir.join("node_modules").join(DISTRIBUTIONS[0].client);
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(package.join("package.json"), "{ \"version\": \"5.4.5\" }").unwrap();
        let message = client(&dir).unwrap_err();
        assert!(
            message.contains("TypeScript 5.4.5 is installed") && message.contains(INSTALL),
            "unhelpful message: {message}"
        );
    }

    /// Both halves fail the same way, and the message names the one fix —
    /// there is no second place a toolchain could have come from.
    #[test]
    fn a_project_without_typescript_is_told_how_to_install_it() {
        let dir = scratch("empty");
        for message in [client(&dir).unwrap_err(), service_binary(&dir).unwrap_err()] {
            assert!(message.contains(INSTALL), "unhelpful message: {message}");
        }
    }
}
