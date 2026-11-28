//! EX11-072 Unique Emblem: Guardian Vortex（ユニークエンブレム：旋風の守護者） — Green Option, play cost 3, [Vortex Warriors]/[LIBERATOR].
//! [Effect]
//!   [Main] You may play 1 [Pteromon], [Muchomon] or [Shoto Kazama] from your hand or trash without
//!     paying the cost. Then, place this card in the battle area.
//!   [Your Turn] When any of your [Shoto Kazama]s suspend, ＜Delay＞.
//!   ・1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait
//!     may digivolve into a [Bird Dragon] and [LIBERATOR] trait Digimon card in the hand with the
//!     digivolution cost reduced by 3.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Activate this card's [Main] effects.
//! Q&A:
//!   Q5944 — the digivolve target must be a card with BOTH the [Bird Dragon] AND the [LIBERATOR]
//!     trait; a card with only ONE of the two traits is NOT a legal digivolution target.
//!
//! - The triggered ＜Delay＞ pays its trash cost before reading evolution candidates (§16-17).

use crate::card_query::catalog::ex11_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_072::DELAY_GATE;
use crate::decision::prompt::catalog::ex11_072::DIGIVOLVE_HOST;
use crate::decision::prompt::catalog::ex11_072::DIGIVOLVE_INTO;
use crate::decision::prompt::catalog::ex11_072::PLAY_GATE;

/// "1 [Pteromon], [Muchomon] or [Shoto Kazama]" — a card named one of the three (each is a distinct
/// printed name; Shoto Kazama is a Tamer, the other two Digimon).
fn is_play_target(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
        || query::NAME_EXACT_2.matches(&d)
        || query::PRINTED_1.matches(&d)
}

/// A host: 「特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン」 — a fragment
/// read for the 含む half, an exact read for the 持つ half (EX11-026 predicate).
fn avian_bird_vortex(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
            || d.matches_trait(&query::TRAIT_EXACT_VORTEX_WARRIORS))
}

/// The digivolve target: a card with BOTH the [Bird Dragon] AND the [LIBERATOR] trait (Q5944).
fn is_bird_dragon_and_liberator(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex11_072::TRAIT_EXACT_1.matches(&d)
        && crate::card_query::catalog::ex11_072::TRAIT_EXACT_2.matches(&d)
}

/// `[Main]` / `[Security]`: optional free play of 1 [Pteromon]/[Muchomon]/[Shoto Kazama] from hand or
/// trash, THEN place this Option in the battle area.
fn place_after_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

fn main_effect(ctx: &ActivationCtx) -> RunResult {
    let Some(op) = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        is_play_target,
        &PLAY_GATE,
    )?
    else {
        return place_after_play(ctx);
    };
    Ok(Outcome::then_sequence(vec![op], |ctx, _| {
        place_after_play(ctx)
    }))
}

/// `[Your Turn]` ＜Delay＞: when any of YOUR [Shoto Kazama]s suspend, 1 of your [Avian]/[Bird]/[Vortex
/// Warriors] Digimon may digivolve into a [Bird Dragon] AND [LIBERATOR] hand card at −3.
fn your_shoto_suspended(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Suspended { members } = &ctx.event else {
        return false;
    };
    members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.matches_name(&query::PRINTED_1))
}

const DELAY_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| your_shoto_suspended(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| on_shoto_suspend_digivolve(ctx)),
    }),
};

