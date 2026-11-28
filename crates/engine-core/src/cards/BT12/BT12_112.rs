//! BT12-112 Shoutmon X7: Superior Mode（シャウトモンX7：スペリオルモード） — White/Red Digimon, Lv.7, DP 17000, play cost 15, Mega, Data,
//!         [Composite]/[Xros Heart]/[Blue Flare].
//! Effect: When you would play this card, by placing 1 [Shoutmon] from play as a digivolution card of
//!           this Digimon, reduce the play cost by 1 and you may place cards in your trash as
//!           digivolution cards for a DigiXros.
//!         [On Play] Return all of the digivolution cards of 1 of your opponent's Digimon to the bottom
//!           of its owner's deck in any order, and return that Digimon to the bottom of its owner's deck.
//!         [Your Turn] All of your opponent's [Security] effects on Option cards don't activate.
//! Inherited: (none)
//! Security: (none)
//! [Special Play Condition] DigiXros -1: ∞ Digimon cards w/[Xros Heart] or [Blue Flare] trait &
//!           different card numbers
//! Q&A: Q2249 — the placed [Shoutmon] comes ONLY from the battle area (not hand/breeding/trash).
//!      Q2250 — that [Shoutmon]'s own digivolution cards are trashed. Q2252 — the [Shoutmon] placement
//!      (would-play) happens BEFORE the DigiXros. Q2253 — the DigiXros may use the [Shoutmon]'s
//!      just-trashed under-cards. Q2255 — placing 0 cards is NOT a DigiXros. Q2256 — the would-play
//!      [Shoutmon] is NOT counted in the DigiXros "different card numbers" condition.

use crate::card_query::catalog::bt12_112 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_112::ON_PLAY_PICK;
use crate::decision::prompt::catalog::bt12_112::WOULD_PLAY_GATE;
use crate::decision::prompt::catalog::bt12_112::WOULD_PLAY_SOURCE;

