//! BT6-078 SkullGreymon（スカルグレイモン） — Purple Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Undead], Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: When you trash this card in your hand using one of your effects, you may place it under 1
//!         of your purple Digimon at the bottom of its digivolution cards.
//!         [When Attacking] You may trash 1 card in your hand to have this Digimon get +3000 DP for
//!         the turn.
//! Inherited: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon
//!            it was battling.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_078::HOST_PICK;
use crate::decision::prompt::catalog::bt6_078::PLACE_GATE;
use crate::decision::prompt::catalog::bt6_078::TRASH_GATE;
use crate::decision::prompt::catalog::bt6_078::TRASH_PICK;

/// M5: when one of the controller's effects trashes THIS card from the hand, the just-trashed copy
/// (the trash tail) may bury itself under a purple Digimon at the BOTTOM of its digivolution cards.
fn self_trashed_place_under(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "1 of your purple Digimon" — the candidate hosts (a board read; the just-trashed self is in the
    // trash, never a candidate). No purple Digimon → skip the whole clause (no gate offered).
    let hosts = ctx.all_digimons(Filter::your_digimon().color(Color::Purple));
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        // The just-trashed card is now the trash tail (the `Op::TrashFromHand` choke pushed it there).
        let trash_top = ctx.game.trash(p).len().saturating_sub(1);
        Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Choose,
            player: p,
            host,
            indices: vec![trash_top],
            below_top: false, // §4-4-2 bottom digivolution card
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[When Attacking]`: a you-may "trash 1 card in your hand" cost → self +3000 DP this turn.
const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: me,
                delta: 3000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-078",
    name: "スカルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::UNDEAD],
    persistent: &[Persistent {
        // Inherited ＜Retaliation＞ (BT2-074 idiom): granted while this card is a digivolution card.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may trash 1 card in your hand to have this Digimon get +3000 DP for the turn.",
                "【アタック時】自分の手札を1枚破棄することで、このターンの間、このデジモンのDPを+3000する。",
                "【攻擊時】廢除我方手牌1張，在這個回合，此數碼寶貝的DP值+3000。",
                "【攻击时】可丢弃我方的1张手牌，本回合中，此数码宝贝的DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you trash this card in your hand using one of your effects, you may place it under 1 of your purple Digimon at the bottom of its digivolution cards.",
                "自分の効果でこのカードが手札から破棄されたとき、このカードを紫の自分のデジモン1体の進化元の1番下に置ける。",
                "因我方的效果而使這張卡片從卡牌中被廢除時，將這張卡片放置在我方1隻紫色數碼寶貝的進化元最下面。",
                "当因我方的效果从手牌中丢弃此卡牌时，可以将此卡牌置于我方1只紫色数码宝贝进化源的最下方。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::TrashedByEffect,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_trashed_place_under(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple host the self-in-trash reactor places itself under.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A non-purple Digimon (never a valid host).
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A [Main] Digimon whose effect trashes hand card index 0 (the `Op::TrashFromHand` choke that
    // fires `When::HandTrashedByEffect`) — drives the M5 reactor via a real action. Deliberately
    // BLUE (not purple) so it is never itself a valid "your purple Digimon" host — keeps the
    // `skips_without_purple_digimon` test's premise true (only T-HOST is a purple host).
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g
    }

    // M5: a friendly effect trashes SkullGreymon from hand → its self-in-trash reactor fires → it
    // moves from the trash UNDER the chosen purple host as a bottom digivolution card.
    #[test]
    fn self_trash_reactor_places_under_purple_host() {
        let reg = Registry::new(vec![&CARD, &HOST, &TRASHER, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, "T-HOST")); // the purple host
        g.players[0].battle.push(on_field(2, "T-TRSH")); // the [Main] trasher
        g.players[0].hand = vec!["BT6-078".into()]; // SkullGreymon (the reactive card) in hand
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into placing it under
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the purple host
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host alive");
        assert_eq!(
            host.stack(),
            vec!["BT6-078".to_string(), "T-HOST".to_string()],
            "SkullGreymon placed under the host as the BOTTOM digivolution card"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT6-078".to_string()),
            "left the trash"
        );
    }

    // M5 boundary: with NO purple Digimon, the clause is skipped entirely — SkullGreymon stays in the
    // trash (no gate, no panic).
    #[test]
    fn self_trash_reactor_skips_without_purple_digimon() {
        let reg = Registry::new(vec![&CARD, &RED, &TRASHER, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, "T-RED")); // NOT purple → never a host
        g.players[0].battle.push(on_field(2, "T-TRSH"));
        g.players[0].hand = vec!["BT6-078".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT6-078".to_string()),
            "no purple host → SkullGreymon stays in the trash"
        );
    }

    // [When Attacking]: trash 1 hand card → self +3000 DP. Drive via a real attack on the player.
    #[test]
    fn when_attacking_trashes_hand_for_plus_3000() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = main_game();
        g.next_iid = 10;
        g.players[0].battle.push(on_field(1, "BT6-078")); // attacker (unsuspended)
        g.players[0].hand = vec!["T-FILL".into()]; // a card to pay the cost
        g.players[1].security = vec!["T-FILL".into()]; // a security card so the attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // The first decision is the [When Attacking] gate; opt in, then incidental security yes/no.
        let mut answered_gate = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!answered_gate) {
                answered_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo if !answered_gate => {
                    answered_gate = true;
                    e.answer_choice(Answer::Bool(true)) // pay the trash cost
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // which card to trash
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the hand card was trashed as the cost"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the trashed hand card is in the trash"
        );
    }

    // [When Attacking] regression (Lens 1 P2): the PLAYER chooses WHICH hand card to trash — the cost
    // is not hard-wired to index 0. With two cards in hand, picking the SECOND must trash the second
    // and leave the first. (Reverting the `pick_cards_prompt` fix to `indices: vec![0]` flips both
    // assertions, so this test bites on the fix.)
    #[test]
    fn when_attacking_player_chooses_which_card_to_trash() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILLER]);
        let mut g = main_game();
        g.next_iid = 10;
        g.players[0].battle.push(on_field(1, "BT6-078")); // attacker (unsuspended)
        g.players[0].hand = vec!["T-HOST".into(), "T-FILL".into()]; // idx 0 = T-HOST, idx 1 = T-FILL
        g.players[1].security = vec!["T-FILL".into()]; // a security card so the attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut answered_gate = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!answered_gate) {
                answered_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo if !answered_gate => {
                    answered_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![1])), // pick the SECOND card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the chosen (2nd) hand card was trashed"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HOST".to_string()),
            "the unchosen (1st) hand card stayed in hand"
        );
    }
}
