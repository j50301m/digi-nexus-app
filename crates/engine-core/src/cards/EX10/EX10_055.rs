//! EX10-055 Tactimon（タクティモン） — Digimon / Purple・Black / Lv.6 / DP 12000 / play cost 12 / Mega / Data /
//!   [Wizard]/[Bagra Army].
//! Digivolve: Purple・Black Lv.5: Cost 4.
//! [Effect]
//!   [On Play] [When Digivolving] You may choose 1 of your Digimon. Delete the chosen Digimon and 1 of
//!     your opponent's Digimon with as high or lower a level as it.
//!   [All Turns] [Once Per Turn] When any of your [Bagra Army] trait Digimon would leave the battle
//!     area by effects, by trashing any 2 of this Digimon's digivolution cards, they don't leave.
//! [Special Play Condition] DigiXros -2: 2 Digimon cards w/[Bagra Army] trait.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q5139 — if MULTIPLE of your [Bagra Army] Digimon would leave by effects AT THE SAME TIME, ONE
//!           activation (one 2-card trash) prevents ALL of them ("affects all Digimon without having to
//!           choose them" → the `Replace::PreventLeaveBatch` + covered re-run, the EX9-056 idiom).
//!   Q5140 — the "by trashing any 2" cost is all-or-nothing: trashing just 1 dv card can't meet it, so
//!           with ≤1 dv card the cost is unpayable and the leave is NOT prevented.
//!   Q5141 — choosing this card itself for the [On Play]/[When Digivolving] delete is legal (both this
//!           card and 1 opponent Digimon of level ≤ this card's level are deleted).
//!
//! - digivolve: printed dual-colour "Purple・Black Lv.5 Cost 4" = §4-24 colour OR → two single-colour
//!   `DigivolveReq` lines (a source that is purple OR black qualifies).
//!
//! - DigiXros -2: 2 [Bagra Army]-trait Digimon cards (two max-1 trait slots, cost_reduction 2).
//!
//! References: Q5169, §17.

use crate::card_query::catalog::ex10_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_055::CHOOSE_SELF_PICK;
use crate::decision::prompt::catalog::ex10_055::DELETE_GATE;
use crate::decision::prompt::catalog::ex10_055::DELETE_OPP_PICK;
use crate::decision::prompt::catalog::ex10_055::KEEP_GATE;

