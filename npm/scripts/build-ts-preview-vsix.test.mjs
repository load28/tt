import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";

import {
  EXTENSION_IDENTITY,
  OWNERSHIP_PATCH_BASE,
  PLATFORMS,
  applyEditorOwnershipPatch,
  extensionVersionFor,
  pinnedTypeScript,
  stageExtension,
  vsixName,
} from "./build-ts-preview-vsix.mjs";

test("an unreviewed TypeScript source cannot silently drop editor ownership", () => {
  assert.match(OWNERSHIP_PATCH_BASE, /^[0-9a-f]{40}$/);
  assert.throws(() => applyEditorOwnershipPatch('/unused', '0'.repeat(40)), /review the content-mapper ownership patch/);
});

test("the extension version derives from the pin and only from the pin", () => {
  assert.equal(extensionVersionFor("7.1.0-dev.20260826.1"), "0.20260826.1");
  assert.equal(extensionVersionFor("8.0.0-dev.20270101.12"), "0.20270101.12");
  // A release names no date, so its source commit's does: the version stays
  // above every nightly built before that commit.
  assert.equal(extensionVersionFor("7.1.2", "20261217"), "0.20261217.0");
  assert.throws(() => extensionVersionFor("7.1.2"), /source commit's YYYYMMDD date/);
  assert.throws(() => extensionVersionFor("7.1.0-beta", "20261217"), /cannot derive/);
});

test("the packaged platforms mirror the ttc release matrix", () => {
  assert.deepEqual(
    PLATFORMS.map(p => p.target).sort(),
    ["darwin-arm64", "darwin-x64", "linux-arm64", "linux-x64", "win32-x64"],
  );
  for (const { target, npmPackage } of PLATFORMS) {
    assert.match(npmPackage, /^@typescript\/typescript-/);
    // The npm platform suffix and the VS Code target agree, so the lib
    // copied in is the one the VSIX's target runs on.
    assert.ok(npmPackage.endsWith(target), `${npmPackage} serves ${target}`);
  }
});

test("a staged extension carries its executable where the extension resolves it", () => {
  const work = mkdtempSync(path.join(tmpdir(), "tt-ts-preview-test-"));
  try {
    const write = (file, text) => {
      mkdirSync(path.dirname(path.join(work, file)), { recursive: true });
      writeFileSync(path.join(work, file), text);
    };
    write("built/package.json", "{}");
    write("built/tsconfig.json", "{}");
    write("built/dist/extension.bundle.js", "");
    write("built/node_modules/esbuild/package.json", "{}");
    write("typescript/package.json", '{ "name": "typescript" }');
    for (const { target, npmPackage } of PLATFORMS) {
      const executable = target === "win32-x64" ? "tsc.exe" : "tsc";
      write(`${target}/package.json`, JSON.stringify({ name: npmPackage }));
      write(`${target}/lib/${executable}`, "");
      const stageDir = path.join(work, "stage", target);
      stageExtension({
        extensionDir: path.join(work, "built"),
        stageDir,
        typescriptDir: path.join(work, "typescript"),
        platformDir: path.join(work, target),
        npmPackage,
        target,
        manifest: { name: "native-preview", dependencies: { typescript: "7.1.2" } },
      });
      assert.ok(existsSync(path.join(stageDir, "dist/extension.bundle.js")));
      assert.ok(existsSync(path.join(stageDir, "node_modules/typescript/package.json")));
      const staged = path.join(stageDir, "node_modules", npmPackage, "lib", executable);
      assert.ok(existsSync(staged), staged);
      if (process.platform !== "win32") assert.equal(statSync(staged).mode & 0o777, 0o755);
      assert.ok(!existsSync(path.join(stageDir, "node_modules/esbuild")));
      assert.ok(!existsSync(path.join(stageDir, "tsconfig.json")));
      assert.deepEqual(JSON.parse(readFileSync(path.join(stageDir, "package.json"), "utf8")).dependencies, { typescript: "7.1.2" });
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});

test("the identity is the upstream id the built-in extension yields to", () => {
  // The built-in TypeScript extension's yield list is hardcoded to the
  // typescriptteam ids (TASK-259); any other id leaves it running its own
  // semantic server, which reports TS2307 on every .tt import.
  assert.equal(EXTENSION_IDENTITY.publisher, "TypeScriptTeam");
  assert.equal(EXTENSION_IDENTITY.name, "native-preview");
  assert.equal(
    vsixName("0.20260826.1", "darwin-arm64"),
    "tt-typescript-preview-0.20260826.1-darwin-arm64.vsix",
  );
});

test("the repository pin is readable the way the script reads it", () => {
  const rootPackageJson = readFileSync(new URL("../../package.json", import.meta.url), "utf8");
  const pin = pinnedTypeScript(rootPackageJson);
  // Whatever the pin is today, the derivation accepts it — the version
  // test above is what breaks when the pin's shape changes.
  assert.match(extensionVersionFor(pin, "20261217"), /^0\.\d{8}\.\d+$/);
  assert.throws(() => pinnedTypeScript("{}"), /pins no typescript/);
});

test("the tt extension's lookup knows the shipped identity", () => {
  const lookup = readFileSync(
    new URL("../../editors/vscode/client/src/contentMapper.ts", import.meta.url),
    "utf8",
  );
  assert.match(lookup, /TypeScriptTeam\.native-preview/);
});
