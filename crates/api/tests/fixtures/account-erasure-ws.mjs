import assert from "node:assert/strict";
import { readFileSync, unlinkSync } from "node:fs";
const path = process.argv[2];
const fixture = JSON.parse(readFileSync(path, "utf8"));
unlinkSync(path);
for (const url of fixture.urls) assert.equal(new URL(url).hostname, "127.0.0.1");
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
async function until(test, label) {
  const deadline = Date.now() + 10_000;
  while (Date.now() < deadline) { if (test()) return; await delay(20); }
  throw new Error(`timed out: ${label}`);
}
async function peer(url) {
  const socket = new WebSocket(url.replace("http:", "ws:") + "/v1/ws");
  const messages = [];
  socket.addEventListener("message", event => messages.push(JSON.parse(event.data)));
  await until(() => socket.readyState === WebSocket.OPEN, "open");
  socket.send(JSON.stringify({type:"Hello",token:fixture.token,lang:"en"}));
  return {socket,messages};
}
const a = await peer(fixture.urls[0]);
const b = await peer(fixture.urls[1]);
try {
  await until(() => a.messages.some(m => m.type === "Hello") && b.messages.some(m => m.type === "Hello"), "authenticated sessions");
  const response = await fetch(fixture.urls[0] + "/v1/me", {
    method:"DELETE", headers:{authorization:`Bearer ${fixture.token}`,"content-type":"application/json"},
    body:JSON.stringify({current_password:"public-test-password",confirm:true}),
  });
  assert.equal(response.status,200);
  assert.equal((await response.json()).deleted,true);
  await until(() => a.socket.readyState === WebSocket.CLOSED && b.socket.readyState === WebSocket.CLOSED, "both instances revoke sessions");
  for (const url of fixture.urls) assert.equal((await fetch(url + "/v1/me", {headers:{authorization:`Bearer ${fixture.token}`}})).status,401);
  const old = await peer(fixture.urls[1]);
  try {
    await until(() => old.messages.some(m => m.type === "Error" && m.code === "Unauthorized"), "old credential rejected");
    assert.equal(old.messages.some(m => m.type === "Hello"),false);
  } finally { old.socket.close(); }
  console.log("Both authenticated WebSockets closed; HTTP and reconnect credentials rejected.");
} finally { a.socket.close(); b.socket.close(); }
