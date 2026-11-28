//! EX12-015 Gokuumon（ゴクウモン） — digimon / red·yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Beastkin]·[Shambala]·[SW].
//! Digivolve: colors red·yellow; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕特徴「シャンバラ」を持つLv.4:コスト3
//! ≪突進≫【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-4000。その後、ターン終了まで、特徴「SW」を持つ他の自分のデジモン1体は≪連携≫を得て、そのデジモンでアタックできる。
//! [特殊登場] デジクロス-2:Lv.5以下の、「ゴクウモン」の記述があるか特徴「SW」を持つデジモンカード1枚
//! Inherited: 【アタック時】[ターン1回]DP6000以下の相手のデジモン1体を消滅できる。
//! Security: (none)

use crate::cards::prelude::*;

// The DigiXros slot as the four faces print it; the fields alone cannot state the OR.
use crate::decision::prompt::catalog::ex12_015::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_015::DELETE_GATE;
use crate::decision::prompt::catalog::ex12_015::DELETE_PICK;
use crate::decision::prompt::catalog::ex12_015::XROS_HEADING;

/// The DigiXros material: a Lv.≤5 DIGIMON card with [Gokuumon] in its text OR the [SW] trait
/// (the EX12-056 slot, NEW-10 `is`).
fn gokuumon_text_or_sw_le5(d: &LiveCard<'_>) -> bool {
    d.is_level_at_most(5)
        && (crate::card_query::catalog::ex12_015::TEXT_GOKUUMON.matches(d)
            || crate::card_query::catalog::ex12_015::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: -4000 DP to 1 opponent Digimon until their turn ends, then
/// the shared "1 of your other [SW] trait Digimon may gain ＜Alliance＞ … and attack" step.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -4000,
            duration: until_their_turn_end(ctx),
        });
    }
    let me = ctx.self_iid.clone();
    if ops.is_empty() {
        other_sw_alliance_then_attack(
            ctx,
            me,
            &crate::card_query::catalog::ex12_015::TRAIT_EXACT_1,
        )
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            other_sw_alliance_then_attack(
                ctx,
                me,
                &crate::card_query::catalog::ex12_015::TRAIT_EXACT_1,
            )
        }))
    }
}

