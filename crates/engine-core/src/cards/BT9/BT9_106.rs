//! BT9-106 DeathXDigivolution!（デクスリューション！！） — Purple Option, play cost 0, traits: [X Antibody] (a TRAIT, not an
//! attribute: `world.digimoncard.com/images/cardlist/card/BT9-106.png` has no Form/Attribute/
//! Digi-Type strip and prints [X Antibody] on the trait line under the name).
//! Effect: While you have a Digimon with [X Antibody] in its traits in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] You may digivolve 1 of your Digimon into a Digimon card with [Dex] or [DeathX] in
//!         its name from your trash for its memory cost.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! Whole-card ownership. Boxes:

use crate::card_query::catalog::bt9_106 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_106::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt9_106::SOURCE_PICK;
use crate::decision::prompt::catalog::bt9_106::TARGET_PICK;

/// "a Digimon with [X Antibody] in its traits" — the §A7 trait STRING `"X-Antibody"` (HYPHEN).
fn x_antibody(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt9_106::TRAIT_EXACT_1.matches(&d)
}

/// "a Digimon card with [Dex] or [DeathX] in its name" — NAME-contains, alias-aware (§2-3-1-3).
fn dex_or_deathx_named(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d)
}

/// `color_waiver`: while you have an [X-Antibody]-trait field Digimon, the purple requirement is waived.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| x_antibody(d))
}

/// The trash slots `source` may digivolve into (Q1913: the requirements HOLD).
fn eligible_trash_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt9_106::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| dex_or_deathx_named(d),
    )
}