fn on_shoto_suspend_digivolve(ctx: &Ctx) -> RunResult {
    if !your_shoto_suspended(ctx) {
        return Ok(Outcome::Nothing);
    }
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| top_card_def(ctx.game, ctx.registry, h).is_some_and(|d| avian_bird_vortex(&d)))
        .filter(|h| !ctx.restricted(h, Restriction::Digivolve))
        .collect();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // A distinct-card hand pool per host: the [Bird Dragon] AND [LIBERATOR] Digimon `host` can
    // digivolve into (host-relative).
    let hand_pool = |host: Iid| -> Vec<usize> {
        let mut cands: Vec<usize> = Vec::new();
        for i in ctx
            .blast_digivolve_candidates(&host, CardZone::Hand, &|d| is_bird_dragon_and_liberator(d))
        {
            cands.push(i);
        }
        cands
    };
    let usable_hosts: Vec<Iid> = hosts
        .into_iter()
        .filter(|h| !hand_pool(h.clone()).is_empty())
        .collect();
    if usable_hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.optional_selection(&DIGIVOLVE_INTO, |ctx| {
        let pairs: Vec<_> = usable_hosts
            .iter()
            .flat_map(|host| {
                hand_pool(host.clone())
                    .into_iter()
                    .map(move |index| (index, host.clone()))
            })
            .collect();
        let Some((into, host)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &DIGIVOLVE_INTO,
            &DIGIVOLVE_HOST,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: host,
            hand_index: into,
            payment: Payment::PrintedCost { discount: 3 },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-072",
    name: "ユニークエンブレム：旋風の守護者",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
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
                "[Main] You may play 1 [Pteromon], [Muchomon] or [Shoto Kazama] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「プテロモン」/「ムーチョモン」/「風真照人」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「翼角獸」/「焰彩獸」/「風真照人」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“飞翼兽”/“五彩兽”/“风真照人”。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When any of your [Shoto Kazama]s suspend, ＜Delay＞.・1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait may digivolve into a [Bird Dragon] and [LIBERATOR] trait Digimon card in the hand with the digivolution cost reduced by 3.",
                "【自分のターン】自分の「風真照人」がレストしたとき、≪ディレイ≫。・特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体を手札の特徴に「鳥竜型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化できる。",
                "【我方回合】我方的「風真照人」休息時，《延遲》。・我方1隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝可以耗費進化消耗值-3進化成手牌中擁有「鳥龍型」和「界放者」特徵的數碼寶貝卡。",
                "【我方的回合】当我方的“风真照人”转换为休息状态时，《延迟》。\n·可以将我方1只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝以需支付的进化费用-3进化成手牌中拥有“鸟龙型”和“界放者”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): free play + place in battle.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        // In-battle [Your Turn] ＜Delay＞: on your Shoto Kazama suspending, the discounted digivolve.
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(your_shoto_suspended)),
                stages: &DELAY_DIGIVOLVE_STAGES,
            },
        ),
        // [Security]: activate this card's [Main] effects.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Shoto Kazama] Tamer (the free-play target + the ＜Delay＞ suspend trigger source).
    static SHOTO: CardDef = CardDef {
        number: "T-SHOTO",
        name: "風真照人",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Pteromon] Digimon (a free-play target).
    static PTEROMON: CardDef = CardDef {
        number: "T-PTERO",
        name: "プテロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BIRD_DRAGON],
        ..CardDef::EMPTY
    };
    // A green Lv.5 鳥竜型 host — it contains 「鳥」, so it is a legal digivolve host.
    static HOST5: CardDef = CardDef {
        number: "T-HOST5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[
            crate::TypeTrait::BIRD_DRAGON,
            crate::TypeTrait::VORTEX_WARRIORS,
        ],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Bird Dragon] AND [LIBERATOR] hand target (digivolves from Lv.5 green for cost 4 → −3 = 1).
    static TARGET6: CardDef = CardDef {
        number: "T-TGT6",
        name: "Target6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BIRD_DRAGON, crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A Lv.6 target with only [Bird Dragon] (NOT [LIBERATOR]) — Q5944: NOT a legal target.
    static TARGET6_NOLIB: CardDef = CardDef {
        number: "T-TGT6N",
        name: "Target6nomon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BIRD_DRAGON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    // [Main]: play a [Shoto Kazama] from hand for free, THEN place this Option in the battle area.
    #[test]
    fn main_plays_shoto_then_places_option() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &PTEROMON]);
        let mut g = base();
        // §4-22: using this Green Option needs a Green field source — a green Digimon on the board.
        g.players[0].battle.push(inst(50, &["T-PTERO"], false));
        g.players[0].hand = vec!["EX11-072".into(), "T-SHOTO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHOTO")),
            "Shoto Kazama was played for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-072")),
            "the Option was placed in the battle area, not trashed"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX11-072"),
            "placed, not trashed"
        );
    }

    // [Main] declining the free play still places the Option in the battle area.
    #[test]
    fn main_decline_play_still_places_option() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &PTEROMON]);
        let mut g = base();
        // §4-22: using this Green Option needs a Green field source — a green Digimon on the board.
        g.players[0].battle.push(inst(50, &["T-PTERO"], false));
        g.players[0].hand = vec!["EX11-072".into(), "T-SHOTO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-072")),
            "the Option is placed even when the play is declined"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SHOTO"),
            "Shoto not played (declined)"
        );
    }

    // A Tamer whose [Main] suspends iid 2 — the real ＜Delay＞ trigger for the box below.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendermon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // effect[1] (index 1) end-to-end: the placed Option really watches the board — suspending Shoto
    // Kazama really digivolves the host into the [Bird Dragon]+[LIBERATOR] card at −3.
    #[test]
    fn shoto_suspend_end_to_end_digivolves_at_minus_three() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &HOST5, &TARGET6, &PTEROMON, &SUSPENDER]);
        let mut g = base();
        g.memory = 5;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-072"], false).with_effect_placement()); // the placed Option
        g.players[0].battle.push(inst(2, &["T-SHOTO"], false)); // the Shoto that gets suspended
        g.players[0].battle.push(inst(3, &["T-HOST5"], false)); // the digivolve host
        g.players[0].battle.push(inst(4, &["T-SUSP"], false));
        g.players[0].hand = vec!["T-TGT6".into()];
        g.players[0].deck = vec!["T-PTERO".into(); 3]; // §8-1-3 draw after the digivolve
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 4 },
            &[
                Answer::Bool(true),          // trash the placed Option as the Delay cost
                Answer::Indices(vec![0, 1]), // select the hand card and host after payment
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "Shoto Kazama really suspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-TGT6"),
            "the host digivolved into the [Bird Dragon]+[LIBERATOR] card"
        );
        assert_eq!(c.memory, 5 - 1, "line cost 4 − 3 = 1 paid");
    }

    #[test]
    fn real_shoto_delay_consumes_option_only_after_placement_turn_and_on_your_turn() {
        use crate::cards::{card_ex7_036, card_st18_10, card_st18_14};
        let reg = Registry::new(vec![
            &CARD,
            &card_st18_14::CARD,
            &card_st18_10::CARD,
            &card_ex7_036::CARD,
            &PTEROMON,
            &SUSPENDER,
        ]);
        for (turn, entered_turn, accept) in
            [(0, 0, true), (0, 3, true), (1, 0, true), (0, 0, false)]
        {
            let mut g = base();
            g.turn = turn;
            g.memory = if turn == 0 { 5 } else { -5 };
            g.players[0].battle.push(
                inst(1, &["EX11-072"], false)
                    .with_effect_placement()
                    .with_entered_turn(entered_turn),
            );
            g.players[0].battle.push(inst(2, &["ST18-14"], false));
            g.players[0].battle.push(inst(3, &["ST18-10"], false));
            g.players[turn].battle.push(inst(4, &["T-SUSP"], false));
            g.players[0].hand = vec!["EX7-036".into()];
            g.players[0].deck = vec!["T-PTERO".into(); 3];
            let allowed = turn == 0 && entered_turn != 3;
            let evolves = allowed && accept;
            let script = if evolves {
                vec![
                    Answer::Bool(true),
                    Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
                    Answer::Iids(vec![3]),
                ]
            } else if allowed {
                vec![Answer::Bool(false)]
            } else {
                vec![]
            };
            let mut e = Engine::new(g, &reg);
            act_scripted(&mut e, Action::ActivateMain { iid: 4 }, &script);
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(if evolves { "EX7-036" } else { "ST18-10" })
            );
            assert_eq!(c.players[0].battle.iter().any(|i| i.iid == 1), !evolves);
            assert_eq!(
                c.players[0]
                    .trash
                    .iter()
                    .filter(|card| *card == "EX11-072")
                    .count(),
                usize::from(evolves)
            );
            assert_eq!(c.players[0].deck.len(), if evolves { 2 } else { 3 });
            assert_eq!(
                c.memory,
                if evolves {
                    4
                } else if turn == 0 {
                    5
                } else {
                    -5
                }
            );
        }
    }

    #[test]
    fn delay_cost_can_be_paid_with_no_evolution_target() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &SUSPENDER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["EX11-072"], false).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-SHOTO"], false));
        g.players[0].battle.push(inst(4, &["T-SUSP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 4 },
            &[Answer::Bool(true)],
        );
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card == "EX11-072")
        );
        assert_eq!(e.committed().memory, 5);
    }

    // [Security] (effect index 2): a checked copy activates the [Main] body — the free play half
    // lands even though a security card can never become a placed battle-area Option.
    #[test]
    fn security_activates_the_main_free_play() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &PTEROMON]);
        let mut g = base();
        g.turn = 1;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.players[1].battle.push(inst(9, &["T-PTERO"], false));
        g.players[0].security = vec![SecCard::down("EX11-072".into())];
        g.players[0].hand = vec!["T-SHOTO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // Shoto Kazama out of the hand
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHOTO")),
            "Shoto Kazama was played for free off the security check"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [Your Turn] ＜Delay＞: with the Option in the battle area, suspending your Shoto Kazama triggers
    // the discounted digivolve of a valid host into a [Bird Dragon] AND [LIBERATOR] hand card.
    #[test]
    fn shoto_suspend_triggers_discounted_digivolve() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &HOST5, &TARGET6]);
        let mut g = base();
        g.memory = 5;
        // The placed Option, an unsuspended Shoto Kazama Tamer, and a valid host.
        g.players[0]
            .battle
            .push(inst(1, &["EX11-072"], false).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-SHOTO"], false));
        g.players[0].battle.push(inst(3, &["T-HOST5"], false));
        g.players[0].hand = vec!["T-TGT6".into()];
        g.players[0].deck = vec!["T-PTERO".into(); 3]; // §8-1-3 draw after the digivolve
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![
            0, 1,
        ]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-072".into()),
            0,
            crate::LiveEvent::Suspended {
                members: vec![crate::SuspensionData {
                    iid: 2,
                    owner: 0,
                    by_effect: true,
                    facts: crate::CardAtEvent::capture(&g, &reg, 2).expect("subject"),
                }],
            },
            When::WhenSuspended,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_shoto_suspend_digivolve(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::BlastDigivolve { target: expected_instance_0, hand_index, payment: Payment::PrintedCost { discount: 3 } } if expected_instance_0.eq(&ctx.game.test_reference(3)) && (ctx.game.own_hand().get(*hand_index).is_some_and(|card| card == "T-TGT6")))),
                "the host digivolves into the [Bird Dragon]+[LIBERATOR] card at −3, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Q5944: a hand card with ONLY [Bird Dragon] (no [LIBERATOR]) is NOT a legal digivolve target, so
    // the ＜Delay＞ box finds no pool and does nothing.
    #[test]
    fn digivolve_requires_both_traits_q5944() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &HOST5, &TARGET6_NOLIB]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["EX11-072"], false).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-SHOTO"], false));
        g.players[0].battle.push(inst(3, &["T-HOST5"], false));
        g.players[0].hand = vec!["T-TGT6N".into()]; // only [Bird Dragon]
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-072".into()),
            0,
            crate::LiveEvent::Suspended {
                members: vec![crate::SuspensionData {
                    iid: 2,
                    owner: 0,
                    by_effect: true,
                    facts: crate::CardAtEvent::capture(&g, &reg, 2).expect("subject"),
                }],
            },
            When::WhenSuspended,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                on_shoto_suspend_digivolve(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a [Bird Dragon]-only card (no [LIBERATOR]) is not a legal target (Q5944)"
        );
    }

    // Scope: an OPPONENT's Shoto Kazama suspending does NOT trigger (the box reads "YOUR").
    #[test]
    fn opponent_shoto_suspend_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &HOST5, &TARGET6]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["EX11-072"], false).with_effect_placement());
        g.players[0].battle.push(inst(3, &["T-HOST5"], false));
        g.players[0].hand = vec!["T-TGT6".into()];
        g.players[1].battle.push(inst(20, &["T-SHOTO"], false)); // opponent's Shoto
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-072".into()),
            0,
            crate::LiveEvent::Suspended {
                members: vec![crate::SuspensionData {
                    iid: 20,
                    owner: 1,
                    by_effect: true,
                    facts: crate::CardAtEvent::capture(&g, &reg, 20).expect("subject"),
                }],
            },
            When::WhenSuspended,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                on_shoto_suspend_digivolve(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an opponent's Shoto Kazama suspending does not trigger (owner scope)"
        );
    }
}
