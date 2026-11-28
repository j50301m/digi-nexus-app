//! EX12-071 Saneiketsu Invitation（三英傑招来） — Option / Black·Blue·Red / use cost 3 / [Shambala]/[SW].
//! [Effect]
//!   ＜Use Req. ([SW] trait)＞ (Specified cards let you ignore color requirements.)
//!   [Main] By trashing 1 [SW] trait card from your hand, ＜Draw 2＞. After, place this card in
//!     the battle area.
//!   [All Turns] When any of your [SW] trait Digimon are played, ＜Delay＞.
//!     ・1 of your [SW] trait Digimon may digivolve into a [Saneiketsu] trait Digimon card in
//!       the hand without paying the cost.
//! [Security]
//!   [Security] Activate this card's [Main] effects.
//! Q&A: Q6886.

use crate::card_query::catalog::ex12_071 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_071::BY_GATE;
use crate::decision::prompt::catalog::ex12_071::BY_PICK;
use crate::decision::prompt::catalog::ex12_071::DELAY_GATE;
use crate::decision::prompt::catalog::ex12_071::DELAY_PICK;
use crate::decision::prompt::catalog::ex12_071::DELAY_TARGET;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex12_071::PRINTED_1.matches(card)
}

/// `[Main]` (also the `[Security]` route): by trashing 1 [SW] hand card → ＜Draw 2＞ + place
/// this card in the battle area (Q6886: no trash ⇒ neither happens).
static MAIN_TRASH_DRAW_PLACE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&BY_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::ex12_071::PRINTED_1.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &BY_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 2,
            },
            Op::PlaceThisOptionInBattle,
        ]))
    }),
});

/// The [Saneiketsu] Digimon hand cards `target` could digivolve into ("without paying the cost"
/// waives only the cost — the digivolution requirements still bind), with their hand indices.
fn saneiketsu_hand_cards(ctx: &Ctx, target: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &target,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex12_071::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::ex12_071::TRAIT_EXACT_1.matches(&d)
        },
    )
    .into_iter()
    .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
    .collect()
}

/// Targets: your [SW] Digimon with at least one such [Saneiketsu] hand card.
fn digivolve_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::ex12_071::PRINTED_1),
    )
    .into_iter()
    .filter(|t| !saneiketsu_hand_cards(ctx, t.clone()).is_empty())
    .collect()
}

/// In-battle `[All Turns]`: one of YOUR [SW] Digimon was played → ＜Delay＞ (trash this
/// Option) + 1 of your [SW] Digimon digivolves into a [Saneiketsu] hand card for free.
fn on_your_sw_played_delay_digivolve_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts {
            facts: Some(facts), ..
        } = play.receipt()
        else {
            return false;
        };
        facts.owner == ctx.controller && facts.is_digimon && facts.matches_trait(&query::PRINTED_1)
    })
}

