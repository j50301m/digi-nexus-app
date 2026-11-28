import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(0, "utf8"));
let stage = "initial connection";
const timeout = setTimeout(() => { throw new Error(`service recovery controls timed out at ${stage}`); }, 24_000);
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));

async function until(check) {
  while (true) {
    const value = check();
    if (value) return value;
    await delay(10);
  }
}

async function connect(seat, acknowledge = true) {
  const ws = new WebSocket(fixture.url);
  const frames = [];
  ws.addEventListener("message", event => frames.push(JSON.parse(event.data)));
  await until(() => ws.readyState === WebSocket.OPEN);
  ws.send(JSON.stringify({ type: "Hello", token: fixture.tokens[seat], lang: "en" }));
  const synced = await until(() => frames.find(frame => frame.type === "Synchronized"));
  const board = frames.find(frame => frame.type === "MatchStarted");
  assert.equal(board.nonce, fixture.version);
  assert.equal(board.state.match_id, fixture.match);
  assert.equal(board.state.view.viewer, seat);
  assert.ok("Hidden" in board.state.view.players[1 - seat].hand);
  const ready = () => ws.send(JSON.stringify({
    type: "RecoveryReady", room_id: fixture.room, sync_token: synced.sync_token,
  }));
  if (acknowledge) ready();
  return { ws, frames, sync: synced.sync_token, ready, board };
}

const hasPhase = (peer, phase) => peer.frames.some(frame => frame.type === "RoomState" && frame.room.phase === phase);
const first = await connect(0);
assert.ok(hasPhase(first, "Recovering"));
first.ws.send(JSON.stringify({ type: "Act", room_id: fixture.room, action: "Pass", sync_token: first.sync }));
stage = "blocked first player input";
await until(() => first.frames.find(frame => frame.type === "Error" && frame.code === "MatchNotFound"));
first.ws.close();
await until(() => first.ws.readyState === WebSocket.CLOSED);
stage = "second player synchronization";
const second = await connect(1);
assert.ok(hasPhase(second, "Recovering"));
assert.equal(hasPhase(second, "InGame"), false);
const returned = await connect(0, false);
returned.ws.send(JSON.stringify({ type: "Act", room_id: fixture.room, action: "Pass", sync_token: returned.sync }));
await until(() => returned.frames.find(frame => frame.type === "Error" && frame.code === "MatchNotFound"));
assert.equal(hasPhase(second, "InGame"), false);
returned.ws.send(JSON.stringify({ type: "RecoveryReady", room_id: fixture.room, sync_token: first.sync }));
returned.ws.send(JSON.stringify({ type: "RecoveryReady", room_id: "unrelated-room", sync_token: returned.sync }));
const afterInvalid = returned.frames.length;
returned.ws.send(JSON.stringify({ type: "Act", room_id: fixture.room, action: "Pass", sync_token: returned.sync }));
await until(() => returned.frames.slice(afterInvalid).some(frame => frame.type === "Error" && frame.code === "MatchNotFound"));
assert.equal(hasPhase(second, "InGame"), false);
returned.ready();
stage = "simultaneous readiness";
await until(() => hasPhase(second, "InGame") && hasPhase(returned, "InGame"));
const actor = returned.board.state.to_act === 0 ? returned : second;
const action = actor.board.state.legal_actions[0];
assert.ok(action, "retained actor has a legal operation");
actor.ws.send(JSON.stringify({ type: "Act", room_id: fixture.room, action, sync_token: actor.sync }));
stage = "first input after resume";
await until(() => [returned, second].every(peer => peer.frames.some(frame =>
  frame.type === "State" && frame.nonce === fixture.version + 1,
)));
second.ws.close();
returned.ws.close();
clearTimeout(timeout);
