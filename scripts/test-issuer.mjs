// An invented authorization server for `scripts/container.sh`. It listens on ADDRESS over HTTPS with the
// certificate in FOLDER, writes its port and a token to FOLDER, and runs until it is stopped.
//
// usage: node scripts/test-issuer.mjs FOLDER ADDRESS HOST AUDIENCE
import { generateKeyPairSync, sign } from 'node:crypto';
import { readFileSync, renameSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:https';
import { join } from 'node:path';

const [folder, address, host, audience] = process.argv.slice(2);
const { publicKey, privateKey } = generateKeyPairSync('ec', { namedCurve: 'P-256' });
const jwk = { ...publicKey.export({ format: 'jwk' }), kid: 'test', use: 'sig', alg: 'ES256' };
const tls = { cert: readFileSync(join(folder, 'issuer.pem')), key: readFileSync(join(folder, 'issuer.key')) };
let issuer;

const server = createServer(tls, (request, response) => {
  const pages = {
    '/.well-known/oauth-authorization-server': { issuer, jwks_uri: `${issuer}/keys` },
    '/keys': { keys: [jwk] },
  };
  const page = pages[request.url];
  response.writeHead(page ? 200 : 404, { 'Content-Type': 'application/json' }).end(JSON.stringify(page ?? {}));
});
server.listen(0, address, () => {
  issuer = `https://${host}:${server.address().port}`;
  const part = (value) => Buffer.from(JSON.stringify(value)).toString('base64url');
  const claims = { iss: issuer, aud: audience, sub: 'ana', exp: Math.floor(Date.now() / 1000) + 3600 };
  const text = `${part({ alg: 'ES256', kid: 'test', typ: 'at+jwt' })}.${part(claims)}`;
  const signature = sign('sha256', Buffer.from(text), { key: privateKey, dsaEncoding: 'ieee-p1363' });
  writeFileSync(join(folder, 'token'), `${text}.${signature.toString('base64url')}`);
  // Last, and in one step, because the caller waits for this file.
  writeFileSync(join(folder, 'address.new'), issuer);
  renameSync(join(folder, 'address.new'), join(folder, 'address'));
});
