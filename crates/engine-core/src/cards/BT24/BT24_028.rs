//! BT24-028 Divermon（ハンギョモン） — Digimon / Blue / Lv.5 / DP 6000 / play 6 / Ultimate / Data /
//!   [Aquabeast]/[Titan]/[TS].
//! Digivolve: Blue Lv.4: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Aqua] or [Sea Animal] in any trait or
//!     w/[TS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] By placing 1 level 5 or lower blue [TS] trait Digimon card from
//!     your hand as this Digimon's bottom digivolution card, until your opponent's turn ends,
//!     this Digimon can't be deleted in battle and gains ＜Blocker＞.
//!   [Your Turn] When this Digimon unsuspends, it may digivolve into [Neptunemon] in the hand
//!     without paying the cost.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] You may play 1 level 4 or lower blue Digimon card with the
//!     [TS] trait from this Digimon's digivolution cards without paying the cost.
//! Security: (none)
//! Q&A: Q5608 — the unsuspend-phase digivolve into [Neptunemon] resolves DURING the unsuspend
//!   phase (its [When Digivolving] effects activate there).
//!
//! References: §15-7, §16-26.

use crate::card_query::catalog::bt24_028 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_028::BLAST_GATE;
use crate::decision::prompt::catalog::bt24_028::NEPTUNE_PICK;
use crate::decision::prompt::catalog::bt24_028::PLACE_GATE;
use crate::decision::prompt::catalog::bt24_028::PLACE_PICK;
use crate::decision::prompt::catalog::bt24_028::PLAY_GATE;
use crate::decision::prompt::catalog::bt24_028::PLAY_PICK;

/// The special-condition source predicate: 「特徴に「水棲」を含むLv.4/特徴に「TS」を持つLv.4」.
fn lv4_aqua_sea_or_ts(d: &LiveCard<'_>) -> bool {
    d.is_level(4)
        && (d.matches_trait(&query::PRINTED_1)
            || has_aqua_trait(d, &crate::card_query::catalog::bt24_028::TRAIT_CONTAINS_1))
}

/// A ≤Lv.5 blue [TS] Digimon card (the place-under cost candidate; printed colours — hand card).
fn le5_blue_ts_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|lv| lv <= 5)
        && d.printed_colors().contains(&Color::Blue)
        && crate::card_query::catalog::bt24_028::PRINTED_1.matches(&d)
}

/// A ≤Lv.4 blue [TS] Digimon card (the inherited play-from-under candidate).
fn le4_blue_ts_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|lv| lv <= 4)
        && d.printed_colors().contains(&Color::Blue)
        && crate::card_query::catalog::bt24_028::PRINTED_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: by placing a ≤Lv.5 blue [TS] Digimon card from hand as this
/// Digimon's bottom digivolution card, this can't be deleted in battle + gains ＜Blocker＞ until
/// the opponent's turn ends.
static PLACE_THEN_FORTIFY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: le5_blue_ts_digimon,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let duration = until_their_turn_end(ctx);

            Ok(Outcome::Sequence(vec![
                Op::GrantImmunity {
                    targets: vec![me.clone()],
                    immunity: Immunity::DeletionInBattle,
                    duration: duration.clone(),
                },
                Op::GrantKeyword {
                    targets: vec![me],
                    keyword: Kw::Blocker,
                    duration,
                },
            ]))
        }),
    }),
};

