//! BT18-022 Kumamon（チャックモン） — Digimon / Blue·Red / Lv.4 / DP 5000 / play cost 5 / Hybrid / Variable /
//!   [Beastkin].
//! Digivolve: Blue·Red Lv.3: Cost 3. (Also onto a [Tommy Himi] Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Tommy Himi]: Cost 2/[Korikakumon]: Cost 0
//!         [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon.
//!         [When Attacking] [Once Per Turn] 1 of your Digimon or Tamers may digivolve into a blue or
//!           red Digimon card with the [Hybrid] trait in the hand with the digivolution cost reduced
//!           by 1.
//!         (Rule) Trait: Has [Ice-Snow] Type.
//! Inherited: [All Turns] When this Digimon would leave the battle area other than by your effects,
//!            you may play 1 Tamer card with inherited effects from this Digimon's digivolution cards
//!            without paying the cost.
//! Security: (none)
//! Q&A: Q2933-2935/Q6589-6592 — digivolving from a Tamer (the colour spirit / the [Tommy Himi] line)
//!   does NOT treat the Tamer as a Digimon; the bonus draw still happens; can't attack the turn the
//!   Tamer was played; the Tamer placed under is a digivolution card conferring its INHERITED effects.
//!
//! - Printed Tamer requirements: any blue or red Tamer costs 3; [Tommy Himi] costs 2.
//!   Each route keeps the source a Tamer (Q2913) and has its own memory cost.
//!
//! - effect[1] `[When Attacking][OPT]`: pick 1 of your Digimon or Tamers, and digivolve it into a
//!   blue/red [Hybrid] hand card for its printed digivolution cost minus 1 (the requirements hold).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_022::JUMP_GATE;
use crate::decision::prompt::catalog::bt18_022::JUMP_SOURCE_PICK;
use crate::decision::prompt::catalog::bt18_022::JUMP_TARGET_PICK;
use crate::decision::prompt::catalog::bt18_022::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt18_022::PLAY_TAMER_PICK;
use crate::decision::prompt::catalog::bt18_022::TRASH_PICK;

/// "a blue or red Digimon card with the [Hybrid] trait".
fn blue_red_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Blue) || d.printed_colors().contains(&Color::Red))
        && crate::card_query::catalog::bt18_022::TRAIT_EXACT_1.matches(&d)
}

/// "a Tamer card with inherited effects" (Q2753 idiom): a Tamer with at least one INHERITED-scoped box.
fn tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
            iid,
            count: Declared::Fixed(2),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// The hand slots `source` may digivolve into — the engine's own enumeration, restricted to what
/// this card prints ("a blue or red Digimon card with the [Hybrid] trait").
fn eligible_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt18_022::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &blue_red_hybrid,
    )
}

