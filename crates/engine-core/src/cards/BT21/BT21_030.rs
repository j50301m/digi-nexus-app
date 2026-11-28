//! BT21-030 Shoutmon X7: Superior Mode（シャウトモンX7：スペリオルモード） — Digimon / Red·Yellow / Lv.7 / DP 17000 / play 15 / Mega /
//!   Data / [Composite]·[Xros Heart]·[Blue Flare]·[Hero].
//! Digivolve: (no base colour line) — [Special Digivolution Condition] [Digivolve] Lv.6 w/[Hero] trait:
//!   Cost 5.
//! [Effect]
//!   When this card would be played, by placing 1 of your [Shoutmon] under it, reduce the play cost by 1
//!     and cards in your trash can also be placed for DigiXros.
//!   [On Play] [When Digivolving] Trash the top 10 stacked cards of 1 of your opponent's Digimon.
//!   [When Attacking] [Once Per Turn] You may return 1 of your opponent's Digimon with no digivolution
//!     cards to the bottom of the deck.
//! [Inherited] (none)
//! [Security] (none)
//! [Special Play Condition] DigiXros -1: ∞ Digimon cards w/[Xros Heart] or [Blue Flare] trait &
//!   different card numbers
//! Q&A: Q4540 — "trash the top 10 stacked cards" peels the active top until ONLY 1 card remains (never
//!   the last); compute n = min(10, stack_len − 1). Q4541/4542 — if the Digimon becomes DP-less / an
//!   Option after the peels, it is trashed at the §17 RULE CHECK (not "from the battle area") — the
//!   pure-run + settle handles that. (Built off the BT12-112 Shoutmon X7: Superior Mode template.)

use crate::card_query::catalog::bt21_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_030::RETURN_GATE;
use crate::decision::prompt::catalog::bt21_030::RETURN_PICK;
use crate::decision::prompt::catalog::bt21_030::TRASH_PICK;
use crate::decision::prompt::catalog::bt21_030::WOULD_PLAY_GATE;
use crate::decision::prompt::catalog::bt21_030::WOULD_PLAY_SOURCE;

/// `When::WouldBePlayed` (BT12-112 idiom): place 1 battle-area [Shoutmon] under this → reduce cost by 1.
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

/// `[On Play]`/`[When Digivolving]`: trash the top 10 stacked cards of 1 chosen opponent Digimon
/// (Q4540: stop at 1 remaining → n = min(10, stack_len − 1)).
fn trash_top_ten(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&target) else {
        return Ok(Outcome::Nothing);
    };
    // "top 10 stacked cards" peeled until 1 card remains (Q4540).
    let n = 10usize.min(inst.digivolution_len());
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::TrashTopOfStack { iid: target };
        n
    ]))
}

