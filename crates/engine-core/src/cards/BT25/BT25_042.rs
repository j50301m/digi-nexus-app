//! BT25-042 ClavisAngemon（クラヴィスエンジェモン） — Digimon / Yellow·Black / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Virtue]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.5: Cost 4 | Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Angel]/[Archangel]/[TS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing your top or bottom
//!     security card, your opponent's Digimon effects don't affect this Digimon until their turn
//!     ends.
//!   [All Turns] [Once Per Turn] When your security stack is removed from, you may play 1 level 4
//!     or lower [Angel] or [Iliad] trait card from your hand without paying the cost. Then, 2 of
//!     your Digimon gain ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends.
//!   (Rule) Trait: Has [Angel] Type.
//! [Inherited] / [Security]: (none)
//!
//! References: Q6311, §15-14-1, §15-4, §15-7, §15-8-3, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_042::GRANT_PICK;
use crate::decision::prompt::catalog::bt25_042::MODE_BOTTOM_SECURITY;
use crate::decision::prompt::catalog::bt25_042::MODE_TOP_SECURITY;
use crate::decision::prompt::catalog::bt25_042::PLAY_GATE;
use crate::decision::prompt::catalog::bt25_042::TRASH_GATE;
use crate::decision::prompt::catalog::bt25_042::TRASH_WHERE;

/// "1 level 4 or lower [Angel] or [Iliad] trait card": a level-less card can't satisfy a level
/// condition (Tamers/Options out) and eggs can't be played — Digimon, level ≤ 4, Angel OR Iliad.
fn angel_or_iliad_lv4_or_lower(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt25_042::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_042::TRAIT_EXACT_2.matches(&d))
}

/// Box 1 `[On Play][When Digivolving][When Attacking][OPT]`: pay the top-or-bottom security
/// trash → self-immunity to opponent Digimon effects until their turn ends.
static IMMUNITY_BY_SECURITY_TRASH_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.self_iid.clone().is_none() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashOwnSecurityEnd {
            may_decline: false,
            prompt: &TRASH_WHERE,
            top_label: &MODE_TOP_SECURITY,
            bottom_label: &MODE_BOTTOM_SECURITY,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GrantImmunity {
                targets: vec![me],
                immunity: Immunity::OpponentDigimonEffects,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// Box 2 `[All Turns][OPT]`: on an own-security removal — the optional free play, THEN the
/// mandatory 2-Digimon ＜Reboot＞+＜Blocker＞ grant (runs even when the play is declined).
fn on_own_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        angel_or_iliad_lv4_or_lower,
        &PLAY_GATE,
    )? {
        Outcome::Sequence(ops) => ops,
        _ => Vec::new(),
    };
    if ops.is_empty() {
        // Nothing played (declined, or no candidate): the grant is judged on the board as it stands.
        return then_grant_reboot_blocker(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_grant_reboot_blocker(ctx)
    }))
}

