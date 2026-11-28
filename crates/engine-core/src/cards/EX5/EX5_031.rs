//! EX5-031 Chirinmon（チィリンモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Holy Beast].
//! Digivolve: Yellow Lv.4: Cost 3.
//! [Effect]
//!   [When Digivolving] By trashing the top card of your security stack, unsuspend this Digimon.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If there're 6 or fewer total cards in both players' security
//!     stacks, you may place 1 yellow card from your hand on top of your security stack.
//! [Security] (none)
//!
//! References: §13, §15-7, §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_031::PLACE_GATE;
use crate::decision::prompt::catalog::ex5_031::PLACE_PICK;
use crate::decision::prompt::catalog::ex5_031::UNSUSPEND_GATE;

/// "6 or fewer total cards in BOTH players' security stacks" — read live, out-of-range safe.
fn total_security(ctx: &Ctx) -> usize {
    (0..2usize)
        .map(|__seat| ctx.game.security_len(__seat))
        .sum::<usize>()
}

/// "1 yellow card" — any card whose printed colours include yellow (a hand card has no field colour
/// modifiers, so printed `colors` is the effective read here).
fn yellow_card(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Yellow)
}

/// `[When Digivolving]`: optionally trash the top of your security to unsuspend this Digimon.
const WHEN_DIGIVOLVING_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        let p = ctx.controller;

        let has_security = ctx.game.security_len(p) > 0;
        if !has_security {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

/// Inherited `[When Attacking][Once Per Turn]`: with ≤6 total security, you may place 1 yellow card
/// from your hand on top of your security stack.
fn inherited_when_attacking(ctx: &ActivationCtx) -> RunResult {
    if total_security(ctx) > 6 {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(yellow_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Single optional "you may place 1" — labeled yes/no gate, then a mandatory labeled pick.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx.pick_from_cards_prompt(opts, 1, 1, &PLACE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::PlaceHandCardOnSecurityTopFacedown {
                player: p,
                index: *index,
                bottom: false,
                face_up: false,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-031",
    name: "チィリンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By trashing the top card of your security stack, unsuspend this Digimon.",
                "【進化時】自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。",
                "【進化時】從我方安全區最上面廢除1張卡片，將此數碼寶貝置為活動狀態。",
                "【进化时】可丢弃我方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If there're 6 or fewer total cards in both players' security stacks, you may place 1 yellow card from your hand on top of your security stack.",
                "【アタック時】［ターンに1回］お互いのセキュリティ合計が6枚以下なら、自分の手札から、黄のカード1枚を自分のセキュリティの上に置ける。",
                "【攻擊時】［每回合1次］若雙方安全區卡片合計6張以下，從我方手牌中，可將1張黃色卡片放置在我方安全區上面。",
                "【攻击时】[每回合1次]若双方的安防卡牌合计不多于6张，则可以从我方的手牌中，将1张黄色卡牌置于我方的安防区最上方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_UNSUSPEND_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.4 base that digivolves into Chirinmon (Yellow Lv.4 cost 3).
    static BASE4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YCARD: CardDef = CardDef {
        number: "T-YC",
        name: "Yellowcard",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BCARD: CardDef = CardDef {
        number: "T-BC",
        name: "Bluecard",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }
    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    // [When Digivolving]: pay 1 security to unsuspend this Digimon. Revert-proof: without
    // Op::Unsuspend the suspended source would stay suspended after digivolving.
    #[test]
    fn when_digivolving_trashes_security_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &BASE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        // A SUSPENDED yellow Lv.4 base that digivolves into Chirinmon.
        g.players[0].battle.push(inst(1, &["T-Y4"], true));
        g.players[0].hand = vec!["EX5-031".into()];
        g.players[0].deck = vec!["T-Y4".into()]; // §8-1-3 draw
        g.players[0].security = vec![sec("T-Y4"), sec("T-Y4")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "1 security trashed as the cost"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("self")
                .suspended,
            "Chirinmon was unsuspended"
        );
    }

    // [When Digivolving] with EMPTY security: the cost is unpayable ⇒ no gate offered.
    #[test]
    fn no_offer_with_empty_security() {
        let reg = Registry::new(vec![&CARD, &BASE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y4"], true));
        g.players[0].hand = vec!["EX5-031".into()];
        g.players[0].deck = vec!["T-Y4".into()];
        g.players[0].security = vec![]; // empty
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("empty security ⇒ no unsuspend cost gate should be offered");
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // With no payable cost the source stays suspended (the §8 battle-area digivolve preserves
        // the source's suspend state, so this is a meaningful check).
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "empty security ⇒ no unsuspend"
        );
    }

    // Inherited [When Attacking] with ≤6 total security: place a yellow card from hand on top of
    // security (a blue card is not a candidate). Total goes from 4 to 5.
    #[test]
    fn inherited_places_yellow_on_security_top_when_low_security() {
        let reg = Registry::new(vec![&CARD, &BASE4, &YCARD, &BCARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Attacker = Mega over Chirinmon (Chirinmon's inherited box live).
        let mut atk = inst(1, &["EX5-031", "T-FOE"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-YC".into(), "T-BC".into()];
        g.players[0].security = vec![sec("T-YC"), sec("T-YC")];
        g.players[1].security = vec![sec("T-BC"), sec("T-BC")]; // 2 + 2 = 4 ≤ 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options.iter().position(|c| c == "T-YC").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "1 yellow card added to security"
        );
        assert_eq!(
            c.players[0]
                .security
                .last()
                .map(|s| s.card.number().clone()),
            Some("T-YC".to_string()),
            "the yellow card is on TOP (last) of the security stack"
        );
    }

    // Inherited [When Attacking] with 7 total security: the box is silent (no gate).
    #[test]
    fn inherited_silent_when_security_over_six() {
        let reg = Registry::new(vec![&CARD, &BASE4, &YCARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        let mut atk = inst(1, &["EX5-031", "T-FOE"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-YC".into()];
        g.players[0].security = vec![sec("T-YC"); 4];
        g.players[1].security = vec![sec("T-YC"); 3]; // 4 + 3 = 7 > 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("7 total security ⇒ the inherited box must be silent");
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().players[0].security.len(), 4, "no card added");
    }
}