/// Inherited `[When Attacking][Once Per Turn]`: optional delete of 1 opponent Digimon with 6000
/// EFFECTIVE DP or less (gate → mandatory pick; the gate is skipped with no candidate, so the
/// `[Once Per Turn]` key is not spent on an empty board).
fn inherited_delete(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-015",
    name: "ゴクウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.4 w/[Shambala] trait (no colour gate).
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            is: Some(gokuumon_text_or_sw_le5),
            heading: Some(&XROS_HEADING),
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【アタック時】[ターン1回]DP6000以下の相手のデジモン1体を消滅できる。",
                "【攻擊時】［每回合1次］可以消滅對方1隻DP值6000以下的數碼寶貝。",
                "【攻击时】[每回合1次]可以消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -4000 DP until their turn ends. Then, 1 of your other Digimon with the [SW] trait may gain ＜Alliance＞ for the turn and attack.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-4000。その後、ターン終了まで、特徴「SW」を持つ他の自分のデジモン1体は≪連携≫を得て、そのデジモンでアタックできる。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-4000。之後，在回合結束前，我方1隻其他擁有「SW」特徵的數碼寶貝獲得《聯手》、可以使用該數碼寶貝進行攻擊。",
                "【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-4000。此后，直到回合结束为止，我方另1只拥有“SW”特征的数码宝贝可以获得《联协》效果，并用该数码宝贝进行攻击。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_delete(ctx),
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

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    static BIG: CardDef = CardDef {
        number: "T-BIG15",
        name: "T-BIG15",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL15",
        name: "T-SMALL15",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HOST6: CardDef = CardDef {
        number: "T-HOST15",
        name: "T-HOST15",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC15",
        name: "T-SEC15",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Red Lv.4 digivolve target for the printed line (cost 4).
    static HOST4: CardDef = CardDef {
        number: "T-HOST415",
        name: "T-HOST415",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-015");
        assert_eq!(CARD.colors, &[Color::Red, Color::Yellow]);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual colour = OR lines"
        );
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "2 standard lines + the [Shambala] SDC"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シャンバラ"] && r.level == Some(4) && r.cost == 3)
        );
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(
            CARD.digixros[0].cost_reduction, 2,
            "DigiXros -2 per material"
        );
        assert!(CARD.properties.contains(&Property::Raid));
    }

    #[test]
    fn xros_material_accepts_non_sw_gokuumon_text_and_rejects_lv6() {
        // BT12-039 Gokuumon (no [SW] trait) qualifies via `has_gokuumon_in_text`; a Lv.6 [SW]
        // card fails the level cap — the NEW-10 `is` predicate carries the whole line.
        static OLD_GOKUU: CardDef = CardDef {
            number: "BT12-039",
            name: "ゴクウモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::BEASTKIN],
            ..CardDef::EMPTY
        };
        static SW6: CardDef = CardDef {
            number: "T-SW6X",
            name: "T-SW6X",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::SW],
            ..CardDef::EMPTY
        };
        assert!(
            gokuumon_text_or_sw_le5(&LiveCard::loose(&OLD_GOKUU)),
            "text member without [SW]"
        );
        assert!(
            !gokuumon_text_or_sw_le5(&LiveCard::loose(&SW6)),
            "Lv.6 fails the Lv.≤5 cap"
        );
    }

    // [On Play]: the mandatory -4000 lands with `UntilNextTurn` (fired on your turn — it must
    // survive into their turn). With one opponent Digimon the pick is forced (no pause); with no
    // other [SW] Digimon the alliance step is silently skipped.
    #[test]
    fn on_play_gives_minus_4000_until_their_turn_ends() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = game();
        g.players[0].hand = vec!["EX12-015".into()];
        g.players[1].battle.push(inst(10, &["T-BIG15"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 5 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 9000 - 4000);
        let hit = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target");
        assert!(
            hit.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-4000))
                    && matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "\"until their turn ends\" fired on your turn = UntilNextTurn"
        );
    }

    // Q6737: once the alliance gate is accepted, the chosen [SW] ally MUST attack.
    #[test]
    fn alliance_attack_is_forced_once_accepted() {
        static SW_ALLY: CardDef = CardDef {
            number: "T-SWALLY15",
            name: "T-SWALLY15",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::SW],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BIG, &SW_ALLY, &SMALL]);
        let mut g = game();
        g.players[0].hand = vec!["EX12-015".into()];
        g.players[0].battle.push(inst(1, &["T-SWALLY15"]));
        g.players[1].battle.push(inst(10, &["T-BIG15"]));
        let mut sus = inst(11, &["T-SMALL15"]);
        sus.suspended = true;
        g.players[1].battle.push(sus);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&10) {
                        e.answer_choice(Answer::Iids(vec![10])) // the -4000 debuff target
                    } else if options.contains(&1) {
                        e.answer_choice(Answer::Iids(vec![1])) // the [SW] ally pick
                    } else {
                        e.answer_choice(Answer::Iids(vec![])) // decline the ＜Alliance＞ pump offer
                    }
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the alliance-attack gate
                // the forced-attack target mode: [player, "11"] → 1 = the suspended Digimon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(1)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let ally = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ally");
        assert!(
            ally.suspended,
            "the ＜Alliance＞-granted [SW] ally attacked (suspended on declare, Q6737 mandatory)"
        );
    }

    // Inherited [When Attacking][Once Per Turn]: gate → delete a ≤6000 opponent Digimon.
    #[test]
    fn inherited_deletes_low_dp_opponent_on_attack() {
        let reg = Registry::new(vec![&CARD, &HOST6, &SMALL, &SEC]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-015", "T-HOST15"]));
        g.players[1].battle.push(inst(10, &["T-SMALL15"])); // 4000 ≤ 6000
        g.players[1].security = vec![SecCard::down("T-SEC15".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&DELETE_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert!(saw_gate, "the optional delete offered its gate");
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 opponent Digimon was deleted"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Gokuumon gives -4000 DP to an opponent Digimon.
    #[test]
    fn when_digivolving_gives_minus_4000() {
        let reg = Registry::new(vec![&CARD, &HOST4, &BIG]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-HOST415"]));
        g.players[0].hand = vec!["EX12-015".into()];
        g.players[1].battle.push(inst(10, &["T-BIG15"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 9000 - 4000);
    }
}
