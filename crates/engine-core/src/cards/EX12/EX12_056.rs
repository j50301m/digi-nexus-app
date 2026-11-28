//! EX12-056 Cho-Hakkaimon（チョ・ハッカイモン） — Digimon / Black·Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Puppet]/[Shambala]/[SW].
//! Digivolve (standard): Black·Yellow Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Shambala] trait: Cost 3
//! [Special Play Condition] DigiXros -2: 1 Lv.5 or lower Digimon card w/[Gokuumon] in text or
//!   w/[SW] trait
//! [Effect]
//!   ＜Guard＞ (When any of your other Digimon would leave the battle area by your opponent's
//!     effects, by deleting this Digimon, they don't leave.)
//!   [On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, 1 of
//!     your other [SW] trait Digimon may gain ＜Alliance＞ for the turn and attack.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may
//!     change the attack target to this Digimon.
//! [Security] (none)
//!
//! References: Q6851, Q6852, Q6853.

use crate::cards::prelude::*;

// The DigiXros slot as the four faces print it; the fields alone cannot state the OR.
use crate::decision::prompt::catalog::ex12_056::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex12_056::RETARGET_GATE;
use crate::decision::prompt::catalog::ex12_056::XROS_HEADING;

/// The DigiXros material: a Lv.≤5 DIGIMON card with [Gokuumon] in its text OR the [SW] trait.
fn gokuumon_text_or_sw_le5(d: &LiveCard<'_>) -> bool {
    d.is_level_at_most(5)
        && (crate::card_query::catalog::ex12_056::TEXT_GOKUUMON.matches(d)
            || crate::card_query::catalog::ex12_056::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 1＞ 1 opponent Digimon, then the shared
/// "1 of your other [SW] trait Digimon may gain ＜Alliance＞ … and attack" step.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 1,
        });
    }
    let me = ctx.self_iid.clone();
    if ops.is_empty() {
        other_sw_alliance_then_attack(
            ctx,
            me,
            &crate::card_query::catalog::ex12_056::TRAIT_EXACT_1,
        )
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            other_sw_alliance_then_attack(
                ctx,
                me,
                &crate::card_query::catalog::ex12_056::TRAIT_EXACT_1,
            )
        }))
    }
}

