//! BT22-024 MarineBullmon（マリンブルモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Mollusk][LIBERATOR]. (Rule) Trait: Has [Aquatic] Type.
//! Digivolve: Blue Lv.4: Cost 3.
//! [Effect]
//!   {Hand} [Main] If you have [Yao Qinglan], by placing 1 [Shellmon] from your trash as any of your
//!     [Sangomon]'s bottom digivolution card, it digivolves into this card for a digivolution cost of
//!     3, ignoring digivolution requirements.
//!   ＜Decode (Lv.4 w/[Aqua]/[Sea Animal] in any trait)＞
//! [Inherited]
//!   [End of Attack] [Once Per Turn] You may play 1 level 4 or lower Digimon card with [Aqua] or
//!     [Sea Animal] in any of its traits from this Digimon's digivolution cards without paying the
//!     cost.
//! [Security] (none)
//! Q&A: Q4876 — combined with BT21-031 [Sangomon]'s own reduction the digivolution cost can drop to 2
//!   (a WouldDigivolve reduction window). Q4877 — this cannot be activated together with another
//!   digivolve effect (e.g. P-104 [Mental Training]) at the same time.

use crate::card_query::catalog::bt22_024 as query;
use crate::cards::prelude::*;

static DEC: DecodeSpec = DecodeSpec {
    trait_fragments: &["水棲"],
    level: Some(4),
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::bt22_024::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt22_024::PLAY_GATE;
use crate::decision::prompt::catalog::bt22_024::PLAY_PICK;
use crate::decision::prompt::catalog::bt22_024::SANGOMON_PICK;

fn is_yao_qinglan(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}
fn is_sangomon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_2)
}
fn is_shellmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_3)
}
fn le4_aqua_sea(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|lv| lv <= 4)
        && has_aqua_trait(&d, &crate::card_query::catalog::bt22_024::TRAIT_CONTAINS_1)
}

/// `{Hand}[Main]`: place a [Shellmon] from trash under a [Sangomon] and digivolve it into this card
/// for cost 3, ignoring requirements — if you have [Yao Qinglan].
/// §15-8-4-4-1: the `{Hand}[Main]` is declarable only while every half of its cost can be
/// performed — [Yao Qinglan] on the field, a [Sangomon] to place under, and a [Shellmon] in the
/// trash to place.
fn can_declare_the_hand_main(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    controls_field_card(ctx.game, ctx.registry, p, |d| is_yao_qinglan(d))
        && ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| is_sangomon(&d)))
        && ctx
            .game
            .trash(p)
            .iter()
            .any(|c| ctx.registry.get(c).is_some_and(|card| (is_shellmon)(&card)))
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.activating_hand_idx().is_some()
            && controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
                is_yao_qinglan(d)
            })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon())
                        .into_iter()
                        .filter(|iid| {
                            top_card_def(ctx.game, ctx.registry, iid)
                                .is_some_and(|d| is_sangomon(&d))
                        })
                        .collect()
                },
                prompt: &SANGOMON_PICK,
                auto_single: false,
            },
            accept: |card| is_shellmon(&card),
            count: CostCardCount::Exact(1),
            auto_all: false,
            prompt: &CARD_PLACEMENT_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index,
                    payment: Payment::Specified(3), // "for a digivolution cost of 3, ignoring digivolution requirements",
                    requirements: crate::effect_evolution::catalog::bt22_024::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

