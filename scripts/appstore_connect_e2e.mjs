// App Store Connect emulator E2E: starts @emulates/app-store-connect on 4300, signs a real ES256 JWT,
// creates a beta tester and reads it back. Run on the machine where the package is installed:
//   APPSTORE_DIR=/home/mabza/tools/appstore node scripts/appstore_connect_e2e.mjs
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";

const require = createRequire((process.env.APPSTORE_DIR || process.cwd()) + "/");
const serverModule = await import(pathToFileURL(require.resolve("@emulates/app-store-connect/server")).href);
const jose = await import(pathToFileURL(require.resolve("jose")).href);

const PORT = Number(process.env.APPSTORE_PORT || 4300);
const pair = await crypto.subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, true, ["sign", "verify"]);
const pub = await crypto.subtle.exportKey("jwk", pair.publicKey);
const priv = await crypto.subtle.exportKey("jwk", pair.privateKey);
delete priv.key_ops;
const server = await serverModule.createServer({
  port: PORT,
  host: "0.0.0.0",
  keys: [{ id: "mock-key", issuer: "mock-issuer", role: "ADMIN", publicKey: pub }],
});
const key = await jose.importJWK(priv, "ES256");
const jwt = await new jose.SignJWT({})
  .setProtectedHeader({ alg: "ES256", kid: "mock-key", typ: "JWT" })
  .setIssuer("mock-issuer")
  .setAudience("appstoreconnect-v1")
  .setIssuedAt()
  .setExpirationTime("10m")
  .sign(key);
const base = `http://127.0.0.1:${PORT}`;
const headers = { Authorization: `Bearer ${jwt}`, "Content-Type": "application/json" };
const apps = await fetch(base + "/v1/apps", { headers });
if (apps.status !== 200) throw new Error(`apps ${apps.status}: ${await apps.text()}`);
const email = `fullapp-tester-${Date.now()}@example.com`;
const created = await fetch(base + "/v1/betaTesters", {
  method: "POST",
  headers,
  body: JSON.stringify({ data: { type: "betaTesters", attributes: { email, firstName: "FullApp", lastName: "Tester" } } }),
});
if (created.status !== 201) throw new Error(`tester ${created.status}: ${await created.text()}`);
const list = await fetch(base + "/v1/betaTesters", { headers });
const text = await list.text();
if (list.status !== 200 || !text.includes(email)) throw new Error(`list ${list.status}: ${text}`);
console.log("PASS App Store Connect (ES256 JWT, beta tester create/read)");
await server.close();
