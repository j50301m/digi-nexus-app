//! EX5-033 Mitamamon（ミタマモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 12 / Mega / Vaccine / [God Beast].
//! Digivolve: Yellow Lv.5: Cost 3.
//! [Effect]
//!   [When Digivolving] [When Attacking] [Once Per Turn] By trashing the top card of your security
//!     stack, you may play 1 yellow level 4 or lower card from your hand without paying the cost.
//!     Digimon played by this effect gain ＜Rush＞ for the turn.
//!   [All Turns] All of your yellow Digimon gain ＜Barrier＞.
//!   [Opponent's Turn] All of your opponent's Digimon with levels greater than or equal to the total
//!     cards in both players' security stacks gain ＜Security A. -2＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q3597/Q3599.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_033::PLAY_GATE;
use crate::decision::prompt::catalog::ex5_033::PLAY_PICK;

/// "1 yellow level 4 or lower card" — a yellow Digimon whose level is 4 or lower (a hand card has no
/// field colour modifiers, so printed `colors` is the effective read; a Tamer/Option prints no level
/// so it is never "level 4 or lower").
fn yellow_low_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Yellow)
        && d.printed_level().matches(|l| l <= 4)
}

/// The yellow ≤Lv.4 cards in hand, with their hand indices.
fn playable_hand_cards(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(yellow_low_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// effect[0]: pay 1 security to play 1 yellow ≤Lv.4 card from hand for free, granting it ＜Rush＞.
const DIG_OR_ATTACK_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        let has_security = ctx.game.security_len(p) > 0;
        if !has_security {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board (the
            // trashed security card's own effects can move hand cards).
            let cands = playable_hand_cards(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(index) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j).map(|(i, _)| *i))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: Some((Kw::Rush, Duration::ThisTurn)),
                enters_suspended: false,
            }]))
        }),
    }),
};
/// The persistent[1] recipient filter: an opponent field Digimon (§4-3-1; a Tamer is excluded).
fn opponent_field_digimon(def: &FieldCard<'_>, _inst: CardInstanceRead<'_>) -> bool {
    def.is_digimon()
}

/// persistent[1] `[Opponent's Turn]`: each opponent Digimon whose LEVEL ≥ the live total security
/// count (both players) gains ＜Security A. -2＞. `pctx.self_iid` is the LANDING recipient.
fn high_level_security_debuff_condition(pctx: &PersistentCtx) -> bool {
    let Some(inst) = pctx.this_instance() else {
        return false;
    };
    let level = top_card_def(pctx.game, pctx.registry, inst.iid())
        .map_or(CardNumber::ABSENT, |d| d.effective_level());
    if !level.exists() {
        return false;
    }
    let total_security: usize = pctx.game.security_len(0) + pctx.game.security_len(1);
    level.widened().at_least(total_security as i32)
}

