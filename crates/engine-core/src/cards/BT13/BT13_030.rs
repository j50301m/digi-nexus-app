//! BT13-030 UlforceVeedramon（アルフォースブイドラモン） — Digimon / Blue / Lv.6 / DP 11000 / play 11 / digivolve Blue 3 from Lv.5
//! Traits: Holy Warrior / Royal Knight · Form Mega · Attribute Vaccine
//! [Effect]
//!   [On Play][When Digivolving] For each of your Digimon with the [Royal Knight] trait and each of
//!     your blue Tamers, trash the top 2 digivolution cards of 1 of your opponent's Digimon.
//!   [Your Turn][Once Per Turn] When you play a Digimon with the [Royal Knight] trait or a blue
//!     Tamer, return 1 of your opponent's Digimon with no digivolution cards to the hand.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2281 — this effect targets only 1 opponent Digimon (all the trashing lands on ONE
//!   Digimon, count = #RK Digimon + #blue Tamers, so trash top 2·count). Q2282 — the [Your Turn]
//!   box DOES activate when UlforceVeedramon itself is played (it has the [Royal Knight] trait).
//!   Q2283 — the two boxes trigger simultaneously when played; the player chooses the order.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_030::RETURN_PICK;
use crate::decision::prompt::catalog::bt13_030::TRASH_PICK;

/// Count your [Royal Knight]-trait Digimon + your blue Tamers (the trash multiplier).
fn rk_and_blue_tamer_count(ctx: &Ctx) -> usize {
    let me = ctx.controller;
    ctx.game
        .battle(me)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                (d.is_digimon() && crate::card_query::catalog::bt13_030::TRAIT_EXACT_1.matches(&d))
                    || (d.is_tamer()
                        && ctx
                            .game
                            .effective_colors(ctx.registry, &inst.iid())
                            .contains(&Color::Blue))
            })
        })
        .count()
}

fn on_play_trash_top(ctx: &Ctx) -> RunResult {
    let count = rk_and_blue_tamer_count(ctx);
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Q2281: ALL the trashing lands on ONE opponent Digimon → trash top (2 × count).
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let n = (2 * count).min(u8::MAX as usize) as u8;
    Ok(Outcome::Sequence(vec![Op::TrashTopDigivolution {
        iid,
        count: n,
    }]))
}

fn return_naked_opp(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

/// [Your Turn][Once Per Turn] when YOU play a [Royal Knight]-trait DIGIMON → return a naked opp.
/// (Q2282: fires when UlforceVeedramon itself — an RK Digimon — is played.)
fn on_rk_digimon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "When YOU play …"
        }
        let is_rk = common::top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
            d.is_digimon() && crate::card_query::catalog::bt13_030::TRAIT_EXACT_1.matches(&d)
        });
        if !is_rk {
            return false;
        }
        true
    })
}

/// [Your Turn][Once Per Turn] when YOU play a BLUE TAMER → return a naked opp. `Event::AnyPlayed`
/// is Digimon-gated, so the Tamer branch listens on `When::WhenTamerPlayed`.
fn on_blue_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        let is_blue_tamer = common::top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.is_tamer())
            && ctx
                .game
                .effective_colors(ctx.registry, iid)
                .contains(&Color::Blue);
        if !is_blue_tamer {
            return false;
        }
        true
    })
}

