//! BT19-025 MetalGreymon（メタルグレイモン） — Digimon / Blue,Black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Cyborg]/[Blue Flare].
//! Digivolve: Blue or Black 4 from Lv.4 (DUAL = two single-colour OR lines).
//! [Effect]
//!   ＜Material Save 2＞
//!   [On Play] This Digimon gains ＜Rush＞ for the turn.
//!   [When Attacking] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, this Digimon may
//!     digivolve into a [Blue Flare] trait Digimon card under your Tamers without paying the cost.
//! [Special Play Condition] DigiXros -2: Blue [Greymon]×[MailBirdramon]
//! [Inherited] [End of Attack] [Once Per Turn] You may play 1 level 4 or lower Digimon card with the
//!   [Blue Flare] trait from under your Tamers without paying the cost.
//! [Security] (none)
//! (no official Q&A)

use crate::cards::prelude::*;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt19_025::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt19_025::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt19_025::MATERIAL_SAVE_PROMPT;

use crate::decision::prompt::catalog::bt19_025::DIGIVOLVE_INTO_PICK;
use crate::decision::prompt::catalog::bt19_025::EOA_PLAY_GATE;
use crate::decision::prompt::catalog::bt19_025::EOA_PLAY_PICK;

/// A [Blue Flare]-trait Digimon card (rule-trait aware).
fn is_blue_flare_digimon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card() && crate::card_query::catalog::bt19_025::TRAIT_EXACT_1.matches(&d)
}

/// [On Play]: gain ＜Rush＞ for the turn.
fn on_play_rush(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::Rush,
        duration: Duration::ThisTurn,
    }]))
}

/// [When Attacking]: ＜De-Digivolve 1＞ 1 opp, then optionally digivolve into a [Blue Flare] under a Tamer.
fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // ＜De-Digivolve 1＞ 1 of your opponent's Digimon (mandatory target when any exist).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 1,
        });
    }
    if ops.is_empty() {
        return digivolve_under_tamer(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        digivolve_under_tamer(ctx, me)
    }))
}

