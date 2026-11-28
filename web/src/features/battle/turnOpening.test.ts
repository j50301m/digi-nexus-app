import { expect, it } from "vitest";
import i18n from "../../i18n";
import { describeEvent } from "./format";
import { createPresentationPlanner } from "./presentationPlan";

it.each([
  ["en", "Turn-start processing met the turn-end conditions.", "Turn-end conditions no longer apply; the turn continues."],
  ["ja", "ターン開始時の処理後、ターン終了条件を満たしました。", "ターン終了条件を満たさなくなったため、同じターンを続けます。"],
  ["zh-Hant", "回合開始處理後已符合回合結束條件", "回合結束條件已解除，繼續這個回合"],
  ["zh-Hans", "回合开始处理后已满足回合结束条件", "回合结束条件已解除，继续本回合"],
])("%s explains an early end and its postponement in the log only", async (lang, early, resumed) => {
  await i18n.changeLanguage(lang);
  for (const viewer of [0, 1]) {
    const ctx = { cards: {}, iidTop: new Map<number, string>(), viewer, t: i18n.t, lang };
    expect(describeEvent({ TurnEndBeforeUnsuspend: { player: 0 } }, ctx).text).toBe(early);
    expect(describeEvent({ TurnEndPostponed: { player: 0 } }, ctx).text).toBe(resumed);
  }
  const planner = createPresentationPlanner();
  for (const event of [
    { TurnEndBeforeUnsuspend: { player: 0 } },
    { TurnEndPostponed: { player: 0 } },
  ]) {
    expect(planner.plan({ events: [event], gated: false, viewer: 0, viewerOwnsIid: () => false })).toEqual([]);
  }
});
