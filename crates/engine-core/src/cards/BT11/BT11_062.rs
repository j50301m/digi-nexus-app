//! BT11-062 Agumon (X Antibody)（アグモンX抗体） — Black Digimon, Lv.3, DP 3000, play cost 4, Rookie,
//! [Reptile]/[X Antibody], Virus.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Agumon]
//!         [On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Greymon]
//!           or [X Antibody] in its name and 1 black Tamer card among them to your hand. Place the rest
//!           at the bottom of your deck in any order.
//! Inherited: [All Turns] When this Digimon with [Greymon] or [Omnimon] in its name would be deleted or
//!           returned to your hand or deck by an effect, by placing 1 [X Antibody] from this Digimon's
//!           digivolution cards at the bottom of its owner's deck, prevent this Digimon from leaving play.
//! Security: (none)
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (the BT9-008 two-distinct reveal idiom): reveal top
//!   3, group A = a card with [Greymon] OR [X Antibody] in its NAME → hand; group B = a black Tamer →
//!   hand (Q2095: add whichever group has a candidate; Q2096: must add as many as possible; the two
//!   groups pick distinct offsets). The rest go to the deck bottom (one owned reveal batch).
//!
//! References: Q1827, Q1850, Q1852, Q1899, §15-7-2, §2-3-1-2, §2-3-1-3.

use crate::card_query::catalog::bt11_062 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_062::GROUP_GREYMON_XANTIBODY_NAME;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_062::GROUP_BLACK_TAMER;

use crate::decision::prompt::catalog::bt11_062::NAME_PICK;
use crate::decision::prompt::catalog::bt11_062::PREVENT_COST_PICK;
use crate::decision::prompt::catalog::bt11_062::PREVENT_GATE;
use crate::decision::prompt::catalog::bt11_062::TAMER_PICK;

fn reveal_add(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // group A: a card with [Greymon] or [X Antibody] in its NAME (CONTAINS, alias-aware — the
            // [X Antibody] trap: this is a NAME check, the trait does not count).
            let name_offsets = offsets_where(&|d| {
                d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2)
            });
            // group B: a BLACK Tamer.
            let tamer_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Black)
            });
            // ONE window: both adds are roles over the same reveal — "two distinct cards" is
            // the window's unconditional cross-role exclusion.
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: NAME_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GREYMON_XANTIBODY_NAME.clone()),
                            eligible: name_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: TAMER_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_BLACK_TAMER.clone()),
                            eligible: tamer_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// The prevent cost's source card: the one NAMED exactly "X Antibody" (`name_is`), NOT a holder
/// of the X-Antibody trait.
fn is_x_antibody(d: LiveCard<'_>) -> bool {
    query::PRINTED_3.matches(&d)
}