/// "Then, 2 of your Digimon gain ＜Reboot＞ and ＜Blocker＞ until the end of your opponent's turn." — mandatory, over
/// the board as it stands after the play (§15-8-3-7): a Digimon step 1 really played is in the pool,
/// a play that was blocked leaves nothing extra.
fn then_grant_reboot_blocker(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::your_digimon());
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let n = pool.len().min(2) as u8;
    let targets = ctx.pick_from_iids_prompt(pool, n, n, &GRANT_PICK)?;
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: targets.clone(),
            keyword: Kw::Reboot,
            duration: until_their_turn_end(ctx),
        },
        Op::GrantKeyword {
            targets,
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-042",
    name: "クラヴィスエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Angel]/[Archangel]/[TS]: any-of = 3 OR lines.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["天使型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["大天使型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::VIRTUE,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["天使型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing your top or bottom security card, your opponent's Digimon effects don't affect this Digimon until their turn ends.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分のセキュリティを上か下から1枚破棄することで、相手のターン終了まで、このデジモンは相手のデジモンの効果を受けない。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方安全區上面或下面廢除1張卡片，在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響。",
                "【登场时】【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方或最下方的1张卡牌，直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, you may play 1 level 4 or lower [Angel] or [Iliad] trait card from your hand without paying the cost. Then, 2 of your Digimon gain ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、自分の手札から、特徴「天使型」/「イリアス」を持つLv.4以下のカード1枚をコストを支払わず登場できる。その後、相手のターン終了まで、自分のデジモン2体は≪再起動≫と≪ブロッカー≫を得る。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，從我方手牌中，1張擁有「天使型」/「伊利亞斯」特徵Lv.4以下的卡片不需耗費消耗值即可登場。之後，在對方回合結束前，我方2隻數碼寶貝獲得《再起動》和《格擋》。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以从我方的手牌中，不支付费用登场1张拥有“天使型”/“伊利亚斯”特征且等级不高于Lv.4的卡牌。此后，直到对方的回合结束为止，我方的2只数码宝贝获得《重启》和《阻挡者》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &IMMUNITY_BY_SECURITY_TRASH_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_own_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL4: CardDef = CardDef {
        number: "T-ANGEL4",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // [Main]: an EFFECT trashes the controller's own top security card.
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-SECTRASH",
        name: "Sectrashtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12;
        g.next_iid = 30;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.digivolve.len(),
            5,
            "2 colour lines + 3 any-of trait lines (traits are ALL-of per line)"
        );
        assert!(CARD.digivolve.iter().all(|r| r.traits.len() <= 1));
        assert!(
            test_base_traits(&CARD).any(|t| t == "天使型"),
            "(Rule) trait folds into base_traits"
        );
    }

    // [On Play]: pay the top trash → self-immunity; the own trash then CHAINS box 2
    // (SecurityRemoved): decline the free play — the grant still runs (pick the only Digimon,
    // ClavisAngemon itself + the predicted play is absent).
    #[test]
    fn on_play_immunity_then_chained_removed_box_grants() {
        let reg = Registry::new(vec![&CARD, &ANGEL4, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-042".into(), "T-ANGEL4".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .and_then(|d| d.prompt.processing_label.clone().or(d.prompt.label.clone())),
            Some(TRASH_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        ); // top
        // Chained box 2: the play gate (decline) → the grant is still mandatory.
        assert_eq!(
            e.decision()
                .and_then(|d| d.prompt.processing_label.clone().or(d.prompt.label.clone())),
            Some(PLAY_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(false)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(GRANT_PICK.text().clone()),
            "the grant runs even though the play was declined"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![30])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 0, "play cost 12 paid");
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the top security card paid box 1"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 30)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "opponent Digimon effects don't affect it"
        );
        assert!(
            crate::has_keyword(c, &reg, 30, Property::Reboot),
            "gained ＜Reboot＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 30, Property::Blocker),
            "gained ＜Blocker＞"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-ANGEL4".to_string()],
            "the declined play left the hand untouched"
        );
    }

    // Box 2 standalone: the free play accepted — the JUST-PLAYED Digimon (C-2 predicted iid)
    // joins the grant pool and both get the keywords.
    #[test]
    fn removed_box_plays_free_and_grants_including_played_digimon() {
        let reg = Registry::new(vec![&CARD, &ANGEL4, &FILL, &SEC_TRASHER]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-SECTRASH"]));
        g.players[0].battle.push(inst(5, &["BT25-042"]));
        g.players[0].hand = vec!["T-ANGEL4".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        // play gate
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        ); // T-ANGEL4
        // The grant pool = ClavisAngemon (5) + the predicted played iid (30); exactly 2 forced.
        assert_eq!(e.answer_choice(Answer::Iids(vec![5, 30])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5, "the play was free");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 30 && i.stack_top().map(String::as_str) == Some("T-ANGEL4")),
            "the [Angel] entered at the predicted iid"
        );
        for iid in [5, 30] {
            assert!(
                crate::has_keyword(c, &reg, iid, Property::Reboot),
                "{iid} ＜Reboot＞"
            );
            assert!(
                crate::has_keyword(c, &reg, iid, Property::Blocker),
                "{iid} ＜Blocker＞"
            );
        }
    }

    // Box 1 with an empty security stack: no offer at all; nothing chains.
    #[test]
    fn on_play_with_empty_security_asks_nothing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-042".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 0);
        assert!(
            !crate::has_keyword(c, &reg, 30, Property::Blocker),
            "no grant happened"
        );
    }

    // An OPPONENT's security removal never fires box 2 ("YOUR security stack").
    #[test]
    fn opponent_security_removal_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &FILL, &SEC_TRASHER]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3; // P0-VIEW axis: player 1 acts
        g.players[0].battle.push(inst(5, &["BT25-042"]));
        g.players[1].battle.push(inst(1, &["T-SECTRASH"]));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle,
            "the opponent trashing THEIR OWN security never fires the box"
        );
        assert!(!crate::has_keyword(
            e.committed(),
            &reg,
            5,
            Property::Blocker
        ));
    }
    #[test]
    fn security_played_clavis_paid_immunity_ends_current_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "BT25-042", "BT5-087");
            game.players[owner].security = vec![SecCard::down("ST2-15".into()); 2];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Number(0)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1, 100])),
                StepResult::Idle
            );
            assert_eq!(engine.game().players[owner].security.len(), 0);
            assert!(
                crate::collect_modifiers(engine.game(), &registry, 100)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
            );
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(
                !crate::collect_modifiers(engine.game(), &registry, 100)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
                "the paid immunity ends with the current opponent turn"
            );
        }
    }
    #[test]
    fn clavis_security_removed_keywords_end_current_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(1 - owner);
            game.players[owner].battle = vec![
                witness::instance(1, &["BT25-042"]),
                witness::instance(2, &["ST1-03"]),
            ];
            game.players[owner].security = vec![SecCard::down("ST1-03".into())];
            game.players[1 - owner].battle = vec![witness::instance(10, &["ST1-11"])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1, 2])),
                StepResult::Idle
            );
            for target in [1, 2] {
                for keyword in [Property::Reboot, Property::Blocker] {
                    assert!(crate::has_keyword(
                        engine.game(),
                        &registry,
                        target,
                        keyword
                    ));
                }
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for target in [1, 2] {
                for keyword in [Property::Reboot, Property::Blocker] {
                    assert!(
                        !crate::has_keyword(engine.game(), &registry, target, keyword),
                        "both recipients lose both grants at the current opponent end"
                    );
                }
            }
        }
    }
}
