//! BT10-089 Akari Hinomoto（陽ノ本アカリ） — Yellow Tamer, play cost 3, [Xros Heart].
//! Effect:
//!   [On Play] You may play 1 [Dorulumon] from your hand or from under one of your Tamers without
//!     paying its memory cost.
//!   [Your Turn] When you play a Digimon with [Xros Heart] in its traits, by suspending this Tamer,
//!     ＜Draw 1＞.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q2021, §15-7.

use crate::card_query::catalog::bt10_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_089::DORULU_GATE;
use crate::decision::prompt::catalog::bt10_089::DORULU_PICK;
use crate::decision::prompt::catalog::bt10_089::DRAW_GATE;

/// "1 [Dorulumon]" — name-CONTAINS (alias-aware) Digimon.
fn dorulumon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    gated_free_play_from_hand_or_under_tamer(ctx, dorulumon, &DORULU_GATE, &DORULU_PICK)
}

fn when_you_play_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "when YOU play a Digimon"
        }
        // "with [Xros Heart] in its traits" — read the played Digimon's top.
        if !top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| crate::card_query::catalog::bt10_089::TRAIT_EXACT_1.matches(&d))
        {
            return false;
        }
        true
    })
}

const WHEN_YOU_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, me) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DRAW_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT10-089",
    name: "陽ノ本アカリ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may play 1 [Dorulumon] from your hand or from under one of your Tamers without paying its memory cost.",
                "【登場時】自分の手札か自分のテイマーの下から、「ドルルモン」1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中或我方馴獸師下面，1張「多路路獸」不需耗費消耗值即可登場。",
                "【登场时】可以从我方手牌中或我方驯兽师的下方，不支付费用登场1张“多鲁路兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play a Digimon with [Xros Heart] in its traits, by suspending this Tamer, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】特徴に「クロスハート」を持つ自分のデジモンが登場したとき、このテイマーをレストさせることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】使我方1張持有數碼合體條件的數碼寶貝卡登場時，使此馴獸師休息，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】当我方拥有“Xros Heart”特征的数码宝贝登场时，可将此驯兽师转换为休息状态，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(when_you_play_trigger)),
                stages: &WHEN_YOU_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DORULU: CardDef = CardDef {
        number: "T-DORU",
        name: "ドルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static XH: CardDef = CardDef {
        number: "T-XH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn on_play_plays_dorulumon_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &DORULU]);
        let mut g = game();
        g.players[0].hand = vec!["BT10-089".into(), "T-DORU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DORU")),
            "Dorulumon played from hand for free"
        );
    }

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        ..CardDef::EMPTY
    };

    fn inst_stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M9c: the [On Play] free-play source may be a [Dorulumon] stored UNDER one of your Tamers.
    #[test]
    fn on_play_plays_dorulumon_from_under_tamer_free() {
        let reg = Registry::new(vec![&CARD, &DORULU, &TAMER]);
        let mut g = game();
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst_stack(1, &["T-DORU", "T-TAM"])); // Dorulumon stored under a Tamer
        g.players[0].hand = vec!["BT10-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-DORU".to_string()]),
            "Dorulumon played from under the Tamer for free"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TAM".to_string()],
            "stored Dorulumon removed from under the Tamer"
        );
    }

    #[test]
    fn playing_xros_heart_suspends_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &XH]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-089")); // Akari (unsuspended)
        g.players[0].hand = vec!["T-XH".into()];
        g.players[0].deck = vec!["T-XH".into(); 3];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Akari suspended (cost)"
        );
        // played the Xros Heart (left hand) AND drew 1 → hand size: started 1, -1 played, +1 draw = 1.
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "drew 1 after playing the Xros Heart Digimon"
        );
    }

    #[test]
    fn security_plays_akari_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT10-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-089")),
            "Akari played from security for free"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so the draw never happens.
    #[test]
    fn a_suspend_locked_akari_draws_nothing_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &XH]);
        let mut g = game();
        g.players[0]
            .battle
            .push(suspend_locked(on_field(1, "BT10-089")));
        g.players[0].hand = vec!["T-XH".into()];
        g.players[0].deck = vec!["T-XH".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Akari")
                .suspended
        );
        assert!(c.players[0].hand.is_empty(), "no draw for an unpaid cost");
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT10-089")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