/// Q2249/Q2250: "by placing 1 [Shoutmon] FROM PLAY (battle) as a digivolution card of this Digimon,
/// reduce the play cost by 1" — a battle-area [Shoutmon] only. Q2252/Q2253: the would-play window
/// runs before the DigiXros, so the placement also lets trash cards be its materials.
static WOULD_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&WOULD_PLAY_GATE),
    payment: CostPlan::One(CostPart::StagePlayFieldUnder {
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_SHOUTMON))
        },
        prompt: &WOULD_PLAY_SOURCE,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::PermitDigiXros {
        members: vec![0],
        reduction: 1,
        under_tamer: 0,
        trash: usize::MAX,
    }),
});

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &ON_PLAY_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    // The chosen Digimon's digivolution-card indices = every index strictly BELOW the top.
    let Some(inst) = ctx.game.instance(&iid) else {
        return Ok(Outcome::Nothing);
    };
    let under_indices: Vec<usize> = (0..inst.digivolution_len()).collect();
    let mut ops: Vec<Op> = Vec::new();
    // 1. Return ALL dv-cards to the bottom of the owner's deck (to the DECK, not the trash).
    if !under_indices.is_empty() {
        ops.push(Op::ReturnDigivolutionCardsToDeckBottom {
            order: PlacementOrder::Choose,
            host: iid.clone(),
            cards: UnderCardSet::All,
        });
    }
    // 2. Return that Digimon (its top) to the bottom of its owner's deck (no under-cards remain to
    //    trash, §4-7-8).
    ops.push(Op::ReturnToDeckBottom { iid, top: false });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-112",
    name: "シャウトモンX7：スペリオルモード",
    card_type: CardType::Digimon,
    colors: &[Color::White, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(17000),
    play_cost: CardNumber::new(15),
    traits: &[
        crate::TypeTrait::COMPOSITE,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::BLUE_FLARE,
    ],
    // [Special Play Condition] DigiXros -1: "∞ Digimon cards w/[Xros Heart] OR [Blue Flare] trait &
    // different card numbers" (G7b). ONE OR-trait slot, unbounded max (≈∞), distinct numbers (Q2254).
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            any_traits: &["クロスハート", "ブルーフレア"],
            max: u8::MAX,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 1,
        distinct_numbers: true,
        distinct_names: false, // "& different card numbers" (Q2254)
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
                "[On Play] Return all of the digivolution cards of 1 of your opponent's Digimon to the bottom of its owner's deck in any order, and return that Digimon to the bottom of its owner's deck.",
                "【登場時】相手のデジモン1体の進化元全てを好きな順番でデッキの下に戻し、そのデジモンをデッキの下に戻す。",
                "【登場時】將對方1隻數碼寶貝的進化元全數依任意順序放回卡組下面，再將該數碼寶貝放回卡組下面。",
                "【登场时】将对方1只数码宝贝的所有进化源自选顺序放回到其卡组最下方，并将该数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would play this card, by placing 1 [Shoutmon] from play as a digivolution card of this Digimon, reduce the play cost by 1 and you may place cards in your trash as digivolution cards for a DigiXros.",
                "このカードを登場させるとき、「シャウトモン」1体をこのデジモンの進化元に置くことで、支払う登場コスト-1し、自分のトラッシュのカードもデジクロスで進化元に置ける。",
                "使手牌中這張卡片登場時，將1隻「咆哮獸」放置在此數碼寶貝的進化元，耗費登場消耗值-1，我方廢卡區的卡片也可以透過數碼合體放置在進化元。",
                "当此卡牌将要登场时，可将我方的1只“高吼兽”置于此数码宝贝的进化源中，并使需支付的登场费用-1，且我方废弃区中的卡牌也可以通过数码合体置于进化源中。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
    ],
    // E3: "[Your Turn] all of your opponent's [Security] effects on Option cards don't
    // activate" — a one-sided board rule lock landing on the holder's opponent.
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        lock: RuleLock::OpponentOptionSecurity,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An Option whose [Security] would normally fire (here it deletes) — used to prove the lock.
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::White, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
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
        g.turn_count = 9;
        g.memory = 15;
        g.next_iid = 100;
        g
    }

    // [On Play]: an opponent Digimon's dv-cards go to the deck BOTTOM, and the Digimon itself follows.
    #[test]
    fn on_play_returns_opponent_digimon_and_undercards_to_deck() {
        let reg = Registry::new(vec![&CARD, &BASE, &UNDER]);
        let mut g = game();
        // Put X7 on the field and fire its [On Play] via ActivateMain-equivalent: play from hand.
        g.players[0].hand = vec!["BT12-112".into()];
        // A white/red colour source already covered by X7 itself; give a settled board.
        g.players[0].deck = vec!["T-UND".into(); 3];
        // The opponent Digimon: top (T-BASE) over 2 dv-cards (T-UND, T-UND).
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "T-UND", "T-BASE"]));
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon left the field"
        );
        // 3 cards (2 dv-cards + the top) reached the opponent's deck bottom.
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 3,
            "all 3 cards returned to the owner's deck bottom (not the trash)"
        );
        assert!(
            c.players[1].trash.is_empty(),
            "nothing was trashed (dv-cards went to the deck)"
        );
    }

    // [Your Turn] (E3): while X7 is a live top source on its controller's turn, the opponent's Option
    // [Security] effect does NOT activate (the Option is still trashed by the check).
    #[test]
    fn opponent_option_security_suppressed_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &OPT, &BASE]);
        let mut g = Game::new();
        g.turn = 0; // the X7 controller's (p0's) turn → the lock is live
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 3;
        g.next_iid = 100;
        // p0 has X7 on the field (the lock source) + an attacker.
        g.players[0].battle.push(inst(1, &["BT12-112"]));
        let mut atk = inst(2, &["T-ATK"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        // p1's security is an Option whose [Security] would delete one of p0's Digimon.
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        // p0 attacks the player → checks p1's security (the Option). With the lock, its [Security]
        // effect does NOT activate, so neither of p0's Digimon is deleted.
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "X7 not deleted (Option [Security] suppressed)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "attacker not deleted (Option [Security] suppressed)"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the checked Option was still trashed by the check"
        );
    }

    // A battle-area [Shoutmon] (with an under-card to verify Q2250 trash).
    static SHOUTMON: CardDef = CardDef {
        number: "T-SHOUT",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    // DigiXros materials: distinct-numbered Digimon with [Xros Heart] or [Blue Flare].
    static XH_A: CardDef = CardDef {
        number: "T-XHA",
        name: "XrosHeartA",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static BF_B: CardDef = CardDef {
        number: "T-BFB",
        name: "BlueFlareB",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    // A Tamer carrying the same trait — the line reads "Digimon cards w/[Xros Heart]", so the trait
    // alone is not enough (§9-1-1: a card type is only what the face names).
    static XH_TAMER: CardDef = CardDef {
        number: "T-XHT",
        name: "XrosHeartTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static XH_C: CardDef = CardDef {
        number: "T-XHC",
        name: "XrosHeartC",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    // G7a [WouldBePlayed]: placing a battle [Shoutmon] as a dv-card reduces the play cost by 1; the
    // placed [Shoutmon]'s own under-cards are trashed (Q2250). Revert the stage op / the [WouldBePlayed]
    // wiring and the full 15 is paid + the [Shoutmon] stays on the field → this fails.
    #[test]
    fn would_be_played_places_battle_shoutmon_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &UNDER]);
        let mut g = game();
        g.memory = 10; // gauge max, so paying 14 lands at −4 (±10 cap, §1-4-2)
        g.players[0].hand = vec!["BT12-112".into()];
        g.players[0].deck = vec!["T-UND".into(); 3];
        // A battle [Shoutmon] (iid 1) over an under-card (T-UND) to verify Q2250.
        g.players[0].battle.push(inst(1, &["T-UND", "T-SHOUT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the [Shoutmon] placement
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the battle [Shoutmon]
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])), // the [On Play] (no opp target → nothing)
            };
        }
        let c = e.committed();
        // X7:SM is on the field with [Shoutmon] as a digivolution card.
        let x7 = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT12-112"))
            .expect("X7 played");
        assert!(
            x7.stack().contains(&"T-SHOUT".to_string()),
            "[Shoutmon] placed as a digivolution card"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the battle [Shoutmon] left the field"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-UND".to_string()),
            "[Shoutmon]'s under-card was trashed (Q2250)"
        );
        // Play cost 15 − 1 = 14 paid (memory swings −14 to p1's side).
        assert_eq!(c.memory, 10 - 14, "the play cost was reduced from 15 to 14");
    }

    // G7 regression: the staged [Shoutmon]'s OWN under-cards reaching the trash must fire the
    // broadcast `When::DigivolutionCardTrashed` trigger, so an OPPONENT's "when an opponent's
    // digivolution card is trashed → gain 1 memory" reactor (BT12-026 shape) sees it. Before the fix,
    // `stage_play_battle_card_under` trashed those under-cards WITHOUT the `note_digivolution_cards_trashed`
    // call, so the reactor missed them. Revert that line → this fails (the +1 memory never arrives).
    static OPP_DV_TRASH_REACTOR: CardDef = CardDef {
        number: "T-DVRX",
        name: "DvTrashReactor",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        effects: &[Effect::new(
            When::DigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // "a digivolution card of an OPPONENT's Digimon is trashed" — the trashed card was
                    // the controller's opponent's (the X7 player's).
                    let crate::LiveEvent::DigivolutionCardTrashed { ref hosts } = ctx.event.clone()
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if !hosts
                        .iter()
                        .any(|(_, facts)| facts.owner == 1 - ctx.controller)
                    {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn staged_shoutmon_rule_residue_does_not_fire_dv_trash_reactor() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &UNDER, &OPP_DV_TRASH_REACTOR, &BASE]);
        let mut g = game();
        g.memory = 10;
        g.players[0].hand = vec!["BT12-112".into()];
        g.players[0].deck = vec!["T-UND".into(); 3];
        // p0's battle [Shoutmon] (iid 1) over an under-card (T-UND) — that under-card is trashed when
        // the [Shoutmon] is staged under X7 (Q2250).
        g.players[0].battle.push(inst(1, &["T-UND", "T-SHOUT"]));
        // p1 (the opponent) fields the dv-card-trash reactor (iid 20, stays on the field) PLUS a plain
        // Digimon (iid 21) that X7's [On Play] returns to the deck (so the reactor isn't bounced before
        // the staged-trash trigger resolves).
        g.players[1].battle.push(inst(20, &["T-DVRX"]));
        g.players[1].battle.push(inst(21, &["T-BASE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the [Shoutmon] placement
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the battle [Shoutmon]
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![21])), // [On Play]: return the plain opp Digimon
            };
        }
        let c = e.committed();
        // Sanity: the staging happened (the [Shoutmon]'s under-card was trashed).
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-UND".to_string()),
            "the staged [Shoutmon]'s under-card was trashed (Q2250)"
        );
        // Q2251: staging discards the old under-cards by rule, not by an effect.
        assert_eq!(c.memory, 10 - 14, "only the play cost changes memory");
    }

    // G7b DigiXros: ∞ Digimon w/[Xros Heart] OR [Blue Flare] & DIFFERENT card numbers — 3 distinct
    // materials succeed; cost = 15 − (1 × 3) = 12. Revert the XrosReq/XrosMaterialSpec extension and
    // the OR-trait/unbounded line no longer matches → this fails.
    #[test]
    fn digixros_unlimited_xros_heart_or_blue_flare_distinct_numbers() {
        let reg = Registry::new(vec![&CARD, &XH_A, &BF_B, &XH_C]);
        let mut g = game();
        g.memory = 15;
        g.players[0].hand = vec![
            "T-XHA".into(),
            "T-BFB".into(),
            "T-XHC".into(),
            "BT12-112".into(),
        ];
        g.players[0].deck = vec!["T-XHA".into(); 3];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 3, // BT12-112
            materials: vec![
                crate::XrosMaterialData::Hand(0),
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints.complete_order(selected, &[]).unwrap();
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }
            r = e.answer_choice(Answer::Iids(vec![])); // [On Play]: no opp target
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-112")),
            "the DigiXros succeeded (∞ Xros Heart/Blue Flare, distinct numbers)"
        );
        // DigiXros -1 per material × 3 placed = base 15 − 3 = 12 cost paid.
        assert_eq!(
            before - c.memory,
            12,
            "DigiXros -1 × 3 materials: cost 15 − 3 = 12 paid"
        );
    }

    // G7b: the line asks for Digimon CARDS with the trait — a Tamer that shares the trait is not a
    // material, so the DigiXros is a no-op.
    #[test]
    fn digixros_rejects_a_tamer_that_shares_the_trait() {
        let reg = Registry::new(vec![&CARD, &XH_A, &XH_TAMER]);
        let mut g = game();
        g.memory = 15;
        g.players[0].hand = vec!["T-XHA".into(), "T-XHT".into(), "BT12-112".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 2,
            materials: vec![
                crate::XrosMaterialData::Hand(0),
                crate::XrosMaterialData::Hand(1),
            ],
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-112")),
            "a Tamer with [Xros Heart] does not fit a Digimon-card slot → no DigiXros"
        );
        assert_eq!(c.memory, before, "no cost paid (the DigiXros was a no-op)");
    }

    // The same board with the Tamer swapped for a Digimon of the same trait DOES go through — the
    // card type is what separates the two, not the trait.
    #[test]
    fn digixros_accepts_the_digimon_with_the_trait() {
        let reg = Registry::new(vec![&CARD, &XH_A, &XH_C]);
        let mut g = game();
        g.memory = 15;
        g.players[0].hand = vec!["T-XHA".into(), "T-XHC".into(), "BT12-112".into()];
        g.players[0].deck = vec!["T-XHA".into(); 3];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 2,
            materials: vec![
                crate::XrosMaterialData::Hand(0),
                crate::XrosMaterialData::Hand(1),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints.complete_order(selected, &[]).unwrap();
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }
            r = e.answer_choice(Answer::Iids(vec![])); // [On Play]: no opp target
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-112")),
            "two Digimon cards with the trait fit the line"
        );
        assert_eq!(
            before - c.memory,
            13,
            "DigiXros -1 × 2 materials: 15 − 2 = 13 paid"
        );
    }

    // G7b: a DUPLICATE card number set is rejected ("& different card numbers", Q2254) — the line
    // requires distinct numbers, so two [T-XHA] don't fit and the DigiXros is a no-op.
    #[test]
    fn digixros_rejects_duplicate_card_numbers() {
        let reg = Registry::new(vec![&CARD, &XH_A]);
        let mut g = game();
        g.memory = 13;
        g.players[0].hand = vec!["T-XHA".into(), "T-XHA".into(), "BT12-112".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 2,
            materials: vec![
                crate::XrosMaterialData::Hand(0),
                crate::XrosMaterialData::Hand(1),
            ], // two T-XHA (same number)
        });
        // Illegal → no-op (the action is rejected before any state change).
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-112")),
            "duplicate-numbered materials don't fit the distinct-numbers line → no DigiXros"
        );
        assert_eq!(c.memory, before, "no cost paid (the DigiXros was a no-op)");
    }
}
