//! BT18-063 Beetlemon（ブリッツモン） — Digimon / Black·Yellow / Lv.4 / DP 5000 / play cost 5 / Hybrid / Variable /
//!   [Cyborg].
//! Digivolve: Black·Yellow Lv.3: Cost 3. (Also onto a [J.P. Shibayama] Tamer, see spirit.)
//! [Effect] [Special Digivolution Condition] [Digivolve] [J.P. Shibayama]: Cost 2/[MetalKabuterimon]:
//!     Cost 0
//!   [When Digivolving] Until the end of your opponent's turn, this Digimon can't be deleted by their
//!     effects.
//!   [When Attacking] 1 of your Digimon or Tamers may digivolve into a black or yellow Digimon card
//!     with the [Hybrid] trait in the hand with the digivolution cost reduced by 1.
//! [Inherited] [All Turns] When this Digimon would leave the battle area other than by your effects,
//!   you may play 1 Tamer card with inherited effects from this Digimon's digivolution cards without
//!   paying the cost.
//! [Security] (none)
//! Q&A: Q2993-2995/Q6633-6636 — digivolving from a Tamer (the [J.P. Shibayama] spirit line) does NOT
//!   treat the Tamer as a Digimon; the bonus draw still happens; can't attack the turn the Tamer was
//!   played; the Tamer placed under is a digivolution card conferring its INHERITED (not security)
//!   effects.
//!
//! - Printed Tamer requirements: any black or yellow Tamer costs 3; [J.P. Shibayama] costs 2.
//!   Each route keeps the source a Tamer (Q2913) and has its own memory cost.
//!
//! - effect[1] `[When Attacking]`: pick 1 of your Digimon or Tamers, and digivolve it into a
//!   black/yellow [Hybrid] hand card for its printed digivolution cost minus 1 (the requirements hold).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_063::JUMP_GATE;
use crate::decision::prompt::catalog::bt18_063::JUMP_SOURCE_PICK;
use crate::decision::prompt::catalog::bt18_063::JUMP_TARGET_PICK;
use crate::decision::prompt::catalog::bt18_063::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt18_063::PLAY_TAMER_PICK;

/// "a black or yellow Digimon card with the [Hybrid] trait".
fn black_yellow_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Black)
            || d.printed_colors().contains(&Color::Yellow))
        && crate::card_query::catalog::bt18_063::TRAIT_EXACT_1.matches(&d)
}

/// "a Tamer card with inherited effects" (Q2753 idiom): a Tamer with at least one INHERITED-scoped box.
fn tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // No decision pauses here — a mandatory self-immunity grant.
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![me],
        // "can't be deleted by THEIR effects" — opponent-source-scoped.
        immunity: Immunity::DeletionByOpponentEffects,
        duration: until_their_turn_end(ctx),
    }]))
}

/// The hand slots `source` may digivolve into — the engine's own enumeration, restricted to what
/// this card prints ("a black or yellow Digimon card with the [Hybrid] trait").
fn eligible_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt18_063::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &black_yellow_hybrid,
    )
}

