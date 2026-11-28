//! BT18-076 Loweemon（レーベモン） — Digimon / Purple·Yellow / Lv.4 / DP 5000 / play cost 5 / Hybrid / Variable /
//!   [Warrior].
//! Digivolve: Purple·Yellow Lv.3: Cost 3. (Also onto a [Koichi Kimura] Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Koichi Kimura]: Cost 2/[KaiserLeomon]: Cost 0
//!         [When Digivolving] ＜Draw 1＞ and trash 1 card in your hand.
//!         [When Attacking] 1 of your Digimon or Tamers may digivolve into a purple or yellow Digimon
//!           card with the [Hybrid] trait in your trash.
//! Inherited: [All Turns] When this Digimon would leave the battle area other than by your effects, you
//!            may play 1 Tamer card with inherited effects from this Digimon's digivolution cards without
//!            paying the cost.
//! Security: (none)
//! Q&A: Q3020-3022/Q6649-6652 — spirit-from-Tamer semantics (the digivolved-from Tamer is NOT treated as
//!   a Digimon; bonus draw still happens; can't attack the turn the Tamer was played; a Tamer placed
//!   under is a digivolution card conferring its INHERITED — not security — effects).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_076::JUMP_GATE;
use crate::decision::prompt::catalog::bt18_076::JUMP_SOURCE_PICK;
use crate::decision::prompt::catalog::bt18_076::JUMP_TARGET_PICK;
use crate::decision::prompt::catalog::bt18_076::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt18_076::PLAY_TAMER_PICK;

/// "a purple or yellow Digimon card with the [Hybrid] trait" (the trash digivolve target).
fn purple_yellow_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Purple)
            || d.printed_colors().contains(&Color::Yellow))
        && crate::card_query::catalog::bt18_076::TRAIT_EXACT_1.matches(&d)
}

/// "a Tamer card with inherited effects": a Tamer with at least one INHERITED-scoped box.
fn tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

fn when_digivolving_draw_trash(ctx: &Ctx) -> RunResult {
    draw_one_then_trash_one(ctx)
}

/// The trash slots `source` may digivolve into — the engine's own enumeration, restricted to what
/// this card prints ("a purple or yellow Digimon card with the [Hybrid] trait").
fn eligible_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt18_076::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &purple_yellow_hybrid,
    )
}

