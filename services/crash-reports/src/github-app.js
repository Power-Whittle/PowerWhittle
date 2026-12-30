// Signing in to GitHub as the PowerWhittle Reports app, so a bug report's issue (and its
// pictures' commits) show as the app's bot, not as the person whose token the relay held. The
// app is installed on both repositories; each call asks for a token that reaches one repository
// with one permission, as the two fine-grained tokens did: the pictures token writes only the
// pictures repository's contents, the issue token only BUG_REPO's issues.
//
// Secrets: BUG_APP_ID (the app's ID) and BUG_APP_KEY (its private key, the .pem GitHub gives,
// as it is). The installation is looked up from the repository, so it needs no secret.

const API = 'https://api.github.com';
/** Tokens last an hour; one is asked for again this long before it runs out. */
const SPARE_MS = 5 * 60 * 1000;
/** Tokens made, by app, repository and permission: a report doesn't need a new one each time. */
const made = new Map();

/** Forgets the tokens made (for tests). */
export const forgetAppTokens = () => made.clear();

/** Whether the relay signs in as the app. */
export const usesApp = (env) => Boolean(env.BUG_APP_ID && env.BUG_APP_KEY);

const base64url = (bytes) => btoa(String.fromCharCode(...bytes)).replace(/=+$/, '').replace(/\+/g, '-').replace(/\//g, '_');
const text64url = (text) => base64url(new TextEncoder().encode(text));

/** DER length bytes. */
function derLength(n) {
  if (n < 0x80) return [n];
  const bytes = [];
  for (let v = n; v > 0; v >>= 8) bytes.unshift(v & 0xff);
  return [0x80 | bytes.length, ...bytes];
}

/** A PKCS#1 RSA key (GitHub's "BEGIN RSA PRIVATE KEY") wrapped as PKCS#8, which WebCrypto reads. */
function pkcs1ToPkcs8(pkcs1) {
  const algorithm = [0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00];
  const octets = [0x04, ...derLength(pkcs1.length), ...pkcs1];
  const inner = [0x02, 0x01, 0x00, ...algorithm, ...octets];
  return new Uint8Array([0x30, ...derLength(inner.length), ...inner]);
}

/** The app's private key from its PEM text, PKCS#1 or PKCS#8. */
async function signingKey(pem) {
  const pkcs1 = /BEGIN RSA PRIVATE KEY/.test(pem);
  const body = pem.replace(/-----[^-]+-----/g, '').replace(/\s+/g, '');
  const der = Uint8Array.from(atob(body), (c) => c.charCodeAt(0));
  return crypto.subtle.importKey(
    'pkcs8', pkcs1 ? pkcs1ToPkcs8(der) : der,
    { name: 'RSASSA-PKCS1-v1_5', hash: 'SHA-256' }, false, ['sign'],
  );
}

/** The app's own short sign-in (a JWT, ten minutes at most), made at `now`. */
export async function appJwt(env, now) {
  const at = Math.floor(now.getTime() / 1000);
  // a minute back, for a clock a little ahead of GitHub's
  const claims = { iat: at - 60, exp: at + 9 * 60, iss: String(env.BUG_APP_ID) };
  const unsigned = `${text64url(JSON.stringify({ alg: 'RS256', typ: 'JWT' }))}.${text64url(JSON.stringify(claims))}`;
  const signature = await crypto.subtle.sign('RSASSA-PKCS1-v1_5', await signingKey(env.BUG_APP_KEY), new TextEncoder().encode(unsigned));
  return `${unsigned}.${base64url(new Uint8Array(signature))}`;
}

async function call(env, method, path, auth, body) {
  const fetcher = env.GITHUB_FETCH ?? fetch;
  const r = await fetcher(`${API}${path}`, {
    method,
    headers: {
      authorization: `Bearer ${auth}`,
      accept: 'application/vnd.github+json',
      'x-github-api-version': '2022-11-28',
      'user-agent': 'PowerWhittle-bug-relay',
      'content-type': 'application/json',
    },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const answer = await r.json().catch(() => ({}));
  if (!r.ok) {
    const e = new Error(`GitHub answered ${r.status} signing in as the app${answer.message ? `: ${answer.message}` : ''}`);
    e.status = r.status;
    throw e;
  }
  return answer;
}

/**
 * A token from the app for `repo` ("owner/name") with only `permissions` (such as
 * `{ issues: 'write' }`), made at `now`; one made before is used again until near its end.
 */
export async function appToken(env, repo, permissions, now) {
  const key = `${env.BUG_APP_ID}|${repo}|${JSON.stringify(permissions)}`;
  const kept = made.get(key);
  if (kept && kept.until - SPARE_MS > now.getTime()) return kept.token;
  const jwt = await appJwt(env, now);
  const { id } = await call(env, 'GET', `/repos/${repo}/installation`, jwt);
  const answer = await call(env, 'POST', `/app/installations/${id}/access_tokens`, jwt, {
    repositories: [repo.split('/')[1]],
    permissions,
  });
  made.set(key, { token: answer.token, until: Date.parse(answer.expires_at) });
  return answer.token;
}
