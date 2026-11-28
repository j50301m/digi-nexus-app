//! BT17-067 DexDoruGreymon（デクスドルグレモン） — Digimon / Purple·Black / Lv.5 / DP 8000 / play 8 / Ultimate / Virus /
//!   [Undead]/[X Antibody]/[SoC].
//! Digivolve: Purple/Black Lv.4: Cost 4.
//! Special Digivolution Condition: [Digivolve] [DoruGreymon]: Cost 1
//! Effect: [Trash] [All Turns] When one of your [DoruGreymon] would be deleted, by digivolving it into
//!           this card without paying the cost, prevent that deletion.
//!         [When Digivolving] Trash 1 card in your hand. Then, ＜Draw 1＞. If [DoruGreymon] is in this
//!           Digimon's digivolution cards or this digivolved from the trash, delete 1 of your
//!           opponent's Digimon with a play cost of 6 or less instead.
//! Inherited: [End of Attack] [Once Per Turn] You may choose 1 of your Digimon. Delete 1 of your
//!           chosen Digimon and 1 of your opponent's Digimon with as high or lower a level as that
//!           Digimon.
//! Security: (none)
//!
//! References: Q2821, Q2822, Q2823, Q2824, Q2825, §17.

use crate::card_query::catalog::bt17_067 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_067::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_067::HAND_TRASH_PICK;
use crate::decision::prompt::catalog::bt17_067::INH_GATE;
use crate::decision::prompt::catalog::bt17_067::INH_OPP_PICK;
use crate::decision::prompt::catalog::bt17_067::INH_OWN_PICK;
use crate::decision::prompt::catalog::bt17_067::TRASH_PREVENT;

static TRASH_PREVENT_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_PREVENT),
    payment: CostPlan::One(CostPart::Digivolve {
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                common::trash_prevent_targets(ctx, &crate::card_query::catalog::bt17_067::PRINTED_1)
            },
            prompt: &common::TRASH_PREVENT_PICK,
            auto_single: true,
        },
        card: CostEvolutionCard::ThisTrash,
        payment: &Payment::WithoutPaying,
    }),
    benefit: &EffectStage::Process(|_, input| {
        let Some(target) = input.paid().and_then(|paid| paid.field_target(0)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::replace(Replace::PreventLeaves {
            targets: vec![target],
        }))
    }),
});

/// Whether the current source has [DoruGreymon] beneath its top.
fn dorugreymon_in_stack(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.battle(ctx.controller).find(|i| i.iid() == me) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::PRINTED_1.matches(&d))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "Trash 1 card in your hand." — mandatory when the hand is non-empty.
    if !ctx.game.own_hand().is_empty() {
        let picked = ctx.pick_cards_prompt(p, CardZone::Hand, 1, 1, &HAND_TRASH_PICK)?;
        if !picked.is_empty() {
            ops.push(Op::TrashFromHand {
                player: p,
                indices: picked,
            });
        }
    }
    if ops.is_empty() {
        return after_hand_trash(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        after_hand_trash(ctx, me)
    }))
}

fn after_hand_trash(ctx: &Ctx, me: Iid) -> RunResult {
    let from_trash = matches!(
        ctx.event.clone(),
        Event::Digivolved {
            from_trash: true,
            ..
        }
    );
    if dorugreymon_in_stack(ctx, me) || from_trash {
        Ok(ctx
            .pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(6),
                false,
                &DELETE_PICK,
            )?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    } else {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }
}

