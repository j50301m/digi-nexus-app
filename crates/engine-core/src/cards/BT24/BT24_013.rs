//! BT24-013 Fugamon（フーガモン） — digimon / red·purple / Lv.4 / DP 4000 / play 4 / Champion / Virus / [Demon]·[Titan]·[TS].
//! Digivolve: colors red·purple; cost 3; level 3.
//! Effect: [特殊進化] 〔進化〕特徴に「鬼人型」/「TS」を持つLv.3:コスト2
//! このカードが手札から破棄されたとき、自分の手札が5枚以下なら、≪1ドロー≫。【登場時】【アタック時】[ターンに1回]自分の手札1枚を破棄することで、DP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】[ターンに1回]自分の手札が破棄されたとき、特徴に「鬼人型」/「タイタン族」を持つこのデジモンをトラッシュの「タイタモン」か特徴に「タイタン族」を持つデジモンカードに支払う進化コスト-1で進化できる。
//! Security: (none)

use crate::cards::card_bt24_009::titan_hand_trashed_digivolve;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_013::DELETE_GATE;
use crate::decision::prompt::catalog::bt24_013::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_013::TRASH_PICK;

/// Box 1 (self-in-trash reactor): when this card is trashed from your hand, if your hand is 5 or
/// fewer (live at activation, Q5583), ＜Draw 1＞.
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

/// Box 2 (M5 `[On Play]/[When Attacking][OPT]`): by trashing 1 hand card, delete 1 opponent
/// Digimon with 6000 DP or less.
const TRASH_TO_DELETE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let has_hand = !ctx.game.own_hand().is_empty();
        if !has_hand {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELETE_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            if let Some(t) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
                false,
                &DELETE_PICK,
            )? {
                ops.push(Op::Delete { iid: t });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-013",
    name: "フーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
                "[On Play] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【登場時】【アタック時】[ターンに1回]自分の手札1枚を破棄することで、DP6000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【攻擊時】［每回合1次］廢除我方手牌1張，並消滅對方1隻DP值6000以下的數碼寶貝。",
                "【登场时】【攻击时】[每回合1次]可丢弃我方的1张手牌，并消灭对方1只DP不高于6000的数码宝贝。",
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
        // [On Play][When Attacking][Once Per Turn] — the M5 combined box (single OPT key).
        Effect::staged(
            When::WhenPlayedOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_TO_DELETE_STAGES,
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

    static OPP6K: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP7K: CardDef = CardDef {
        number: "T-OPP7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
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
    static REDFIELD: CardDef = CardDef {
        number: "T-REDF",
        name: "RedFieldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Main] driver: trash 1 chosen card from your own hand (fires HandTrashedByEffect).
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
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_one(ctx),
        })],
        ..CardDef::EMPTY
    };
    // A [Titan] Lv.5 target for the inherited trash-digivolve; accepts a red Lv.4 host for cost 3
    // (BT24-009 idiom — box 2 shares `titan_hand_trashed_digivolve` verbatim).
    static TITAN5: CardDef = CardDef {
        number: "T-TITAN5",
        name: "Titan5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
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
        colors: &[Color::Red],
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
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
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
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WhenPlayedOrAttacking)
        );
    }

    // Box 1: an own effect trashes Fugamon from the hand with ≤5 left → ＜Draw 1＞.
    #[test]
    fn trashed_from_hand_with_small_hand_draws() {
        let reg = Registry::new(vec![&CARD, &TRASHER, &FILLER, &REDFIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].hand = vec!["T-TRASH".into(), "BT24-013".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // §4-22: the Red option needs a red field Digimon/Tamer to be usable.
        g.players[0].battle.push(inst(30, &["T-REDF"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The trasher's hand pick: index 0 = Fugamon (the trasher already left the hand).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|t| t == "BT24-013"));
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "1 left after the trash + 1 drawn (hand ≤5)"
        );
    }

    // Box 2 [On Play]: pay 1 hand card → delete an opponent Digimon with ≤6000 DP (the 7000 is
    // never offered).
    #[test]
    fn on_play_trash_deletes_le6000() {
        let reg = Registry::new(vec![&CARD, &OPP6K, &OPP7K, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-013".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-OPP6"], false));
        g.players[1].battle.push(inst(21, &["T-OPP7"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut offered: Vec<crate::Iid> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    offered = options.clone();
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            offered,
            vec![20],
            "only the ≤6000 DP Digimon is a legal target"
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "the cost card was trashed");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤6000 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the 7000 stayed"
        );
    }

    // Box 2 is a §15-7 optional cost: with an empty hand the gate is not offered.
    #[test]
    fn on_play_without_hand_card_not_offered() {
        let reg = Registry::new(vec![&CARD, &OPP6K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-013".into()];
        g.players[1].battle.push(inst(20, &["T-OPP6"], false));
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
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 20),
            "nothing happened"
        );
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
        // Host: Demon4mon (a [Demon] Digimon) with Fugamon as its digivolution card.
        g.players[0]
            .battle
            .push(inst(1, &["BT24-013", "T-DEMON4"], false));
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
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-TITAN5"),
            "the target left the trash"
        );
    }
}
