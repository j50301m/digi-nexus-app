//! BT14-063 BlackKingNumemon（ブラックキングヌメモン） — Digimon / Black / Lv.5 / DP 6000 / play 6 / digivolve Black 3 from Lv.4
//! Traits: Mollusk · Form Ultimate · Attribute Virus
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Numemon] in name: Cost 3
//! [Effect]
//!   [On Deletion] Reveal the top 3 cards of your deck. From among them, add 1 card with [Monzaemon]
//!     in its name to your hand and play 1 Digimon card with [Numemon] in its name without paying the
//!     cost. Return the rest to the bottom of the deck.
//! [Inherited] ＜Blocker＞
//! [Security] (none)
//! Q&A: Q2434 — you may still add/play even if only one of the two qualifying cards is present.
//!   Q2435 — when BOTH are revealed you MUST add AND play as many as possible (it isn't "1 or the
//!   other"). So each clause is FORCED (no opt) when a candidate exists.

use crate::card_query::catalog::bt14_063 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt14_063::GROUP_ADD_MONZAEMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt14_063::GROUP_PLAY_NUMEMON;

use crate::decision::prompt::catalog::bt14_063::ADD_MONZA_PICK;
use crate::decision::prompt::catalog::bt14_063::PLAY_NUME_PICK;

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        route_revealed,
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let revealed = ctx.revealed(&batch.clone());
    // ONE window: the [Monzaemon] hand add and the [Numemon] free play are roles over
    // the same reveal — each forced when present (Q2435), with cross-role exclusion enforced
    // by the shared picker rather than assumptions about names or aliases.
    let monza_offsets = revealed_offsets_where(&revealed, |r| {
        r.matches_name(&query::NAME_CONTAINS_MONZAEMON)
    });
    let nume_offsets = revealed_offsets_where(&revealed, |r| {
        r.is_digimon_card() && r.matches_name(&query::NAME_CONTAINS_NUMEMON)
    });
    let sets = ctx.for_play_role(
        ctx.controller,
        CardZone::Deck,
        1,
        ctx.pick_roles_from_revealed_prompt(
            &revealed,
            vec![
                RevealRoleSpec {
                    label: ADD_MONZA_PICK.clone(),
                    groups: vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_ADD_MONZAEMON.clone()),
                        eligible: monza_offsets,
                        min: 1,
                        max: 1,
                    }],
                },
                RevealRoleSpec {
                    label: PLAY_NUME_PICK.clone(),
                    groups: vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_PLAY_NUMEMON.clone()),
                        eligible: nume_offsets,
                        min: 1,
                        max: 1,
                    }],
                },
            ],
            &REVEAL_ROLES_WINDOW,
        ),
    )?;
    let to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
    let play_offsets: Vec<DeckOffset> = sets.get(1).cloned().unwrap_or_default();
    let mut ops = Vec::new();
    if !to_hand_offsets.is_empty() {
        ops.push(Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: to_hand_offsets,
        });
    }
    ops.extend(play_offsets.into_iter().map(|offset| Op::PlayRevealedCard {
        batch: batch.clone(),
        offset,
        trigger_on_play: true,
        enters_suspended: false,
    }));
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: Vec::new(),
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-063",
    name: "ブラックキングヌメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::MOLLUSK],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Numemon] in name: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("ヌメモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Reveal the top 3 cards of your deck. From among them, add 1 card with [Monzaemon] in its name to your hand and play 1 Digimon card with [Numemon] in its name without paying the cost. Return the rest to the bottom of the deck.",
            "【消滅時】自分のデッキの上から3枚オープンする。その中の名称に「もんざえモン」を含むカード1枚を手札に加え、名称に「ヌメモン」を含むデジモンカード1枚をコストを支払わずに登場させる。残りはデッキの下に戻す。",
            "【消滅時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「熊仔獸」的卡片加入手牌，1張名稱包含「鼻涕獸」的數碼寶貝卡不需耗費消耗值即可登場。其餘卡片放回卡組下面。",
            "【消灭时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“熊仔兽”的卡牌加入手牌，1张名称中包含“鼻涕兽”的数码宝贝卡牌不支付费用登场。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MONZA: CardDef = CardDef {
        number: "T-MON",
        name: "もんざえモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static NUME: CardDef = CardDef {
        number: "T-NUM",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_numemon_digivolve_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ヌメモン") && r.level == Some(4) && r.cost == 3)
        );
    }

    // [On Deletion]: reveal 3 (MONZA, NUME, FILLER) → add MONZA to hand, play NUME free, FILLER to deck.
    #[test]
    fn on_deletion_adds_monza_and_plays_numemon() {
        let reg = Registry::new(vec![&CARD, &MONZA, &NUME, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-063"])); // the one to be deleted
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        // top 3 = MONZA (offset0), NUME (offset1), FILLER (offset2).
        g.players[0].deck = vec!["T-FILL".into(), "T-NUM".into(), "T-MON".into()];
        let before_battle = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // ONE window: the Monzaemon role takes its sole candidate, the Numemon role its own.
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    assert!(e.game().players[0].deck.is_empty());
                    assert!(e.events().iter().any(|event| matches!(event,
                        ClientEvent::Revealed { cards, .. } if cards.len() == 3)));
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let events = e.events();
        let added = events
            .iter()
            .position(|event| {
                matches!(event,
            ClientEvent::Moved { from: Zone::DeckTop, to: Zone::Hand, cards, .. }
                if cards == &vec![Some("T-MON".into())])
            })
            .unwrap();
        let played = events
            .iter()
            .position(|event| {
                matches!(event,
            ClientEvent::Played { card, .. } if card.card.as_deref() == Some("T-NUM"))
            })
            .unwrap();
        let rest = events
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ClientEvent::Moved {
                        from: Zone::DeckTop,
                        to: Zone::DeckBottom,
                        ..
                    }
                )
            })
            .unwrap();
        assert!(added < played && played < rest);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MON"),
            "Monzaemon added to hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NUM")),
            "Numemon was played"
        );
        // battle count = deleted BlackKingNumemon (-1) + played Numemon (+1) = net same as before delete.
        assert!(
            c.players[0].battle.len() >= before_battle - 1,
            "Numemon entered the field"
        );
    }

    // Inherited ＜Blocker＞ on the carrier.
    #[test]
    fn inherited_blocker_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT14-063", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
