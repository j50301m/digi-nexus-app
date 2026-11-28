//! BT2-047 Argomon（アルゴモン） — Green Digimon, Lv.5, DP 6000, play cost 8, Perfect, [Mutant], Virus.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: ＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your
//!         hand, you may suspend 1 of your Digimon to reduce the memory cost of the
//!         digivolution by 3.)
//! Inherited: [When Attacking] You may play 1 level 3 green Digimon card from your hand
//!            suspended without paying its memory cost.
//! Security: (none)
//!
//! - effect[0] ＜Digisorption -3＞: N1 pool-3 — `When::WouldDigivolve` scanned OFF-FIELD on this
//!   in-hand card (shared `digisorption` helper; gate `Ctx::digivolving_into_this_card`, suspend 1 →
//!   reduce 3).
//! - effect[1] inherited `[When Attacking]` (N5): a labeled "you may" gate → play 1 level 3 green
//!   Digimon from hand SUSPENDED + free (`Op::PlayCardFromZone { enters_suspended: true }`). No
//!   candidate → no prompt (`Outcome::Nothing`). Live as an inherited (under-card) effect.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_047::PLAY_GATE;
use crate::decision::prompt::catalog::bt2_047::PLAY_PICK;
use crate::decision::prompt::catalog::bt2_047::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt2_047::SUSPEND_PICK;

fn digisorption_3(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption(ctx, 3, &SUSPEND_GATE, &SUSPEND_PICK)
}

// Inherited [When Attacking]: you may play 1 level 3 green Digimon from hand SUSPENDED + free.
fn when_attacking_play_suspended(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidates = level-3 green Digimon in the controller's hand (positions in the hand vec).
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().equal_to(3)
                    && d.printed_colors().contains(&Color::Green)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        // Mandatory pick over the candidate hand cards (build the card-id option list).
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let chosen = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
        )?;
        let Some(&j) = chosen.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_idx) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-047",
    name: "アルゴモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    // M4: ＜Digisorption -3＞ detection icon (presence-only; behaviour = `WouldDigivolve`).
    properties: &[Property::Digisorption(-3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 level 3 green Digimon card from your hand suspended without paying its memory cost.",
                "【アタック時】自分の手札から、緑のLv.3のデジモンカード1枚をコストを支払わずにレスト状態で登場できる。",
                "【攻擊時】從我方手牌中，使1張Lv.3綠色數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】可以从我方的手牌中不支付费用，以休息状态登场1张Lv.3的绿色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your hand, you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 3.)",
                "≪吸収進化-3≫（自分のデジモンが手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コストを-3する）",
                "《吸收進化-3》（將我方的數碼寶貝進化為手牌中這張卡片時，使我方1隻數碼寶貝休息，並耗費進化消耗值-3）",
                "《吸收进化-3》（当我方数码宝贝将要进化成手牌中的此卡牌时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-3）",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| digisorption_3(ctx),
        }),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_play_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static G3: CardDef = CardDef {
        number: "T-G3",
        name: "Greenthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static G4: CardDef = CardDef {
        number: "T-G4",
        name: "Greenfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-candidate hand card (wrong level) — must never be offered.
    static G5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A Lv.6 green top that sits OVER Argomon (so Argomon's INHERITED [When Attacking] is live).
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &G3, &G4, &G5, &TOP6, &FILLER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g
    }

    // N1 pool-3: digivolving G4 → Argomon (this card) opens ＜Digisorption -3＞; suspending the
    // source pays 3 − 3 = 0.
    #[test]
    fn digisorption_3_reduces_when_paid() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G4"]));
        g.players[0].hand = vec!["BT2-047".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // suspend the source
        let c = e.committed();
        assert_eq!(c.memory, 10, "3 − 3 = 0 paid");
    }

    // N5 inherited [When Attacking]: attacking with the digivolved Argomon offers the free
    // suspended play of a level-3 green Digimon from hand; the played Digimon enters suspended.
    #[test]
    fn when_attacking_plays_a_lv3_green_suspended_free() {
        let reg = registry();
        let mut g = base_game();
        g.next_iid = 50;
        // Argomon as a DIGIVOLUTION CARD under a Lv.6 top → its INHERITED [When Attacking] is live.
        g.players[0].battle.push(inst(1, &["BT2-047", "T-TOP6"]));
        g.players[1].security = vec!["T-FILL".into(); 2]; // a player to attack
        g.players[0].hand = vec!["T-G5".into(), "T-G3".into()]; // only T-G3 qualifies
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // The attack opens the [When Attacking] gate.
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // T-G3 (the only candidate) is on the field, SUSPENDED, and was free (memory unchanged
        // by the play — only the attack itself doesn't move memory here).
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-G3"))
            .expect("the level-3 green Digimon was played");
        assert!(
            played.suspended,
            "it entered suspended (N5 enters_suspended)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-G5"),
            "the non-candidate stayed in hand"
        );
    }
}