fn digivolve_under_tamer(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    let locations = ctx.under_tamer_digivolution_candidates(&me, is_blue_flare_digimon);
    if !locations.is_empty()
        && let Some(card) = ctx
            .choose_under_locations_prompt(&locations, (0, 1), &DIGIVOLVE_INTO_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::DigivolveFromUnderTamer {
            target: me,
            card,
            payment: Payment::WithoutPaying,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// ＜Material Save 2＞ (§16-21): when this Digimon would be deleted, save 2 matching DigiXros
/// material digivolution cards under a Tamer (the shared body).
fn material_save_2(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 2, &MAT_SAVE_GATE, &MATERIAL_SAVE_PROMPT)
}

/// inherited `[End of Attack][OPT]`: under-Tamer-only free play of a ≤Lv4 [Blue Flare] Digimon.
fn inherited_eoa_play(ctx: &ActivationCtx) -> RunResult {
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(ctx.controller) {
        let tamer_top =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !tamer_top {
            continue;
        }
        for (idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if is_blue_flare_digimon(d) && d.printed_level().matches(|l| l <= 4) {
                cands.push((inst.iid(), idx, source_id.to_string()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EOA_PLAY_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::UnderTamer,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &EOA_PLAY_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderTamerCardAsDigimon {
            card,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-025",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // DUAL: blue OR black Lv.4, cost 4 (two single-colour OR lines, §4-24).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::BLUE_FLARE],
    // ＜Material Save 2＞ icon (§16-21) — the behaviour is the `WouldBeDeletedSelf` box below.
    properties: &[Property::MaterialSave(2)],
    // DigiXros -2: 青の「グレイモン」 × 「メイルバードラモン」 — §7-2-2-5 places only the card the
    // line specifies, and the colour is part of that.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                colors: &[Color::Blue],
                name: crate::NameRequirement::Exact(&["グレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["メイルバードラモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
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
                "[On Play] This Digimon gains ＜Rush＞ for the turn.",
                "【登場時】ターン終了まで、このデジモンは≪速攻≫を得る。",
                "【登場時】在回合結束前，此數碼寶貝獲得《速攻》。",
                "【登场时】直到回合结束为止，此数码宝贝获得《速攻》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, this Digimon may digivolve into a [Blue Flare] trait Digimon card under your Tamers without paying the cost.",
                "【アタック時】相手のデジモン1体を≪退化1≫。その後、このデジモンを自分のテイマーの下の特徴に「ブルーフレア」を持つデジモンカードにコストを支払わずに進化できる。",
                "【攻擊時】將對方1隻數碼寶貝《退化1》。之後，此數碼寶貝不需耗費消耗值即可進化成我方馴獸師下面擁有「Blue Flare」特徵的數碼寶貝卡。藍色「暴龍獸」×「鎧甲巴多拉獸」 登場時，可以從手牌/戰鬥區中放置在這張卡片下面。每放置1張減少登場消耗值",
                "【攻击时】将对方的1只数码宝贝《退化1》。此后，可以不支付费用将此数码宝贝进化成我方驯兽师下方的拥有“蓝色闪耀”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] You may play 1 level 4 or lower Digimon card with the [Blue Flare] trait from under your Tamers without paying the cost.",
                "【アタック終了時】[ターンに1回]自分のテイマーの下から、特徴に「ブルーフレア」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】［每回合1次］從我方馴獸師下面，1張擁有「Blue Flare」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击结束时】[每回合1次]可以从我方驯兽师的下方，不支付费用登场1张拥有“蓝色闪耀”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 2＞",
                "≪マテリアルセーブ2≫",
                "《儲存資料2》",
                "《素材保存2》",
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
                run: |ctx| on_play_rush(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_2(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_eoa_play(ctx),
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

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ≤Lv4 [Blue Flare] Digimon — the under-Tamer free-play target of the inherited [End of Attack].
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [On Play]: MetalGreymon gains ＜Rush＞ for the turn. [On Play] fires on a PLAY (here from hand,
    // paying the full cost) — NOT on a digivolve (that is [When Digivolving]); the realistic play is
    // the DigiXros, but a direct hand play exercises the same Event::Played path.
    #[test]
    fn on_play_grants_rush() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-025".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The just-played MetalGreymon (its instance carries ＜Rush＞ for the turn).
        let metal = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT19-025"))
            .expect("MetalGreymon on the field");
        assert!(
            crate::has_keyword(c, &reg, metal.iid, Property::Rush),
            "MetalGreymon gained ＜Rush＞ for the turn"
        );
    }

    // [When Attacking]: ＜De-Digivolve 1＞ peels the top card of the opponent's 2-card stack.
    #[test]
    fn when_attacking_dedigivolves_one() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // MetalGreymon already on the field (no [Blue Flare] under a Tamer → the digivolve-into is
        // never offered, isolating the ＜De-Digivolve＞ half).
        g.players[0].battle.push(inst(1, &["BT19-025"]));
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"])); // Lv.4 over Lv.3
        g.players[1].security = vec![SecCard::down("T-OB".into())]; // so the attack doesn't end the game
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(opp.stack().len(), 1, "the top digivolution card was peeled");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OB"),
            "now a Lv.3 top"
        );
    }

    static MAILBIRD: CardDef = CardDef {
        number: "T-MAIL",
        name: "メイルバードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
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

    // effect[2] WouldBeDeletedSelf (＜Material Save 2＞): save 2 matching DigiXros under-cards
    // under a Tamer when MetalGreymon is deleted; the deletion still proceeds.
    #[test]
    fn material_save_2_saves_matching_under_cards() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &MAILBIRD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes p0's MetalGreymon
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-GREY", "T-MAIL", "BT19-025"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 3 });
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "MetalGreymon deleted"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-GREY"),
            "Greymon saved under Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-MAIL"),
            "MailBirdramon saved under Tamer"
        );
    }

    // DigiXros -2 structure: Blue 「グレイモン」 × 「メイルバードラモン」, cost reduction 2.
    #[test]
    fn digixros_two_named_slots() {
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].materials.len(), 2);
        assert!(matches!(
            CARD.digixros[0].materials[0].name,
            NameRequirement::Exact(["グレイモン"])
        ));
        assert_eq!(
            CARD.digixros[0].materials[0].colors,
            &[Color::Blue],
            "the printed 青の qualifier is on the slot"
        );
        assert!(matches!(
            CARD.digixros[0].materials[1].name,
            NameRequirement::Exact(["メイルバードラモン"])
        ));
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        // DUAL digivolve = two single-colour OR lines (revert-proof for the §4-24 AND trap).
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "single-colour OR lines"
        );
        assert!(
            CARD.properties.contains(&Property::MaterialSave(2)),
            "＜Material Save 2＞ icon"
        );
    }

    // The printed 「青の」 on the [Greymon] slot: a RED Greymon is not a legal material. Empty the
    // slot's `colors` → the red one matches and the DigiXros goes through.
    #[test]
    fn digixros_blue_qualifier_rejects_red_greymon() {
        static RED_GREY: CardDef = CardDef {
            number: "T-RGREY25",
            name: "グレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        assert!(
            CARD.digixros[0].materials[0].test_matches(&LiveCard::loose(&GREYMON)),
            "a BLUE Greymon fills the slot"
        );
        assert!(
            !CARD.digixros[0].materials[0].test_matches(&LiveCard::loose(&RED_GREY)),
            "a RED Greymon does NOT fill the 青の「グレイモン」 slot"
        );
        let reg = Registry::new(vec![&CARD, &RED_GREY, &MAILBIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RGREY25"]));
        g.players[0].battle.push(inst(2, &["T-MAIL"]));
        g.players[0].hand = vec!["BT19-025".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT19-025".to_string()),
            "the DigiXros with a red Greymon material was rejected (still in hand, r={r:?})"
        );
    }

    // The qualifier asks what the material IS RIGHT NOW — a red [Greymon] an effect also made blue
    // IS a blue Digimon (Q1728), so it fills the slot the same board is refused on above.
    #[test]
    fn digixros_blue_qualifier_accepts_a_greymon_an_effect_made_blue() {
        static RED_GREY: CardDef = CardDef {
            number: "T-RGREY25B",
            name: "グレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_GREY, &MAILBIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        let mut grey = inst(1, &["T-RGREY25B"]);
        grey.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(grey);
        g.players[0].battle.push(inst(2, &["T-MAIL"]));
        g.players[0].hand = vec!["BT19-025".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT19-025".to_string()),
            "the recoloured Greymon filled the 青の「グレイモン」 slot (r={r:?})"
        );
    }

    // inherited [End of Attack][OPT]: play a ≤Lv4 [Blue Flare] Digimon from under a Tamer for free.
    #[test]
    fn inherited_eoa_plays_blue_flare_from_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC4, &TAMER, &GREYMON, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // MetalGreymon (iid 1) carries an inherited box? No — the inherited box must be BURIED. Put
        // BT19-025 under a top card so its [End of Attack] inherited box is live as the attacker.
        g.players[0].battle.push(inst(1, &["BT19-025", "T-S4"])); // Src4mon is the (Lv.4) top attacker
        g.players[0].battle.push(inst(2, &["T-GREY", "T-TAM"])); // Greymon stored under the Tamer
        g.players[1].battle.push(inst(10, &["T-OB"]));
        g.players[1].security = vec![SecCard::down("T-OB".into())]; // attacker (5000) beats it; attack resolves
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-GREY".to_string()]),
            "the under-Tamer [Blue Flare] Greymon was played to the field for free"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack().len(),
            1,
            "the Tamer no longer carries Greymon"
        );
    }
    static BLUE6: CardDef = CardDef {
        number: "T-B6",
        name: "Blueフレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn attack_finishes_dedigivolve_before_optional_under_digivolution() {
        for enemy_stack in [vec![], vec!["T-OB"], vec!["T-OB", "T-OT"]] {
            for accept in [false, true] {
                let reg = Registry::new(vec![&CARD, &BLUE6, &TAMER, &OPP_BASE, &OPP_TOP]);
                let mut g = Game::new();
                g.phase = Phase::Main;
                g.turn_count = 6;
                g.memory = 5;
                g.next_iid = 50;
                g.players[0].battle.push(inst(1, &["BT19-025"]));
                g.players[0].battle.push(inst(2, &["T-B6", "T-TAM"]));
                g.players[0].deck = vec!["T-OB".into(); 3];
                if !enemy_stack.is_empty() {
                    g.players[1].battle.push(inst(10, &enemy_stack));
                }
                g.players[1].security = vec!["T-OB".into()];
                let mut e = Engine::new(g, &reg);
                let mut result = e.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                });
                let mut saw_gate = false;
                for _ in 0..30 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("decision").clone();
                    if d.prompt.label.as_ref() == Some(&DIGIVOLVE_INTO_PICK) {
                        saw_gate = true;
                        let state = e.game();
                        if !enemy_stack.is_empty() {
                            assert_eq!(
                                state.players[1].battle[0].stack(),
                                vec!["T-OB".to_string()]
                            );
                        }
                        assert_eq!(
                            state.players[1]
                                .trash
                                .iter()
                                .any(|card| card.number() == "T-OT"),
                            enemy_stack.len() == 2
                        );
                        assert_eq!(state.players[0].battle[1].stack().len(), 2);
                        e = Engine::restore(e.snapshot(), &reg);
                        result =
                            e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }));
                        continue;
                    }
                    result = match d.kind.selection_kind().clone() {
                        DecisionKind::ChooseDigimon { .. } => {
                            e.answer_choice(Answer::Iids(vec![10]))
                        }
                        DecisionKind::ChooseCards { .. } => {
                            e.answer_choice(Answer::Indices(vec![0]))
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        DecisionKind::YesNo | DecisionKind::Confirm => {
                            e.answer_choice(Answer::Bool(false))
                        }
                        _ => e.answer_choice(Answer::Iids(vec![])),
                    };
                }
                assert!(
                    saw_gate,
                    "empty or failed De-Digivolve must not swallow Then"
                );
                assert_eq!(result, StepResult::Idle);
                let state = e.committed();
                assert_eq!(state.memory, 5);
                assert_eq!(
                    state.players[0].battle[0]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some(if accept { "T-B6" } else { "BT19-025" })
                );
                assert_eq!(
                    state.players[0].battle[1].stack().len(),
                    if accept { 1 } else { 2 }
                );
                assert_eq!(state.players[0].deck.len(), if accept { 2 } else { 3 });
            }
        }
    }
}
