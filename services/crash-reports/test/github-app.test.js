import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { createVerify, generateKeyPairSync } from 'node:crypto';
import { d1 } from './d1-shim.js';
import { handle } from '../src/index.js';
import { appJwt, appToken, forgetAppTokens } from '../src/github-app.js';

const now = new Date('2026-12-30T10:00:00Z');
const PNG = Buffer.from([0x89, 0x50, 0x4e, 0x47]).toString('base64');
// the key as GitHub hands it out: PKCS#1, "BEGIN RSA PRIVATE KEY"
const { privateKey, publicKey } = generateKeyPairSync('rsa', { modulusLength: 2048 });
const PEM = privateKey.export({ type: 'pkcs1', format: 'pem' });

const fromJwt = (part) => JSON.parse(Buffer.from(part, 'base64url').toString());
const signedByApp = (jwt) => {
  const [head, claims, signature] = jwt.split('.');
  return createVerify('RSA-SHA256').update(`${head}.${claims}`).verify(publicKey, Buffer.from(signature, 'base64url'));
};

/** A pretend GitHub: the app installed on both repositories, a token for each ask. */
function fakeGitHub() {
  const calls = [];
  let tokens = 0;
  const fetch = async (url, init) => {
    const body = init.body ? JSON.parse(init.body) : undefined;
    const auth = init.headers.authorization.replace(/^Bearer /, '');
    calls.push({ url, method: init.method, auth, body });
    const answer = (status, json) => new Response(JSON.stringify(json), { status });
    if (url.endsWith('/installation')) {
      return signedByApp(auth) ? answer(200, { id: 77 }) : answer(401, { message: 'A JSON web token could not be decoded' });
    }
    if (url.endsWith('/app/installations/77/access_tokens')) {
      if (!signedByApp(auth)) return answer(401, { message: 'bad JWT' });
      tokens += 1;
      return answer(201, { token: `app-token-${tokens}`, expires_at: '2026-12-30T11:00:00Z' });
    }
    if (url.includes('/contents/')) return answer(201, { content: { html_url: 'https://github.com/pw/pics/blob/main/x.png' } });
    return answer(201, { html_url: 'https://github.com/pw/app/issues/42' });
  };
  return { calls, fetch };
}

const env = (gh, over = {}) => ({
  DB: d1('schema.sql'), POW_BITS: '0', BUG_APP_ID: '123456', BUG_APP_KEY: PEM, BUG_REPO: 'pw/app',
  BUG_PICTURE_REPO: 'pw/pics', GITHUB_FETCH: gh.fetch, ...over,
});
const bug = { title: 'Apply does nothing', text: 'Clicked Apply.', install_id: 'install-0001-abcd', pictures: [{ name: 's.png', data: PNG }] };
const send = (e, at = now) => handle(new Request('https://w.example/v1/bug', {
  method: 'POST', headers: { 'content-type': 'application/json', 'cf-connecting-ip': '' }, body: JSON.stringify(bug),
}), e, at);

beforeEach(forgetAppTokens);

test("the app's sign-in is a JWT signed with its key, naming the app, ten minutes at most", async () => {
  const jwt = await appJwt({ BUG_APP_ID: '123456', BUG_APP_KEY: PEM }, now);
  assert.ok(signedByApp(jwt));
  const [head, claims] = jwt.split('.').map((p, i) => (i < 2 ? fromJwt(p) : p));
  assert.deepEqual(head, { alg: 'RS256', typ: 'JWT' });
  assert.equal(claims.iss, '123456');
  const at = now.getTime() / 1000;
  assert.ok(claims.iat <= at && claims.exp > at && claims.exp - claims.iat <= 600);
});

test('a PKCS#8 key works too', async () => {
  const pem = privateKey.export({ type: 'pkcs8', format: 'pem' });
  assert.ok(signedByApp(await appJwt({ BUG_APP_ID: '1', BUG_APP_KEY: pem }, now)));
});

test('with the app set up, the issue and the pictures go in as the app, each token for one repository', async () => {
  const gh = fakeGitHub();
  const r = await send(env(gh));
  assert.equal(r.status, 201);
  const asks = gh.calls.filter((c) => c.url.endsWith('/access_tokens'));
  assert.deepEqual(asks.map((c) => c.body), [
    { repositories: ['pics'], permissions: { contents: 'write' } },
    { repositories: ['app'], permissions: { issues: 'write' } },
  ]);
  const picture = gh.calls.find((c) => c.url.includes('/contents/'));
  const issue = gh.calls.find((c) => c.url.endsWith('/repos/pw/app/issues'));
  assert.equal(picture.auth, 'app-token-1');
  assert.equal(issue.auth, 'app-token-2');
});

test('the app is used even when the old tokens are still set', async () => {
  const gh = fakeGitHub();
  await send(env(gh, { BUG_TOKEN: 'person-token', BUG_PICTURE_TOKEN: 'person-pictures' }));
  assert.ok(!gh.calls.some((c) => c.auth.startsWith('person')), 'no call is made as the person');
});

test("a token is used again until near its end, then a new one is asked for", async () => {
  const gh = fakeGitHub();
  const e = env(gh);
  const first = await appToken(e, 'pw/app', { issues: 'write' }, now);
  assert.equal(await appToken(e, 'pw/app', { issues: 'write' }, new Date('2026-12-30T10:40:00Z')), first);
  assert.notEqual(await appToken(e, 'pw/app', { issues: 'write' }, new Date('2026-12-30T10:56:00Z')), first);
});

test('a wrong key is refused by GitHub, and the report is not counted as filed', async () => {
  const other = generateKeyPairSync('rsa', { modulusLength: 2048 }).privateKey.export({ type: 'pkcs1', format: 'pem' });
  const r = await send(env(fakeGitHub(), { BUG_APP_KEY: other }));
  assert.equal(r.status, 502);
  assert.match((await r.json()).error, /signing in as the app/);
});

test('with neither the app nor both tokens, bug reports are not set up', async () => {
  const r = await send(env(fakeGitHub(), { BUG_APP_ID: undefined, BUG_TOKEN: 'only-one' }));
  assert.equal(r.status, 503);
});
