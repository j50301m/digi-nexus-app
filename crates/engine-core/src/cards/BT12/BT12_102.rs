//! BT12-102 Great Maelstrom（グレイト・メイルストローム） — Blue Option, play cost 9.
//! Effect: When you would use this card from your hand, by placing 1 of your blue Digimon as the bottom
//!           digivolution card of 1 of your other blue Digimon, reduce the cost by 3.
//!         [Main] Return 1 of your opponent's Digimon to the bottom of its owner's deck.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//! Q&A: Q2237 — when you place a blue Digimon as another's bottom dv-card, that placed Digimon's OWN
//!      digivolution cards are trashed. Q2238 — (an [X Antibody] dv-card interaction).
//!
//! Whole-card ownership. Boxes:
//! - `[WouldUse]` (G6,): "When you would USE this card, by PLACING 1 of your blue Digimon as
//!   the bottom digivolution card of 1 of your OTHER blue Digimon, reduce the use cost by 3". A
//!   `When::WouldBeUsed` + `ActiveAt::Hand` box, polled by `Sim::poll_would_be_used` before the §9-1-9
//!   use cost is paid: a labeled yes/no gate (skipped when no source+host pair exists, §15-7-2
//!   fail-closed) → pick the blue source Digimon → pick a DIFFERENT blue host → return
//!   `Outcome::Prevent { cost_sequence: [Op::PlaceUnderAsDigivolution{source,host}], replace:
//!   Replace::ReduceUseCost(3) }`. Q2237: the placed Digimon's own digivolution cards are trashed
//!   (handled by `PlaceUnderAsDigivolution`, §4-7-8).
//! - `[Main]` / `[Security]` share ONE run: "Return 1 of your opponent's Digimon to the bottom of its
//!   owner's deck" — pick 1 opponent Digimon, `Op::ReturnToDeckBottom` (§4-7-8: its dv-cards trashed).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_102::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt12_102::WOULD_USE_GATE;
use crate::decision::prompt::catalog::bt12_102::WOULD_USE_HOST;
use crate::decision::prompt::catalog::bt12_102::WOULD_USE_SOURCE;

/// `[WouldUse]` (G6): "by placing 1 of your blue Digimon as the bottom digivolution card of 1 of your
/// OTHER blue Digimon, reduce the use cost by 3." Returns `Outcome::Prevent` with the place-under cost
/// plus `Replace::ReduceUseCost(3)`. §15-7-2 fail-closed: skipped (no prompt) unless a blue source AND
/// a DIFFERENT blue host both exist.
static WOULD_USE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&WOULD_USE_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderField {
        source: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Blue)),
            prompt: &WOULD_USE_SOURCE,
            auto_single: false,
        },
        destination: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Blue)),
            prompt: &WOULD_USE_HOST,
            auto_single: false,
        },
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReduceUseCost(3)),
});

fn main_great_maelstrom(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &BOUNCE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-102",
    name: "グレイト・メイルストローム",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(9),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Return 1 of your opponent's Digimon to the bottom of its owner's deck.",
                "【メイン】相手のデジモン1体をデッキの下に戻す。",
                "【主要】將對方1隻數碼寶貝放回卡組下面。",
                "【主要】将对方的1只数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would use this card from your hand, by placing 1 of your blue Digimon as the bottom digivolution card of 1 of your other blue Digimon, reduce the cost by 3.",
                "手札のこのカードを使用するとき、青の自分のデジモン1体を他の青の自分のデジモン1体の進化元の下に置くことで、支払う使用コスト-3。",
                "使用手牌中的此張卡片時，將我方1隻藍色數碼寶貝放置到我方1隻其他的藍色數碼寶貝的進化元下面，耗費消耗值-3。",
                "当将要使用手牌中的此卡牌时，可将我方1只蓝色数码宝贝置于我方另1只蓝色数码宝贝的进化源最下方，并使需支付的费用-3。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBeUsed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_USE_STAGES,
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_great_maelstrom(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_great_maelstrom(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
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

    // [Main]: return an opponent Digimon to the deck bottom; its dv-cards are trashed (§4-7-8).
    #[test]
    fn main_returns_opponent_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &UNDER]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-102".into()];
        g.players[0].battle.push(inst(1, &["T-BLUE"])); // §4-22 blue
        g.players[1].battle.push(inst(10, &["T-UND", "T-FOE"])); // top + 1 dv-card
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon left the field"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "the top went to the deck bottom"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-UND".to_string()),
            "its dv-card was trashed (§4-7-8)"
        );
    }

    // [WouldUse] (G6): placing a blue Digimon under another blue Digimon reduces the use cost by 3.
    // Use cost 9, but with the reduction paid it pays 6. The placed Digimon's under-cards are trashed
    // (Q2237). Revert `poll_would_be_used` / the [WouldUse] wiring and the full 9 is paid → this fails.
    #[test]
    fn would_use_reduces_cost_by_placing_blue_under_blue() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &UNDER]);
        let mut g = game();
        g.memory = 0; // start at 0 → after paying the use cost, memory swings to p1's side by -cost
        g.players[0].hand = vec!["BT12-102".into()];
        // Two blue Digimon: a source (with an under-card to trash, Q2237) + a host.
        g.players[0].battle.push(inst(1, &["T-UND", "T-BLUE"])); // host (blue top)
        g.players[0].battle.push(inst(2, &["T-UND", "T-BLUE"])); // source (blue top + 1 under-card)
        g.players[1].battle.push(inst(10, &["T-FOE"])); // the [Main] bounce target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The [WouldUse] gate.
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let pair = combos
                        .into_iter()
                        .find(|pair| {
                            pair.first()
                                .and_then(|&index| locations[index].as_ref())
                                .is_some_and(|location| location.iid == 2)
                                && pair
                                    .get(1)
                                    .and_then(|&index| locations[index].as_ref())
                                    .is_some_and(|location| location.iid == 1)
                        })
                        .expect("source 2 under destination 1");
                    e.answer_choice(Answer::Indices(pair))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Source pick (iid 2), host pick (iid 1), then the [Main] bounce target (iid 10).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The source (iid 2) was placed under the host (iid 1) → it left the field; its under-card
        // (T-UND) was trashed (Q2237). The host now carries T-BLUE (the placed source's top) at bottom.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the source Digimon left the field"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-BLUE"),
            "placed at the bottom"
        );
        // Use cost 9 − 3 = 6 paid (memory swings −6 to p1's side, p0-signed).
        assert_eq!(c.memory, -6, "the use cost was reduced from 9 to 6");
    }

    // [Security]: runs the [Main] (bounce the opponent Digimon).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BLUE"])); // p1 attacker
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[0].security = vec!["BT12-102".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] bounced it"
        );
    }
}
