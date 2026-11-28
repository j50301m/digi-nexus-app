//! BT10-009 Shoutmon X4（シャウトモンX4） — Red/Yellow Digimon, Lv.4, DP 8000, play cost 9, Champion,
//! [Composite]/[Xros Heart], Data.
//! Digivolve: Red Lv.3: Cost 3 / Yellow Lv.3: Cost 3.
//! Effect: ＜Material Save 2＞ (When this Digimon would be deleted, you may place 2 cards in this
//!           Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your
//!           Tamers.)
//!         [On Play] ＜Draw 2＞.
//!         [End of Attack] By placing all digivolution cards from under this Digimon under 1 of your
//!           Tamers, unsuspend 1 of your Tamers, and delete this Digimon.
//!         [Special Play Condition] DigiXros -2: [Shoutmon] × [Ballistamon] × [Dorulumon] × [Starmons]
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt10_009::EOA_DEST_TAMER;
use crate::decision::prompt::catalog::bt10_009::EOA_GATE;
use crate::decision::prompt::catalog::bt10_009::EOA_UNSUSPEND_TAMER;
use crate::decision::prompt::catalog::bt10_009::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt10_009::MAT_SAVE_PROMPT;

fn material_save_2(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 2, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

fn on_play_draw2(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 2,
    }]))
}

/// The controller's battle-area Tamers (iids).
fn my_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect()
}

static END_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&EOA_GATE),
    payment: CostPlan::One(CostPart::PlaceAllSelfDigivolutionUnderTamer {
        prompt: &EOA_DEST_TAMER,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // Q1937: unsuspend ANY of your Tamers (may differ from `dest`). §15-8-3-7: the
        // Tamers are read on the board the placement left.
        let tamers = my_tamers(ctx);
        let unsuspend = match tamers.as_slice() {
            [only] => only.clone(),
            _ => match ctx
                .pick_from_iids_prompt(tamers, 1, 1, &EOA_UNSUSPEND_TAMER)?
                .into_iter()
                .next()
            {
                Some(t) => t,
                None => return Ok(Outcome::Nothing),
            },
        };
        Ok(Outcome::Sequence(vec![
            Op::Unsuspend { iid: unsuspend },
            Op::Delete {
                iid: match ctx.self_iid.clone() {
                    Some(me) => me,
                    None => return Ok(Outcome::Nothing),
                },
            },
        ]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT10-009",
    name: "シャウトモンX4",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::XROS_HEART],
    properties: &[Property::MaterialSave(2)],
    // DigiXros -2: [Shoutmon] × [Ballistamon] × [Dorulumon] × [Starmons] — four named max-1 slots.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バリスタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ドルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スターモンズ"]),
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
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【登場時】≪2ドロー≫（自分のデッキからカードを2枚引く）",
                "【登場時】《2抽》（從我方的卡組中抽取2張卡片）",
                "【登场时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] By placing all digivolution cards from under this Digimon under 1 of your Tamers, unsuspend 1 of your Tamers, and delete this Digimon.",
                "【アタック終了時】このデジモンの進化元全てを自分のテイマー1体の下に置くことで、自分のテイマー1体をアクティブにし、このデジモンを消滅させる。",
                "【攻擊結束時】將此數碼寶貝的進化元全數放置在我方1隻馴獸師下面，我方1隻馴獸師置為活動狀態，並消滅此數碼寶貝。",
                "【攻击结束时】可将此数码宝贝的所有进化源置于我方1张驯兽师的下方，并将我方的1张驯兽师转换为活跃状态，且消灭此数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 2＞ (When this Digimon would be deleted, you may place 2 cards in this Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your Tamers.)",
                "≪マテリアルセーブ2≫（このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカード2枚を自分のテイマー1体の下に置ける）",
                "《儲存資料2》（此數碼寶貝將消滅時，可將在此數碼寶貝的數碼合體條件中的2張進化元卡放置在我方1隻馴獸師下面）",
                "《素材保存2》（当此数码宝贝将要被消灭时，可以将此数码宝贝的数码合体条件中的2张进化源卡牌置于我方1张驯兽师的下方）",
            ),
        },
    ],
    effects: &[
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
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_draw2(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUT: CardDef = CardDef {
        number: "T-SH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play] ＜Draw 2＞ — playing Shoutmon X4 (cost set affordable) draws 2.
    #[test]
    fn on_play_draws_two() {
        let reg = Registry::new(vec![&CARD, &SHOUT, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT10-009".into()];
        g.players[0].deck = vec!["T-SH".into(); 5];
        let before = g.players[0].hand.len() - 1; // minus the card we play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            before + 2,
            "＜Draw 2＞ on play"
        );
    }

    // ＜Material Save 2＞: when Shoutmon X4 (with a [Shoutmon] under-card) would be deleted, save the
    // matching under-card under a Tamer; the deletion still happens (non-preventing).
    #[test]
    fn material_save_2_saves_matching_under_card_then_deletes() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // Shoutmon X4 over a [Shoutmon] (a DigiXros material) + a Tamer in play.
        g.players[0]
            .battle
            .push(inst(1, &["T-SH", "BT10-009"], false));
        g.players[0].battle.push(inst(2, &["T-TM"], false));
        // A test card on p1 whose [Main] deletes a chosen Digimon.
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                        let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SHOUT, &TAMER, &DELETER]);
        g.turn = 1; // p1 acts
        g.players[1].battle.push(inst(3, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Deleter targets Shoutmon X4 (iid 1).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // ＜Material Save＞ "2" pick → save the [Shoutmon] under-card (offset 0).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The single Tamer destination (if prompted).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        // Shoutmon X4 was deleted (non-preventing).
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Shoutmon X4 deleted"
        );
        // The [Shoutmon] under-card was saved under the Tamer (iid 2), not trashed.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SH"),
            "[Shoutmon] saved under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-SH"),
            "saved card not in trash"
        );
    }

    // [End of Attack]: by placing the under-card under a Tamer, unsuspend the Tamer and delete self.
    #[test]
    fn end_of_attack_self_sacrifice() {
        let reg = Registry::new(vec![&CARD, &SHOUT, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Shoutmon X4 over a [Shoutmon], unsuspended (can attack) + a SUSPENDED Tamer to unsuspend.
        g.players[0]
            .battle
            .push(inst(1, &["T-SH", "BT10-009"], false));
        g.players[0].battle.push(inst(2, &["T-TM"], true));
        g.players[1].battle.push(inst(10, &["T-SH"], true)); // suspended opponent to attack
        g.players[1].deck = vec!["T-SH".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the [EoA] cost
                DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // the Tamer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Shoutmon X4 deleted itself"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(!tamer.suspended, "Tamer unsuspended");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SH"),
            "all digivolution cards placed under the Tamer"
        );
    }
}