static REACTION: EffectBox = EffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: Some(EffectCondition::AtTrigger(|ctx| {
        on_rk_digimon_played_trigger(ctx) || on_blue_tamer_played_trigger(ctx)
    })),
    run: |ctx| return_naked_opp(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-030",
    name: "アルフォースブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] For each of your Digimon with the [Royal Knight] trait and each of your blue Tamers, trash the top 2 digivolution cards of 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体の進化元を、特徴に「ロイヤルナイツ」を持つ自分のデジモンか青の自分のテイマー1体ごとに、上から2枚破棄する。",
                "【登場時】【進化時】我方每有1隻擁有「皇家騎士」特徵的數碼寶貝或藍色馴獸師，從最上面廢除對方1隻數碼寶貝的進化元卡2張。",
                "【登场时】【进化时】我方场上每存在1只拥有“皇家骑士”特征的数码宝贝或1张蓝色驯兽师，丢弃对方1只数码宝贝最上方的2张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a Digimon with the [Royal Knight] trait or a blue Tamer, return 1 of your opponent's Digimon with no digivolution cards to the hand.",
                "【自分のターン】[ターンに1回]特徴に「ロイヤルナイツ」を持つ自分のデジモンか青の自分のテイマーが登場したとき、進化元を持たない相手のデジモン1体を手札に戻す。",
                "【我方回合】［每回合1次］我方擁有「皇家騎士」特徵的數碼寶貝或我方藍色馴獸師登場時，將對方1隻未持有進化元的數碼寶貝放回手牌。",
                "【我方的回合】[每回合1次]当我方拥有“皇家骑士”特征的数码宝贝或蓝色驯兽师登场时，将对方1只没有进化源的数码宝贝放回到其手牌中。",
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
                run: |ctx| on_play_trash_top(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_trash_top(ctx),
            },
        ),
        REACTION.at(When::WhenPlayed),
        REACTION.at(When::WhenTamerPlayed),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RK_DIGI: CardDef = CardDef {
        number: "T-RK",
        name: "マグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [When Digivolving]: count = 1 (UlforceVeedramon is itself RK) → trash top 2 of 1 opp Digimon.
    #[test]
    fn digivolving_trashes_top_two_per_rk() {
        let reg = Registry::new(vec![&CARD, &BASE5, &OPP, &UNDER]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-030".into()];
        g.players[0].battle.push(inst(1, &["T-B5"])); // a Lv.5 blue source
        g.players[0].deck = vec!["T-B5".into(); 3];
        // opp Digimon with 3 under-cards (so top 2 can be trashed).
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "T-UND", "T-UND", "T-OPP"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // UlforceVeedramon is RK → count 1 → trash top 2 digivolution cards. The opp stack was
        // [UND, UND, UND, OPP] → trashing the top 2 digivolution cards (positions just under OPP)
        // leaves [UND, OPP].
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-UND".to_string(), "T-OPP".to_string()],
            "top 2 dv-cards trashed"
        );
    }

    // [When Digivolving]: with an extra RK Digimon + a blue Tamer → count 3 → trash top 6.
    #[test]
    fn digivolving_trash_scales_with_rk_and_blue_tamers() {
        let reg = Registry::new(vec![&CARD, &BASE5, &RK_DIGI, &BLUE_TAMER, &OPP, &UNDER]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-030".into()];
        g.players[0].battle.push(inst(1, &["T-B5"])); // source (→ UlforceVeedramon, RK)
        g.players[0].battle.push(inst(2, &["T-RK"])); // an RK Digimon
        g.players[0].battle.push(inst(3, &["T-BT"])); // a blue Tamer
        g.players[0].deck = vec!["T-B5".into(); 3];
        // opp with 6 under-cards so the top 6 are trashable.
        g.players[1].battle.push(inst(
            10,
            &[
                "T-UND", "T-UND", "T-UND", "T-UND", "T-UND", "T-UND", "T-OPP",
            ],
        ));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // count = 3 (Ulforce RK + RK Digimon + blue Tamer) → trash top 6 → only OPP (+ 1 UND? no:
        // 6 under-cards all trashed) leaves [OPP].
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-OPP".to_string()],
            "count 3 → top 6 dv-cards trashed"
        );
    }

    // [Your Turn][OPT]: playing an RK Digimon returns an opp Digimon with no digivolution cards.
    #[test]
    fn playing_rk_returns_naked_opp() {
        let reg = Registry::new(vec![&CARD, &RK_DIGI, &OPP, &UNDER]);
        let mut g = game();
        // UlforceVeedramon already in play (its [Your Turn] reactor is live only while it is the
        // TOP of its stack — so it sits on top of an under-card, not buried beneath one).
        g.players[0].battle.push(inst(1, &["T-UND", "BT13-030"]));
        g.players[0].hand = vec!["T-RK".into()]; // a cost-0 RK Digimon to play
        // opp Digimon with NO digivolution cards (returnable) + one WITH (not).
        g.players[1].battle.push(inst(10, &["T-OPP"])); // no dv-cards → returnable
        g.players[1].battle.push(inst(11, &["T-UND", "T-OPP"])); // has a dv-card → not
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the naked opp is returnable"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "naked opp returned to hand"
        );
    }

    // [On Play] (box #0, not [When Digivolving]'s #1): played from hand, count = 1 (itself is
    // RK) → trash top 2 of the sole opponent.
    #[test]
    fn on_play_trashes_top_two_per_rk() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-030".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "T-UND", "T-UND", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Number(2), Answer::Iids(vec![10])],
        );
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-UND".to_string(), "T-OPP".to_string()],
            "top 2 dv-cards trashed"
        );
    }

    // [Your Turn][Once Per Turn] via the BLUE TAMER half (box #3, not the RK-Digimon half's #2):
    // playing a blue Tamer while UlforceVeedramon is on top also returns a naked opp.
    #[test]
    fn playing_blue_tamer_returns_naked_opp() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &OPP, &UNDER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-UND", "BT13-030"]));
        g.players[0].hand = vec!["T-BT".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // no dv-cards → returnable
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "naked opp returned to hand"
        );
    }

    #[test]
    fn royal_knight_return_is_mandatory() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &OPP, &UNDER]);
            let mut g = game();
            g.players[0].battle.push(inst(1, &["T-UND", "BT13-030"]));
            g.players[0].hand = vec!["T-BT".into()];
            g.players[1].battle.push(inst(10, &["T-OPP"]));
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            assert_eq!(
                e.act(Action::PlayFromHand {
                    player: seat,
                    idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChooseDigimon { .. })
            ));
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .all(|i| i.iid != 10)
            );
            assert!(
                e.committed().players[1 - seat]
                    .hand
                    .iter()
                    .any(|c| c.number() == "T-OPP")
            );
        }
    }
}