static INHERITED_WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // Self-replacement only (the W6 sweep also dispatches WouldLeave to OTHER instances).
        if iid != host {
            return false;
        }
        // "deleted OR returned to your hand or deck BY AN EFFECT" — only an EFFECT leave (battle / §17
        // DP-zero rule deletion have `by_player == None`).
        if by_player.is_none() {
            return false;
        }
        // Name gate: the carrier's current EFFECTIVE name CONTAINS [Greymon] or [Omnimon] (instance-aware
        // single source, so an opponent KingSukamon's M1 override of this Digimon is honoured).
        if !(ctx.matches_name(&host, &query::PRINTED_1)
            || ctx.matches_name(&host, &query::NAME_CONTAINS_OMNIMON))
        {
            return false;
        }
        // §15-7-2: the cost must be PAYABLE — an [X Antibody]-named under-card to place at deck bottom.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
            host: CostPlacementHost::This,
            accept: is_x_antibody,
            count: CostCardCount::Exact(1),
            distinct_names: false,
            auto_all: false,
            prompt: &PREVENT_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-062",
    name: "アグモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Agumon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("アグモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Greymon] or [X Antibody] in its name and 1 black Tamer card among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の名称に「グレイモン」か「X抗体」を含むカードと黒のテイマーカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中名稱包含「暴龍獸」或「X抗體」的卡片和黑色馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“暴龙兽”或“X抗体”的卡牌和1张黑色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                "[All Turns] When this Digimon with [Greymon] or [Omnimon] in its name would be deleted or returned to your hand or deck by an effect, by placing 1 [X Antibody] from this Digimon's digivolution cards at the bottom of its owner's deck, prevent this Digimon from leaving play.",
                "【お互いのターン】名称に「グレイモン」か「オメガモン」を含むこのデジモンが効果で消滅するときか、手札、デッキに戻るとき、このデジモンの進化元から、「X抗体」1枚をデッキの下に戻すことで、消滅せず、手札、デッキに戻らない。",
                "【雙方回合】名稱包含「暴龍獸」或「奧米加獸」的此數碼寶貝因效果即將消滅時，或即將放回手牌、卡組時，從此數碼寶貝的進化元中，將1張「X抗體」放回卡組下面，即不會消滅，不會放回手牌、卡組。",
                "【双方的回合】当名称中包含“暴龙兽”或“奥米加兽”的此数码宝贝因效果将要被消灭时，或将要放回到手牌、卡组时，可从此数码宝贝的进化源中，将1张“X抗体”放回到卡组最下方，并使此数码宝贝不会被消灭，不会放回到手牌、卡组。",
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
                run: |ctx| reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED_WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BLACK_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Blacktamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option card (named exactly "X Antibody").
    static XAB_OPT: CardDef = CardDef {
        number: "T-XABO",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A [Greymon]-name Lv.4 top so the carrier's name gate passes.
    static GREY_TOP: CardDef = CardDef {
        number: "T-GTOP",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes 1 of your Digimon (an effect-driven leave).
    fn del(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] from [Agumon] (special line cost 0): reveal Greymon, BlackTamer, filler →
    // add both, filler to deck bottom.
    #[test]
    fn reveal_adds_greymon_and_black_tamer() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &GREYMON, &BLACK_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].hand = vec!["BT11-062".into()];
        // tail = top: reveal GREYMON(o0), BTMR(o1), FILLER(o2). +1 §8-1-3 draw fodder.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-BTMR".into(),
            "T-GREY".into(),
            "T-AGU".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string()),
            "[Greymon] added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BTMR".to_string()),
            "black Tamer added"
        );
    }

    // effects[0] [On Play] (a direct hand play, not a digivolution): shares the same reveal-add body.
    #[test]
    fn on_play_from_hand_reveals_adds_greymon_and_black_tamer() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &BLACK_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-062".into()];
        // tail = top: reveal GREYMON(o0), BTMR(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-BTMR".into(), "T-GREY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string()),
            "[Greymon] added via the direct-play [On Play] box"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BTMR".to_string()),
            "black Tamer added"
        );
    }

    // Inherited [All Turns] WouldLeave: an effect delete is prevented by placing an [X Antibody]-named
    // under-card at the deck bottom (carrier name 「メタルグレイモン」 contains 「グレイモン」).
    #[test]
    fn effect_delete_prevented_by_x_antibody_under_card() {
        let reg = Registry::new(vec![&CARD, &GREY_TOP, &XAB_OPT, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's delete is an opponent effect to p0
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        // p0 stack: [X Antibody (under, idx 0), Agumon X (buried), MetalGreymon (top)].
        let mut mon = inst(1, &["T-XABO", "BT11-062", "T-GTOP"]);
        mon.suspended = false;
        g.players[0].battle.push(mon);
        g.players[1].battle.push(inst(20, &["T-GTOP"])); // §4-22 Black colour source for the Black Option
        g.players[1].hand = vec!["T-DEL".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Digimon did NOT leave (prevent paid)"
        );
        let mon = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            !mon.stack().contains(&"T-XABO".to_string()),
            "[X Antibody] under-card left the stack"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 1,
            "[X Antibody] went to the deck bottom"
        );
    }

    // Without an [X Antibody]-NAMED under-card, the prevent can't be paid → the Digimon is deleted.
    // The buried card here is BT11-062 itself: its name "アグモンX抗体" CONTAINS the bracket
    // text and it carries the [X-Antibody] TRAIT, so this stack is a live false positive for both
    // wrong readings — it passes only because the cost search is §2-3-1-2 exact name (Q1850/Q1852).
    #[test]
    fn no_x_antibody_under_card_no_prevent() {
        let reg = Registry::new(vec![&CARD, &GREY_TOP, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        let mut mon = inst(1, &["T-FILL", "BT11-062", "T-GTOP"]); // no [X Antibody] under-card
        mon.suspended = false;
        g.players[0].battle.push(mon);
        g.players[1].battle.push(inst(20, &["T-GTOP"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut gates = 0;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gates += 1;
            }
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            gates, 0,
            "no [X Antibody] under-card → the prevent gate is never offered"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Digimon was deleted"
        );
    }

    // §15-7-2: the prevent's `cost` is the REAL deck-bottom return of the [X Antibody]
    // under-card (the engine's cost gate reads that op's report; an empty / stand-in cost would be
    // vacuously "paid"). Pure run: the inherited box, asked on the carrier's effect-leave.
    #[test]
    fn prevent_cost_is_the_real_x_antibody_return() {
        let reg = Registry::new(vec![&CARD, &GREY_TOP, &XAB_OPT, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        // p0 stack: [filler (idx 0), X Antibody (idx 1), Agumon X (buried), MetalGreymon (top)].
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-XABO", "BT11-062", "T-GTOP"]));
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT11-062".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false,
                kind: LeaveKind::Deleted,
            },
            When::WouldLeave,
            Some(PrintedOn::inherited("BT11-062".into())),
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let effect = CARD
            .effects
            .iter()
            .find(|effect| effect.timing() == When::WouldLeave)
            .expect("registered prevent");
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            effect.test_run(&ctx).expect("no pause")
        else {
            panic!("expected a prevent");
        };
        let (outcome, _) =
            crate::sim::Sim::test_cost_body(effect, &ctx, &answers).expect("payment resolves");
        assert!(matches!(
            outcome,
            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                replace: crate::ReplaceData::PreventLeave,
                ..
            })
        ));
        assert!(
            matches!(
                           cost.as_slice(),
                           [crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                               host: 1,
            cards: crate::UnderCardSetData::Chosen(stack_indices),
                            .. }] if stack_indices == &vec![crate::SelectedUnderCardData::test_selected(1, 1)]
                       ),
            "the cost names the [X Antibody] under-card (index 1), not the filler: {cost:?}"
        );
    }

    // A SECOND card named [X Antibody] (another printing) — so a test can tell which one paid.
    static XAB_ALIAS: CardDef = CardDef {
        number: "T-XABA",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO [X Antibody] digivolution cards, WHICH one pays the prevent is
    // the player's choice. Slot 0 is a non-qualifying filler, so the second candidate is the THIRD
    // slot — an answer read as a slot index would return the wrong card.
    #[test]
    fn the_player_chooses_which_x_antibody_pays_the_prevent() {
        let reg = Registry::new(vec![
            &CARD, &GREY_TOP, &XAB_OPT, &XAB_ALIAS, &DELETER, &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(
            1,
            &["T-FILL", "T-XABO", "T-XABA", "BT11-062", "T-GTOP"],
        ));
        g.players[1].battle.push(inst(20, &["T-GTOP"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    candidates = options.clone();
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND [X Antibody]
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["T-XABO".to_string(), "T-XABA".to_string()],
            "both [X Antibody] digivolution cards were offered"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck,
            vec!["T-XABA".to_string()],
            "the [X Antibody] the player chose went to the deck bottom"
        );
        let mon = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            mon.stack().contains(&"T-XABO".to_string()),
            "the [X Antibody] the player did NOT choose stayed under it"
        );
    }
}