/// `[When Attacking][OPT]`: 1 of your Digimon or Tamers may digivolve into a blue/red [Hybrid] hand
/// card with the cost reduced by 1.
fn when_attacking_jump(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "1 of your Digimon or Tamers" — the effect's own restriction on the source, kept to the ones
    // with somewhere to go.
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
            requirements: crate::effect_evolution::catalog::bt18_022::RESPECT.mode(),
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
    // Tamer-with-inherited cards strictly BELOW the top of this leaving card's stack.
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
    number: "BT18-022",
    name: "チャックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed Blue·Red Lv.3 cost-3 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Tommy Himi]: Cost 2 (Tamer name_exact, cheaper
        // than the generic colour spirit).
        DigivolveReq {
            cost: 2,
            name_exact: Some("氷見友樹"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Korikakumon]: Cost 0 (Digimon name_exact).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ブリザーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    attribute: Attribute::Variable,
    rule_traits: &["氷雪型"],
    // COLOUR spirit: digivolve from hand onto a blue Tamer (treated as a Lv.3 Digimon) for the printed
    // Lv.3 line cost (3).
    digivolve_onto_tamer: &[
        SpiritEvolution {
            names: &["氷見友樹"],
            cost: SpiritCost::Memory(2),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Blue),
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Red),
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
                "[When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon.",
                "【進化時】相手のデジモン1体の進化元を下から2枚破棄する。",
                "【進化時】從下面廢除對方1隻數碼寶貝的進化元卡2張。",
                "【进化时】丢弃对方1只数码宝贝最下方的2张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your Digimon or Tamers may digivolve into a blue or red Digimon card with the [Hybrid] trait in the hand with the digivolution cost reduced by 1.",
                "【アタック時】[ターンに1回]自分のデジモン/テイマー1体を手札の特徴に「ハイブリッド体」を持つ青/赤のデジモンカードに支払う進化コスト-1で進化できる。",
                "【攻擊時】［每回合1次］我方1隻數碼寶貝/馴獸師可以耗費進化消耗值-1進化成手牌中擁有「混合體」特徵的藍色/紅色數碼寶貝卡。",
                "【攻击时】[每回合1次]可以将我方1只数码宝贝/驯兽师以需支付的进化费用-1进化成手牌中拥有“混合体”特征的蓝色/红色数码宝贝卡牌。",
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
                "【双方的回合】当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝进化源中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。",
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
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_jump(ctx),
            },
        ),
        Effect::new(
            When::WouldLeave,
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

    static TOMMY: CardDef = CardDef {
        number: "T-TOM",
        name: "氷見友樹",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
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
    static BR3: CardDef = CardDef {
        number: "T-BR3",
        name: "BlueRed3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue/red [Hybrid] Lv.5 hand target (printed blue Lv.4 line cost 4 → −1 = 3).
    static HYBRID5: CardDef = CardDef {
        number: "T-H5",
        name: "Hybrid5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        form: Form::Hybrid,
        traits: &[],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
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
        ..CardDef::EMPTY
    };
    static UNDER1: CardDef = CardDef {
        number: "T-U1",
        name: "Under1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER2: CardDef = CardDef {
        number: "T-U2",
        name: "Under2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash the bottom 2 dv-cards of an opponent Digimon.
    #[test]
    fn when_digivolving_trashes_bottom_two() {
        let reg = Registry::new(vec![&CARD, &BR3, &OPP, &UNDER1, &UNDER2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BR3"]));
        g.players[0].hand = vec!["BT18-022".into()];
        g.players[0].deck = vec!["T-BR3".into()];
        // Opponent with 3 dv-cards (2 bottom + 1 top): bottom 2 trashed.
        g.players[1]
            .battle
            .push(inst(20, &["T-U1", "T-U2", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-OPP".to_string()],
            "the bottom 2 dv-cards were trashed"
        );
    }

    // [When Attacking]: the Digimon-source path — a blue Lv.4 source digivolves into a blue/red
    // [Hybrid] hand card (Hybrid5, printed cost 4 − 1 = 3).
    #[test]
    fn when_attacking_digivolves_digimon_source_into_hybrid() {
        static BLUE4: CardDef = CardDef {
            number: "T-B4",
            name: "Blue4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE4, &HYBRID5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Kumamon (the attacker, with its [When Attacking] box live as the active top).
        let mut k = inst(1, &["T-B4", "BT18-022"]);
        k.entered_turn = 0;
        g.players[0].battle.push(k);
        // A blue Lv.4 source to digivolve into Hybrid5.
        let mut src = inst(2, &["T-B4"]);
        src.entered_turn = 0;
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["T-H5".into()];
        g.players[0].deck = vec!["T-B4".into()]; // §8-1-3 draw
        let mut foe = inst(20, &["T-OPP"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-H5"),
            "source digivolved into Hybrid5"
        );
    }

    // Q1740: the −1 is a price, not a waiver. A RED Lv.4 source meets no printed line of the
    // blue-Lv.4-only [Hybrid] hand card, so nothing digivolves and nothing is paid.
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
        static BLUE4: CardDef = CardDef {
            number: "T-B4",
            name: "Blue4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED4, &BLUE4, &HYBRID5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        let mut k = inst(1, &["T-B4", "BT18-022"]);
        k.entered_turn = 0;
        g.players[0].battle.push(k);
        // iid 2 is RED — the hand [Hybrid]'s only line wants a BLUE Lv.4, so it is refused.
        let mut refused = inst(2, &["T-R4"]);
        refused.entered_turn = 0;
        g.players[0].battle.push(refused);
        // iid 3 is BLUE — the line accepts it, so the effect does have somewhere to go.
        let mut usable = inst(3, &["T-B4"]);
        usable.entered_turn = 0;
        g.players[0].battle.push(usable);
        g.players[0].hand = vec!["T-H5".into()];
        g.players[0].deck = vec!["T-B4".into()];
        let mut foe = inst(20, &["T-OPP"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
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
                                "the red Lv.4 the printed line rejects is not offered as a source"
                            );
                            let pick = if options.contains(&3) {
                                3
                            } else {
                                options.first().copied().expect("a source")
                            };
                            vec![pick]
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
                    let pick = if options.contains(&3) {
                        3
                    } else {
                        options.first().copied().expect("a source")
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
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
            .expect("refused source");
        assert_eq!(refused.stack(), ["T-R4"], "the rejected source never moved");
        let usable = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("usable source");
        assert_eq!(
            usable.stack(),
            ["T-B4", "T-H5"],
            "the accepted source jumped"
        );
    }

    // effect[2] inherited [All Turns] WouldLeave: when Kumamon would leave by the OPPONENT's effect,
    // salvage a Tamer-with-inherited under-card ([Tommy Himi]) for free.
    #[test]
    fn inherited_would_leave_plays_tamer_with_inherited_free() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOMMY, &BR3, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        // Kumamon BURIED (not its own stack's top) — the subject-keyed WouldLeave responder scan
        // reads `ActiveAt::Inherited` only for a non-top position (mirrors the OnDeletion rule).
        // Tommy Himi (a Tamer w/ inherited) sits even deeper, as a salvage candidate.
        g.players[0]
            .battle
            .push(inst(1, &["T-TOM", "BT18-022", "T-BR3"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TOM")),
            "Tommy Himi played free from the leaving stack"
        );
    }

    // Onto a [Tommy Himi] blue Tamer: the colour spirit makes the blue Tamer a legal target, and the
    // cheaper `[Tommy Himi]` name_exact line (cost 2) wins over the colour-spirit printed cost (3).
    #[test]
    fn spirit_evolves_onto_tommy() {
        let reg = Registry::new(vec![&CARD, &TOMMY, &BR3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TOM"]));
        g.players[0].hand = vec!["BT18-022".into()];
        g.players[0].deck = vec!["T-BR3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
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
            Some("BT18-022"),
            "Kumamon onto Tommy"
        );
        assert_eq!(
            c.memory, 3,
            "the cheaper [Tommy Himi] line cost 2 paid (5 → 3)"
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
            colors: &[Color::Blue],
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
        g.players[0].hand = vec!["BT18-022".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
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
            Some("BT18-022"),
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
        g.players[0].hand = vec!["BT18-022".into()];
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
            c.players[0].hand.iter().any(|x| x == "BT18-022"),
            "the hand card stayed put"
        );
    }

    #[test]
    fn printed_tamer_routes_accept_each_color_and_the_named_tamer() {
        let cases = [
            (&crate::cards::card_bt14_083::CARD, Some(3)),
            (&crate::cards::card_bt14_082::CARD, Some(3)),
            (&crate::cards::card_bt7_086::CARD, Some(2)),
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
