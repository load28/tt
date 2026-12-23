/* --------------------------------------------------------------------------
 * build-ts-preview-vsix — package the TypeScript VS Code extension that
 * matches this repository's pinned TypeScript (TASK-258, TASK-809).
 *
 *   node npm/scripts/build-ts-preview-vsix.mjs <out-dir>
 *
 * The published extension serves content mappers but has no way for a
 * companion to own a language feature, so tt ships an editor counterpart
 * built from the exact commit the pinned `typescript` package records (npm
 * metadata `gitHead`):
 *
 *   1. read the pin from the repository's package.json
 *   2. `npm view` its gitHead, sparse-clone microsoft/TypeScript there
 *   3. apply the reviewed content-mapper feature ownership contract, then
 *      build and test `packages/vscode-typescript` with upstream scripts
 *   4. keep the identity required by VS Code's built-in service handoff,
 *      with explicit modification provenance and LICENSE/NOTICE retained
 *   5. for each supported platform: stage the extension with the pinned
 *      `typescript` package and its platform package under `node_modules`,
 *      where the extension looks for its executable and as upstream's
 *      Herebyfile packages it, and `vsce package --target` it
 *
 * The extension version derives from the pin (`X.Y.Z-dev.YYYYMMDD.N` →
 * `0.YYYYMMDD.N`; a release takes its source commit's UTC date, `0.YYYYMMDD.0`),
 * so a re-run of the same pin reproduces the same VSIX and the version only
 * moves when the pin moves.
 * ----------------------------------------------------------------------- */
import { execFileSync } from "node:child_process";
import { chmodSync, cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

/** VS Code platform targets and the npm platform package serving each. */
export const PLATFORMS = [
  { target: "linux-x64", npmPackage: "@typescript/typescript-linux-x64" },
  { target: "linux-arm64", npmPackage: "@typescript/typescript-linux-arm64" },
  { target: "darwin-x64", npmPackage: "@typescript/typescript-darwin-x64" },
  { target: "darwin-arm64", npmPackage: "@typescript/typescript-darwin-arm64" },
  { target: "win32-x64", npmPackage: "@typescript/typescript-win32-x64" },
];

/** The extension's identity: the upstream id, on purpose.
 *
 * VS Code's built-in TypeScript extension yields its semantic service only
 * when `useTsgo` is set AND an extension from its hardcoded list —
 * `typescriptteam.vscode-typescript`, `typescriptteam.native-preview` — is
 * installed (TASK-259). A renamed id therefore leaves two servers running
 * and the built-in reports TS2307 on every `.tt` import. This build is a
 * stopgap the marketplace release supersedes (same id, higher version →
 * auto-update replaces it), never something tt distributes as its own
 * product; the description carries the provenance. */
export const EXTENSION_IDENTITY = {
  publisher: "TypeScriptTeam",
  name: "native-preview",
  displayName: "TypeScript 7",
};

/**
 * The extension version a TypeScript pin maps to:
 * `7.1.0-dev.20260826.1` → `0.20260826.1`, and `7.1.2` built from a commit of
 * 2026-12-17 → `0.20261217.0`. Deterministic on purpose — the version moves
 * only when the pin moves.
 */
export function extensionVersionFor(pin, sourceDate) {
  const nightly = /^\d+\.\d+\.\d+-dev\.(\d{8})\.(\d+)$/.exec(pin);
  if (nightly) return `0.${nightly[1]}.${nightly[2]}`;
  if (/^\d+\.\d+\.\d+$/.test(pin) && /^\d{8}$/.test(sourceDate ?? "")) return `0.${sourceDate}.0`;
  throw new Error(
    `cannot derive an extension version from typescript pin "${pin}" — expected an X.Y.Z-dev.YYYYMMDD.N nightly, or an X.Y.Z release with its source commit's YYYYMMDD date`,
  );
}

/** The VSIX file name for one platform build. */
export function vsixName(version, target) {
  return `tt-typescript-preview-${version}-${target}.vsix`;
}

/** The pinned typescript version in this repository's package.json. */
export function pinnedTypeScript(rootPackageJson) {
  const pin = JSON.parse(rootPackageJson).devDependencies?.typescript;
  if (typeof pin !== "string") {
    throw new Error("the repository package.json pins no typescript version");
  }
  return pin;
}

function run(command, args, options = {}) {
  return execFileSync(command, args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], ...options });
}

/** The patch is reviewed against this exact source; a pin update must review
 * the ownership API again instead of silently losing the editor contract. */
export const OWNERSHIP_PATCH_BASE = "715a8bf8d11b6ffac48be74167ea8caefa09e7a7";

export function applyEditorOwnershipPatch(checkout, gitHead) {
  if (gitHead !== OWNERSHIP_PATCH_BASE) {
    throw new Error(`review the content-mapper ownership patch for TypeScript ${gitHead}; expected ${OWNERSHIP_PATCH_BASE}`);
  }
  const patch = fileURLToPath(new URL("../patches/typescript-content-mapper-ownership.patch", import.meta.url));
  run("git", ["apply", "--check", patch], { cwd: checkout });
  run("git", ["apply", patch], { cwd: checkout });
}