/// `[On Play]`/`[When Digivolving]`: optional — choose 1 of your Digimon (may be this card, Q5141),
/// delete it AND 1 opponent Digimon whose level is ≤ the chosen Digimon's level.
fn on_play_when_dig(ctx: &ActivationCtx) -> RunResult {
    // Single optional "you may [pick] 1 …" → labeled yes/no gate first, then the mandatory pick.
    let mine = ctx.all_digimons(Filter::your_digimon());
    if mine.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        let pairs: Vec<_> = mine
            .iter()
            .flat_map(|chosen| {
                let cap = top_card_def(ctx.game, ctx.registry, chosen)
                    .map_or(CardNumber::ABSENT, |card| card.effective_level());
                let opponents = if cap.exists() {
                    ctx.all_digimons(Filter::opponent_digimon().max_level(cap))
                } else {
                    Vec::new()
                };
                if opponents.is_empty() {
                    vec![(chosen.clone(), None)]
                } else {
                    opponents
                        .into_iter()
                        .map(|target| (chosen.clone(), Some(target)))
                        .collect()
                }
            })
            .collect();
        let Some((chosen, opponent)) =
            ctx.pick_field_pairs_prompt(&pairs, &CHOOSE_SELF_PICK, &DELETE_OPP_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        let mut ops = vec![Op::Delete { iid: chosen }];
        ops.extend(opponent.map(|iid| Op::Delete { iid }));
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]` board-wide leave prevent: when any of YOUR [Bagra Army] Digimon would leave BY
/// EFFECTS, by trashing 2 of THIS Digimon's own dv cards, they don't leave. Q5139 batch: one payment
/// covers every simultaneous leaver. Q5140: < 2 own dv cards ⇒ unpayable ⇒ no prevent.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                m.by_player.is_some()
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && d.is_digimon
                            && d.matches_trait(&query::TRAIT_EXACT_BAGRA_ARMY)
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP_GATE),
        payment: CostPlan::One(CostPart::TrashSelfDigivolution {
            count: 2,
            prompt: &crate::ctx::CHOSEN_TRASH_PICK,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "EX10-055",
    name: "タクティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Purple],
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
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::BAGRA_ARMY],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                traits: &["バグラ軍"],
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                traits: &["バグラ軍"],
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
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may choose 1 of your Digimon. Delete the chosen Digimon and 1 of your opponent’s Digimon with as high or lower a level as it.",
                "【登場時】【進化時】自分のデジモン1体を選べる。そのデジモンのLv.以下の相手のデジモン1体と選んだ自分のデジモン1体を消滅させる。",
                "【登場時】【進化時】可以選擇我方1隻數碼寶貝。消滅對方1隻Lv.低於等於該數碼寶貝的數碼寶貝和我方1隻選擇的數碼寶貝。",
                "【登场时】【进化时】可以选择我方的1只数码宝贝。消灭对方1只Lv.数值不高于该数码宝贝Lv.数值的数码宝贝和我方1只被选中的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Bagra Army] trait Digimon would leave the battle area by effects, by trashing any 2 of this Digimon's digivolution cards, they don't leave.",
                "【お互いのターン】[ターンに1回]特徴に「バグラ軍」を持つ自分のデジモンが効果でバトルエリアを離れるとき、このデジモンの進化元を選んで2枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］我方擁有「巴古拉軍」特徵的數碼寶貝因效果即將離開戰鬥區時，選擇並廢除2張此數碼寶貝的進化元卡，即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“巴格拉军”特征的数码宝贝因效果将要离开战斗区时，可选择并丢弃此数码宝贝的2张进化源，并使其不会离开。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 dual-colour source (matches either OR-line).
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    // My Lv.4 Digimon (the "1 of your Digimon" delete choice; level 4).
    static MINE4: CardDef = CardDef {
        number: "T-M4",
        name: "Mine4",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 Digimon (≤ level 4 → deletable).
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Lv.5 Digimon (> level 4 → NOT deletable when the chosen is Lv.4).
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Bagra Army] Digimon for the leave-prevent (the victim).
    static BAGRA: CardDef = CardDef {
        number: "T-BAG",
        name: "バグラモン2",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    // A plain (non-Bagra) Digimon for a dv-card / under.
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Two more distinguishable dv-cards, so a test can name WHICH one the player kept.
    static UNDER2: CardDef = CardDef {
        number: "T-U2",
        name: "Undermon2",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER3: CardDef = CardDef {
        number: "T-U3",
        name: "Undermon3",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A colourless opponent Option that deletes the [Bagra Army] victim (iid 6) by effect.
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleteroption",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(6),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // [Main]: deletes iids 6 AND 7 in ONE effect (the Q5139 simultaneous batch).
    static MASSDEL: CardDef = CardDef {
        number: "T-MASSDEL",
        name: "Massdeloption",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(
                    crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(6), ctx.game.test_reference(7)],
                    }
                    .into_ops(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 12000);
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["魔人型", "バグラ軍"]
        );
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "dual-colour Lv.5 line → two single-colour OR-lines"
        );
        assert_eq!(CARD.digivolve[0].colors, &[Color::Purple]);
        assert_eq!(CARD.digivolve[1].colors, &[Color::Black]);
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert_eq!(
            CARD.digixros[0].materials.len(),
            2,
            "DigiXros -2: 2 [Bagra Army]"
        );
        assert_eq!(CARD.digixros[0].materials[0].traits, &["バグラ軍"]);
    }

    // box #0 [On Play] (real drive): playing Tactimon deletes the chosen own Lv.4 Digimon plus one
    // opponent Digimon of level ≤ 4; the Lv.5 opponent survives.
    #[test]
    fn on_play_real_deletes_chosen_and_lower_opponent() {
        let reg = Registry::new(vec![&CARD, &MINE4, &OPP4, &OPP5]);
        let mut g = base();
        g.memory = 12; // play cost 12
        g.players[0].hand = vec!["EX10-055".into()];
        g.players[0].battle.push(inst(2, &["T-M4"])); // my Lv.4 → the chosen one
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv.4 opp → deletable
        g.players[1].battle.push(inst(11, &["T-O5"])); // Lv.5 opp → NOT (> 4)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 2,
            ]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the chosen own Digimon was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 opponent is above the chosen Digimon's level, so it survives"
        );
    }

    // box #1 [When Digivolving] (real drive): the same body off a purple Lv.5 source (cost 4).
    #[test]
    fn when_digivolving_real_deletes_chosen_and_lower_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC5, &MINE4, &OPP4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5"])); // the digivolve source
        g.players[0].hand = vec!["EX10-055".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[0].battle.push(inst(2, &["T-M4"])); // my Lv.4 → the chosen one
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv.4 opp → deletable
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                1, 2,
            ]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the chosen own Digimon was deleted by [When Digivolving]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "and the Lv.4 opponent with it"
        );
    }

    // [On Play]: choose 1 of your Digimon (Lv.4), delete it + 1 opponent Digimon of level ≤ 4. The Lv.5
    // opponent is NOT deletable (revert-proof on the max_level cap).
    #[test]
    fn delete_self_and_same_or_lower_opponent() {
        let reg = Registry::new(vec![&CARD, &MINE4, &OPP4, &OPP5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-055"]));
        g.players[0].battle.push(inst(2, &["T-M4"])); // my Lv.4 → the chosen one
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv.4 opp → deletable
        g.players[1].battle.push(inst(11, &["T-O5"])); // Lv.5 opp → NOT (> 4)
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![
            1, 2,
        ]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-055".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_play_when_dig(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(&(o), crate::OpData::Delete { iid: expected_instance_0 } if expected_instance_0.eq(&ctx.game.test_reference(2)))),
                    "own Digimon deleted"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(&(o), crate::OpData::Delete { iid: expected_instance_0 } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                    "the Lv.4 opp deleted"
                );
                assert!(
                    !ops.iter()
                        .any(|o| matches!(&(o), crate::OpData::Delete { iid: expected_instance_0 } if expected_instance_0.eq(&ctx.game.test_reference(11)))),
                    "the Lv.5 opp is safe"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Declining the gate → nothing happens (single optional "you may").
    #[test]
    fn declining_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &MINE4, &OPP4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-055"]));
        g.players[0].battle.push(inst(2, &["T-M4"]));
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let answers = [Answer::Optional(None)];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-055".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(matches!(
            on_play_when_dig(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // [All Turns][OPT]: an effect deletion of a [Bagra Army] Digimon is prevented by trashing 2 of
    // Tactimon's own dv cards; declining lets it die. Engine-driven, revert-proof on the prevent + cost.
    #[test]
    fn bagra_leave_prevented_when_paid() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &UNDER, &DEL]);
        let mut g = base();
        g.players[0].hand = vec!["T-DEL".into()];
        // p1 owns Tactimon (iid 5) with 2 dv cards (T-U, T-U) + a [Bagra Army] victim (iid 6).
        g.players[1].battle = vec![inst(5, &["T-U", "T-U", "EX10-055"]), inst(6, &["T-BAG"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "the [Bagra Army] Digimon's leave was prevented"
        );
        let tac = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("タクティモン");
        assert_eq!(
            tac.stack().len(),
            1,
            "2 of Tactimon's dv cards were trashed as the cost"
        );

        // Decline: the deletion goes through.
        let reg = Registry::new(vec![&CARD, &BAGRA, &UNDER, &DEL]);
        let mut g = base();
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle = vec![inst(5, &["T-U", "T-U", "EX10-055"]), inst(6, &["T-BAG"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 6),
            "declined → deletion went through"
        );
    }

    // The printed cost is 「このデジモンの進化元を選んで2枚破棄することで」, so WHICH two pay is the
    // player's call. Three halves:
    //   (a) [X Antibody][A][B]: the guarded card is OFFERED (Q1923) and does not eat one of the
    //       two — pick A and B and the cost is paid in full, saving the [Bagra Army] Digimon.
    //   (a2) the same board, picking the guarded card: Q1920 bars it from paying, so only one card
    //       goes and §15-7-2 withholds the prevent — the player spent a card and lost the Digimon.
    //   (b) three unguarded digivolution cards: a real 2-of-3 pick, and the one the player kept stays.
    #[test]
    fn the_player_picks_which_two_digivolution_cards_pay_the_prevent() {
        // (a) the guarded card is a candidate; the two plain ones pay.
        let reg = Registry::new(vec![
            &CARD,
            &BAGRA,
            &UNDER,
            &DEL,
            &crate::cards::card_bt9_109::CARD,
        ]);
        let guarded_board = || {
            let mut g = base();
            g.players[0].hand = vec!["T-DEL".into()];
            g.players[1].battle = vec![
                inst(5, &["BT9-109", "T-U", "T-U", "EX10-055"]),
                inst(6, &["T-BAG"]),
            ];
            g
        };
        let mut e = Engine::new(guarded_board(), &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );

        match e.decision().expect("d").kind.selection_kind().clone() {
            DecisionKind::ChooseCards { options, .. } => assert_eq!(
                options,
                vec!["BT9-109".to_string(), "T-U".to_string(), "T-U".to_string()],
                "the guarded card is offered like any other digivolution card"
            ),
            other => panic!("expected the cost pick, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "both plain digivolution cards paid in full, so the leave was prevented"
        );
        let tac = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("タクティモン");
        assert_eq!(
            tac.stack(),
            vec!["BT9-109".to_string(), "EX10-055".to_string()],
            "the [X Antibody] stayed put (Q1920) and the other two paid"
        );

        // A protected source cannot be chosen to pay; retrying a legal pair prevents the leave.
        let mut e = Engine::new(guarded_board(), &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.untrashable_options, vec![0]);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 2])),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 6));

        // (b) three unguarded digivolution cards → a real pick; the unchosen one survives.
        let reg = Registry::new(vec![&CARD, &BAGRA, &UNDER, &UNDER2, &UNDER3, &DEL]);
        let mut g = base();
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle = vec![
            inst(5, &["T-U", "T-U2", "T-U3", "EX10-055"]),
            inst(6, &["T-BAG"]),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("d").clone();
        assert_eq!(
            d.chooser, 1,
            "the cost is paid off Tactimon's own stack, so ITS controller picks — not the opponent \
             whose effect opened the window"
        );
        match d.kind.selection_kind().clone() {
            DecisionKind::ChooseCards {
                options, min, max, ..
            } => {
                assert_eq!(
                    options,
                    vec!["T-U".to_string(), "T-U2".to_string(), "T-U3".to_string()]
                );
                assert_eq!((min, max), (2, 2));
            }
            other => panic!("expected the cost pick, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 6));
        let tac = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("タクティモン");
        assert_eq!(
            tac.stack(),
            vec!["T-U".to_string(), "EX10-055".to_string()],
            "the digivolution card the player did NOT choose is still under Tactimon"
        );
    }

    // Q5140: with only 1 dv card the cost is unpayable → NO prevent (revert-proof on the ≥2 gate).
    #[test]
    fn one_dv_card_cannot_pay_leave_prevent() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &UNDER, &DEL]);
        let mut g = base();
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle = vec![inst(5, &["T-U", "EX10-055"]), inst(6, &["T-BAG"])]; // only 1 dv card
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // No prevent gate should appear (cost unpayable) → the effect resolves straight through.
        assert_eq!(
            r,
            StepResult::Idle,
            "no gate — the leave-prevent cost is unpayable with 1 dv card"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 6),
            "the victim was deleted"
        );
    }

    // Q5139 batch: ONE opponent effect deletes TWO [Bagra Army] Digimon at once → the single activation
    // (one 2-card trash) protects both.
    #[test]
    fn one_activation_saves_all_simultaneous_bagra() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &UNDER, &MASSDEL]);
        let mut g = base();
        g.players[0].hand = vec!["T-MASSDEL".into()];
        g.players[1].battle = vec![
            inst(5, &["T-U", "T-U", "EX10-055"]),
            inst(6, &["T-BAG"]),
            inst(7, &["T-BAG"]),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle,
            "no second gate for the second simultaneous leaver (Q5139)"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "leaver #1 stayed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 7),
            "leaver #2 covered by the SAME activation (Q5139)"
        );
        let tac = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("タクティモン");
        assert_eq!(
            tac.stack().len(),
            1,
            "exactly ONE 2-card trash paid for the whole batch"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        let reg = Registry::new(vec![
            &CARD,
            &BAGRA,
            &UNDER,
            &DEL,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = base();
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle = vec![
            inst(5, &["T-U", "T-U", "EX10-055"]),
            inst(6, &["T-BAG"]),
            inst(7, &["BT10-084"]), // p1's bare Tactimon — it is p0's turn, so the redirect is live
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 25, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 6),
            "§15-7-2: the redirect trashed 0 of 2 ⇒ the cost is unmet ⇒ the [Bagra Army] Digimon left"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stack().len()),
            Some(3),
            "Bagramon's own digivolution cards were spared by the redirect"
        );
    }
}
