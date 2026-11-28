//! BT16-056 Publimon（パブリモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / digivolve Black 2 from Lv.3 /
//!   Champion / Data / [Mutant].
//! [Effect]
//!   [On Play] [When Digivolving] You may place the top card of 1 of your opponent's [Vaccine] trait
//!     Digimon on top of their security stack.
//!   [All Turns] [Once Per Turn] When a card is added to your opponent's security stack, if they have
//!     3 or more security cards, trash the top or bottom card of their security stack.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2645 — if the opponent's security stack temporarily reaches 3 then drops back to 2 within a
//!   single effect resolution, this [All Turns] does not retrigger on the transient add. (Answer text
//!   unavailable in the cache, but the gate is "if they have 3+ security cards" read at resolution.)
//!
//! References: §13, §16-6, §2-3-2, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_056::END_PROMPT;
use crate::decision::prompt::catalog::bt16_056::MODE_TRASH_BOTTOM;
use crate::decision::prompt::catalog::bt16_056::MODE_TRASH_TOP;
use crate::decision::prompt::catalog::bt16_056::PLACE_GATE;
use crate::decision::prompt::catalog::bt16_056::PLACE_PICK;

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| crate::card_query::catalog::bt16_056::TRAIT_EXACT_1.matches(&d))
        })
        .collect();
    // "you may …" — labeled yes/no gate, offered only when a [Vaccine] opponent exists, then a pick.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &PLACE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
            iid: target,
            top: true,
            face_up: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn all_turns_security_add_reactor(ctx: &Ctx) -> RunResult {
    let Some(_added) = ctx.event.security_added_to(1 - ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    // "your OPPONENT's security stack" — the security that gained a card must be the opponent's.
    // "if they have 3 or more security cards" — read the CURRENT count at resolution (Q2645).
    let opp = 1 - ctx.controller;
    let sec_len = ctx.game.security_len(opp);
    if sec_len < 3 {
        return Ok(Outcome::Nothing);
    }
    // "trash the top or bottom card of their security stack" — the controller picks which end.
    let mode = ctx.pick_mode_prompt(&[&MODE_TRASH_TOP, &MODE_TRASH_BOTTOM], &END_PROMPT)?;
    let op = if mode == 0 {
        Op::TrashSecurityTop { player: opp, n: 1 }
    } else {
        // index 0 = stack bottom (the §13-check side is the Vec tail, so the bottom is index 0).
        Op::TrashThisSecurityCardAt {
            player: opp,
            index: 0,
        }
    };
    Ok(Outcome::Sequence(vec![op]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-056",
    name: "パブリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may place the top card of 1 of your opponent's [Vaccine] trait Digimon on top of their security stack.",
                "【登場時】【進化時】特徴に「ワクチン種」を持つ相手のデジモン1体に重ねられているカードを上から1枚相手のセキュリティの上に置ける。",
                "【登場時】【進化時】可以將1張疊放在對方1隻擁有「疫苗種」特徵的數碼寶貝上面的卡片放置在對方安全區上面。",
                "【登场时】【进化时】可以将重叠在对方1只拥有“疫苗种”特征的数码宝贝最上方的1张卡牌置于对方安防区最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a card is added to your opponent's security stack, if they have 3 or more security cards, trash the top or bottom card of their security stack.",
                "【お互いのターン】[ターンに1回]相手のセキュリティが増えたとき、相手のセキュリティが3枚以上なら、相手のセキュリティを上か下から1枚破棄する。",
                "【雙方回合】［每回合1次］對方安全區卡片增加時，若對方安全區卡片有3張以上，從對方安全區上面或下面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的安防卡牌增加时，若对方持有3张或更多的安防卡牌，则丢弃对方安防区最上方或最下方的1张卡牌。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToSecurity,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| all_turns_security_add_reactor(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VACCINE_FOE: CardDef = CardDef {
        number: "T-VAC",
        name: "Vaccinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Vaccine, // the attribute cell — §2-3-2 makes it a trait, so `base_traits` sees it
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static VIRUS_FOE: CardDef = CardDef {
        number: "T-VIR",
        name: "Virusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Virus,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place an opponent [Vaccine]-ATTRIBUTE Digimon's top card onto their security (top).
    // T-VAC carries only the Vaccine attribute (no trait), so this exercises the attribute branch
    // (a `with_trait("ワクチン種")` would whiff — revert-proof for the predicate).
    #[test]
    fn on_play_places_vaccine_top_card_on_opponent_security() {
        let reg = Registry::new(vec![&CARD, &VACCINE_FOE, &VIRUS_FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-056".into()];
        g.players[1].battle.push(inst(10, &["T-VAC"])); // a Vaccine-attribute opponent
        g.players[1].battle.push(inst(11, &["T-VIR"])); // not Vaccine → not a candidate
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()]; // 2 sec (the placed one makes 3)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // The just-added card triggers the [All Turns] reactor (opp now has 3 sec): pick top.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Vaccine opponent left the field"
        );
        // It entered security (top), then the [All Turns] reactor trashed the TOP card (the same one
        // we just placed, or the existing top) — net opp security ends at 2 (was 2, +1 add, -1 trash).
        assert_eq!(
            c.players[1].security.len(),
            2,
            "added 1 then the reactor trashed 1 (≥3 gate)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the non-Vaccine opponent untouched"
        );
    }

    // [All Turns][OPT] reactor: ON A CARD ADDED TO OPPONENT SECURITY with 3+ sec, trash bottom. Drive it
    // directly via an effect that adds to the opponent's security (＜Recovery＞-style deck-to-security).
    #[test]
    fn reactor_trashes_when_opponent_has_three_or_more() {
        static ADDER: CardDef = CardDef {
            number: "T-ADD",
            name: "Addmon",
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
                    // Add 1 card to the OPPONENT's security from their deck top.
                    run: |ctx| {
                        let opp = 1 - ctx.controller;
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ToSecurityFromDeck { player: opp, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ADDER, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // p0's Publimon on the field (its [All Turns] reactor is live).
        g.players[0].battle.push(inst(1, &["BT16-056"]));
        g.players[0].battle.push(inst(2, &["T-ADD"]));
        g.players[1].deck = vec!["T-SEC".into()]; // the card that will be added to opp security
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()]; // already 3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // trash bottom
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // +1 added (to 4), reactor trashed 1 → back to 3.
        assert_eq!(
            c.players[1].security.len(),
            3,
            "added 1 then the reactor trashed 1"
        );
    }

    // Reactor gate: fewer than 3 opponent security → no trash even though a card was added.
    #[test]
    fn reactor_skips_below_three_security() {
        static ADDER: CardDef = CardDef {
            number: "T-ADD2",
            name: "Addmon2",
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
                        let opp = 1 - ctx.controller;
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ToSecurityFromDeck { player: opp, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ADDER, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-056"]));
        g.players[0].battle.push(inst(2, &["T-ADD2"]));
        g.players[1].deck = vec!["T-SEC".into()];
        g.players[1].security = vec!["T-SEC".into()]; // only 1 → after add = 2 (< 3)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            // No mode pick should ever appear (gate fails at <3).
            assert!(
                !matches!(
                    e.decision().expect("d").kind,
                    DecisionKind::ChooseMode { .. }
                ),
                "no trash below 3"
            );
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "added 1, nothing trashed (< 3 security)"
        );
    }

    // box1 [When Digivolving]: digivolving into Publimon also places a [Vaccine] opponent's top card
    // onto their security.
    #[test]
    fn when_digivolving_places_vaccine_top_card_on_opponent_security() {
        static BLACK3: CardDef = CardDef {
            number: "T-B3",
            name: "Black3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VACCINE_FOE, &SEC, &BLACK3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2; // digivolve cost 2
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["BT16-056".into()];
        g.players[1].battle.push(inst(10, &["T-VAC"])); // a Vaccine-attribute opponent
        g.players[1].security = vec!["T-SEC".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
            "the Vaccine opponent left the field"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the card was added to security (below the 3+ trash gate)"
        );
    }
}
