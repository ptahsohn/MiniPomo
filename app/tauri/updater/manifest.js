// Writes latest.json for the in-app updater (see pack.sh), after checking the
// archive's signature the way an installed copy will. A release signed with the
// wrong key would otherwise only fail on people's Macs.
const crypto = require("crypto");
const fs = require("fs");
const path = require("path");

/** Throws unless `signature` is `pubkey`'s signature of `data` (minisign). */
function verify(data, signature, pubkey) {
  const line = (text, n) =>
    Buffer.from(
      Buffer.from(text, "base64").toString().split("\n")[n],
      "base64"
    );
  const key = line(pubkey, 1);
  const sig = line(signature, 1);
  if (key.length !== 42 || sig.length !== 74)
    throw new Error("The public key or the signature is malformed.");
  if (!key.subarray(2, 10).equals(sig.subarray(2, 10)))
    throw new Error("The signature was made with a different key.");
  // "ED" signs a hash of the file; "Ed" signs the file itself.
  const signed =
    sig.subarray(0, 2).toString() === "ED"
      ? crypto.createHash("blake2b512").update(data).digest()
      : data;
  const publicKey = crypto.createPublicKey({
    key: Buffer.concat([
      Buffer.from("302a300506032b6570032100", "hex"),
      key.subarray(10),
    ]),
    format: "der",
    type: "spki",
  });
  if (!crypto.verify(null, signed, publicKey, sig.subarray(10)))
    throw new Error("The signature does not match the archive.");
}

function main([archive, version, url, out]) {
  const pubkey =
    process.env.PUBKEY ||
    require(path.join(__dirname, "../tauri.conf.json")).plugins.updater
      .pubkey;
  if (!pubkey)
    throw new Error("tauri.conf.json has no updater public key.");
  const data = fs.readFileSync(archive);
  const signature = fs.readFileSync(`${archive}.sig`, "utf8").trim();
  verify(data, signature, pubkey);
  const manifest = {
    version,
    pub_date: new Date().toISOString(),
    // Not part of the updater's format; the app shows it before downloading.
    size: data.length,
    platforms: { "darwin-aarch64": { signature, url } },
  };
  fs.writeFileSync(out, JSON.stringify(manifest, null, 2) + "\n");
}

main(process.argv.slice(2));
