import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(import.meta.url);
const update = require("../gui/update.js");

const root = resolve(import.meta.dir, "..", "..");
const manifestBytes = new Uint8Array(readFileSync(resolve(root, "plugin-update.json")));
const signatureBytes = new Uint8Array(readFileSync(resolve(root, "plugin-update.json.sig")));

describe("plugin updater", () => {
    test("sha256 matches Node vectors", () => {
        expect(update.sha256Hex("")).toBe("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        expect(update.sha256Hex("abc")).toBe("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        expect(update.sha256Hex("a".repeat(1000))).toBe("41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    });

    test("version comparison", () => {
        expect(update.compareVersions("0.7.3", "0.7.2")).toBe(1);
        expect(update.compareVersions("0.7.2", "0.7.2")).toBe(0);
        expect(update.compareVersions("0.6.9", "0.7.2")).toBe(-1);
        expect(update.parseVersion("v0.7.2")).toBeNull();
        expect(update.parseVersion("0.7.2.1")).toBeNull();
    });

    test("verifies the signed repository manifest and rejects tampering", () => {
        const verified = update.verifySignedManifest(manifestBytes, signatureBytes);
        expect(verified.ok).toBe(true);
        expect(verified.manifest.version).toBe(update.VERSION);
        expect(verified.manifest.archive).toBe(`opencode-infinite-plugin-${update.VERSION}.zip`);

        const tamperedManifest = new Uint8Array(manifestBytes);
        tamperedManifest[10] ^= 1;
        expect(update.verifySignedManifest(tamperedManifest, signatureBytes).ok).toBe(false);

        const tamperedSignature = new Uint8Array(signatureBytes);
        tamperedSignature[0] = tamperedSignature[0] === 65 ? 66 : 65;
        expect(update.verifySignedManifest(manifestBytes, tamperedSignature).ok).toBe(false);
        expect(update.verifySignedManifest(manifestBytes, new Uint8Array(0)).ok).toBe(false);
    });

    test("update check offers only a newer verified manifest", async () => {
        const http = {
            async FetchAsync(request: { url: string }) {
                if (request.url === update.MANIFEST_URL) return { ok: true, status: 200, bytes: manifestBytes };
                if (request.url === update.SIGNATURE_URL) return { ok: true, status: 200, bytes: signatureBytes };
                return { ok: false, status: 404 };
            },
        };
        const same = await update.checkForUpdate(http, update.VERSION);
        expect(same.ok).toBe(true);
        expect(same.available).toBe(false);

        const older = await update.checkForUpdate(http, "0.0.1");
        expect(older.ok).toBe(true);
        expect(older.available).toBe(true);
        expect(older.available && older.sha256).toBe(verifiedSha());

        const badHttp = {
            async FetchAsync(request: { url: string }) {
                if (request.url === update.MANIFEST_URL) return { ok: true, status: 200, bytes: manifestBytes };
                return { ok: true, status: 200, bytes: new Uint8Array(Buffer.from("AAAA")) };
            },
        };
        const bad = await update.checkForUpdate(badHttp, "0.0.1");
        expect(bad.ok).toBe(false);
    });

    test("update script embeds only validated version and checksum", () => {
        const hash = "a".repeat(64);
        const script = update.buildUpdateScript("0.7.3", hash);
        expect(script).toContain("$version='0.7.3'");
        expect(script).toContain(`$want='${hash}'`);
        expect(script).toContain("opencode-infinite-plugin-0.7.3.zip");
        expect(script).toContain("-SkipBuild");
        expect(script).toContain("Set-PluginRegistration (Join-Path $stage 'plugin')");
        expect(script).toContain("Previous '+$version+' folder is in use; installing to '+$stage");
        expect(script).not.toContain("install-release.ps1");
        expect(() => update.buildUpdateScript("0.7.3'; calc", hash)).toThrow();
        expect(() => update.buildUpdateScript("0.7.3", "not-a-hash")).toThrow();
    });
});

function verifiedSha(): string {
    const verified = update.verifySignedManifest(manifestBytes, signatureBytes);
    return verified.manifest.sha256;
}