/** Lay out one platform's extension: the built extension, the pinned
 * `typescript` package, and that platform's executable package beside it. */
export function stageExtension({ extensionDir, stageDir, typescriptDir, platformDir, npmPackage, target, manifest }) {
  cpSync(extensionDir, stageDir, {
    recursive: true,
    filter: source => !["node_modules", "tsconfig.json"].includes(path.basename(source)),
  });
  cpSync(typescriptDir, path.join(stageDir, "node_modules/typescript"), { recursive: true });
  const embedded = path.join(stageDir, "node_modules", npmPackage);
  cpSync(platformDir, embedded, { recursive: true });
  chmodSync(path.join(embedded, "lib", executableName(target)), 0o755);
  writeFileSync(path.join(stageDir, "package.json"), JSON.stringify(manifest, undefined, 4));
}

function executableName(target) {
  return target.startsWith("win32-") ? "tsc.exe" : "tsc";
}

function unpack(spec, directory) {
  mkdirSync(directory, { recursive: true });
  const tarball = run("npm", ["pack", spec, "--ignore-scripts", "--pack-destination", directory]).trim();
  run("tar", ["-xzf", path.join(directory, tarball), "-C", directory]);
  return path.join(directory, "package");
}

function main() {
  const outDir = process.argv[2];
  if (!outDir) {
    console.error("usage: node npm/scripts/build-ts-preview-vsix.mjs <out-dir>");
    process.exit(1);
  }
  const repoRoot = path.resolve(fileURLToPath(import.meta.url), "../../..");
  const pin = pinnedTypeScript(readFileSync(path.join(repoRoot, "package.json"), "utf8"));
  const gitHead = run("npm", ["view", `typescript@${pin}`, "gitHead"]).trim();
  if (!/^[0-9a-f]{40}$/.test(gitHead)) {
    throw new Error(`typescript@${pin} records no usable gitHead: "${gitHead}"`);
  }

  const work = mkdtempSync(path.join(tmpdir(), "tt-ts-preview-"));
  try {
    // The exact source the pinned package was built from. A blobless clone
    // fetches only the files the checkout touches.
    const checkout = path.join(work, "TypeScript");
    run("git", ["clone", "--filter=blob:none", "--no-checkout", "https://github.com/microsoft/TypeScript", checkout]);
    run("git", ["-C", checkout, "checkout", gitHead]);
    const sourceDate = run("git", ["-C", checkout, "log", "-1", "--format=%cd", "--date=format-local:%Y%m%d"], {
      env: { ...process.env, TZ: "UTC" },
    }).trim();
    const version = extensionVersionFor(pin, sourceDate);
    console.log(`typescript ${pin} → gitHead ${gitHead} → extension ${version}`);

    applyEditorOwnershipPatch(checkout, gitHead);
    // Upstream's own build and tests, from upstream's own lockfile.
    run("npm", ["ci"], { cwd: checkout });
    const extensionDir = path.join(checkout, "packages/vscode-typescript");
    run("npm", ["run", "build"], { cwd: extensionDir });
    run("npm", ["test"], { cwd: extensionDir });

    // Our identity, upstream's provenance. LICENSE/NOTICE ship as-is.
    const manifest = JSON.parse(readFileSync(path.join(extensionDir, "package.json"), "utf8"));
    manifest.publisher = EXTENSION_IDENTITY.publisher;
    manifest.name = EXTENSION_IDENTITY.name;
    manifest.displayName = EXTENSION_IDENTITY.displayName;
    manifest.description = `TypeScript ${pin} language server with content mapper support, packaged by tt. Based on microsoft/TypeScript@${gitHead.slice(0, 12)} with tt's content-mapper feature ownership patch.`;
    manifest.version = version;
    manifest.bundledTypeScriptVersion = pin;
    manifest.dependencies = { typescript: pin };
    cpSync(path.join(checkout, "NOTICE.txt"), path.join(extensionDir, "NOTICE.txt"));

    mkdirSync(outDir, { recursive: true });
    const typescriptDir = unpack(`typescript@${pin}`, path.join(work, "typescript"));
    for (const { target, npmPackage } of PLATFORMS) {
      const platformDir = unpack(`${npmPackage}@${pin}`, path.join(work, target, "platform"));
      const stageDir = path.join(work, target, "extension");
      stageExtension({ extensionDir, stageDir, typescriptDir, platformDir, npmPackage, target, manifest });

      const vsix = path.resolve(outDir, vsixName(version, target));
      run(path.join(checkout, "node_modules/.bin/vsce"), ["package", version, "--no-update-package-json", "--no-yarn", "--out", vsix, "--target", target], { cwd: stageDir });
      const executable = `extension/node_modules/${npmPackage}/lib/${executableName(target)}`;
      if (!run("unzip", ["-Z1", vsix]).split("\n").includes(executable)) {
        throw new Error(`${vsix} does not carry ${executable}, so the extension could not start a server`);
      }
      console.log(`packaged ${vsix}`);
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main();
}
