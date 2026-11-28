import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
assert.ok(fixture.requests.length > 0);
function send(url, token) {
  return fetch(url + "/v1/me", {
    method: "DELETE",
    headers: { authorization: "Bearer " + token, "content-type": "application/json" },
    body: JSON.stringify({ current_password: "public-test-password", confirm: true }),
    signal: AbortSignal.timeout(20000),
  });
}
await Promise.all(fixture.requests.map(async ({ url, token, status, error, lose_reply }) => {
  if (lose_reply) {
    let resolve, reject;
    const forwarded = new Promise((ok, fail) => { resolve = ok; reject = fail; });
    const proxy = createServer(async (_request, response) => {
      try {
        const upstream = await send(url, token);
        assert.equal(upstream.status, 200);
        assert.equal((await upstream.json()).deleted, true);
        resolve();
      } catch (error) {
        reject(error);
      } finally {
        response.destroy();
      }
    });
    await new Promise((resolve, reject) => {
      proxy.once("error", reject);
      proxy.listen(0, "127.0.0.1", resolve);
    });
    try {
      await Promise.all([
        assert.rejects(send("http://127.0.0.1:" + proxy.address().port, token)),
        forwarded,
      ]);
    } finally {
      await new Promise(resolve => proxy.close(resolve));
    }
    return;
  }
  const response = await send(url, token);
  const body = await response.json();
  assert.equal(response.status, status, JSON.stringify(body));
  if (error) assert.equal(body.error, error);
  else assert.equal(body.deleted, true);
}));
for (const { url, token } of fixture.revoked ?? []) {
  const response = await fetch(url + "/v1/me", {
    headers: { authorization: "Bearer " + token },
    signal: AbortSignal.timeout(10000),
  });
  assert.equal(response.status, 401);
}
console.log(JSON.stringify({
  requests: fixture.requests.length, revoked: fixture.revoked?.length ?? 0,
  lostReplies: fixture.requests.filter(request => request.lose_reply).length,
}));