fn inherited_end_of_attack(ctx: &ActivationCtx) -> RunResult {
    // "You may choose 1 of your Digimon." — a labeled yes/no gate then a mandatory own pick.
    let own = ctx.all_digimons(Filter::your_digimon());
    if own.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&INH_GATE, |ctx| {
        let pairs: Vec<_> = own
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
            ctx.pick_field_pairs_prompt(&pairs, &INH_OWN_PICK, &INH_OPP_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        let mut ops = vec![Op::Delete { iid: chosen }];
        ops.extend(opponent.map(|iid| Op::Delete { iid }));
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-067",
    name: "デクスドルグレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
        // [Special Digivolution Condition] [Digivolve] [DoruGreymon]: Cost 1
        DigivolveReq {
            name_exact: Some("ドルグレモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash 1 card in your hand. Then, ＜Draw 1＞. If [DoruGreymon] is in this Digimon's digivolution cards or this digivolved from the trash, delete 1 of your opponent's Digimon with a play cost of 6 or less instead.",
                "【進化時】自分の手札を1枚破棄する。その後、≪1ドロー≫。このデジモンの進化元に「ドルグレモン」があるか、トラッシュから進化していたなら、代わりに登場コスト6以下の相手のデジモン1体を消滅させる。",
                "【進化時】廢除我方手牌1張。之後，《1抽》。若此數碼寶貝的進化元中有「多路龍獸」，或從廢卡區中進化，則替換成消滅對方1隻登場消耗值6以下的數碼寶貝。",
                "【进化时】丢弃我方的1张手牌。此后，《抽1张卡》。若此数码宝贝的进化源中存在“多路暴龙兽”，或从废弃区中进化，则效果改为消灭对方1只登场费用不高于6的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] You may choose 1 of your Digimon. Delete 1 of your chosen Digimon and 1 of your opponent's Digimon with as high or lower a level as that Digimon.",
                "【アタック終了時】[ターンに1回]自分のデジモン1体を選べる。選んだ自分のデジモン1体とそのデジモンのLv.以下の相手のデジモン1体を消滅させる。",
                "【攻擊結束時】［每回合1次］可以選擇我方1隻數碼寶貝。消滅1隻選擇的我方數碼寶貝和對方1隻Lv.低於等於該數碼寶貝的數碼寶貝。",
                "【攻击结束时】[每回合1次]可以选择我方的1只数码宝贝。消灭我方1只被选中的数码宝贝和对方1只等级不高于该数码宝贝Lv.数值的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [All Turns]",
                "[トラッシュ]【お互いのターン】",
                "［廢卡區］【雙方回合】",
                "[废弃区]【双方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [All Turns] When one of your [DoruGreymon] would be deleted, by digivolving it into this card without paying the cost, prevent that deletion.",
                "[トラッシュ]【お互いのターン】自分の「ドルグレモン」が消滅するとき、そのデジモンをこのカードにコストを支払わずに進化させることで、消滅しない。",
                "［廢卡區］【雙方回合】我方「多路龍獸」即將消滅時，不需耗費消耗值將該數碼寶貝進化成這張卡片，即不會消滅。",
                "[废弃区]【双方的回合】当我方的“多路暴龙兽”将要被消灭时，可不支付费用将该数码宝贝进化成此卡牌，并使其不会被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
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

    #[test]
    fn x_antibody_trait_is_hyphenated() {
        // Canonical [X Antibody] trait string is hyphenated ("X-Antibody"); the space form is a
        // silent no-op against every `base_traits` X-Antibody filter (130-file convention).
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [DoruGreymon] (the Lv.4 that this card prevents the deletion of).
    static DORUGREYMON: CardDef = CardDef {
        number: "T-DORU",
        name: "ドルグレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6), // play cost 6 → a valid [When Digivolving] delete target
        ..CardDef::EMPTY
    };
    static FOE_EXPENSIVE: CardDef = CardDef {
        number: "T-FE",
        name: "Foeexpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11), // play cost 11 → NOT a valid target
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g
    }

    #[test]
    fn special_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ドルグレモン") && r.cost == 1)
        );
    }

    // N1 [Trash][All Turns]: a [DoruGreymon] would be deleted by an effect → digivolve it into THIS
    // trash card to prevent the deletion. Then its [When Digivolving] delete fires (a [DoruGreymon] is
    // now buried). REVERT-PROOF: removing the N1 scan loses the prevent → the DoruGreymon is gone.
    #[test]
    fn trash_prevent_digivolves_dorugreymon_into_this() {
        // Helper that deletes iid 1 (the DoruGreymon) by effect.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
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
        let reg = Registry::new(vec![
            &CARD,
            &DORUGREYMON,
            &DEL,
            &FOE6,
            &FOE_EXPENSIVE,
            &JUNK,
        ]);
        let mut g = game();
        g.next_digivolve_discount = 2;
        g.players[0].battle.push(inst(1, &["T-DORU"])); // the DoruGreymon (would be deleted)
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        g.players[0].hand = vec!["T-JUNK".into()]; // a hand card to trash for [When Digivolving]
        g.players[0].deck = vec!["T-JUNK".into(); 3]; // §8-1-3 digivolve draw source
        g.players[0].trash = vec!["BT17-067".into()]; // the N1 trash responder
        g.players[1].battle.push(inst(10, &["T-F6"])); // play-cost-6 opp → a valid [When Digi] delete
        g.players[1].battle.push(inst(11, &["T-FE"])); // play-cost-11 opp → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.intent,
                        PickIntent::DigivolveCost
                    );
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the prevent
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash hand
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&10) {
                        assert!(!options.contains(&11), "only play-cost ≤6 opp targetable");
                        assert_eq!(
                            e.game().players[0].trash,
                            vec!["T-JUNK".to_string()],
                            "trash completes before choosing the victim"
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.next_digivolve_discount, 2,
            "without paying does not consume a future discount"
        );
        // The DoruGreymon survived (now DexDoruGreymon on top) — NOT deleted.
        let saved = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("instance survived");
        assert_eq!(
            saved.stack_top().map(String::as_str),
            Some("BT17-067"),
            "digivolved into DexDoruGreymon"
        );
        assert!(
            saved.stack().iter().any(|x| x == "T-DORU"),
            "[DoruGreymon] now in its digivolution cards"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT17-067"),
            "the trash copy was consumed"
        );
        // The [When Digivolving] delete fired (DoruGreymon buried) on the play-cost-6 opp.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp play-cost-6 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp play-cost-11 survives"
        );
    }

    // [When Digivolving] WITHOUT a buried [DoruGreymon]: trash 1, then ＜Draw 1＞ (no delete).
    #[test]
    fn when_digivolving_draws_when_no_dorugreymon() {
        // A plain Lv.4 (NOT a DoruGreymon) to digivolve onto → no buried DoruGreymon in the stack.
        static OTHER4: CardDef = CardDef {
            number: "T-O4",
            name: "Other4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OTHER4, &JUNK, &FOE6]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-O4"]));
        g.players[0].hand = vec!["BT17-067".into(), "T-JUNK".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 4];
        g.players[1].battle.push(inst(10, &["T-F6"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash junk
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // No buried DoruGreymon → it drew (deck shrank by the §8-1-3 digivolve draw + the effect
        // draw = 2), and the opponent's Digimon was NOT deleted.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no [When Digi] delete (drew instead)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 2,
            "digivolve draw + effect Draw 1"
        );
    }

    // box2 inherited [End of Attack][OPT]: choose 1 own Digimon to delete, then delete 1 opponent
    // Digimon whose level ≤ the chosen one's.
    #[test]
    fn inherited_end_of_attack_deletes_own_and_lower_level_opp() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &FOE6]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-067", "T-TOP"])); // buried → inherited box live
        g.players[1].battle.push(inst(10, &["T-F6"])); // Lv.5 ≤ TOP's Lv.6
        g.players[1].security = vec!["T-F6".into()]; // ≥1 security so the game doesn't end
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0, 1]), // The attacker and the lower-level opponent.
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the chosen own Digimon was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤level opponent Digimon was deleted"
        );
    }
}
