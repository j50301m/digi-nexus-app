//! BT10-094 Breaclaw（ブレイクロー） — Red Option, play cost 1.
//! Effect:
//!   [Main] 1 of your Digimon gets +2000 DP for the turn. Then, by placing 1 Digimon card with
//!     [Gammamon] in its name from your hand under 1 of your Digimon as its bottom digivolution card,
//!     ＜Draw 1＞.
//! Security:
//!   [Security] You may play 1 [Gammamon] from your hand or trash without paying its memory cost.
//!
//! - effect[0] `[Main]`: a chosen your-Digimon gets +2000 DP this turn (mandatory, the carrier
//!   guarantees ≥1 target only if you have one — skip the buff if none). Then the §15-7 "By placing 1
//!   [Gammamon]-name hand Digimon under 1 of your Digimon as its BOTTOM digivolution card" cost
//!   (`Op::PlaceHandCardUnderAsDigivolution { bottom: true }`) → on pay, ＜Draw 1＞. Decision-UX: a
//!   labeled yes/no gate, then the hand-card pick + host pick.
//! - effect[1] `[Security]`: optional gated free play of 1 [Gammamon] from hand or trash.

use crate::card_query::catalog::bt10_094 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_094::BUFF_PROMPT;
use crate::decision::prompt::catalog::bt10_094::PLACE_GATE;
use crate::decision::prompt::catalog::bt10_094::PLACE_HAND_PICK;
use crate::decision::prompt::catalog::bt10_094::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::bt10_094::SEC_GATE;

/// §2-3-1-3 "with [Gammamon] in its name" — the `[Main]` cost's hand candidate.
fn gammamon_in_name(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}

/// §2-3-1-2 bare "1 [Gammamon]" — the `[Security]` play names the card itself.
fn gammamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_2.matches(&d)
}

static MAIN_EFFECT_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut first: Vec<Op> = Vec::new();
        // "1 of your Digimon gets +2000 DP for the turn."
        if let Some(t) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PROMPT)? {
            first.push(Op::ModifyDp {
                iid: t,
                delta: 2000,
                duration: Duration::ThisTurn,
            });
        }

        Ok(first)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::Hand),
            accept: gammamon_in_name,
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&PLACE_HAND_PICK),
            host: CostPlacementHost::OwnDigimon(&PLACE_HOST_PICK),
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

fn security(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], gammamon, &SEC_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT10-094",
    name: "ブレイクロー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Gammamon] from your hand or trash without payings its memory cost.",
                "【セキュリティ】自分の手札かトラッシュから、「ガンマモン」1枚をコストを支払わずに登場できる。",
                "【安全區】從我方的手牌或廢卡區中，1張「伽馬獸」不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“伽马兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon gets +2000 DP for the turn. Then, by placing 1 Digimon card with [Gammamon] in its name from your hand under 1 of your Digimon as its bottom digivolution card, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【メイン】このターンの間、自分のデジモン1体をDP+2000。その後、自分の手札から、名称に「ガンマモン」を含むデジモンカード1枚を自分のデジモン1体の進化元の下に置くことで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+2000。之後，從我方手牌中，將1張名稱包含「伽馬獸」的數碼寶貝卡放置在我方1隻數碼寶貝的進化元下面，並《1抽》（從我方的卡組中抽取1張卡片）。",
                "【主要】本回合中，我方1只数码宝贝的DP+2000。此后，可从我方的手牌中将1张名称中包含“伽马兽”的数码宝贝卡牌置于我方1只数码宝贝的进化源最下方，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_EFFECT_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAMMA: CardDef = CardDef {
        number: "T-GAM",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
    fn main_buffs_then_places_and_draws() {
        let reg = Registry::new(vec![&CARD, &GAMMA, &HOST]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "T-HOST"));
        g.players[0].hand = vec!["BT10-094".into(), "T-GAM".into()];
        g.players[0].deck = vec!["T-GAM".into(); 3];
        let before_hand_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 1),
                        6000,
                        "the buff lands before choosing the placement cost"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    e.answer_choice(Answer::Indices(if options.is_empty() {
                        vec![]
                    } else {
                        vec![0]
                    }))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 6000, "host got +2000 DP");
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-GAM"),
            "Gammamon at the bottom"
        );
        assert_eq!(host.stack().len(), 2, "Gammamon placed under the host");
        assert_eq!(before_hand_deck - c.players[0].deck.len(), 1, "drew 1");
    }

    #[test]
    fn security_plays_gammamon_free() {
        let reg = Registry::new(vec![&CARD, &GAMMA, &HOST]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-HOST")); // p1 attacker
        g.players[0].hand = vec!["T-GAM".into()];
        g.players[0].security = vec!["BT10-094".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GAM")),
            "Gammamon played from hand for free off security"
        );
    }
}