/// `[When Attacking]`: 1 of your Digimon or Tamers may digivolve into a black/yellow [Hybrid] hand card
/// with the cost reduced by 1.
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
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &JUMP_TARGET_PICK,
            &JUMP_SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: source,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt18_063::RESPECT.mode(),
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
        return Ok(Outcome::Nothing); // a SELF-trigger only
    }
    // "other than by your effects" — the leave must NOT be caused by the controller's own effect.
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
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
    number: "BT18-063",
    name: "ブリッツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed Black·Yellow Lv.3 cost-3 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Black],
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
        // [Special Digivolution Condition] "[MetalKabuterimon]: Cost 0" (Digimon name_exact slide line).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ボルグモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    // [J.P. Shibayama]: Cost 2 — a NAME-keyed Tamer SPIRIT line (the Tamer treated as a Lv.3
    // Digimon, the source this Lv.4 digivolves from — the BT18-047..050 convention).
    digivolve_onto_tamer: &[
        SpiritEvolution {
            names: &["柴山純平"],
            cost: SpiritCost::Memory(2),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Black),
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
                "[When Digivolving] Until the end of your opponent's turn, this Digimon can't be deleted by their effects.",
                "【進化時】相手のターン終了まで、このデジモンは相手の効果で消滅しない。",
                "【進化時】在對方回合結束前，此數碼寶貝不會因對方的效果而消滅。",
                "【进化时】直到对方的回合结束为止，此数码宝贝不会因对方的效果而被消灭。",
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
                "[When Attacking] 1 of your Digimon or Tamers may digivolve into a black or yellow Digimon card with the [Hybrid] trait in the hand with the digivolution cost reduced by 1.",
                "【アタック時】自分のデジモン/テイマー1体を手札の特徴に「ハイブリッド体」を持つ黒/黄のデジモンカードに支払う進化コスト-1で進化できる。",
                "【攻擊時】我方1隻數碼寶貝/馴獸師可以耗費進化消耗值-1進化成手牌中擁有「混合體」特徵的黑色/黃色數碼寶貝卡。",
                "【攻击时】可以将我方1只数码宝贝/驯兽师以需支付的进化费用-1进化成手牌中拥有“混合体”特征的黑色/黄色数码宝贝卡牌。",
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
                run: |ctx| when_digivolving(ctx),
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

    static JP: CardDef = CardDef {
        number: "T-JP",
        name: "柴山純平",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        // A [Your Turn] inherited box so it qualifies as "Tamer with inherited effects".
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    static BY3: CardDef = CardDef {
        number: "T-BY3",
        name: "BlackYellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A black/yellow [Hybrid] Lv.5 hand target (printed black Lv.4 line cost 4 → −1 = 3).
    static HYBRID5: CardDef = CardDef {
        number: "T-H5",
        name: "Hybrid5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        form: Form::Hybrid,
        traits: &[],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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

    // Spirit: digivolve Beetlemon from hand onto a [J.P. Shibayama] Tamer for memory cost 2.
    #[test]
    fn spirit_onto_jp_shibayama_cost_2() {
        let reg = Registry::new(vec![&CARD, &JP, &BY3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-063".into()];
        g.players[0].battle.push(inst(1, &["T-JP"])); // a J.P. Shibayama Tamer
        g.players[0].deck = vec!["T-BY3".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("decision").kind.selection_kind() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-063"),
            "Beetlemon spirit-evolved onto J.P. Shibayama"
        );
        assert_eq!(c.memory, 8, "memory cost 2 (10 → 8)");
    }

    // [When Digivolving]: SELF gains the opponent-scoped deletion immunity until end of opponent's turn.
    #[test]
    fn when_digivolving_grants_self_immunity() {
        let reg = Registry::new(vec![&CARD, &BY3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // BY3 (Lv.3 black) with Beetlemon digivolved on via the printed black Lv.3 line.
        g.players[0].battle.push(inst(1, &["T-BY3"]));
        g.players[0].hand = vec!["BT18-063".into()];
        g.players[0].deck = vec!["T-BY3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "Beetlemon gained the opponent-scoped deletion immunity"
        );
    }

    // Scope: inside the window, YOUR OWN effect still deletes Beetlemon — "can't be
    // deleted by THEIR effects" bars only the opponent's. Revert the grant to the unscoped
    // `DeletionByEffects` → wrongly blocked → this fails.
    #[test]
    fn own_effect_still_deletes_inside_window() {
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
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
        let reg = Registry::new(vec![&CARD, &BY3, &OWN_DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BY3"]));
        g.players[0].battle.push(inst(2, &["T-ODEL"]));
        g.players[0].hand = vec!["BT18-063".into()];
        g.players[0].deck = vec!["T-BY3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "the window is live before the own-side deletion attempt"
        );
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "YOUR OWN effect still deletes Beetlemon inside the window"
        );
    }

    // [When Attacking]: digivolve a source into a black/yellow [Hybrid] hand card with cost −1.
    // Q1740: the −1 is a price, not a waiver. A RED Lv.4 source meets no printed line of the
    // black-Lv.4-only [Hybrid] hand card, so nothing digivolves and nothing is paid.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        static RED4: CardDef = CardDef {
            number: "T-R4",
            name: "Red4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BY3, &RED4, &HYBRID5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        // The attacker is itself a BLACK Lv.4, so the hand [Hybrid]'s line DOES accept it — the
        // board has somewhere to go, and only the red Lv.4 is refused.
        g.players[0].battle.push(inst(1, &["T-BY3", "BT18-063"]));
        g.players[0].battle.push(inst(2, &["T-R4"])); // the red source the line refuses
        g.players[0].hand = vec!["T-H5".into()];
        g.players[0].deck = vec!["T-BY3".into(); 2];
        g.players[1].security = vec![SecCard::down("T-BY3".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                                "the red Lv.4 the printed line rejects is not offered as a source"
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
                        "the red Lv.4 the printed line rejects is not offered as a source"
                    );
                    let first = options.first().copied().expect("a source");
                    e.answer_choice(Answer::Iids(vec![first]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let refused = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(refused.stack(), ["T-R4"], "the rejected source never moved");
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker on field");
        assert_eq!(
            attacker.stack_top().map(String::as_str),
            Some("T-H5"),
            "the accepted source jumped"
        );
    }

    #[test]
    fn when_attacking_jumps_into_hybrid_cost_minus_one() {
        let reg = Registry::new(vec![&CARD, &BY3, &HYBRID5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        // A Lv.4 black source (Beetlemon itself) able to attack; HYBRID5 in hand (black Lv.4 line cost 4).
        g.players[0].battle.push(inst(1, &["T-BY3", "BT18-063"])); // Beetlemon, Lv.4 black/yellow
        g.players[0].hand = vec!["T-H5".into()];
        g.players[0].deck = vec!["T-BY3".into(); 2]; // §8-1-3 draw
        g.players[1].security = vec![SecCard::down("T-BY3".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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

                        options.into_iter().filter(|&i| i == 1).collect()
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
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().filter(|&i| i == 1).collect(),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-H5"),
            "the source digivolved into the [Hybrid] Lv.5"
        );
        assert_eq!(c.memory, 7, "cost 4 − 1 = 3 (10 → 7)");
    }

    // Inherited [All Turns]: on a non-self leave, play a Tamer-with-inherited from under it for free.
    #[test]
    fn inherited_plays_under_tamer_on_opp_leave() {
        let reg = Registry::new(vec![&CARD, &JP, &HYBRID5, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — opp's effect deletes the carrier
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -5; // p1's side (turn=1) — positive memory would end the turn and bar the activation
        g.next_iid = 40;
        // A carrier (top T-H5) whose digivolution cards are BT18-063 (inherited box LIVE while buried)
        // over a J.P. Shibayama (a Tamer-with-inherited the inherited box plays on a non-self leave).
        g.players[0]
            .battle
            .push(inst(1, &["T-JP", "BT18-063", "T-H5"]));
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let battle_before = g.players[0].battle.len();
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
            "Beetlemon left (opp deletion)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-JP".to_string()]),
            "the under-Tamer was played as its own Tamer instance"
        );
        assert!(
            c.players[0].battle.len() >= battle_before,
            "the Tamer re-entered"
        );
    }

    // The opponent-blocked direction (review, Lens 3): with the scoped immunity live,
    // the OPPONENT's delete effect is blocked. Seeded-buff (the grant type itself is pinned by
    // the grant tests above); disable the scoped arm in `protected_from_deletion` → this fails.
    #[test]
    fn opponent_effect_deletion_blocked() {
        static OPP_DELETER: CardDef = CardDef {
            number: "T-XDEL",
            name: "OppDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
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
        let reg = Registry::new(vec![&CARD, &OPP_DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts (the "until the end of their turn" window)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 30;
        let mut protected = inst(1, &["BT18-063"]);
        protected.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[0].battle.push(protected);
        g.players[1].battle.push(inst(10, &["T-XDEL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 10 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the OPPONENT's delete effect is blocked by the scoped immunity"
        );
    }

    #[test]
    fn printed_tamer_routes_accept_each_color_and_the_named_tamer() {
        let cases = [
            (&crate::cards::card_bt14_086::CARD, Some(3)),
            (&crate::cards::card_bt14_084::CARD, Some(3)),
            (&crate::cards::card_bt7_089::CARD, Some(2)),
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