fn when_attacking_jump(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "1 of your Digimon or Tamers", kept to the ones with somewhere to go.
    let sources: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect::<Vec<_>>()
        .into_iter()
        .filter(|src| !eligible_slots(ctx, src.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&JUMP_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                eligible_slots(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((trash_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Trash,
            &pairs,
            &JUMP_TARGET_PICK,
            &JUMP_SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: source,
            trash_index,
            payment: Payment::PrintedCost { discount: 0 },
            requirements: crate::effect_evolution::catalog::bt18_076::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[All Turns]` (`When::WouldLeave`): when the carrier would leave OTHER THAN by your
/// effects, optionally play 1 Tamer-with-inherited from THIS card's own digivolution cards for free.
fn inherited_play_tamer_on_leave(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing); // "other than by your effects"
    }
    let accept = |d: LiveCard<'_>| tamer_with_inherited(d);
    if !any_under_card(ctx, me.clone(), accept) {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_TAMER_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_cards_where_prompt(&me, accept, 1, 1, &PLAY_TAMER_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsTamer {
            card,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-076",
    name: "レーベモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed Purple·Yellow Lv.3 cost-3 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Purple],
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
        // [Special Digivolution Condition] [Digivolve] [Koichi Kimura]: Cost 2 (Tamer name_exact).
        DigivolveReq {
            cost: 2,
            name_exact: Some("木村輝一"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [KaiserLeomon]: Cost 0 (Digimon name_exact).
        DigivolveReq {
            cost: 0,
            name_exact: Some("カイザーレオモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    // COLOUR spirit (the generic "from Tamer" line): onto a purple Tamer for the printed Lv.3 cost (3).
    digivolve_onto_tamer: &[
        SpiritEvolution {
            names: &["木村輝一"],
            cost: SpiritCost::Memory(2),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Purple),
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Yellow),
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 1＞ and trash 1 card in your hand.",
                "【進化時】≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【進化時】《1抽》、廢除我方手牌1張。",
                "【进化时】《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] 1 of your Digimon or Tamers may digivolve into a purple or yellow Digimon card with the [Hybrid] trait in your trash.",
                "【アタック時】自分のデジモン/テイマー1体をトラッシュの特徴に「ハイブリッド体」を持つ紫/黄のデジモンカードに進化できる。",
                "【攻擊時】我方1隻數碼寶貝/馴獸師可以進化成廢卡區中擁有「混合體」特徵的紫色/黃色數碼寶貝卡。",
                "【攻击时】可以将我方1只数码宝贝/驯兽师进化成废弃区中拥有“混合体”特征的紫色/黄色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area other than by your effects, you may play 1 Tamer card with inherited effects from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_draw_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_jump(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_play_tamer_on_leave(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A purple/yellow Lv.4 [Hybrid] whose printed line accepts a purple Lv.3 source (the trash target).
    static HYBRID4: CardDef = CardDef {
        number: "T-H4",
        name: "Hybrid4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Tamer-with-inherited for the WouldLeave play test.
    static INH_TAMER: CardDef = CardDef {
        number: "T-IT",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    // A driver whose [Main] deletes iid 1 (drives Loweemon's inherited WouldLeave).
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: ＜Draw 1＞ then trash 1 hand card.
    #[test]
    fn digivolving_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["BT18-076".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // §8-1-3 digivolve draw (1) + ＜Draw 1＞ (1) = 2 drawn; trash 1 → trash has 1 card.
        assert_eq!(c.players[0].trash.len(), 1, "trashed 1 from hand");
    }

    // [When Attacking]: a purple Lv.3 source digivolves into a purple/yellow [Hybrid] in the trash.
    #[test]
    fn attacking_digivolves_source_into_trash_hybrid() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &HYBRID4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        // Loweemon attacker (its own top) + another purple Lv.3 source (iid 2) to digivolve.
        g.players[0].battle.push(inst(1, &["BT18-076"]));
        g.players[0].battle.push(inst(2, &["T-P3"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["T-H4".into()]; // the digivolve target in the trash
        g.players[1].battle.push(inst(20, &["T-FILL"])); // an attack target (so the attack is legal)
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source survives");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-H4"),
            "the source digivolved into the trash Hybrid"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-H4"),
            "the Hybrid left the trash"
        );
    }

    // inherited [All Turns] WouldLeave: on deletion by the opponent, play a Tamer-with-inherited from
    // Q1740: a free requirement-respecting digivolution still needs a line. A YELLOW Lv.3 source
    // meets no printed line of the purple-Lv.3-only [Hybrid] in the trash, so nothing digivolves.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        static YELLOW3: CardDef = CardDef {
            number: "T-Y3",
            name: "Yellow3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE3, &YELLOW3, &HYBRID4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-076"]));
        g.players[0].battle.push(inst(2, &["T-Y3"])); // yellow Lv.3 — the trash line refuses it
        g.players[0].battle.push(inst(3, &["T-P3"])); // purple Lv.3 — the trash line accepts it
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["T-H4".into()];
        g.players[1].battle.push(inst(20, &["T-FILL"]));
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        {
                            assert!(
                                !options.contains(&2),
                                "the yellow Lv.3 the printed line rejects is not offered as a source"
                            );
                            let first = options.first().copied().expect("a source");
                            vec![first]
                        }
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&2),
                        "the yellow Lv.3 the printed line rejects is not offered as a source"
                    );
                    let first = options.first().copied().expect("a source");
                    e.answer_choice(Answer::Iids(vec![first]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let refused = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source survives");
        assert_eq!(refused.stack(), ["T-Y3"], "the rejected source never moved");
        let usable = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("usable source");
        assert_eq!(
            usable.stack(),
            ["T-P3", "T-H4"],
            "the accepted source jumped"
        );
    }

    // this card's digivolution cards for free.
    #[test]
    fn would_leave_plays_inherited_tamer() {
        let reg = Registry::new(vec![&CARD, &INH_TAMER, &HYBRID4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (their deleter acts)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p1's side (turn=1) — positive memory would end the turn and bar the activation
        g.next_iid = 40;
        // A carrier (top T-H4) whose digivolution cards are BT18-076 (the inherited box LIVE while it is
        // buried) over a Tamer-with-inherited (T-IT) the box plays on a non-self leave.
        g.players[0]
            .battle
            .push(inst(1, &["T-IT", "BT18-076", "T-H4"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Loweemon left (deleted)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IT")),
            "the Tamer-with-inherited was played from the digivolution cards"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT18-076".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-076"),
            "the Hybrid stacked onto the Tamer"
        );
    }

    // A Tamer outside both printed colors and the named requirement cannot host this card.
    #[test]
    fn spirit_evolution_refuses_the_wrong_tamer_colour() {
        static WRONG_TAMER: CardDef = CardDef {
            number: "T-WTAM",
            name: "Wrong Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static WRONG_FILL: CardDef = CardDef {
            number: "T-WFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn wrong_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &WRONG_TAMER, &WRONG_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(wrong_inst(1, "T-WTAM"));
        g.players[0].hand = vec!["BT18-076".into()];
        g.players[0].deck = vec!["T-WFILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "the wrong-colour Tamer offers no line");
        let c = e.committed();
        assert_eq!(c.memory, 12, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT18-076"),
            "the hand card stayed put"
        );
    }

    #[test]
    fn printed_tamer_routes_accept_each_color_and_the_named_tamer() {
        let cases = [
            (&crate::cards::card_bt14_087::CARD, Some(3)),
            (&crate::cards::card_bt14_084::CARD, Some(3)),
            (&crate::cards::card_bt7_091::CARD, Some(2)),
            (&crate::cards::card_bt14_088::CARD, None),
        ];
        let mut defs = vec![&CARD];
        defs.extend(cases.iter().map(|(source, _)| *source));
        let reg = Registry::new(defs);
        for (source, cost) in cases {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[source.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![source.number.into(); 4];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action),
                cost.is_some(),
                "printed Tamer eligibility for {}",
                source.number,
            );
            let Some(cost) = cost else { continue };
            let mut engine = Engine::new(g, &reg);
            let mut result = engine.act(action);
            for _ in 0..12 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let kind = &engine.decision().expect("decision").kind;
                let answer = match kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => crate::card_test_choices::first_complete_selection(kind),
                };
                result = engine.answer_choice(answer);
            }
            assert_eq!(result, StepResult::Idle);
            let committed = engine.committed();
            assert_eq!(
                committed.players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number),
            );
            assert_eq!(committed.memory, 10 - cost, "{}", source.number);
        }
    }
}
