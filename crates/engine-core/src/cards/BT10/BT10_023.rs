//! BT10-023 Thetismon（テティスモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Data, [Aquabeast].
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] If you have 6 or fewer cards in your hand, ＜Draw 2＞.
//!         [When Attacking][Once Per Turn] If you have 8 or more cards in your hand, by trashing 2
//!         cards in your hand, unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[When Digivolving]`: hand-size gate then ＜Draw 2＞. Q1948: the §8-1-3 digivolution BONUS draw
//!   happens BEFORE `[When Digivolving]`, so the "6 or fewer" is read AFTER it — exactly what reading
//!   the live hand size at run time gives (the bonus draw already applied).
//!
//! - `[When Attacking][Once Per Turn]`: a §15-7 "by trashing 2 cards in your hand" cost, gated by
//!   "8 or more cards in hand". A labeled yes/no gate (offered only when hand ≥ 8), then pick exactly
//!   2 hand cards to trash, then unsuspend this Digimon. The §15-7-2 cost: if the player can't / won't
//!   trash 2 the unsuspend doesn't happen.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_023::TRASH_PICK;
use crate::decision::prompt::catalog::bt10_023::UNSUSPEND_GATE;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "6 or fewer cards in hand" — read AFTER the §8-1-3 bonus draw (Q1948), i.e. the live size.
    if ctx.game.hand_len(ctx.controller) > 6 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 2,
    }]))
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        if ctx.game.hand_len(ctx.controller) < 8 || ctx.game.own_hand().len() < 2 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(2),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT10-023",
    name: "テティスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUABEAST],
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
                "[When Digivolving] If you have 6 or fewer cards in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【進化時】自分の手札が6枚以下のとき、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
                "【進化時】我方手牌6張以下時，《2抽》（從我方的卡組中抽取2張卡片）。",
                "【进化时】当我方持有的手牌不多于6张时，《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have 8 or more cards in your hand, by trashing 2 cards in your hand, unsuspend this Digimon.",
                "【アタック時】[ターンに1回]自分の手札が8枚以上のとき、自分の手札を2枚破棄することで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］我方手牌8張以上時，廢除我方手牌2張，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]当我方持有8张或更多的手牌时，可丢弃我方的2张手牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: with a small hand (after the bonus draw still ≤ 6), draw 2.
    #[test]
    fn digivolving_draws_two_with_small_hand() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["BT10-023".into()]; // 1 card → digivolve consumes it
        g.players[0].deck = vec!["T-FILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        // After digivolve: hand emptied, +1 bonus draw (hand=1, ≤6) → +2 = 3.
        assert_eq!(
            e.committed().players[0].hand.len(),
            3,
            "bonus 1 + draw 2 = 3"
        );
    }

    // [When Attacking][OPT]: with 8+ cards, trash 2 → unsuspend this Digimon.
    #[test]
    fn attacking_trashes_two_to_unsuspend() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // Unsuspended attacker: declaring the attack suspends it (§11-2-5); the [When Attacking]
        // effect then unsuspends it back.
        g.players[0].battle.push(inst(1, &["T-B4", "BT10-023"]));
        g.players[0].hand = vec!["T-FILL".into(); 8];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let thet = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(
            !thet.suspended,
            "unsuspended by the [When Attacking] effect"
        );
        assert_eq!(c.players[0].hand.len(), 6, "2 hand cards trashed");
    }

    // [When Attacking]: with only 7 cards the gate is never offered.
    #[test]
    fn attacking_no_offer_below_eight() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-B4", "BT10-023"]));
        g.players[0].hand = vec!["T-FILL".into(); 7];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "no gate below 8 cards"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        // The attack suspended it and the effect didn't fire (hand < 8) → it stays suspended.
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "stayed suspended"
        );
    }
}