/// inherited `[Opponent's Turn][OPT]`: an opponent Digimon attacks → may retarget to the host.
fn inherited_retarget(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Pointless (and confusing) to offer when the host is already the target.
    if ctx
        .game
        .current_attack()
        .as_ref()
        .is_none_or(|a| matches!(&a.target, AttackTarget::Digimon(t) if t == &me))
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&RETARGET_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-056",
    name: "チョ・ハッカイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
    properties: &[Property::Guard],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターン1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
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
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, 1 of your other [SW] trait Digimon may gain ＜Alliance＞ for the turn and attack.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。その後、ターン終了まで、特徴「SW」を持つ他の自分のデジモン1体は≪連携≫を得て、そのデジモンでアタックできる。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。之後，在回合結束前，我方1隻其他擁有「SW」特徵的數碼寶貝獲得《聯手》、可以使用該數碼寶貝進行攻擊。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。此后，直到回合结束为止，我方另1只拥有“SW”特征的数码宝贝可以获得《联协》效果，并用该数码宝贝进行攻击。",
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
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_retarget(ctx),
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
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    static SW_ALLY: CardDef = CardDef {
        number: "T-SWALLY56",
        name: "T-SWALLY56",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SHAMBALA, crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL56",
        name: "T-SMALL56",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER56",
        name: "T-UNDER56",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MID4: CardDef = CardDef {
        number: "T-MID456",
        name: "T-MID456",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-BASE56",
        name: "T-BASE56",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's battle iid 1 (an opponent effect from p0's view).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL56",
        name: "T-OPPDEL56",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn on_play_dedigivolves_then_offers_sw_alliance_attack() {
        let reg = Registry::new(vec![&CARD, &SW_ALLY, &SMALL, &UNDER, &MID4]);
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["EX12-056".into()];
        g.players[0].battle.push(inst(1, &["T-SWALLY56"]));
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER56", "T-MID456"]));
        let mut sus = inst(11, &["T-SMALL56"]);
        sus.suspended = true;
        g.players[1].battle.push(sus);
        let mut e = Engine::new(g, &reg);
        // Answers: De-Digivolve pick (iid 10) → alliance gate yes → ally pick (iid 1) →
        // the forced attack targets the suspended 11 (the only legal Digimon target; the
        // ForceAttack executor also offers the player — target pick answer Number selects).
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // De-Digivolve target
        if r == StepResult::AwaitDecision {
            assert_eq!(
                e.game().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .stack(),
                vec!["T-UNDER56"],
                "dedigivolution resolves before the optional Alliance question"
            );
            r = e.answer_choice(Answer::Bool(true)); // alliance-attack gate
        }
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1])); // the [SW] ally
        }
        // The forced attack pauses for its target mode ([player, "11"] → 1 = the suspended
        // Digimon), then the ally's own ＜Alliance＞ pump offers a suspend partner — decline.
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(1)); // attack the suspended Digimon (iid 11)
        }
        for _ in 0..4 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = e.answer_choice(Answer::Iids(vec![])); // decline the ＜Alliance＞ suspend offer etc.
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-UNDER56"],
            "＜De-Digivolve 1＞ trashed the top card"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-MID456"),
            "the de-digivolved top went to the trash"
        );
        let ally = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            ally.suspended,
            "the ＜Alliance＞-granted [SW] ally attacked (suspended on declare, Q6852 mandatory)"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card ＜De-Digivolve 1＞s an opponent, then offers the [SW] alliance.
    #[test]
    fn when_digivolving_dedigivolves_then_offers_sw_alliance_attack() {
        let reg = Registry::new(vec![&CARD, &SW_ALLY, &SMALL, &UNDER, &MID4, &BASE4]);
        let mut g = game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-BASE56"])); // Black Lv.4 — matches the digivolve req
        g.players[0].battle.push(inst(2, &["T-SWALLY56"]));
        g.players[0].hand = vec!["EX12-056".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER56", "T-MID456"]));
        let mut sus = inst(11, &["T-SMALL56"]);
        sus.suspended = true;
        g.players[1].battle.push(sus);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // De-Digivolve target
        if r == StepResult::AwaitDecision {
            assert_eq!(
                e.game().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .stack(),
                vec!["T-UNDER56"],
                "dedigivolution resolves before the optional Alliance question"
            );
            r = e.answer_choice(Answer::Bool(true)); // alliance-attack gate
        }
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2])); // the [SW] ally (iid 1 is the host itself)
        }
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(1)); // attack the suspended Digimon (iid 11)
        }
        for _ in 0..4 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = e.answer_choice(Answer::Iids(vec![])); // decline the ＜Alliance＞ suspend offer etc.
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-UNDER56"],
            "＜De-Digivolve 1＞ trashed the top card"
        );
        let ally = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            ally.suspended,
            "the ＜Alliance＞-granted [SW] ally attacked (suspended on declare)"
        );
    }

    #[test]
    fn printed_guard_sacrifices_for_another_leaver() {
        let reg = Registry::new(vec![&CARD, &SMALL, &OPP_DELETER]);
        let mut g = game();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["T-SMALL56"]));
        g.players[0].battle.push(inst(2, &["EX12-056"]));
        g.players[1].battle.push(inst(10, &["T-OPPDEL56"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 10 }),
            StepResult::AwaitDecision,
            "the printed ＜Guard＞ offers the sacrifice"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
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
            number: "T-SW6",
            name: "T-SW6",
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

    #[test]
    fn inherited_retargets_opponent_attack_to_host() {
        static HOST: CardDef = CardDef {
            number: "T-HOST56",
            name: "T-HOST56",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SMALL, &HOST]);
        let mut g = game();
        g.turn = 1;
        // The 056 is BURIED under a big host (its inherited box is live).
        g.players[0].battle.push(inst(1, &["EX12-056", "T-HOST56"]));
        let mut decoy = inst(2, &["T-SMALL56"]);
        decoy.suspended = true;
        g.players[0].battle.push(decoy);
        g.players[1].battle.push(inst(10, &["T-SMALL56"])); // the 2000-DP attacker
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the retarget gate pauses");
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the original target survived (the attack was re-aimed at the host)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost the battle against the 11000-DP host"
        );
    }
}