/// Inherited `[End of Attack][OPT]`: play a Lv.4-or-lower [Aquatic]/[Sea Animal] under-card free.
fn inherited_end_of_attack(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Qualifying digivolution cards, kept with their real stack index. Face-down ones have no
    // card information (§4-7-9) and can never qualify.
    let matching: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| le4_aqua_sea(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing); // no eligible under-card → no offer
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        // §15-10 / §15-11-1: "1 Digimon card" among several qualifying ones is a chosen target, and
        // §15-10 puts the choice with "you" — the controller. Evidence A− (rulebook definitions).
        let locations: Vec<_> = matching
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-024",
    name: "マリンブルモン",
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
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
    properties: &[Property::Decode { spec: &DEC }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] If you have [Yao Qinglan], by placing 1 [Shellmon] from your trash as any of your [Sangomon]'s bottom digivolution card, it digivolves into this card for a digivolution cost of 3, ignoring digivolution requirements.＜Decode (Lv.4 w/[Aqua]/[Sea Animal] in any trait)＞",
                "{手札}【メイン】自分の「姚青嵐」がいるなら、自分のトラッシュから、「シェルモン」1枚を自分の「サンゴモン」の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化させる。≪デコード《特徴「水棲」を含むLv.4》≫",
                "｛手牌｝【主要】若場上存在我方的「姚青嵐」，從我方廢卡區中，將1張「貝殼獸」放置在我方的「珊瑚獸」的進化元下面，該數碼寶貝可無視進化條件耗費進化消耗值3進化成這張卡片。《解碼《含有「水棲」特徵Lv.4》》",
                "{手牌}【主要】若我方的场上存在“姚青岚”，则可从我方的废弃区中，将1张“贝壳兽”置于我方“珊瑚兽”的进化源最下方，并将该数码宝贝无视进化条件且支付3费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] You may play 1 level 4 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from this Digimon's digivolution cards without paying the cost.",
                "【アタック終了時】[ターンに1回]このデジモンの進化元から、特徴に「水棲」を含むLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】［每回合1次］從此數碼寶貝的進化元中，1張含有「水棲」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击结束时】[每回合1次]可以从此数码宝贝的进化源中，不支付费用登场1张特征中包含“水栖”且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_declare_the_hand_main)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YAO: CardDef = CardDef {
        number: "T-YAO",
        name: "姚青嵐",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SANGO: CardDef = CardDef {
        number: "T-SAN",
        name: "サンゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MOLLUSK],
        ..CardDef::EMPTY
    };
    static SHELL: CardDef = CardDef {
        number: "T-SHE",
        name: "シェルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MOLLUSK],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    static AQUA4: CardDef = CardDef {
        number: "T-AQ4",
        name: "Aqua4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static AQUA4B: CardDef = CardDef {
        number: "T-AQ4B",
        name: "Aqua4bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static HOST_TOP: CardDef = CardDef {
        number: "T-HTOP",
        name: "HostTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static WEAK_SEC: CardDef = CardDef {
        number: "T-WSEC",
        name: "Weaksecmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited [End of Attack][Once Per Turn] (effect index 1): after attacking, play a Lv.4-or-
    // lower [Aquatic]/[Sea Animal] digivolution card from this Digimon's own stack for free.
    #[test]
    fn inherited_end_of_attack_plays_under_card_free() {
        let reg = Registry::new(vec![&CARD, &AQUA4, &HOST_TOP, &WEAK_SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 60;
        // AQUA4 (Lv.4 [Sea Animal]) buried under MarineBullmon buried under a strong top card.
        g.players[0]
            .battle
            .push(inst(1, &["T-AQ4", "BT22-024", "T-HTOP"], false));
        g.players[1].security = vec!["T-WSEC".into()]; // weaker than the attacker — it survives
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the only qualifying digivolution card
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AQ4")),
            "the [Sea Animal] under-card was played for free"
        );
    }

    // §15-10 / §15-11-1: "1 level 4 or lower Digimon card with [Aqua]/[Sea Animal]" among several
    // qualifying digivolution cards is a CHOSEN target, and §15-10 puts the choice with "you".
    // Picking the second candidate must play the second one.
    #[test]
    fn the_player_chooses_which_qualifying_digivolution_card_is_played() {
        let reg = Registry::new(vec![&CARD, &SHELL, &AQUA4, &AQUA4B, &HOST_TOP, &WEAK_SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 60;
        // Two qualifying digivolution cards under MarineBullmon, which is itself a digivolution
        // card of the attacker: slots 1 (T-AQ4) and 2 (T-AQ4B). Slot 0 is a non-qualifying
        // Shellmon, so the second candidate is NOT the second slot — a pick answered by its
        // position in the list must still land on the real slot.
        g.players[0].battle.push(inst(
            1,
            &["T-SHE", "T-AQ4", "T-AQ4B", "BT22-024", "T-HTOP"],
            false,
        ));
        g.players[1].security = vec!["T-WSEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![1])))), // the SECOND qualifying digivolution card
            ],
            |d| {
                if let DecisionKind::ChooseCards { options, .. } = d.kind.selection_kind() {
                    candidates = options.clone();
                }
            },
        );
        assert_eq!(
            candidates,
            vec!["T-AQ4".to_string(), "T-AQ4B".to_string()],
            "both qualifying digivolution cards are offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AQ4B")),
            "the digivolution card the player chose was the one played"
        );
    }

    #[test]
    fn structure_decode_lv4() {
        assert!(matches!(
            CARD.properties.first(),
            Some(Property::Decode { spec }) if spec.level == Some(4)
        ));
    }

    // {Hand}[Main]: with Yao Qinglan + Shellmon in trash + a Sangomon host, place Shellmon under
    // Sangomon and digivolve it into MarineBullmon for cost 3.
    #[test]
    fn hand_main_digivolves_sangomon_into_marinebullmon() {
        let reg = Registry::new(vec![&CARD, &YAO, &SANGO, &SHELL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-024".into()];
        g.players[0].trash = vec!["T-SHE".into()];
        g.players[0].deck = vec!["T-SHE".into()]; // §8-1-3 draw
        g.players[0].battle.push(inst(1, &["T-SAN"], false)); // the Sangomon host
        g.players[0].battle.push(inst(2, &["T-YAO"], false)); // Yao Qinglan
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.into_iter().next().unwrap_or(0)]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT22-024"),
            "Sangomon digivolved into MarineBullmon"
        );
        // Stack: Shellmon (bottom) + Sangomon + MarineBullmon.
        assert_eq!(host.stack_bottom().map(String::as_str), Some("T-SHE"));
        assert!(
            c.players[0].trash.iter().all(|c| c != "T-SHE"),
            "Shellmon left the trash"
        );
    }

    // §15-7-4: declining the gate places nothing and leaves this card in hand.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &YAO, &SANGO, &SHELL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-024".into()];
        g.players[0].trash = vec!["T-SHE".into()];
        g.players[0].battle.push(inst(1, &["T-SAN"], false));
        g.players[0].battle.push(inst(2, &["T-YAO"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision: {other:?}"), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SHE"),
            "the [Shellmon] stayed in the trash"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT22-024"),
            "MarineBullmon stayed in hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "the [Sangomon] did not digivolve"
        );
    }

    // §15-8-4-4-1: with no [Shellmon] in the trash the cost cannot be performed, so the
    // {Hand}[Main] is not offered at all; putting one in the trash makes it declarable.
    #[test]
    fn hand_main_is_not_offered_without_a_shellmon_to_place() {
        let reg = Registry::new(vec![&CARD, &YAO, &SANGO, &SHELL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-YAO"], false));
        g.players[0].battle.push(inst(2, &["T-SAN"], false));
        g.players[0].hand = vec!["BT22-024".into()];
        let action = Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action),
            "no [Shellmon] in the trash → the cost cannot be performed"
        );
        g.players[0].trash = vec!["T-SHE".into()];
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action),
            "with a [Shellmon] in the trash it is declarable"
        );
    }
}