/// `[When Attacking][OPT]`: you may return 1 opponent Digimon with no digivolution cards to the deck
/// bottom.
fn when_attacking_bounce(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-030",
    name: "シャウトモンX7：スペリオルモード",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(17000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // [Special Digivolution Condition] [Digivolve] Lv.6 w/[Hero] trait: Cost 5.
        DigivolveReq {
            level: Some(6),
            cost: 5,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::COMPOSITE,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::BLUE_FLARE,
        crate::TypeTrait::HERO,
    ],
    // [Special Play Condition] DigiXros -1: ∞ [Xros Heart] OR [Blue Flare] & different card numbers.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            any_traits: &["クロスハート", "ブルーフレア"],
            max: u8::MAX,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 1,
        distinct_numbers: true,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash the top 10 stacked cards of 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体に重ねられているカードを上から10枚破棄する。",
                "【登場時】【進化時】從上面廢除10張疊放在對方1隻數碼寶貝的卡片。",
                "【登场时】【进化时】丢弃重叠在对方1只数码宝贝最上方的10张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may return 1 of your opponent's Digimon with no digivolution cards to the bottom of the deck.",
                "【アタック時】[ターンに1回]進化元を持たない相手のデジモン1体をデッキの下に戻せる。",
                "【攻擊時】［每回合1次］可將對方1隻未持有進化元的數碼寶貝放回卡組下面。",
                "【攻击时】[每回合1次]可以将对方1只没有进化源的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by placing 1 of your [Shoutmon] under it, reduce the play cost by 1 and cards in your trash can also be placed for DigiXros.",
                "このカードが登場するとき、自分の「シャウトモン」1体をこのカードの下に置くことで、支払う登場コスト-1し、自分のトラッシュのカードもデジクロスで置ける。",
                "這張卡片登場時，將我方1隻「咆哮獸」放置在這張卡片下面，耗費登場消耗值-1、可將我方廢卡區的卡片放置在數碼合體。",
                "当此卡牌将要登场时，可将我方的1只“高吼兽”置于此卡牌的下方，并使需支付的登场费用-1，且我方废弃区中的卡牌也可以通过数码合体放置。",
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
                run: |ctx| trash_top_ten(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_top_ten(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_bounce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // DigiXros materials with distinct numbers.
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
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

    // [On Play]: trash the top 10 stacked cards of an opponent Digimon — a 4-card stack peels down to 1.
    #[test]
    fn on_play_trashes_top_until_one_remains() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP_TOP]);
        let mut g = game();
        g.players[0].hand = vec!["BT21-030".into()];
        g.players[0].deck = vec!["T-UND".into(); 3];
        // Opponent Digimon: a 4-card stack (3 under + top). Q4540: peel 3, leave 1.
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "T-UND", "T-UND", "T-OT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // no battle [Shoutmon] / decline attack-return
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survives with 1 card");
        assert_eq!(
            opp.stack().len(),
            1,
            "peeled the top until 1 card remained (Q4540)"
        );
        // Q4540 peels the ACTIVE TOP first, so the 3 trashed cards are T-OT + two T-UND (the
        // bottom-most T-UND is the surviving card).
        assert_eq!(
            c.players[1].trash.len(),
            3,
            "3 stacked cards were peeled and trashed"
        );
    }

    // [When Digivolving]: trash the top 10 stacked cards of an opponent Digimon (separate effect slot
    // from [On Play]'s identical body).
    #[test]
    fn when_digivolving_trashes_top_until_one_remains() {
        static SRC_HERO6: CardDef = CardDef {
            number: "T-H6",
            name: "Hero6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            traits: &[crate::TypeTrait::HERO],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC_HERO6, &UNDER, &OPP_TOP]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-H6"], false)); // Lv.6 [Hero] source
        g.players[0].hand = vec!["BT21-030".into()];
        g.players[0].deck = vec!["T-UND".into(); 3];
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "T-UND", "T-UND", "T-OT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survives with 1 card");
        assert_eq!(
            opp.stack().len(),
            1,
            "peeled the top until 1 card remained on digivolve (Q4540)"
        );
    }

    // [When Attacking][OPT]: return an opponent Digimon with no digivolution cards to the deck bottom.
    #[test]
    fn when_attacking_bounces_no_dv_target() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT21-030"], false));
        g.players[1].battle.push(inst(10, &["T-OT"], true)); // suspended, no dv-cards, attackable
        g.players[1].deck = vec!["T-OT".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the no-dv opponent was returned to the deck bottom"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OT"),
            "placed at the deck bottom"
        );
    }

    // WouldBePlayed: placing a battle [Shoutmon] reduces the play cost 15 → 14.
    #[test]
    fn would_be_played_places_shoutmon_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON]);
        let mut g = game();
        g.memory = 10;
        g.players[0].hand = vec!["BT21-030".into()];
        g.players[0].deck = vec!["T-UND".into(); 3];
        g.players[0].battle.push(inst(1, &["T-SHOUT"], false)); // a battle [Shoutmon]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept [Shoutmon] placement
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])), // [On Play]: no opp target
            };
        }
        let c = e.committed();
        let x7 = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT21-030"))
            .expect("X7 played");
        assert!(
            x7.stack().contains(&"T-SHOUT".to_string()),
            "[Shoutmon] placed as a digivolution card"
        );
        assert_eq!(c.memory, 10 - 14, "play cost 15 reduced by 1 → 14 paid");
    }

    // DigiXros -1: 2 distinct [Xros Heart]/[Blue Flare] materials → cost 15 − 2 = 13.
    #[test]
    fn digixros_distinct_xh_bf() {
        let reg = Registry::new(vec![&CARD, &XH_A, &BF_B]);
        let mut g = game();
        g.memory = 15;
        g.players[0].hand = vec!["T-XHA".into(), "T-BFB".into(), "BT21-030".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-030")),
            "the DigiXros succeeded (∞ Xros Heart/Blue Flare, distinct numbers)"
        );
        assert_eq!(
            before - c.memory,
            13,
            "DigiXros -1 × 2 materials: cost 15 − 2 = 13 paid"
        );
    }

    // Regression (§4-19 ＜Overflow＞ double-fire): `Op::TrashTopOfStack` used to call
    // `on_card_leaves_field` itself AND route through `trash_or_remove_stack` — which is the
    // central leave-to-trash choke and calls it again — so peeling an ACE off a stack deducted
    // its Overflow memory twice and emitted two `MemoryChanged` events. Opponent board: BT21-051
    // Puppetmon ACE (＜Overflow (-4)＞) atop 1 under-card → n = min(10, 2−1) = 1 peel. Pay 15 → 0,
    // then Overflow exactly once: 0 → +4 (p0-signed), NOT +8. Both values sit well inside the
    // ±10 memory clamp, so a buggy second deduction cannot be masked by clamping.
    #[test]
    fn on_play_peeled_ace_overflow_fires_once() {
        let ace = crate::cards::card("BT21-051").expect("BT21-051 registered");
        let reg = Registry::new(vec![&CARD, &UNDER, ace]);
        let mut g = game(); // memory = 15
        g.players[0].hand = vec!["BT21-030".into()];
        g.players[0].deck = vec!["T-UND".into(); 3];
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "BT21-051"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 4, "＜Overflow (-4)＞ deducted exactly once");
        let mem_events: Vec<i32> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::MemoryChanged { to } => Some(*to),
                _ => None,
            })
            .collect();
        assert_eq!(
            mem_events,
            vec![0, 4],
            "one MemoryChanged for the pay + ONE for the Overflow"
        );
    }
}
