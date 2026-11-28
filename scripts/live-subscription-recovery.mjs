import assert from "node:assert/strict";
import { readFileSync, unlinkSync } from "node:fs";
import { execFileSync } from "node:child_process";

const fixture = JSON.parse(readFileSync(process.argv[2], "utf8"));
unlinkSync(process.argv[2]);
const docker = (...args) => execFileSync("docker", args, { encoding: "utf8" }).trim();
const container = JSON.parse(docker("inspect", fixture.container))[0];
assert.equal(container.Config.Labels["codex.task"], "live_recovery_test", "faults require an owned disposable container");
assert.equal(new URL(fixture.redis_url).port, container.NetworkSettings.Ports["6379/tcp"][0].HostPort);
const redis = (...args) => docker("exec", fixture.container, "redis-cli", "--raw", ...args);
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
async function until(predicate, description) {
  const deadline = Date.now() + 15_000;
  while (Date.now() < deadline) {
    const value = predicate();
    if (value) return value;
    await delay(20);
  }
  throw new Error(`timed out: ${description}`);
}
async function peer(url, token) {
  const socket = new WebSocket(url.replace("http:", "ws:") + "/v1/ws");
  const peer = { socket, frames: [], token: null };
  socket.addEventListener("message", event => {
    const frame = JSON.parse(event.data);
    peer.frames.push(frame);
    if (frame.type === "Synchronized") peer.token = frame.sync_token;
    if (frame.type === "SyncStatus" && frame.state === "synchronizing") socket.send(JSON.stringify({ type: "Resync" }));
  });
  await until(() => socket.readyState === WebSocket.OPEN, "socket open");
  socket.send(JSON.stringify({ type: "Hello", token, lang: "en" }));
  await until(() => peer.token, "initial snapshot");
  peer.send = (message, syncToken = peer.token) => socket.send(JSON.stringify({ ...message, sync_token: syncToken }));
  peer.after = () => {
    const index = peer.frames.length;
    return predicate => until(() => peer.frames.slice(index).find(predicate), "WebSocket frame");
  };
  return peer;
}
const isSnapshot = frame => frame.type === "MatchStarted";
const isReady = frame => frame.type === "Synchronized";
const snapshots = peer => peer.frames.filter(frame => frame.type === "MatchStarted" || frame.type === "State");
function privacy(frame, seat) {
  assert.equal(frame.state.view.viewer, seat);
  assert.ok(Array.isArray(frame.state.view.players[seat].hand.Owned));
  assert.ok("Hidden" in frame.state.view.players[1 - seat].hand);
  assert.ok(!("Owned" in frame.state.view.players[1 - seat].hand));
  assert.ok(!JSON.stringify(frame).includes(seat === 0 ? '"BT1-011"' : '"BT1-010"'), "opponent private card stays hidden");
}
const host = await peer(fixture.urls[0], fixture.tokens[0]);
const guest = await peer(fixture.urls[1], fixture.tokens[1]);
const outsider = await peer(fixture.urls[1], fixture.tokens[2]);
try {
  privacy(snapshots(host).at(-1), 0);
  privacy(snapshots(guest).at(-1), 1);
  assert.equal((await fetch(fixture.urls[1] + "/healthz")).status, 200);
  const recovering = guest.after();
  assert.equal(redis("CLIENT", "KILL", "ID", fixture.guest_subscriber), "1");
  await recovering(frame => frame.type === "SyncStatus" && frame.state === "reconnecting");
  assert.equal((await fetch(fixture.urls[1] + "/healthz")).status, 503);
  const hostAdvanced = host.after();
  host.send({ type: "Act", room_id: fixture.room_id, action: { PlayFromHand: { player: 0, idx: 0 } } });
  await hostAdvanced(frame => frame.type === "State" && frame.nonce === 2);
  const restored = await recovering(frame => isSnapshot(frame) && frame.nonce === 2);
  await recovering(isReady);
  privacy(restored, 1);
  assert.equal(restored.state.view.memory, 4);
  assert.equal(restored.state.view.players[0].battle.length, 1);
  assert.equal(restored.state.board_base_seq, 0);
  assert.equal((restored.state.events ?? []).length, 0);
  assert.equal((await fetch(fixture.urls[1] + "/healthz")).status, 200);

  const oldToken = host.token;
  let refreshed = host.after();
  host.send({ type: "Resync" });
  await refreshed(isReady);
  assert.notEqual(host.token, oldToken);
  refreshed = host.after();
  host.send({ type: "Act", room_id: fixture.room_id, action: { PlayFromHand: { player: 0, idx: 0 } } }, oldToken);
  await refreshed(frame => frame.type === "Error" && frame.code === "Conflict");
  const unchanged = await refreshed(isSnapshot);
  await refreshed(isReady);
  assert.equal(unchanged.nonce, 2);
  assert.equal(unchanged.state.view.players[0].battle.length, 1);
  assert.equal(unchanged.state.view.memory, 4);

  const outsiderReady = outsider.after();
  outsider.send({ type: "Resync" });
  await outsiderReady(isReady);
  const denied = outsider.after();
  outsider.send({ type: "Act", room_id: fixture.room_id, action: "Pass" });
  await denied(frame => frame.type === "Error" && frame.code === "NotInRoom");
  outsider.send({ type: "Resync" });
  await denied(isReady);
  assert.equal(snapshots(outsider).length, 0);

  const list = redis("CLIENT", "LIST", "TYPE", "pubsub");
  const guestId = list.split("\n").map(line => line.match(/\bid=(\d+)/)?.[1]).find(id => id && id !== fixture.host_subscriber);
  assert.ok(guestId);
  const ending = guest.after();
  assert.equal(redis("CLIENT", "KILL", "ID", guestId), "1");
  await ending(frame => frame.type === "SyncStatus" && frame.state === "reconnecting");
  host.send({ type: "LeaveMatch", room_id: fixture.room_id });
  const verdict = await ending(frame => isSnapshot(frame) && frame.state.result != null);
  privacy(verdict, 1);
  assert.deepEqual(verdict.state.result, { kind: "win", player: 1 });
  assert.equal(verdict.nonce, 3);
  assert.equal((await ending(isReady)).room_id, null);
  console.log(JSON.stringify({ twoNodes: true, latestNonce: verdict.nonce, missedVerdictRecovered: true,
    rejectedRetiredInput: true, seatPrivacy: true, outsiderRejected: true, healthRecovers: true }));
} finally {
  for (const peer of [host, guest, outsider]) peer.socket.close();
}
