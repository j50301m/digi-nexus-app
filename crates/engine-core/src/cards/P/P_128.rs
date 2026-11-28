//! P-128 Cody Hida (火田伊織) — tamer; black; play 3.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: .
//! Digivolve: [].
//! [効果]: 【自分のメインフェイズ開始時】特徴に「フリー」を持つ自分のデジモンがいるなら、メモリー+1。
//! 【登場時】以下の効果から1つを発揮する。
//! ・自分の手札から、「アルマジモン」1枚をコストを支払わずに登場できる。
//! ・自分のデジモン1体を手札の「アンキロモン」にコストを支払わずに進化できる。
//! [セキュリティ効果]: 【セキュリティ】このカードをコストを支払わずに登場させる。
//! Inherited / Security: see quoted fields above.

use crate::card_query::catalog::p_128 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_128::*;

fn start_main(ctx: &Ctx) -> RunResult {
    if !ctx
        .all_digimons(Filter::your_digimon().with_trait(&query::FREE))
        .is_empty()
    {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}
fn on_play(ctx: &Ctx) -> RunResult {
    if ctx.pick_mode_prompt(&[&MODE_PLAY, &MODE_EVOLVE], &MODE)? == 0 {
        return play_one_card_from_zones(ctx, &[Zone::Hand], |d| {
            d.printed_card_type() == CardType::Digimon && query::ROOKIE.matches(&d)
        });
    }
    let pairs = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .flat_map(|target| {
            ctx.effect_digivolve_candidates(
                &target,
                CardZone::Hand,
                &crate::effect_evolution::catalog::p_128::RESPECT.mode(),
                LineScope::PrintedRequirements,
                None,
                &|card| {
                    card.printed_card_type() == CardType::Digimon && query::CHAMPION.matches(&card)
                },
            )
            .into_iter()
            .map(move |index| (index, target.clone()))
        })
        .collect::<Vec<_>>();
    let Some(Some((hand_index, target))) = ctx.optional_selection(&EVOLVE_PICK, |ctx| {
        ctx.pick_zone_card_host_pair_prompt(CardZone::Hand, &pairs, &EVOLVE_PICK, &SOURCE_PICK)
    })?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target,
        hand_index,
        payment: Payment::WithoutPaying,
        requirements: crate::effect_evolution::catalog::p_128::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-128",
    name: "火田伊織",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a Digimon with the [Free] trait, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「フリー」を持つ自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方擁有「自由種」特徵的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在拥有“自由”特征的数码宝贝，则内存值+1。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Activate 1 of the effects below: ・You may play 1 [Armadillomon] from your hand without paying the cost. ・1 of your Digimon may digivolve into [Ankylomon] in the hand without paying the cost.",
                "【登場時】以下の効果から1つを発揮する。・自分の手札から、「アルマジモン」1枚をコストを支払わずに登場できる。・自分のデジモン1体を手札の「アンキロモン」にコストを支払わずに進化できる。",
                "【登場時】發揮以下其中1種効果。・從我方手牌中，1張「穿山獸」不需耗費消耗值即可登場。・我方1隻數碼寶貝不需耗費消耗值即可進化成手牌中的「戰甲獸」。",
                "【登场时】选择以下的1个效果发动。\n・可以从我方的手牌中，不支付费用登场1张“犰狳兽”。\n・可以不支付费用将我方1只数码宝贝进化成手牌中的“甲龙兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main(ctx),
            },
        ),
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
    use crate::state_selection_test_support::{answer, input, instance as inst};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec!["BT1-010".into(); 20];
            p.security = vec!["BT1-010".into(); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = e.decision().expect("actual pause").kind.clone();
            let raw = match kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&kind),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
    }
    fn act<'r>(e: &mut Engine<'r>, r: &'r Registry, action: Action) {
        let step = input(e, r, Ok(action));
        finish(e, r, step);
    }
    fn has(g: &Game, p: usize, n: &str) -> bool {
        g.players[p]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|top| top == n))
    }

    #[test]
    fn play_mode_free_play_and_decline_are_distinct() {
        let r = registry();
        for decline in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into(), "BT3-032".into()];
            let mut e = Engine::new(g, &r);
            let mut step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
            assert_eq!(step, StepResult::AwaitDecision);
            step = answer(&mut e, &r, Answer::Number(0));
            if decline {
                assert_eq!(step, StepResult::AwaitDecision);
                assert!(
                    matches!(
                        e.decision().unwrap().kind.selection_kind(),
                        DecisionKind::ChooseCards { min: 0, max: 1, .. }
                    ),
                    "decline the actual optional free-play selection: {:?}",
                    e.decision()
                );
                step = answer(&mut e, &r, Answer::Indices(Vec::new()));
            }
            finish(&mut e, &r, step);
            assert_eq!(has(e.game(), 0, "BT3-032"), !decline);
            assert_eq!(e.game().memory, 7);
        }
    }
    #[test]
    fn free_evolution_preserves_printed_requirements_and_bonus_draw() {
        let r = registry();
        for matching in [true, false] {
            let mut g = board();
            g.players[0].battle = vec![inst(
                1,
                &[if matching { "BT3-032" } else { "ST1-03" }],
                false,
            )];
            g.players[0].hand = vec![CARD.number.into(), "BT3-036".into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
            assert_eq!(step, StepResult::AwaitDecision);
            let step = answer(&mut e, &r, Answer::Number(1));
            finish(&mut e, &r, step);
            assert_eq!(has(e.game(), 0, "BT3-036"), matching);
            assert_eq!(e.game().memory, 7);
            assert_eq!(e.game().players[0].deck.len(), 20 - usize::from(matching));
        }
    }
    #[test]
    fn start_main_has_the_printed_strict_condition() {
        let r = registry();
        for qualified in [true, false] {
            let mut g = board();
            g.memory = 5;
            g.phase = Phase::Breeding;
            g.players[0].battle = vec![inst(5, &[CARD.number], false)];
            if qualified {
                g.players[0].battle.push(inst(1, &["BT3-032"], false));
            } else {
                g.players[0].battle.push(inst(1, &["BT1-010"], false));
            }
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::AdvancePhase);
            assert_eq!(e.game().memory, if qualified { 6 } else { 5 });
        }
    }
    #[test]
    fn real_security_check_plays_this_tamer_and_its_on_play() {
        let r = registry();
        let mut g = board();
        g.turn = 1;
        g.memory = -10;
        g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
        g.players[0].security = vec![CARD.number.into()];
        g.players[0].hand = vec!["BT3-032".into()];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        assert!(has(e.game(), 0, CARD.number));
        assert!(has(e.game(), 0, "BT3-032"));
        assert!(e.game().players[0].security.is_empty());
    }
}