/// `[Your Turn]` `When::WhenUnsuspended` (self): may digivolve into [Neptunemon] in hand free
/// (requirements still checked — only the cost is waived).
fn unsuspend_blast_neptunemon(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "this Digimon"
    }
    // "without paying the cost" waives only the cost — Q-family §16-26 convention.
    let cands: Vec<usize> = ctx.blast_digivolve_candidates(&me, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_NEPTUNEMON.matches(&d)
    });
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&BLAST_GATE, |ctx| {
        let Some(&pos) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &NEPTUNE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: into,
            payment: Payment::WithoutPaying, // without paying the cost
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[When Attacking][OPT]`: play a ≤Lv.4 blue [TS] Digimon under-card free.
fn inherited_attack_play_under(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing); // the carrier's Digimon is the attacker
    }
    let Some(inst) = ctx.game.instance(&iid) else {
        return Ok(Outcome::Nothing);
    };
    let eligible: Vec<usize> = inst
        .under_cards(ctx.registry)
        .filter(|(_, d)| le4_blue_ts_digimon(*d))
        .map(|(i, _)| i)
        .collect();
    if eligible.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = eligible
            .iter()
            .map(|&position| (iid.clone(), position))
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
    number: "BT24-028",
    name: "ハンギョモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    // [Special Digivolution Condition] Lv.4 w/[Aqua]|[Sea Animal] in any trait or w/[TS]: Cost 3
    // — the trait-substring OR needs the N10 predicate line (no colour requirement).
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: None,
        from_pred: Some(lv4_aqua_sea_or_ts),
        cost: 3,
        condition: |_| true,
    }],
    traits: &[
        crate::TypeTrait::AQUABEAST,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 level 5 or lower blue [TS] trait Digimon card from your hand as this Digimon's bottom digivolution card, until your opponent's turn ends, this Digimon can't be deleted in battle and gains ＜Blocker＞.",
                "【登場時】【進化時】自分の手札から、特徴に「TS」を持つ青のLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、このデジモンは≪ブロッカー≫を得て、バトルで消滅しない。",
                "【登場時】【進化時】從我方手牌中，將1張擁有「TS」特徵藍色Lv.5以下的數碼寶貝卡放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝獲得《格擋》、不會在對戰中消滅。",
                "【登场时】【进化时】可从我方的手牌中，将1张拥有“TS”特征且等级不高于Lv.5的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，此数码宝贝获得《阻挡者》效果，且不会因战斗而被消灭。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may play 1 level 4 or lower blue Digimon card with the [TS] trait from this Digimon's digivolution cards without paying the cost.",
                "【アタック時】[ターンに1回]このデジモンの進化元から、特徴に「TS」を持つ青のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］從此數碼寶貝的進化元中，1張擁有「TS」特徵藍色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]可以从此数码宝贝的进化源中，不支付费用登场1张拥有“TS”特征且等级不高于Lv.4的蓝色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon unsuspends, it may digivolve into [Neptunemon] in the hand without paying the cost.",
                "【自分のターン】このデジモンがアクティブになったとき、このデジモンを手札の「ネプトゥーンモン」にコストを支払わずに進化できる。",
                "【我方回合】此數碼寶貝為活動狀態時，此數碼寶貝不需耗費消耗值即可進化成手牌中的「尼普頓獸」。",
                "【我方的回合】当此数码宝贝转换为活跃状态时，可以不支付费用将此数码宝贝进化成手牌中的“尼普顿兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_FORTIFY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_FORTIFY_STAGES,
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unsuspend_blast_neptunemon(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_play_under(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ≤Lv.5 blue [TS] Digimon (place-under cost / play-under candidate at Lv.3).
    static BLUETS3: CardDef = CardDef {
        number: "T-BTS3",
        name: "Bluetsthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A [Neptunemon] whose printed line accepts a blue Lv.5 source.
    static NEPT: CardDef = CardDef {
        number: "T-NEP",
        name: "ネプトゥーンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::OLYMPOS_XII],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: place the hand blue [TS] Digimon at the stack BOTTOM; Divermon gains ＜Blocker＞
    // and the can't-be-deleted-in-battle immunity.
    #[test]
    fn on_play_places_under_and_fortifies() {
        let reg = Registry::new(vec![&CARD, &BLUETS3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-028".into(), "T-BTS3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        let diver = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT24-028"))
            .expect("Divermon in play");
        assert_eq!(
            diver.stack_bottom().map(String::as_str),
            Some("T-BTS3"),
            "the hand card became the BOTTOM digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, diver.iid, Property::Blocker),
            "gains ＜Blocker＞"
        );
        assert!(
            crate::collect_modifiers(c, &reg, diver.iid)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::DeletionInBattle))),
            "can't be deleted in battle"
        );
    }

    // [Your Turn] unsuspend (Q5608: during the unsuspend phase): Divermon digivolves into the
    // hand [Neptunemon] without paying the cost.
    #[test]
    fn unsuspend_digivolves_into_neptunemon_free() {
        let reg = Registry::new(vec![&CARD, &NEPT, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; passing runs p0's unsuspend phase
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-028"], true)); // Divermon SUSPENDED
        g.players[0].hand = vec!["T-NEP".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-NEP"),
            "Divermon digivolved into [Neptunemon] on unsuspending"
        );
    }

    // Inherited [When Attacking][OPT]: play the buried ≤Lv.4 blue [TS] Digimon free.
    #[test]
    fn inherited_plays_under_card_when_attacking() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUETS3, &TOP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Stack bottom→top: the Lv.3 blue [TS] card, Divermon (the inherited carrier), the top.
        g.players[0]
            .battle
            .push(inst(1, &["T-BTS3", "BT24-028", "T-TOP"], false));
        g.players[1].security = vec!["T-FILL".into()];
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
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-BTS3")),
            "the buried blue [TS] Digimon was played out for free"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(2),
            "the host stack lost the played under-card"
        );
        assert_eq!(c.memory, 5, "the play was free");
    }

    // The special digivolve line: an [Aquabeast] Lv.4 (via the 「水棲」 fragment) qualifies at
    // cost 3 even though it is NOT blue.
    #[test]
    fn special_line_accepts_aqua_substring_source() {
        static AQUA4: CardDef = CardDef {
            number: "T-AQ4",
            name: "Aquafourmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red], // not blue — only the special line applies
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::AQUABEAST],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &AQUA4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-AQ4"], false));
        g.players[0].hand = vec!["BT24-028".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Decline the optional [When Digivolving] place-under (no candidate anyway).
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("BT24-028"),
            "digivolved via the special trait-substring line"
        );
        assert_eq!(c.memory, 7, "cost 3 paid (10 → 7)");
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Divermon places a hand blue [TS] Digimon at the stack bottom and fortifies it.
    #[test]
    fn when_digivolving_places_under_and_fortifies() {
        static HOST4: CardDef = CardDef {
            number: "T-HOST4",
            name: "Host4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST4, &BLUETS3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST4"], false));
        g.players[0].hand = vec!["BT24-028".into(), "T-BTS3".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let diver = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Divermon in play");
        assert_eq!(
            diver.stack_bottom().map(String::as_str),
            Some("T-BTS3"),
            "the hand card became the BOTTOM digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, diver.iid, Property::Blocker),
            "gains ＜Blocker＞"
        );
        assert!(
            crate::collect_modifiers(c, &reg, diver.iid)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::DeletionInBattle))),
            "can't be deleted in battle"
        );
    }
}