pub static CARD: CardDef = CardDef {
    number: "EX5-033",
    name: "ミタマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GOD_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving][When Attacking][Once Per Turn]",
            "【進化時】【アタック時】［ターンに1回］",
            "【進化時】【攻擊時】［每回合1次］",
            "【进化时】【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Digivolving][When Attacking][Once Per Turn] By trashing the top card of your security stack, you may play 1 yellow level 4 or lower card from your hand without paying the cost. Digimon played by this effect gain ＜Rush＞ for the turn.",
            "【進化時】【アタック時】［ターンに1回］自分のセキュリティを上から1枚破棄することで、自分の手札から、黄のLv.4以下のカード1枚をコストを支払わずに登場できる。ターン終了まで、この効果で登場したデジモンは≪速攻≫を得る。",
            "【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，從我方手牌中，1張黃色Lv.4以下的卡片不需耗費消耗值即可登場。在回合結束前，以此效果登場的數碼寶貝獲得《速攻》。",
            "【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，并可以从我方的手牌中，不支付费用登场1张等级不高于Lv.4的黄色卡牌。直到回合结束为止，通过此效果登场的数码宝贝获得《速攻》效果。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolvingOrAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &DIG_OR_ATTACK_PLAY_STAGES,
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourColor(Color::Yellow),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Barrier)],
            },
        },
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(opponent_field_digimon),
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::RecipientKeywordConditional {
                condition: high_level_security_debuff_condition,
                grants: &[Property::SecurityAttack(-2)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.5 base that digivolves into Mitamamon (Yellow Lv.5 cost 3).
    static BASE5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A yellow Lv.3 to play via box1.
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUEMON: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Opponent Digimon of various levels for the box3 predicate.
    static OPP_L6: CardDef = CardDef {
        number: "T-O6",
        name: "OppSix",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_L3: CardDef = CardDef {
        number: "T-O3",
        name: "OppThree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    // box1 [When Digivolving]: pay 1 security to play a yellow ≤Lv.4 Digimon for free; it gains ＜Rush＞.
    // Revert-proof: without the then_grant the played Digimon would not have ＜Rush＞.
    #[test]
    fn when_digivolving_plays_yellow_low_free_with_rush() {
        let reg = Registry::new(vec![&CARD, &BASE5, &Y3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y5"])); // yellow Lv.5 base
        g.players[0].hand = vec!["EX5-033".into(), "T-Y3".into()];
        g.players[0].deck = vec!["T-Y5".into()]; // §8-1-3 draw
        g.players[0].security = vec![sec("T-Y5"), sec("T-Y5")];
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
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options.iter().position(|c| c == "T-Y3").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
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
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|s| s == "T-Y3"));
        assert!(played.is_some(), "the yellow Lv.3 was played to the field");
        assert!(
            crate::has_keyword(c, &reg, played.unwrap().iid, Property::Rush),
            "the played Digimon gained ＜Rush＞"
        );
    }

    // §15-7-5 (裁決 99): the yellow ≤Lv.4 card is the BENEFIT, so a hand without one does not close
    // the gate — the security card is still trashed as the cost.
    #[test]
    fn the_gate_is_offered_with_no_yellow_low_card_in_hand() {
        let reg = Registry::new(vec![&CARD, &BASE5, &Y3, &BLUEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y5"]));
        g.players[0].hand = vec!["EX5-033".into(), "T-BLU".into()]; // no yellow ≤Lv.4 card
        g.players[0].deck = vec!["T-Y5".into()];
        g.players[0].security = vec![sec("T-Y5"), sec("T-Y5")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PLAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the security cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the security card really was trashed as the cost"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BLU"),
            "nothing was played — the blue card was never a candidate"
        );
    }

    #[test]
    fn paid_security_can_decline_play_benefit() {
        let reg = Registry::new(vec![&CARD, &BASE5, &Y3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y5"]));
        g.players[0].hand = vec!["EX5-033".into(), "T-Y3".into()];
        g.players[0].deck = vec!["T-Y5".into()];
        g.players[0].security = vec![sec("T-Y5"), sec("T-Y5")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_paid_pause = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards {
                    min: 0,
                    max: 1,
                    options,
                    ..
                } => {
                    assert_eq!(d.prompt.label.as_ref(), Some(PLAY_PICK.text()));
                    assert_eq!(options, vec!["T-Y3".to_string()]);
                    saw_paid_pause = true;
                    assert_eq!(e.game().players[0].security.len(), 1);
                    assert_eq!(e.game().players[0].trash, vec!["T-Y5".to_string()]);
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_paid_pause);
        assert_eq!(e.committed().players[0].security.len(), 1);
        assert_eq!(e.committed().players[0].trash, vec!["T-Y5".to_string()]);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-Y5".to_string())
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-Y3".to_string())
        );
        assert!(e.committed().players[0].deck.is_empty());
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == "T-Y3"))
        );
    }

    // box2 [All Turns]: all of your yellow Digimon gain ＜Barrier＞ (a blue one does not).
    #[test]
    fn all_your_yellow_gain_barrier() {
        let reg = Registry::new(vec![&CARD, &Y3, &BLUEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-033"])); // Mitamamon (yellow)
        g.players[0].battle.push(inst(2, &["T-Y3"])); // friendly yellow
        g.players[0].battle.push(inst(3, &["T-BLU"])); // friendly blue
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "Mitamamon (yellow) gains ＜Barrier＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Barrier),
            "friendly yellow gains ＜Barrier＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Barrier),
            "friendly blue does not"
        );
    }

    // box3 [Opponent's Turn]: an opponent Digimon whose level ≥ total security (both players) gains
    // ＜Security A. -2＞; one below the count does not. Read via the full collect_modifiers pass (the
    // pass §16-4 uses). Revert-proof: dropping the level≥count gate would grant it to the Lv.3 too.
    #[test]
    fn opponent_high_level_gets_security_minus_2_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &OPP_L6, &OPP_L3]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-033"])); // Mitamamon (p0)
        g.players[1].battle.push(inst(10, &["T-O6"])); // level 6 opponent
        g.players[1].battle.push(inst(11, &["T-O3"])); // level 3 opponent
        // Total security = 3 + 2 = 5.
        g.players[0].security = vec![sec("T-O3"), sec("T-O3"), sec("T-O3")];
        g.players[1].security = vec![sec("T-O6"), sec("T-O6")];
        g.turn = 1; // [Opponent's Turn] for p0
        let mut attack = g.clone();
        attack.phase = Phase::Main;
        attack.turn_count = 2;
        let mut engine = Engine::new(attack, &reg);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[0].security.len(), 3);
        assert!(
            engine.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        let secminus2 = Modifier::Keyword(Property::SecurityAttack(-2));
        assert!(
            crate::collect_modifiers(&g, &reg, 10).contains(&secminus2),
            "level 6 ≥ 5 total security → ＜Security A. -2＞"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 11).contains(&secminus2),
            "level 3 < 5 total security → no debuff"
        );
        // On p0's OWN turn the [Opponent's Turn] grant is closed.
        g.turn = 0;
        assert!(
            !crate::collect_modifiers(&g, &reg, 10).contains(&secminus2),
            "no debuff on your own turn"
        );
    }
}
