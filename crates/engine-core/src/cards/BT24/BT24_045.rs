//! BT24-045 Ogremon（オーガモン） — Digimon / Green·Purple / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Demon]/[Titan]/[TS].
//! Digivolve: Green·Purple Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Demon]/[TS] trait: Cost 2 (trait OR =
//!   two lines).
//! [Effect]
//!   When this card is trashed from the hand, if you have 5 or fewer cards in your hand, ＜Draw 1＞.
//!   [On Play] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, suspend 1 of your
//!     opponent's Digimon. It can't unsuspend in their next unsuspend phase.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When your hand is trashed from, this [Demon] or [Titan] trait
//!     Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the
//!     digivolution cost reduced by 1.
//! [Security] (none)
//! Q&A: Q5634 — the official answer text is empty in the scrape (data-quality note). Q5635 — the
//!   "5 or fewer cards in your hand" is read at the ACTUAL activation timing (a live post-trash
//!   read, not a snapshot — the pending model reads `ctx.game` at resolution ✓).
//!
//! References: §15-14-1, §15-7.

use crate::cards::card_bt24_009::titan_hand_trashed_digivolve;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_045::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt24_045::TRASH_GATE;
use crate::decision::prompt::catalog::bt24_045::TRASH_PICK;

/// Box 1 (the M5 self-in-trash reactor): when this card is trashed from your hand, if your hand
/// is 5 or fewer (live at activation, Q5635), ＜Draw 1＞.
fn self_trashed_draw(ctx: &Ctx) -> RunResult {
    let Event::HandTrashedByEffect { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let hand_le5 = ctx.game.hand_len(ctx.controller) <= 5;
    if !hand_le5 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// Box 2 `[On Play]/[When Attacking][OPT]`: by trashing 1 hand card, suspend 1 opponent Digimon +
/// it skips its owner's next unsuspend phase.
const TRASH_TO_SUSPEND_LOCK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let has_hand = !ctx.game.own_hand().is_empty();
        if !has_hand {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            if let Some(t) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
            {
                ops.push(Op::Suspend { iid: t.clone() });
                ops.push(Op::SkipNextUnsuspend { iid: t });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-045",
    name: "オーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Demon]/[TS] trait: trait OR = two lines.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["鬼人型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn]",
                "【登場時】【アタック時】[ターンに1回]",
                "【登場時】【攻擊時】［每回合1次］",
                "【登场时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, suspend 1 of your opponent's Digimon. It can't unsuspend in their next unsuspend phase.",
                "【登場時】【アタック時】[ターンに1回]自分の手札1枚を破棄することで、相手のデジモン1体をレストさせる。次の相手のアクティブフェイズでは、そのデジモンはアクティブにならない。",
                "【登場時】【攻擊時】［每回合1次］廢除我方手牌1張，並使對方1隻數碼寶貝休息。在下一個對方活動階段，該數碼寶貝無法為活動狀態。",
                "【登场时】【攻击时】[每回合1次]可丢弃我方的1张手牌，并将对方的1只数码宝贝转换为休息状态。在下个对方的激活阶段中，该数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your hand is trashed from, this [Demon] or [Titan] trait Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the digivolution cost reduced by 1.",
                "【自分のターン】[ターンに1回]自分の手札が破棄されたとき、特徴に「鬼人型」/「タイタン族」を持つこのデジモンをトラッシュの「タイタモン」か特徴に「タイタン族」を持つデジモンカードに支払う進化コスト-1で進化できる。",
                "【我方回合】［每回合1次］我方手牌被廢除時，擁有「鬼人型」/「泰坦族」特徵的此數碼寶貝可以耗費進化消耗值-1進化成廢卡區的「泰坦獸」或擁有「泰坦族」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当我方的手牌被丢弃时，可以将拥有“鬼人型”/“泰坦族”特征的此数码宝贝以需支付的进化费用-1进化成废弃区中的“泰坦兽”或拥有“泰坦族”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from the hand, if you have 5 or fewer cards in your hand, ＜Draw 1＞.",
                "このカードが手札から破棄されたとき、自分の手札が5枚以下なら、≪1ドロー≫。",
                "這張卡片從手牌中被廢除時，若我方手牌在5張卡片以下，《1抽》。",
                "当此卡牌从手牌中被丢弃时，若我方持有的手牌不多于5张，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::TrashedByEffect,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_trashed_draw(ctx),
            },
        ),
        // [On Play][When Attacking][Once Per Turn]: ONE box under a SINGLE §15-14-1 OPT key via
        // `When::WhenPlayedOrAttacking` (M5,) — a play-then-attack turn activates it once.
        Effect::staged(
            When::WhenPlayedOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_TO_SUSPEND_LOCK_STAGES,
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| titan_hand_trashed_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A hand-trash driver: [Main] trash 1 chosen card from your own hand.
    fn trash_one(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        let indices = ctx.pick_cards(p, CardZone::Hand, 1, 1)?;
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashFromHand { player: p, indices },
        ]))
    }
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trasher",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_one(ctx),
        })],
        ..CardDef::EMPTY
    };
    // A [Titan] Lv.5 target for the inherited trash-digivolve; accepts a green Lv.4 host for
    // cost 3 (BT24-009 idiom — the inherited box shares `titan_hand_trashed_digivolve` verbatim).
    static TITAN5: CardDef = CardDef {
        number: "T-TITAN5",
        name: "Titan5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DEMON4: CardDef = CardDef {
        number: "T-DEMON4",
        name: "Demon4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DEMON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert_eq!(CARD.digivolve.len(), 4, "2 colour lines + 2 trait OR lines");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["鬼人型"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(3) && r.cost == 2)
        );
        // The inherited box reuses the shared M3 body owned in BT24-009.
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::HandTrashedByEffect && e.active_at == ActiveAt::Inherited)
        );
    }

    // Box 1: an own effect trashes Ogremon from the hand with ≤5 cards left → ＜Draw 1＞.
    #[test]
    fn trashed_from_hand_with_small_hand_draws() {
        let reg = Registry::new(vec![&CARD, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].hand = vec!["T-TRASH".into(), "BT24-045".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // §4-22: the Green option needs a green field Digimon/Tamer to be usable.
        g.players[0].battle.push(inst(30, &["T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The trasher's hand pick: index 0 = BT24-045 (the trasher already left the hand).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|t| t == "BT24-045"));
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "1 left after the trash + 1 drawn (hand ≤5 → ＜Draw 1＞)"
        );
        assert_eq!(c.players[0].deck.len(), 2, "the draw came from the deck");
    }

    // Q5635: with more than 5 cards left in hand at activation, no draw.
    #[test]
    fn q5635_no_draw_with_big_hand() {
        let reg = Registry::new(vec![&CARD, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        // 8 cards: after using the trasher (-1) and trashing Ogremon (-1), 6 remain — > 5.
        g.players[0].hand = vec![
            "T-TRASH".into(),
            "BT24-045".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // §4-22: the Green option needs a green field Digimon/Tamer to be usable.
        g.players[0].battle.push(inst(30, &["T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            6,
            "no draw — hand > 5 at activation"
        );
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // Box 2 [On Play]: pay 1 hand card → the opponent's Digimon suspends AND skips its next
    // unsuspend phase.
    #[test]
    fn on_play_trash_suspends_and_locks() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-045".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "the cost card was trashed");
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert!(opp.suspended, "suspended");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::SkipUnsuspend),
            "marked to skip the next unsuspend phase"
        );
    }

    // Box 2 is a §15-7 optional cost: with an empty hand the gate is not even offered.
    #[test]
    fn on_play_without_hand_card_not_offered() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-045".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("no hand card → the by-cost gate must not be offered")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let opp = &e.committed().players[1].battle[0];
        assert!(!opp.suspended, "nothing happened — the cost was unpayable");
    }

    // Box coverage: the inherited M3 box (effect[2], shared verbatim with BT24-009) —
    // an own effect trashes a hand card → the [Demon]-trait host may digivolve into the trash
    // [Titan] card at line cost 3 − 1 = 2.
    #[test]
    fn inherited_m3_hand_trash_digivolves_host_from_trash() {
        let reg = Registry::new(vec![&CARD, &DEMON4, &TITAN5, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        // Host: Demon4mon (a [Demon] Digimon) with Ogremon as its digivolution card.
        g.players[0]
            .battle
            .push(inst(1, &["BT24-045", "T-DEMON4"], false));
        g.players[0].hand = vec!["T-TRASH".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-TITAN5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TITAN5"),
            "the host digivolved into the trash [Titan] card"
        );
        assert_eq!(
            c.memory,
            6 - 2,
            "line cost 3 reduced by 1 → 2 paid (M3 discount)"
        );
    }
}