const ON_YOUR_SW_PLAYED_DELAY_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-5: whether a [SW] Digimon has a line-accepted [Saneiketsu] hand card is the payload's
        // business, read after the ＜Delay＞ trash is paid.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: targets and hand are read on the post-cost board.
            let targets = digivolve_targets(ctx);
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(targets, 0, 1, &DELAY_TARGET)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let accepted: Vec<(usize, CardId)> = saneiketsu_hand_cards(ctx, target.clone());
            let opts: Vec<CardId> = accepted.iter().map(|(_, c)| c.clone()).collect();
            let Some(&pick) = ctx.pick_from_cards_prompt(opts, 1, 1, &DELAY_PICK)?.first() else {
                return Ok(Outcome::Nothing);
            };
            let Some((hand_index, _)) = accepted.get(pick).cloned() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::ex12_071::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX12-071",
    name: "三英傑招来",
    card_type: CardType::Option,
    colors: &[Color::Black, Color::Blue, Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::SHAMBALA, crate::TypeTrait::SW],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] By trashing 1 [SW] trait card from your hand, ＜Draw 2＞. After, place this card in the battle area.",
                "【メイン】自分の手札から、特徴「SW」を持つカード1枚を破棄することで、≪2ドロー≫。さらに、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，廢除1張擁有「SW」特徵的卡片，《2抽》。而且，將這張卡片放置在戰鬥區。",
                "【主要】可从我方的手牌中，丢弃1张拥有“SW”特征的卡牌，并《抽2张卡》。接着，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [SW] trait Digimon are played, ＜Delay＞.・1 of your [SW] trait Digimon may digivolve into a [Saneiketsu] trait Digimon card in the hand without paying the cost.",
                "【お互いのターン】特徴「SW」を持つ自分のデジモンが登場したとき、≪ディレイ≫。・特徴「SW」を持つ自分のデジモン1体を手札の特徴「三英傑」を持つデジモンカードにコストを支払わず進化できる。",
                "【雙方回合】我方擁有「SW」特徵的數碼寶貝登場時，《延遲》。・我方1隻擁有「SW」特徵的數碼寶貝不需耗費消耗值即可進化成手牌中擁有「三英傑」特徵的數碼寶貝卡。",
                "【双方的回合】当我方拥有“SW”特征的数码宝贝登场时，《延迟》。\n·可以不支付费用将我方1只拥有“SW”特征的数码宝贝进化成手牌中拥有“三英杰”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): by-trash → draw 2 + place in battle.
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_TRASH_DRAW_PLACE_STAGES,
        }),
        // In-battle [All Turns]: your [SW] Digimon played → ＜Delay＞ free digivolve.
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    on_your_sw_played_delay_digivolve_trigger,
                )),
                stages: &ON_YOUR_SW_PLAYED_DELAY_DIGIVOLVE_STAGES,
            },
        ),
        // [Security]: "Activate this card's [Main] effects" — the same main body.
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_TRASH_DRAW_PLACE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A lv.4 [SW] Blue Digimon — the field digivolve target (also the waiver source).
    static SW4: CardDef = CardDef {
        number: "T-SW471",
        name: "T-SW471",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
    // A cheap [SW] Digimon to play (the trigger subject; its lv.3 is NOT line-accepted).
    static SWPLAY: CardDef = CardDef {
        number: "T-SWPLAY71",
        name: "T-SWPLAY71",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
    // The [Saneiketsu] lv.5 hand card: printed Blue Lv.4 line (accepts SW4, not SWPLAY).
    static SANEI5: CardDef = CardDef {
        number: "T-SANEI571",
        name: "T-SANEI571",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::SANEIKETSU, crate::TypeTrait::SW],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static VAN: CardDef = CardDef {
        number: "T-VAN71",
        name: "T-VAN71",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [All Turns] ＜Delay＞: playing an [SW] Digimon → trash this Option + the lv.4 [SW]
    // digivolves into the [Saneiketsu] hand card for FREE (line enforced, cost waived).
    #[test]
    fn sw_play_delay_digivolves_free_into_saneiketsu() {
        let reg = Registry::new(vec![&CARD, &SW4, &SWPLAY, &SANEI5, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SW471"]));
        g.players[0]
            .battle
            .push(inst(5, &["EX12-071"]).with_effect_placement()); // placed on a prior turn
        g.players[0].hand = vec!["T-SWPLAY71".into(), "T-SANEI571".into()];
        g.players[0].deck = vec!["T-VAN71".into(); 2]; // the §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-SANEI571"),
            "the [SW] Digimon digivolved into the [Saneiketsu] card"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5)
                && c.players[0].trash.iter().any(|x| x == "EX12-071"),
            "the Option was trashed as the ＜Delay＞ cost"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 2,
            "only the play cost 2 was paid — the digivolve was free"
        );
        assert_eq!(c.players[0].deck.len(), 1, "the digivolve drew 1 (§8-1-3)");
    }

    #[test]
    fn real_sw_play_cannot_activate_delay_in_its_placement_turn() {
        use crate::cards::{card_ex12_006, card_ex12_029, card_ex12_034};
        let reg = Registry::new(vec![
            &CARD,
            &card_ex12_006::CARD,
            &card_ex12_029::CARD,
            &card_ex12_034::CARD,
            &VAN,
        ]);
        for entered_turn in [0, 3] {
            let mut g = game();
            g.memory = 10;
            g.players[0].battle.push(inst(1, &["EX12-029"]));
            g.players[0].battle.push(
                inst(5, &["EX12-071"])
                    .with_effect_placement()
                    .with_entered_turn(entered_turn),
            );
            g.players[0].hand = vec!["EX12-006".into(), "EX12-034".into()];
            g.players[0].deck = vec!["T-VAN71".into(); 2];
            let allowed = entered_turn != 3;
            let script = if allowed {
                vec![
                    Answer::Bool(true),
                    Answer::Iids(vec![1]),
                    Answer::Indices(vec![0]),
                    Answer::Number(0),
                    Answer::Bool(false),
                ]
            } else {
                vec![]
            };
            let mut e = Engine::new(g, &reg);
            act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &script);
            let c = e.committed();
            assert_eq!(c.players[0].battle.iter().any(|i| i.iid == 5), !allowed);
            assert_eq!(
                c.players[0].trash.iter().any(|card| card == "EX12-071"),
                allowed
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(if allowed { "EX12-034" } else { "EX12-029" })
            );
            assert_eq!(c.memory, 7);
            assert_eq!(c.players[0].deck.len(), if allowed { 1 } else { 2 });
        }
    }

    // [Main]: by-trash an [SW] hand card → draw 2 + the Option lands in the battle area.
    #[test]
    fn main_by_trash_draws_two_and_places() {
        let reg = Registry::new(vec![&CARD, &SW4, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SW471"])); // ＜Use Req.＞ + §4-22 blue source
        g.players[0].hand = vec!["EX12-071".into(), "T-SW471".into()];
        g.players[0].deck = vec!["T-VAN71".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SW471"),
            "the [SW] hand card was trashed as the by-cost"
        );
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 2＞");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX12-071")),
            "the Option was placed in the battle area"
        );
        assert_eq!(crate::memory_from(c, 0), 5 - 3, "paid the use cost 3");
    }

    // Box coverage: [Security] (effect[2]) — the same `main_trash_draw_place` handler,
    // driven at the security-check route instead of on-use.
    #[test]
    fn security_by_trash_draws_two_and_places() {
        let reg = Registry::new(vec![&CARD, &SW4, &VAN]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[0].hand = vec!["T-SW471".into()];
        g.players[0].security = vec!["EX12-071".into()];
        g.players[0].deck = vec!["T-VAN71".into(); 3];
        g.players[1].battle.push(inst(1, &["T-VAN71"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SW471"),
            "the [SW] hand card was trashed as the by-cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX12-071")),
            "the checked Option was placed in the battle area"
        );
    }

    // §15-7-5 (裁決 99): the digivolve target/hand pair is the payload, so having none does not
    // close the ＜Delay＞ gate — the Option is still trashed as the cost.
    #[test]
    fn the_delay_gate_is_offered_with_no_digivolve_pair() {
        let reg = Registry::new(vec![&CARD, &SW4, &SWPLAY, &SANEI5, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SW471"]));
        g.players[0]
            .battle
            .push(inst(5, &["EX12-071"]).with_effect_placement()); // placed on a prior turn
        g.players[0].hand = vec!["T-SWPLAY71".into()]; // no [Saneiketsu] card at all
        g.players[0].deck = vec!["T-VAN71".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
                assert!(e.game().players[0].battle.iter().any(|i| i.iid == 5));
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                        assert!(e.game().players[0].battle.iter().any(|i| i.iid == 5));
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ cost was offered as a labeled gate");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5)
                && c.players[0].trash.iter().any(|x| x == "EX12-071"),
            "the Option really was trashed as the ＜Delay＞ cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stack_top().map(String::as_str) == Some("T-SW471")),
            "nothing digivolved — the payload had no candidate"
        );
    }

    // A non-[SW] play never triggers the in-battle box.
    #[test]
    fn non_sw_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &SW4, &SANEI5, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SW471"]));
        g.players[0]
            .battle
            .push(inst(5, &["EX12-071"]).with_effect_placement());
        g.players[0].hand = vec!["T-VAN71".into(), "T-SANEI571".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no [SW] subject → no ＜Delay＞ gate");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the Option stayed in the battle area"
        );
    }
    fn resolve_after_restore(engine: &mut Engine<'_>, mut result: StepResult) {
        for _ in 0..60 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                    options
                        .iter()
                        .take(usize::from((*min).max(1)))
                        .copied()
                        .collect(),
                ),
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from((*min).max(1))).collect())
                }
                DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
                DecisionKind::ChooseMode { .. } => Answer::Number(0),
                kind => panic!("unexpected decision: {kind:?}"),
            };
            let wire = serde_json::to_string(&engine.snapshot()).unwrap();
            *engine = Engine::restore(serde_json::from_str(&wire).unwrap(), engine.registry());
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
    }

    #[test]
    fn zero_dp_sw_play_still_delays_into_a_different_surviving_host() {
        let reg = card_registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn = 1;
        game.turn_count = 2;
        game.memory = -1;
        game.next_iid = 100;
        game.players[1]
            .battle
            .push(Instance::new(9, vec!["BT2-111".into()]));
        game.players[1].hand = vec!["EX4-074".into()];
        game.players[1].deck = vec!["BT16-051".into(); 6];
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["EX12-029".into()]));
        game.players[0]
            .battle
            .push(Instance::new(5, vec![CARD.number.into()]).with_effect_placement());
        game.players[0].hand = vec!["EX12-006".into(), "EX12-034".into()];
        game.players[0].deck = vec!["BT16-051".into(); 6];
        let mut engine = Engine::new(game, &reg);
        let step = engine.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 9,
        });
        resolve_after_restore(&mut engine, step);
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.committed().memory, 4);
        let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        resolve_after_restore(&mut engine, step);
        let played_iid = engine
            .events()
            .iter()
            .find_map(|event| match event {
                ClientEvent::Played { card, .. } if card.card.as_deref() == Some("EX12-006") => {
                    card.iid
                }
                _ => None,
            })
            .expect("the triggering Digimon was played");
        let deleted_at = engine.events().iter().position(|event| matches!(event,
            ClientEvent::Deleted { card, cause: Cause::DpZero, .. } if card.iid == Some(played_iid)
        )).expect("the triggering Digimon was deleted by the DP rule check");
        let activated_at = engine.events().iter().position(|event| matches!(event,
            ClientEvent::EffectActivated { source, .. } if source.iid == Some(5) && source.card.as_deref() == Some(CARD.number)
        )).expect("the observer's effect activated");
        assert!(
            deleted_at < activated_at,
            "the triggering Digimon must leave before the observer's effect activates"
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == "EX12-006"),
            "the triggering SW Digimon died at the rule check"
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == CARD.number),
            "Delay still paid its live cost"
        );
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|card| card.iid == 1 && card.stack_top().is_some_and(|top| top == "EX12-034")),
            "Delay resolves on the surviving SW Digimon"
        );
    }
}