fn main_deathx_digivolution(ctx: &ActivationCtx) -> RunResult {
    let _p = ctx.controller;
    // Only sources some trash [Dex]/[DeathX] card can actually digivolve from.
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| !eligible_trash_slots(ctx, s.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let compatible: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                eligible_trash_slots(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((trash_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Trash,
            &compatible,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: source,
            trash_index,
            payment: Payment::PrintedCost { discount: 0 }, // "for its memory cost"
            requirements: crate::effect_evolution::catalog::bt9_106::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-106",
    name: "デクスリューション！！",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(0),
    // [X Antibody] is a TRAIT here, not an attribute — the printed card has no
    // Form/Attribute/Digi-Type strip and puts it on the trait line under the name. Nothing on this
    // card reads the field; what reads it is every "1 CARD with [X Antibody] in its traits" search
    // in the pool (BT9-104's place-under and security add), for which a trashed or revealed copy of
    // this Option is a legal target.
    traits: &[crate::TypeTrait::X_ANTIBODY],
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may digivolve 1 of your Digimon into a Digimon card with [Dex] or [DeathX] in its name from your trash for its memory cost.",
                "【メイン】自分のデジモン1体を、トラッシュの名称に「デクス」を含むデジモンカード1枚にコストを支払って進化させる。",
                "【主要】我方1隻數碼寶貝，可耗費進化消耗值進化成廢卡區中1張名稱包含「死X(死亡)」的數碼寶貝卡。",
                "【主要】支付费用将我方1只数码宝贝进化成废弃区中1张名称中包含“死X”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_deathx_digivolution(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [DexDorugamon]-ish base — a purple Lv.4 source AND the [X-Antibody] waiver carrier.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY], // also the colour-waiver carrier
        ..CardDef::EMPTY
    };
    // A trash [DeathX]-name Lv.5 card whose line is "[Digivolve] from Lv.4 purple cost 3" — accepts SRC.
    static DEATHX5: CardDef = CardDef {
        number: "T-DX5",
        name: "デクスドルゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A trash Digimon WITHOUT [Dex]/[DeathX] in its name — NOT a target.
    static PLAIN5: CardDef = CardDef {
        number: "T-PLN5",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: digivolve a purple Lv.4 source into a trash [DeathX]-named Lv.5 card for its line cost (3).
    #[test]
    fn main_digivolves_into_deathx_from_trash() {
        let reg = Registry::new(vec![&CARD, &SRC, &DEATHX5, &PLAIN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-SRC")); // purple Lv.4 source (+ waiver carrier)
        g.players[0].hand = vec!["BT9-106".into()];
        g.players[0].trash = vec!["T-PLN5".into(), "T-DX5".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3]; // §8-1-3 bonus-draw filler
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the digivolve
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseGrouped {
                    options,
                    locations,
                    zones,
                    ..
                } => {
                    assert!(
                        options
                            .iter()
                            .zip(&zones)
                            .filter(|(_, zone)| **zone == CardZone::Trash)
                            .all(|(card, _)| card == "T-DX5"),
                        "only DeathX is an evolution target"
                    );
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .unwrap();
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    // only the [DeathX]-named card is offered (PLAIN5 is excluded).
                    assert!(
                        options.iter().all(|o| o.as_str() == "T-DX5"),
                        "only the [DeathX]-named trash card is a target"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let d1 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            d1.stack_top().map(String::as_str),
            Some("T-DX5"),
            "the source digivolved into the [DeathX]-named card from the trash"
        );
        // cost paid: 8 start − 3 (line cost) = +5 on p0's side (then +1 bonus draw, no memory effect).
        assert_eq!(
            c.memory, 5,
            "paid the printed digivolution cost (3), not free"
        );
    }

    // Q1913: the requirements HOLD. A [DeathX]-named trash card whose only line wants a GREEN Lv.4
    // refuses the purple Lv.4 source, so no pair exists and the gate is never offered.
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        static DEATHX5_GREEN_LINE: CardDef = CardDef {
            number: "T-DX5G",
            name: "デクスドルグレモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(4),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &DEATHX5_GREEN_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-SRC"));
        g.players[0].hand = vec!["BT9-106".into()];
        g.players[0].trash = vec!["T-DX5G".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(!saw_gate, "no eligible pair → the gate is never offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-SRC".to_string()]),
            "the stack is unchanged"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DX5G"),
            "the card stayed in the trash"
        );
        assert_eq!(c.memory, 8, "nothing was paid");
    }

    // [Main]: declining the "you may" gate does nothing.
    #[test]
    fn main_decline_does_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC, &DEATHX5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-SRC"));
        g.players[0].hand = vec!["BT9-106".into()];
        g.players[0].trash = vec!["T-DX5".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let d1 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            d1.stack_top().map(String::as_str),
            Some("T-SRC"),
            "no digivolve (declined)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DX5"),
            "the [DeathX] card stayed in trash"
        );
    }

    // color_waiver: an [X-Antibody]-trait Digimon waives the purple requirement (no purple card needed
    // beyond the waiver carrier — here SRC is itself purple, so use a separate test for legality only).
    #[test]
    fn color_waiver_present_with_x_antibody() {
        use crate::legal_actions;
        // A WHITE [X-Antibody] Digimon (no purple anywhere) → waiver must enable the purple Option.
        static WHITE_X: CardDef = CardDef {
            number: "T-WX",
            name: "WhiteXmon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::X_ANTIBODY],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &WHITE_X]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-WX")); // [X-Antibody], no purple
        g.players[0].hand = vec!["BT9-106".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "an [X-Antibody] Digimon waives the purple colour requirement"
        );
    }

    // [Security]: adds this card to its owner's hand.
    #[test]
    fn security_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-SRC")); // p1 attacker
        g.players[0].security = vec!["BT9-106".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT9-106"),
            "[Security] added itself to hand"
        );
    }

    // Nothing on this card reads its own `traits`; what reads it is the rest of the pool. BT9-104's
    // last clause searches the trash for "1 CARD with [X Antibody] in its traits" — card, not
    // Digimon — so a trashed copy of this Option is a legal target for it. Load-bearing: empty this
    // card's `traits` and BT9-104 finds no candidate, offers no pick, and places nothing.
    #[test]
    fn a_trashed_copy_is_findable_by_another_cards_x_antibody_trait_search() {
        let searcher = crate::cards::card("BT9-104").expect("BT9-104 is a registered card");
        let reg = Registry::new(vec![&CARD, searcher, &SRC, &PLAIN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-104".into()];
        g.players[0].battle.push(inst(1, "T-SRC")); // [X-Antibody] source + place-under host
        g.players[0].trash = vec!["BT9-106".into()]; // this card, waiting to be found
        g.players[0].deck = vec!["T-PLN5".into(); 5]; // nothing [X Antibody] to reveal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    match options.iter().position(|c| c == "BT9-106") {
                        Some(idx) => {
                            offered = true;
                            e.answer_choice(Answer::Indices(vec![idx]))
                        }
                        None => e.answer_choice(Answer::Indices(vec![])),
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            offered,
            "the trashed copy must be an [X Antibody] candidate"
        );
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host still on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT9-106"),
            "this card became the bottom digivolution card"
        );
    }
}
